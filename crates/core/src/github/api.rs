use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};
use ureq::Agent;

use super::time::parse_rfc3339;
use crate::model::{BranchSnapshot, CommitHistory, CommitInfo, RepoSnapshot};
use crate::{Error, Result};

const API: &str = "https://api.github.com";
const GITHUB: &str = "https://github.com";
/// Branches compared against the default branch per scan. One request each, so capped.
const MAX_COMPARED: usize = 25;
const MAX_REPO_PAGES: u32 = 10;

#[derive(Debug, Clone, Serialize)]
pub struct RemoteRepo {
    pub full_name: String,
    pub private: bool,
    pub archived: bool,
    pub description: Option<String>,
    pub pushed_at: Option<i64>,
    /// Already added to Trail. Filled in by the service, not by GitHub.
    pub tracked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

pub enum Poll {
    Pending,
    SlowDown,
    Denied,
    Expired,
    Done(String),
}

pub struct Client {
    agent: Agent,
    token: String,
}

fn agent() -> Agent {
    Agent::config_builder().timeout_global(Some(Duration::from_secs(30))).build().into()
}

fn net_err(e: ureq::Error) -> Error {
    match e {
        ureq::Error::StatusCode(401) => Error::GitHub("GitHub rejected the saved sign-in. Disconnect and connect again.".into()),
        ureq::Error::StatusCode(403) => Error::GitHub("GitHub refused the request (rate limit or missing permission).".into()),
        ureq::Error::StatusCode(404) => Error::RemoteGone("not found, or the sign-in cannot see it".into()),
        other => Error::GitHub(other.to_string()),
    }
}

/// Percent-encode a path or query piece, keeping `/` so branch names stay readable.
fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str()
}

fn first_line(s: &str) -> String {
    s.lines().next().unwrap_or("").trim().to_string()
}

// ---- Device flow (sign-in) ---------------------------------------------------

pub fn device_start(client_id: &str) -> Result<DeviceCode> {
    let mut resp = agent()
        .post(format!("{GITHUB}/login/device/code"))
        .header("Accept", "application/json")
        .header("User-Agent", "trail")
        // `repo` is the narrowest OAuth scope that includes private repositories.
        .send_form([("client_id", client_id), ("scope", "repo")])
        .map_err(net_err)?;
    let v: Value = resp.body_mut().read_json().map_err(net_err)?;
    if let Some(e) = str_of(&v, "error") {
        return Err(Error::GitHub(str_of(&v, "error_description").unwrap_or(e).to_string()));
    }
    let get = |k: &str| str_of(&v, k).map(str::to_string).ok_or_else(|| Error::GitHub(format!("unexpected reply, missing {k}")));
    Ok(DeviceCode {
        device_code: get("device_code")?,
        user_code: get("user_code")?,
        verification_uri: get("verification_uri")?,
        expires_in: v["expires_in"].as_u64().unwrap_or(900),
        interval: v["interval"].as_u64().unwrap_or(5),
    })
}

pub fn device_poll(client_id: &str, device_code: &str) -> Result<Poll> {
    let mut resp = agent()
        .post(format!("{GITHUB}/login/oauth/access_token"))
        .header("Accept", "application/json")
        .header("User-Agent", "trail")
        .send_form([
            ("client_id", client_id),
            ("device_code", device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .map_err(net_err)?;
    let v: Value = resp.body_mut().read_json().map_err(net_err)?;
    if let Some(t) = str_of(&v, "access_token") {
        return Ok(Poll::Done(t.to_string()));
    }
    Ok(match str_of(&v, "error") {
        Some("authorization_pending") => Poll::Pending,
        Some("slow_down") => Poll::SlowDown,
        Some("access_denied") => Poll::Denied,
        Some("expired_token") => Poll::Expired,
        Some(other) => return Err(Error::GitHub(str_of(&v, "error_description").unwrap_or(other).to_string())),
        None => return Err(Error::GitHub("unexpected reply while signing in".into())),
    })
}

// ---- Reading repositories ----------------------------------------------------

impl Client {
    pub fn new(token: String) -> Self {
        Client { agent: agent(), token }
    }

    fn get(&self, path_and_query: &str) -> Result<Value> {
        let mut resp = self
            .agent
            .get(format!("{API}{path_and_query}"))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("User-Agent", "trail")
            .call()
            .map_err(net_err)?;
        resp.body_mut().read_json().map_err(net_err)
    }

    fn graphql(&self, query: &str, variables: Value) -> Result<Value> {
        let mut resp = self
            .agent
            .post(format!("{API}/graphql"))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("User-Agent", "trail")
            .send_json(json!({ "query": query, "variables": variables }))
            .map_err(net_err)?;
        let v: Value = resp.body_mut().read_json().map_err(net_err)?;
        if let Some(errors) = v.get("errors").and_then(Value::as_array) {
            let not_found = errors.iter().any(|e| str_of(e, "type") == Some("NOT_FOUND"));
            let msg = errors.first().and_then(|e| str_of(e, "message")).unwrap_or("GraphQL error").to_string();
            return Err(if not_found { Error::RemoteGone(msg) } else { Error::GitHub(msg) });
        }
        Ok(v)
    }

    pub fn viewer(&self) -> Result<String> {
        let v = self.get("/user")?;
        str_of(&v, "login").map(str::to_string).ok_or_else(|| Error::GitHub("unexpected reply from /user".into()))
    }

    /// Repositories the signed-in user can see (own, collaborator and organisation), newest push first.
    pub fn list_repos(&self) -> Result<Vec<RemoteRepo>> {
        let mut out = Vec::new();
        for page in 1..=MAX_REPO_PAGES {
            let v = self.get(&format!(
                "/user/repos?per_page=100&page={page}&sort=pushed&affiliation=owner,collaborator,organization_member"
            ))?;
            let items = v.as_array().ok_or_else(|| Error::GitHub("unexpected reply from /user/repos".into()))?;
            out.extend(items.iter().filter_map(parse_repo));
            if items.len() < 100 {
                break;
            }
        }
        Ok(out)
    }

    /// The same snapshot a local scan produces, built from the API.
    /// Creation info, stashes and the working tree are unknown remotely and stay unknown.
    pub fn snapshot(&self, full_name: &str) -> Result<RepoSnapshot> {
        let (owner, name) = full_name.split_once('/').ok_or_else(|| Error::GitHub(format!("bad repository name {full_name}")))?;
        const QUERY: &str = "query($owner:String!,$name:String!){repository(owner:$owner,name:$name){defaultBranchRef{name} refs(refPrefix:\"refs/heads/\",first:100){nodes{name target{... on Commit{oid messageHeadline committedDate}}}}}}";
        let v = self.graphql(QUERY, json!({ "owner": owner, "name": name }))?;
        let repo = &v["data"]["repository"];
        if repo.is_null() {
            return Err(Error::RemoteGone(full_name.to_string()));
        }
        let default_branch = repo["defaultBranchRef"]["name"].as_str().map(str::to_string);
        let nodes = repo["refs"]["nodes"].as_array().cloned().unwrap_or_default();
        let mut branches = branches_from(&nodes);
        if let Some(def) = &default_branch {
            for b in branches.iter_mut().filter(|b| &b.name != def).take(MAX_COMPARED) {
                // A failed comparison leaves ahead/behind unknown; it never fails the scan.
                if let Ok(c) = self.get(&format!("/repos/{full_name}/compare/{}...{}?per_page=1", enc(def), enc(&b.name))) {
                    if let (Some(a), Some(bh)) = (c["ahead_by"].as_u64(), c["behind_by"].as_u64()) {
                        b.base_ref = Some(def.clone());
                        b.ahead = Some(a as u32);
                        b.behind = Some(bh as u32);
                        b.merged = Some(a == 0);
                    }
                }
            }
        }
        Ok(RepoSnapshot {
            name: full_name.to_string(),
            default_branch,
            current_branch: None,
            dirty_files: None,
            branches,
            stashes: vec![],
        })
    }

    /// Commits reachable from `branch`, newest first, at most `limit`.
    pub fn commits(&self, full_name: &str, branch: &str, limit: usize) -> Result<CommitHistory> {
        let mut commits = Vec::new();
        let mut truncated = false;
        for page in 1..=limit.div_ceil(100) as u32 {
            let v = self.get(&format!("/repos/{full_name}/commits?sha={}&per_page=100&page={page}", enc(branch)))?;
            let items = v.as_array().ok_or_else(|| Error::GitHub("unexpected reply while reading commits".into()))?;
            commits.extend(items.iter().filter_map(parse_commit));
            if items.len() < 100 {
                break;
            }
            if commits.len() >= limit {
                truncated = true;
            }
        }
        commits.truncate(limit);
        Ok(CommitHistory { commits, truncated })
    }
}

fn parse_repo(v: &Value) -> Option<RemoteRepo> {
    Some(RemoteRepo {
        full_name: str_of(v, "full_name")?.to_string(),
        private: v["private"].as_bool().unwrap_or(false),
        archived: v["archived"].as_bool().unwrap_or(false),
        description: str_of(v, "description").map(str::to_string),
        pushed_at: str_of(v, "pushed_at").and_then(parse_rfc3339),
        tracked: false,
    })
}

fn branches_from(nodes: &[Value]) -> Vec<BranchSnapshot> {
    nodes
        .iter()
        .filter_map(|n| {
            let t = &n["target"];
            Some(BranchSnapshot {
                name: str_of(n, "name")?.to_string(),
                tip_sha: str_of(t, "oid")?.to_string(),
                created_from: None,
                created_at: None,
                last_commit_at: str_of(t, "committedDate").and_then(parse_rfc3339)?,
                last_commit_sha: str_of(t, "oid")?.to_string(),
                last_commit_msg: first_line(str_of(t, "messageHeadline").unwrap_or("")),
                upstream: None,
                base_ref: None,
                ahead: None,
                behind: None,
                merged: None,
            })
        })
        .collect()
}

fn parse_commit(v: &Value) -> Option<CommitInfo> {
    let sha = str_of(v, "sha")?.to_string();
    let c = &v["commit"];
    let author = c["author"]["name"].as_str().or_else(|| v["author"]["login"].as_str()).unwrap_or("unknown");
    Some(CommitInfo {
        short_sha: sha.chars().take(7).collect(),
        summary: first_line(str_of(c, "message").unwrap_or("")),
        author: author.to_string(),
        at: str_of(&c["author"], "date").and_then(parse_rfc3339)?,
        sha,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_branch_names_but_keeps_slashes() {
        assert_eq!(enc("feature/new thing#1"), "feature/new%20thing%231");
    }

    #[test]
    fn maps_branch_nodes_and_skips_broken_ones() {
        let nodes = json!([
            {"name": "main", "target": {"oid": "abc1234def", "messageHeadline": "fix: thing", "committedDate": "2024-02-29T12:00:00Z"}},
            {"name": "empty", "target": {}}
        ]);
        let b = branches_from(nodes.as_array().unwrap());
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].name, "main");
        assert_eq!(b[0].last_commit_at, 1_709_208_000);
        assert!(b[0].created_from.is_none() && b[0].ahead.is_none() && b[0].merged.is_none());
    }

    #[test]
    fn maps_a_commit_with_and_without_a_git_author_name() {
        let v = json!({"sha": "0123456789abcdef", "commit": {"message": "title\n\nbody", "author": {"name": "Sam", "date": "2024-02-29T12:00:00Z"}}});
        let c = parse_commit(&v).unwrap();
        assert_eq!((c.summary.as_str(), c.author.as_str(), c.short_sha.as_str()), ("title", "Sam", "0123456"));
        let v = json!({"sha": "ff", "author": {"login": "octo"}, "commit": {"message": "m", "author": {"date": "2024-02-29T12:00:00Z"}}});
        assert_eq!(parse_commit(&v).unwrap().author, "octo");
    }

    #[test]
    fn maps_repos() {
        let v = json!({"full_name": "o/r", "private": true, "pushed_at": "2024-02-29T12:00:00Z", "description": null});
        let r = parse_repo(&v).unwrap();
        assert!(r.private && !r.archived && r.description.is_none() && !r.tracked);
        assert_eq!(r.pushed_at, Some(1_709_208_000));
    }
}

impl Client {
    pub fn commit_detail(&self, full_name: &str, sha: &str) -> Result<crate::model::CommitDetail> {
        use crate::model::{CommitDetail, CommitFile};
        let mut result = CommitDetail { message: String::new(), parent: None, files: vec![], truncated: false };
        for page in 1..=5 {
            let v = self.get(&format!("/repos/{full_name}/commits/{}?per_page=100&page={page}", enc(sha)))?;
            if page == 1 {
                result.message = v["commit"]["message"].as_str().unwrap_or("").into();
                result.parent = v["parents"][0]["sha"].as_str().map(str::to_string);
            }
            let files = v["files"].as_array().ok_or_else(|| Error::GitHub("unexpected commit files response".into()))?;
            for f in files {
                result.files.push(CommitFile {
                    path: f["filename"].as_str().unwrap_or("").into(),
                    previous_path: f["previous_filename"].as_str().map(str::to_string),
                    status: f["status"].as_str().unwrap_or("modified").into(),
                    additions: f["additions"].as_u64().unwrap_or(0) as usize,
                    deletions: f["deletions"].as_u64().unwrap_or(0) as usize,
                    patch: f["patch"].as_str().filter(|p| p.len() <= 1_000_000).map(str::to_string),
                });
            }
            if files.len() < 100 { break; }
            if page == 5 { result.truncated = true; }
        }
        Ok(result)
    }
}

//! Optional GitHub connection. Trail only ever reads from GitHub: repository lists,
//! branches and commits. Nothing here pushes, creates or changes anything.
//!
//! A remote repo is stored like a local one, with the path `github:owner/name`,
//! so the rest of Trail (scans, branches table, activity) treats both the same.

mod api;
mod time;

pub use api::{Client, DeviceCode, Poll, RemoteRepo, device_poll, device_start};

use crate::{Error, Result};

const PREFIX: &str = "github:";
const KEYCHAIN_SERVICE: &str = "trail";
const KEYCHAIN_USER: &str = "github";

pub fn is_remote(path: &std::path::Path) -> bool {
    path.to_str().is_some_and(|p| p.starts_with(PREFIX))
}

/// `github:owner/name` -> `owner/name`.
pub fn full_name(path: &std::path::Path) -> Option<&str> {
    path.to_str()?.strip_prefix(PREFIX)
}

pub fn path_for(full_name: &str) -> std::path::PathBuf {
    format!("{PREFIX}{full_name}").into()
}

/// `owner/name`, both parts non-empty and made of the characters GitHub allows.
pub fn valid_full_name(s: &str) -> bool {
    let mut parts = s.split('/');
    let ok = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    matches!((parts.next(), parts.next(), parts.next()), (Some(o), Some(n), None) if ok(o) && ok(n))
}

/// The OAuth App client id: `TRAIL_GITHUB_CLIENT_ID` at run time, else baked in at build time.
/// A client id is public by design (device flow has no secret).
pub fn client_id() -> Option<String> {
    std::env::var("TRAIL_GITHUB_CLIENT_ID")
        .ok()
        .or_else(|| option_env!("TRAIL_GITHUB_CLIENT_ID").map(str::to_string))
        .filter(|s| !s.trim().is_empty())
}

fn entry() -> Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_USER).map_err(|e| Error::Keychain(e.to_string()))
}

pub fn load_token() -> Result<Option<String>> {
    match entry()?.get_password() {
        Ok(t) => Ok(Some(t)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Error::Keychain(e.to_string())),
    }
}

pub fn save_token(token: &str) -> Result<()> {
    entry()?.set_password(token).map_err(|e| Error::Keychain(e.to_string()))
}

pub fn clear_token() -> Result<()> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Error::Keychain(e.to_string())),
    }
}

pub fn client() -> Result<Client> {
    Ok(Client::new(load_token()?.ok_or(Error::NotConnected)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_names() {
        assert!(valid_full_name("rust-lang/rust"));
        assert!(valid_full_name("a.b/c_d"));
        assert!(!valid_full_name("rust-lang"));
        assert!(!valid_full_name("a/b/c"));
        assert!(!valid_full_name("a/ b"));
        assert!(!valid_full_name("/b"));
    }

    #[test]
    fn remote_paths_round_trip() {
        let p = path_for("o/r");
        assert!(is_remote(&p));
        assert_eq!(full_name(&p), Some("o/r"));
        assert!(!is_remote(std::path::Path::new("/home/me/repo")));
    }

    /// Needs a real keychain, so it is opt-in: `cargo test -p trail-core -- --ignored keychain`.
    #[test]
    #[ignore]
    fn keychain_round_trip_with_a_throwaway_entry() {
        let e = keyring::Entry::new("trail-selftest", "github").unwrap();
        e.set_password("secret").unwrap();
        assert_eq!(e.get_password().unwrap(), "secret");
        e.delete_credential().unwrap();
        assert!(matches!(e.get_password(), Err(keyring::Error::NoEntry)));
    }
}

use rusqlite::Connection;

use crate::{Error, Result};

/// Index i holds the SQL that upgrades `user_version` i -> i+1. Append only.
const MIGRATIONS: &[&str] = &[include_str!("schema_v1.sql")];

pub fn migrate(conn: &mut Connection) -> Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if current > MIGRATIONS.len() as i64 {
        return Err(Error::SchemaTooNew(current));
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

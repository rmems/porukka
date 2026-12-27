//! SQLite error and clock helpers for the lease and coordination stores.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::Error;

pub(crate) fn sqlite_error(context: &'static str, err: rusqlite::Error) -> Error {
    Error::LeaseStore {
        context,
        message: err.to_string(),
    }
}

pub(crate) fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

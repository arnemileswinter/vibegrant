//! Grants that ended a short while ago, so that the proxy can tell the holder of such a grant's token that
//! it has ended. Only the hash of the token is kept, as in the grant's record, and only in memory.

use std::{collections::HashMap, sync::Mutex};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// How long after its end a grant is remembered here.
pub const REMEMBERED_SECS: u64 = 24 * 3600;

pub const MESSAGE: &str = "this grant has ended; ask for a new one through a new link";

#[derive(Default)]
pub struct Ended {
    /// Grant ID -> hash of its token, and when it ended.
    grants: Mutex<HashMap<String, (String, u64)>>,
}

impl Ended {
    fn grants(&self) -> std::sync::MutexGuard<'_, HashMap<String, (String, u64)>> {
        self.grants.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn note(&self, grant: &str, token_hash: &str, at: u64) {
        self.grants().insert(grant.to_owned(), (token_hash.to_owned(), at));
    }

    /// Whether `grant` ended at most `REMEMBERED_SECS` before `now` and `token_hash` is the hash of its token.
    pub fn knows(&self, grant: &str, token_hash: &str, now: u64) -> bool {
        self.grants().get(grant).is_some_and(|(hash, at)| {
            at + REMEMBERED_SECS > now
                && hash.len() == token_hash.len()
                && openssl::memcmp::eq(hash.as_bytes(), token_hash.as_bytes())
        })
    }

    pub fn forget_before(&self, now: u64) {
        self.grants().retain(|_, (_, at)| *at + REMEMBERED_SECS > now);
    }
}

/// What the API server itself answers to a token it no longer accepts: 401 with a `Status`. kubectl prints
/// its message.
pub fn answer() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "kind": "Status",
            "apiVersion": "v1",
            "metadata": {},
            "status": "Failure",
            "message": MESSAGE,
            "reason": "Unauthorized",
            "code": 401,
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ended_grant_is_known_by_its_own_token_only_and_for_a_day() {
        let e = Ended::default();
        e.note("abc", "hash-of-abc", 1000);
        assert!(e.knows("abc", "hash-of-abc", 1000));
        assert!(!e.knows("abc", "hash-of-xyz", 1000));
        assert!(!e.knows("abc", "", 1000));
        assert!(!e.knows("abd", "hash-of-abc", 1000));

        assert!(e.knows("abc", "hash-of-abc", 1000 + REMEMBERED_SECS - 1));
        // Past the day it is not known any more, also before it was swept out.
        assert!(!e.knows("abc", "hash-of-abc", 1000 + REMEMBERED_SECS));
        e.forget_before(1000 + REMEMBERED_SECS);
        assert!(e.grants().is_empty());
    }
}

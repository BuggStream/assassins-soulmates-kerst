//! Shared passwords from the configuration, and who is logged in as admin.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::http::StatusCode;
use subtle::ConstantTimeEq;

use crate::{
    auth::{Visitor, new_token},
    error::{ApiError, ApiResult},
};

/// Per visitor, so that nobody can lock out the others.
const MAX_FAILURES: usize = 10;
/// For all visitors together, against guessing from many addresses at once.
const MAX_FAILURES_IN_TOTAL: usize = 1000;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);
const SESSION_LENGTH: Duration = Duration::from_secs(12 * 60 * 60);

/// Checks a shared password, and limits how often it can be guessed.
pub struct PasswordGate {
    password: String,
    failures: Mutex<Vec<(Visitor, Instant)>>,
}

impl PasswordGate {
    pub fn new(password: String) -> Self {
        Self {
            password,
            failures: Mutex::default(),
        }
    }

    pub fn check(&self, visitor: Visitor, attempt: &str) -> ApiResult<()> {
        let mut failures = self.failures.lock().expect("lock is never poisoned");
        failures.retain(|(_, at)| at.elapsed() < FAILURE_WINDOW);
        let own = failures.iter().filter(|(who, _)| *who == visitor).count();
        if own >= MAX_FAILURES || failures.len() >= MAX_FAILURES_IN_TOTAL {
            return Err(ApiError::Client(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
            ));
        }
        if bool::from(self.password.as_bytes().ct_eq(attempt.as_bytes())) {
            return Ok(());
        }
        failures.push((visitor, Instant::now()));
        Err(ApiError::Client(StatusCode::FORBIDDEN, "wrong_password"))
    }
}

/// Logging in as admin gives a temporary token. Tokens are kept in memory only,
/// so a restart logs everybody out.
pub struct AdminGate {
    /// `None` turns the admin panel off.
    password: Option<PasswordGate>,
    sessions: Mutex<HashMap<String, Instant>>,
}

impl AdminGate {
    pub fn new(password: Option<String>) -> Self {
        Self {
            password: password.map(PasswordGate::new),
            sessions: Mutex::default(),
        }
    }

    pub fn log_in(&self, visitor: Visitor, attempt: &str) -> ApiResult<String> {
        let Some(password) = &self.password else {
            return Err(ApiError::Client(StatusCode::FORBIDDEN, "admin_disabled"));
        };
        password.check(visitor, attempt)?;
        let token = new_token();
        let mut sessions = self.sessions.lock().expect("lock is never poisoned");
        sessions.retain(|_, since| since.elapsed() < SESSION_LENGTH);
        sessions.insert(token.clone(), Instant::now());
        Ok(token)
    }

    pub fn log_out(&self, token: &str) {
        let mut sessions = self.sessions.lock().expect("lock is never poisoned");
        sessions.remove(token);
    }

    pub fn is_logged_in(&self, token: &str) -> bool {
        let sessions = self.sessions.lock().expect("lock is never poisoned");
        sessions
            .get(token)
            .is_some_and(|since| since.elapsed() < SESSION_LENGTH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guessing_from_many_addresses_is_limited_too() {
        let gate = PasswordGate::new("goed".into());
        let visitor = |n: u32| Visitor(Some(std::net::Ipv4Addr::from(n).into()));
        for n in 0..MAX_FAILURES_IN_TOTAL as u32 {
            assert!(gate.check(visitor(n), "goed").is_ok());
            assert!(gate.check(visitor(n), "fout").is_err());
        }
        assert!(gate.check(visitor(u32::MAX), "goed").is_err());
    }
}

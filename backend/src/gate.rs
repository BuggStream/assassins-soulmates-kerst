//! Shared passwords from the configuration, and who is logged in as admin.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::http::StatusCode;
use subtle::ConstantTimeEq;

use crate::{
    auth::new_token,
    error::{ApiError, ApiResult},
};

const MAX_FAILURES: usize = 10;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);
const SESSION_LENGTH: Duration = Duration::from_secs(12 * 60 * 60);

/// Checks a shared password. The limit is global rather than per address,
/// because behind a proxy every request has the same one.
pub struct PasswordGate {
    password: String,
    failures: Mutex<Vec<Instant>>,
}

impl PasswordGate {
    pub fn new(password: String) -> Self {
        Self {
            password,
            failures: Mutex::default(),
        }
    }

    pub fn check(&self, attempt: &str) -> ApiResult<()> {
        let mut failures = self.failures.lock().expect("lock is never poisoned");
        failures.retain(|at| at.elapsed() < FAILURE_WINDOW);
        if failures.len() >= MAX_FAILURES {
            return Err(ApiError::Client(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_attempts",
            ));
        }
        if bool::from(self.password.as_bytes().ct_eq(attempt.as_bytes())) {
            return Ok(());
        }
        failures.push(Instant::now());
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

    pub fn log_in(&self, attempt: &str) -> ApiResult<String> {
        let Some(password) = &self.password else {
            return Err(ApiError::Client(StatusCode::FORBIDDEN, "admin_disabled"));
        };
        password.check(attempt)?;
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

use reqwest;
use crate::api::config;
use crate::api::http_client;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

/// Default token TTL: 1 hour (3600 seconds)
const DEFAULT_TTL_SECONDS: i64 = 3600;

#[derive(Debug, Clone)]
pub struct AuthToken {
    token: String,
    created_at: DateTime<Utc>,
    /// Time-to-live in seconds. 0 means no expiry.
    ttl_seconds: i64,
}

impl AuthToken {
    /// Create a new token with a specific TTL. Pass 0 for no expiry.
    pub fn new(token: String, ttl_seconds: i64) -> Self {
        Self {
            token,
            created_at: Utc::now(),
            ttl_seconds,
        }
    }

    /// Create a new token with the default TTL (1 hour).
    pub fn with_default_ttl(token: String) -> Self {
        Self::new(token, DEFAULT_TTL_SECONDS)
    }

    /// Get the bearer token string for use in Authorization headers.
    pub fn bearer(&self) -> &str {
        &self.token
    }

    /// Check whether the token has expired. Returns false if TTL is 0 (no expiry).
    pub fn is_expired(&self) -> bool {
        if self.ttl_seconds == 0 {
            return false;
        }
        let elapsed = Utc::now().signed_duration_since(self.created_at);
        elapsed.num_seconds() >= self.ttl_seconds
    }

    /// Return the number of seconds remaining before expiry.
    /// Returns -1 if no TTL is set (no expiry).
    pub fn remaining_seconds(&self) -> i64 {
        if self.ttl_seconds == 0 {
            return -1;
        }
        let elapsed = Utc::now().signed_duration_since(self.created_at).num_seconds();
        let remaining = self.ttl_seconds - elapsed;
        if remaining < 0 { 0 } else { remaining }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLogin {
    pub username: String,
    pub password: String,
}

pub fn login( client: &reqwest::blocking::Client, config: &config::Config, user: &str, pass: &str ) -> Result<AuthToken, String> {
    login_with_ttl(client, config, user, pass, DEFAULT_TTL_SECONDS)
}

fn login_with_ttl( client: &reqwest::blocking::Client, config: &config::Config, user: &str, pass: &str, ttl_seconds: i64 ) -> Result<AuthToken, String> {
    use base64::{Engine as _, engine::general_purpose};

    let b64_user = general_purpose::STANDARD.encode(user);
    let b64_pass = general_purpose::STANDARD.encode(pass);

    let login_data = UserLogin {
        username: b64_user,
        password: b64_pass,
    };

    let uri = config.get_base_uri("auth/login");

    match http_client::with_retry(|| {
        client
            .post(&uri)
            .json::<UserLogin>(&login_data)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<String>() {
                        Ok(token) => {
                            return Ok(AuthToken::new(token, ttl_seconds));
                        }
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect login data"));
                },
                reqwest::StatusCode::UNAUTHORIZED => {
                    return Err(String::from("Invalid credentials"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("User is not allowed to login"));
                },
                _ => {
                    return Err(String::from("Unexpected error response from server"));
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    }
}

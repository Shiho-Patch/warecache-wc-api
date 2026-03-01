use crate::changelog;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use chrono::{DateTime, Utc};


pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, entity_type: Option<&str>, since: Option<DateTime<Utc>>, limit: Option<i32> ) -> Result<Vec<changelog::ChangeLogEntry>, String> {
    let mut uri = config.get_uri("changelog");

    let mut params = Vec::new();
    if let Some(et) = entity_type {
        params.push(format!("entity_type={}", et));
    }
    if let Some(s) = since {
        params.push(format!("since={}", s.to_rfc3339()));
    }
    if let Some(l) = limit {
        params.push(format!("limit={}", l));
    }
    if !params.is_empty() {
        uri = format!("{}?{}", uri, params.join("&"));
    }

    match http_client::with_retry(|| {
        client
            .get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<changelog::ChangeLogEntry>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access changelog")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_since( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, timestamp: DateTime<Utc> ) -> Result<Vec<changelog::ChangeLogEntry>, String> {
    let api_call = format!("changelog/since/{}", timestamp.to_rfc3339());
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client
            .get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<changelog::ChangeLogEntry>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access changelog")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

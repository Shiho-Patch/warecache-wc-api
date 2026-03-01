use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateApiTokenRequest {
    pub label: Option<String>,
    pub expires: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateApiTokenResponse {
    pub token: String,
    pub label: String,
    pub created_at: DateTime<Utc>,
    pub expires: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiTokenInfo {
    pub label: String,
    pub token_type: i32,
    pub created_at: DateTime<Utc>,
    pub expires: Option<DateTime<Utc>>,
    #[serde(default)]
    pub revoked: bool,
    #[serde(default)]
    pub revoked_at: Option<DateTime<Utc>>,
}

impl PartialOrd for ApiTokenInfo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ApiTokenInfo {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.label.cmp(&other.label)
    }
}


pub fn create( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, request: &CreateApiTokenRequest ) -> Result<CreateApiTokenResponse, String> {
    let uri = config.get_uri("tokens");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<CreateApiTokenRequest>(request)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<CreateApiTokenResponse>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create tokens")),
                reqwest::StatusCode::CONFLICT => Err(String::from("Token with this label already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn list( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<ApiTokenInfo>, String> {
    let uri = config.get_uri("tokens");
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<ApiTokenInfo>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to list tokens")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn revoke( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, label: &str ) -> Result<(), String> {
    let api_call = format!("tokens/{}", label);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK | reqwest::StatusCode::NO_CONTENT => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to revoke tokens")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Token not found")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_request_serialize_deserialize() {
        let req = CreateApiTokenRequest {
            label: Some("my-token".into()),
            expires: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        let deser: CreateApiTokenRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req, deser);
    }

    #[test]
    fn create_request_camel_case() {
        let req = CreateApiTokenRequest {
            label: Some("test".into()),
            expires: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        // Should NOT contain snake_case keys
        assert!(!json.contains("_"));
        assert!(json.contains("label"));
    }

    #[test]
    fn create_response_serialize_deserialize() {
        let resp = CreateApiTokenResponse {
            token: "abc123".into(),
            label: "my-token".into(),
            created_at: Utc::now(),
            expires: None,
        };
        let json = serde_json::to_string(&resp).unwrap();
        let deser: CreateApiTokenResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(resp, deser);
    }

    #[test]
    fn create_response_deserialize_from_server_format() {
        let json = r#"{
            "token": "wc_abc123def456",
            "label": "ci-token",
            "createdAt": "2026-01-15T10:30:00Z",
            "expires": null
        }"#;
        let resp: CreateApiTokenResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.token, "wc_abc123def456");
        assert_eq!(resp.label, "ci-token");
        assert!(resp.expires.is_none());
    }

    #[test]
    fn create_response_deserialize_with_expiry() {
        let json = r#"{
            "token": "wc_xyz789",
            "label": "temp-token",
            "createdAt": "2026-01-15T10:30:00Z",
            "expires": "2026-02-15T10:30:00Z"
        }"#;
        let resp: CreateApiTokenResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.label, "temp-token");
        assert!(resp.expires.is_some());
    }

    #[test]
    fn api_token_info_serialize_deserialize() {
        let info = ApiTokenInfo {
            label: "my-token".into(),
            token_type: 0,
            created_at: Utc::now(),
            expires: None,
            revoked: false,
            revoked_at: None,
        };
        let json = serde_json::to_string(&info).unwrap();
        let deser: ApiTokenInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(info, deser);
    }

    #[test]
    fn api_token_info_deserialize_from_server_format() {
        let json = r#"{
            "label": "server-token",
            "tokenType": 0,
            "createdAt": "2026-01-15T10:30:00Z",
            "expires": null
        }"#;
        let info: ApiTokenInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.label, "server-token");
        assert_eq!(info.token_type, 0);
        assert!(info.expires.is_none());
        assert!(!info.revoked);
        assert!(info.revoked_at.is_none());
    }

    #[test]
    fn api_token_info_deserialize_with_revoked_fields() {
        let json = r#"{
            "label": "revoked-token",
            "tokenType": 0,
            "createdAt": "2026-01-15T10:30:00Z",
            "expires": null,
            "revoked": true,
            "revokedAt": "2026-01-20T12:00:00Z"
        }"#;
        let info: ApiTokenInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.label, "revoked-token");
        assert!(info.revoked);
        assert!(info.revoked_at.is_some());
        assert_eq!(info.revoked_at.unwrap().timestamp(), 1768910400);
    }

    #[test]
    fn api_token_info_deserialize_revoked_null_revoked_at() {
        let json = r#"{
            "label": "active-token",
            "tokenType": 0,
            "createdAt": "2026-01-15T10:30:00Z",
            "expires": null,
            "revoked": false,
            "revokedAt": null
        }"#;
        let info: ApiTokenInfo = serde_json::from_str(json).unwrap();
        assert!(!info.revoked);
        assert!(info.revoked_at.is_none());
    }

    #[test]
    fn api_token_info_vec_serialize_deserialize() {
        let tokens = vec![
            ApiTokenInfo { label: "a".into(), token_type: 0, created_at: Utc::now(), expires: None, revoked: false, revoked_at: None },
            ApiTokenInfo { label: "b".into(), token_type: 1, created_at: Utc::now(), expires: None, revoked: true, revoked_at: Some(Utc::now()) },
        ];
        let json = serde_json::to_string(&tokens).unwrap();
        let deser: Vec<ApiTokenInfo> = serde_json::from_str(&json).unwrap();
        assert_eq!(tokens, deser);
    }

    #[test]
    fn api_token_info_ord_sorts_by_label() {
        let c = ApiTokenInfo { label: "charlie".into(), token_type: 0, created_at: Utc::now(), expires: None, revoked: false, revoked_at: None };
        let a = ApiTokenInfo { label: "alpha".into(), token_type: 1, created_at: Utc::now(), expires: None, revoked: false, revoked_at: None };
        let b = ApiTokenInfo { label: "bravo".into(), token_type: 0, created_at: Utc::now(), expires: None, revoked: false, revoked_at: None };

        let mut tokens = vec![c.clone(), a.clone(), b.clone()];
        tokens.sort();
        assert_eq!(tokens[0].label, "alpha");
        assert_eq!(tokens[1].label, "bravo");
        assert_eq!(tokens[2].label, "charlie");
    }
}

use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartType {
    pub id: i32,
    pub name: String,
    pub total: i32,
    #[serde(default)]
    pub parent_id: Option<i32>,
    #[serde(default)]
    pub info_keys: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewPartType {
    pub name: String,
    #[serde(default)]
    pub info_keys: Vec<String>,
}


pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<PartType>, String> {
    let uri = config.get_uri("part_types");
    match http_client::with_retry(|| {
        client
            .get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<PartType>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access part types")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &NewPartType ) -> Result<PartType, String> {
    let uri = config.get_uri("part_types");
    match http_client::with_retry(|| {
        client
            .post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<NewPartType>(ptype)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<PartType>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create part types")),
                reqwest::StatusCode::CONFLICT => Err(String::from("Part type already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<PartType, String> {
    let api_call = format!("part_types/{}", id);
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
                    match response.json::<PartType>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access part type")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Part type does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_info_keys( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<Vec<String>, String> {
    let api_call = format!("part_types/{}/info_keys", id);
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
                    match response.json::<Vec<String>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access part type info keys")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Part type does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<(), String> {
    let api_call = format!("part_types/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client
            .delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete part types")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Part type does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Distributor {
    pub id: i32,
    pub name: String,
    pub plugin: String,
    #[serde(default)]
    pub plugin_enabled: bool,
    #[serde(default)]
    pub last_synced: Option<String>,
    #[serde(default)]
    pub part_types: Vec<String>,
}

impl Eq for Distributor {}

impl Ord for Distributor {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name.cmp(&other.name)
    }
}

impl PartialOrd for Distributor {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewDistributor {
    pub name: String,
    pub plugin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistPart {
    #[serde(default)]
    pub dist_id: i32,
    pub dist_name: String,
    pub dist_pn: String,
    #[serde(default)]
    pub id: i64,
    pub ptype: String,
    #[serde(default)]
    pub ptype_id: i32,
    pub part_ipn: i64,
    pub prices: Vec<PriceBreak>,
    #[serde(default)]
    pub synced: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDistPart {
    pub dist_name: String,
    pub dist_pn: String,
    pub ptype: String,
    pub part_ipn: i64,
    pub prices: Vec<PriceBreak>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceBreak {
    pub price: Decimal,
    pub quantity: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldMap {
    #[serde(default)]
    pub dist_id: i32,
    pub dist_name: String,
    #[serde(default)]
    pub ptype_id: i32,
    pub ptype_name: String,
    pub dist_field_name: String,
    pub wc_field_name: String,
}

impl Eq for FieldMap {}

impl Ord for FieldMap {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.dist_name.cmp(&other.dist_name)
            .then(self.ptype_name.cmp(&other.ptype_name))
            .then(self.dist_field_name.cmp(&other.dist_field_name))
    }
}

impl PartialOrd for FieldMap {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewFieldMap {
    pub ptype: String,
    pub dist_field_name: String,
    pub wc_field_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditDistributor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditFieldMappingRequest {
    pub ptype: String,
    pub dist_field_name: String,
    pub wc_field_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteFieldMapRequest {
    pub ptype: String,
    pub dist_field_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryResult {
    pub ptype_name: String,
    pub ptype_id: i32,
    pub dist_fields: Vec<String>,
    pub wc_fields: Vec<String>,
    pub existing_mappings: std::collections::HashMap<String, String>,
}

impl Eq for DiscoveryResult {}

impl Ord for DiscoveryResult {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ptype_name.cmp(&other.ptype_name)
    }
}

impl PartialOrd for DiscoveryResult {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}


pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<Distributor>, String> {
    let uri = config.get_uri("distributors");
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<Distributor>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access distributors")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist: &NewDistributor ) -> Result<Distributor, String> {
    let uri = config.get_uri("distributors");
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<NewDistributor>(dist)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<Distributor>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create distributors")),
                reqwest::StatusCode::CONFLICT => Err(String::from("Distributor already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<Distributor, String> {
    let api_call = format!("distributors/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Distributor>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access distributor")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<(), String> {
    let api_call = format!("distributors/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete distributors")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn edit( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, edit: &EditDistributor ) -> Result<Distributor, String> {
    let api_call = format!("distributors/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<EditDistributor>(edit)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Distributor>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to edit distributors")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_all_parts( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<Vec<DistPart>, String> {
    let api_call = format!("distributors/{}/parts", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<DistPart>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access distributor parts")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new_part( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, part: &NewDistPart ) -> Result<DistPart, String> {
    let api_call = format!("distributors/{}/parts", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<NewDistPart>(part)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<DistPart>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create distributor parts")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_part( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, part_id: i64 ) -> Result<DistPart, String> {
    let api_call = format!("distributors/{}/parts/{}", id, part_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<DistPart>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access distributor part")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor part does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn rm_part( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, part_id: i64 ) -> Result<(), String> {
    let api_call = format!("distributors/{}/parts/{}", id, part_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete distributor parts")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor part does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_field_mappings( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32 ) -> Result<Vec<FieldMap>, String> {
    let api_call = format!("distributors/{}/field-mappings", dist_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<FieldMap>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access field mappings")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_field_mappings_by_ptype( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32, ptype_id: i32 ) -> Result<Vec<FieldMap>, String> {
    let api_call = format!("distributors/{}/field-mappings/{}", dist_id, ptype_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<FieldMap>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access field mappings")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor or part type does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn create_field_mappings( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32, mappings: &Vec<NewFieldMap> ) -> Result<Vec<FieldMap>, String> {
    let api_call = format!("distributors/{}/field-mappings", dist_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<Vec<NewFieldMap>>(mappings)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<Vec<FieldMap>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create field mappings")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn delete_field_mapping( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32, ptype: &str, dist_field_name: &str ) -> Result<(), String> {
    let api_call = format!("distributors/{}/field-mappings", dist_id);
    let uri = config.get_uri(&api_call);
    let body = DeleteFieldMapRequest {
        ptype: ptype.to_string(),
        dist_field_name: dist_field_name.to_string(),
    };
    match http_client::with_retry(|| {
        client.delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<DeleteFieldMapRequest>(&body)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete field mappings")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Field mapping does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn edit_field_mapping( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32, edit: &EditFieldMappingRequest ) -> Result<FieldMap, String> {
    let api_call = format!("distributors/{}/field-mappings", dist_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<EditFieldMappingRequest>(edit)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<FieldMap>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to edit field mappings")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Field mapping does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn discover_fields( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32 ) -> Result<Vec<DiscoveryResult>, String> {
    let api_call = format!("distributors/{}/discover-fields", dist_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<DiscoveryResult>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to discover fields")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn trigger_sync( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, dist_id: i32 ) -> Result<String, String> {
    let api_call = format!("distributors/{}/sync", dist_id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.text() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error reading response: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to trigger sync")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

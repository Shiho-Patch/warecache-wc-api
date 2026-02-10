use reqwest;
use crate::api::config;
use crate::api::auth;
use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Distributor {
    pub id: i32,
    pub name: String,
    pub plugin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewDistributor {
    pub name: String,
    pub plugin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistPart {
    pub dist_name: String,
    pub dist_pn: String,
    pub ptype: String,
    pub part_ipn: i64,
    pub prices: Vec<PriceBreak>,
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


pub fn get_all( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<Distributor>, String> {
    let uri = config.get_uri("distributors");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn new( config: &config::Config, token: &auth::AuthToken, dist: &NewDistributor ) -> Result<Distributor, String> {
    let uri = config.get_uri("distributors");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<NewDistributor>(dist)
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get( config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<Distributor, String> {
    let api_call = format!("distributors/{}", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn rm( config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<(), String> {
    let api_call = format!("distributors/{}", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete distributors")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_all_parts( config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<Vec<DistPart>, String> {
    let api_call = format!("distributors/{}/parts", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn new_part( config: &config::Config, token: &auth::AuthToken, name: &str, part: &NewDistPart ) -> Result<DistPart, String> {
    let api_call = format!("distributors/{}/parts", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<NewDistPart>(part)
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_part( config: &config::Config, token: &auth::AuthToken, name: &str, part_id: i64 ) -> Result<DistPart, String> {
    let api_call = format!("distributors/{}/parts/{}", name, part_id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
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
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn rm_part( config: &config::Config, token: &auth::AuthToken, name: &str, part_id: i64 ) -> Result<(), String> {
    let api_call = format!("distributors/{}/parts/{}", name, part_id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete distributor parts")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Distributor part does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

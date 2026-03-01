use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorType {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewSensorType {
    pub name: String,
}


pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<SensorType>, String> {
    let uri = config.get_uri("sensor_types");
    match http_client::with_retry(|| {
        client
            .get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<SensorType>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access sensor types")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, stype: &NewSensorType ) -> Result<SensorType, String> {
    let uri = config.get_uri("sensor_types");
    match http_client::with_retry(|| {
        client
            .post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<NewSensorType>(stype)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<SensorType>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create sensor types")),
                reqwest::StatusCode::CONFLICT => Err(String::from("Sensor type already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<SensorType, String> {
    let api_call = format!("sensor_types/{}", id);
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
                    match response.json::<SensorType>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access sensor type")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Sensor type does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<(), String> {
    let api_call = format!("sensor_types/{}", id);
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
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete sensor types")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Sensor type does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

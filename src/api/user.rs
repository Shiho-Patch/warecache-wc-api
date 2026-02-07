use reqwest;
use crate::api::config;
use crate::api::auth;
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UserRole {
    GuestRole,
    DefaultRole,
    AdminRole,
    NumRoles,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub role: UserRole,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub passwd: String,
    pub role: UserRole,
}


pub fn new( config: &config::Config, token: &auth::AuthToken, user: &NewUser ) -> Result<User, String> {
    let uri = config.get_uri("users");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<NewUser>(user)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<User>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create users")),
                reqwest::StatusCode::CONFLICT => Err(String::from("User already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get( config: &config::Config, token: &auth::AuthToken, username: &str ) -> Result<User, String> {
    let api_call = format!("users/{}", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<User>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access user")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn update_role( config: &config::Config, token: &auth::AuthToken, username: &str, role: i32 ) -> Result<(), String> {
    let api_call = format!("users/{}/role", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<i32>(&role)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to update user roles")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

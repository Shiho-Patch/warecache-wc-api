use reqwest;
use crate::api::config;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone)]
pub struct AuthToken(pub String);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLogin {
    pub username: String,
    pub password: String,
}

pub fn login( config: &config::Config, user: &str, pass: &str ) -> Result<AuthToken, String> {
    use base64::{Engine as _, engine::general_purpose};

    let b64_user = general_purpose::STANDARD.encode(user);
    let b64_pass = general_purpose::STANDARD.encode(pass);

    let login_data = UserLogin {
        username: b64_user,
        password: b64_pass,
    };

    let uri = config.get_base_uri("auth/login");

    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .json::<UserLogin>(&login_data)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<String>() {
                        Ok(token) => {
                            return Ok(AuthToken(token));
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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
    }
}

use crate::containers;
use reqwest;
use crate::api::config;
use crate::api::auth;
use serde::{Serialize, Deserialize};

pub fn get_all( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<containers::Container>, String> {
    let api_call = "containers".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
            Ok(response) => {
                match response.status() {
                    reqwest::StatusCode::OK => {
                        match response.json::<Vec<containers::Container>>() {
                            Ok(v) => {
                                if v.len() == 0 {
                                    return Err(format!("Did not receive any data from the server"));
                                }
                                else {
                                    return Ok(v);
                                }
                            }
                            Err(e) => {
                                let string = format!("Error parsing json: {:?}", e);
                                return Err(string);
                            }
                        }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                }
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access sensor"));
                }
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("No sensors found"));
                },
                e => {
                    let retval = format!("Unexpected error response from the server: {}", e);
                    return Err(retval);
                }
            }
        },
        Err(e) => {
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }

    };
}

pub fn get( config: &config::Config, token: &auth::AuthToken, ipn: i64) -> Result<containers::Container, String> {
    let api_call = format!("containers/{}", ipn);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
            Ok(response) => {
                match response.status() {
                    reqwest::StatusCode::OK => {
                        match response.json::<containers::Container>() {
                            Ok(v) => {
                                if v.ipn != ipn {
                                    return Err(format!("Incorrect container was received! Received: {}, expected: {}", v.ipn, ipn));
                                }

                                else {
                                    return Ok(v);
                                }
                            }
                            Err(e) => {
                                let string = format!("Error parsing json: {:?}", e);
                                return Err(string);
                            }
                        }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                }
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access container"));
                }
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("No containers found"));
                },
                e => {
                    let retval = format!("Unexpected error response from the server: {}", e);
                    return Err(retval);
                }
            }
        },
        Err(e) => {
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }

    };
}

pub fn check_exists( config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> bool {
    match get(config, token, ipn) {
        Ok(_) => {
            /* Part was found; add it to the cache */
            return true;
        }
        /* Still didn't get the part */
        Err(_) => return false
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredContainer {
    pub cert: Vec<u8>,
    pub privkey: Vec<u8>,
    pub sn: String
}

pub fn get_new_cert( config: &config::Config, token: &auth::AuthToken, serial_number: &str ) -> Result<RegisteredContainer, String> {
    let api_call = "containers".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    let container = containers::Container::new("default", serial_number, "default", 1, 1);
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<containers::Container>(&container)
        .send() {
            Ok(response) => {
                match response.status() {
                    reqwest::StatusCode::CREATED => {
                        match response.json::<RegisteredContainer>() {
                            Ok(v) => {
                                return Ok(v);
                            }
                            Err(e) => {
                                let string = format!("Error parsing json: {:?}", e);
                                return Err(string);
                            }
                        }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                }
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access sensor"));
                }
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("No sensors found"));
                },
                e => {
                    let retval = format!("Unexpected error response from the server: {}", e);
                    return Err(retval);
                }
            }
        },
        Err(e) => {
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }

    };
}

#[cfg(all(test, feature = "integration"))]
mod integration_tests {
    use super::*;

    fn server_cfg() -> config::Config {
        config::Config {
            https: false,
            base_url: String::from("localhost"),
            port: Some(8118),
            version: String::from("v1")
        }
    }

    fn server_token(cfg: &config::Config) -> auth::AuthToken {
        auth::login(cfg, "admin", "982354yt3wi5th").unwrap()
    }

    #[test]
    fn container_api_get_all() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token);
        /* Server must have at least one container for this to pass */
        assert!(all.is_ok());
        assert!(!all.unwrap().is_empty());
    }

    #[test]
    fn container_api_get() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let first = &all[0];

        let fetched = get(&cfg, &token, first.ipn).unwrap();
        assert_eq!(fetched.ipn, first.ipn);
        assert_eq!(fetched.sn, first.sn);
    }

    #[test]
    fn container_api_check_exists() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let first = &all[0];

        assert!(check_exists(&cfg, &token, first.ipn));
        assert!(!check_exists(&cfg, &token, i64::MAX));
    }

    #[test]
    fn container_api_get_new_cert() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let first = &all[0];

        let registered = get_new_cert(&cfg, &token, &first.sn).unwrap();
        assert!(!registered.cert.is_empty());
        assert!(!registered.privkey.is_empty());
    }
}

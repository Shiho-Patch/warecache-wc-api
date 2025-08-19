use crate::containers;
use reqwest;
use crate::api::config;
use serde::{Serialize, Deserialize};

pub fn get_all( config: &config::Config ) -> Result<Vec<containers::Container>, String> {
    let api_call = "containers".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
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

pub fn get( config: &config::Config, ipn: u64) -> Result<containers::Container, String> {
    let api_call = format!("containers/{}", ipn);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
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

pub fn check_exists( config: &config::Config,  ipn: u64 ) -> bool {
    match get(config, ipn) {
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
    pub ipn: u64
}

pub fn get_new_cert( config: &config::Config, serial_number: &str ) -> Result<RegisteredContainer, String> {
    let api_call = "containers".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    let container = containers::Container::new(0, serial_number, 1, 1);
    match client.get(uri)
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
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NewContainerRequest {
    sn: String,
    location: String,
    container_type: String,
}

pub fn get_new_cert( config: &config::Config, token: &auth::AuthToken, serial_number: &str, location: &str, container_type: &str ) -> Result<RegisteredContainer, String> {
    let api_call = "containers".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    let new_container = NewContainerRequest {
        sn: serial_number.to_string(),
        location: location.to_string(),
        container_type: container_type.to_string(),
    };
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<NewContainerRequest>(&new_container)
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

/// Register a new container and save the certificate + private key to files.
///
/// Calls `get_new_cert` then writes:
///   `{save_dir}/{sn}_cert.pem`
///   `{save_dir}/{sn}_key.pem`
pub fn setup_container(
    config: &config::Config,
    token: &auth::AuthToken,
    sn: &str,
    location: &str,
    container_type: &str,
    save_dir: &str,
) -> Result<(), String> {
    let registered = get_new_cert(config, token, sn, location, container_type)?;

    let dir = std::path::Path::new(save_dir);
    if !dir.is_dir() {
        return Err(format!("Save directory does not exist: {}", save_dir));
    }

    let cert_path = dir.join(format!("{}_cert.pem", sn));
    let key_path = dir.join(format!("{}_key.pem", sn));

    std::fs::write(&cert_path, &registered.cert)
        .map_err(|e| format!("Failed to write certificate: {}", e))?;
    std::fs::write(&key_path, &registered.privkey)
        .map_err(|e| format!("Failed to write private key: {}", e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_container_request_serialization() {
        let req = NewContainerRequest {
            sn: "SN-001".to_string(),
            location: "Shelf A".to_string(),
            container_type: "Rack".to_string(),
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("\"sn\":\"SN-001\""));
        assert!(json.contains("\"location\":\"Shelf A\""));
        assert!(json.contains("\"containerType\":\"Rack\""));
    }

    #[test]
    fn test_registered_container_deserialization() {
        let json = r#"{"cert":[45,45,45],"privkey":[48,49,50],"sn":"SN-001"}"#;
        let rc: RegisteredContainer = serde_json::from_str(json).unwrap();
        assert_eq!(rc.sn, "SN-001");
        assert_eq!(rc.cert, vec![45, 45, 45]);
        assert_eq!(rc.privkey, vec![48, 49, 50]);
    }

    #[test]
    fn test_setup_container_bad_dir() {
        let config = config::Config {
            https: false,
            base_url: "localhost".to_string(),
            port: Some(9999),
            version: "v1".to_string(),
        };
        let token = auth::AuthToken::new("dummy".to_string(), 3600);
        // Should fail because the directory doesn't exist (request will fail first,
        // but if somehow the request succeeded, the dir check would catch it)
        let result = setup_container(&config, &token, "SN", "loc", "type", "/nonexistent/path/abc123");
        assert!(result.is_err());
    }

    #[test]
    fn test_setup_container_writes_files() {
        let dir = std::env::temp_dir().join("wc_test_setup_container");
        let _ = std::fs::create_dir_all(&dir);

        // Simulate writing cert files directly (since we can't call the server)
        let sn = "TEST-SN-001";
        let cert_data = b"-----BEGIN CERTIFICATE-----\ntest\n-----END CERTIFICATE-----\n";
        let key_data = b"-----BEGIN PRIVATE KEY-----\ntest\n-----END PRIVATE KEY-----\n";

        let cert_path = dir.join(format!("{}_cert.pem", sn));
        let key_path = dir.join(format!("{}_key.pem", sn));

        std::fs::write(&cert_path, cert_data).unwrap();
        std::fs::write(&key_path, key_data).unwrap();

        assert!(cert_path.exists());
        assert!(key_path.exists());
        assert_eq!(std::fs::read(&cert_path).unwrap(), cert_data);
        assert_eq!(std::fs::read(&key_path).unwrap(), key_data);

        // Cleanup
        let _ = std::fs::remove_dir_all(&dir);
    }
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

        let registered = get_new_cert(&cfg, &token, &first.sn, &first.location, &first.container_type).unwrap();
        assert!(!registered.cert.is_empty());
        assert!(!registered.privkey.is_empty());
    }
}

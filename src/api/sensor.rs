use crate::sensors;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;

pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<sensors::Sensor>, String> {
    let api_call = "sensors".to_string();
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
                        match response.json::<Vec<sensors::Sensor>>() {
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
            return Err(e);
        }

    };
}

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, serial_number: &str) -> Result<sensors::Sensor, String> {
    let api_call = format!("sensors/{}", serial_number);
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
                        match response.json::<sensors::Sensor>() {
                            Ok(v) => {
                                if v.serial != serial_number {
                                    return Err(format!("Incorrect sensor was received! Received: {}, expected: {}", v.serial, serial_number));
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
            return Err(e);
        }

    };
}

pub fn register(client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, sn: &str, ptype: &str, part_ipn: i64, quantity: Option<i64>) -> Result<sensors::Sensor, String> {
    let part = sensors::SensorPartRegister {
        ptype: ptype.to_string(),
        ipn: part_ipn,
        q: quantity
    };
    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client
            .post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<sensors::SensorPartRegister>(&part)
            .send()
    }) {

        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<sensors::Sensor>() {
                        Ok(v) => {
                            return Ok(v)
                        },
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to register sensors"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Sensor may exist, but was not able to be edited"));
                },
                _ => {
                    return Err(String::from("Unexpected error response from server"));
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}

pub fn unregister(client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, sn: &str) -> Result<sensors::Sensor, String> {
    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client
            .put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<str>(sn)
            .send()
    }) {

        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<sensors::Sensor>() {
                        Ok(v) => {
                            return Ok(v)
                        },
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to unregister sensors"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Sensor may exist, but was not able to be edited"));
                },
                _ => {
                    return Err(String::from("Unexpected error response from server"));
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}

pub fn reset(client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, sn: &str) -> Result<sensors::Sensor, String> {

    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client
            .delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {

        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<sensors::Sensor>() {
                        Ok(v) => {
                            return Ok(v)
                        },
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to register sensors"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Sensor may exist, but was not able to be edited"));
                },
                _ => {
                    return Err(String::from("Unexpected error response from server"));
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}


pub fn get_many( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, sns: &[String] ) -> Result<super::batch::BatchResponse<sensors::Sensor, String>, String> {
    let uri = config.get_uri("sensors/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&sns)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<sensors::Sensor, String>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access sensors")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn check_exists( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, sn: &str) -> bool {
    match get(client, config, token, sn) {
        Ok(_) => {
            /* sensor was found; add it to the cache */
            return true;
        }
        /* Still didn't get the sensor */
        Err(_) => return false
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
    fn sensor_api_get_all() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token);
        /* Server must have at least one sensor for this to pass */
        assert!(all.is_ok());
        assert!(!all.unwrap().is_empty());
    }

    #[test]
    fn sensor_api_get() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let first = &all[0];

        let fetched = get(&cfg, &token, &first.serial).unwrap();
        assert_eq!(fetched.serial, first.serial);
    }

    #[test]
    fn sensor_api_register_unregister() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let sensor = &all[0];

        /* Register sensor with a part */
        let registered = register(&cfg, &token, &sensor.serial, "resistor", 1, Some(100)).unwrap();
        assert_eq!(registered.serial, sensor.serial);
        assert_eq!(registered.part_type, Some("resistor".to_string()));
        assert_eq!(registered.part_ipn, Some(1));

        /* Unregister the sensor */
        let unregistered = unregister(&cfg, &token, &sensor.serial).unwrap();
        assert_eq!(unregistered.serial, sensor.serial);
    }

    #[test]
    fn sensor_api_reset() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let sensor = &all[0];

        /* Register first so there is something to reset */
        let _ = register(&cfg, &token, &sensor.serial, "resistor", 1, Some(50));

        let reset_sensor = reset(&cfg, &token, &sensor.serial).unwrap();
        assert_eq!(reset_sensor.serial, sensor.serial);
    }

    #[test]
    fn sensor_api_check_exists() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let all = get_all(&cfg, &token).unwrap();
        let sensor = &all[0];

        assert!(check_exists(&cfg, &token, &sensor.serial));
        assert!(!check_exists(&cfg, &token, "bogus-serial-99999"));
    }
}

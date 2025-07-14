use crate::sensors;
use reqwest;
use crate::api::config;

pub fn get_all( config: &config::Config ) -> Result<Vec<sensors::Sensor>, String> {
    let api_call = "sensors".to_string();
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
            
    };
}

pub fn get( config: &config::Config, serial_number: &str) -> Result<sensors::Sensor, String> {
    let api_call = format!("sensors/{}", serial_number);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
            
    };
}

pub fn register(config: &config::Config, sn: &str, ptype: &str, part_ipn: u64, quantity: Option<u64>) -> Result<sensors::Sensor, String> {
    let part = sensors::SensorPartRegister {
        ptype: ptype.to_string(),
        ipn: part_ipn,
        q: quantity
    };
    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .json::<sensors::SensorPartRegister>(&part)
        .send() {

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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
    };
}

pub fn unregister(config: &config::Config, sn: &str) -> Result<sensors::Sensor, String> {
    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        .json::<str>(sn)
        .send() {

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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
    };
}

pub fn reset(config: &config::Config, sn: &str) -> Result<sensors::Sensor, String> {

    let api_call = format!("sensors/{}", sn);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .send() {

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
            let retval = format!("Error with connecting to server: {}", e.to_string());
            return Err(retval);
        }
    };
}


pub fn check_exists( config: &config::Config, sn: &str) -> bool {
    match get(config, sn) {
        Ok(_) => {
            /* sensor was found; add it to the cache */
            return true;
        }
        /* Still didn't get the sensor */
        Err(_) => return false
    }
}


/* Can't use since there's no way to create a sensor from the client side, only edit */
// #[cfg(test)]
// mod tests{
//     use super::*;

//     #[test]
//     fn sensor_api() {
//         let server_cfg = config::Config {
//             https: false,
//             base_url: String::from("localhost"),
//             port: Some(8118),
//             version: String::from("v1")
//         };

//         let mock_sensor = sensors::mock_sensor();

//         /*  */        
//     }
// }
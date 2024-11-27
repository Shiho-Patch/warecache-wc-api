use crate::parts;
use reqwest;
use crate::api::config;


pub fn new( config: &config::Config, part: &parts::Part ) -> Result<parts::Part, String> {
    let ptype = part.ptype.clone();
    let newpart: parts::NewPart = part.clone().into();
    //let json = newpart.to_json();

    let api_call = format!("parts/{}", ptype);
    let uri = config.get_uri(&api_call);


    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<parts::NewPart>(&newpart)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<u64>() {
                        Ok(v) => {
                            let mut tmp = part.clone();
                            tmp.ipn = v;
                            return Ok(tmp);
                        }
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
                    return Err(String::from("Client user is not allowed to create new parts"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Part already exists"));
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

pub fn get( config: &config::Config, ptype: &str,  ipn: u64 ) -> Result<parts::Part, String> {

    let api_call = format!("parts/{}/{}", ptype, ipn);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<parts::Part>() {
                        Ok(v) => {
                            if v.ipn != ipn {
                                return Err(format!("Incorrect part was received! Received ipn: {}, expected: {}", v.ipn, ipn));
                            }
                            else if v.ptype != ptype {
                                return Err(format!("Incorrect part type received! Received ptype: {}, expected: {}", v.ptype, ptype));
                            }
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
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access part"));
                },
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("Part does not exist"));
                },
                e => {
                    let retval = format!("Unexpected error response from server: {}", e);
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

pub fn get_all( config: &config::Config, ptype: &str ) -> Result<Vec<parts::Part>, String> {

    let api_call = format!("parts/{}", ptype);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<Vec<parts::Part>>() {
                        Ok(v) => {
                            // if v[0].ptype != ptype {
                            //     return Err(format!("Incorrect part type received! Received ptype: {}, expected: {}", v[0].ptype, ptype));
                            // }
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
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access part"));
                },
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("No parts found"));
                },
                e => {
                    let retval = format!("Unexpected error response from server: {}", e);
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

pub fn get_all_ptypes( config: &config::Config ) -> Result<Vec<String>, String> {

    let uri = config.get_uri("parts");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<Vec<String>>() {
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
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to access part"));
                },
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("No part types exist"));
                },
                e => {
                    let retval = format!("Unexpected error response from server: {}", e);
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

pub fn edit( config: &config::Config, part: &parts::Part ) -> Result<bool, String> {
    let ptype = part.ptype.clone();
    //let json = newpart.to_json();

    let api_call = format!("parts/{}", ptype);
    let uri = config.get_uri(&api_call);


    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<parts::Part>(&part)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<parts::Part>() {
                        Ok(v) => {
                            return Ok(v == *part);
                        }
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
                    return Err(String::from("Client user is not allowed to create new parts"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Part may exist, but was not able to be edited"));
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

pub fn rm( config: &config::Config, ptype: &str,  ipn: u64 ) -> Result<(), String> {

    let api_call = format!("parts/{}/{}", ptype, ipn);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<u64>() {
                        Ok(v) => {
                            if v != ipn {
                                return Err(format!("Incorrect part was deleted! Received ipn: {}, expected: {}", v, ipn));
                            }
                            return Ok(());
                        }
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
                    return Err(String::from("Client user is not allowed to delete parts"));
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

pub fn check_exists( config: &config::Config, ptype: &str,  ipn: u64 ) -> bool {
    match get(config, ptype, ipn) {
        Ok(_) => {
            /* Part was found; add it to the cache */
            return true;
        }
        /* Still didn't get the part */
        Err(_) => return false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_api() {
        let server_cfg = config::Config {
            https: false,
            base_url: String::from("localhost"),
            port: Some(8118),
            version: String::from("v1")
        };

        let mock_part = parts::mock_part();

        /* Create new part */
        let dut_new = new(&server_cfg, &mock_part.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_part.ipn);
        assert_eq!(dut_new.ptype, mock_part.ptype);
        assert_eq!(dut_new.mfg, mock_part.mfg);
        assert_eq!(dut_new.mpn, mock_part.mpn);
        assert_eq!(dut_new.status, mock_part.status);
        assert_eq!(dut_new.info, mock_part.info);
        assert_eq!(dut_new.inv, mock_part.inv);
        assert_eq!(dut_new.dist, mock_part.dist);

        /* Get part from database */
        let dut_get = get(&server_cfg, &dut_new.ptype, dut_new.ipn ).unwrap();

        assert_eq!(dut_get, dut_new);

        /* Remove part from database */
        let rm_retval = rm(&server_cfg, &dut_new.ptype, dut_new.ipn).unwrap();

        assert_eq!((), rm_retval);

        /* Try to get part, should get 404 */
        match get(&server_cfg, &dut_new.ptype, dut_new.ipn ) {
            Ok(_) => {
                panic!("Part should not exist");
            },
            Err(e) => {
                assert_eq!(e, String::from("Part does not exist"));
            }
        };
    }
    
}
use crate::boms;
use reqwest;
use crate::api::config;


pub fn new( config: &config::Config, bom: &boms::Bom ) -> Result<boms::Bom, String> {
    let newbom: boms::NewBom = bom.clone().into();

    let uri = config.get_uri("boms");

    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<boms::NewBom>(&newbom)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<u64>() {
                        Ok(v) => {
                            let mut tmp = bom.clone();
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
                    return Err(String::from("Bom already exists"));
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

pub fn get( config: &config::Config, ipn: u64 ) -> Result<boms::Bom, String> {

    let api_call = format!("boms/{}", ipn);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<boms::Bom>() {
                        Ok(v) => {
                            if v.ipn != ipn {
                                return Err(format!("Incorrect bom was received! Received ipn: {}, expected: {}", v.ipn, ipn));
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

pub fn get_all( config: &config::Config) -> Result<Vec<boms::Bom>, String> {

    let uri = config.get_uri("boms");

    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<Vec<boms::Bom>>() {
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

pub fn edit( config: &config::Config, bom: &boms::Bom ) -> Result<bool, String> {
    let newbom: boms::NewBom = bom.clone().into();

    let uri = config.get_uri("boms");

    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<boms::NewBom>(&newbom)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<u64>() {
                        Ok(v) => {
                            let mut tmp = bom.clone();
                            tmp.ipn = v;
                            return Ok(tmp == *bom);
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
                    return Err(String::from("Bom already exists"));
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

pub fn rm( config: &config::Config, ipn: u64 ) -> Result<(), String> {

    let api_call = format!("boms/{}", ipn);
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
                                return Err(format!("Incorrect bom was deleted! Received ipn: {}, expected: {}", v, ipn));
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
                    return Err(String::from("Client user is not allowed to delete boms"));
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

pub fn new_version( config: &config::Config, bom: &boms::BomVersion, ipn: u64 ) -> Result<boms::Bom, String> {

    let version = bom.version.clone();

    let api_call = format!("boms/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<boms::BomVersion>(&bom)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<boms::Bom>() {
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
                    return Err(String::from("Client user is not allowed to create new bom versions"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Bom already exists"));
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

pub fn rm_version( config: &config::Config, ipn: u64, version: &str ) -> Result<boms::Bom, String> {

    let api_call = format!("boms/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<boms::Bom>() {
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
                    return Err(String::from("Client user is not allowed to delete bom versions"));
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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bom_api() {
        let server_cfg = config::Config {
            https: false,
            base_url: String::from("localhost"),
            port: Some(8118),
            version: String::from("v1")
        };

        let mock_bom = boms::mock_bom();

        /* Create new project */
        let dut_new = new(&server_cfg, &mock_bom.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_bom.ipn);
        assert_eq!(dut_new.name, mock_bom.name);
        assert_eq!(dut_new.time_created, mock_bom.time_created);
        assert_eq!(dut_new.time_mod, mock_bom.time_mod);
        assert_eq!(dut_new.versions, mock_bom.versions);

        /* Get part from database */
        let dut_get = get(&server_cfg, dut_new.ipn ).unwrap();

        assert_eq!(dut_get, dut_new);

        /* Remove part from database */
        let rm_retval = rm(&server_cfg, dut_new.ipn).unwrap();

        assert_eq!((), rm_retval);

        /* Try to get project, should get 404 */
        match get(&server_cfg, dut_new.ipn ) {
            Ok(_) => {
                panic!("Part should not exist");
            },
            Err(e) => {
                assert_eq!(e, String::from("Part does not exist"));
            }
        };
    }
    
}
use crate::prjs;
use reqwest;
use crate::api::config;


pub fn new( config: &config::Config, prj: prjs::Prj ) -> Result<prjs::Prj, String> {
    let newprj: prjs::NewPrj = prj.clone().into();
    //let json = newpart.to_json();

    let uri = config.get_uri("prjs");


    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        //.header(reqwest::header::CONTENT_TYPE, reqwest::header::HeaderValue::from_static("application/json"))
        .json::<prjs::NewPrj>(&newprj)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<u64>() {
                        Ok(v) => {
                            let mut tmp = prj.clone();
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
                    return Err(String::from("Client user is not allowed to create new projects"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Project already exists"));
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

pub fn get( config: &config::Config, ipn: u64 ) -> Result<prjs::Prj, String> {

    let api_call = format!("prjs/{}", ipn);
    let uri = config.get_uri(&api_call);

    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<prjs::Prj>() {
                        Ok(v) => {
                            if v.ipn != ipn {
                                return Err(format!("Incorrect project was received! Received ipn: {}, expected: {}", v.ipn, ipn));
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
                    return Err(String::from("Client user is not allowed to access project"));
                },
                reqwest::StatusCode::NOT_FOUND => {
                    return Err(String::from("Project does not exist"));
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

pub fn rm( config: &config::Config, ipn: u64 ) -> Result<(), String> {

    let api_call = format!("prjs/{}", ipn);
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
                                return Err(format!("Incorrect project was deleted! Received ipn: {}, expected: {}", v, ipn));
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
                    return Err(String::from("Client user is not allowed to delete projects"));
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
    fn prj_api() {
        let server_cfg = config::Config {
            https: false,
            base_url: String::from("localhost"),
            port: Some(8118),
            version: String::from("v1")
        };

        let mock_prj = prjs::mock_prj();

        /* Create new project */
        let dut_new = new(&server_cfg, mock_prj.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_prj.ipn);
        assert_eq!(dut_new.name, mock_prj.name);
        assert_eq!(dut_new.pn, mock_prj.pn);
        assert_eq!(dut_new.time_created, mock_prj.time_created);
        assert_eq!(dut_new.time_mod, mock_prj.time_mod);
        assert_eq!(dut_new.versions, mock_prj.versions);

        /* Get part from database */
        let dut_get = get(&server_cfg, dut_new.ipn ).unwrap();

        assert_eq!(dut_get, dut_new);

        /* Remove part from database */
        let rm_retval = rm(&server_cfg, dut_new.ipn).unwrap();

        assert_eq!((), rm_retval);

        /* Try to get project, should get 404 */
        match get(&server_cfg, dut_new.ipn ) {
            Ok(_) => {
                panic!("Project should not exist");
            },
            Err(e) => {
                assert_eq!(e, String::from("Project does not exist"));
            }
        };
    }
    
}
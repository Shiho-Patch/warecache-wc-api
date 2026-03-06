use crate::parts;
use crate::parts::history;
use crate::api::distributor;
use crate::api::part_type;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;
use serde_json;


pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, part: &parts::Part ) -> Result<parts::Part, String> {
    let ptype = part.ptype.clone();
    let newpart: parts::NewPart = part.clone().into();
    //let json = newpart.to_json();

    let api_call = format!("parts/{}", ptype);
    let uri = config.get_uri(&api_call);

    eprintln!("[wc-api] POST {} payload: {}", api_call,
        serde_json::to_string(&newpart).unwrap_or_else(|e| format!("(serialize error: {})", e)));

    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<parts::NewPart>(&newpart)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Server returns the full created part */
                    match response.json::<parts::Part>() {
                        Ok(p) => {
                            return Ok(p);
                        }
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    let body = response.text().unwrap_or_default();
                    eprintln!("[wc-api] Server 400 response body: {}", body);
                    return Err(format!("Server rejected part data (400): {}", body));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to create new parts"));
                },
                reqwest::StatusCode::CONFLICT => {
                    /* Server returns the existing part on conflict */
                    match response.json::<parts::Part>() {
                        Ok(existing) => {
                            return Ok(existing);
                        }
                        Err(e) => {
                            return Err(format!("Part already exists but server failed to return existing part: {}", e));
                        }
                    }
                },
                reqwest::StatusCode::UNPROCESSABLE_ENTITY => {
                    let body = response.text().unwrap_or_default();
                    return Err(format!("Part exists under a different type: {}", body));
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

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str,  ipn: i64 ) -> Result<parts::Part, String> {

    let api_call = format!("parts/{}/{}", ptype, ipn);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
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
            return Err(e);
        }
    };
}

pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str ) -> Result<Vec<parts::Part>, String> {

    let api_call = format!("parts/{}", ptype);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<Vec<parts::Part>>() {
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
                    return Err(String::from("No parts found"));
                },
                e => {
                    let retval = format!("Unexpected error response from server: {}", e);
                    return Err(retval);
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}

pub fn get_all_ptypes( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<String>, String> {

    let uri = config.get_uri("part_types");
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<part_type::PartType>>() {
                        Ok(v) => {
                            let names: Vec<String> = v.into_iter().map(|pt| pt.name).collect();
                            return Ok(names);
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
                    return Err(String::from("Client user is not allowed to access part types"));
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
            return Err(e);
        }
    };
}

pub fn edit( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, part: &parts::Part ) -> Result<bool, String> {
    let ptype = part.ptype.clone();
    let newpart: parts::NewPart = part.clone().into();

    let api_call = format!("parts/{}/{}", ptype, part.ipn);
    let uri = config.get_uri(&api_call);


    match http_client::with_retry(|| {
        client.put(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<parts::NewPart>(&newpart)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    return Ok(true);
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to edit parts"));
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
            return Err(e);
        }
    };
}

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str,  ipn: i64 ) -> Result<(), String> {

    let api_call = format!("parts/{}/{}", ptype, ipn);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Able to get the new IPN; add to part and return */
                    match response.json::<i64>() {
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
            return Err(e);
        }
    };
}

pub fn get_many( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ids: &[(String, i64)] ) -> Result<super::batch::BatchResponse<parts::Part, (String, i64)>, String> {
    let uri = config.get_uri("parts/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ids)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<parts::Part, (String, i64)>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access parts")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn check_exists( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str,  ipn: i64 ) -> bool {
    match get(client, config, token, ptype, ipn) {
        Ok(_) => {
            /* Part was found; add it to the cache */
            return true;
        }
        /* Still didn't get the part */
        Err(_) => return false
    }
}

pub fn search_by_mpn( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, mpn: &str ) -> Result<Vec<parts::Part>, String> {
    let api_call = format!("parts/search/{}", mpn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<parts::Part>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to search parts")),
                reqwest::StatusCode::NOT_FOUND => Ok(Vec::new()),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_distributors( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str, ipn: i64 ) -> Result<Vec<distributor::DistPart>, String> {
    let api_call = format!("parts/{}/{}/distributors", ptype, ipn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<distributor::DistPart>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access part distributors")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Part does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_stock_history( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ptype: &str, ipn: i64 ) -> Result<history::PartStockHistory, String> {
    let api_call = format!("parts/{}/{}/history", ptype, ipn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<history::PartStockHistory>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access stock history")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Part does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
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
    fn part_api() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let mock_part = parts::mock_part();

        /* Create new part */
        let dut_new = new(&cfg, &token, &mock_part.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_part.ipn);
        assert_eq!(dut_new.ptype, mock_part.ptype);
        assert_eq!(dut_new.mfg, mock_part.mfg);
        assert_eq!(dut_new.mpn, mock_part.mpn);
        assert_eq!(dut_new.lifecycle, mock_part.lifecycle);
        assert_eq!(dut_new.info, mock_part.info);
        assert_eq!(dut_new.dist, mock_part.dist);

        /* Get part from database */
        let dut_get = get(&cfg, &token, &dut_new.ptype, dut_new.ipn ).unwrap();
        assert_eq!(dut_get, dut_new);

        /* Remove part from database */
        let rm_retval = rm(&cfg, &token, &dut_new.ptype, dut_new.ipn).unwrap();
        assert_eq!((), rm_retval);

        /* Try to get part, should get 404 */
        match get(&cfg, &token, &dut_new.ptype, dut_new.ipn ) {
            Ok(_) => panic!("Part should not exist"),
            Err(e) => assert_eq!(e, String::from("Part does not exist")),
        };
    }

    #[test]
    fn part_api_get_all() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p1 = parts::mock_part();
        let mut p2 = parts::mock_part();
        p2.mpn = String::from("OP07CDR-ALT");

        let created1 = new(&cfg, &token, &p1).unwrap();
        let created2 = new(&cfg, &token, &p2).unwrap();

        let all = get_all(&cfg, &token, &created1.ptype).unwrap();
        assert!(all.iter().any(|p| p.ipn == created1.ipn));
        assert!(all.iter().any(|p| p.ipn == created2.ipn));

        /* Clean up */
        rm(&cfg, &token, &created1.ptype, created1.ipn).unwrap();
        rm(&cfg, &token, &created2.ptype, created2.ipn).unwrap();
    }

    #[test]
    fn part_api_get_all_ptypes() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = parts::mock_part();
        let created = new(&cfg, &token, &p).unwrap();

        let ptypes = get_all_ptypes(&cfg, &token).unwrap();
        assert!(ptypes.contains(&created.ptype));

        rm(&cfg, &token, &created.ptype, created.ipn).unwrap();
    }

    #[test]
    fn part_api_edit() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = parts::mock_part();
        let mut created = new(&cfg, &token, &p).unwrap();

        created.mpn = String::from("OP07CDR-EDITED");
        let edit_result = edit(&cfg, &token, &created);
        assert!(edit_result.is_ok());

        let fetched = get(&cfg, &token, &created.ptype, created.ipn).unwrap();
        assert_eq!(fetched.mpn, "OP07CDR-EDITED");

        rm(&cfg, &token, &created.ptype, created.ipn).unwrap();
    }

    #[test]
    fn part_api_check_exists() {
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = parts::mock_part();
        let created = new(&cfg, &token, &p).unwrap();

        assert!(check_exists(&cfg, &token, &created.ptype, created.ipn));

        rm(&cfg, &token, &created.ptype, created.ipn).unwrap();

        assert!(!check_exists(&cfg, &token, &created.ptype, created.ipn));
    }
}

use crate::boms;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;


pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, bom: &boms::Bom ) -> Result<boms::Bom, String> {
    let newbom: boms::NewBom = bom.clone().into();

    let uri = config.get_uri("boms");

    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<boms::NewBom>(&newbom)
        .send()
    }) {
        Ok(response) => {
            let status = response.status();
            match status {
                reqwest::StatusCode::CREATED => {
                    /* Server returns the full created BOM */
                    match response.json::<boms::Bom>() {
                        Ok(b) => {
                            return Ok(b);
                        }
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to create new parts"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Bom already exists"));
                },
                _ => {
                    let body = response.text().unwrap_or_default();
                    return Err(format!("Server error ({}): {}", status, body));
                }

            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<boms::Bom, String> {

    let api_call = format!("boms/{}", ipn);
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
            return Err(e);
        }
    };
}

pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<boms::Bom>, String> {

    let uri = config.get_uri("boms");

    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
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
            return Err(e);
        }
    };
}

pub fn edit( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, bom: &boms::Bom ) -> Result<bool, String> {
    let newbom: boms::NewBom = bom.clone().into();

    let api_call = format!("boms/{}", bom.ipn);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.put(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<boms::NewBom>(&newbom)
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
                    return Err(String::from("Client user is not allowed to edit boms"));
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
            return Err(e);
        }
    };
}

pub fn get_many( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipns: &[i32] ) -> Result<super::batch::BatchResponse<boms::Bom, i32>, String> {
    let uri = config.get_uri("boms/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ipns)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<boms::Bom, i32>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access boms")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_many_versions( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ids: &[(i32, String)] ) -> Result<super::batch::BatchResponse<boms::BomVersion, (i32, String)>, String> {
    let uri = config.get_uri("boms/versions/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ids)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<boms::BomVersion, (i32, String)>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access bom versions")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn check_exists( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> bool {
    match get(client, config, token, ipn) {
        Ok(_) => {
            /* Part was found; add it to the cache */
            return true;
        }
        /* Still didn't get the part */
        Err(_) => return false
    }
}

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<(), String> {

    let api_call = format!("boms/{}", ipn);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Server returns the deleted BOM identifier */
                    return Ok(());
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
            return Err(e);
        }
    };
}

pub fn get_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64, vnum: &str ) -> Result<boms::BomVersion, String> {
    let api_call = format!("boms/{}/version/{}", ipn, vnum);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<boms::BomVersion>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access bom version")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Bom version does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_all_versions( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<Vec<boms::BomVersion>, String> {
    let api_call = format!("boms/{}/version", ipn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<boms::BomVersion>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access bom versions")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Bom does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, bom: &boms::BomVersion, ipn: i64 ) -> Result<boms::BomVersion, String> {

    let version = bom.version.clone();

    let api_call = format!("boms/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<boms::BomVersion>(&bom)
        .send()
    }) {
        Ok(response) => {
            let status = response.status();
            match status {
                reqwest::StatusCode::CREATED => {
                    /* Server returns the created BomVersion */
                    match response.json::<boms::BomVersion>() {
                        Ok(v) => {
                            return Ok(v);
                        }
                        Err(e) => {
                            let string = format!("Error parsing json: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to create new bom versions"));
                },
                _ => {
                    let body = response.text().unwrap_or_default();
                    return Err(format!("Server error ({}): {}", status, body));
                }
            }
        },
        Err(e) => {
            return Err(e);
        }
    };
}

pub fn rm_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64, version: &str ) -> Result<boms::Bom, String> {

    let api_call = format!("boms/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Server returns deleted version string; re-fetch full BOM */
                    match response.json::<String>() {
                        Ok(_) => {
                            return get(client, config, token, ipn);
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
            return Err(e);
        }
    };
}


#[cfg(all(test, feature = "integration"))]
mod integration_tests {
    use super::*;
    use crate::prjs;
    use crate::api::prj;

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

    /// Create a test project and return its IPN for BOM tests
    fn create_test_project(cfg: &config::Config, token: &auth::AuthToken, suffix: &str) -> prjs::Prj {
        let test_prj = prjs::Prj::new(
            0,
            &format!("BomTestPrj-{}", suffix),
            &format!("BOM-TEST-{}", suffix),
            None,
        );
        prj::new(cfg, token, &test_prj).unwrap()
    }

    fn mock_bom_with_project(project_ipn: i64) -> boms::Bom {
        let mut b = boms::mock_bom();
        b.project_ipn = project_ipn;
        b
    }

    #[test]
    fn bom_api() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let project = create_test_project(&cfg, &token, "crud");
        let mock_bom = mock_bom_with_project(project.ipn);

        /* Create new BOM */
        let dut_new = new(&client, &cfg, &token, &mock_bom.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_bom.ipn);
        assert_eq!(dut_new.name, mock_bom.name);

        /* Get BOM from database */
        let dut_get = get(&client, &cfg, &token, dut_new.ipn).unwrap();
        assert_eq!(dut_get, dut_new);

        /* Remove BOM from database */
        let rm_retval = rm(&client, &cfg, &token, dut_new.ipn).unwrap();
        assert_eq!((), rm_retval);

        /* Try to get BOM, should get 404 */
        match get(&client, &cfg, &token, dut_new.ipn) {
            Ok(_) => panic!("BOM should not exist"),
            Err(e) => assert_eq!(e, String::from("Part does not exist")),
        };
    }

    #[test]
    fn bom_api_get_all() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let project = create_test_project(&cfg, &token, "getall");
        let b1 = mock_bom_with_project(project.ipn);
        let mut b2 = mock_bom_with_project(project.ipn);
        b2.name = String::from("Electrical-Alt");

        let created1 = new(&client, &cfg, &token, &b1).unwrap();
        let created2 = new(&client, &cfg, &token, &b2).unwrap();

        let all = get_all(&client, &cfg, &token).unwrap();
        assert!(all.iter().any(|b| b.ipn == created1.ipn));
        assert!(all.iter().any(|b| b.ipn == created2.ipn));

        rm(&client, &cfg, &token, created1.ipn).unwrap();
        rm(&client, &cfg, &token, created2.ipn).unwrap();
    }

    #[test]
    fn bom_api_edit() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let project = create_test_project(&cfg, &token, "edit");
        let b = mock_bom_with_project(project.ipn);
        let mut created = new(&client, &cfg, &token, &b).unwrap();

        created.name = String::from("Edited-BOM");
        let edit_result = edit(&client, &cfg, &token, &created);
        assert!(edit_result.is_ok());

        let fetched = get(&client, &cfg, &token, created.ipn).unwrap();
        assert_eq!(fetched.name, "Edited-BOM");

        rm(&client, &cfg, &token, created.ipn).unwrap();
    }

    #[test]
    fn bom_api_version_management() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let project = create_test_project(&cfg, &token, "version");
        let b = mock_bom_with_project(project.ipn);
        let created = new(&client, &cfg, &token, &b).unwrap();

        /* Add a new version */
        let new_ver = boms::BomVersion::new("2.0");
        let updated = new_version(&client, &cfg, &token, &new_ver, created.ipn).unwrap();
        assert!(updated.versions.iter().any(|v| v.version == "2.0"));

        /* Remove the version */
        let after_rm = rm_version(&client, &cfg, &token, created.ipn, "2.0").unwrap();
        assert!(!after_rm.versions.iter().any(|v| v.version == "2.0"));

        rm(&client, &cfg, &token, created.ipn).unwrap();
    }

    #[test]
    fn bom_api_check_exists() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let project = create_test_project(&cfg, &token, "exists");
        let b = mock_bom_with_project(project.ipn);
        let created = new(&client, &cfg, &token, &b).unwrap();

        assert!(check_exists(&client, &cfg, &token, created.ipn));

        rm(&client, &cfg, &token, created.ipn).unwrap();

        assert!(!check_exists(&client, &cfg, &token, created.ipn));
    }
}

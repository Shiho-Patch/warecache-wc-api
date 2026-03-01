use crate::prjs;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;


pub fn new( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, prj: &prjs::Prj ) -> Result<prjs::Prj, String> {
    let newprj: prjs::NewPrj = prj.clone().into();

    let uri = config.get_uri("prjs");


    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<prjs::NewPrj>(&newprj)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Server returns the full created project */
                    match response.json::<prjs::Prj>() {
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
                    return Err(String::from("Client sent incorrect data"));
                },
                reqwest::StatusCode::FORBIDDEN => {
                    return Err(String::from("Client user is not allowed to create new projects"));
                },
                reqwest::StatusCode::CONFLICT => {
                    /* Server returns the existing project on conflict */
                    match response.json::<prjs::Prj>() {
                        Ok(existing) => {
                            return Ok(existing);
                        }
                        Err(e) => {
                            return Err(format!("Project already exists but server failed to return existing project: {}", e));
                        }
                    }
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

pub fn get( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<prjs::Prj, String> {

    let api_call = format!("prjs/{}", ipn);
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
            return Err(e);
        }
    };
}

pub fn get_all( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<prjs::Prj>, String> {

    let api_call = format!("prjs");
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
                    match response.json::<Vec<prjs::Prj>>() {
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
            return Err(e);
        }
    };
}

pub fn edit( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, prj: &prjs::Prj ) -> Result<bool, String> {
    let newprj: prjs::NewPrj = prj.clone().into();

    let api_call = format!("prjs/{}", prj.ipn);
    let uri = config.get_uri(&api_call);


    match http_client::with_retry(|| {
        client.put(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<prjs::NewPrj>(&newprj)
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
                    return Err(String::from("Client user is not allowed to edit projects"));
                },
                reqwest::StatusCode::CONFLICT => {
                    return Err(String::from("Project may exist, but was not able to be edited"));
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

pub fn rm( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<(), String> {

    let api_call = format!("prjs/{}", ipn);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Server returns the deleted project identifier */
                    return Ok(());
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
            return Err(e);
        }
    };
}

pub fn get_many( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipns: &[i32] ) -> Result<super::batch::BatchResponse<prjs::Prj, i32>, String> {
    let uri = config.get_uri("prjs/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ipns)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<prjs::Prj, i32>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access projects")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_many_versions( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ids: &[(i32, String)] ) -> Result<super::batch::BatchResponse<prjs::PrjVersion, (i32, String)>, String> {
    let uri = config.get_uri("prjs/versions/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ids)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<prjs::PrjVersion, (i32, String)>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access project versions")),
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

pub fn get_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64, vnum: &str ) -> Result<prjs::PrjVersion, String> {
    let api_call = format!("prjs/{}/version/{}", ipn, vnum);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<prjs::PrjVersion>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access project version")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Project version does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_all_versions( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64 ) -> Result<Vec<prjs::PrjVersion>, String> {
    let api_call = format!("prjs/{}/version", ipn);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<prjs::PrjVersion>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access project versions")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Project does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn new_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, prj: &prjs::PrjVersion, ipn: i64 ) -> Result<prjs::PrjVersion, String> {

    let version = prj.version.clone();

    let api_call = format!("prjs/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<prjs::PrjVersion>(&prj)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    /* Server returns the created ProjectVersion */
                    match response.json::<prjs::PrjVersion>() {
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
                    return Err(String::from("Client user is not allowed to create new project versions"));
                },
                reqwest::StatusCode::CONFLICT => {
                    /* Server returns the existing project version on conflict */
                    match response.json::<prjs::PrjVersion>() {
                        Ok(existing) => {
                            return Ok(existing);
                        }
                        Err(e) => {
                            return Err(format!("Project version already exists but server failed to return existing version: {}", e));
                        }
                    }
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

pub fn rm_version( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ipn: i64, version: &str ) -> Result<prjs::Prj, String> {

    let api_call = format!("prjs/{}/version/{}", ipn, version);
    let uri = config.get_uri(&api_call);

    match http_client::with_retry(|| {
        client.delete(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    /* Server returns the deleted version string; re-fetch full project */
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
                    return Err(String::from("Client user is not allowed to delete project versions"));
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
    fn prj_api() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let mock_prj = prjs::mock_prj();

        /* Create new project */
        let dut_new = new(&client, &cfg, &token, &mock_prj.clone()).unwrap();

        assert_ne!(dut_new.ipn, mock_prj.ipn);
        assert_eq!(dut_new.name, mock_prj.name);
        assert_eq!(dut_new.pn, mock_prj.pn);
        assert_eq!(dut_new.time_created, mock_prj.time_created);
        assert_eq!(dut_new.time_modified, mock_prj.time_modified);
        assert_eq!(dut_new.versions, mock_prj.versions);

        /* Get project from database */
        let dut_get = get(&client, &cfg, &token, dut_new.ipn).unwrap();
        assert_eq!(dut_get, dut_new);

        /* Remove project from database */
        let rm_retval = rm(&client, &cfg, &token, dut_new.ipn).unwrap();
        assert_eq!((), rm_retval);

        /* Try to get project, should get 404 */
        match get(&client, &cfg, &token, dut_new.ipn) {
            Ok(_) => panic!("Project should not exist"),
            Err(e) => assert_eq!(e, String::from("Project does not exist")),
        };
    }

    #[test]
    fn prj_api_get_all() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p1 = prjs::mock_prj();
        let mut p2 = prjs::mock_prj();
        p2.name = String::from("Alt-Project");

        let created1 = new(&client, &cfg, &token, &p1).unwrap();
        let created2 = new(&client, &cfg, &token, &p2).unwrap();

        let all = get_all(&client, &cfg, &token).unwrap();
        assert!(all.iter().any(|p| p.ipn == created1.ipn));
        assert!(all.iter().any(|p| p.ipn == created2.ipn));

        rm(&client, &cfg, &token, created1.ipn).unwrap();
        rm(&client, &cfg, &token, created2.ipn).unwrap();
    }

    #[test]
    fn prj_api_edit() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = prjs::mock_prj();
        let mut created = new(&client, &cfg, &token, &p).unwrap();

        created.name = String::from("Edited-Project");
        let edit_result = edit(&client, &cfg, &token, &created);
        assert!(edit_result.is_ok());

        let fetched = get(&client, &cfg, &token, created.ipn).unwrap();
        assert_eq!(fetched.name, "Edited-Project");

        rm(&client, &cfg, &token, created.ipn).unwrap();
    }

    #[test]
    fn prj_api_version_management() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = prjs::mock_prj();
        let created = new(&client, &cfg, &token, &p).unwrap();

        /* Add a new version */
        let new_ver = prjs::PrjVersion::new("2.0", "test-author", None, None);
        let updated = new_version(&client, &cfg, &token, &new_ver, created.ipn).unwrap();
        assert!(updated.versions.iter().any(|v| v.version == "2.0"));

        /* Remove the version */
        let after_rm = rm_version(&client, &cfg, &token, created.ipn, "2.0").unwrap();
        assert!(!after_rm.versions.iter().any(|v| v.version == "2.0"));

        rm(&client, &cfg, &token, created.ipn).unwrap();
    }

    #[test]
    fn prj_api_check_exists() {
        let client = reqwest::blocking::Client::new();
        let cfg = server_cfg();
        let token = server_token(&cfg);
        let p = prjs::mock_prj();
        let created = new(&client, &cfg, &token, &p).unwrap();

        assert!(check_exists(&client, &cfg, &token, created.ipn));

        rm(&client, &cfg, &token, created.ipn).unwrap();

        assert!(!check_exists(&client, &cfg, &token, created.ipn));
    }
}

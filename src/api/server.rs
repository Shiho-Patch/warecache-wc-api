use reqwest;
use crate::api::config;

pub fn health_check(config: &config::Config) -> Result<bool, String > {
    let uri = config.get_base_uri("server/health_check");
    let client = reqwest::blocking::Client::new();

    match client.get(uri).send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<String>() {
                        Ok(v) => {
                            return Ok(v == "Health check good");
                        }
                        Err(e) => {
                            let string = format!("Error parsing text: {:?}", e);
                            return Err(string);
                        }
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => {
                    return Err(String::from("Client sent incorrect data"));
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
    }
}


#[cfg(all(test, feature = "integration"))]
mod integration_tests {
    use super::*;

    #[test]
    fn api_health_check() {
        let config = config::mock_config();
        let retval = health_check(&config);

        assert!(retval.is_ok());
        assert!(retval.unwrap());
    }

    #[test]
    fn api_health_check_ssl() {
        let config = config::mock_config_ssl();
        let retval = health_check(&config);

        assert!(retval.is_ok());
        assert!(retval.unwrap());
    }
}




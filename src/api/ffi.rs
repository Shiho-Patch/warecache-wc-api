use super::*;


#[no_mangle]
pub extern "C" fn api_check_server( config_ptr: *const config::ConfigFfi) -> bool {

    let config = match config::convert_config(config_ptr) {
        Some(v) => v,
        None => return false
    };

    let client = reqwest::blocking::Client::new();

    match server::health_check(&client, &config) {
        Ok(v) => {
            v
        },
        Err(_) => {
            return false
        }
    }
}

#[no_mangle]
pub extern "C" fn api_check_server_static( config_ptr: *const config::ConfigFfi) -> bool {

    let config = match config::convert_config(config_ptr) {
        Some(v) => v,
        None => return false
    };

    let client = reqwest::blocking::Client::new();

    match server::health_check(&client, &config) {
        Ok(v) => v,
        Err(_) => return false
    }

}

#[cfg(all(test, feature = "integration"))]
mod integration_tests {
    use server::health_check;

    use super::*;

    #[test]
    fn api_health_check() {
        let config = config::mock_config();
        let client = reqwest::blocking::Client::new();
        assert!( health_check(&client, &config.into()).unwrap() );
    }
}
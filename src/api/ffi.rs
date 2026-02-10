use super::*;


#[no_mangle]
pub extern "C" fn api_check_server( config_ptr: *const config::ConfigFfi) -> bool {

    let config = match config::convert_config(config_ptr) {
        Some(v) => v,
        None => return false
    };

    match server::health_check(&config) {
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

    match server::health_check(&config) {
        Ok(v) => {
            std::mem::forget(config);
            v
        },
        Err(_) => {
            std::mem::forget(config);
            return false
        }
    }

}

#[cfg(all(test, feature = "integration"))]
mod integration_tests {
    use server::health_check;

    use super::*;

    #[test]
    fn api_health_check() {
        let config = config::mock_config();
        assert!( health_check(&config.into()).unwrap() );
    }
}
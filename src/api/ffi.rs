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

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn api_health_check() {
        let config = config::mock_config();
        
    }

}
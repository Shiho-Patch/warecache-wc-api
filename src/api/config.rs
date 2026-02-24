use std::ffi::c_char;
use crate::ffi_string;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub https: bool,
    pub base_url: String,
    pub port: Option<u32>,
    pub version:  String
}

impl Config {
    pub fn get_uri(self: &Self, data: &str) -> String {
        let url = match self.port {
            Some(port) => format!("{}:{port}", self.base_url),
            None => self.base_url.clone()
        };
        if self.https {
            return format!("https://{}/api/{}/{}", url, self.version, data);
        }
        else {
            return format!("http://{}/api/{}/{}", url, self.version, data);
        }
    }

    pub fn get_base_uri(self: &Self, data: &str) -> String {
        let url = match self.port {
            Some(port) => format!("{}:{port}", self.base_url),
            None => self.base_url.clone()
        };
        if self.https {
            return format!("https://{}/{}", url, data);
        }
        else {
            return format!("http://{}/{}", url, data);
        }
    }
}

#[derive(Debug, Clone)]
#[repr(C)]
pub struct ConfigFfi {
    pub https: bool,
    pub base_url: *mut c_char,
    pub port: u32,
    pub version:  *mut c_char
}

impl From<Config> for ConfigFfi {
    fn from(value: Config) -> Self {
        let port = match value.port {
            Some(p) => p,
            None => 0,
        };

        Self {
            https: value.https,
            base_url: ffi_string::string_to_cchar(value.base_url),
            port: port,
            version: ffi_string::string_to_cchar(value.version)
        }

    }
}

impl Into<Config> for ConfigFfi {
    fn into(self) -> Config {
        let port;
        if self.port == 0 {
            port = None;
        }
        else {
            port = Some(self.port);
        }
        let cfg = Config {
            https: self.https,
            port: port,
            base_url: ffi_string::cchar_to_string(self.base_url),
            version: ffi_string::cchar_to_string(self.version)
        };
        let _ = self.base_url;
        let _ = self.version;

        std::mem::forget(self);
        return cfg;
    }
}

pub fn convert_config(config: *const ConfigFfi ) -> Option<Config> {
    if config.is_null() {
        return None;
    }
    unsafe {
        let cfg = &*config;
        let port = if cfg.port == 0 { None } else { Some(cfg.port) };
        Some(Config {
            https: cfg.https,
            port,
            base_url: ffi_string::const_cchar_to_string(cfg.base_url),
            version: ffi_string::const_cchar_to_string(cfg.version),
        })
    }
}


pub fn mock_config() -> Config {
    Config {
        https: false,
        base_url: std::env::var("WC_TEST_HOST").unwrap_or_else(|_| String::from("localhost")),
        port: Some(std::env::var("WC_TEST_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8118)),
        version: String::from("v1")
    }
}

pub fn mock_config_ssl() -> Config {
    Config {
        https: true,
        base_url: String::from("demo.warecache.com"),
        port: Some(443),
        version: String::from("v1")
    }
}
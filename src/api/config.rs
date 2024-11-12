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
}
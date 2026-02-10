use crate::production;
use reqwest;
use crate::api::config;
use crate::api::auth;


pub fn get_all_sources( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::OrderSource>, String> {
    let uri = config.get_uri("production/sources");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<production::OrderSource>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access order sources")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn new_source( config: &config::Config, token: &auth::AuthToken, source: &production::NewOrderSource ) -> Result<production::OrderSource, String> {
    let uri = config.get_uri("production/sources");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<production::NewOrderSource>(source)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<production::OrderSource>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create order sources")),
                reqwest::StatusCode::CONFLICT => Err(String::from("Order source already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_source( config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<production::OrderSource, String> {
    let api_call = format!("production/sources/{}", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::OrderSource>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access order source")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Order source does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn rm_source( config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<(), String> {
    let api_call = format!("production/sources/{}", name);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete order sources")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Order source does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_all_orders( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::ProductionOrder>, String> {
    let uri = config.get_uri("production/orders");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<production::ProductionOrder>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access production orders")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn new_order( config: &config::Config, token: &auth::AuthToken, order: &production::NewProductionOrder ) -> Result<production::ProductionOrder, String> {
    let uri = config.get_uri("production/orders");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<production::NewProductionOrder>(order)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<production::ProductionOrder>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create production orders")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_order( config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::ProductionOrder, String> {
    let api_call = format!("production/orders/{}", id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProductionOrder>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access production order")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn update_order_status( config: &config::Config, token: &auth::AuthToken, id: i32, status: &production::StatusUpdate ) -> Result<production::ProductionOrder, String> {
    let api_call = format!("production/orders/{}", id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<production::StatusUpdate>(status)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProductionOrder>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to update production orders")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn rm_order( config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<(), String> {
    let api_call = format!("production/orders/{}", id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.delete(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete production orders")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_all_produced( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::ProducedProject>, String> {
    let uri = config.get_uri("production/produced");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<production::ProducedProject>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access produced projects")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_produced( config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::ProducedProject, String> {
    let api_call = format!("production/produced/{}", id);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProducedProject>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access produced project")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Produced project does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn new_produced( config: &config::Config, token: &auth::AuthToken, produced: &production::NewProducedProject ) -> Result<production::ProducedProject, String> {
    let uri = config.get_uri("production/produced");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<production::NewProducedProject>(produced)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<production::ProducedProject>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create produced projects")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Order or project version not found")),
                reqwest::StatusCode::METHOD_NOT_ALLOWED => Err(String::from("Order must be InProgress to record production")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

use crate::production;
use reqwest;
use crate::api::config;
use crate::api::auth;
use crate::api::http_client;


pub fn get_all_sources( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::OrderSource>, String> {
    let uri = config.get_uri("production/sources");
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn new_source( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, source: &production::NewOrderSource ) -> Result<production::OrderSource, String> {
    let uri = config.get_uri("production/sources");
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::NewOrderSource>(source)
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn get_source( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<production::OrderSource, String> {
    let api_call = format!("production/sources/{}", name);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn edit_source( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, name: &str, source: &production::NewOrderSource ) -> Result<production::OrderSource, String> {
    let api_call = format!("production/sources/{}", name);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::NewOrderSource>(source)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::OrderSource>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to edit order sources")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Order source does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn rm_source( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, name: &str ) -> Result<(), String> {
    let api_call = format!("production/sources/{}", name);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete order sources")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Order source does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_all_orders( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::ProductionOrder>, String> {
    let uri = config.get_uri("production/orders");
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn new_order( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, order: &production::NewProductionOrder ) -> Result<production::ProductionOrder, String> {
    let uri = config.get_uri("production/orders");
    match http_client::with_retry(|| {
        client.post(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::NewProductionOrder>(order)
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn get_order( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::ProductionOrder, String> {
    let api_call = format!("production/orders/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn update_order_status( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, status: &production::StatusUpdate ) -> Result<production::ProductionOrder, String> {
    let api_call = format!("production/orders/{}/status", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::StatusUpdate>(status)
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn rm_order( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<(), String> {
    let api_call = format!("production/orders/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.delete(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to delete production orders")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_many_orders( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, ids: &[i32] ) -> Result<super::batch::BatchResponse<production::ProductionOrder, i32>, String> {
    let uri = config.get_uri("production/orders/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&ids)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<production::ProductionOrder, i32>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access production orders")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_many_sources( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, names: &[String] ) -> Result<super::batch::BatchResponse<production::OrderSource, String>, String> {
    let uri = config.get_uri("production/sources/batch");
    match http_client::with_retry(|| {
        client.post(&uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json(&names)
        .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<super::batch::BatchResponse<production::OrderSource, String>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access order sources")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_all_produced( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::ProducedProject>, String> {
    let uri = config.get_uri("production/produced");
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn get_produced( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::ProducedProject, String> {
    let api_call = format!("production/produced/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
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
        Err(e) => Err(e),
    }
}

pub fn get_order_status( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::StatusResponse, String> {
    let api_call = format!("production/orders/{}/status", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::StatusResponse>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access production order status")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn update_order_lines( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, update: &production::LinesUpdate ) -> Result<production::ProductionOrder, String> {
    let api_call = format!("production/orders/{}/lines", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::LinesUpdate>(update)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProductionOrder>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Order is not in Draft status or invalid line data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to update production order lines")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Production order does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn get_orphaned_produced( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<production::ProducedProject>, String> {
    let uri = config.get_uri("production/produced/orphaned");
    match http_client::with_retry(|| {
        client.get(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<production::ProducedProject>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access orphaned produced projects")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn reassign_produced( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32, new_order_id: i32 ) -> Result<production::ProducedProject, String> {
    let api_call = format!("production/produced/{}/reassign", id);
    let uri = config.get_uri(&api_call);
    let body = production::ReassignRequest { order_id: new_order_id };
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .json::<production::ReassignRequest>(&body)
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProducedProject>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Produced project is not completed or target order is invalid")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to reassign produced projects")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Produced project does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}

pub fn complete_produced( client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, id: i32 ) -> Result<production::ProducedProject, String> {
    let api_call = format!("production/produced/{}", id);
    let uri = config.get_uri(&api_call);
    match http_client::with_retry(|| {
        client.put(&uri)
            .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
            .send()
    }) {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<production::ProducedProject>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to complete produced projects")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("Produced project does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(e),
    }
}


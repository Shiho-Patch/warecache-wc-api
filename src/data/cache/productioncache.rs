use crate::production;
use super::cache;
use crate::api;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<String> for production::OrderSource {
    fn into_item(&self) -> cache::Item<String, Self> {
        cache::Item {
            key: self.name.clone(),
            value: self.clone()
        }
    }
}

impl cache::IntoItem<i32> for production::ProducedProject {
    fn into_item(&self) -> cache::Item<i32, Self> {
        cache::Item {
            key: self.id,
            value: self.clone()
        }
    }
}

impl cache::IntoItem<i32> for production::ProductionOrder {
    fn into_item(&self) -> cache::Item<i32, Self> {
        cache::Item {
            key: self.id,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductionSourceCache(cache::Cache<String, production::OrderSource>);

impl std::ops::Deref for ProductionSourceCache {
    type Target = cache::Cache<String, production::OrderSource>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ProductionSourceCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<String, production::OrderSource> for ProductionSourceCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let sources = match api::production::get_all_sources(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_sources failed: {}", e);
                return false;
            }
        };

        self.add_vec(&sources)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String, value: &production::OrderSource ) -> Option<i64> {
        if self.exists(key) {
            return None;
        }

        let new_src = production::NewOrderSource {
            name: value.name.clone(),
            contact_info: value.contact_info.clone(),
        };

        let created = match api::production::new_source(client, config, token, &new_src) {
            Ok(v) => v,
            Err(e) => {
                /* If order source already exists on server, look up in local cache first */
                if e.contains("Order source already exists") {
                    let local_match = self.values().into_iter()
                        .find(|s| s.name == value.name);
                    if local_match.is_some() {
                        return Some(0);
                    }
                    /* Not found locally; fetch from server as fallback */
                    match api::production::get_all_sources(client, config, token) {
                        Ok(sources) => {
                            let existing = sources.iter()
                                .find(|s| s.name == value.name)
                                .or_else(|| sources.first());
                            if let Some(found) = existing {
                                if !self.add(&found.name, found) {
                                    self.edit(&found.name, found);
                                }
                                return Some(0);
                            }
                        },
                        Err(fetch_err) => {
                            eprintln!("[wc-api] productioncache add_remote: failed to fetch existing order sources: {}", fetch_err);
                            return None;
                        }
                    }
                }
                eprintln!("[wc-api] productioncache add_remote failed: {}", e);
                return None;
            }
        };

        if !self.add(&created.name, &created) {
            return None;
        }
        Some(0)
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::OrderSource> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(client, config, token, &item.name, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String) -> bool {
        match api::production::get_source(client, config, token, key) {
            Ok(v) => self.add(&v.name, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, _client: &reqwest::blocking::Client, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &String ) -> bool {
        /* No edit endpoint for order sources */
        false
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let remote = match api::production::get_source(client, config, token, key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        match api::production::rm_source(client, config, token, key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::production::get_all_sources(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                return self;
            }
        };

        for item in all {
            if self.exists(&item.name) {
                let local = self.get_value(&item.name).unwrap();
                if item != *local {
                    self.edit(&item.name, &item);
                }
            }
            else {
                self.add(&item.name, &item);
            }
        }

        return self;
    }
}

impl ProductionSourceCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductionOrderCache(cache::Cache<i32, production::ProductionOrder>);

impl std::ops::Deref for ProductionOrderCache {
    type Target = cache::Cache<i32, production::ProductionOrder>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ProductionOrderCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<i32, production::ProductionOrder> for ProductionOrderCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let mut orders = match api::production::get_all_orders(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_orders failed: {}", e);
                return false;
            }
        };

        /* Fetch full order details (including lines) for each order */
        for order in orders.iter_mut() {
            if let Ok(full_order) = api::production::get_order(client, config, token, order.id) {
                order.lines = full_order.lines;
            }
        }

        self.add_vec(&orders)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32, value: &production::ProductionOrder ) -> Option<i64> {
        if *key != 0 && self.exists(key) {
            return None;
        }

        let new_order = production::NewProductionOrder {
            requestor: value.requestor.clone(),
            lines: value.lines.clone(),
        };

        let created = match api::production::new_order(client, config, token, &new_order) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache add_remote: new_order failed: {}", e);
                return None;
            }
        };

        if !self.add(&created.id, &created) {
            return None;
        }
        Some(created.id as i64)
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::ProductionOrder> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(client, config, token, &item.id, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32) -> bool {
        match api::production::get_order(client, config, token, *key) {
            Ok(v) => self.add(&v.id, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let local_order = match self.get_value(key) {
            Some(v) => v.clone(),
            None => return false
        };
        let status_update = production::StatusUpdate { status: local_order.status };
        match api::production::update_order_status(client, config, token, *key, &status_update) {
            Ok(_) => true,
            Err(_) => false
        }
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let remote = match api::production::get_order(client, config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        match api::production::rm_order(client, config, token, *key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let mut all = match api::production::get_all_orders(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                return self;
            }
        };

        /* Fetch full order details (including lines) for each order */
        for order in all.iter_mut() {
            if let Ok(full_order) = api::production::get_order(client, config, token, order.id) {
                order.lines = full_order.lines;
            }
        }

        for item in all {
            if self.exists(&item.id) {
                let local = self.get_value(&item.id).unwrap();
                if item != *local {
                    self.edit(&item.id, &item);
                }
            }
            else {
                self.add(&item.id, &item);
            }
        }

        return self;
    }
}

impl ProductionOrderCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProducedProjectCache(cache::Cache<i32, production::ProducedProject>);

impl std::ops::Deref for ProducedProjectCache {
    type Target = cache::Cache<i32, production::ProducedProject>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ProducedProjectCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<i32, production::ProducedProject> for ProducedProjectCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let produced = match api::production::get_all_produced(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_produced failed: {}", e);
                return false;
            }
        };

        self.add_vec(&produced)
    }

    fn add_remote(self: &mut Self, _client: &reqwest::blocking::Client, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &i32, _value: &production::ProducedProject ) -> Option<i64> {
        /* ProducedProject records are auto-created on order Confirmed transition */
        None
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::ProducedProject> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(client, config, token, &item.id, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32) -> bool {
        match api::production::get_produced(client, config, token, *key) {
            Ok(v) => self.add(&v.id, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        /* Mark produced project as completed (server sets time_completed) */
        match api::production::complete_produced(client, config, token, *key) {
            Ok(updated) => self.edit(key, &updated),
            Err(_) => false
        }
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let remote = match api::production::get_produced(client, config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, _client: &reqwest::blocking::Client, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &i32 ) -> bool {
        /* ProducedProject records cannot be deleted */
        false
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::production::get_all_produced(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                return self;
            }
        };

        /* Collect server-side IDs to detect deletions (e.g. cancel removes pending items) */
        let server_ids: std::collections::HashSet<i32> = all.iter().map(|p| p.id).collect();

        for item in all {
            if self.exists(&item.id) {
                let local = self.get_value(&item.id).unwrap();
                if item != *local {
                    self.edit(&item.id, &item);
                }
            }
            else {
                self.add(&item.id, &item);
            }
        }

        /* Remove local items that no longer exist on the server */
        let local_ids: Vec<i32> = self.iter().map(|i| i.key.clone()).collect();
        for id in local_ids {
            if !server_ids.contains(&id) {
                self.rm(&id);
            }
        }

        return self;
    }
}

impl ProducedProjectCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cache::RemoteConnection;

    #[test]
    fn produced_project_add_remote_always_none(){
        let client = reqwest::blocking::Client::new();
        let config = api::config::mock_config();
        let token = api::auth::AuthToken::new("dummy".to_string(), 0);
        let mut cache = ProducedProjectCache::new(Some(10));

        let pp = production::ProducedProject {
            id: 1,
            serial_number: 100,
            project_mpn: "PRJ-A".to_string(),
            project_version: "1.0".to_string(),
            prj_ipn: 10,
            order_id: 1,
            time_completed: None,
        };

        /* add_remote is a no-op stub — always returns None */
        assert!(cache.add_remote(&client, &config, &token, &1, &pp).is_none());
        /* Cache should remain empty since add_remote is a no-op */
        assert!(cache.is_empty());
    }

    #[test]
    fn produced_project_add_vec_remote_always_false(){
        let client = reqwest::blocking::Client::new();
        let config = api::config::mock_config();
        let token = api::auth::AuthToken::new("dummy".to_string(), 0);
        let mut cache = ProducedProjectCache::new(Some(10));

        let pp = production::ProducedProject {
            id: 1,
            serial_number: 100,
            project_mpn: "PRJ-A".to_string(),
            project_version: "1.0".to_string(),
            prj_ipn: 10,
            order_id: 1,
            time_completed: None,
        };

        /* add_vec_remote delegates to add_remote which returns None → false */
        assert!(!cache.add_vec_remote(&client, &config, &token, &vec![pp]));
    }
}

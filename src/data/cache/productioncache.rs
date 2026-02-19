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
    fn init_remote( self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let sources = match api::production::get_all_sources(config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_sources failed: {}", e);
                return false;
            }
        };

        self.add_vec(&sources)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &String, value: &production::OrderSource ) -> Option<i64> {
        if self.exists(key) {
            return None;
        }

        let new_src = production::NewOrderSource {
            name: value.name.clone(),
            contact_info: value.contact_info.clone(),
        };

        let created = match api::production::new_source(config, token, &new_src) {
            Ok(v) => v,
            Err(_) => return None
        };

        if !self.add(&created.name, &created) {
            return None;
        }
        Some(0)
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::OrderSource> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(config, token, &item.name, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &String) -> bool {
        match api::production::get_source(config, token, key) {
            Ok(v) => self.add(&v.name, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &String ) -> bool {
        /* No edit endpoint for order sources */
        false
    }

    fn update_local(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let remote = match api::production::get_source(config, token, key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        match api::production::rm_source(config, token, key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::production::get_all_sources(config, token) {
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
    fn init_remote( self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let orders = match api::production::get_all_orders(config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_orders failed: {}", e);
                return false;
            }
        };

        self.add_vec(&orders)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32, value: &production::ProductionOrder ) -> Option<i64> {
        if *key != 0 && self.exists(key) {
            return None;
        }

        let new_order = production::NewProductionOrder {
            requestor: value.requestor.clone(),
            lines: value.lines.clone(),
        };

        let created = match api::production::new_order(config, token, &new_order) {
            Ok(v) => v,
            Err(_) => return None
        };

        if !self.add(&created.id, &created) {
            return None;
        }
        Some(created.id as i64)
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::ProductionOrder> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(config, token, &item.id, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32) -> bool {
        match api::production::get_order(config, token, *key) {
            Ok(v) => self.add(&v.id, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let local_order = match self.get_value(key) {
            Some(v) => v.clone(),
            None => return false
        };
        let status_update = production::StatusUpdate { status: local_order.status };
        match api::production::update_order_status(config, token, *key, &status_update) {
            Ok(_) => true,
            Err(_) => false
        }
    }

    fn update_local(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let remote = match api::production::get_order(config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        match api::production::rm_order(config, token, *key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::production::get_all_orders(config, token) {
            Ok(v) => v,
            Err(_) => {
                return self;
            }
        };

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
    fn init_remote( self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let produced = match api::production::get_all_produced(config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] productioncache init_remote: get_all_produced failed: {}", e);
                return false;
            }
        };

        self.add_vec(&produced)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, _key: &i32, value: &production::ProducedProject ) -> Option<i64> {
        let new_produced = production::NewProducedProject {
            project_mpn: value.project_mpn.clone(),
            project_version: value.project_version.clone(),
            order_id: value.order_id,
        };

        let created = match api::production::new_produced(config, token, &new_produced) {
            Ok(v) => v,
            Err(_) => return None
        };

        let id = created.id;
        if !self.add(&created.id, &created) {
            return None;
        }
        Some(id as i64)
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<production::ProducedProject> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for item in items.iter() {
            if self.add_remote(config, token, &item.id, item).is_none() {
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32) -> bool {
        match api::production::get_produced(config, token, *key) {
            Ok(v) => self.add(&v.id, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &i32 ) -> bool {
        /* ProducedProject records are immutable */
        false
    }

    fn update_local(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i32 ) -> bool {
        let remote = match api::production::get_produced(config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &i32 ) -> bool {
        /* ProducedProject records cannot be deleted */
        false
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::production::get_all_produced(config, token) {
            Ok(v) => v,
            Err(_) => {
                return self;
            }
        };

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

impl ProducedProjectCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}

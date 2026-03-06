#![allow(unused_variables)]

use crate::containers::{self};
use super::cache::{self};
use crate::api;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<i64> for containers::Container {
    fn into_item(&self) -> cache::Item<i64, Self> where Self: Sized {
        cache::Item {
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerCache(cache::Cache<i64, containers::Container>);

impl std::ops::Deref for ContainerCache {
    type Target = cache::Cache<i64, containers::Container>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ContainerCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<i64, containers::Container> for ContainerCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all containers */
        let container_vec = match api::container::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Add to cache */
        self.add_vec(&container_vec)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &containers::Container ) -> Option<i64> {
        return None;
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<containers::Container> ) -> bool {
        return false;
    }

    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        return false;
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64) -> bool {
        match api::container::get(client, config, token, *key) {
            Ok(v) => self.add(&v.ipn, &v),
            Err(_) => false
        }
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        let remote = match api::container::get(client, config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };
        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        let sn = match self.get_value(key) {
            Some(c) => c.sn.clone(),
            None => return false,
        };
        match api::container::delete(client, config, token, &sn) {
            Ok(_) => {
                self.rm(key);
                true
            }
            Err(_) => false
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        /* Check if update is newer */
        let all_containers = match api::container::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore the error  */
                return self;
            }
        };

        /* Only update if last_update is newer, or if local has not been updated */
        for container in all_containers {
            if self.exists(&container.ipn) {
                let local = self.get_value(&container.ipn).unwrap();
                if container.sensors != local.sensors {
                    self.edit(&container.ipn, &container);
                }
            }
            else {
                self.add(&container.ipn, &container);
            }
        }

        return self;
    }


}

impl ContainerCache {
    pub fn new( init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }

    /// Find the ipn for a container by serial number.
    fn ipn_for_sn(&self, sn: &str) -> Option<i64> {
        for key in self.keys() {
            if let Some(c) = self.get_value(&key) {
                if c.sn == sn {
                    return Some(key);
                }
            }
        }
        None
    }

    /// Delete a container by serial number. Calls the API and removes from cache.
    pub fn delete_by_sn(&mut self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, sn: &str) -> bool {
        let ipn = match self.ipn_for_sn(sn) {
            Some(ipn) => ipn,
            None => return false,
        };
        match api::container::delete(client, config, token, sn) {
            Ok(_) => {
                self.rm(&ipn);
                true
            }
            Err(_) => false
        }
    }

    /// Edit a container's location by serial number. Calls the API and updates cache.
    pub fn edit_location(&mut self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, sn: &str, location: Option<&str>) -> Result<containers::Container, String> {
        let ipn = match self.ipn_for_sn(sn) {
            Some(ipn) => ipn,
            None => return Err("Container not found in cache".to_string()),
        };
        let updated = api::container::edit(client, config, token, sn, location)?;
        self.edit(&ipn, &updated);
        Ok(updated)
    }
}

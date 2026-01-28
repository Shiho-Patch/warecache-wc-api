#![allow(unused_variables)]

use crate::containers::{self};
use super::cache::{self};
use crate::api;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<u64> for containers::Container {
    fn into_item(&self) -> cache::Item<u64, Self> where Self: Sized {
        cache::Item {
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerCache(cache::Cache<u64, containers::Container>);

impl std::ops::Deref for ContainerCache {
    type Target = cache::Cache<u64, containers::Container>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for ContainerCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<u64, containers::Container> for ContainerCache {
    fn init_remote( self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all containers */
        let container_vec = match api::container::get_all(config, token) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Add to cache */
        self.add_vec(&container_vec)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &u64, value: &containers::Container ) -> Option<u64> {
        return None;
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<containers::Container> ) -> bool {
        return false;
    }

    fn edit_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &u64 ) -> bool {
        return false;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &u64) -> bool {
        match api::container::get(config, token, *key) {
            Ok(v) => self.add(&v.ipn, &v),
            Err(_) => false
        }
    }

    fn update_local(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &u64 ) -> bool {
        let remote = match api::container::get(config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };
        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &u64 ) -> bool {
        return false;
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        /* Check if update is newer */
        let all_containers = match api::container::get_all(config, token) {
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

}

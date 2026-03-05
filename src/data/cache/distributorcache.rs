use crate::api::distributor::{self, Distributor, NewDistributor};
use super::cache;
use crate::api;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<String> for Distributor {
    fn into_item(&self) -> cache::Item<String, Self> {
        cache::Item {
            key: self.name.clone(),
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributorCache(cache::Cache<String, Distributor>);

impl std::ops::Deref for DistributorCache {
    type Target = cache::Cache<String, Distributor>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for DistributorCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<String, Distributor> for DistributorCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        let distributors = match distributor::get_all(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] distributorcache init_remote: get_all failed: {}", e);
                return false;
            }
        };

        self.add_vec(&distributors)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String, value: &Distributor ) -> Option<i64> {
        if self.exists(key) {
            return None;
        }

        let new_dist = NewDistributor {
            name: value.name.clone(),
            plugin: value.plugin.clone(),
        };

        let created = match distributor::new(client, config, token, &new_dist) {
            Ok(v) => v,
            Err(e) => {
                /* If distributor already exists on server, look up in local cache first */
                if e.contains("Distributor already exists") {
                    let local_match = self.values().into_iter()
                        .find(|d| d.name == value.name);
                    if let Some(found) = local_match {
                        return Some(found.id as i64);
                    }
                    /* Not found locally; fetch from server as fallback */
                    match distributor::get_all(client, config, token) {
                        Ok(dists) => {
                            let existing = dists.iter()
                                .find(|d| d.name == value.name)
                                .or_else(|| dists.first());
                            if let Some(found) = existing {
                                if !self.add(&found.name, found) {
                                    self.edit(&found.name, found);
                                }
                                return Some(found.id as i64);
                            }
                        },
                        Err(fetch_err) => {
                            eprintln!("[wc-api] distributorcache add_remote: failed to fetch existing distributors: {}", fetch_err);
                            return None;
                        }
                    }
                }
                eprintln!("[wc-api] distributorcache add_remote failed: {}", e);
                return None;
            }
        };

        if !self.add(&created.name, &created) {
            return None;
        }
        Some(created.id as i64)
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<Distributor> ) -> bool {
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
        let id = match self.get_value(key) {
            Some(d) => d.id,
            None => return false,
        };
        match distributor::get(client, config, token, id) {
            Ok(v) => self.add(&v.name, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, _client: &reqwest::blocking::Client, _config: &api::config::Config, _token: &api::auth::AuthToken, _key: &String ) -> bool {
        /* No edit endpoint for distributors */
        false
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let id = match self.get_value(key) {
            Some(d) => d.id,
            None => return false,
        };
        let remote = match distributor::get(client, config, token, id) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let id = match self.get_value(key) {
            Some(d) => d.id,
            None => return false,
        };
        match distributor::rm(client, config, token, id) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match distributor::get_all(client, config, token) {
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

impl DistributorCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }
}

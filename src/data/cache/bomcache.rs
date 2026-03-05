use crate::boms;
use crate::data::FuzzySearch;
use super::cache::{self, RemoteConnection};
use crate::api;
use serde::{Serialize, Deserialize};

impl cache::IntoItem<i64> for boms::Bom {
    fn into_item(&self) -> cache::Item<i64, Self> {
        cache::Item{
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomCache(cache::Cache<i64, boms::Bom>);

impl std::ops::Deref for BomCache {
    type Target = cache::Cache<i64, boms::Bom>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for BomCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<i64, boms::Bom> for BomCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all boms */
        let mut bom_vec = match api::bom::get_all(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] bomcache init_remote: get_all failed: {}", e);
                return false;
            }
        };

        /* Fetch versions for each bom */
        for bom in bom_vec.iter_mut() {
            if let Ok(versions) = api::bom::get_all_versions(client, config, token, bom.ipn) {
                bom.versions = versions;
            }
        }

        /* Add to cache */
        self.add_vec(&bom_vec)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &boms::Bom ) -> Option<i64> {
        /* Check if bom exists in server first */
        if *key != 0 && api::bom::check_exists(client, config, token, *key) {
            /* Part already exists, don't make a new one */
            return None;
        }

        /* Add to server to ensure that the bom is added properly, and the correrct ipn is given */
        let new_bom = match api::bom::new(client, config, token, value) {
            Ok(p) => p,
            Err(e) => {
                /* If bom already exists on server, look up in local cache first */
                if e.contains("Bom already exists") {
                    /* Search local cache by name — avoids re-fetching from server */
                    let local_match = self.values().into_iter()
                        .find(|b| b.name == value.name);
                    if let Some(found) = local_match {
                        return Some(found.ipn);
                    }
                    /* Not found locally; fetch from server as fallback */
                    match api::bom::get_all(client, config, token) {
                        Ok(boms) => {
                            let existing = boms.iter()
                                .find(|b| b.name == value.name)
                                .or_else(|| boms.first());
                            if let Some(found) = existing {
                                if !self.add(&found.ipn, found) {
                                    self.edit(&found.ipn, found);
                                }
                                return Some(found.ipn);
                            }
                        },
                        Err(fetch_err) => {
                            eprintln!("[wc-api] bomcache add_remote: failed to fetch existing boms: {}", fetch_err);
                            return None;
                        }
                    }
                }
                eprintln!("[wc-api] bomcache add_remote failed: {}", e);
                return None;
            }
        };


        if !self.add(&new_bom.ipn, &new_bom) {
            /* Bom already in local cache (e.g. from init_remote); update and return IPN */
            self.edit(&new_bom.ipn, &new_bom);
        }

        /* If the caller attached versions, add them now that the BOM exists on the server */
        for ver in value.versions.iter() {
            if let Err(e) = self.add_version_remote(client, config, token, &new_bom.ipn, ver) {
                eprintln!("[wc-api] bomcache add_remote: failed to add version {}: {}", ver.version, e);
            }
        }

        return Some(new_bom.ipn);
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<boms::Bom> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for bom in items.iter(){
            if self.add_remote(client, config, token, &bom.ipn, &bom ).is_none(){
                /* Cut short early if any failures occur */
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64) -> bool {
        match api::bom::get(client, config, token, *key) {
            Ok(v) => self.add(&v.ipn, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get local copy to send to remote */
        let local_bom = match self.get_value(key) {
            Some(v) => v,
            None => return false
        };
        match api::bom::edit( client, config, token, &local_bom) {
            Ok(v) => return v,
            Err(_) => return false
        }
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get remote bom */
        let remote_bom = match api::bom::get(client, config, token, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Edit local copy with remote info */
        self.edit(key, &remote_bom)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        match api::bom::rm(client, config, token, *key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let mut all = match api::bom::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore error */
                return self;
            }
        };

        /* Fetch versions for each bom */
        for bom in all.iter_mut() {
            if let Ok(versions) = api::bom::get_all_versions(client, config, token, bom.ipn) {
                bom.versions = versions;
            }
        }

        for item in all {
            if self.exists(&item.ipn) {
                let local = self.get_value(&item.ipn).unwrap();
                /* Only update local if remote is newer */
                if item != *local && item.time_modified > local.time_modified {
                    self.edit(&item.ipn, &item);
                }
            }
            else {
                self.add(&item.ipn, &item);
            }
        }

        return self;
    }
}

impl BomCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }

    pub fn add_version_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &boms::BomVersion) -> Result<bool, String> {
        /* Check if bom exists in server first */
        if *key != 0 && !api::bom::check_exists(client, config, token, *key) {
            return Err(format!("BOM with IPN {} does not exist on the remote", key));
        }

        /* Check if found locally */
        if ! self.exists(key) {
            /* Was not found locally, updating from remote */
            if !self.get_remote(client, config, token, key) {
                return Err(format!("Could not fetch BOM {} from remote", key));
            }
        }

        /* Send version to server and get back the created version */
        let created_version = match api::bom::new_version(client, config, token, &value, *key) {
            Ok(v) => v,
            Err(e) => return Err(e)
        };

        /* Add the server-returned version to the local BOM */
        let mut local_bom = match self.get_value(key) {
            Some(v) => v.clone(),
            None => return Err(format!("BOM {} not found in local cache", key))
        };
        local_bom.add_ver(created_version);

        Ok(self.edit(key, &local_bom))
    }

    pub fn rm_version_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &str) -> bool {
        /* Check if bom exists in server first */
        if *key != 0 && !api::bom::check_exists(client, config, token, *key) {
            /* Project doesn't exist on the remote; need to create entire new project */
            return false;
        }

        /* Check if found locally */
        if ! self.exists(key) {
            /* Was not found locally, updating from remote */
            if !self.get_remote(client, config, token, key) {
                /* Somehow was not able to get from the remote */
                return false;
            }
        }

        /* Change local copy with server provided information */
        let updated_bom = match api::bom::rm_version(client, config, token, *key, &value) {
            Ok(v) => v,
            Err(_) => return false
        };

        return self.edit(key, &updated_bom);

    }
}

/// Search for bom in the cache with
impl FuzzySearch<str, boms::Bom> for BomCache {
    fn search( self: &Self, query: &str ) -> Vec<boms::Bom> {
        self.values().iter()
            .filter(|x| x.name.contains(query))
            .map(|x| x.clone())
            .collect::<Vec<boms::Bom>>()
    }
}

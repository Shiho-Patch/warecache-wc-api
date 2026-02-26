use crate::parts;
use crate::data::FuzzySearch;
use super::cache;
use crate::api;
use serde::{Serialize, Deserialize};

impl cache::IntoItem<i64> for parts::Part {
    fn into_item(&self) -> cache::Item<i64, Self> {
        cache::Item{
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartCache{
    data: cache::Cache<i64, parts::Part>,
    pub ptype: String,
}


impl PartCache {
    pub fn new(ptype: &str, init_size: Option<usize>) -> Self {
        Self {
            data: cache::Cache::new(init_size),
            ptype: ptype.to_string()
        }
    }

    pub fn get_ptype( self: &Self) -> String {
        return self.ptype.clone();
    }
}

impl std::ops::Deref for PartCache {
    type Target = cache::Cache<i64, parts::Part>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl std::ops::DerefMut for PartCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}



// impl cache::CacheHandle<u64, parts::Part> for PartCache {
//     fn add_vec( self: &mut Self, input_items: &Vec<parts::Part>) -> bool {
//         /* Convert part vector into item vector for cache */
//         let mut item_vec = Vec::new();
//         for p in input_items {
//             item_vec.push( p.into_item());
//         }

//         self.add_vec_item(&item_vec);

//         return true;
//     }
// }

impl cache::RemoteConnection<i64, parts::Part> for PartCache {
    fn init_remote( self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all parts for the part type */
        let part_vec = match api::part::get_all(config, token, &self.ptype) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] partcache init_remote for '{}': get_all failed: {}", self.ptype, e);
                return false;
            }
        };

        /* Add to cache */
        self.add_vec(&part_vec)

    }

    fn add_remote(self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken, key: &i64, value: &parts::Part ) -> Option<i64> {
        /* Check if part exists in server first */
        if *key != 0 && api::part::check_exists(config, token, &self.ptype, *key) {
            /* Part already exists, don't make a new one */
            return None;
        }

        /* Add to server to ensure that the part is added properly, and the correrct ipn is given */
        let new_part = match api::part::new(config, token, value) {
            Ok(p) => p,
            Err(e) => {
                /* If part already exists on server, fetch it and add to local cache */
                if e.contains("Part already exists") {
                    match api::part::get_all(config, token, &self.ptype) {
                        Ok(parts) => {
                            /* Try exact MPN match first, then fall back to first part in this ptype */
                            let existing = parts.iter()
                                .find(|p| p.mpn == value.mpn)
                                .or_else(|| parts.first());
                            match existing {
                                Some(found) => {
                                    /* Add or update the local cache entry */
                                    if !self.add(&found.ipn, found) {
                                        self.edit(&found.ipn, found);
                                    }
                                    return Some(found.ipn);
                                },
                                None => {
                                    eprintln!("[wc-api] add_remote: part exists on server but no parts found for ptype '{}'", self.ptype);
                                    return None;
                                }
                            }
                        },
                        Err(fetch_err) => {
                            eprintln!("[wc-api] add_remote: failed to fetch existing parts: {}", fetch_err);
                            return None;
                        }
                    }
                }
                eprintln!("[wc-api] add_remote failed: {}", e);
                return None
            }
        };

        if !self.add( &new_part.ipn, &new_part) {
            return None;
        }
        else {
            return Some(new_part.ipn);
        }

    }

    fn add_vec_remote(self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken, items: &Vec<parts::Part> ) -> bool {
        /* If vector is empty, return false as no items were added */
        if items.is_empty() {
            return false;
        }

        for part in items.iter() {
            if self.add_remote(config, token, &part.ipn, &part).is_none() {
                /* Cut short early if any failures occur */
                return false;
            }
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken, key: &i64) -> bool {
        match api::part::get(config, token, &self.ptype, *key) {
            Ok(v) => {
                return self.add(&v.ipn, &v)
            }
            Err(_) => return false
        }
    }

    fn edit_remote(self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get local copy to send to remote */
        let local_part = match self.get(key) {
            Some(v) => v.value.clone(),
            None => return false
        };

        match api::part::edit(config, token, &local_part) {
            Ok(v) => return v,
            Err(_) => return false
        }
    }

    fn update_local(self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* Get remote part */
        let remote_part = match api::part::get(config, token, &self.ptype, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Edit local copy with remote info */
        self.edit(key, &remote_part);

        return true;
    }

    fn rm_remote(self: &mut Self, config: &crate::api::config::Config, token: &api::auth::AuthToken, key: &i64 ) -> bool {
        /* First try removing from remote */
        match api::part::rm(config, token, &self.ptype, *key) {
            Ok(_) => {
                /* Was able to remove, should remove from local as well */
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }

    fn import_remote(self: &mut Self, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::part::get_all(config, token, &self.ptype) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore error */
                return self;
            }
        };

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


impl FuzzySearch<str, parts::Part> for PartCache {
    fn search( self: &Self, query: &str ) -> Vec<parts::Part> {
        self.values().iter()
            .filter(|x| x.mpn.contains(query) )
            .map(|x| x.clone())
            .collect::<Vec<parts::Part>>()
    }
}

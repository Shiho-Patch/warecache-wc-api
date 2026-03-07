#![allow(unused_variables)]

use crate::data::FuzzySearch;
use crate::data::progress::{CacheProgress, InitPhase};
use super::NestedCache;
use super::{cache, partcache, RemoteConnection};
use cache::IntoItem;
use crate::api;
use crate::parts;
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartTypes(cache::Cache<String, partcache::PartTypeDef>);

impl std::ops::Deref for PartTypes {
    type Target = cache::Cache<String, partcache::PartTypeDef>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for PartTypes {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl PartTypes {
    pub fn new(init_size: Option<usize>) -> Self {
        Self{
            0: cache::Cache::new(init_size)
        }
    }

    pub fn new_ptype( self: &mut Self, name: &str, info_keys: Vec<String>, nitems: Option<usize>) -> bool {
        let new_def = partcache::PartTypeDef::new(name, info_keys, nitems);
        self.add(&name.to_string(), &new_def)
    }

    pub fn new_ptype_with_meta( self: &mut Self, meta: api::part_type::PartType, nitems: Option<usize>) -> bool {
        let name = meta.name.clone();
        let new_def = partcache::PartTypeDef::from_server(meta, nitems);
        self.add(&name, &new_def)
    }

    pub fn get_info_keys(&self, name: &str) -> Option<&[String]> {
        self.get_value(&name.to_string()).map(|def| def.info_keys())
    }

    pub fn get_part_type_id(&self, name: &str) -> Option<i32> {
        self.get_value(&name.to_string()).map(|def| def.part_type_id())
    }

    pub fn get_parent_id(&self, name: &str) -> Option<i32> {
        self.get_value(&name.to_string()).and_then(|def| def.parent_id())
    }

    pub fn unselect_all( self: &mut Self ) {
        self.unselect();
        for ptype in self.iter_mut() {
            ptype.value.unselect()
        }
    }

    pub fn find_ipn_from_mpn( self: &Self, name: &str, mpn: &str ) -> Option<i64> {
        match self.search_inner(&(name.to_string()), mpn) {
            Some(parts) => {
                let mut ipn = None;
                for p in parts.iter() {
                    if p.mpn == mpn {
                        ipn = Some(p.ipn);
                        break;
                    }
                }

                return ipn;
            },
            None => return None
        }

    }
}

impl PartTypes {
    /// Init with progress reporting. Splits into PartTypes phase (fetch metadata)
    /// and Parts phase (fetch parts per type with per-item progress).
    pub fn init_remote_with_progress(
        &mut self,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        progress: &CacheProgress,
    ) -> bool {
        self.clear();

        /* Phase 1: fetch all part type metadata */
        progress.begin_phase(InitPhase::PartTypes, 1);
        let ptype_vec = match api::part_type::get_all(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] ptypecache init_remote: get_all failed: {}", e);
                return false;
            }
        };
        progress.advance();

        /* Phase 2: fetch parts for each type.
         * Update total_items: replace the initial estimate (INIT_PHASE_COUNT)
         * with actual count: 1 (PartTypes) + n_types (Parts) + 6 (remaining phases). */
        let n_types = ptype_vec.len() as u32;
        progress.total_items.store(1 + n_types + 6, std::sync::atomic::Ordering::SeqCst);
        progress.begin_phase(InitPhase::Parts, n_types);

        let mut def_vec: Vec<partcache::PartTypeDef> = Vec::new();
        for pt in ptype_vec {
            let mut def = partcache::PartTypeDef::from_server(pt, Some(10));
            if !def.init_remote(client, config, token) {
                return false;
            }
            def_vec.push(def);
            progress.advance();
        }

        self.add_vec(&def_vec)
    }
}

impl cache::RemoteConnection<String, partcache::PartTypeDef> for PartTypes {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all part types with full metadata */
        let ptype_vec = match api::part_type::get_all(client, config, token) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[wc-api] ptypecache init_remote: get_all failed: {}", e);
                return false;
            }
        };

        /* Create PartTypeDef for each and initialize inner parts.
         * Server now includes info_keys in the PartType response. */
        let mut def_vec: Vec<partcache::PartTypeDef> = Vec::new();
        for pt in ptype_vec {
            let mut def = partcache::PartTypeDef::from_server(pt, Some(10));
            if !def.init_remote(client, config, token) {
                return false;
            }
            def_vec.push(def);
        }

        /* Add to cache */
        self.add_vec(&def_vec)
    }

    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String, value: &partcache::PartTypeDef ) -> Option<i64> {
        /* Not a function that will do anything, since part types are created automatically by the server */
        panic!("Function should not be used as part types are handled automatically; should not be handled by the client");
    }

    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<partcache::PartTypeDef> ) -> bool {
        /* Not a function that will do anything, since part types are created automatically by the server */
        panic!("Function should not be used as part types are handled automatically; should not be handled by the client");
    }

    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String) -> bool {
        /* Not a function that will do anything, since part types are created automatically by the server */
        panic!("Function should not be used as part types are handled automatically; should not be handled by the client");
    }

    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        /* Not a function that will do anything, since part types are created automatically by the server */
        panic!("Function should not be used as part types are handled automatically; should not be handled by the client");
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        /* Not a function that will do anything, since part types are created automatically by the server */
        panic!("Function should not be used as part types are handled automatically; should not be handled by the client");
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let id = match self.get_value(key) {
            Some(def) => def.part_type_id(),
            None => return false,
        };
        match api::part_type::rm(client, config, token, id) {
            Ok(_) => { self.rm(key); true }
            Err(e) => {
                eprintln!("[wc-api] ptypecache rm_remote '{}' (id={}): {}", key, id, e);
                false
            }
        }
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        let all = match api::part_type::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore error */
                return self;
            }
        };

        for pt in all {
            let name = pt.name.clone();
            if self.exists(&name) {
                /* Update meta if server data changed */
                if let Some(def) = self.get_mut_value(&name) {
                    def.meta = pt;
                }
            } else {
                self.new_ptype_with_meta(pt, None);
            }
        }

        return self;
    }
}

impl cache::RemoteInner<String, i64, parts::Part> for PartTypes {

    fn init_remote_inner( self: &mut Self, upper: &String, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
        new_def.init_remote(client, config, token);
        self.add(upper, &new_def)
    }

    fn add_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, key: &i64, value: &parts::Part ) -> Option<i64> {

        match self.get_mut_value(upper) {
            Some(v) => v.add_remote(client, config, token, key, value),
            None => {
                /* Create new part type cache and add it to the local cache */
                let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                let ipn = match new_def.add_remote(client, config, token, key, value) {
                    Some(v) => v,
                    None => return None
                };
                if !self.add(upper, &new_def) {
                    return None;
                }
                else {
                    return Some(ipn)
                }
            }
        }
    }

    fn add_vec_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, items: &Vec<parts::Part> ) -> bool {
        /* If vector is empty, return false as no items were added */
        if items.is_empty() {
            return false;
        }

        for part in items.iter() {
            if self.add_remote_inner(client, config, token, upper, &part.ipn, &part).is_none() {
                /* Cut short early if any failures occur */
                return false;
            }
        }

        return true;
    }

    fn get_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, key: &i64) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.get_remote(client, config, token, key)
            }
            None => {
                /* Create new part type since doesn't exist */
                let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                if !new_def.get_remote(client, config, token, key){
                    return false;
                }
                self.add(upper, &new_def)
            }
        }
    }

    fn edit_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, key: &i64 ) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.edit_remote(client, config, token, key)
            }
            None => {
                /* Not allowed to happen */
                return false
            }
        }
    }

    fn update_local_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, key: &i64 ) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.update_local(client, config, token, key)
            }
            None => {
                /* Create new part type since doesn't exist */
                let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                if !new_def.get_remote(client, config, token, key){
                    return false;
                }
                self.edit(upper, &new_def)
            }
        }
    }

    fn rm_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, upper: &String, key: &i64 ) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.rm_remote(client, config, token, key)
            }
            None => {
                /* Not allowed to happen */
                return false
            }
        }
    }

    fn import_remote_inner(self: &mut Self, upper: &String, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.import_remote(client, config, token);
                return true;
            }
            None => {
                /* Not allowed to happen */
                return false
            }
        }
    }
}

impl cache::NestedCache<String, i64, parts::Part> for PartTypes {
    fn add_inner(self: &mut Self, upper: &String, key: &i64, value: &parts::Part) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.add(key, value)
            }
            None => {
                /* Create new part type since doesn't exist */
                let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                if !new_def.add(key, value){
                    return false;
                }
                self.add(upper, &new_def)
            }
        }
    }

    fn add_item_inner(self: &mut Self, upper: &String, item: cache::Item<i64, parts::Part>) -> bool {
        match self.get_mut_value(upper){
            Some(v) => {
                v.add_item(item)
            }
            None => {
                /* Create new part type since doesn't exist */
                let mut new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                if !new_def.add_item(item){
                    return false;
                }
                self.add(upper, &new_def)
            }
        }
    }

    fn add_vec_inner( self: &mut Self, upper: &String, items: &Vec<parts::Part>) -> bool {
        let mut item_vec = Vec::new();
        for item in items {
            item_vec.push( item.into_item());
        }
        self.add_vec_item_inner(upper, &item_vec);

        return true;
    }

    fn add_vec_item_inner( self: &mut Self, upper: &String, items: &Vec<cache::Item<i64, parts::Part>>) -> bool {
        let mut any_added = false;

        let ptype = match self.get_mut_value(upper){
            Some(v) => v,
            None => {
                /* Create new part type since doesn't exist */
                let new_def = partcache::PartTypeDef::new(upper, Vec::new(), Some(1));
                if !self.add(upper, &new_def) {
                    return false;
                }
                self.get_mut_value(upper).unwrap()
            }
        };
        for item in items.iter() {
            if !ptype.exists(&item.key) {
                ptype.add_item(item.clone());
                any_added = true;
            }
        }
        return any_added;
    }

    fn clear_inner( self: &mut Self, upper: &String ) {
        match self.get_mut_value(upper){
            Some(v) => v.clear(),
            None => return ()
        }
    }

    fn edit_inner(self: &mut Self, upper: &String, key: &i64, value: &parts::Part) -> bool {
        match self.get_mut_value(upper){
            Some(v) => v.edit(key, value),
            None => false
        }
    }

    fn exists_inner( self: &Self, upper: &String, key: &i64 ) -> bool {
        match self.get_value(upper){
            Some(v) => v.exists(key),
            None => false
        }
    }

    fn get_inner( self: &Self, upper: &String, key: &i64 ) -> Option<&cache::Item<i64, parts::Part>> {
        match self.get_value(upper){
            Some(v) => v.get(key),
            None => None
        }
    }

    fn get_mut_inner( self: &mut Self, upper: &String, key: &i64 ) -> Option<&mut cache::Item<i64, parts::Part>> {
        match self.get_mut_value(upper){
            Some(v) => v.get_mut(key),
            None => None
        }
    }

    fn get_value_inner( self: &Self, upper: &String, key: &i64 ) -> Option<&parts::Part> {
        match self.get_value(upper){
            Some(v) => v.get_value(key),
            None => None
        }
    }

    fn get_value_mut_inner( self: &mut Self, upper: &String, key: &i64 ) -> Option<&mut parts::Part> {
        match self.get_mut_value(upper){
            Some(v) => v.get_mut_value(key),
            None => None
        }
    }

    fn is_empty_inner( self: &Self, upper: &String ) -> bool {
        match self.get_value(upper){
            Some(v) => v.is_empty(),
            None => true
        }
    }

    fn is_selected_inner( self: &Self, upper: &String, key: &i64) -> bool {
        match self.get_value(upper){
            Some(v) => v.is_selected(key),
            None => false
        }
    }

    fn iter_inner( self: &Self, upper: &String) -> Option<std::slice::Iter<'_, cache::Item<i64, parts::Part>>> {
        match self.get_value(upper){
            Some(v) => Some( v.iter() ),
            None => None
        }
    }

    fn iter_mut_inner( self: &mut Self, upper: &String) -> Option<std::slice::IterMut<'_, cache::Item<i64, parts::Part>>> {
        match self.get_mut_value(upper){
            Some(v) => Some( v.iter_mut() ),
            None => None
        }
    }

    fn keys_inner( self: &Self, upper: &String) -> Vec<i64> {
        match self.get_value(upper){
            Some(v) => v.keys(),
            None => Vec::new()
        }
    }

    fn len_inner( self: &Self, upper: &String ) -> usize {
        match self.get_value(upper){
            Some(v) => v.len(),
            None => 0
        }
    }

    fn rm_inner( self: &mut Self, upper: &String, key: &i64) {
        match self.get_mut_value(upper){
            Some(v) => v.rm(key),
            None => ()
        }
    }

    fn select_inner( self: &mut Self, upper: &String, key: &i64) -> bool {
        self.select(upper);
        match self.get_mut_value(upper){
            Some(v) => {
                /* Select both the upper and lower caches */
                v.select(key)
            },
            None => false
        }
    }

    fn unselect_inner( self: &mut Self, upper: &String) {
        match self.get_mut_value(upper){
            Some(v) => v.unselect(),
            None => ()
        }
    }

    fn get_selected_inner( self: &Self, upper: &String) -> Option<i64> {
        match self.get_value(upper){
            Some(v) => v.get_selected(),
            None => None
        }
    }

    fn values_inner( self: &Self, upper: &String) -> Vec<parts::Part> {
        match self.get_value(upper){
            Some(v) => v.values(),
            None => Vec::new()
        }
    }

    fn search_inner( self: &Self, upper: &String, query: &str ) -> Option<Vec<parts::Part>> {
        match self.get_value(upper) {
            Some(v) => {
                Some(v.search(query))
            },
            None => None
        }
    }

    fn search_all_inner( self: &Self, query: &str ) -> Vec<parts::Part> {
        let mut parts: Vec<parts::Part> = Vec::new();
        for ptype in self.values() {
            parts.append( &mut ptype.search(query).clone() );
        }
        return parts;
    }
}

impl FuzzySearch<str, partcache::PartTypeDef> for PartTypes {
    fn search( self: &Self, query: &str ) -> Vec<partcache::PartTypeDef> {
        self.iter()
            .filter(|x| x.key.contains(query) )
            .map(|x| x.value.clone())
            .collect::<Vec<partcache::PartTypeDef>>()
    }
}

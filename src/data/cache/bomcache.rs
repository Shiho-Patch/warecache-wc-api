use crate::boms;
use super::cache;
use crate::api;

impl cache::IntoItem<u64> for boms::Bom {
    fn into_item(&self) -> cache::Item<u64, Self> {
        cache::Item{
            key: self.ipn,
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct BomCache(cache::Cache<u64, boms::Bom>);

impl BomCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self { 
            0: cache::Cache::new(init_size)
        }
    }
}

impl std::ops::Deref for BomCache {
    type Target = cache::Cache<u64, boms::Bom>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for BomCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<u64, boms::Bom> for BomCache {
    fn init_remote( self: &mut Self, config: &api::config::Config ) -> bool {
        self.clear();

        /* Get all boms */
        let bom_vec = match api::bom::get_all(config) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Add to cache */
        self.add_vec(&bom_vec)
    }

    fn add_remote(self: &mut Self, config: &api::config::Config, key: &u64, value: &boms::Bom ) -> bool {
        /* Check if bom exists in server first */
        if *key != 0 && api::bom::check_exists(config, *key) {
            /* Part already exists, don't make a new one */
            return false;
        }

        /* Add to server to ensure that the bom is added properly, and the correrct ipn is given */
        let new_bom = match api::bom::new(config, value) {
            Ok(p) => p,
            Err(_) => return false
        };


        self.add(&new_bom.ipn, &new_bom);
        return true;        
    }

    fn add_vec_remote(self: &mut Self, config: &api::config::Config, items: &Vec<boms::Bom> ) -> bool {
        if items.is_empty() {
            return false;
        }

        for bom in items.iter(){
            if !self.add_remote(config, &bom.ipn, &bom ){
                /* Cut short early if any failures occur */
                return false;
            } 
        }

        return true;
    }

    fn get_remote(self: &mut Self, config: &api::config::Config, key: &u64) -> bool {
        match api::bom::get(config, *key) {
            Ok(v) => self.add(&v.ipn, &v),
            Err(_) => false
        }
    }

    fn edit_remote(self: &mut Self, config: &api::config::Config, key: &u64 ) -> bool {
        /* Get local copy to send to remote */
        let local_bom = match self.get_value(key) {
            Some(v) => v,
            None => return false
        };
        match api::bom::edit( config, &local_bom) {
            Ok(v) => return v,
            Err(_) => return false
        }
    }

    fn update_local(self: &mut Self, config: &api::config::Config, key: &u64 ) -> bool {
        /* Get remote bom */
        let remote_bom = match api::bom::get(config, *key) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Edit local copy with remote info */
        self.edit(key, &remote_bom)
    }

    fn rm_remote(self: &mut Self, config: &api::config::Config, key: &u64 ) -> bool {
        match api::bom::rm(config, *key) {
            Ok(_) => {
                self.rm(key);
                return true;
            }
            Err(_) => return false
        }
    }
}
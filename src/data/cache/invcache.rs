use crate::invs;
use super::cache;
//use crate::api;

impl cache::IntoItem<String> for invs::Inv {
    fn into_item(&self) -> cache::Item<String, Self> {
        cache::Item{
            key: self.name.clone(),
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone)]
pub struct InvCache(cache::Cache<String, invs::Inv>);

impl InvCache {
    pub fn new(init_size: Option<usize>) -> Self {
        Self { 
            0: cache::Cache::new(init_size)
        }
    }
}

impl std::ops::Deref for InvCache {
    type Target = cache::Cache<String, invs::Inv>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for InvCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl InvCache {
    /// Get inventory location from cache
    pub fn get_location( self: &Self, inv_name: &str, loc_ipn: u64 ) -> Option<invs::Location> {
        match self.get_value(&inv_name.to_string()){
            Some(v) => Some(v.get_location(loc_ipn)),
            None => None
        }
    }

    /// Get inventory container from cache
    pub fn get_container( self: &mut Self, inv_name: &str, loc_ipn: u64, container_ipn: u64 ) -> Option<invs::Container> {
        match self.get_mut_value(&inv_name.to_string()) {
            Some(v) => Some(v.get_location(loc_ipn).get_container(container_ipn).clone()),
            None => None
        }
    }

}
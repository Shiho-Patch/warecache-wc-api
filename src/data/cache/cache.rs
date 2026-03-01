use std::collections::HashMap;

use serde::{Serialize, Deserialize};

// use crate::data::search;
use crate::api::config;
use crate::api::auth;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Item<K, V> {
    pub key: K,
    pub value: V
}

impl <K, V: Clone>Item<K, V> {
    pub fn new( key: K, val: V ) -> Self {
        Item {
            key: key,
            value: val
        }
    }

    pub fn edit( self: &mut Self, val: &V) {
        self.value = val.clone()
    }

}

pub trait IntoItem<K> {
    fn into_item(&self) -> Item<K, Self> where Self: Sized;
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(bound(serialize = "K: Serialize + PartialEq + Clone, V: Serialize + Clone",
              deserialize = "K: Deserialize<'de> + PartialEq + Clone, V: Deserialize<'de> + Clone"))]
pub struct Cache<K: PartialEq + Clone, V: Clone> {
    data: Vec<Item<K, V>>,
    #[serde(skip)]
    selected: Option<K>,
}

impl <K: Eq + std::hash::Hash + Clone, V: Clone>  From<Cache<K, V>> for HashMap<K, V> {
    fn from(cache: Cache<K, V>) -> Self {
        let mut map = HashMap::new();
        for item in cache.data.iter() {
            map.insert( item.key.clone(), item.value.clone() );
        }
        return map;
    }
}

impl <K: Eq + std::hash::Hash + Clone, V: Clone + IntoItem<K>>  Into<Cache<K, V>> for HashMap<K, V>  {
    fn into(self) -> Cache<K, V> {
        let mut cache = Cache::new( Some(self.len()) );
        for item in self.iter() {
            cache.add(item.0, item.1);
        }
        return cache;
    }
}


impl<K: PartialEq + Clone, V: Clone + IntoItem<K>> Cache<K, V> {
    pub fn new ( init_size: Option<usize>) -> Self {
        match init_size {
            Some(v) => {
                Self{
                    data: Vec::with_capacity(v),
                    selected: None
                }
            }
            None => {
                Self {
                    data: Vec::new(),
                    selected: None
                }
            }
        }
    }

    pub fn len( self: &Self ) -> usize {
        self.data.len()
    }

    pub fn is_empty( self: &Self ) -> bool {
        self.data.is_empty()
    }

    pub fn get( self: &Self, key: &K ) -> Option<&Item<K, V>> {
        self.data.iter().find( |x| x.key == *key ).clone()
    }

    pub fn get_mut( self: &mut Self, key: &K ) -> Option<&mut Item<K, V>> {
        self.data.iter_mut().find( |x| x.key == *key )
    }

    pub fn get_value( self: &Self, key: &K ) -> Option<&V> {
        match self.data.iter().find( |x| x.key == *key ){
            Some(v) => Some(&v.value),
            None => None
        }
    }

    pub fn get_mut_value( self: &mut Self, key: &K ) -> Option<&mut V> {
        match self.data.iter_mut().find( |x| x.key == *key ) {
            Some(v) => Some(&mut v.value),
            None => None
        }
    }

    pub fn exists( self: &Self, key: &K ) -> bool {
        match self.data.iter().find(|x| x.key == *key) {
            Some(_) => true,
            None => false
        }
    }

    pub fn keys( self: &Self ) -> Vec<K> {
        self.data.iter().map(|x| x.key.clone() ).collect()
    }

    pub fn values( self: &Self ) -> Vec<V> {
        self.data.iter().map(|x| x.value.clone() ).collect()
    }

    pub fn add(self: & mut Self, key: &K, value: &V ) -> bool {
        /* Check if already added to cache */
        match self.get(key) {
            Some(_) => false,
            None => {
                let item = Item { key: key.clone(), value: value.clone()};
                self.data.push(item);
                true
            }
        }
    }

    pub fn add_item(self: & mut Self, item: Item<K, V> ) -> bool {
        /* Check if already added to cache */
        match self.get(&item.key) {
            Some(_) => false,
            None => {
                self.data.push(item);
                true
            }
        }
    }

    pub fn add_vec( self: &mut Self, items: &Vec<V>) -> bool {
        let mut item_vec = Vec::new();
        for item in items {
            item_vec.push( item.into_item());
        }
        self.add_vec_item(&item_vec);

        return true;   
    }

    pub fn add_vec_item( self: &mut Self, items: &Vec<Item<K, V>>) -> bool {
        let mut any_added = false;
        for item in items.iter() {
            if !self.exists(&item.key) {
                self.add_item(item.clone());
                any_added = true;
            }
        }
        return any_added;
    }

    pub fn edit(self: &mut Self, key: &K, value: &V ) -> bool {
        match self.get_mut(key) {
            Some(v) => {v.edit(value); true},
            None => false
        }
    }

    pub fn rm(self: & mut Self, key: &K) {
        if self.is_selected(key) {
            self.selected = None;
        }
        self.data.retain( |x| x.key != *key );
    }

    /// Remove all items from cache, ensure selections are cleared too
    pub fn clear( self: &mut Self ) {
        self.selected = None;
        self.data.clear();
    }

    /// Select an item from the cache
    pub fn select( self: &mut Self, key: &K) -> bool {
        /* Check if key is present in the cache */
        if self.exists(key) {
            self.selected = Some(key.clone());
            return true;
        }
        else {
            return false;
        }
    }

    /// Deselect the selected item from the cache
    pub fn unselect( self: &mut Self ) {
        self.selected = None;
    }

    /// Check if a specific key has been selected
    pub fn is_selected( self: &Self, key: &K) -> bool {
        match &self.selected {
            Some(v) => {
                return v == key
            },
            None => return false
        }
    }

    pub fn get_selected( self: &Self ) -> Option<K> {
        return self.selected.clone()
    }

    pub fn iter( self: &Self ) -> std::slice::Iter<'_, Item<K, V>> {
        return self.data.iter();
    }

    pub fn iter_mut( self: &mut Self ) -> std::slice::IterMut<'_, Item<K, V>> {
        return self.data.iter_mut();
    }

}

// /// Normal Local Only Functions for Cache to implement
// pub trait CacheHandle<K, V> {
//     /// Add vector of items to cache; assumed to be able to get key from the elements in the vector
//     fn add_vec( self: &mut Self, input_items: &Vec<V>) -> bool;
// }


/// Synchronized writethrough options for cache
pub trait RemoteConnection<K, V> {
    /// Initialize cache from remote server
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> bool;

    // Add key value pair with write through
    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, key: &K, value: &V ) -> Option<i64>;

    // Add vector of items to cache with write through
    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, items: &Vec<V> ) -> bool;

    /// Get item from server, add to local. Fails if exists
    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, key: &K) -> bool;

    /// Edit remote from local; opposite of update
    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, key: &K ) -> bool;

    /// Update local from remote; opposite of edit
    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, key: &K ) -> bool;

    /// Remove key value pair with write through
    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, key: &K ) -> bool;

    /// Import new items from remote
    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> &mut Self;
}


/// Functions for editing in the event of a nested cache structure
/// UK: Upper Key
/// K: Key
/// V: Value
pub trait NestedCache<UK, K, V> {
    /// Length of inner cache
    fn len_inner( self: &Self, upper: &UK ) -> usize;

    /// Empty status of inner cache
    fn is_empty_inner( self: &Self, upper: &UK ) -> bool;

    /// Retrieve immutable item from inner cache
    fn get_inner( self: &Self, upper: &UK, key: &K ) -> Option<&Item<K, V>>;

    /// Retrieve mutable item from inner cache
    fn get_mut_inner( self: &mut Self, upper: &UK, key: &K ) -> Option<&mut Item<K, V>>;

    /// Retrieve immutable value from inner cache
    fn get_value_inner( self: &Self, upper: &UK, key: &K ) -> Option<&V>;

    /// Retrieve mutable value from inner cache
    fn get_value_mut_inner( self: &mut Self, upper: &UK, key: &K ) -> Option<&mut V>;

    /// Check if key value pair exists in inner cache
    fn exists_inner( self: &Self, upper: &UK, key: &K ) -> bool;

    /// Get a vector of keys from the inner cache
    fn keys_inner( self: &Self, upper: &UK) -> Vec<K>;

    /// Get a vector of values from the inner cache
    fn values_inner( self: &Self, upper: &UK) -> Vec<V>;

    /// Add key value pair to inner cache
    fn add_inner(self: &mut Self, upper: &UK, key: &K, value: &V) -> bool;

    /// Add item to inner cache
    fn add_item_inner(self: &mut Self, upper: &UK, item: Item<K, V>) -> bool;

    /// Add vector of values that can be converted into items to the inner cache
    fn add_vec_inner( self: &mut Self, upper: &UK, items: &Vec<V>) -> bool;
    
    /// Add vector of items to the inner cache
    fn add_vec_item_inner( self: &mut Self, upper: &UK, items: &Vec<Item<K, V>>) -> bool;

    /// Edit key value pair of inner cache
    fn edit_inner(self: &mut Self, upper: &UK, key: &K, value: &V) -> bool;

    /// Remove key value pair from inner cache
    fn rm_inner( self: &mut Self, upper: &UK, key: &K);

    /// Clear inner cache
    fn clear_inner( self: &mut Self, upper: &UK );

    /// Select an item from the inner cache
    fn select_inner( self: &mut Self, upper: &UK, key: &K) -> bool;

    /// Unselect an item from the inner cache
    fn unselect_inner( self: &mut Self, upper: &UK);

    /// Get selected item key from inner cache
    fn get_selected_inner( self: &Self, upper: &UK) -> Option<K>;

    /// Check if an inner cache key is selected
    fn is_selected_inner( self: &Self, upper: &UK, key: &K) -> bool;

    /// Return an iterator of all the items in the inner cache
    fn iter_inner( self: &Self, upper: &UK) -> Option<std::slice::Iter<'_, Item<K, V>>>;

    /// Return a mutable iterator of all the items in the inner cache
    fn iter_mut_inner( self: &mut Self, upper: &UK) -> Option<std::slice::IterMut<'_, Item<K, V>>>;

    /// Search inside specific inner
    fn search_inner( self: &Self, upper: &UK, query: &str ) -> Option<Vec<V>>;

    /// Search inside all inner cache
    fn search_all_inner( self: &Self, query: &str ) -> Vec<V>;
    
}

pub trait RemoteInner<UK, K, V> {
    /// Initialize cache from remote server for inner cache
    fn init_remote_inner( self: &mut Self, upper: &UK, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> bool;

    // Add key value pair with write through for inner cache
    fn add_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, key: &K, value: &V ) -> Option<i64>;

    // Add vector of items to cache with write through for inner cache
    fn add_vec_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, items: &Vec<V> ) -> bool;

    /// Get item from server, add to local inner cache. Fails if exists
    fn get_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, key: &K) -> bool;

    /// Edit remote from local for inner cache; opposite of update
    fn edit_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, key: &K ) -> bool;

    /// Update local from remote for inner cache; opposite of edit
    fn update_local_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, key: &K ) -> bool;

    /// Remove key value pair with write through for inner cache
    fn rm_remote_inner(self: &mut Self, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken, upper: &UK, key: &K ) -> bool;

    /// Import new items from remote, into inner cache
    fn import_remote_inner(self: &mut Self, upper: &UK, client: &reqwest::blocking::Client, config: &config::Config, token: &auth::AuthToken ) -> bool;
}

#[cfg(test)]
mod tests{
    #![allow(dead_code)]
    use super::*;

    #[derive(Debug, Clone)]
    struct TestItem {
        ipn: u64,
        data: u64
    }

    impl IntoItem<u64> for TestItem{
        fn into_item(&self) -> Item<u64, Self> where Self: Sized {
            Item {
                key: self.ipn,
                value: self.clone()
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    struct TestItemString {
        ipn: u64,
        data: String
    }

    impl IntoItem<u64> for TestItemString{
        fn into_item(&self) -> Item<u64, Self> where Self: Sized {
            Item {
                key: self.ipn,
                value: self.clone()
            }
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    struct TestItemStringString {
        ipn: String,
        data: String
    }

    impl IntoItem<String> for TestItemStringString{
        fn into_item(&self) -> Item<String, Self> where Self: Sized {
            Item {
                key: self.ipn.clone(),
                value: self.clone()
            }
        }
    }


    #[test]
    fn cache_u64_elements() {
        let c: Cache<u64, TestItem> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);

    }

    #[test]
    fn cache_add_test() {
        let mut c: Cache<u64, TestItemString> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);
        
        let titem1 = TestItemString {
            ipn: 13957124,
            data: String::from("SEORTGUHAW")
        };

        let titem2 = TestItemString {
            ipn: 4524,
            data: String::from("awefhht5aj")
        };

        let titem3 = TestItemString {
            ipn: 578357,
            data: String::from("aw24atjetgjzerwrh")
        };

        c.add(&titem1.ipn, &titem1);
        c.add(&titem2.ipn, &titem2);
        c.add(&titem3.ipn, &titem3);

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        let item = c.get(&4524).unwrap();
        assert_eq!(item.value, titem2);
        assert_eq!(item.key, 4524);

    }


        #[test]
    fn cache_edit_test() {
        let mut c: Cache<u64, TestItemString> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);
        
        let titem1 = TestItemString {
            ipn: 13957124,
            data: String::from("SEORTGUHAW")
        };

        let titem2 = TestItemString {
            ipn: 4524,
            data: String::from("awefhht5aj")
        };

        let titem3 = TestItemString {
            ipn: 578357,
            data: String::from("aw24atjetgjzerwrh")
        };

        c.add(&titem1.ipn, &titem1);
        c.add(&titem2.ipn, &titem2);
        c.add(&titem3.ipn, &titem3);

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        let item = c.get(&4524).unwrap();
        assert_eq!(item.value, titem2);
        assert_eq!(item.key, 4524);

        let titem_edit = TestItemString {
            ipn: 4524,
            data: String::from("35hw36hw36j")
        };        

        assert!(c.edit(&4524, &titem_edit));

        let edited = c.get(&4524).unwrap();
        assert_ne!(edited.value.data, String::from("awefhht5aj"));
        assert_eq!(edited.value.data, String::from("35hw36hw36j"));

        assert_eq!(edited.key, 4524);

    }

    #[test]
    fn cache_exists_u64_test() {
        let mut c: Cache<u64, TestItemString> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);


        let titem1 = TestItemString {
            ipn: 13957124,
            data: String::from("SEORTGUHAW")
        };

        let titem2 = TestItemString {
            ipn: 4524,
            data: String::from("awefhht5aj")
        };

        let titem3 = TestItemString {
            ipn: 578357,
            data: String::from("aw24atjetgjzerwrh")
        };

        c.add(&titem1.ipn, &titem1);
        c.add(&titem2.ipn, &titem2);
        c.add(&titem3.ipn, &titem3);

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        assert!(c.exists(&13957124));
        assert!(c.exists(&4524));
        assert!(c.exists(&578357));
        assert!(!c.exists(&96834870346926));
    }

    #[test]
    fn cache_exists_string_test() {
        let mut c: Cache<String, TestItemStringString> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);

        let ipn1 = String::from("test_item1");
        let ipn2 = String::from("test_item2");
        let ipn3 = String::from("test_item3");
        let ipn_fake = String::from("test_item4");


        let titem1 = TestItemStringString {
            ipn: ipn1.clone(),
            data: String::from("SEORTGUHAW")
        };

        let titem2 = TestItemStringString {
            ipn: ipn2.clone(),
            data: String::from("awefhht5aj")
        };

        let titem3 = TestItemStringString {
            ipn: ipn3.clone(),
            data: String::from("aw24atjetgjzerwrh")
        };

        c.add(&titem1.ipn, &titem1);
        c.add(&titem2.ipn, &titem2);
        c.add(&titem3.ipn, &titem3);

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        assert!(c.exists(&ipn1));
        assert!(c.exists(&ipn2));
        assert!(c.exists(&ipn3));
        assert!(!c.exists(&ipn_fake));


    }
}
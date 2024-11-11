use std::{collections::HashMap, hash::Hash};
use std::borrow::Cow;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cache<K: PartialEq + Clone, V: Clone> {
    data: Vec<Item<K, V>>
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

impl <K: Eq + std::hash::Hash + Clone, V: Clone>  Into<Cache<K, V>> for HashMap<K, V>  {
    fn into(self) -> Cache<K, V> {
        let mut cache = Cache::new( Some(self.len()) );
        for item in self.iter() {
            cache.add(item.0.clone(), item.1.clone());
        }
        return cache;
    }

}


impl<K: PartialEq + Clone, V: Clone> Cache<K, V> {
    pub fn new ( init_size: Option<usize>) -> Self {
        match init_size {
            Some(v) => {
                Self{
                    data: Vec::with_capacity(v),
                }
            }
            None => {
                Self {
                    data: Vec::new(),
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

    pub fn get( self: &Self, key: K ) -> Option<&Item<K, V>> {
        self.data.iter().find( |x| x.key == key ).clone()
    }

    pub fn get_mut( self: &mut Self, key: K ) -> Option<&mut Item<K, V>> {
        self.data.iter_mut().find( |x| x.key == key )
    }

    pub fn check_exists( self: &Self, key: K ) -> bool {
        match self.data.iter().find(|x| x.key == key) {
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

    pub fn add(self: & mut Self, key: K, value: V ) -> bool {
        /* Check if already added to cache */
        match self.get(key.clone()) {
            Some(_) => false,
            None => {
                let item = Item { key: key.clone(), value: value.clone()};
                self.data.push(item);
                true
            }
        }
    }

    pub fn edit(self: &mut Self, key: K, value: V ) -> bool {
        match self.get_mut(key) {
            Some(v) => {v.edit(&value); true},
            None => false
        }
    }

    pub fn rm(self: & mut Self, key: K) {
        self.data.retain( |x| x.key != key );
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn cache_u64_elements() {
        let c: Cache<u64, u64> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);
    }

    #[test]
    fn cache_add_test() {
        let mut c: Cache<u64, String> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);
        
        c.add(13957124, String::from("SEORTGUHAW"));
        c.add(4524, String::from("awefhht5aj"));
        c.add(578357, String::from("aw24atjetgjzerwrh"));

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        let item = c.get(4524).unwrap();
        assert_eq!(item.value, String::from("awefhht5aj"));
        assert_eq!(item.key, 4524);

    }


        #[test]
    fn cache_edit_test() {
        let mut c: Cache<u64, String> = Cache::new(None);
        assert_eq!(c.len(), 0);
        assert_eq!(c.is_empty(), true);
        
        c.add(13957124, String::from("SEORTGUHAW"));
        c.add(4524, String::from("awefhht5aj"));
        c.add(578357, String::from("aw24atjetgjzerwrh"));

        assert_eq!(c.len(), 3);
        assert_eq!(c.is_empty(), false);

        let item = c.get(4524).unwrap();
        assert_eq!(item.value, String::from("awefhht5aj"));
        assert_eq!(item.key, 4524);

        assert!(c.edit(4524, String::from("35hw36hw36j")));

        let edited = c.get(4524).unwrap();
        assert_ne!(edited.value, String::from("awefhht5aj"));
        assert_eq!(edited.value, String::from("35hw36hw36j"));

        assert_eq!(edited.key, 4524);

    }
}
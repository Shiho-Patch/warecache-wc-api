use super::*;
use crate::{parts, prjs, boms};//, sensors, containers};

pub trait FromCache<T>: Sized {
    fn from_cache(value: &T, cache: &DataCache) -> Option<Self>;
    fn from_cache_vec(value: &Vec<T>, cache: &DataCache) -> Vec<Self> {
        let mut v = vec![];

        for val in value.iter() {
            match Self::from_cache(val, cache) {
                Some(x) => v.push(x),
                None => {}
            }
        }
        return v;
    }
}

impl FromCache<prjs::PrjBom> for boms::BomVersion {
    fn from_cache(value: &prjs::PrjBom, cache: &DataCache) -> Option<Self> {
        let read_lock = cache.read().unwrap();
        let bom = read_lock.bom.get_value(&value.ipn)?;

        /* Get version from BOM */
        bom.get_ver(&value.version)
    }
}


impl FromCache<boms::Item> for parts::Part {
    fn from_cache(value: &boms::Item, cache: &DataCache) -> Option<Self> {
        let read_lock = cache.read().unwrap();
        read_lock.part_type.get_value_inner(&value.type_field, &value.ipn).cloned()
    }
}

impl From<parts::Part> for boms::Item {
    fn from(value: parts::Part) -> Self {
        Self {
            type_field: value.ptype,
            ipn: value.ipn,
            q: 0,
            line_number: 0,
        }
    }
}

impl FromCache<prjs::Subprj> for prjs::PrjVersion {
    fn from_cache(value: &prjs::Subprj, cache: &DataCache) -> Option<Self> {
        let read_lock = cache.read().unwrap();
        let prj = read_lock.prj.get_value(&(value.ipn as i64))?;
        prj.get_ver(&value.version)
    }
    
    fn from_cache_vec(value: &Vec<prjs::Subprj>, cache: &DataCache) -> Vec<Self> {
        let mut v = vec![];
        for val in value.iter() {
            match Self::from_cache(&val, cache) {
                Some(x) => {
                    if x.get_total_subprjs() > 0 {
                        v.extend( prjs::PrjVersion::from_cache_vec(&x.subprjs, cache) )
                    }
                    else {
                        v.push(x)
                    }
                },
                None => {}
            }
        }
        return v;
    }
}

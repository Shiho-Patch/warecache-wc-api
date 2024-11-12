/* Data store, cache, and access for system */
use crate::parts;
use crate::boms;
use crate::prjs;
use crate::invs;

use std::collections::HashMap;
//use std::sync::{Arc, RwLock};
//use foyer::{Cache, CacheBuilder};
//use tree_ds::prelude::*;
pub mod ffi;
pub mod cache;

#[derive(Debug, Clone, PartialEq, Eq)]

pub struct Selections{
    /// Part type, with ipn
    pub part: Option<(String, u64)>,
    pub prj: Option<u64>,
    pub bom: Option<u64>,
    /// Inventory with inv name, location, and container ipn
    pub inv: Option<(String, u64, u64)>,
}

impl Selections {
    pub fn new() -> Self {
        Self {
            part: None,
            prj: None,
            bom: None,
            inv: None,
        }
    }
    pub fn unselect_all(self: &mut Self) {
        self.part = None;
        self.prj = None;
        self.bom = None;
        self.inv = None;
    }

    pub fn is_part_type_selected(self: &mut Self, ptype: &str) -> bool {
        match &self.part {
            Some(v) => {
                return v.0 == ptype.to_string();
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_part_selected(self: &mut Self, ptype: &str, ipn: u64 ) -> bool {
        match &self.part {
            Some(v) => {
                return (v.0 == ptype.to_string()) && (v.1 == ipn);
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_bom_selected(self: &mut Self, ipn: u64 ) -> bool {
        match self.bom {
            Some(v) => {
                return v == ipn;
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_prj_selected(self: &mut Self, ipn: u64 ) -> bool {
        match self.prj {
            Some(v) => {
                return v == ipn;
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_inv_selected(self: &mut Self, name: &str) -> bool {
        match &self.inv {
            Some(v) => {
                return v.0 == name.to_string();
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_location_selected(self: &mut Self, inv_name: &str, loc_ipn: u64 ) -> bool {
        match &self.inv {
            Some(v) => {
                return (v.0 == inv_name.to_string()) && (v.1 == loc_ipn);
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_container_selected(self: &mut Self, inv_name: &str, loc_ipn: u64, ipn: u64 ) -> bool {
        match &self.inv {
            Some(v) => {
                return (v.0 == inv_name.to_string()) && (v.1 == loc_ipn) && (v.2 == ipn);
            },
            None => {
                return false;
            }
        }
    }

}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaData {
    /// All part types
    pub part_types: Vec<String>,
    /// All bom IPNs in vector
    pub boms: Vec<u64>,
    /// All project IPNs
    pub prjs: Vec<u64>,
    /// All part IPNs
    pub parts: HashMap<String, Vec<u64>>,
    /// All inventories
    pub invs: Vec<String>,
}

impl From<DataCache> for MetaData {
    fn from(cache: DataCache) -> Self {
        let part_types = cache.get_all_part_types();
        let mut parts = HashMap::new();
        for ptype in &part_types {
            parts.insert( ptype.clone(), cache.get_all_part_ipns(ptype.as_str()).unwrap() );
        }
        Self {
            part_types: part_types,
            boms: cache.get_all_bom_ipns(),
            prjs: cache.get_all_prj_ipns(),
            parts: parts,
            invs: cache.get_all_inv_names(),
        }
    }
}


///Project Tree structure
// pub struct PrjTree {
//     root: Tree<u64, prjs::Prj>
// }

// impl PrjTree {
//     pub fn new() -> Self {
//         Self {
//             root: Tree::new(Some("Projects"))
//         }
//     }
//     pub fn add_prj( self: &mut Self, prj: prjs::Prj ) {
//         self.root.add
//     }
// }


// pub struct PartCache {
//     pub ptype: String,
//     // pub parts: Cache<u64, parts::Part>
//     pub parts: HashMap<u64, parts::Part>
// }

// impl PartCache {
//     pub fn new( name: &str, nparts: usize) -> Self {
//         Self {
//             ptype: name.to_string(),
//             // parts: CacheBuilder::new(nparts).build()
//         }
//     }
// }

#[derive(Debug, Clone)]
pub struct PartType {
    name: String,
    parts: cache::Cache<u64, parts::Part>,
}

impl PartType {
    pub fn new( name: &str ) -> Self {
        Self {
            name: name.to_string(),
            parts: cache::Cache::new(None)
        }
    }

    pub fn add_part( self: &mut Self, part: &parts::Part ) {
        let _ =self.parts.add(part.ipn, part.clone());
    }

    pub fn rm_part( self: &mut Self, ipn: u64 ) {
        let _ =self.parts.rm(ipn);
    }

    pub fn get_part( self: &Self, ipn: u64) -> Option<parts::Part> {
        match self.parts.get(ipn) {
            Some(v) => Some(v.value.clone()),
            None => None
        }
    }

    pub fn edit_part( self: &mut Self, ipn: u64, p: &parts::Part) -> bool {
        self.parts.edit(ipn, p.clone())
    }

    pub fn get_all_ipns( self: &Self ) -> Vec<u64> {
        self.parts.keys()
    }

    pub fn is_empty( self: &Self) -> bool {
        return self.parts.is_empty();
    }

    pub fn len( self: &Self ) -> usize {
        return self.parts.len();
    }

    pub fn contains_key( self: &Self, ipn: u64) -> bool {
        return self.parts.check_exists(ipn);
    }
}


#[derive(Debug, Clone)]
pub struct DataCache {
    pub part_type: Vec<PartType>,
    pub prj: HashMap<u64, prjs::Prj>,
    pub bom: HashMap<u64, boms::Bom>,
    pub inv: HashMap<String, invs::Inv>,
    pub selections: Selections
}

impl DataCache {
    /// Initialize Data Cache
    pub fn new( maxprjs: usize, maxboms: usize, maxinvs: usize, maxptypes: usize  ) -> Self {
        let mut prj_map: HashMap<u64, prjs::Prj> = HashMap::new();
        let mut bom_map: HashMap<u64, boms::Bom> = HashMap::new();
        let mut inv_map: HashMap<String, invs::Inv> = HashMap::new();
        //let mut part_map: HashMap<String, HashMap<u64, parts::Part>> = HashMap::new();
        let mut part_map = Vec::new();


        /* Preallocate */
        prj_map.reserve(maxprjs);
        bom_map.reserve(maxboms);
        inv_map.reserve(maxinvs);
        part_map.reserve(maxptypes);

        Self{
            part_type: part_map,
            prj: prj_map,
            bom: bom_map,
            inv: inv_map,
            selections: Selections::new(),
            // part_type: HashMap::new(),
            // prj: CacheBuilder::new(maxprjs).build(),
            // bom: CacheBuilder::new(maxboms).build(),
            // inv: CacheBuilder::new(maxinv).build(),
        }
    }
    pub fn add_part_type( self: &mut Self, name: &str, maxparts: usize ) {
        //let new_cache = PartCache::new(name, maxparts);
        //self.part_type.insert( name.to_string(), new_cache);
        let map: cache::Cache<u64, parts::Part> = cache::Cache::new(Some(maxparts));
        let part_type = PartType{
            name: name.to_string(),
            parts: map
        };
        self.part_type.push(part_type);
    }

    pub fn rm_part_type( self: &mut Self, name: &str ) {
        self.part_type.retain( |x| x.name != name );        
    }

    pub fn part_type_exists( self: &mut Self, name: &str) -> bool {
        match self.part_type.iter().find(|x| x.name == name) {
            Some(_) => true,
            None => false
        }
    }

    pub fn get_part_type( self: &Self, name: &str ) -> Option<PartType> { 
        match self.part_type.iter().find(|x| x.name == name) {
            Some(v) => Some(v.clone()),
            None => None
        }
    }

    pub fn get_part_type_mut( self: &mut Self, name: &str ) -> Option<&mut PartType> { 
        self.part_type.iter_mut().find(|x| x.name == name)
    }

    pub fn get_all_part_types( self: &Self ) -> Vec<String> {
        self.part_type.iter().map(|x| x.name.to_string() ).collect()
    }

    pub fn get_part_type_selection( self: &Self) -> Option<String> {
        match &self.selections.part {
            Some(v) => return Some(v.0.clone()),
            None => None
        }
    }

    pub fn get_part_selection( self: &Self) -> Option<parts::Part> {
        match &self.selections.part {
            Some(v) => {
                self.get_part(&v.0, v.1)
            },
            None => None
        }
    }


    pub fn add_prj( self: &mut Self, prj: prjs::Prj ) {
        self.prj.insert(prj.ipn, prj);
    }

    /// Get project from the cache 
    pub fn get_prj( self: &Self, ipn: u64 ) -> prjs::Prj {
        // self.prj.get(&ipn).unwrap().value().clone()
        self.prj.get(&ipn).unwrap().clone()
    }

    pub fn get_all_prj( self: &Self ) -> Vec<prjs::Prj> {
        let mut all: Vec<prjs::Prj> = Vec::new();
        for prj in self.prj.iter() {
            all.push(prj.1.clone());
        }
        return all;
    }

    pub fn get_all_prj_ipns( self: &Self) -> Vec<u64> {
        return self.prj.values().into_iter().map(|x| x.ipn).collect();
    }

    pub fn get_toplevel_ipns( self: &Self ) -> Vec<u64> {
        let mut top_ipns: Vec<u64> = Vec::new();
        let mut subprj_ipns: Vec<u64> = Vec::new();

        /* Add all ipns that are subprojects to array */
        for ipn in self.prj.keys() {
            if !subprj_ipns.contains(ipn) {
                subprj_ipns.push(*ipn);
            }
        }

        for prj in self.prj.values() {
            /* Retrieve the latest version */
            let latest = match prj.versions.last(){
                Some(v) => v,
                None => return top_ipns
            };

            /* If there are no subprojects, it can't be a  */
            if !latest.subprjs.is_empty() {
                
                /* Check if project is a subproject of other projects */
                if !subprj_ipns.contains(&prj.ipn) {
                    top_ipns.push(prj.ipn);
                }
            }
        }
        return top_ipns;
    }


    pub fn get_all_toplevel_prj( self: &Self ) -> Vec<prjs::Prj> {
        let mut all: Vec<prjs::Prj> = Vec::new();
        let top_ipns = Self::get_toplevel_ipns(self);

        for ipn in top_ipns {
            all.push(self.prj.get(&ipn).unwrap().clone());
        }

        return all;
    }

    pub fn rm_prj( self: &mut Self, ipn: u64 ) {
        self.prj.remove(&ipn);
    }

    pub fn get_prj_selection( self: &Self) -> Option<prjs::Prj> {
        match self.selections.prj {
            Some(v) => {
                Some(self.get_prj(v))
            },
            None => None
        }
    }

    pub fn add_bom( self: &mut Self, bom: boms::Bom ) {
        self.bom.insert(bom.ipn, bom);
    }

    /// Get bom from cache
    pub fn get_bom( self: &Self, ipn: u64 ) -> boms::Bom {
        // self.bom.get(&ipn).unwrap().value().clone()
        self.bom.get(&ipn).unwrap().clone()
    }

    pub fn rm_bom( self: &mut Self, ipn: u64 ) {
        self.bom.remove(&ipn);
    }

    pub fn get_all_bom_ipns( self: &Self) -> Vec<u64> {
        return self.bom.values().into_iter().map(|x| x.ipn).collect();
    }

    pub fn add_part( self: &mut Self, ptype: &str, part: &parts::Part ) {
        /* Part type already exists, don't need to create */
        match self.part_type.iter_mut().find(|x| x.name == ptype ) {
            Some(v) => {
                v.add_part(part);
            },
            None => {
                self.add_part_type(ptype, 10);
                self.part_type.iter_mut().find(|x| x.name == ptype ).unwrap().add_part(part);
            }
        }

        // match self.part_type.get_mut(ptype) {
        //     Some(v) => {
        //         v.insert(part.ipn, part_clone);
        //         assert!(v.contains_key(&part.ipn));
        //     },
        //     None => {
        //         let mut new_ptype = HashMap::new();
        //         new_ptype.insert(1, part_clone);
        //         assert!(new_ptype.contains_key(&part.ipn));
        //         let _ = self.part_type.insert(ptype.to_string(), new_ptype );
        //     }
        // };
    }

    /// Get part from cache
    pub fn get_part( self: &Self, ptype: &str, ipn: u64 ) -> Option<parts::Part> {
        match self.get_part_type(ptype) {
            Some(v) => {
                match v.get_part(ipn) {
                    Some(p) => {
                        Some(p.clone())
                    },
                    None => None
                }
            },
            None => None
        }
    }

    pub fn get_bom_selection( self: &Self) -> Option<boms::Bom> {
        match self.selections.bom {
            Some(v) => {
                Some(self.get_bom(v))
            },
            None => None
        }
    }

    pub fn rm_part( self: &mut Self, ptype: &str, ipn: u64 ) -> bool {
        match self.get_part_type_mut(ptype) {
            Some(v) => {
                v.rm_part(ipn);
                return true;
            },
            None => return false
        }
    }

    pub fn get_all_part_ipns( self: &Self, ptype: &str) -> Option<Vec<u64>> {
        match self.get_part_type(ptype) {
            Some(v) => Some(v.get_all_ipns()),
            None => None
        }
    }

    pub fn add_inv( self: &mut Self, inv: invs::Inv ) {
        self.inv.insert(inv.name.to_string(), inv);
    }

    /// Get inventory from cache
    pub fn get_inv( self: &Self, name: &str ) -> invs::Inv {
        self.inv.get(name).unwrap().clone()
    }

    /// Get inventory location from cache
    pub fn get_location( self: &mut Self, inv_name: &str, loc_ipn: u64 ) -> invs::Location {
        self.inv.get_mut(inv_name).unwrap().get_location(loc_ipn)
    }

    /// Get inventory container from cache
    pub fn get_container( self: &mut Self, inv_name: &str, loc_ipn: u64, container_ipn: u64 ) -> invs::Container {
        self.inv.get_mut(inv_name).unwrap().get_location(loc_ipn).get_container(container_ipn).clone()
    }

    pub fn rm_inv( self: &mut Self, name: &str ) {
        self.inv.remove(name);
    }

    pub fn get_all_inv_names( self: &Self) -> Vec<String> {
        return self.inv.values().into_iter().map(|x| x.name.clone()).collect();
    }


    pub fn get_inv_selection( self: &Self) -> Option<invs::Inv> {
        match &self.selections.inv {
            Some(v) => {
                Some(self.get_inv(&v.0))
            },
            None => None
        }
    }

    pub fn get_loc_selection( self: &mut Self) -> Option<invs::Location> {
        match self.selections.inv.clone() {
            Some(v) => {
                Some(self.get_location(&v.0, v.1).clone())
            },
            None => None
        }
    }

    pub fn get_container_selection( self: &mut Self) -> Option<invs::Container> {
        match self.selections.inv.clone() {
            Some(v) => {
                Some(self.get_container(&v.0, v.1, v.2).clone())
            },
            None => None
        }
    }


    


}



#[cfg(test)]
mod tests{
    fn setup_cache() -> DataCache {
        let maxprjs = 10;
        let maxboms = 10;
        let maxinvs = 10;
        let maxptypes = 10;
        return DataCache::new(maxprjs, maxboms, maxinvs, maxptypes);
    }

    use super::*;
    #[test]
    fn part_type_tests(){
        let maxparts = 10;

        /* Setup data cache */
        let mut dc = setup_cache();

        /* Add new part type and check it is present */
        let ptype_test_name = "Opamps";
        dc.add_part_type(ptype_test_name, maxparts);

        /* Check that the part type exists, should not be any parts there */
        assert!( dc.part_type_exists(ptype_test_name) );
        assert!( dc.get_part_type(ptype_test_name).unwrap().is_empty() );

        let mock = parts::mock_part();
        let mock_ipn = mock.ipn;
        /* Add mock part */
        dc.add_part(ptype_test_name, &mock.clone());

        /* Should now contain the part */
        assert!( !(dc.get_part_type(ptype_test_name).unwrap().is_empty()) );
        assert!( dc.get_part_type(ptype_test_name).unwrap().contains_key(mock_ipn) );

        /* Get part back from cache */
        let part_dut = dc.get_part(ptype_test_name, mock_ipn).unwrap();
        assert_eq!(mock, part_dut);

        /* Delete part */
        dc.rm_part(ptype_test_name, mock_ipn);

        /* Should no longer have any parts in the cache */
        assert_eq!(dc.get_part_type(ptype_test_name).unwrap().len(), 0);
        assert!((dc.get_part_type(ptype_test_name).unwrap().is_empty()) );
  
    }

    #[test]
    fn prj_tests(){
        /* Setup data cache */
        let mut dc = setup_cache();
        let mock = prjs::mock_prj();

        /* Ensure no projects in cache */
        assert!(dc.prj.is_empty());

        /* Add project */
        dc.add_prj(mock.clone());
        
        /* Check that project was added */
        assert!(!(dc.prj.is_empty()));
        assert!(dc.prj.contains_key(&mock.ipn));

        /* Get project from cache and compare */
        let dut = dc.get_prj(mock.ipn);
        assert_eq!(dut, mock);

        /* Remove project from cache */
        dc.rm_prj(mock.ipn);

        /* Ensure that nothing remains */
        assert!(dc.prj.is_empty());

    }

    #[test]
    fn bom_tests(){
        /* Setup data cache */
        let mut dc = setup_cache();
        let mock = boms::mock_bom();

        /* Ensure no projects in cache */
        assert!(dc.bom.is_empty());

        /* Add project */
        dc.add_bom(mock.clone());
        
        /* Check that project was added */
        assert!(!(dc.bom.is_empty()));
        assert!(dc.bom.contains_key(&mock.ipn));

        /* Get project from cache and compare */
        let dut = dc.get_bom(mock.ipn);
        assert_eq!(dut, mock);

        /* Remove project from cache */
        dc.rm_bom(mock.ipn);

        /* Ensure that nothing remains */
        assert!(dc.bom.is_empty());

    }

    #[test]
    fn inv_tests(){
        /* Setup data cache */
        let mut dc = setup_cache();
        let mock = invs::mock_inv();

        /* Ensure no projects in cache */
        assert!(dc.inv.is_empty());

        /* Add project */
        dc.add_inv(mock.clone());
        
        /* Check that project was added */
        assert!(!(dc.inv.is_empty()));
        assert!(dc.inv.contains_key(&mock.name));

        /* Get project from cache and compare */
        let dut = dc.get_inv(&mock.name);
        assert_eq!(dut, mock);

        /* Remove project from cache */
        dc.rm_inv(&mock.name);

        /* Ensure that nothing remains */
        assert!(dc.inv.is_empty());

    }
}
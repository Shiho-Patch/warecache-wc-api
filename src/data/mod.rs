/* Data store, cache, and access for system */
use crate::parts;
use crate::boms;
use crate::prjs;
use crate::invs;

use std::collections::HashMap;
//use foyer::{Cache, CacheBuilder};
//use tree_ds::prelude::*;


pub mod ffi;
pub struct MetaData {
    /// Number of parts for each part type
    pub part_types: HashMap<String, usize>,
    /// Number of BOMs
    pub bom_count: usize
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

pub struct DataCache {
    // pub part_type: HashMap<String, PartCache>,
    // pub prj: Cache<u64, prjs::Prj>,
    // pub bom: Cache<u64, boms::Bom>,
    // pub inv: Cache<String, invs::Inv>,
    pub part_type: HashMap<String, HashMap<u64, parts::Part>>,
    pub prj: HashMap<u64, prjs::Prj>,
    pub bom: HashMap<u64, boms::Bom>,
    pub inv: HashMap<String, invs::Inv>,
}

impl DataCache {
    /// Initialize Data Cache
    pub fn new( maxprjs: usize, maxboms: usize, maxinvs: usize, maxptypes: usize  ) -> Self {
        let mut prj_map: HashMap<u64, prjs::Prj> = HashMap::new();
        let mut bom_map: HashMap<u64, boms::Bom> = HashMap::new();
        let mut inv_map: HashMap<String, invs::Inv> = HashMap::new();
        let mut part_map: HashMap<String, HashMap<u64, parts::Part>> = HashMap::new();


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
            // part_type: HashMap::new(),
            // prj: CacheBuilder::new(maxprjs).build(),
            // bom: CacheBuilder::new(maxboms).build(),
            // inv: CacheBuilder::new(maxinv).build(),
        }
    }
    pub fn new_part_type( self: &mut Self, name: &str, maxparts: usize ) {
        //let new_cache = PartCache::new(name, maxparts);
        //self.part_type.insert( name.to_string(), new_cache);
        let mut new_type: HashMap<u64, parts::Part> = HashMap::new();
        new_type.reserve(maxparts);
        self.part_type.insert(name.to_string(), new_type);
    }

    pub fn rm_part_type( self: &mut Self, name: &str ) {
        self.part_type.remove( name );
    }

    pub fn get_all_part_types( self: &Self ) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for ptype in self.part_type.keys() {
            all.push( ptype.clone() );
        }
        return all;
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

    pub fn add_part( self: &mut Self, ptype: &str, part: parts::Part ) {
        self.part_type.get_mut(ptype).unwrap().insert(part.ipn, part);
    }

    /// Get part from cache
    pub fn get_part( self: &Self, ptype: &str, ipn: u64 ) -> parts::Part {
        self.part_type.get(ptype).unwrap().get(&ipn).unwrap().clone()
    }

    pub fn rm_part( self: &mut Self, ptype: &str, ipn: u64 ) {
        self.part_type.get_mut(ptype).unwrap().remove(&ipn);
    }

    pub fn add_inv( self: &mut Self, inv: invs::Inv ) {
        self.inv.insert(inv.name.to_string(), inv);
    }

    /// Get bom from cache
    pub fn get_inv( self: &Self, name: &str ) -> invs::Inv {
        self.inv.get(name).unwrap().clone()
    }

    pub fn rm_inv( self: &mut Self, name: &str ) {
        self.inv.remove(name);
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
        dc.new_part_type(ptype_test_name, maxparts);

        /* Check that the part type exists, should not be any parts there */
        assert!( dc.part_type.contains_key(ptype_test_name) );
        assert!( dc.part_type[ptype_test_name].is_empty() );

        let mock = parts::mock_part();
        let mock_ipn = mock.ipn;
        /* Add mock part */
        dc.add_part(ptype_test_name, mock.clone());

        /* Should now contain the part */
        assert!( !(dc.part_type[ptype_test_name].is_empty()) );
        assert!( dc.part_type[ptype_test_name].contains_key(&mock_ipn) );

        /* Get part back from cache */
        let part_dut = dc.get_part(ptype_test_name, mock_ipn);
        assert_eq!(mock, part_dut);

        /* Delete part */
        dc.rm_part(ptype_test_name, mock_ipn);

        /* Should no longer have any parts in the cache */
        assert!( dc.part_type[ptype_test_name].is_empty() );
  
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
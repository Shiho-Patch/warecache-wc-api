/* Data store, cache, and access for system */

pub mod ffi;

use crate::api::{self};
use crate::{sensors, containers, boms, parts}; // prjs};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
pub mod cache;
use cache::*;

pub mod search;
use search::*;

pub mod import;

pub mod analytics;

use std::collections::HashMap;
//use std::sync::{Arc, RwLock};
//use foyer::{Cache, CacheBuilder};
//use tree_ds::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]

pub struct Selections{
    /// Inventory with inv name, location, and container ipn
    pub inv: Option<(String, u64, u64)>,
}

impl Selections {
    pub fn new() -> Self {
        Self {
            inv: None,
        }
    }
    pub fn clear(self: &mut Self) {
        self.inv = None;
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
    /// All sensors
    pub sensors: Vec<String>,
    /// All containers
    pub containers: Vec<u64>
}

impl From<DataCache> for MetaData {
    fn from(cache: DataCache) -> Self {
        let part_types = cache.part_type.keys();
        let mut parts = HashMap::new();
        for ptype in &part_types {
            parts.insert( ptype.clone(), cache.part_type.get_value(ptype).unwrap().keys() );
        }
        Self {
            part_types: part_types,
            boms: cache.bom.keys(),
            prjs: cache.prj.keys(),
            parts: parts,
            sensors: cache.sensor.keys(),
            containers: cache.container.keys()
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


// #[derive(Debug, Clone)]
// pub struct PartType {
//     name: String,
//     parts: cache::Cache<u64, parts::Part>,
// }

// impl PartType {
//     pub fn new( name: &str ) -> Self {
//         Self {
//             name: name.to_string(),
//             parts: cache::Cache::new(None)
//         }
//     }

//     pub fn add_part( self: &mut Self, part: &parts::Part ) {
//         let _ =self.parts.add(&part.ipn, part);
//     }
//     pub fn add_part_vec( self: &mut Self, parts: &Vec<parts::Part> ) {
//         /* Convert part vector into item vector for cache */
//         let mut item_vec = Vec::new();
//         for p in parts {
//             item_vec.push( p.into_item() );
//         }

//         self.parts.add_vec_item(&item_vec);

//     }

//     pub fn rm_part( self: &mut Self, ipn: u64 ) {
//         let _ =self.parts.rm(&ipn);
//     }

//     pub fn get_part( self: &Self, ipn: u64) -> Option<parts::Part> {
//         match self.parts.get(&ipn) {
//             Some(v) => Some(v.value.clone()),
//             None => None
//         }
//     }

//     pub fn edit_part( self: &mut Self, ipn: u64, p: &parts::Part) -> bool {
//         self.parts.edit(&ipn, p)
//     }

//     pub fn get_all_ipns( self: &Self ) -> Vec<u64> {
//         self.parts.keys()
//     }

//     pub fn is_empty( self: &Self) -> bool {
//         return self.parts.is_empty();
//     }

//     pub fn len( self: &Self ) -> usize {
//         return self.parts.len();
//     }

//     pub fn contains_key( self: &Self, ipn: u64) -> bool {
//         return self.parts.exists(&ipn);
//     }
// }


#[derive(Debug, Clone)]
pub struct DataCache {
    pub state: Arc<AtomicBool>,
    config: api::config::Config,
    pub part_type: PartTypes,
    pub prj: PrjCache,
    pub bom: BomCache,
    pub sensor: SensorCache,
    pub container: ContainerCache,
    pub selections: Selections
}

impl DataCache {
    /// Create new Data Cache
    pub fn new( config: &api::config::Config, maxprjs: usize, maxboms: usize, maxptypes: usize  ) -> Self {
        let prj_map =  PrjCache::new(Some(maxprjs));
        let bom_map = BomCache::new(Some(maxboms));
        let sensor_map= SensorCache::new(Some(128));
        let container_map= ContainerCache::new(Some(8));


        let part_map = PartTypes::new(Some(maxptypes));

        Self{
            state: Arc::new(AtomicBool::new(false)),
            config: config.clone(),
            part_type: part_map,
            prj: prj_map,
            bom: bom_map,
            sensor: sensor_map,
            container: container_map,
            selections: Selections::new(),
        }
    }

    /// Clear the cache for parts, boms, projects, and inventory
    pub fn clear( self: &mut Self) {
        self.state.store(false, Ordering::SeqCst);
        self.part_type.clear();
        self.bom.clear();
        self.prj.clear();
        self.sensor.clear();
        self.container.clear();
        self.selections.clear();
    }

    /// Mark the cache to be cleared out
    pub fn mark_clear( self: &mut Self ) {
        self.state.store(false, Ordering::SeqCst);
    }

    pub fn get_status( self: &Self ) -> bool {
        self.state.load(Ordering::SeqCst)
    }

    pub fn update_cfg( self: &mut Self, config: api::config::Config ) {
        self.config = config.clone();
        self.state.store(false, Ordering::SeqCst);
    }

    /// Initialize cache if the remote server is available
    pub fn init( self: &mut Self ) -> bool {
        if !self.state.load(Ordering::SeqCst) {
            self.clear();
        }

        let server_connected = match api::server::health_check(&self.config) {
            Ok(v) => v,
            Err(_) => return false,
        };
        if server_connected {
            /* Can get data from server; overwrite all current data */

            /* Ensure all existing data is cleared */
            self.clear();

            self.part_type.init_remote(&self.config);
            self.bom.init_remote(&self.config);
            self.prj.init_remote(&self.config);
            //self.inv.init_remote(&self.config);
            self.state.store(true, Ordering::SeqCst);

            return true;
        }
        else {
            /* Server connection failed */
            return false;
        }
    }

    pub fn update_local( self: &mut Self ){
        /* Check if there are any new part types */
        self.part_type.import_remote(&self.config);

        for part_type in self.part_type.keys() {
            let nparts = self.part_type.len_inner(&part_type);
            for pre_ipn in [0..nparts].iter().enumerate() {
                let ipn: u64 = (pre_ipn.0 as u64) + 1;
                self.part_type.update_local_inner(&self.config, &part_type, &ipn);
            }
        }

        self.bom.import_remote(&self.config);
        self.prj.import_remote(&self.config);

        self.container.import_remote(&self.config);
        self.sensor.import_remote(&self.config);
    }

    pub fn clear_selections( self: &mut Self) {
        self.selections.clear();
        self.part_type.unselect_all();
        self.bom.unselect();
        self.prj.unselect();
    }

    pub fn get_container_for_sensor( self: &Self, sn: &str) -> Option<(containers::Container, containers::ContainerPos)> {
        /* Check that sensor exists */
        if self.sensor.exists(&sn.to_string()) {
            let sensor_ipn = self.sensor.get(&sn.to_string()).unwrap().value.ipn;
            let cvec = self.container.iter()
                .filter( |c| c.value.search_sensor(sensor_ipn).is_some())
                .map( |x| (x.value.clone(), x.value.search_sensor(sensor_ipn).unwrap().clone()))
                .collect::<Vec<(containers::Container, containers::ContainerPos)>>();
            if cvec.len() == 1 {
                return Some(cvec[0].clone());
            }
            else {
                return None;
            }
        }
        else {
            return None;
        }
    }

    pub fn get_all_sensors_for_part( self: &Self, ptype: &str, ipn: u64 ) -> Vec<sensors::Sensor> {
        /* Check that part type exists, and that part exists */
        if self.part_type.exists(&ptype.to_string()) && self.part_type.exists_inner(&ptype.to_string(), &ipn) {
            self.sensor.iter()
                .filter(|sensor| (sensor.value.part_type == ptype) && (sensor.value.part_ipn == ipn) )
                .map(|x| x.value.clone())
                .collect::<Vec<sensors::Sensor>>()
        }
        else {
            return vec![];
        }
    }

    pub fn get_part_all_sensor_quantity( self: &Self, ptype: &str, ipn: u64) -> Option<u64> {
        /* Check that part type exists, and that part exists */
        let ptype_exists = self.part_type.exists(&ptype.to_string());
        let part_exists = self.part_type.exists_inner(&ptype.to_string(), &ipn);
        if  ptype_exists && part_exists {
            Some(self.sensor.iter()
                .filter(|sensor| (sensor.value.part_type == ptype) && (sensor.value.part_ipn == ipn) )
                .map(|x| x.value.quantity )
                .sum())
        }
        else {
            return None;
        }
    }
    pub fn get_boms_for_prj_version( self: &Self, prj_ipn: u64, ver: &str ) -> Vec<boms::Bom> {
        /* Check that project exists first */
        let prj = match self.prj.get_value(&prj_ipn) {
            Some(p) => p.clone(),
            None => return vec![]
        };

        let bom_ipns = match prj.get_ver(ver) {
            Some(mut version) => version.get_all_bom_ipns(),
            None => return vec![]
        };

        /* Now that we have the IPNs, can convert to bom structs by looking them up in the cache */
        let mut boms: Vec<boms::Bom> = vec![];

        for ipn in bom_ipns {
            match self.bom.get_value(&ipn) {
                Some(v) => boms.push(v.clone()),
                None => return vec![] /* Bom error, just don't return anything */
            }
        }

        return boms;
    }

    pub fn get_bom_names_for_prj_version( self: &Self, prj_ipn: u64, ver: &str ) -> Vec<String> {
        /* Check that project exists first */
        let prj = match self.prj.get_value(&prj_ipn) {
            Some(p) => p.clone(),
            None => return vec![]
        };

        let mut prj_ver= match prj.get_ver(ver) {
            Some(version) => version,
            None => return vec![]
        };

        let bom_ipns = prj_ver.get_all_bom_ipns();

        /* Now that we have the IPNs, can convert to bom structs by looking them up in the cache */
        let mut names: Vec<String> = vec![];

        for ipn in bom_ipns {
            match self.bom.get_value(&ipn) {
                Some(v) => names.push(v.name.clone()),
                None => return vec![] /* Bom error, just don't return anything */
            }
        }

        return names;
    }

    pub fn get_parts_from_bom(self: &Self, bom: &mut boms::Bom, version: &str) -> Vec<parts::Part> {
        let bom_version = match bom.get_ver(version) {
            Some(v) => v,
            None => return vec![]
        };

        let mut parts = vec![];
        for item in bom_version.items.iter() {
            match self.part_type.get_value(&item.type_field ) {
                Some(v) => {
                    match v.get(&item.ipn) {
                        Some(part) => parts.push(part.value.clone()),
                        None => return vec![]
                    }
                },
                None => return vec![]
            }
        }
        return parts
    }

    pub fn bom_line_to_part(self: &mut Self, line: &boms::Item) -> Option<parts::Part> {
        /* Check if it exists in the local cache */
        if !self.part_type.exists_inner(&line.type_field, &line.ipn) {
            /* Try to get from remote */
            if !self.part_type.get_remote_inner(&self.config, &line.type_field, &line.ipn) {
                /* Couldn't get the part from the remote, it doesn't exist */
                return None;
            }
        }

        /* Whether or not the cache was updated properly from the remote, try and get the new part */
        match self.part_type.get_value_inner(&line.type_field, &line.ipn) {
            Some(v) => return Some(v.clone()),
            /* Something weird happened, just return a null pointer */
            None => return None
        }
    }

}

#[cfg(test)]
mod tests{
    use crate::parts;
    use crate::boms;
    use crate::prjs;


    fn setup_cache() -> DataCache {
        let mock_config = api::config::mock_config();
        let maxprjs = 10;
        let maxboms = 10;
        let maxptypes = 10;
        return DataCache::new(&mock_config, maxprjs, maxboms, maxptypes);
    }

    use super::*;
    #[test]
    fn part_type_tests(){
        let maxparts = 10;

        /* Setup data cache */
        let mut dc = setup_cache();

        /* Add new part type and check it is present */
        let ptype_test_name = String::from("Opamps");
        dc.part_type.new_ptype(&ptype_test_name, Some(maxparts));

        /* Check that the part type exists, should not be any parts there */
        assert!( dc.part_type.exists(&ptype_test_name) );
        assert!( dc.part_type.get_value(&ptype_test_name).unwrap().is_empty() );

        let mock = parts::mock_part();
        let mock_ipn = mock.ipn;
        /* Add mock part */
        dc.part_type.add_inner(&ptype_test_name, &mock_ipn, &mock.clone());

        /* Should now contain the part */
        assert!( !(dc.part_type.is_empty_inner(&ptype_test_name)) );
        assert!( dc.part_type.exists_inner(&ptype_test_name, &mock_ipn) );

        /* Get part back from cache */
        let part_dut = dc.part_type.get_value_inner(&ptype_test_name, &mock_ipn).unwrap();
        assert_eq!(mock, *part_dut);

        /* Delete part */
        dc.part_type.rm_inner(&ptype_test_name, &mock_ipn);

        /* Should no longer have any parts in the cache */
        assert_eq!(dc.part_type.len_inner(&ptype_test_name), 0);
        assert!((dc.part_type.is_empty_inner(&ptype_test_name)) );

    }

    #[test]
    fn prj_tests(){
        /* Setup data cache */
        let mut dc = setup_cache();
        let mock = prjs::mock_prj();

        /* Ensure no projects in cache */
        assert!(dc.prj.is_empty());

        /* Add project */
        dc.prj.add( &mock.ipn, &mock.clone());

        /* Check that project was added */
        assert!(!(dc.prj.is_empty()));
        assert!(dc.prj.exists(&mock.ipn));

        /* Get project from cache and compare */
        let dut = dc.prj.get_value(&mock.ipn).unwrap();
        assert_eq!(*dut, mock);

        /* Remove project from cache */
        dc.prj.rm(&mock.ipn);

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
        dc.bom.add( &mock.ipn, &mock.clone());

        /* Check that project was added */
        assert!(!(dc.bom.is_empty()));
        assert!(dc.bom.exists(&mock.ipn));

        /* Get project from cache and compare */
        let dut = dc.bom.get_value(&mock.ipn).unwrap();
        assert_eq!(*dut, mock);

        /* Remove project from cache */
        dc.bom.rm(&mock.ipn);

        /* Ensure that nothing remains */
        assert!(dc.bom.is_empty());

    }

    #[test]
    fn init_test() {
        let mut dc = setup_cache();
        dc.init();

    }
}

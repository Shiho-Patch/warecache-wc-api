/* Data store, cache, and access for system */

pub mod ffi;

use crate::api::{self};
use crate::{sensors, containers, boms, parts, production, prjs};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
pub mod progress;
pub mod cache;
use cache::*;
use chrono::{DateTime, Utc};

#[cfg(debug_assertions)]
use no_deadlocks::RwLock;
#[cfg(not(debug_assertions))]
use std::sync::RwLock;


pub mod search;
use search::*;

pub mod import;

pub mod analytics;

pub mod sync;

use std::collections::HashMap;
use serde::{Serialize, Deserialize};
//use std::sync::{Arc, RwLock};
//use foyer::{Cache, CacheBuilder};
//use tree_ds::prelude::*;

/// Serializable snapshot of the cache data, excluding token, state, and selections.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheSnapshot {
    pub config: api::config::Config,
    pub last_updated: Option<DateTime<Utc>>,
    pub last_sync_time: Option<DateTime<Utc>>,
    pub part_type: PartTypes,
    pub prj: PrjCache,
    pub bom: BomCache,
    pub sensor: SensorCache,
    pub container: ContainerCache,
    pub production_sources: ProductionSourceCache,
    pub production_orders: ProductionOrderCache,
    pub produced_projects: ProducedProjectCache,
    pub distributors: DistributorCache,
}

#[derive(Debug, Clone, PartialEq, Eq)]

pub struct Selections{
    /// Inventory with inv name, location, and container ipn
    pub inv: Option<(String, i64, i64)>,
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

    pub fn is_location_selected(self: &mut Self, inv_name: &str, loc_ipn: i64 ) -> bool {
        match &self.inv {
            Some(v) => {
                return (v.0 == inv_name.to_string()) && (v.1 == loc_ipn);
            },
            None => {
                return false;
            }
        }
    }

    pub fn is_container_selected(self: &mut Self, inv_name: &str, loc_ipn: i64, ipn: i64 ) -> bool {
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
    pub boms: Vec<i64>,
    /// All project IPNs
    pub prjs: Vec<i64>,
    /// All part IPNs
    pub parts: HashMap<String, Vec<i64>>,
    /// All sensors
    pub sensors: Vec<String>,
    /// All containers
    pub containers: Vec<i64>
}

impl From<&DataCache> for MetaData {
    fn from(cache: &DataCache) -> Self {
        let read_lock = cache.read().unwrap();
        let part_types = (*read_lock).part_type.keys();
        let mut parts = HashMap::new();
        for ptype in &part_types {
            parts.insert( ptype.clone(), read_lock.part_type.get_value(ptype).unwrap().keys() );
        }
        Self {
            part_types: part_types,
            boms: read_lock.bom.keys(),
            prjs: read_lock.prj.keys(),
            parts: parts,
            sensors: read_lock.sensor.keys(),
            containers: read_lock.container.keys()
        }
    }
}


#[derive(Debug, Clone)]
pub struct DataCacheInner {
    pub state: Arc<AtomicBool>,
    config: api::config::Config,
    token: Option<api::auth::AuthToken>,
    pub last_updated: Option<DateTime<Utc>>,
    pub last_sync_time: Option<DateTime<Utc>>,
    pub part_type: PartTypes,
    pub prj: PrjCache,
    pub bom: BomCache,
    pub sensor: SensorCache,
    pub container: ContainerCache,
    pub production_sources: ProductionSourceCache,
    pub production_orders: ProductionOrderCache,
    pub produced_projects: ProducedProjectCache,
    pub distributors: DistributorCache,
    pub selections: Selections
}

pub struct DataCache {
    inner: RwLock<DataCacheInner>,
    /// Atomic login flag — readable without acquiring the RwLock.
    /// Set to true on successful login, false on login failure or auth rejection.
    pub logged_in: AtomicBool,
    /// Shared HTTP client — reuses TCP connections across requests.
    client: reqwest::blocking::Client,
    /// Lock-free progress tracking for init/sync operations.
    pub progress: progress::CacheProgress,
}

impl std::ops::Deref for DataCache {
    type Target = RwLock<DataCacheInner>;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DataCache {
    /// Create new Data Cache
    pub fn new( config: &api::config::Config, maxprjs: usize, maxboms: usize, maxptypes: usize  ) -> Self {
        let prj_map =  PrjCache::new(Some(maxprjs));
        let bom_map = BomCache::new(Some(maxboms));
        let sensor_map= SensorCache::new(Some(128));
        let container_map= ContainerCache::new(Some(8));
        let production_source_map = ProductionSourceCache::new(Some(16));
        let production_order_map = ProductionOrderCache::new(Some(32));
        let produced_project_map = ProducedProjectCache::new(Some(maxprjs));
        let distributor_map = DistributorCache::new(Some(16));

        let part_map = PartTypes::new(Some(maxptypes));

        Self {
            inner: RwLock::new(DataCacheInner {
                state: Arc::new(AtomicBool::new(false)),
                config: config.clone(),
                token: None,
                last_updated: None,
                last_sync_time: None,
                part_type: part_map,
                prj: prj_map,
                bom: bom_map,
                sensor: sensor_map,
                container: container_map,
                production_sources: production_source_map,
                production_orders: production_order_map,
                produced_projects: produced_project_map,
                distributors: distributor_map,
                selections: Selections::new(),
            }),
            logged_in: AtomicBool::new(false),
            client: reqwest::blocking::Client::new(),
            progress: progress::CacheProgress::new(),
        }
    }

    /// Borrow the shared HTTP client.
    pub fn client(&self) -> &reqwest::blocking::Client {
        &self.client
    }

    /// Clear the cache for parts, boms, projects, and inventory
    pub fn clear( self: &Self) {
        let mut write_lock = self.write().unwrap();
        write_lock.state.store(false, Ordering::SeqCst);
        write_lock.last_updated = None;
        write_lock.last_sync_time = None;
        write_lock.part_type.clear();
        write_lock.bom.clear();
        write_lock.prj.clear();
        write_lock.sensor.clear();
        write_lock.container.clear();
        write_lock.production_sources.clear();
        write_lock.production_orders.clear();
        write_lock.produced_projects.clear();
        write_lock.distributors.clear();
        write_lock.selections.clear();
    }

    /// Mark the cache to be cleared out
    pub fn mark_clear( self: &mut Self ) {
        self.write().unwrap().state.store(false, Ordering::SeqCst);
    }

    pub fn get_status( self: &Self ) -> bool {
        self.read().unwrap().state.load(Ordering::SeqCst)
    }

    pub fn update_cfg( self: &mut Self, config: api::config::Config ) {
        let mut write_lock = self.write().unwrap();
        write_lock.config = config.clone();
        write_lock.state.store(false, Ordering::SeqCst);
    }

    /// Check if the system is currently logged in (lock-free atomic read).
    pub fn check_login( self: &Self ) -> bool {
        self.logged_in.load(Ordering::Relaxed)
    }

    /// Invalidate the current login state (e.g. on auth failure).
    pub fn invalidate_login( self: &Self ) {
        self.logged_in.store(false, Ordering::Relaxed);
    }

    /// Login to the remote server and store the token
    pub fn login( self: &mut Self, user: &str, pass: &str ) -> bool {
        let config = self.read().unwrap().config.clone();
        match api::auth::login(&self.client, &config, user, pass) {
            Ok(token) => {
                self.write().unwrap().token = Some(token);
                self.logged_in.store(true, Ordering::Relaxed);
                return true;
            },
            Err(_) => {
                self.logged_in.store(false, Ordering::Relaxed);
                return false;
            }
        }
    }

    /// Login with a pre-existing API token (validates against server).
    /// The token is stored with ttl_seconds=0 (no client-side expiry).
    pub fn login_token( self: &mut Self, token: &str ) -> bool {
        let config = self.read().unwrap().config.clone();
        let auth_token = api::auth::AuthToken::new(token.to_string(), 0);
        match api::api_token::list(&self.client, &config, &auth_token) {
            Ok(_) => {
                self.write().unwrap().token = Some(auth_token);
                self.logged_in.store(true, Ordering::Relaxed);
                return true;
            },
            Err(_) => {
                self.logged_in.store(false, Ordering::Relaxed);
                return false;
            }
        }
    }

    /// Initialize cache if the remote server is available.
    /// If a valid disk cache exists with a last_sync_time, performs incremental
    /// sync instead of a full re-download.
    pub fn init( self: &mut Self ) -> bool {
        use progress::InitPhase;

        if !self.check_login() { return false; }
        /* Get config first  */
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return false
        };

        let server_connected = match api::server::health_check(&self.client, &config) {
            Ok(v) => v,
            Err(_) => return false,
        };

        if !server_connected {
            return false;
        }

        /* Check if we have a valid disk cache that can be incrementally synced */
        let has_disk_cache = self.read().unwrap().state.load(Ordering::SeqCst)
                          && self.read().unwrap().last_sync_time.is_some();

        if has_disk_cache {
            eprintln!("[wc-api] init: disk cache found, running incremental sync");
            self.sync_incremental();
            return true;
        }

        /* No disk cache — full download */
        eprintln!("[wc-api] init: no disk cache, performing full download");
        self.clear();

        self.progress.reset();

        /* Set initial total_items estimate (1 per single-request phase + parts updated later).
         * PartTypes(1) + Parts(unknown yet) + Boms(1) + Projects(1) + Sources(1) + Orders(1) + Produced(1) + Distributors(1) = 8 */
        self.progress.total_items.store(progress::INIT_PHASE_COUNT, Ordering::SeqCst);

        let mut write_lock = self.write().unwrap();

        let mut all_ok = true;

        /* PartTypes + Parts phases (handled together with progress) */
        if !write_lock.part_type.init_remote_with_progress(&self.client, &config, &token, &self.progress) {
            eprintln!("[wc-api] init: part_type.init_remote failed");
            all_ok = false;
        }

        if !write_lock.bom.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: bom.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::Boms);

        if !write_lock.prj.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: prj.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::Projects);

        if !write_lock.production_sources.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: production_sources.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::ProductionSources);

        if !write_lock.production_orders.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: production_orders.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::ProductionOrders);

        if !write_lock.produced_projects.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: produced_projects.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::ProducedProjects);

        if !write_lock.distributors.init_remote(&self.client, &config, &token) {
            eprintln!("[wc-api] init: distributors.init_remote failed");
            all_ok = false;
        }
        self.progress.complete_phase(InitPhase::Distributors);

        if !all_ok {
            std::mem::drop(write_lock);
            eprintln!("[wc-api] init: one or more cache types failed to initialize");
            self.progress.reset();
            self.invalidate_login();
            return false;
        }

        self.progress.phase.store(InitPhase::Done as u8, Ordering::SeqCst);

        write_lock.state.store(true, Ordering::SeqCst);
        let now = Utc::now();
        write_lock.last_updated = Some(now);
        write_lock.last_sync_time = Some(now);

        true
    }

    pub fn update_local( self: &Self ){
        if !self.check_login() { return; }
        /* Get config and token first  */
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return
        };
        let ptypes = self.read().unwrap().part_type.keys();
        let mut write_lock = self.write().unwrap();
        /* Check if there are any new part types */
        write_lock.part_type.import_remote(&self.client, &config, &token);

        for part_type in ptypes {
            write_lock.part_type.import_remote_inner(&part_type, &self.client, &config, &token);
        }

        write_lock.bom.import_remote(&self.client, &config, &token);
        write_lock.prj.import_remote(&self.client, &config, &token);

        write_lock.container.import_remote(&self.client, &config, &token);
        write_lock.sensor.import_remote(&self.client, &config, &token);

        write_lock.production_sources.import_remote(&self.client, &config, &token);
        write_lock.production_orders.import_remote(&self.client, &config, &token);
        write_lock.produced_projects.import_remote(&self.client, &config, &token);
        write_lock.distributors.import_remote(&self.client, &config, &token);

        write_lock.last_updated = Some(Utc::now());
    }

    pub fn update_inv( self: &Self ){
        if !self.check_login() { return; }
        /* Get config and token first  */
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return
        };
        let mut write_lock = self.write().unwrap();
        write_lock.container.import_remote(&self.client, &config, &token);
        write_lock.sensor.import_remote(&self.client, &config, &token);

        write_lock.last_updated = Some(Utc::now());
    }

    pub fn update_parts( self: &Self ){
        if !self.check_login() { return; }
        /* Get config and token first  */
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return
        };
        let ptypes = self.read().unwrap().part_type.keys();
        let mut write_lock = self.write().unwrap();
        /* Check if there are any new part types */
        write_lock.part_type.import_remote(&self.client, &config, &token);

        for part_type in ptypes {
            // let nparts = self.read().unwrap().part_type.len_inner(&part_type);
            // for pre_ipn in self.read().unwrap().part_type.keys_inner(&part_type) {
            //     let ipn: u64 = (pre_ipn.0 as u64) + 1;
            //     write_lock.part_type.update_local_inner(&config, &token, &part_type, &ipn);
            // }
            write_lock.part_type.import_remote_inner(&part_type, &self.client, &config, &token);
        }

        write_lock.last_updated = Some(Utc::now());
    }

    pub fn update_prjs( self: &Self ){
        if !self.check_login() { return; }
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return
        };
        let mut write_lock = self.write().unwrap();
        write_lock.bom.import_remote(&self.client, &config, &token);
        write_lock.prj.import_remote(&self.client, &config, &token);

        write_lock.last_updated = Some(Utc::now());
    }

    /// Get a clone of the current config.
    pub fn get_config( self: &Self ) -> api::config::Config {
        self.read().unwrap().config.clone()
    }

    /// Get a clone of the current token, if any.
    pub fn get_token( self: &Self ) -> Option<api::auth::AuthToken> {
        self.read().unwrap().token.clone()
    }

    /// Check if the stored token has expired
    pub fn is_token_expired( self: &Self ) -> bool {
        match &self.read().unwrap().token {
            Some(t) => t.is_expired(),
            None => true
        }
    }

    /// Get the remaining seconds on the token.
    /// Returns -1 if no token, -2 if no TTL set, 0+ otherwise.
    pub fn get_token_remaining_seconds( self: &Self ) -> i64 {
        match &self.read().unwrap().token {
            Some(t) => t.remaining_seconds(),
            None => -1
        }
    }

    /// Get the last-updated timestamp as Unix epoch seconds. Returns 0 if never updated.
    pub fn get_last_updated( self: &Self ) -> i64 {
        match self.read().unwrap().last_updated {
            Some(dt) => dt.timestamp(),
            None => 0
        }
    }

    /// Create a serializable snapshot of the cache data.
    pub fn snapshot( self: &Self ) -> CacheSnapshot {
        let read_lock = self.read().unwrap();
        CacheSnapshot {
            config: read_lock.config.clone(),
            last_updated: read_lock.last_updated,
            last_sync_time: read_lock.last_sync_time,
            part_type: read_lock.part_type.clone(),
            prj: read_lock.prj.clone(),
            bom: read_lock.bom.clone(),
            sensor: read_lock.sensor.clone(),
            container: read_lock.container.clone(),
            production_sources: read_lock.production_sources.clone(),
            production_orders: read_lock.production_orders.clone(),
            produced_projects: read_lock.produced_projects.clone(),
            distributors: read_lock.distributors.clone(),
        }
    }

    /// Serialize cache data to a JSON file. Returns true on success.
    pub fn dump_to_file( self: &Self, path: &str ) -> bool {
        let snap = self.snapshot();
        let json = match serde_json::to_string_pretty(&snap) {
            Ok(j) => j,
            Err(_) => return false,
        };
        let tmp_path = format!("{}.tmp", path);
        if std::fs::write(&tmp_path, json).is_err() {
            return false;
        }
        match std::fs::rename(&tmp_path, path) {
            Ok(_) => true,
            Err(_) => {
                let _ = std::fs::remove_file(&tmp_path);
                false
            }
        }
    }

    /// Load cache data from a JSON file, replacing current contents. Returns true on success.
    pub fn load_from_file( self: &Self, path: &str ) -> bool {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return false,
        };
        let snap: CacheSnapshot = match serde_json::from_str(&content) {
            Ok(s) => s,
            Err(_) => return false,
        };
        let mut write_lock = self.write().unwrap();
        write_lock.config = snap.config;
        write_lock.last_updated = snap.last_updated;
        write_lock.last_sync_time = snap.last_sync_time;
        write_lock.part_type = snap.part_type;
        write_lock.prj = snap.prj;
        write_lock.bom = snap.bom;
        write_lock.sensor = snap.sensor;
        write_lock.container = snap.container;
        write_lock.production_sources = snap.production_sources;
        write_lock.production_orders = snap.production_orders;
        write_lock.produced_projects = snap.produced_projects;
        write_lock.distributors = snap.distributors;
        write_lock.state.store(true, Ordering::SeqCst);
        true
    }

    pub fn clear_selections( self: &Self) {
        let mut write_lock = self.write().unwrap();
        write_lock.selections.clear();
        write_lock.part_type.unselect_all();
        write_lock.bom.unselect();
        write_lock.prj.unselect();
    }

    pub fn get_container_for_sensor( self: &Self, sn: &str) -> Option<(containers::Container, containers::ContainerPos)> {
        let read_lock = self.read().unwrap();
        /* Check that sensor exists */
        if !read_lock.sensor.exists(&sn.to_string()) {
            return None;
        }
        // TODO: Container sensor map stores numeric sensor IDs but Sensor no longer
        // exposes an id/ipn field. This needs the server's SensorPosition query to
        // reconstruct the mapping. Will be addressed in Phase 5 (DataCache + sync).
        None
    }

    pub fn get_all_sensors_for_part( self: &Self, ptype: &str, ipn: i64 ) -> Vec<sensors::Sensor> {
        let read_lock = self.read().unwrap();
        /* Check that part type exists, and that part exists */
        if read_lock.part_type.exists(&ptype.to_string()) && read_lock.part_type.exists_inner(&ptype.to_string(), &ipn) {
            read_lock.sensor.iter()
                .filter(|sensor| sensor.value.part_type.as_deref() == Some(ptype) && sensor.value.part_ipn == Some(ipn) )
                .map(|x| x.value.clone())
                .collect::<Vec<sensors::Sensor>>()
        }
        else {
            return vec![];
        }
    }

    pub fn get_part_all_sensor_quantity( self: &Self, ptype: &str, ipn: i64) -> Option<i64> {
        let read_lock = self.read().unwrap();
        /* Check that part type exists, and that part exists */
        let ptype_exists = read_lock.part_type.exists(&ptype.to_string());
        let part_exists = read_lock.part_type.exists_inner(&ptype.to_string(), &ipn);
        if  ptype_exists && part_exists {
            Some(read_lock.sensor.iter()
                .filter(|sensor| sensor.value.part_type.as_deref() == Some(ptype) && sensor.value.part_ipn == Some(ipn) )
                .map(|x| x.value.quantity )
                .sum())
        }
        else {
            return None;
        }
    }
    pub fn get_boms_for_prj_version( self: &Self, prj_ipn: i64, ver: &str ) -> Vec<boms::Bom> {
        let read_lock = self.read().unwrap();
        /* Check that project exists first */
        let prj = match read_lock.prj.get_value(&prj_ipn) {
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
            match read_lock.bom.get_value(&ipn) {
                Some(v) => boms.push(v.clone()),
                None => return vec![] /* Bom error, just don't return anything */
            }
        }

        return boms;
    }

    pub fn get_bom_names_for_prj_version( self: &Self, prj_ipn: i64, ver: &str ) -> Vec<String> {
        let read_lock = self.read().unwrap();

        /* Check that project exists first */
        let prj = match read_lock.prj.get_value(&prj_ipn) {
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
            match read_lock.bom.get_value(&ipn) {
                Some(v) => names.push(v.name.clone()),
                None => return vec![] /* Bom error, just don't return anything */
            }
        }

        return names;
    }

    pub fn get_parts_from_bom(self: &Self, bom: &mut boms::Bom, version: &str) -> Vec<parts::Part> {
        let read_lock = self.read().unwrap();

        let bom_version = match bom.get_ver(version) {
            Some(v) => v,
            None => return vec![]
        };

        let mut parts = vec![];
        for item in bom_version.items.iter() {
            match read_lock.part_type.get_value(&item.type_field ) {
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
        if !self.check_login() { return None; }
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return None
        };

        /* Check if it exists in the local cache */
        let exists = self.read().unwrap().part_type.exists_inner(&line.type_field, &line.ipn);
        if !exists {
            /* Try to get from remote */
            if !self.write().unwrap().part_type.get_remote_inner(&self.client, &config, &token, &line.type_field, &line.ipn) {
                /* Couldn't get the part from the remote, it doesn't exist */
                return None;
            }
        }

        /* Whether or not the cache was updated properly from the remote, try and get the new part */
        self.read().unwrap().part_type.get_value_inner(&line.type_field, &line.ipn).cloned()
    }

    pub fn get_many_parts( self: &Self, ids: &[(String, i64)] ) -> Result<api::batch::BatchResponse<parts::Part, (String, i64)>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::part::get_many(&self.client, &config, &token, ids)?;
        let mut write_lock = self.write().unwrap();
        for part in &resp.found {
            write_lock.part_type.add_inner(&part.ptype, &part.ipn, part);
        }
        Ok(resp)
    }

    pub fn get_many_prjs( self: &Self, ipns: &[i32] ) -> Result<api::batch::BatchResponse<prjs::Prj, i32>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::prj::get_many(&self.client, &config, &token, ipns)?;
        let mut write_lock = self.write().unwrap();
        for prj in &resp.found {
            write_lock.prj.add(&prj.ipn, prj);
        }
        Ok(resp)
    }

    pub fn get_many_prj_versions( self: &Self, ids: &[(i32, String)] ) -> Result<api::batch::BatchResponse<prjs::PrjVersion, (i32, String)>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        api::prj::get_many_versions(&self.client, &config, &token, ids)
    }

    pub fn get_many_boms( self: &Self, ipns: &[i32] ) -> Result<api::batch::BatchResponse<boms::Bom, i32>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::bom::get_many(&self.client, &config, &token, ipns)?;
        let mut write_lock = self.write().unwrap();
        for bom in &resp.found {
            write_lock.bom.add(&bom.ipn, bom);
        }
        Ok(resp)
    }

    pub fn get_many_bom_versions( self: &Self, ids: &[(i32, String)] ) -> Result<api::batch::BatchResponse<boms::BomVersion, (i32, String)>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        api::bom::get_many_versions(&self.client, &config, &token, ids)
    }

    pub fn get_many_containers( self: &Self, sns: &[String] ) -> Result<api::batch::BatchResponse<containers::Container, String>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::container::get_many(&self.client, &config, &token, sns)?;
        let mut write_lock = self.write().unwrap();
        for container in &resp.found {
            write_lock.container.add(&container.ipn, container);
        }
        Ok(resp)
    }

    pub fn get_many_sensors( self: &Self, sns: &[String] ) -> Result<api::batch::BatchResponse<sensors::Sensor, String>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::sensor::get_many(&self.client, &config, &token, sns)?;
        let mut write_lock = self.write().unwrap();
        for sensor in &resp.found {
            write_lock.sensor.add(&sensor.serial, sensor);
        }
        Ok(resp)
    }

    pub fn get_many_production_orders( self: &Self, ids: &[i32] ) -> Result<api::batch::BatchResponse<production::ProductionOrder, i32>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::production::get_many_orders(&self.client, &config, &token, ids)?;
        let mut write_lock = self.write().unwrap();
        for order in &resp.found {
            write_lock.production_orders.add(&order.id, order);
        }
        Ok(resp)
    }

    pub fn get_many_production_sources( self: &Self, names: &[String] ) -> Result<api::batch::BatchResponse<production::OrderSource, String>, String> {
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return Err("Not logged in".to_string())
        };
        let resp = api::production::get_many_sources(&self.client, &config, &token, names)?;
        let mut write_lock = self.write().unwrap();
        for source in &resp.found {
            write_lock.production_sources.add(&source.name, source);
        }
        Ok(resp)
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
        let dc = setup_cache();

        /* Add new part type and check it is present */
        let ptype_test_name = String::from("Opamps");
        dc.write().unwrap().part_type.new_ptype(&ptype_test_name, Vec::new(), Some(maxparts));

        /* Check that the part type exists, should not be any parts there */
        assert!( dc.read().unwrap().part_type.exists(&ptype_test_name) );
        assert!( dc.read().unwrap().part_type.get_value(&ptype_test_name).unwrap().is_empty() );

        let mock = parts::mock_part();
        let mock_ipn = mock.ipn;
        /* Add mock part */
        dc.write().unwrap().part_type.add_inner(&ptype_test_name, &mock_ipn, &mock.clone());

        /* Should now contain the part */
        assert!( !(dc.read().unwrap().part_type.is_empty_inner(&ptype_test_name)) );
        assert!( dc.read().unwrap().part_type.exists_inner(&ptype_test_name, &mock_ipn) );

        /* Get part back from cache */
        let read_lock = dc.read().unwrap();
        let part_dut = read_lock.part_type.get_value_inner(&ptype_test_name, &mock_ipn).unwrap();
        assert_eq!(mock, *part_dut);
        std::mem::drop(read_lock);

        /* Delete part */
        dc.write().unwrap().part_type.rm_inner(&ptype_test_name, &mock_ipn);

        /* Should no longer have any parts in the cache */
        assert_eq!(dc.read().unwrap().part_type.len_inner(&ptype_test_name), 0);
        assert!((dc.read().unwrap().part_type.is_empty_inner(&ptype_test_name)) );

    }

    #[test]
    fn prj_tests(){
        /* Setup data cache */
        let dc = setup_cache();
        let mock = prjs::mock_prj();

        /* Ensure no projects in cache */
        assert!(dc.read().unwrap().prj.is_empty());

        /* Add project */
        dc.write().unwrap().prj.add( &mock.ipn, &mock.clone());

        /* Check that project was added */
        assert!(!(dc.read().unwrap().prj.is_empty()));
        assert!(dc.read().unwrap().prj.exists(&mock.ipn));

        /* Get project from cache and compare */
        let read_lock = dc.read().unwrap();
        let dut = read_lock.prj.get_value(&mock.ipn).unwrap();
        assert_eq!(*dut, mock);
        std::mem::drop(read_lock);

        /* Remove project from cache */
        dc.write().unwrap().prj.rm(&mock.ipn);

        /* Ensure that nothing remains */
        assert!(dc.write().unwrap().prj.is_empty());

    }

    #[test]
    fn bom_tests(){
        /* Setup data cache */
        let dc = setup_cache();
        let mock = boms::mock_bom();

        /* Ensure no projects in cache */
        assert!(dc.read().unwrap().bom.is_empty());

        /* Add project */
        dc.write().unwrap().bom.add( &mock.ipn, &mock.clone());

        /* Check that project was added */
        assert!(!(dc.read().unwrap().bom.is_empty()));
        assert!(dc.read().unwrap().bom.exists(&mock.ipn));

        /* Get bom from cache and compare */
        let read_lock = dc.read().unwrap();
        let dut = read_lock.bom.get_value(&mock.ipn).unwrap();
        assert_eq!(*dut, mock);
        std::mem::drop(read_lock);

        /* Remove bom from cache */
        dc.write().unwrap().bom.rm(&mock.ipn);

        /* Ensure that nothing remains */
        assert!(dc.read().unwrap().bom.is_empty());

    }

    #[test]
    fn init_test() {
        let mut dc = setup_cache();
        dc.init();
    }

    #[test]
    fn cache_lifecycle() {
        let dc = setup_cache();
        let read = dc.read().unwrap();
        assert!(read.part_type.is_empty());
        std::mem::drop(read);
    }

    #[test]
    fn cache_part_type_management() {
        let dc = setup_cache();
        assert_eq!(dc.read().unwrap().part_type.len(), 0);

        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("resistor", Vec::new(), Some(10));
        assert_eq!(dc.read().unwrap().part_type.len(), 2);
        assert_eq!(dc.read().unwrap().part_type.len_inner(&"opamp".to_string()), 0);

        let keys = dc.read().unwrap().part_type.keys();
        assert_eq!(keys.len(), 2);

        dc.write().unwrap().part_type.rm(&"resistor".to_string());
        assert_eq!(dc.read().unwrap().part_type.len(), 1);
    }

    #[test]
    fn cache_selection_part_type() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("resistor", Vec::new(), Some(10));

        assert!(!dc.read().unwrap().part_type.is_selected(&"opamp".to_string()));

        assert!(dc.write().unwrap().part_type.select(&"opamp".to_string()));
        assert!(dc.read().unwrap().part_type.is_selected(&"opamp".to_string()));

        dc.write().unwrap().part_type.unselect_all();
        assert!(!dc.read().unwrap().part_type.is_selected(&"opamp".to_string()));
    }

    #[test]
    fn cache_selection_bom() {
        let dc = setup_cache();
        assert!(!dc.read().unwrap().bom.is_selected(&1));

        dc.write().unwrap().bom.select(&42);
        assert!(!dc.read().unwrap().bom.is_selected(&99));

        dc.write().unwrap().bom.unselect();
    }

    #[test]
    fn cache_selection_prj() {
        let dc = setup_cache();
        assert!(!dc.read().unwrap().prj.is_selected(&1));
        dc.write().unwrap().prj.select(&10);
        dc.write().unwrap().prj.unselect();
    }

    #[test]
    fn cache_unselect_all() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.select(&"opamp".to_string());
        dc.write().unwrap().bom.select(&1);
        dc.write().unwrap().prj.select(&1);

        dc.clear_selections();

        assert!(!dc.read().unwrap().part_type.is_selected(&"opamp".to_string()));
    }

    #[test]
    fn cache_search_empty() {
        let dc = setup_cache();
        let read = dc.read().unwrap();
        let results: Vec<_> = read.part_type.search("opamp");
        assert!(results.is_empty());
    }

    #[test]
    fn cache_search_ptype() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("operational_amplifier", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("resistor", Vec::new(), Some(10));

        let read = dc.read().unwrap();

        let op_results: Vec<_> = read.part_type.search("op");
        assert_eq!(op_results.len(), 2);

        let res_results: Vec<_> = read.part_type.search("res");
        assert_eq!(res_results.len(), 1);

        let none: Vec<_> = read.part_type.search("xyz");
        assert!(none.is_empty());
    }

    #[test]
    fn cache_clear_operations() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("resistor", Vec::new(), Some(10));
        assert_eq!(dc.read().unwrap().part_type.len(), 2);

        dc.clear();
        assert_eq!(dc.read().unwrap().part_type.len(), 0);
    }

    #[test]
    fn cache_config_retrieval() {
        let dc = setup_cache();
        let config = dc.get_config();
        assert!(!config.https);
        assert_eq!(config.port, Some(8118));
        assert!(!config.base_url.is_empty());
        assert!(!config.version.is_empty());
    }

    #[test]
    fn cache_status_and_timestamps() {
        let dc = setup_cache();
        let _status = dc.get_status();
        assert_eq!(dc.get_last_updated(), 0);
    }

    #[test]
    fn cache_inv_names() {
        let dc = setup_cache();
        assert_eq!(dc.read().unwrap().part_type.keys().len(), 0);

        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("resistor", Vec::new(), Some(10));
        assert_eq!(dc.read().unwrap().part_type.keys().len(), 2);
    }

    #[test]
    fn cache_prj_len_local() {
        let dc = setup_cache();
        assert_eq!(dc.read().unwrap().prj.len(), 0);
    }

    #[test]
    fn cache_part_unselect() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.select(&"opamp".to_string());
        dc.write().unwrap().part_type.unselect_inner(&"opamp".to_string());

        assert!(dc.read().unwrap().part_type.is_selected(&"opamp".to_string()));
    }

    #[test]
    fn sync_hooks_local_cache() {
        let dc = setup_cache();
        let read = dc.read().unwrap();
        assert!(read.last_sync_time.is_none());
        std::mem::drop(read);
        assert_eq!(dc.get_last_updated(), 0);
    }

    #[test]
    fn cache_file_ops() {
        let dc = setup_cache();
        dc.write().unwrap().part_type.new_ptype("test_opamp", Vec::new(), Some(10));
        dc.write().unwrap().part_type.new_ptype("test_resistor", Vec::new(), Some(10));

        let path = "/tmp/wc_rust_test_cache_dump.json";
        assert!(dc.dump_to_file(path));

        let dc2 = setup_cache();
        assert!(dc2.load_from_file(path));

        assert!(dc2.read().unwrap().part_type.len() >= 2);
        assert!(dc2.read().unwrap().part_type.exists(&"test_opamp".to_string()));
        assert!(dc2.read().unwrap().part_type.exists(&"test_resistor".to_string()));

        let _ = std::fs::remove_file(path);
    }
}

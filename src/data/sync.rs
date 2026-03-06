use crate::api;
use crate::changelog::{EntityType, ChangeType, ChangeLogEntry};
use crate::data::cache::{NestedCache, RemoteInner};
use chrono::Utc;

use super::DataCache;

impl DataCache {
    /// Check if incremental sync is needed by querying the changelog for entries
    /// since the last sync time. Returns false if never synced, no token, or
    /// the server is unreachable.
    pub fn check_sync_needed( self: &Self ) -> bool {
        if !self.check_login() { return false; }
        let (config, token, since) = {
            let read_lock = self.read().unwrap();
            let since = match read_lock.last_sync_time {
                Some(dt) => dt,
                None => return false
            };
            let token = match read_lock.token.clone() {
                Some(t) => t,
                None => return false
            };
            (read_lock.config.clone(), token, since)
        };
        // Read lock released before network call
        match api::changelog::get_since(&self.client, &config, &token, since) {
            Ok(entries) => !entries.is_empty(),
            Err(_) => {
                self.invalidate_login();
                false
            }
        }
    }

    /// Get the last sync timestamp as Unix epoch seconds. Returns 0 if never synced.
    pub fn get_last_sync_time( self: &Self ) -> i64 {
        match self.read().unwrap().last_sync_time {
            Some(dt) => dt.timestamp(),
            None => 0
        }
    }

    /// Perform incremental sync by fetching changelog entries since last_sync_time
    /// and applying them to the local cache.
    pub fn sync_incremental( self: &Self ) -> bool {
        if !self.check_login() { return false; }
        let config = self.read().unwrap().config.clone();
        let token = match self.read().unwrap().token.clone() {
            Some(t) => t,
            None => return false
        };
        let since = match self.read().unwrap().last_sync_time {
            Some(dt) => dt,
            None => return false
        };

        let entries = match api::changelog::get_since(&self.client, &config, &token, since) {
            Ok(v) => v,
            Err(_) => {
                self.invalidate_login();
                return false;
            }
        };

        if entries.is_empty() {
            return true;
        }

        /* Server returns entries newest-first; reverse to apply in chronological order */
        let mut entries = entries;
        entries.reverse();

        let mut write_lock = self.write().unwrap();

        for entry in &entries {
            Self::apply_entry(&mut write_lock, &self.client, &config, &token, entry);
        }

        write_lock.last_sync_time = Some(Utc::now());
        write_lock.last_updated = Some(Utc::now());

        true
    }

    /// Apply a single changelog entry to the cache.
    fn apply_entry(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        match entry.entity_type {
            EntityType::Parts => Self::apply_part(inner, entry),
            EntityType::Parttypes => Self::apply_part_type(inner, client, config, token, entry),
            EntityType::Projects => Self::apply_project(inner, entry),
            EntityType::Boms => Self::apply_bom(inner, entry),
            EntityType::Prjversion => Self::apply_prj_version(inner, client, config, token, entry),
            EntityType::Bomversion => Self::apply_bom_version(inner, client, config, token, entry),
            EntityType::Ordersources => Self::apply_order_source(inner, entry),
            EntityType::Productionorders => Self::apply_production_order(inner, entry),
            EntityType::Sensors => Self::apply_sensor(inner, entry),
            EntityType::Containers => Self::apply_container(inner, entry),
            EntityType::Distributors => Self::apply_distributor(inner, entry),
            EntityType::Producedprojects => Self::apply_produced_project(inner, entry),
            EntityType::Sensorpos => Self::apply_sensor_pos(inner, client, config, token, entry),
            EntityType::Distributorparts => Self::apply_distributor_part(inner, client, config, token, entry),
            _ => { /* New entity types not yet handled by incremental sync */ }
        }
    }

    fn apply_part(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        let ptype = match entry.entity_data.get("ptype").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return
        };

        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(part) = serde_json::from_value::<crate::parts::Part>(entry.entity_data.clone()) {
                    if inner.part_type.exists_inner(&ptype, &part.ipn) {
                        inner.part_type.edit_inner(&ptype, &part.ipn, &part);
                    } else {
                        inner.part_type.add_inner(&ptype, &part.ipn, &part);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(ipn) = entry.entity_data.get("ipn").and_then(|v| v.as_i64()) {
                    inner.part_type.rm_inner(&ptype, &ipn);
                }
            }
        }
    }

    fn apply_part_type(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        let name = match entry.entity_data.get("name").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return
        };

        match entry.change_type {
            ChangeType::Insert => {
                if !inner.part_type.exists(&name) {
                    inner.part_type.new_ptype(&name, Vec::new(), Some(32));
                    inner.part_type.init_remote_inner(&name, client, config, token);
                }
            },
            ChangeType::Update => {
                /* Part types are just names; re-fetch parts for this type */
                if inner.part_type.exists(&name) {
                    inner.part_type.import_remote_inner(&name, client, config, token);
                }
            },
            ChangeType::Delete => {
                if inner.part_type.exists(&name) {
                    inner.part_type.clear_inner(&name);
                }
            }
        }
    }

    fn apply_project(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(prj) = serde_json::from_value::<crate::prjs::Prj>(entry.entity_data.clone()) {
                    if inner.prj.exists(&prj.ipn) {
                        inner.prj.edit(&prj.ipn, &prj);
                    } else {
                        inner.prj.add(&prj.ipn, &prj);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(ipn) = entry.entity_data.get("ipn").and_then(|v| v.as_i64()) {
                    inner.prj.rm(&ipn);
                }
            }
        }
    }

    fn apply_bom(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(bom) = serde_json::from_value::<crate::boms::Bom>(entry.entity_data.clone()) {
                    if inner.bom.exists(&bom.ipn) {
                        inner.bom.edit(&bom.ipn, &bom);
                    } else {
                        inner.bom.add(&bom.ipn, &bom);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(ipn) = entry.entity_data.get("ipn").and_then(|v| v.as_i64()) {
                    inner.bom.rm(&ipn);
                }
            }
        }
    }

    fn apply_prj_version(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        /* Version changes require re-fetching the parent project */
        let prj_ipn = match entry.entity_data.get("prjIpn").and_then(|v| v.as_i64()) {
            Some(v) => v,
            None => return
        };

        if let Ok(prj) = api::prj::get(client, config, token, prj_ipn) {
            if inner.prj.exists(&prj_ipn) {
                inner.prj.edit(&prj_ipn, &prj);
            } else {
                inner.prj.add(&prj_ipn, &prj);
            }
        }
    }

    fn apply_bom_version(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        /* Version changes require re-fetching the parent BOM */
        let bom_ipn = match entry.entity_data.get("bomIpn").and_then(|v| v.as_i64()) {
            Some(v) => v,
            None => return
        };

        if let Ok(bom) = api::bom::get(client, config, token, bom_ipn) {
            if inner.bom.exists(&bom_ipn) {
                inner.bom.edit(&bom_ipn, &bom);
            } else {
                inner.bom.add(&bom_ipn, &bom);
            }
        }
    }

    fn apply_order_source(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(src) = serde_json::from_value::<crate::production::OrderSource>(entry.entity_data.clone()) {
                    if inner.production_sources.exists(&src.name) {
                        inner.production_sources.edit(&src.name, &src);
                    } else {
                        inner.production_sources.add(&src.name, &src);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(name) = entry.entity_data.get("name").and_then(|v| v.as_str()) {
                    inner.production_sources.rm(&name.to_string());
                }
            }
        }
    }

    fn apply_production_order(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(order) = serde_json::from_value::<crate::production::ProductionOrder>(entry.entity_data.clone()) {
                    if inner.production_orders.exists(&order.id) {
                        inner.production_orders.edit(&order.id, &order);
                    } else {
                        inner.production_orders.add(&order.id, &order);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(id) = entry.entity_data.get("id").and_then(|v| v.as_i64()) {
                    inner.production_orders.rm(&(id as i32));
                }
            }
        }
    }

    fn apply_sensor(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(sensor) = serde_json::from_value::<crate::sensors::Sensor>(entry.entity_data.clone()) {
                    if inner.sensor.exists(&sensor.serial) {
                        inner.sensor.edit(&sensor.serial, &sensor);
                    } else {
                        inner.sensor.add(&sensor.serial, &sensor);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(sn) = entry.entity_data.get("serial").and_then(|v| v.as_str()) {
                    inner.sensor.rm(&sn.to_string());
                }
            }
        }
    }

    fn apply_container(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(container) = serde_json::from_value::<crate::containers::Container>(entry.entity_data.clone()) {
                    if inner.container.exists(&container.ipn) {
                        inner.container.edit(&container.ipn, &container);
                    } else {
                        inner.container.add(&container.ipn, &container);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(ipn) = entry.entity_data.get("ipn").and_then(|v| v.as_i64()) {
                    inner.container.rm(&ipn);
                }
            }
        }
    }

    fn apply_produced_project(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(pp) = serde_json::from_value::<crate::production::ProducedProject>(entry.entity_data.clone()) {
                    if inner.produced_projects.exists(&pp.id) {
                        inner.produced_projects.edit(&pp.id, &pp);
                    } else {
                        inner.produced_projects.add(&pp.id, &pp);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(id) = entry.entity_data.get("id").and_then(|v| v.as_i64()) {
                    inner.produced_projects.rm(&(id as i32));
                }
            }
        }
    }

    fn apply_sensor_pos(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        /* Sensor position changes require re-fetching the parent container */
        let container_ipn = match entry.entity_data.get("containerIpn").and_then(|v| v.as_i64()) {
            Some(v) => v,
            None => return
        };

        if let Ok(container) = api::container::get(client, config, token, container_ipn) {
            if inner.container.exists(&container_ipn) {
                inner.container.edit(&container_ipn, &container);
            } else {
                inner.container.add(&container_ipn, &container);
            }
        }
    }

    fn apply_distributor_part(
        inner: &mut super::DataCacheInner,
        client: &reqwest::blocking::Client,
        config: &api::config::Config,
        token: &api::auth::AuthToken,
        entry: &ChangeLogEntry,
    ) {
        /* Distributor part changes require re-fetching the parent part */
        let ptype = match entry.entity_data.get("ptype").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return
        };
        let part_ipn = match entry.entity_data.get("partIpn").and_then(|v| v.as_i64()) {
            Some(v) => v,
            None => return
        };

        if let Ok(part) = api::part::get(client, config, token, &ptype, part_ipn) {
            if inner.part_type.exists_inner(&ptype, &part_ipn) {
                inner.part_type.edit_inner(&ptype, &part_ipn, &part);
            } else {
                inner.part_type.add_inner(&ptype, &part_ipn, &part);
            }
        }
    }

    fn apply_distributor(inner: &mut super::DataCacheInner, entry: &ChangeLogEntry) {
        match entry.change_type {
            ChangeType::Insert | ChangeType::Update => {
                if let Ok(dist) = serde_json::from_value::<crate::api::distributor::Distributor>(entry.entity_data.clone()) {
                    if inner.distributors.exists(&dist.name) {
                        inner.distributors.edit(&dist.name, &dist);
                    } else {
                        inner.distributors.add(&dist.name, &dist);
                    }
                }
            },
            ChangeType::Delete => {
                if let Some(name) = entry.entity_data.get("name").and_then(|v| v.as_str()) {
                    inner.distributors.rm(&name.to_string());
                }
            }
        }
    }
}

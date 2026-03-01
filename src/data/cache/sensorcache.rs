#![allow(unused_variables)]


use crate::sensors::{self};
use super::cache::{self};
use crate::api;
use crate::data::FuzzySearch;
use serde::{Serialize, Deserialize};


impl cache::IntoItem<String> for sensors::Sensor {
    fn into_item(&self) -> cache::Item<String, Self> where Self: Sized {
        cache::Item {
            key: self.serial.clone(),
            value: self.clone()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorCache(cache::Cache<String, sensors::Sensor>);

impl std::ops::Deref for SensorCache {
    type Target = cache::Cache<String, sensors::Sensor>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for SensorCache {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl cache::RemoteConnection<String, sensors::Sensor> for SensorCache {
    fn init_remote( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> bool {
        self.clear();

        /* Get all sensors */
        let sensor_vec = match api::sensor::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => return false
        };

        /* Add to cache */
        self.add_vec(&sensor_vec)
    }
    fn add_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String, value: &sensors::Sensor ) -> Option<i64> {
        // panic!("Cannot create new sensor from client");
        return None;
    }
    fn add_vec_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, items: &Vec<sensors::Sensor> ) -> bool {
        // panic!("Cannot create new sensor from client");
        return false;
    }
    fn get_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String) -> bool {
        match api::sensor::get(client, config, token, key) {
            Ok(v) => self.add(&v.serial, &v),
            Err(_) => false
        }
    }
    fn edit_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        // panic!("Cannot edit sensor object from client");
        return false;
    }

    fn update_local(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        let remote_sensor = match api::sensor::get(client, config, token, key) {
            Ok(v) => v,
            Err(_) => return false
        };

        self.edit(key, &remote_sensor)
    }

    fn rm_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, key: &String ) -> bool {
        // panic!("Cannot delete sensor object from client");
        return false;
    }

    fn import_remote(self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken ) -> &mut Self {
        /* Check if update is newer */
        let all_sensors = match api::sensor::get_all(client, config, token) {
            Ok(v) => v,
            Err(_) => {
                /* Ignore the error  */
                return self;
            }
        };

        /* Only update if last_update is newer, or if local has not been updated */
        for sensor in all_sensors {
            if self.exists(&sensor.serial) {
                let local = self.get_value(&sensor.serial).unwrap();
                if local.last_updated.is_none() || local.last_updated < sensor.last_updated {
                    self.edit(&sensor.serial, &sensor);
                }
            }
            else {
                self.add(&sensor.serial, &sensor);
            }
        }

        return self;
    }
}

impl SensorCache {
    pub fn new( init_size: Option<usize>) -> Self {
        Self {
            0: cache::Cache::new(init_size)
        }
    }

    pub fn register( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, sn: &str, ptype: &str, part_ipn: i64, quantity: Option<i64>) -> bool {
        match api::sensor::register(client, config, token, sn, ptype, part_ipn, quantity) {
            Ok(v) => {
                self.edit(&v.serial, &v)
            },
            Err(_) => false
        }
    }

    pub fn unregister( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, sn: &str) -> bool {
        match api::sensor::unregister(client, config, token, sn) {
            Ok(v) => {
                self.edit(&v.serial, &v)
            },
            Err(_) => false
        }
    }

    pub fn reset( self: &mut Self, client: &reqwest::blocking::Client, config: &api::config::Config, token: &api::auth::AuthToken, sn: &str) -> bool {
        match api::sensor::reset(client, config, token, sn) {
            Ok(v) => {
                self.edit(&v.serial, &v)
            },
            Err(_) => false
        }
    }

}

impl FuzzySearch<str, sensors::Sensor> for SensorCache {
    fn search( self: &Self, query: &str ) -> Vec<sensors::Sensor> {
        self.iter()
            .filter(|x| x.key.contains(query) )
            .map(|x| x.value.clone())
            .collect::<Vec<sensors::Sensor>>()
    }
}

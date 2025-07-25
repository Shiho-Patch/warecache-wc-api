// use chrono::{TimeZone, Utc};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
// use serde_json;
use serde_json_any_key::*;
// use super::sensors::*;
pub mod ffi;


/// Positions within container
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct ContainerPos {
    pub x: u16,
    pub y: u16, 
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    pub ipn: u64,
    pub sn: String,
    pub xmax: u16,
    pub ymax: u16,
    #[serde(deserialize_with = "any_key_map::deserialize")]
    #[serde(serialize_with = "any_key_map::serialize")]
    pub sensors: HashMap<ContainerPos, Option<u64>>
    // pub sensors: HashMap<ContainerPos, Option<Sensor>>
}

impl PartialOrd for Container {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.ipn.partial_cmp(&other.ipn)
    }
}

impl Ord for Container {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ipn.cmp(&other.ipn)
    }
}

impl Container {
    pub fn new( ipn: u64, sn: &str, xmax: u16, ymax: u16 ) -> Self {
        let mut map: HashMap<ContainerPos, Option<u64>> = HashMap::with_capacity((xmax * ymax) as usize);
        for x in 0..xmax {
            for y in 0..ymax {
                map.insert(ContainerPos { x: x, y: y }, None);
            }
        }
        Self {
            ipn: ipn,
            sn: sn.to_string(),
            xmax: xmax,
            ymax: ymax,
            sensors: map
        }
    }

    pub fn add_sensor( self: &mut Self, sensor: u64, xpos: u16, ypos: u16 ) -> Option<&mut Self> {
        let cpos = ContainerPos {
            x: xpos,
            y: ypos        
        };

        let current = self.sensors.get(&cpos).unwrap();
        if xpos > self.xmax || ypos > self.ymax {
            return Some(self);
        }
        else if current.is_none() {
            self.sensors.entry(cpos).and_modify(|e | {*e = Some(sensor)} );
        }
        else {
            return None
        }
        return Some(self)
    }

    // pub fn search_sensor( self: &Self, sensor_serial: &str) -> Option<&ContainerPos> {
    //     self.sensors.iter()
    //         .find_map(|(k, v)| if v.as_ref().is_some() && v.as_ref().unwrap().serial == sensor_serial { Some(k)} else {None})
    // }

    pub fn search_sensor( self: &Self, sensor_ipn: u64) -> Option<&ContainerPos> {
        self.sensors.iter()
            .find_map(|(k, v)| if v.is_some() && v.unwrap() == sensor_ipn { Some(k)} else {None})
    }

    pub fn remove_sensor(self: &mut Self, sensor_ipn: u64 ) -> bool {
        let sensor_pos = self.search_sensor(sensor_ipn);
        if sensor_pos.is_none() {
            return false;
        }
        else {
            self.sensors.entry(sensor_pos.unwrap().clone()).and_modify(|e | {*e = None} );
            return true;
        }
    }

    pub fn num_sensors(self: &Self ) -> usize {
        let sensors = self.sensors.iter()
            .filter(|x| x.1.is_some())
            .map(|x| x.1.unwrap())
            .collect::<Vec<u64>>();
        return sensors.len();
    }
}


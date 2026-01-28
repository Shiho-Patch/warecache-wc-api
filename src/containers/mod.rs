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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_container_new() {
        let c = Container::new(1, "SN-001", 3, 4);

        assert_eq!(c.ipn, 1);
        assert_eq!(c.sn, "SN-001");
        assert_eq!(c.xmax, 3);
        assert_eq!(c.ymax, 4);
        assert_eq!(c.sensors.len(), 12); // 3 * 4
        assert_eq!(c.num_sensors(), 0);
    }

    #[test]
    fn test_container_add_sensor_valid() {
        let mut c = Container::new(1, "SN", 2, 2);
        let result = c.add_sensor(42, 0, 0);

        assert!(result.is_some());
        assert_eq!(c.num_sensors(), 1);
    }

    #[test]
    fn test_container_add_sensor_occupied() {
        let mut c = Container::new(1, "SN", 2, 2);
        c.add_sensor(42, 0, 0);
        let result = c.add_sensor(99, 0, 0);

        // Occupied position returns None
        assert!(result.is_none());
        assert_eq!(c.num_sensors(), 1);
    }

    #[test]
    fn test_container_search_sensor_present() {
        let mut c = Container::new(1, "SN", 2, 2);
        c.add_sensor(42, 1, 0);

        let pos = c.search_sensor(42);
        assert!(pos.is_some());
        let p = pos.unwrap();
        assert_eq!(p.x, 1);
        assert_eq!(p.y, 0);
    }

    #[test]
    fn test_container_search_sensor_absent() {
        let c = Container::new(1, "SN", 2, 2);
        assert!(c.search_sensor(999).is_none());
    }

    #[test]
    fn test_container_remove_sensor() {
        let mut c = Container::new(1, "SN", 2, 2);
        c.add_sensor(42, 0, 0);

        assert!(c.remove_sensor(42));
        assert_eq!(c.num_sensors(), 0);
        assert!(!c.remove_sensor(42)); // already removed
    }

    #[test]
    fn test_container_ordering() {
        let a = Container::new(1, "A", 1, 1);
        let b = Container::new(2, "B", 1, 1);
        assert!(a < b);
    }
}


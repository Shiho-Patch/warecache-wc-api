use chrono::{DateTime, TimeZone, Utc};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use serde_json;

pub mod ffi;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorPartRegister {
    pub ptype: String,
    pub ipn: u64,
    pub q: Option<u64>
}


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    pub ipn: u64,
    /// Sensor serial number
    pub serial: String,
    /// Quantity of items
    pub quantity: u64,
    pub part_type: String,
    pub part_ipn: u64,
    pub first_registered: DateTime<Utc>,
    pub last_updated: Option<DateTime<Utc>>
}

impl PartialOrd for Sensor {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.ipn.partial_cmp(&other.ipn)
    }
}

impl Ord for Sensor {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ipn.cmp(&other.ipn)
    }
}

impl Sensor{
    pub fn new( ipn: u64, serial: &str, initial_count: u64 ) -> Self {
        Self {
            ipn: ipn,
            serial: serial.to_string(),
            first_registered: Utc::now(),
            quantity: initial_count,
            part_type: "".to_string(),
            part_ipn: 0,
            last_updated: None
        }
    }

    pub fn update_quantity( self: &mut Self, quantity: u64) -> &mut Self {
        self.quantity = quantity;
        self.last_updated = Some(Utc::now());
        return self
    }

    pub fn assign_part( self: &mut Self, part_type: &str, part_ipn: u64) -> &mut Self {
        self.part_type = part_type.to_string();
        self.part_ipn = part_ipn;
        self.last_updated = None;
        return self;
    }

    pub fn unassign_part( self: &mut Self) -> &mut Self {
        self.part_type = "".to_string();
        self.part_ipn = 0;
        self.last_updated = None;
        return self;
    }

}


pub fn mock_sensor() -> Sensor {
    let mut sensor = Sensor::new(5423, "CUJZG6R8635VLAJB7VAMF3RM9EBQUDGB", 53);
    sensor.assign_part("opamp", 100);
    return sensor;
}
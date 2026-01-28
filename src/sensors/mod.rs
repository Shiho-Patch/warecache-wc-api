use chrono::{DateTime, Utc}; //, TimeZone};
use serde::{Serialize, Deserialize};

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sensor_new() {
        let s = Sensor::new(10, "SN-ABC", 50);

        assert_eq!(s.ipn, 10);
        assert_eq!(s.serial, "SN-ABC");
        assert_eq!(s.quantity, 50);
        assert_eq!(s.part_type, "");
        assert_eq!(s.part_ipn, 0);
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_sensor_update_quantity() {
        let mut s = Sensor::new(1, "SN", 0);
        s.update_quantity(99);

        assert_eq!(s.quantity, 99);
        assert!(s.last_updated.is_some());
    }

    #[test]
    fn test_sensor_assign_part() {
        let mut s = Sensor::new(1, "SN", 0);
        s.assign_part("resistor", 42);

        assert_eq!(s.part_type, "resistor");
        assert_eq!(s.part_ipn, 42);
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_sensor_unassign_part() {
        let mut s = Sensor::new(1, "SN", 0);
        s.assign_part("cap", 10);
        s.unassign_part();

        assert_eq!(s.part_type, "");
        assert_eq!(s.part_ipn, 0);
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_mock_sensor() {
        let s = mock_sensor();
        assert_eq!(s.ipn, 5423);
        assert_eq!(s.serial, "CUJZG6R8635VLAJB7VAMF3RM9EBQUDGB");
        assert_eq!(s.quantity, 53);
        assert_eq!(s.part_type, "opamp");
        assert_eq!(s.part_ipn, 100);
    }

    #[test]
    fn test_sensor_ordering() {
        let a = Sensor::new(1, "A", 0);
        let b = Sensor::new(2, "B", 0);
        assert!(a < b);
        assert!(b > a);

        let c = Sensor::new(1, "C", 0);
        assert!(a == c || a <= c); // same ipn
    }
}
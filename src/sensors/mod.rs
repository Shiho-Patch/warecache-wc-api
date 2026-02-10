use chrono::{DateTime, Utc}; //, TimeZone};
use serde::{Serialize, Deserialize};

pub mod ffi;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorPartRegister {
    pub ptype: String,
    pub ipn: i64,
    pub q: Option<i64>
}


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    /// Sensor serial number
    #[serde(rename = "sn")]
    pub serial: String,
    /// Sensor type name
    pub sensor_type: String,
    /// Quantity of items
    pub quantity: i64,
    pub part_type: Option<String>,
    pub part_ipn: Option<i64>,
    pub first_registered: DateTime<Utc>,
    pub last_updated: Option<DateTime<Utc>>
}

impl PartialOrd for Sensor {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.serial.partial_cmp(&other.serial)
    }
}

impl Ord for Sensor {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.serial.cmp(&other.serial)
    }
}

impl Sensor{
    pub fn new( sensor_type: &str, serial: &str, initial_count: i64 ) -> Self {
        Self {
            serial: serial.to_string(),
            sensor_type: sensor_type.to_string(),
            first_registered: Utc::now(),
            quantity: initial_count,
            part_type: None,
            part_ipn: None,
            last_updated: None
        }
    }

    pub fn update_quantity( self: &mut Self, quantity: i64) -> &mut Self {
        self.quantity = quantity;
        self.last_updated = Some(Utc::now());
        return self
    }

    pub fn assign_part( self: &mut Self, part_type: &str, part_ipn: i64) -> &mut Self {
        self.part_type = Some(part_type.to_string());
        self.part_ipn = Some(part_ipn);
        self.last_updated = None;
        return self;
    }

    pub fn unassign_part( self: &mut Self) -> &mut Self {
        self.part_type = None;
        self.part_ipn = None;
        self.last_updated = None;
        return self;
    }

}


pub fn mock_sensor() -> Sensor {
    let mut sensor = Sensor::new("Scale", "CUJZG6R8635VLAJB7VAMF3RM9EBQUDGB", 53);
    sensor.assign_part("opamp", 100);
    return sensor;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sensor_new() {
        let s = Sensor::new("Scale", "SN-ABC", 50);

        assert_eq!(s.serial, "SN-ABC");
        assert_eq!(s.sensor_type, "Scale");
        assert_eq!(s.quantity, 50);
        assert!(s.part_type.is_none());
        assert!(s.part_ipn.is_none());
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_sensor_update_quantity() {
        let mut s = Sensor::new("Scale", "SN", 0);
        s.update_quantity(99);

        assert_eq!(s.quantity, 99);
        assert!(s.last_updated.is_some());
    }

    #[test]
    fn test_sensor_assign_part() {
        let mut s = Sensor::new("Scale", "SN", 0);
        s.assign_part("resistor", 42);

        assert_eq!(s.part_type, Some("resistor".to_string()));
        assert_eq!(s.part_ipn, Some(42));
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_sensor_unassign_part() {
        let mut s = Sensor::new("Scale", "SN", 0);
        s.assign_part("cap", 10);
        s.unassign_part();

        assert!(s.part_type.is_none());
        assert!(s.part_ipn.is_none());
        assert!(s.last_updated.is_none());
    }

    #[test]
    fn test_mock_sensor() {
        let s = mock_sensor();
        assert_eq!(s.serial, "CUJZG6R8635VLAJB7VAMF3RM9EBQUDGB");
        assert_eq!(s.sensor_type, "Scale");
        assert_eq!(s.quantity, 53);
        assert_eq!(s.part_type, Some("opamp".to_string()));
        assert_eq!(s.part_ipn, Some(100));
    }

    #[test]
    fn test_sensor_ordering() {
        let a = Sensor::new("Scale", "A", 0);
        let b = Sensor::new("Scale", "B", 0);
        assert!(a < b);
        assert!(b > a);

        let c = Sensor::new("Scale", "A", 0);
        assert!(a.cmp(&c) == std::cmp::Ordering::Equal); // same serial
    }
}

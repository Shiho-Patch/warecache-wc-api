use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

use crate::parts;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StockHistoryEntry {
    pub sensor_sn: String,
    pub event_time: DateTime<Utc>,
    pub quantity: i64,
    pub part_type: Option<String>,
    pub part_ipn: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartStockHistory {
    pub part: parts::Part,
    pub entries: Vec<PartStockHistoryEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartStockHistoryEntry {
    pub sensor_sn: String,
    pub quantity: i64,
    pub timestamp: DateTime<Utc>,
    pub part_type: Option<String>,
    pub part_ipn: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stock_history_entry_serde() {
        let entry = StockHistoryEntry {
            sensor_sn: "SENSOR-001".to_string(),
            event_time: Utc::now(),
            quantity: 50,
            part_type: Some("resistor".to_string()),
            part_ipn: Some(42),
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: StockHistoryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back, entry);
    }

    #[test]
    fn test_stock_history_entry_optional_fields() {
        let entry = StockHistoryEntry {
            sensor_sn: "SENSOR-002".to_string(),
            event_time: Utc::now(),
            quantity: 0,
            part_type: None,
            part_ipn: None,
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: StockHistoryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.part_type, None);
        assert_eq!(back.part_ipn, None);
    }

    #[test]
    fn test_part_stock_history_entry_serde() {
        let entry = PartStockHistoryEntry {
            sensor_sn: "SENSOR-001".to_string(),
            quantity: 50,
            timestamp: Utc::now(),
            part_type: Some("resistor".to_string()),
            part_ipn: Some(42),
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: PartStockHistoryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back, entry);
    }
}

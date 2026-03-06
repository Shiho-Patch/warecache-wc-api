pub mod ffi;

use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntityType {
    Parts,
    Parttypes,
    Projects,
    Boms,
    Prjversion,
    Bomversion,
    Ordersources,
    Productionorders,
    Producedprojects,
    Sensors,
    Containers,
    Sensorpos,
    Distributors,
    Distributorparts,
    Distributorpricebreaks,
    Productionorderlines,
    Bomversionparts,
    Prjversionboms,
    Prjsubprjs,
    Partalternates,
    Partinfofields,
    Partinfotitles,
    Containertype,
    Sensortypes,
    Distfieldmap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeType {
    Insert,
    Update,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeLogEntry {
    pub entity_type: EntityType,
    pub change_type: ChangeType,
    pub changed_at: DateTime<Utc>,
    pub entity_data: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_type_serde() {
        let et = EntityType::Distributorparts;
        let json = serde_json::to_string(&et).unwrap();
        assert_eq!(json, "\"distributorparts\"");
        let back: EntityType = serde_json::from_str(&json).unwrap();
        assert_eq!(back, EntityType::Distributorparts);
    }

    #[test]
    fn test_change_type_serde() {
        let ct = ChangeType::Insert;
        let json = serde_json::to_string(&ct).unwrap();
        assert_eq!(json, "\"insert\"");
        let back: ChangeType = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ChangeType::Insert);
    }

    #[test]
    fn test_changelog_entry_serde() {
        let entry = ChangeLogEntry {
            entity_type: EntityType::Parts,
            change_type: ChangeType::Update,
            changed_at: Utc::now(),
            entity_data: serde_json::json!({"ipn": 42, "name": "test"}),
        };
        let json = serde_json::to_string(&entry).unwrap();
        let back: ChangeLogEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back, entry);
    }
}

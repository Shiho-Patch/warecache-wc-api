use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchResponse<T, K> {
    pub found: Vec<T>,
    pub missing: Vec<K>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_response_serde_simple_key() {
        let resp: BatchResponse<String, i32> = BatchResponse {
            found: vec!["hello".to_string()],
            missing: vec![1, 2],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<String, i32> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found, vec!["hello"]);
        assert_eq!(parsed.missing, vec![1, 2]);
    }

    #[test]
    fn batch_response_serde_tuple_key() {
        let resp: BatchResponse<String, (String, i64)> = BatchResponse {
            found: vec!["found-item".to_string()],
            missing: vec![("resistor".to_string(), 42)],
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("[\"resistor\",42]"));
        let parsed: BatchResponse<String, (String, i64)> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.missing[0], ("resistor".to_string(), 42));
    }

    #[test]
    fn batch_response_serde_version_id_key() {
        let resp: BatchResponse<String, (i32, String)> = BatchResponse {
            found: vec![],
            missing: vec![(10, "v1.0".to_string())],
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("[10,\"v1.0\"]"));
        let parsed: BatchResponse<String, (i32, String)> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.missing[0], (10, "v1.0".to_string()));
    }

    #[test]
    fn batch_response_serde_empty() {
        let json = r#"{"found":[],"missing":[]}"#;
        let parsed: BatchResponse<i32, i32> = serde_json::from_str(json).unwrap();
        assert!(parsed.found.is_empty());
        assert!(parsed.missing.is_empty());
    }

    #[test]
    fn batch_response_serde_parts() {
        use crate::parts;
        let mock = parts::mock_part();
        let resp = BatchResponse {
            found: vec![mock.clone()],
            missing: vec![("resistor".to_string(), 999i64)],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<parts::Part, (String, i64)> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found.len(), 1);
        assert_eq!(parsed.found[0].ptype, mock.ptype);
        assert_eq!(parsed.missing, vec![("resistor".to_string(), 999)]);
    }

    #[test]
    fn batch_response_serde_prjs() {
        use crate::prjs;
        let mock = prjs::mock_prj();
        let resp = BatchResponse {
            found: vec![mock.clone()],
            missing: vec![999i32],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<prjs::Prj, i32> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found.len(), 1);
        assert_eq!(parsed.found[0].name, mock.name);
        assert_eq!(parsed.missing, vec![999]);
    }

    #[test]
    fn batch_response_serde_boms() {
        use crate::boms;
        let mock = boms::mock_bom();
        let resp = BatchResponse {
            found: vec![mock.clone()],
            missing: vec![888i32],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<boms::Bom, i32> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found.len(), 1);
        assert_eq!(parsed.found[0].name, mock.name);
        assert_eq!(parsed.missing, vec![888]);
    }

    #[test]
    fn batch_response_serde_sensors() {
        use crate::sensors;
        let mock = sensors::mock_sensor();
        let resp = BatchResponse {
            found: vec![mock.clone()],
            missing: vec!["bogus-sn".to_string()],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<sensors::Sensor, String> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found.len(), 1);
        assert_eq!(parsed.found[0].serial, mock.serial);
        assert_eq!(parsed.missing, vec!["bogus-sn"]);
    }

    #[test]
    fn batch_response_serde_string_key() {
        let resp: BatchResponse<i32, String> = BatchResponse {
            found: vec![1, 2, 3],
            missing: vec!["not-found".to_string()],
        };
        let json = serde_json::to_string(&resp).unwrap();
        let parsed: BatchResponse<i32, String> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.found, vec![1, 2, 3]);
        assert_eq!(parsed.missing, vec!["not-found"]);
    }
}

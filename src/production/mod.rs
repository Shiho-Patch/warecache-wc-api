pub mod ffi;

use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProductionStatus {
    Draft,
    Pending,
    Confirmed,
    InProgress,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderSource {
    pub name: String,
    pub contact_info: Option<serde_json::Value>,
}

impl Eq for OrderSource {}

impl Ord for OrderSource {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name.cmp(&other.name)
    }
}

impl PartialOrd for OrderSource {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewOrderSource {
    pub name: String,
    pub contact_info: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductionOrder {
    pub id: i32,
    pub requestor: String,
    pub status: ProductionStatus,
    pub time_created: DateTime<Utc>,
    pub time_completed: Option<DateTime<Utc>>,
    pub lines: Vec<OrderLine>,
}

impl Eq for ProductionOrder {}

impl Ord for ProductionOrder {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

impl PartialOrd for ProductionOrder {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProductionOrder {
    pub requestor: String,
    pub lines: Vec<OrderLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderLine {
    pub project_mpn: String,
    pub project_version: String,
    pub q_ordered: i32,
    pub q_completed: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProducedProject {
    pub id: i32,
    pub serial_number: i32,
    pub project_mpn: String,
    pub project_version: String,
    pub prj_ipn: i32,
    pub order_id: i32,
    pub time_completed: Option<DateTime<Utc>>,
}

impl Eq for ProducedProject {}

impl Ord for ProducedProject {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

impl PartialOrd for ProducedProject {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProducedProject {
    pub project_mpn: String,
    pub project_version: String,
    pub order_id: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusUpdate {
    pub status: ProductionStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusResponse {
    pub id: i32,
    pub status: ProductionStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReassignRequest {
    pub order_id: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinesUpdate {
    pub lines: Vec<OrderLine>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_production_status_serde() {
        let status = ProductionStatus::InProgress;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"inProgress\"");
        let back: ProductionStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ProductionStatus::InProgress);
    }

    #[test]
    fn test_order_source_serde() {
        let src = OrderSource {
            name: "Acme Corp".to_string(),
            contact_info: Some(serde_json::json!({"email": "acme@example.com"})),
        };
        let json = serde_json::to_string(&src).unwrap();
        let back: OrderSource = serde_json::from_str(&json).unwrap();
        assert_eq!(back, src);
    }

    #[test]
    fn test_production_order_serde() {
        let order = ProductionOrder {
            id: 1,
            requestor: "Acme Corp".to_string(),
            status: ProductionStatus::Pending,
            time_created: Utc::now(),
            time_completed: None,
            lines: vec![OrderLine {
                project_mpn: "PRJ-001".to_string(),
                project_version: "1.0".to_string(),
                q_ordered: 100,
                q_completed: 0,
            }],
        };
        let json = serde_json::to_string(&order).unwrap();
        let back: ProductionOrder = serde_json::from_str(&json).unwrap();
        assert_eq!(back, order);
    }

    #[test]
    fn test_status_update_serde() {
        let update = StatusUpdate { status: ProductionStatus::Completed };
        let json = serde_json::to_string(&update).unwrap();
        assert_eq!(json, "{\"status\":\"completed\"}");
    }

    #[test]
    fn test_produced_project_serde() {
        let pp = ProducedProject {
            id: 42,
            serial_number: 7,
            project_mpn: "PRJ-001".to_string(),
            project_version: "2.0".to_string(),
            prj_ipn: 100,
            order_id: 5,
            time_completed: None,
        };
        let json = serde_json::to_string(&pp).unwrap();
        assert!(json.contains("\"serialNumber\":7"));
        assert!(json.contains("\"projectMpn\":\"PRJ-001\""));
        assert!(json.contains("\"prjIpn\":100"));
        assert!(json.contains("\"orderId\":5"));
        let back: ProducedProject = serde_json::from_str(&json).unwrap();
        assert_eq!(back, pp);
    }

    #[test]
    fn test_new_produced_project_serde() {
        let npp = NewProducedProject {
            project_mpn: "PRJ-002".to_string(),
            project_version: "1.0".to_string(),
            order_id: 3,
        };
        let json = serde_json::to_string(&npp).unwrap();
        assert!(json.contains("\"projectMpn\":\"PRJ-002\""));
        assert!(json.contains("\"projectVersion\":\"1.0\""));
        assert!(json.contains("\"orderId\":3"));
        let back: NewProducedProject = serde_json::from_str(&json).unwrap();
        assert_eq!(back, npp);
    }

    #[test]
    fn test_order_source_ordering() {
        let a = OrderSource { name: "Alpha".to_string(), contact_info: None };
        let b = OrderSource { name: "Beta".to_string(), contact_info: None };
        let c = OrderSource { name: "Charlie".to_string(), contact_info: None };
        let mut vec = vec![c.clone(), a.clone(), b.clone()];
        vec.sort();
        assert_eq!(vec[0].name, "Alpha");
        assert_eq!(vec[1].name, "Beta");
        assert_eq!(vec[2].name, "Charlie");
    }

    #[test]
    fn test_production_order_ordering() {
        let make_order = |id: i32| ProductionOrder {
            id,
            requestor: "Test".to_string(),
            status: ProductionStatus::Draft,
            time_created: Utc::now(),
            time_completed: None,
            lines: vec![],
        };
        let mut vec = vec![make_order(3), make_order(1), make_order(2)];
        vec.sort();
        assert_eq!(vec[0].id, 1);
        assert_eq!(vec[1].id, 2);
        assert_eq!(vec[2].id, 3);
    }

    #[test]
    fn test_status_response_serde() {
        let sr = StatusResponse { id: 10, status: ProductionStatus::InProgress };
        let json = serde_json::to_string(&sr).unwrap();
        assert!(json.contains("\"id\":10"));
        assert!(json.contains("\"status\":\"inProgress\""));
        let back: StatusResponse = serde_json::from_str(&json).unwrap();
        assert_eq!(back, sr);
    }

    #[test]
    fn test_reassign_request_serde() {
        let rr = ReassignRequest { order_id: 42 };
        let json = serde_json::to_string(&rr).unwrap();
        assert_eq!(json, "{\"order_id\":42}");
        let back: ReassignRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rr);
    }

    #[test]
    fn test_lines_update_serde() {
        let lu = LinesUpdate {
            lines: vec![
                OrderLine {
                    project_mpn: "PRJ-001".to_string(),
                    project_version: "1.0".to_string(),
                    q_ordered: 50,
                    q_completed: 10,
                },
            ],
        };
        let json = serde_json::to_string(&lu).unwrap();
        assert!(json.contains("\"lines\""));
        assert!(json.contains("\"projectMpn\":\"PRJ-001\""));
        let back: LinesUpdate = serde_json::from_str(&json).unwrap();
        assert_eq!(back, lu);
    }

    #[test]
    fn test_produced_project_ordering() {
        let make_pp = |id: i32| ProducedProject {
            id,
            serial_number: 1,
            project_mpn: "P".to_string(),
            project_version: "1".to_string(),
            prj_ipn: 1,
            order_id: 1,
            time_completed: None,
        };
        let mut vec = vec![make_pp(5), make_pp(2), make_pp(8)];
        vec.sort();
        assert_eq!(vec[0].id, 2);
        assert_eq!(vec[1].id, 5);
        assert_eq!(vec[2].id, 8);
    }
}

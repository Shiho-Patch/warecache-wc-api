#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;
use crate::data::search::FuzzySearch;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use serde_json;

//#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bom {
    pub name: String,
    pub ipn: i64,
    pub project_ipn: i64,
    pub time_created: DateTime<Utc>,
    pub time_modified: DateTime<Utc>,
    #[serde(default)]
    pub versions: Vec<BomVersion>,
}

/// cbindgen:rename="BomVersion"
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(rename = "BomVersion")]
pub struct BomVersion {
    pub version: String,
    pub time_created: DateTime<Utc>,
    #[serde(rename = "parts")]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    #[serde(rename = "partType")]
    pub type_field: String,
    #[serde(rename = "partIpn")]
    pub ipn: i64,
    #[serde(rename = "quantity")]
    pub q: i64,
    pub line_number: i64,
}

/// Flat server representation of a BOM (no nested versions)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatBom {
    pub ipn: i64,
    pub name: String,
    pub project_ipn: i64,
    pub time_created: DateTime<Utc>,
    pub time_modified: DateTime<Utc>,
}

/// Flat server representation of a BOM version (references parent BOM by IPN)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatBomVersion {
    pub bom_ipn: i64,
    pub version: String,
    pub time_created: DateTime<Utc>,
    pub parts: Vec<Item>,
}

impl BomVersion {
    pub fn new( ver: &str ) -> Self {
        Self {
            version: ver.to_string(),
            items: Vec::new(),
            time_created: Utc::now(),
        }
    }

    pub fn init( &mut self, items: &mut [Item] ) {
        self.items = items.to_vec();
    }

    pub fn add_item( &mut self, item: Item ) {
        self.items.push(item);
    }

    pub fn edit_item( &mut self, item: Item ) {
        for i in &mut self.items {
            if ( i.ipn == item.ipn) {
                i.ipn = item.ipn;
                i.q = item.q;
                i.type_field = item.type_field.clone();
                i.line_number = item.line_number;
            }
        }
    }

    pub fn rm_item( &mut self, ptype: &str, ipn: i64) {
        self.items.retain( |x| !(x.ipn == ipn && x.type_field == ptype) );
    }

    pub fn get_total_items( &self ) -> usize {
        return self.items.len();
    }

    /* Get the item at specified index */
    pub fn get_item_from_idx( &self, idx: usize ) -> Item {
        return self.items[idx].clone();
    }

    /* Get item from ipn */
    pub fn get_item_from_ipn( &self, ipn: i64 ) -> Item {
        return self.items.iter().find( |v| v.ipn == ipn).unwrap().clone();
    }
}

impl Bom {
    pub fn from_json( s: &String) -> Result<Bom, String> {
        let root: Vec<Bom> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) =>{
                return Err(e.to_string());
            }
        };
        let b: Bom = root[0].clone();
        return Ok(b);
    }
    pub fn to_json(self: &Bom) -> String {
        let mut vector:Vec<Bom> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }

    pub fn new( name: &str, project_ipn: i64, vers: Option<Vec<BomVersion>> ) -> Self {
        match vers {
            Some(v) => {
                Self {
                    ipn: 0,
                    time_created: Utc::now(),
                    time_modified: Utc::now(),
                    name: name.to_string(),
                    project_ipn,
                    versions: v.clone()
                }
            },
            None => {
                Self {
                    ipn: 0,
                    time_created: Utc::now(),
                    time_modified: Utc::now(),
                    name: name.to_string(),
                    project_ipn,
                    versions: Vec::new()
                }
            }
        }
    }

    pub fn add_ver( self: &mut Self, ver: BomVersion ) {
        /* Update the modified time */
        self.time_modified = Utc::now();
        self.versions.push( ver );
    }

    pub fn add_mult_ver( self: &mut Self, vers: &mut Vec<BomVersion>) {
        /* Update the modified time */
        self.time_modified = Utc::now();
        self.versions.append( vers );
    }

    pub fn rm_ver( self: &mut Self, ver: &str) {
        /* Update the modified time */
        self.time_modified = Utc::now();
        self.versions.retain( |x| x.version != ver );
    }

    pub fn get_ver( self: &Self, ver: &str) -> Option<BomVersion> {
        self.versions.iter().find( |v| v.version == ver).cloned()
    }

    pub fn get_ver_mut( self: &mut Self, ver: &str) -> Option<&mut BomVersion> {
        self.versions.iter_mut().find( |v| v.version == ver)
    }

    pub fn get_latest_ver( self: &mut Self ) -> Option<BomVersion> {
        match self.versions.iter().max_by_key(|v| v.time_created ) {
            Some(v) => Some(v.clone()),
            None => None
        }
    }

    pub fn get_latest_ver_name( self: &mut Self ) -> Option<String> {
        match self.versions.iter().max_by_key(|v| v.time_created ) {
            Some(v) => Some(v.version.clone()),
            None => None
        }
    }

    pub fn get_version_names( self: &Self ) -> Option<Vec<String>> {
        let version_names: Vec<String> = self.versions.iter().map(|v| v.version.clone() ).collect();
        if version_names.len() == 0 {
            return None;
        }
        else {
            return Some(version_names);
        }
    }

}

pub fn mock_bom() -> Bom {
    let item = Item {
        ipn: 8673,
        type_field: String::from("Opamp"),
        q: 30,
        line_number: 1,
    };
    let mut version = BomVersion::new("Electrical");
    version.add_item(item);
    Bom::new("Electrical", 12345, Some(vec![version]))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewBom {
    pub name: String,
    pub project_ipn: i64,
}

impl From<NewBom> for Bom {
    fn from(b: NewBom) -> Self {
        Bom::new( &b.name, b.project_ipn, None )
    }
}

impl Into<NewBom> for Bom {
    fn into(self) -> NewBom {
        NewBom {
            name: self.name,
            project_ipn: self.project_ipn,
        }
    }
}

struct SearchBomVersion<'a>(&'a str);

impl<'a> From<&'a str> for SearchBomVersion<'a> {
    fn from(value: &'a str) -> Self {
        SearchBomVersion {
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for SearchBomVersion<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

/// Search for bom version inside bom
impl FuzzySearch<SearchBomVersion<'_>, BomVersion> for Bom {
    fn search( self: &Self, query: &SearchBomVersion ) -> Vec<BomVersion> {
        self.versions.iter()
            .filter(|x| x.version.contains(&query.0) )
            .map(|x| x.clone())
            .collect::<Vec<BomVersion>>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Bom::new ──────────────────────────────────────────────────────

    #[test]
    fn test_bom_new_with_versions() {
        let ver = BomVersion::new("1.0");
        let bom = Bom::new("TestBom", 12345, Some(vec![ver.clone()]));

        assert_eq!(bom.ipn, 0);
        assert_eq!(bom.name, "TestBom");
        assert_eq!(bom.versions.len(), 1);
        assert_eq!(bom.versions[0].version, "1.0");
        assert_eq!(bom.project_ipn, 12345);
    }

    #[test]
    fn test_bom_new_without_versions() {
        let bom = Bom::new("EmptyBom", 12345, None);

        assert_eq!(bom.ipn, 0);
        assert_eq!(bom.name, "EmptyBom");
        assert!(bom.versions.is_empty());
    }

    // ── Version management ────────────────────────────────────────────

    #[test]
    fn test_bom_add_ver() {
        let mut bom = Bom::new("B", 1, None);
        let ver = BomVersion::new("2.0");

        bom.add_ver(ver);

        assert_eq!(bom.versions.len(), 1);
        assert_eq!(bom.versions[0].version, "2.0");
    }

    #[test]
    fn test_bom_add_mult_ver() {
        let mut bom = Bom::new("B", 1, None);
        let mut vers = vec![BomVersion::new("a"), BomVersion::new("b")];

        bom.add_mult_ver(&mut vers);

        assert_eq!(bom.versions.len(), 2);
    }

    #[test]
    fn test_bom_rm_ver() {
        let mut bom = Bom::new("B", 1, Some(vec![
            BomVersion::new("keep"),
            BomVersion::new("drop"),
        ]));

        bom.rm_ver("drop");

        assert_eq!(bom.versions.len(), 1);
        assert_eq!(bom.versions[0].version, "keep");
    }

    #[test]
    fn test_bom_get_ver_found() {
        let bom = Bom::new("B", 1, Some(vec![BomVersion::new("x")]));
        let result = bom.get_ver("x");

        assert!(result.is_some());
        assert_eq!(result.unwrap().version, "x");
    }

    #[test]
    fn test_bom_get_ver_not_found() {
        let bom = Bom::new("B", 1, None);
        assert!(bom.get_ver("missing").is_none());
    }

    #[test]
    fn test_bom_get_latest_ver() {
        let v1 = BomVersion::new("old");
        // v2 is created after v1, so its time_created >= v1.time_created
        let v2 = BomVersion::new("new");
        let mut bom = Bom::new("B", 1, Some(vec![v1, v2]));

        let latest = bom.get_latest_ver();
        assert!(latest.is_some());
        // The latest version should be the one with the highest time_created
    }

    #[test]
    fn test_bom_get_latest_ver_empty() {
        let mut bom = Bom::new("B", 1, None);
        assert!(bom.get_latest_ver().is_none());
    }

    #[test]
    fn test_bom_get_latest_ver_name() {
        let ver = BomVersion::new("only");
        let mut bom = Bom::new("B", 1, Some(vec![ver]));

        assert_eq!(bom.get_latest_ver_name(), Some("only".to_string()));
    }

    #[test]
    fn test_bom_get_latest_ver_name_empty() {
        let mut bom = Bom::new("B", 1, None);
        assert!(bom.get_latest_ver_name().is_none());
    }

    #[test]
    fn test_bom_get_version_names_some() {
        let bom = Bom::new("B", 1, Some(vec![
            BomVersion::new("v1"),
            BomVersion::new("v2"),
        ]));
        let names = bom.get_version_names().unwrap();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"v1".to_string()));
        assert!(names.contains(&"v2".to_string()));
    }

    #[test]
    fn test_bom_get_version_names_none() {
        let bom = Bom::new("B", 1, None);
        assert!(bom.get_version_names().is_none());
    }

    // ── JSON roundtrip ────────────────────────────────────────────────

    #[test]
    fn test_bom_json_roundtrip() {
        let bom = mock_bom();
        let json = bom.to_json();
        let parsed = Bom::from_json(&json).unwrap();

        assert_eq!(parsed, bom);
    }

    #[test]
    fn test_bom_json_error() {
        let bad_json = String::from("not valid json");
        assert!(Bom::from_json(&bad_json).is_err());
    }

    // ── BomVersion ────────────────────────────────────────────────────

    #[test]
    fn test_bom_version_new() {
        let bv = BomVersion::new("3.1");
        assert_eq!(bv.version, "3.1");
        assert!(bv.items.is_empty());
    }

    #[test]
    fn test_bom_version_init() {
        let mut bv = BomVersion::new("x");
        let mut items = vec![
            Item { type_field: "cap".into(), ipn: 1, q: 10, line_number: 1 },
            Item { type_field: "res".into(), ipn: 2, q: 20, line_number: 2 },
        ];
        bv.init(&mut items);
        assert_eq!(bv.items.len(), 2);
    }

    #[test]
    fn test_bom_version_add_item() {
        let mut bv = BomVersion::new("x");
        bv.add_item(Item { type_field: "ic".into(), ipn: 5, q: 3, line_number: 1 });
        assert_eq!(bv.get_total_items(), 1);
    }

    #[test]
    fn test_bom_version_edit_item() {
        let mut bv = BomVersion::new("x");
        bv.add_item(Item { type_field: "ic".into(), ipn: 5, q: 3, line_number: 1 });
        bv.edit_item(Item { type_field: "ic_v2".into(), ipn: 5, q: 99, line_number: 2 });
        let item = bv.get_item_from_ipn(5);
        assert_eq!(item.q, 99);
        assert_eq!(item.type_field, "ic_v2");
        assert_eq!(item.line_number, 2);
    }

    #[test]
    fn test_bom_version_rm_item() {
        let mut bv = BomVersion::new("x");
        bv.add_item(Item { type_field: "cap".into(), ipn: 10, q: 1, line_number: 1 });
        bv.add_item(Item { type_field: "res".into(), ipn: 20, q: 2, line_number: 2 });

        bv.rm_item("cap", 10);
        assert_eq!(bv.get_total_items(), 1);
    }

    #[test]
    fn test_bom_version_get_item_from_idx() {
        let mut bv = BomVersion::new("x");
        bv.add_item(Item { type_field: "a".into(), ipn: 1, q: 10, line_number: 1 });
        bv.add_item(Item { type_field: "b".into(), ipn: 2, q: 20, line_number: 2 });

        let item = bv.get_item_from_idx(1);
        assert_eq!(item.ipn, 2);
    }

    #[test]
    fn test_bom_version_get_item_from_ipn() {
        let mut bv = BomVersion::new("x");
        bv.add_item(Item { type_field: "c".into(), ipn: 42, q: 7, line_number: 1 });

        let item = bv.get_item_from_ipn(42);
        assert_eq!(item.q, 7);
        assert_eq!(item.type_field, "c");
    }

    // ── NewBom conversions ────────────────────────────────────────────

    #[test]
    fn test_newbom_from_bom() {
        let mut bom = mock_bom();
        bom.project_ipn = 42;
        let new_bom: NewBom = bom.clone().into();
        assert_eq!(new_bom.name, bom.name);
        assert_eq!(new_bom.project_ipn, 42);
    }

    #[test]
    fn test_bom_from_newbom() {
        let nb = NewBom { name: "NB".into(), project_ipn: 100 };
        let bom: Bom = nb.into();
        assert_eq!(bom.ipn, 0);
        assert_eq!(bom.name, "NB");
        assert_eq!(bom.project_ipn, 100);
        assert!(bom.versions.is_empty());
    }

    // ── mock_bom ──────────────────────────────────────────────────────

    #[test]
    fn test_mock_bom() {
        let bom = mock_bom();
        assert_eq!(bom.ipn, 0);
        assert_eq!(bom.name, "Electrical");
        assert_eq!(bom.versions.len(), 1);
        assert_eq!(bom.versions[0].items.len(), 1);
        assert_eq!(bom.versions[0].items[0].ipn, 8673);
    }

    #[test]
    fn test_flat_bom_serde() {
        let fb = FlatBom {
            ipn: 42,
            name: "Electrical".to_string(),
            project_ipn: 100,
            time_created: Utc::now(),
            time_modified: Utc::now(),
        };
        let json = serde_json::to_string(&fb).unwrap();
        assert!(json.contains("\"projectIpn\":100"));
        let back: FlatBom = serde_json::from_str(&json).unwrap();
        assert_eq!(back, fb);
    }

    #[test]
    fn test_bom_version_time_created() {
        let bom = Bom::new("B", 1, Some(vec![BomVersion::new("1.0")]));
        let ver = bom.get_ver("1.0").unwrap();
        assert!(ver.time_created.timestamp() > 0);

        /* Non-existent version */
        assert!(bom.get_ver("9.9.9").is_none());
    }

    #[test]
    fn test_bom_timestamps() {
        let bom = Bom::new("TimeBom", 1, None);
        assert!(bom.time_created.timestamp() > 0);
        assert!(bom.time_modified.timestamp() > 0);
    }

    #[test]
    fn test_flat_bom_version_serde() {
        let fbv = FlatBomVersion {
            bom_ipn: 42,
            version: "1.0".to_string(),
            time_created: Utc::now(),
            parts: vec![Item {
                type_field: "resistor".to_string(),
                ipn: 100,
                q: 10,
                line_number: 1,
            }],
        };
        let json = serde_json::to_string(&fbv).unwrap();
        assert!(json.contains("\"bomIpn\":42"));
        assert!(json.contains("\"lineNumber\":1"));
        let back: FlatBomVersion = serde_json::from_str(&json).unwrap();
        assert_eq!(back, fbv);
    }
}

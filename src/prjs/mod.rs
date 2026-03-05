#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use crate::data::search::FuzzySearch;
use crate::lifecycle::Lifecycle;
use std::hash::Hash;
use std::fmt::Display;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use serde_json;


#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prj {
    pub name: String,
    pub ipn: i64,
    pub mfg: String,
    #[serde(rename = "mpn")]
    pub pn: String,
    pub output_ptype: Option<String>,
    pub time_created: DateTime<Utc>,
    pub time_modified: DateTime<Utc>,
    #[serde(default)]
    pub versions: Vec<PrjVersion>,
}

impl Display for Prj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let fmt_time_created = self.time_created.to_rfc2822();
        let fmt_time_mod = self.time_modified.to_rfc2822();


        write!( f, "{{ ipn: {}, name: {}, pn: {}, time created: {}, time modified: {}, versions:[", &self.ipn, &self.name, &self.pn, fmt_time_created, fmt_time_mod )?;
        for ver in &self.versions {
            write!(f, "{},", &ver)?;
        }
        write!(f, "]}}")
    }
}


#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
#[serde(rename = "PrjVersion")]
pub struct PrjVersion {
    pub version: String,
    pub project_mpn: String,
    pub author: String,
    pub lifecycle: Lifecycle,
    pub time_created: DateTime<Utc>,
    pub boms: Vec<PrjBom>,
    #[serde(rename = "subProjects")]
    pub subprjs: Vec<Subprj>,
}


impl PrjVersion {
    pub fn new( version: &str, author: &str, boms: Option<Vec<PrjBom>>, subprjs: Option<Vec<Subprj>> ) -> Self {
        Self{
            version: version.to_string(),
            project_mpn: String::new(),
            author: author.to_string(),
            lifecycle: Lifecycle::Unknown,
            time_created: Utc::now(),
            boms: boms.unwrap_or_default(),
            subprjs: subprjs.unwrap_or_default(),
        }
    }

    pub fn add_bom( &mut self, bom: PrjBom ) {
        self.boms.push(bom);
    }

    pub fn rm_bom( &mut self, ipn: i64, version: &str ) {
        self.boms.retain( |x| (x.ipn != ipn)&&(x.version != version) );
    }

    pub fn get_bom( self: &mut Self, ipn: i64 ) -> Option<&PrjBom> {
        self.boms.iter().find( |x| x.ipn == ipn )
    }

    pub fn get_all_bom_ipns( self: &mut Self ) -> Vec<i64> {
        self.boms.iter().map(|x| x.ipn ).collect()
    }

    pub fn get_total_boms( &self ) -> usize {
        return self.boms.len();
    }

    pub fn get_bom_ver( self: &mut Self, ipn: i64 ) -> Option<String> {
        match self.boms.iter().find( |x| x.ipn == ipn ) {
            Some(v) => Some(v.version.clone()),
            None => None
        }
    }

    pub fn add_subprj( &mut self, subprj: Subprj ) {
        self.subprjs.push(subprj);
    }

    pub fn rm_subprj( &mut self, ipn: i32, version: &str ) {
        self.subprjs.retain( |x| (x.ipn != ipn)&&(x.version != version) );
    }

    pub fn get_total_subprjs( &self ) -> usize {
        return self.subprjs.len();
    }

    pub fn get_all_subprj_ipns( self: &mut Self ) -> Vec<i32> {
        self.subprjs.iter().map(|x| x.ipn ).collect()
    }

    pub fn get_all_subprj_versions( &self ) -> Vec<String> {
        self.subprjs.iter().map(|x| x.version.clone() ).collect()
    }

    pub fn get_all_subprj_quantities( &self ) -> Vec<i32> {
        self.subprjs.iter().map(|x| x.q ).collect()
    }

    pub fn get_subprj_from_idx( &self, idx: usize) -> Subprj {
        return self.subprjs[idx].clone();
    }

    pub fn get_subprj_from_ipn( &self, ipn: i32 ) -> Subprj {
        return self.subprjs.iter().find( |v| v.ipn == ipn).unwrap().clone();
    }

}

impl Display for PrjVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ version: {}, author: {}, time_created: {}, boms: [", &self.version, &self.author, &self.time_created)?;
        for bom in &self.boms{
            write!(f, "{}, ", &bom)?;
        }
        write!(f, "], subprjs: [" )?;
        for subprj in &self.subprjs {
            write!(f, "{}, ", &subprj)?;
        }
        write!(f, "] }}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrjBom {
    #[serde(rename = "bomIpn")]
    pub ipn: i64,
    #[serde(rename = "bomVersion")]
    pub version: String,
    pub quantity: i32,
}

impl Display for PrjBom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ipn: {}, version: {}, quantity: {}}}", &self.ipn, &self.version, &self.quantity )
    }
}


#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]

#[serde(rename_all = "camelCase")]
pub struct Subprj {
    pub ipn: i32,
    pub version: String,
    #[serde(rename = "quantity")]
    pub q: i32,
}

impl Display for Subprj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{{ipn: {}, version: {}, quantity: {}}}", &self.ipn, &self.version, &self.q )
    }
}

/// Flat server representation of a project (no nested versions)
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatProject {
    pub ipn: i64,
    pub mfg: String,
    pub mpn: String,
    pub name: String,
    pub output_ptype: Option<String>,
    pub time_created: DateTime<Utc>,
    pub time_modified: DateTime<Utc>,
}

/// Flat server representation of a project version
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatProjectVersion {
    pub prj_ipn: i64,
    pub project_mpn: String,
    pub version: String,
    pub author: String,
    pub lifecycle: Lifecycle,
    pub time_created: DateTime<Utc>,
    pub boms: Vec<PrjBom>,
    #[serde(rename = "subProjects")]
    pub sub_projects: Vec<Subprj>,
}

impl Prj {
    pub fn from_json( s: &String) -> Result<Prj, String> {
        let root: Vec<Prj> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) =>{
                return Err(e.to_string());
            }
        };
        let p: Prj = root[0].clone();
        return Ok(p);
    }
    pub fn to_json(self: &Prj) -> String {
        let mut vector:Vec<Prj> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }

    pub fn new( ipn: i64, name: &str, pn: &str, vers: Option<Vec<PrjVersion>> ) -> Self {
        let now = Utc::now();
        Self {
            ipn: ipn,
            mfg: String::new(),
            pn: pn.to_string(),
            output_ptype: None,
            time_created: now,
            time_modified: now,
            name: name.to_string(),
            versions: vers.unwrap_or_default(),
        }
    }

    pub fn add_ver( self: &mut Self, ver: PrjVersion ){
        self.time_modified = Utc::now();
        self.versions.push( ver );
    }

    pub fn add_mult_ver( self: &mut Self, vers: &mut Vec<PrjVersion>){
        self.time_modified = Utc::now();
        self.versions.append( vers )
    }

    pub fn rm_ver( self: &mut Self, ver: &str) {
        self.time_modified = Utc::now();
        self.versions.retain( |x| x.version != ver );
    }

    pub fn get_ver( self: &Self, ver: &str) -> Option<PrjVersion> {
        self.versions.iter().find( |v| v.version == ver).cloned()
    }

    pub fn get_ver_mut( self: &mut Self, ver: &str) -> Option<&mut PrjVersion> {
        self.versions.iter_mut().find( |v| v.version == ver)
    }

    pub fn get_latest_ver( self: &Self ) -> Option<PrjVersion> {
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

    pub fn get_all_ver_names( self: &mut Self ) -> Vec<String> {
        self.versions.iter().map(|v| v.version.clone() ).collect()
    }

    /// Takes version number, returns all subprojects of that version number
    pub fn get_all_subprj_ipns( self: &mut Self, ver: &str) -> Option<Vec<i32>> {
        match self.get_ver_mut(ver) {
            Some(v) => Some(v.get_all_subprj_ipns()),
            None => None
        }
    }

    /// Takes version number, returns all subproject version strings
    pub fn get_all_subprj_versions( &self, ver: &str) -> Option<Vec<String>> {
        match self.get_ver(ver) {
            Some(v) => Some(v.get_all_subprj_versions()),
            None => None
        }
    }

    pub fn get_all_subprj_quantities( &self, ver: &str) -> Option<Vec<i32>> {
        match self.get_ver(ver) {
            Some(v) => Some(v.get_all_subprj_quantities()),
            None => None
        }
    }

    /// Takes version number, returns all subprojects of that version number
    pub fn get_all_bom_ipns( self: &mut Self, ver: &str) -> Option<Vec<i64>> {
        match self.get_ver_mut(ver) {
            Some(v) => Some(v.get_all_bom_ipns()),
            None => None
        }
    }

    /// Wrapper for adding version bom
    pub fn add_version_bom( self: &mut Self, ver: &str, bom: PrjBom ) -> bool {
        match self.get_ver_mut(ver) {
            Some(v) => {
                v.add_bom(bom);
                self.time_modified = Utc::now();
                return true;
            }
            None => return false
        }
    }

    /// Wrapper for removing version bom
    pub fn rm_version_bom( self: &mut Self, ver: &str, bom_ver: &str, ipn: i64 ) -> bool {
        match self.get_ver_mut(ver) {
            Some(v) => {
                v.rm_bom(ipn, bom_ver);
                self.time_modified = Utc::now();
                return true;
            }
            None => return false
        }
    }

    /// Wrapper for adding version subprj
    pub fn add_version_subprj( self: &mut Self, ver: &str, sub: Subprj ) -> bool {
        match self.get_ver_mut(ver) {
            Some(v) => {
                v.add_subprj(sub);
                self.time_modified = Utc::now();
                return true;
            }
            None => return false
        }
    }

    /// Wrapper for removing version subprj
    pub fn rm_version_subprj( self: &mut Self, ver: &str, sub_ver: &str, ipn: i32 ) -> bool {
        match self.get_ver_mut(ver) {
            Some(v) => {
                v.rm_subprj(ipn, sub_ver);
                self.time_modified = Utc::now();
                return true;
            }
            None => return false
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrj {
    pub name: String,
    pub mfg: String,
    #[serde(rename = "mpn")]
    pub pn: String,
    pub output_ptype: Option<String>,
    #[serde(default)]
    pub versions: Vec<PrjVersion>,
}

impl From<NewPrj> for Prj {
    fn from(p: NewPrj) -> Self {
        let mut prj = Prj::new( 0, &p.name, &p.pn, if p.versions.is_empty() { None } else { Some(p.versions) } );
        prj.mfg = p.mfg;
        prj.output_ptype = p.output_ptype;
        prj
    }
}

impl Into<NewPrj> for Prj {
    fn into(self) -> NewPrj {
        NewPrj {
            name: self.name,
            mfg: self.mfg,
            pn: self.pn,
            output_ptype: self.output_ptype,
            versions: self.versions
        }
    }
}

struct SearchPrjVersion<'a>(&'a str);

impl<'a> From<&'a str> for SearchPrjVersion<'a> {
    fn from(value: &'a str) -> Self {
        SearchPrjVersion {
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for SearchPrjVersion<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

/// Search for bom version inside bom
impl FuzzySearch<SearchPrjVersion<'_>, PrjVersion> for Prj {
    fn search( self: &Self, query: &SearchPrjVersion ) -> Vec<PrjVersion> {
        self.versions.iter()
            .filter(|x| x.version.contains(&query.0) )
            .map(|x| x.clone())
            .collect::<Vec<PrjVersion>>()
    }
}


/// Create a mock project for testing
pub fn mock_prj() -> Prj{
    let bom = PrjBom {
        ipn: 4356,
        version: String::from("4.5.6"),
        quantity: 1,
    };
    let subprj = Subprj {
        ipn: 13458,
        version: String::from("6.2.1"),
        q: 2
    };
    let version = PrjVersion::new("1.2.3", "John Doe", Some(vec![bom]), Some(vec![subprj]));
    Prj::new(12345, "Test Project", "20-1000-0001", Some(vec![version]) )
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- Prj::new --

    #[test]
    fn test_prj_new_with_versions() {
        let ver = PrjVersion::new("1.0", "Author", None, None);
        let prj = Prj::new(10, "MyPrj", "PN-001", Some(vec![ver]));

        assert_eq!(prj.ipn, 10);
        assert_eq!(prj.name, "MyPrj");
        assert_eq!(prj.pn, "PN-001");
        assert_eq!(prj.versions.len(), 1);
        assert_eq!(prj.time_created, prj.time_modified);
    }

    #[test]
    fn test_prj_new_without_versions() {
        let prj = Prj::new(20, "EmptyPrj", "PN-002", None);

        assert!(prj.versions.is_empty());
        assert_eq!(prj.name, "EmptyPrj");
    }

    // -- Version management --

    #[test]
    fn test_prj_add_ver() {
        let mut prj = Prj::new(1, "P", "PN", None);
        let ver = PrjVersion::new("2.0", "Bob", None, None);
        prj.add_ver(ver);

        assert_eq!(prj.versions.len(), 1);
        assert_eq!(prj.versions[0].version, "2.0");
        assert_eq!(prj.versions[0].author, "Bob");
    }

    #[test]
    fn test_prj_rm_ver() {
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("keep", "A", None, None),
            PrjVersion::new("drop", "B", None, None),
        ]));

        prj.rm_ver("drop");
        assert_eq!(prj.versions.len(), 1);
        assert_eq!(prj.versions[0].version, "keep");
    }

    #[test]
    fn test_prj_get_ver() {
        let prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, None),
        ]));
        assert!(prj.get_ver("v1").is_some());
        assert!(prj.get_ver("missing").is_none());
    }

    #[test]
    fn test_prj_get_latest_ver() {
        let prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("a", "A", None, None),
            PrjVersion::new("b", "B", None, None),
        ]));
        let latest = prj.get_latest_ver();
        assert!(latest.is_some());
    }

    #[test]
    fn test_prj_get_latest_ver_empty() {
        let prj = Prj::new(1, "P", "PN", None);
        assert!(prj.get_latest_ver().is_none());
    }

    #[test]
    fn test_prj_get_version_names_some() {
        let prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, None),
            PrjVersion::new("v2", "B", None, None),
        ]));
        let names = prj.get_version_names().unwrap();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"v1".to_string()));
        assert!(names.contains(&"v2".to_string()));
    }

    #[test]
    fn test_prj_get_version_names_none() {
        let prj = Prj::new(1, "P", "PN", None);
        assert!(prj.get_version_names().is_none());
    }

    #[test]
    fn test_prj_get_latest_ver_name() {
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("only", "A", None, None),
        ]));
        assert_eq!(prj.get_latest_ver_name(), Some("only".to_string()));
    }

    // -- JSON roundtrip --

    #[test]
    fn test_prj_json_roundtrip() {
        let prj = mock_prj();
        let json = prj.to_json();
        let parsed = Prj::from_json(&json).unwrap();
        assert_eq!(parsed, prj);
    }

    #[test]
    fn test_prj_json_error() {
        let bad = String::from("not json");
        assert!(Prj::from_json(&bad).is_err());
    }

    // -- PrjVersion --

    #[test]
    fn test_prj_version_new_none_boms_subprjs() {
        let pv = PrjVersion::new("1.0", "Author", None, None);
        assert_eq!(pv.version, "1.0");
        assert_eq!(pv.author, "Author");
        assert!(pv.boms.is_empty());
        assert!(pv.subprjs.is_empty());
        assert_eq!(pv.lifecycle, Lifecycle::Unknown);
    }

    // -- PrjVersion BOM CRUD --

    #[test]
    fn test_prj_version_bom_crud() {
        let mut pv = PrjVersion::new("1.0", "A", None, None);
        let bom = PrjBom { ipn: 100, version: "b1".into(), quantity: 1 };

        pv.add_bom(bom.clone());
        assert_eq!(pv.get_total_boms(), 1);

        let found = pv.get_bom(100);
        assert!(found.is_some());
        assert_eq!(found.unwrap().version, "b1");

        let ipns = pv.get_all_bom_ipns();
        assert_eq!(ipns, vec![100]);

        pv.rm_bom(100, "b1");
        assert_eq!(pv.get_total_boms(), 0);
    }

    // -- PrjVersion Subprj CRUD --

    #[test]
    fn test_prj_version_subprj_crud() {
        let mut pv = PrjVersion::new("1.0", "A", None, None);
        let sub = Subprj { ipn: 200, version: "s1".into(), q: 5 };

        pv.add_subprj(sub.clone());
        assert_eq!(pv.get_total_subprjs(), 1);

        let by_idx = pv.get_subprj_from_idx(0);
        assert_eq!(by_idx.ipn, 200);

        let by_ipn = pv.get_subprj_from_ipn(200);
        assert_eq!(by_ipn.q, 5);

        let ipns = pv.get_all_subprj_ipns();
        assert_eq!(ipns, vec![200]);

        pv.rm_subprj(200, "s1");
        assert_eq!(pv.get_total_subprjs(), 0);
    }

    #[test]
    fn test_prj_version_subprj_quantities() {
        let mut pv = PrjVersion::new("1.0", "A", None, None);
        pv.add_subprj(Subprj { ipn: 100, version: "s1".into(), q: 3 });
        pv.add_subprj(Subprj { ipn: 200, version: "s2".into(), q: 7 });

        let qtys = pv.get_all_subprj_quantities();
        assert_eq!(qtys, vec![3, 7]);
    }

    #[test]
    fn test_prj_get_all_subprj_quantities() {
        let sub1 = Subprj { ipn: 10, version: "v1".into(), q: 2 };
        let sub2 = Subprj { ipn: 20, version: "v1".into(), q: 5 };
        let prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, Some(vec![sub1, sub2])),
        ]));

        let qtys = prj.get_all_subprj_quantities("v1").unwrap();
        assert_eq!(qtys, vec![2, 5]);
        assert!(prj.get_all_subprj_quantities("nonexistent").is_none());
    }

    // -- Prj wrapper methods --

    #[test]
    fn test_prj_add_version_bom() {
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, None),
        ]));
        let bom = PrjBom { ipn: 50, version: "bv".into(), quantity: 1 };

        assert!(prj.add_version_bom("v1", bom));
        assert!(!prj.add_version_bom("nonexistent", PrjBom { ipn: 1, version: "x".into(), quantity: 1 }));
    }

    #[test]
    fn test_prj_rm_version_bom() {
        let bom = PrjBom { ipn: 50, version: "bv".into(), quantity: 1 };
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", Some(vec![bom]), None),
        ]));

        assert!(prj.rm_version_bom("v1", "bv", 50));
        assert!(!prj.rm_version_bom("nonexistent", "bv", 50));
    }

    #[test]
    fn test_prj_add_version_subprj() {
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, None),
        ]));
        let sub = Subprj { ipn: 300, version: "sv".into(), q: 1 };

        assert!(prj.add_version_subprj("v1", sub));
        assert!(!prj.add_version_subprj("nonexistent", Subprj { ipn: 1, version: "x".into(), q: 1 }));
    }

    #[test]
    fn test_prj_rm_version_subprj() {
        let sub = Subprj { ipn: 300, version: "sv".into(), q: 1 };
        let mut prj = Prj::new(1, "P", "PN", Some(vec![
            PrjVersion::new("v1", "A", None, Some(vec![sub])),
        ]));

        assert!(prj.rm_version_subprj("v1", "sv", 300));
        assert!(!prj.rm_version_subprj("nonexistent", "sv", 300));
    }

    // -- NewPrj conversions --

    #[test]
    fn test_newprj_from_prj() {
        let prj = mock_prj();
        let np: NewPrj = prj.clone().into();
        assert_eq!(np.name, prj.name);
        assert_eq!(np.pn, prj.pn);
        assert_eq!(np.output_ptype, prj.output_ptype);
        assert_eq!(np.versions, prj.versions);
    }

    #[test]
    fn test_prj_from_newprj_with_versions() {
        let ver = PrjVersion::new("v1", "A", None, None);
        let np = NewPrj { name: "NP".into(), mfg: "M".into(), pn: "PN".into(), output_ptype: None, versions: vec![ver] };
        let prj: Prj = np.into();
        assert_eq!(prj.ipn, 0);
        assert_eq!(prj.versions.len(), 1);
    }

    #[test]
    fn test_prj_from_newprj_no_versions() {
        let np = NewPrj { name: "NP".into(), mfg: "M".into(), pn: "PN".into(), output_ptype: None, versions: vec![] };
        let prj: Prj = np.into();
        assert!(prj.versions.is_empty());
    }

    // -- mock_prj --

    #[test]
    fn test_mock_prj() {
        let prj = mock_prj();
        assert_eq!(prj.ipn, 12345);
        assert_eq!(prj.name, "Test Project");
        assert_eq!(prj.pn, "20-1000-0001");
        assert_eq!(prj.versions.len(), 1);
        assert_eq!(prj.versions[0].version, "1.2.3");
        assert_eq!(prj.versions[0].author, "John Doe");
        assert_eq!(prj.versions[0].boms.len(), 1);
        assert_eq!(prj.versions[0].subprjs.len(), 1);
    }

    #[test]
    fn test_flat_project_serde() {
        let fp = FlatProject {
            ipn: 99,
            mfg: "Acme".to_string(),
            mpn: "PRJ-001".to_string(),
            name: "Test Project".to_string(),
            output_ptype: Some("PCB".to_string()),
            time_created: Utc::now(),
            time_modified: Utc::now(),
        };
        let json = serde_json::to_string(&fp).unwrap();
        assert!(json.contains("\"outputPtype\":\"PCB\""));
        assert!(json.contains("\"timeCreated\":"));
        let back: FlatProject = serde_json::from_str(&json).unwrap();
        assert_eq!(back, fp);
    }

    #[test]
    fn test_flat_project_version_serde() {
        let fpv = FlatProjectVersion {
            prj_ipn: 99,
            project_mpn: "PRJ-001".to_string(),
            version: "1.0".to_string(),
            author: "Alice".to_string(),
            lifecycle: Lifecycle::Production,
            time_created: Utc::now(),
            boms: vec![PrjBom {
                ipn: 42,
                version: "2.0".to_string(),
                quantity: 1,
            }],
            sub_projects: vec![],
        };
        let json = serde_json::to_string(&fpv).unwrap();
        assert!(json.contains("\"prjIpn\":99"));
        assert!(json.contains("\"projectMpn\":\"PRJ-001\""));
        assert!(json.contains("\"subProjects\":[]"));
        let back: FlatProjectVersion = serde_json::from_str(&json).unwrap();
        assert_eq!(back, fpv);
    }
}

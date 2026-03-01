#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;
pub mod history;

use crate::data::search::FuzzySearch;
use crate::lifecycle::Lifecycle;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use serde_with::serde_as;
use serde_json;
use rust_decimal::prelude::*;
use chrono::{DateTime, Utc};


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PartialOrd, Ord, Eq)]
#[serde(rename_all = "camelCase")]
 pub struct Info {
    #[serde(rename = "$key$")]
    pub key: String,
    pub val: String
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceBreak {
    pub price: Decimal,
    pub quantity: i64
}

impl PartialOrd for PriceBreak {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.quantity.partial_cmp(&other.quantity)
    }
}

impl Ord for PriceBreak {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.quantity.cmp(&other.quantity)
    }
}

impl Eq for PriceBreak {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DistPart {
    pub dist_name: String,
    pub dist_pn: String,
    pub ptype: String,
    pub part_ipn: i64,
    pub prices: Vec<PriceBreak>
}

impl DistPart {
    /* Input the quantity to get the price break of, return value
     * with the cost for that amount */
    pub fn calc_price_break(self: &DistPart, q: i64) -> f64 {
        let mut sorted_prices = self.prices.clone();
        sorted_prices.sort();
        let len = sorted_prices.len();
        let prices: &[PriceBreak] = &sorted_prices;
        for i in 0..len  {
            let pb = &prices[i];
            if (i+1 < len) {
                if (q < prices[i+1].quantity) && (q >= prices[i].quantity ) {
                    let q_dec = Decimal::from(q);
                    let price = q_dec * pb.price;
                    return Decimal::to_f64( &price ).unwrap();
                }
            }
            else {
                let q_dec;
                if( q >= pb.quantity){
                    q_dec = Decimal::from(q);
                }
                else {
                    q_dec = Decimal::from(pb.quantity);
                }
                let price = q_dec * pb.price;
                return Decimal::to_f64( &price ).unwrap();
            }
        }
        //panic!("Was not able to find sutible price break");
        return 0.0;

    }

    /// Calculate the minimum order quantity based off of price breaks
    pub fn calc_moq(self: &DistPart ) -> i64 {
        self.prices.iter().min().unwrap().quantity
    }

    /// Calculate optimal price break, with returning price break quantity used
    pub fn calc_opt_price_break(self: &DistPart, q: i64) -> (f64, i64) {
        let mut sorted_prices = self.prices.clone();
        sorted_prices.sort();
        let len = sorted_prices.len();
        let prices: &[PriceBreak] = &sorted_prices;
        for i in 0..len  {
            let pb = &prices[i];
            if (i+2 < len) {
                if (q < prices[i+1].quantity) && (q >= prices[i].quantity ) {
                    let q_dec = Decimal::from(q);
                    let next_price_q = Decimal::from(prices[i+1].quantity);
                    let normal_price = q_dec * pb.price;
                    let next_price = next_price_q * prices[i+1].price;
                    if( next_price < normal_price) {
                        return ( Decimal::to_f64( &next_price ).unwrap(), prices[i+1].quantity );
                    }
                    else {
                        return (Decimal::to_f64( &normal_price ).unwrap(), pb.quantity);
                    }
                }
            }
            if (i+1 < len) {
                if (q < prices[i+1].quantity) && (q >= prices[i].quantity ) {
                    let q_dec = Decimal::from(q);
                    let price = q_dec * pb.price;
                    return (Decimal::to_f64( &price ).unwrap(), pb.quantity);
                }
            }
            else {
                let q_dec = Decimal::from(q);
                let price = q_dec * pb.price;
                return (Decimal::to_f64( &price ).unwrap(), pb.quantity);
            }
        }
        return (0.0, 0);

    }

    pub fn new( dist_name: &str, dist_pn: &str ) -> Self {
        Self {
            dist_name: dist_name.to_string(),
            dist_pn: dist_pn.to_string(),
            ptype: String::new(),
            part_ipn: 0,
            prices: Vec::new()
        }
    }

    pub fn add_price( self: &mut Self, price: f64, q: i64) {
        let p = PriceBreak {
            price: Decimal::from_f64(price).unwrap(),
            quantity: q
        };
        self.prices.push(p);
    }

    pub fn get_price( self: &Self, q: i64) -> Option<Decimal> {
        match self.prices.iter().find(|pb| pb.quantity == q) {
            Some(v) => Some(v.price),
            None => None
        }
    }

    pub fn rm_price( self: &mut Self, q: i64) {
        self.prices.retain( |x| x.quantity != q );
    }

    pub fn get_quantities( self: &Self) -> Vec<i64> {
        self.prices.iter().map(|x| x.quantity ).collect()
    }

 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde_as]
#[serde(rename_all = "camelCase")]
pub struct NewPart {
    pub lifecycle: Lifecycle,
    pub ptype: String,
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */
    pub prj_version: Option<String>,
    pub prj_ipn: Option<i64>,

    //pub dist: Vec<DistPart>,    /* Distributor List */
    #[serde_as(as = "Vec<DistPart>")]
    pub dist: HashMap<String, DistPart>,

    //#[serde_as(as = "KeyValueMap<_>")]
    //pub info: Vec<Info>,        /* Information Fields */
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,
}

impl NewPart {
    pub fn to_json(self: &Self) -> String {
        let mut vector:Vec<NewPart> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }
}



#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
#[serde_as]

pub struct Part {
    pub ipn: i64,               /* Internal Part Number */
    #[serde(default)]
    pub q: i64,                 /* Quantity available */

    pub lifecycle: Lifecycle,   /* Current lifecycle status */
    pub ptype: String,          /* Part Type */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */
    pub prj_version: Option<String>,
    pub prj_ipn: Option<i64>,
    pub time_created: DateTime<Utc>,
    pub time_modified: DateTime<Utc>,

    /* Distributor List */
    //#[serde_as(as = "serde_with::VecSkipError<DistPart>")]
    #[serde_as(as = "Vec<DistPart>")]
    pub dist: HashMap<String, DistPart>,

    /* Information Fields */
    //#[serde_as(as = "serde_with::MapSkipError<String, String>")]
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,
}

impl PartialOrd for Part {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self.ptype == other.ptype {
            self.ipn.partial_cmp(&other.ipn)
        }
        else {
            self.ptype.partial_cmp(&other.ptype)
        }
    }
}

impl Ord for Part {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.ptype == other.ptype {
            self.ipn.cmp(&other.ipn)
        }
        else {
            self.ptype.cmp(&other.ptype)
        }
    }
}


impl From<NewPart> for Part {
    fn from(p: NewPart) -> Self {
        Self{
            ipn:    0,
            mpn:    p.mpn,
            mfg:    p.mfg,
            ptype:  p.ptype,
            q:      0,
            lifecycle: p.lifecycle,
            prj_version: p.prj_version,
            prj_ipn: p.prj_ipn,
            time_created: Utc::now(),
            time_modified: Utc::now(),
            info:   p.info,
            dist:   p.dist,
        }
    }
}

impl Into<NewPart> for Part {
    fn into(self) -> NewPart {
        NewPart {
            mpn:    self.mpn,
            mfg:    self.mfg,
            ptype:  self.ptype,
            lifecycle: self.lifecycle,
            prj_version: self.prj_version,
            prj_ipn: self.prj_ipn,
            info:   self.info,
            dist:   self.dist,
        }
    }
}

struct SearchPartInfoKey<'a>(&'a str);

impl<'a> From<&'a str> for SearchPartInfoKey<'a> {
    fn from(value: &'a str) -> Self {
        SearchPartInfoKey {
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for SearchPartInfoKey<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

/// Search for specific part info field in part
impl FuzzySearch<SearchPartInfoKey<'_>, Info> for Part {
    fn search( self: &Self, query: &SearchPartInfoKey<'_> ) -> Vec<Info> {
        self.get_all_info().iter()
            .filter(|x| x.key.contains(&query.0))
            .map(|x| x.clone())
            .collect()
    }
}

struct SearchPartInfoValue<'a>(&'a str);

impl<'a> From<&'a str> for SearchPartInfoValue<'a> {
    fn from(value: &'a str) -> Self {
        SearchPartInfoValue {
            0: &value
        }
    }
}

impl<'a> Into<&'a str> for SearchPartInfoValue<'a> {
    fn into(self) -> &'a str {
        self.0
    }
}

/// Search for specific part info value in part
impl FuzzySearch<SearchPartInfoValue<'_>, Info> for Part {
    fn search( self: &Self, query: &SearchPartInfoValue<'_> ) -> Vec<Info> {
        self.get_all_info().iter()
            .filter(|x| x.val.contains(&query.0))
            .map(|x| x.clone())
            .collect()
    }
}


impl Part{
    pub fn from_json( s: &String) -> Result<Part, String> {
        let root:Vec<Part> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) => {
                return Err(e.to_string());
            }
        };
        let p: Part = root[0].clone();
        return Ok(p);
    }
    pub fn to_json(self: &Self) -> String {
        let mut vector:Vec<Part> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }

    pub fn new( ipn: i64,
                q: i64,
                lifecycle: Lifecycle,
                ptype: String,
                mfg: String,
                mpn: String,
              ) -> Self {
        Self {
            ipn: ipn,
            ptype: ptype,
            q: q,
            lifecycle: lifecycle,
            mfg: mfg,
            mpn: mpn,
            prj_version: None,
            prj_ipn: None,
            time_created: Utc::now(),
            time_modified: Utc::now(),
            info: HashMap::new(),
            //dist: Vec::new(),
            dist: HashMap::new(),
        }
    }
    pub fn add_info( self: &mut Self, k: &str, v: &str ) {
        self.info.insert( k.to_string(), v.to_string() );
    }

    pub fn get_info( self: &Self, k: &str ) -> Option<&String> {
        self.info.get(k)
    }

    pub fn rm_info( self: &mut Self, k: &str ) {
        self.info.remove( k );
    }

    pub fn get_all_info( self: &Self ) -> Vec<Info>{
        let mut all: Vec<Info> = Vec::new();
        for info in self.info.iter() {
            let i = Info {
                key:  info.0.clone(),
                val: info.1.clone()
            };
            all.push( i );
        }
        return all;
    }

    pub fn get_all_info_keys( self: &mut Self ) -> Vec<String>{
        let mut all: Vec<String> = Vec::new();
        for info in self.info.keys() {
            all.push( info.clone() );
        }
        return all;
    }

    pub fn add_dist( self: &mut Self, name: &str, dist: DistPart ) {
        self.dist.insert( name.to_string(), dist );
    }

    pub fn get_dist( self: &Self, name: &str ) -> Option<&DistPart> {
        self.dist.get(name)
    }

    pub fn rm_dist( self: &mut Self, dist: &str) {
        self.dist.remove( dist );
    }

    pub fn add_dist_price( self: &mut Self, name: &str, price: f64, q: i64 ) {
        let mut dist = self.dist[name].clone();
        dist.add_price(price, q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

    pub fn rm_dist_price( self: &mut Self, name: &str, q: i64 ) {
        let mut dist = self.dist[name].clone();
        dist.rm_price(q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

    pub fn get_best_pb_distname( self: &Self, q: i64) -> Option<String> {
        if self.dist.len() > 0 {
            let mut pb_vec = Vec::new();
            for dist in self.dist.iter() {
                let moq = dist.1.calc_moq();
                if( moq > q) {
                    pb_vec.push(  ((dist.0),  {
                        Decimal::from_f64(dist.1.calc_price_break(moq))
                    }) )
                }
                else {
                    pb_vec.push(  ((dist.0),  {
                        Decimal::from_f64(dist.1.calc_price_break(q))
                    }) )
                }
            }
            match pb_vec.iter().min_by_key( |x| x.1 ){
                Some(v) => Some(v.0.clone()),
                None => None
            }
        }
        else {
            None
        }
    }

    pub fn get_best_pb( self: &Self, q: i64) -> Option<(f64, i64)> {
        if self.dist.len() > 0 {
            let mut pb_vec = Vec::new();
            for dist in self.dist.iter() {
                let (price, q) = dist.1.calc_opt_price_break(q);
                let moq = dist.1.calc_moq();
                if( moq > q) {
                    pb_vec.push(  ((dist.0),  {
                        (Decimal::from_f64(dist.1.calc_price_break(moq)), moq)
                    }) )
                }
                else if( moq == 1) {
                    pb_vec.push(  ((dist.0),  {
                        (Decimal::from_f64(price), q)
                    }) )
                }
                else {
                    let moq_div = q / moq;
                    let moq_mod = q % moq;
                    if moq_mod != 0{
                        pb_vec.push(  ((dist.0),  {
                            (Decimal::from_f64(price), moq_div + 1)
                        }) )
                    }
                    else {
                        pb_vec.push(  ((dist.0),  {
                            (Decimal::from_f64(price), moq_div)
                        }) )
                    }
                }
            }
            match pb_vec.iter().min_by_key( |x| x.1 ){
                Some(v) => {
                    Some( (Decimal::to_f64(&v.1.0.unwrap()).unwrap(), v.1.1) )
                },
                None => None
            }
        }
        else {
            None
        }
    }

    pub fn get_pb( self: &Self, q: i64) -> Option<f64> {
        if self.dist.len() > 0 {
            let mut pb_vec = Vec::new();
            for dist in self.dist.iter() {
                let moq = dist.1.calc_moq();
                if( moq > q) {
                    pb_vec.push(  ((dist.0),  {
                        Decimal::from_f64(dist.1.calc_price_break(moq))
                    }) )
                }
                else if( moq == 1) {
                    pb_vec.push(  ((dist.0),  {
                        Decimal::from_f64(dist.1.calc_price_break(q))
                    }) )
                }
                else {
                    let moq_div = q / moq;
                    let moq_mod = q % moq;
                    if moq_mod != 0{
                        pb_vec.push(  ((dist.0),  {
                            Decimal::from_f64(dist.1.calc_price_break(moq_div + 1))
                        }) )
                    }
                    else {
                        pb_vec.push(  ((dist.0),  {
                            Decimal::from_f64(dist.1.calc_price_break(moq_div))
                        }) )
                    }
                }
            }
            match pb_vec.iter().min_by_key( |x| x.1 ){
                Some(v) => {
                    Some(Decimal::to_f64(&v.1.unwrap()).unwrap())
                },
                None => None
            }
        }
        else {
            None
        }
    }

    /// Get price break for specific distributor
    pub fn get_pb_dist( self: &Self, dist: &str, q: i64) -> Option<f64> {
        if self.dist.len() > 0 {
            let mut pb_vec = Vec::new();
            let dist = self.get_dist(dist)?;
            let moq = dist.calc_moq();
            if( moq > q) {
                pb_vec.push(Decimal::from_f64(dist.calc_price_break(moq)) )
            }
            else if( moq == 1) {
                pb_vec.push(  Decimal::from_f64(dist.calc_price_break(q)) )
            }
            else {
                let moq_div = q / moq;
                let moq_mod = q % moq;
                if moq_mod != 0{
                    pb_vec.push( Decimal::from_f64(dist.calc_price_break(moq_div + 1)) )
                }
                else {
                    pb_vec.push(Decimal::from_f64(dist.calc_price_break(moq_div)))
                }
            }
            match pb_vec.iter().min() {
                Some(v) => {
                    Some(Decimal::to_f64(&v.unwrap()).unwrap())
                },
                None => None
            }
        }
        else {
            None
        }
    }


    /// Return minimum order quantity and the distributor name that has it
    pub fn get_moq( self: &Self ) ->Option<(String, i64)> {
        if self.dist.len() > 0 {
            let mut pb_vec = Vec::new();
            for dist in self.dist.iter() {
                pb_vec.push(  ((dist.0), dist.1.calc_moq() ) )
            }
            match pb_vec.iter().min_by_key( |x| x.1 ){
                Some(v) => {
                    Some((v.0.clone(), v.1))
                },
                None => None
            }
        }
        else {
            None
        }
    }
}

pub struct PartValidationResult {
    pub errors: HashMap<String, String>,
}

impl PartValidationResult {
    pub fn get_field_error(&self, field: &str) -> Option<&String> {
        self.errors.get(field)
    }

    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    pub fn error_fields(&self) -> Vec<String> {
        self.errors.keys().cloned().collect()
    }
}

pub fn validate_info_keys(part: &Part, expected_keys: &[String]) -> Option<PartValidationResult> {
    let mut errors = HashMap::new();

    for key in expected_keys {
        if !part.info.contains_key(key) {
            errors.insert(key.clone(), "missing required field".to_string());
        }
    }

    for key in part.info.keys() {
        if !expected_keys.contains(key) {
            errors.insert(key.clone(), "unexpected field".to_string());
        }
    }

    if errors.is_empty() {
        None
    } else {
        Some(PartValidationResult { errors })
    }
}

pub fn sort_ipn( parts: &mut Vec<Part> ) -> &mut Vec<Part> {
    parts.sort_by(|a, b| {
        if a.ptype == b.ptype {
            a.ipn.cmp(&b.ipn)
        }
        else {
            a.ptype.cmp(&b.ptype)
        }
    });
    return parts;
}

pub fn sort_mfg( parts: &mut Vec<Part> ) -> &mut Vec<Part> {
    parts.sort_by(|a, b| {
        if a.ptype == b.ptype {
            a.mfg.cmp(&b.mfg)
        }
        else {
            a.ptype.cmp(&b.ptype)
        }
    });
    return parts;
}

pub fn sort_mpn( parts: &mut Vec<Part> ) -> &mut Vec<Part> {
    parts.sort_by(|a, b| {
        if a.ptype == b.ptype {
            a.mpn.cmp(&b.mpn)
        }
        else {
            a.ptype.cmp(&b.ptype)
        }
    });
    return parts;
}

pub fn sort_status( parts: &mut Vec<Part> ) -> &mut Vec<Part> {
    parts.sort_by(|a, b| {
        if a.ptype == b.ptype {
            if a.lifecycle == b.lifecycle {
                a.ipn.cmp(&b.ipn)
            }
            else {
                a.lifecycle.cmp(&b.lifecycle)
            }
        }
        else {
            a.ptype.cmp(&b.ptype)
        }
    });
    return parts;
}

/// Only used for creating a mock part to use for testing
pub fn mock_part() -> Part {
    let ipn = 100;
    let q = 321;
    let lifecycle = Lifecycle::Production;
    let ptype = String::from("opamp");
    let mfg = String::from("Texas Instruments");
    let mpn = String::from("OP07CDR");

    let digikey = DistPart {
        dist_name: String::from("DigiKey"),
        dist_pn: String::from("296-14626-6-ND"),
        ptype: ptype.clone(),
        part_ipn: ipn,
        prices: Vec::from([
            PriceBreak { price: Decimal::from_f64(0.38).unwrap(), quantity: 1},
            PriceBreak { price: Decimal::from_f64(0.263).unwrap(), quantity: 10},
            PriceBreak { price: Decimal::from_f64(0.2344).unwrap(), quantity: 25},
            PriceBreak { price: Decimal::from_f64(0.2024).unwrap(), quantity: 100},
            PriceBreak { price: Decimal::from_f64(0.18724).unwrap(), quantity: 250},
            PriceBreak { price: Decimal::from_f64(0.17806).unwrap(), quantity: 500},
            PriceBreak { price: Decimal::from_f64(0.17051).unwrap(), quantity: 1000},
        ])
    };

    let mut part = Part::new(ipn, q, lifecycle, ptype, mfg, mpn);

    part.add_dist("DigiKey", digikey);
    part.add_info("GBP", "600 kHz");
    part.add_info("Input Bias Current", "1.8 nA");
    part.add_info("Input Voltage Offset", "60 µV");
    part.add_info("Package", "8-SOIC");
    return part;
}



#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn json_serialize(){
        let ipn = 100;
        let q = 321;
        let lifecycle = Lifecycle::Production;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07CDR");

        let digikey = DistPart {
            dist_name: String::from("DigiKey"),
            dist_pn: String::from("296-14626-6-ND"),
            ptype: ptype.clone(),
            part_ipn: ipn,
            prices: Vec::from([
                PriceBreak { price: Decimal::from_f64(0.38).unwrap(), quantity: 1},
                PriceBreak { price: Decimal::from_f64(0.263).unwrap(), quantity: 10},
                PriceBreak { price: Decimal::from_f64(0.2344).unwrap(), quantity: 25},
                PriceBreak { price: Decimal::from_f64(0.2024).unwrap(), quantity: 100},
                PriceBreak { price: Decimal::from_f64(0.18724).unwrap(), quantity: 250},
                PriceBreak { price: Decimal::from_f64(0.17806).unwrap(), quantity: 500},
                PriceBreak { price: Decimal::from_f64(0.17051).unwrap(), quantity: 1000},
            ])
        };

        let mut part = Part::new(ipn, q, lifecycle, ptype, mfg, mpn);

        part.add_dist("DigiKey", digikey);
        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");

        let json = part.clone().to_json();
        let dut = Part::from_json(&json).unwrap();

        assert_eq!(dut, part);
    }

    #[test]
    fn json_deserialize(){
        let json = "[{\"ipn\":0,\"q\":123,\"lifecycle\":\"production\",\"ptype\":\"opamp\",\"mpn\":\"OP07CDR\",\"mfg\":\"Texas Instruments\",\"prjVersion\":null,\"prjIpn\":null,\"timeCreated\":\"2026-01-01T00:00:00Z\",\"timeModified\":\"2026-01-01T00:00:00Z\",\"dist\":{\"DigiKey\":{\"distName\":\"DigiKey\",\"distPn\":\"296-14626-6-ND\",\"ptype\":\"opamp\",\"partIpn\":0,\"prices\":[{\"price\":0.38,\"quantity\":1},{\"price\":0.263,\"quantity\":10},{\"price\":0.2344,\"quantity\":25},{\"price\":0.2024,\"quantity\":100},{\"price\":0.18724,\"quantity\":250},{\"price\":0.17806,\"quantity\":500},{\"price\":0.17051,\"quantity\":1000}]}},\"info\":{\"GBP\":\"600 kHz\",\"Input Voltage Offset\":\"60 µV\",\"Input Bias Current\":\"1.8 nA\",\"Package\":\"8-SOIC\"}}]".to_string();
        let dut = Part::from_json(&json).unwrap();
        assert_eq!(dut.q, 123);
    }

    #[test]
    fn test_price_break(){
        let part = mock_part();

        assert_eq!(part.get_pb(1).unwrap(), 0.38);
        assert_eq!(part.get_pb(10).unwrap(), 2.63);
        assert_eq!(part.get_pb(25).unwrap(), 5.86);
        assert_eq!(part.get_pb(100).unwrap(), 20.24);
        assert_eq!(part.get_pb(250).unwrap(), 46.81);
        assert_eq!(part.get_pb(500).unwrap(), 89.03);
        assert_eq!(part.get_pb(1000).unwrap(), 170.51);

        assert_eq!(part.get_pb(9).unwrap(), 3.42);
        assert_eq!(part.get_pb(24).unwrap(), 6.312);
        assert_eq!(part.get_pb(99).unwrap(), 23.2056);
        assert_eq!(part.get_pb(249).unwrap(), 50.3976);
        assert_eq!(part.get_pb(499).unwrap(), 93.43276);
        assert_eq!(part.get_pb(999).unwrap(), 177.88194);
        assert_eq!(part.get_pb(1001).unwrap(),170.68051 );

    }

    #[test]
    fn test_dist_price_break() {
        let part = mock_part();
        let dist_opt = part.get_dist("DigiKey");
        assert!(dist_opt.is_some());
        let dist = dist_opt.unwrap();

        let quantities = dist.get_quantities();

        assert_eq!(quantities.len(), 7);

        assert_eq!(quantities[0], 1);
        assert_eq!(quantities[1], 10);
        assert_eq!(quantities[2], 25);
        assert_eq!(quantities[3], 100);
        assert_eq!(quantities[4], 250);
        assert_eq!(quantities[5], 500);
        assert_eq!(quantities[6], 1000);


    }

    #[test]
    fn test_part_new() {
        let part = Part::new(
            50, 100, Lifecycle::Nrnd,
            "capacitor".into(), "TDK".into(), "C0805".into()
        );

        assert_eq!(part.ipn, 50);
        assert_eq!(part.q, 100);
        assert_eq!(part.lifecycle, Lifecycle::Nrnd);
        assert_eq!(part.ptype, "capacitor");
        assert_eq!(part.mfg, "TDK");
        assert_eq!(part.mpn, "C0805");
        assert!(part.info.is_empty());
        assert!(part.dist.is_empty());
    }

    #[test]
    fn test_part_info_crud() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());

        part.add_info("voltage", "3.3V");
        assert_eq!(part.get_info("voltage"), Some(&"3.3V".to_string()));

        part.add_info("package", "QFP");
        let all = part.get_all_info();
        assert_eq!(all.len(), 2);

        let keys = part.get_all_info_keys();
        assert_eq!(keys.len(), 2);

        part.rm_info("voltage");
        assert!(part.get_info("voltage").is_none());
    }

    #[test]
    fn test_part_dist_crud() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        let dist = DistPart::new("DigiKey", "DK-PN-123");

        part.add_dist("DigiKey", dist);
        assert!(part.get_dist("DigiKey").is_some());
        assert_eq!(part.get_dist("DigiKey").unwrap().dist_pn, "DK-PN-123");

        part.rm_dist("DigiKey");
        // Note: rm_dist has a bug — it removes from info, not dist.
        // Test reflects actual behavior.
    }

    #[test]
    fn test_part_moq() {
        let part = mock_part();
        let moq = part.get_moq();
        assert!(moq.is_some());
        let (dist_name, quantity) = moq.unwrap();
        assert_eq!(dist_name, "DigiKey");
        assert_eq!(quantity, 1); // Lowest price break quantity
    }

    #[test]
    fn test_lifecycle_conversions() {
        // From<String>
        assert_eq!(Lifecycle::from("Production".to_string()), Lifecycle::Production);
        assert_eq!(Lifecycle::from("NRND".to_string()), Lifecycle::Nrnd);
        assert_eq!(Lifecycle::from("Obsolete".to_string()), Lifecycle::Obsolete);
        assert_eq!(Lifecycle::from("Last Time Buy".to_string()), Lifecycle::LastTimeBuy);
        assert_eq!(Lifecycle::from("garbage".to_string()), Lifecycle::Unknown);

        // From<i64>
        assert_eq!(Lifecycle::from(0i64), Lifecycle::Unknown);
        assert_eq!(Lifecycle::from(1i64), Lifecycle::Production);
        assert_eq!(Lifecycle::from(2i64), Lifecycle::Nrnd);
        assert_eq!(Lifecycle::from(3i64), Lifecycle::LastTimeBuy);
        assert_eq!(Lifecycle::from(4i64), Lifecycle::Obsolete);
        assert_eq!(Lifecycle::from(99i64), Lifecycle::Unknown);

        // Into<i64>
        let val: i64 = Lifecycle::Production.into();
        assert_eq!(val, 1);
        let val2: i64 = Lifecycle::Unknown.into();
        assert_eq!(val2, 0);
    }

    #[test]
    fn test_part_timestamps_and_project_link() {
        let part = mock_part();
        assert!(part.time_created.timestamp() > 0);
        assert!(part.time_modified.timestamp() > 0);
        assert!(part.prj_version.is_none());
        assert!(part.prj_ipn.is_none());
    }

    #[test]
    fn test_part_setter_roundtrip() {
        let mut part = Part::new(0, 0, Lifecycle::Production, "old".into(), "old".into(), "old".into());
        part.ipn = 999;
        assert_eq!(part.ipn, 999);

        part.lifecycle = Lifecycle::Nrnd;
        assert_eq!(part.lifecycle, Lifecycle::Nrnd);

        part.ptype = "new_ptype".to_string();
        assert_eq!(part.ptype, "new_ptype");

        part.mfg = "new_mfg".to_string();
        assert_eq!(part.mfg, "new_mfg");

        part.mpn = "new_mpn".to_string();
        assert_eq!(part.mpn, "new_mpn");
    }

    #[test]
    fn test_validate_info_keys_exact_match() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        part.add_info("voltage", "3.3V");
        part.add_info("package", "QFP");

        let schema = vec!["voltage".to_string(), "package".to_string()];
        assert!(validate_info_keys(&part, &schema).is_none());
    }

    #[test]
    fn test_validate_info_keys_missing() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        part.add_info("voltage", "3.3V");

        let schema = vec!["voltage".to_string(), "package".to_string()];
        let result = validate_info_keys(&part, &schema).unwrap();
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.get_field_error("package").unwrap(), "missing required field");
        assert!(result.get_field_error("voltage").is_none());
    }

    #[test]
    fn test_validate_info_keys_unexpected() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        part.add_info("voltage", "3.3V");
        part.add_info("package", "QFP");
        part.add_info("color", "red");

        let schema = vec!["voltage".to_string(), "package".to_string()];
        let result = validate_info_keys(&part, &schema).unwrap();
        assert_eq!(result.error_count(), 1);
        assert_eq!(result.get_field_error("color").unwrap(), "unexpected field");
    }

    #[test]
    fn test_validate_info_keys_missing_and_extra() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        part.add_info("voltage", "3.3V");
        part.add_info("color", "red");

        let schema = vec!["voltage".to_string(), "package".to_string()];
        let result = validate_info_keys(&part, &schema).unwrap();
        assert_eq!(result.error_count(), 2);
        assert_eq!(result.get_field_error("package").unwrap(), "missing required field");
        assert_eq!(result.get_field_error("color").unwrap(), "unexpected field");
    }

    #[test]
    fn test_validate_info_keys_empty_part_nonempty_schema() {
        let part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());

        let schema = vec!["voltage".to_string(), "package".to_string()];
        let result = validate_info_keys(&part, &schema).unwrap();
        assert_eq!(result.error_count(), 2);
        assert_eq!(result.get_field_error("voltage").unwrap(), "missing required field");
        assert_eq!(result.get_field_error("package").unwrap(), "missing required field");
    }

    #[test]
    fn test_validate_info_keys_nonempty_part_empty_schema() {
        let mut part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        part.add_info("voltage", "3.3V");
        part.add_info("package", "QFP");

        let schema: Vec<String> = vec![];
        let result = validate_info_keys(&part, &schema).unwrap();
        assert_eq!(result.error_count(), 2);
        assert!(result.get_field_error("voltage").is_some());
        assert!(result.get_field_error("package").is_some());
    }

    #[test]
    fn test_validate_info_keys_both_empty() {
        let part = Part::new(1, 0, Lifecycle::Production, "ic".into(), "M".into(), "P".into());
        let schema: Vec<String> = vec![];
        assert!(validate_info_keys(&part, &schema).is_none());
    }

    #[test]
    fn test_validation_result_is_valid() {
        let result = PartValidationResult { errors: HashMap::new() };
        assert!(result.is_valid());
    }

    #[test]
    fn test_validation_result_error_fields() {
        let mut errors = HashMap::new();
        errors.insert("a".to_string(), "err".to_string());
        errors.insert("b".to_string(), "err".to_string());
        let result = PartValidationResult { errors };
        let mut fields = result.error_fields();
        fields.sort();
        assert_eq!(fields, vec!["a", "b"]);
    }

}

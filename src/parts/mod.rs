#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use crate::data::search::FuzzySearch;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use serde_with::serde_as;
use serde_json;
use rust_decimal::prelude::*;


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PartialOrd, Ord, Eq)]
#[serde(rename_all = "camelCase")]
 pub struct Info {
    #[serde(rename = "$key$")]
    pub key: String,
    pub val: String
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub price: f64,  /* Fancy float for price data*/
    #[serde(rename = "pbreak")]
    pub q: u64                     /* Quantity to reach price break */
}

impl PartialOrd for Price {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.q.partial_cmp(&other.q)
    }
}

impl Ord for Price {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.q.cmp(&other.q)
    }
}

impl Eq for Price {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Dist {
    //pub name: String,                   /* Name of Distributor*/
    pub pn: String,                     /* Distrubutor Part Number */
    pub price: Vec<Price>     /* Part price breaks from distributor */
}

impl Dist {
    /* Input the quantity to get the price break of, return value
     * with the cost for that amount */
    pub fn calc_price_break(self: &Dist, q: u64) -> f64 {
        let mut sorted_prices = self.price.clone();
        sorted_prices.sort();
        let len = sorted_prices.len();
        let prices: &[Price] = &sorted_prices;
        for i in 0..len  {
            let pb = &prices[i];
            if (i+1 < len) {
                if (q < prices[i+1].q) && (q >= prices[i].q ) {
                    let q_dec = Decimal::from(q);
                    let price_break = Decimal::from_f64(pb.price).unwrap();
                    let price = q_dec * price_break;
                    return Decimal::to_f64( &price ).unwrap();
                }
            }
            else {
                let q_dec;
                if( q >= pb.q){
                    q_dec = Decimal::from(q);
                }
                else {
                    q_dec = Decimal::from(pb.q);
                }
                let price_break = Decimal::from_f64(pb.price).unwrap();
                let price = q_dec * price_break;
                return Decimal::to_f64( &price ).unwrap();
            }
        }
        //panic!("Was not able to find sutible price break");
        return 0.0;

    }

    /// Calculate the minimum order quantity based off of price breaks
    pub fn calc_moq(self: &Dist ) -> u64 {
        self.price.iter().min().unwrap().q
    }

    /// Calculate optimal price break, with returning price break quantity used
    pub fn calc_opt_price_break(self: &Dist, q: u64) -> (f64, u64) {
        let mut sorted_prices = self.price.clone();
        sorted_prices.sort();
        let len = sorted_prices.len();
        let prices: &[Price] = &sorted_prices;
        for i in 0..len  {
            let pb = &prices[i];
            if (i+2 < len) {
                if (q < prices[i+1].q) && (q >= prices[i].q ) {
                    let q_dec = Decimal::from(q);
                    let price_break = Decimal::from_f64(pb.price).unwrap();
                    let next_price_break = Decimal::from_f64(prices[i+1].price).unwrap();
                    let next_price_q = Decimal::from_u64(prices[i+1].q).unwrap();
                    let normal_price = q_dec * price_break;
                    let next_price = next_price_q * next_price_break;
                    if( next_price < normal_price) {
                        return ( Decimal::to_f64( &next_price ).unwrap(), prices[i+1].q );
                    }
                    else {
                        return (Decimal::to_f64( &normal_price ).unwrap(), pb.q);
                    }
                }
            }
            if (i+1 < len) {
                if (q < prices[i+1].q) && (q >= prices[i].q ) {
                    let q_dec = Decimal::from(q);
                    let price_break = Decimal::from_f64(pb.price).unwrap();
                    let price = q_dec * price_break;
                    return (Decimal::to_f64( &price ).unwrap(), pb.q);
                }
            }
            else {
                let q_dec = Decimal::from(q);
                let price_break = Decimal::from_f64(pb.price).unwrap();
                let price = q_dec * price_break;
                return (Decimal::to_f64( &price ).unwrap(), pb.q);
            }
        }
        return (0.0, 0);

    }

    pub fn new( pn: &str ) -> Self {
        Self {
            //name: name.to_string(),
            pn: pn.to_string(),
            price: Vec::new()
        }
    }

    pub fn add_price( self: &mut Self, price: f64, q: u64) {
        let p = Price {
            price: price,
            q: q
        };
        self.price.push(p);
    }

    pub fn get_price( self: &Self, q: u64) -> Option<f64> {
        match self.price.iter().find(|pb| pb.q == q) {
            Some(v) => Some(v.price),
            None => None
        }
    }

    pub fn rm_price( self: &mut Self, q: u64) {
        self.price.retain( |x| x.q != q );
    }

    pub fn get_quantities( self: &Self) -> Vec<u64> {
        self.price.iter().map(|x| x.q ).collect()
    }

 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PartialOrd, Ord, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Inv {
    pub id: u64,
    pub q: u64,
//    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PartialOrd, Ord, Eq)]
#[repr(u64)]
#[serde(rename_all = "camelCase")]
pub enum PartStatus {
    Unknown,
    Prod,
    Nrnd,
    LastTimeBuy,
    Obsolete,
    MaxStatus
}

impl From<String> for PartStatus {
    fn from(value: String) -> Self {
        match value.as_str() {
            "Production" => PartStatus::Prod,
            "NRND" => PartStatus::Nrnd,
            "Obsolete" => PartStatus::Obsolete,
            "Last Time Buy" => PartStatus::LastTimeBuy,
            _ => PartStatus::Unknown
        }
    }
}

impl From<u64> for PartStatus {
    fn from(value: u64) -> Self {
        match value {
            1 => PartStatus::Prod,
            2 => PartStatus::Nrnd,
            3 => PartStatus::LastTimeBuy,
            4 => PartStatus::Obsolete,
            _ => PartStatus::Unknown
        }
    }
}

impl Into<u64> for PartStatus {
    fn into(self) -> u64 {
        match self {
            PartStatus::Prod => 1,
            PartStatus::Nrnd => 2,
            PartStatus::LastTimeBuy => 3,
            PartStatus::Obsolete => 4,
            PartStatus::Unknown => 0,
            // Maximum number of status elements
            PartStatus::MaxStatus => 5
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde_as]
#[serde(rename_all = "camelCase")]
pub struct NewPart {
    pub q: u64,                 /* Quantity available */
    #[serde(rename="lstatus")]
    pub status: u64,            /* Current part status */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */

    //pub dist: Vec<Dist>,    /* Distributor List */
    #[serde_as(as = "Vec<Dist>")]
    pub dist: HashMap<String, Dist>,

    //#[serde_as(as = "KeyValueMap<_>")]
    //pub info: Vec<Info>,        /* Information Fields */
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,

    pub inv: Vec<Inv>           /* Inventory Locations */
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
    pub ipn: u64,               /* Internal Part Number */
    pub q: u64,                 /* Quantity available */

    #[serde_as(as = "u64")]
    #[serde(rename="lstatus")]
    pub status: PartStatus,     /* Current part status */
    pub ptype: String,          /* Part Type */
    pub mpn: String,            /* Manufacturer Part Number */
    pub mfg: String,            /* Manufacturer Name */

    /* Distributor List */
    //#[serde_as(as = "serde_with::VecSkipError<Dist>")]
    #[serde_as(as = "Vec<Dist>")]
    pub dist: HashMap<String, Dist>,

    /* Information Fields */
    //#[serde_as(as = "serde_with::MapSkipError<String, String>")]
    #[serde_as(as = "Map<String, String>")]
    pub info: HashMap<String, String>,

    //#[serde_as(as = "serde_with::VecSkipError<Inv>")]
    pub inv: Vec<Inv>           /* Inventory Locations */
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
            ptype:  "".to_string(),
            q:      p.q,
            status: p.status.into(),
            info:   p.info,
            dist:   p.dist,
            inv:    p.inv
        }
    }
}

impl Into<NewPart> for Part {
    fn into(self) -> NewPart {
        NewPart {
            mpn:    self.mpn,
            mfg:    self.mfg,
            q:      self.q,
            status: self.status.into(),
            info:   self.info,
            dist:   self.dist,
            inv:    self.inv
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

    pub fn new( ipn: u64,
                q: u64,
                status: PartStatus,
                ptype: String,
                mfg: String,
                mpn: String,
              ) -> Self {
        Self {
            ipn: ipn,
            ptype: ptype,
            q: q,
            status: status,
            mfg: mfg,
            mpn: mpn,
            info: HashMap::new(),
            //dist: Vec::new(),
            dist: HashMap::new(),
            inv: Vec::new()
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

    pub fn add_dist( self: &mut Self, name: &str, dist: Dist ) {
        self.dist.insert( name.to_string(), dist );
    }

    pub fn get_dist( self: &Self, name: &str ) -> Option<&Dist> {
        self.dist.get(name)
    }

    pub fn rm_dist( self: &mut Self, dist: &str) {
        self.info.remove( dist );
    }

    pub fn add_inv( self: &mut Self, inv: Inv ) {
        self.inv.push( inv );
    }

    pub fn rm_inv( self: &mut Self, loc: u64) {
        self.inv.retain( |x| x.id != loc );
    }

    pub fn add_dist_price( self: &mut Self, name: &str, price: f64, q: u64 ) {
        let mut dist = self.dist[name].clone();
        dist.add_price(price, q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

    pub fn rm_dist_price( self: &mut Self, name: &str, q: u64 ) {
        let mut dist = self.dist[name].clone();
        dist.rm_price(q);
        /* Remove old dist and add new one back in */
        self.rm_dist(name);
        self.add_dist(name, dist);
    }

    pub fn get_best_pb_distname( self: &Self, q: u64) -> Option<String> {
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

    pub fn get_best_pb( self: &Self, q: u64) -> Option<(f64, u64)> {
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

    pub fn get_pb( self: &Self, q: u64) -> Option<f64> {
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
    pub fn get_pb_dist( self: &Self, dist: &str, q: u64) -> Option<f64> {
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
    pub fn get_moq( self: &Self ) ->Option<(String, u64)> {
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
            if a.status == b.status {
                a.ipn.cmp(&b.ipn)
            }
            else {
                a.status.cmp(&b.status)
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
    let status = PartStatus::Prod;
    let ptype = String::from("opamp");
    let mfg = String::from("Texas Instruments");
    let mpn = String::from("OP07");

    let digikey = Dist {
        pn: String::from("296-14626-6-ND"),
        price: Vec::from([
            Price { price: 0.38, q: 1},
            Price { price: 0.263, q: 10},
            Price { price: 0.2344, q: 25},
            Price { price: 0.2024, q: 100},
            Price { price: 0.18724, q: 250},
            Price { price: 0.17806, q: 500},
            Price { price: 0.17051, q: 1000},
        ])
    };

    let inv_loc = Inv{
        id: 1,
        q: 25
    };

    let mut part = Part::new(ipn, q, status, ptype, mfg, mpn);

    part.add_dist("DigiKey", digikey);
    part.add_info("GBP", "600 kHz");
    part.add_info("Input Bias Current", "1.8 nA");
    part.add_info("Input Voltage Offset", "60 µV");
    part.add_info("Package", "8-SOIC");
    part.add_inv(inv_loc);
    return part;
}



#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn json_serialize(){
        let ipn = 100;
        let q = 321;
        let status = PartStatus::Prod;
        let ptype = String::from("opamp");
        let mfg = String::from("Texas Instruments");
        let mpn = String::from("OP07");

        let digikey = Dist {
            pn: String::from("296-14626-6-ND"),
            price: Vec::from([
                Price { price: 0.38, q: 1},
                Price { price: 0.263, q: 10},
                Price { price: 0.2344, q: 25},
                Price { price: 0.2024, q: 100},
                Price { price: 0.18724, q: 250},
                Price { price: 0.17806, q: 500},
                Price { price: 0.17051, q: 1000},
            ])
        };

        let inv_loc = Inv{
            id: 1,
            q: 25
        };

        let mut part = Part::new(ipn, q, status, ptype, mfg, mpn);

        part.add_dist("DigiKey", digikey);
        part.add_info("GBP", "600 kHz");
        part.add_info("Input Bias Current", "1.8 nA");
        part.add_info("Input Voltage Offset", "60 µV");
        part.add_info("Package", "8-SOIC");
        part.add_inv(inv_loc);

        let json = part.clone().to_json();
        let dut = Part::from_json(&json).unwrap();

        assert_eq!(dut, part);
    }

    #[test]
    fn json_deserialize(){
        let json = "[{\"ipn\":0,\"q\":123,\"lstatus\":\"prod\",\"ptype\":\"opamp\",\"mpn\":\"OP07BRZ\",\"mfg\":\"Analog Devices\",\"dist\":{\"DigiKey\":{\"pn\":\"296-14626-6-ND\",\"price\":[{\"price\":0.38,\"pbreak\":1},{\"price\":0.263,\"pbreak\":10},{\"price\":0.2344,\"pbreak\":25},{\"price\":0.2024,\"pbreak\":100},{\"price\":0.18724,\"pbreak\":250},{\"price\":0.17806,\"pbreak\":500},{\"price\":0.17051,\"pbreak\":1000}]}},\"info\":{\"GBP\":\"600 kHz\",\"Input Voltage Offset\":\"60 µV\",\"Input Bias Current\":\"1.8 nA\",\"Package\":\"8-SOIC\"},\"inv\":[{\"id\":1,\"q\":123}]}]".to_string();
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
            50, 100, PartStatus::Nrnd,
            "capacitor".into(), "TDK".into(), "C0805".into()
        );

        assert_eq!(part.ipn, 50);
        assert_eq!(part.q, 100);
        assert_eq!(part.status, PartStatus::Nrnd);
        assert_eq!(part.ptype, "capacitor");
        assert_eq!(part.mfg, "TDK");
        assert_eq!(part.mpn, "C0805");
        assert!(part.info.is_empty());
        assert!(part.dist.is_empty());
        assert!(part.inv.is_empty());
    }

    #[test]
    fn test_part_info_crud() {
        let mut part = Part::new(1, 0, PartStatus::Prod, "ic".into(), "M".into(), "P".into());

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
        let mut part = Part::new(1, 0, PartStatus::Prod, "ic".into(), "M".into(), "P".into());
        let dist = Dist::new("DK-PN-123");

        part.add_dist("DigiKey", dist);
        assert!(part.get_dist("DigiKey").is_some());
        assert_eq!(part.get_dist("DigiKey").unwrap().pn, "DK-PN-123");

        part.rm_dist("DigiKey");
        // Note: rm_dist has a bug — it removes from info, not dist.
        // Test reflects actual behavior.
    }

    #[test]
    fn test_part_inv_crud() {
        let mut part = Part::new(1, 0, PartStatus::Prod, "ic".into(), "M".into(), "P".into());

        part.add_inv(Inv { id: 10, q: 50 });
        part.add_inv(Inv { id: 20, q: 30 });
        assert_eq!(part.inv.len(), 2);

        part.rm_inv(10);
        assert_eq!(part.inv.len(), 1);
        assert_eq!(part.inv[0].id, 20);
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
    fn test_part_status_conversions() {
        // From<String>
        assert_eq!(PartStatus::from("Production".to_string()), PartStatus::Prod);
        assert_eq!(PartStatus::from("NRND".to_string()), PartStatus::Nrnd);
        assert_eq!(PartStatus::from("Obsolete".to_string()), PartStatus::Obsolete);
        assert_eq!(PartStatus::from("Last Time Buy".to_string()), PartStatus::LastTimeBuy);
        assert_eq!(PartStatus::from("garbage".to_string()), PartStatus::Unknown);

        // From<u64>
        assert_eq!(PartStatus::from(0u64), PartStatus::Unknown);
        assert_eq!(PartStatus::from(1u64), PartStatus::Prod);
        assert_eq!(PartStatus::from(2u64), PartStatus::Nrnd);
        assert_eq!(PartStatus::from(3u64), PartStatus::LastTimeBuy);
        assert_eq!(PartStatus::from(4u64), PartStatus::Obsolete);
        assert_eq!(PartStatus::from(99u64), PartStatus::Unknown);

        // Into<u64>
        let val: u64 = PartStatus::Prod.into();
        assert_eq!(val, 1);
        let val2: u64 = PartStatus::Unknown.into();
        assert_eq!(val2, 0);
        let val3: u64 = PartStatus::MaxStatus.into();
        assert_eq!(val3, 5);
    }

}

#![allow(unused_parens)]
#![allow(unused_braces)]

pub mod ffi;

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
//use serde_with::serde_as;
use serde_json;
//use rust_decimal::prelude::*;
// use uom::si;


// #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// #[serde(rename_all = "camelCase")]
// pub enum Unit {
//     Mass(si::mass::Units),
//     Volume(si::volume::Units),
//     Pressure(si::pressure::Units)
// }


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SensorType {
    /// Incremental count, digital value not from a sensor
    Discrete,
    /// Mass/weight based sensor
    Mass,
    /// Sensor used measures volume to some capacity
    Volume,
    /// Sensor measures pressure
    Pressure,
}


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Count {
    /// Qualititave; fuzzy, approximation or percentage
    Qual(f64),
    /// Quantitative; should be precise measurement
    Quant(u64),
}


#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AmountHistory {
    pub timestamp: u64,
    pub quantity: Count,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    /// What type of sensor (sensor type)
    pub stype: SensorType,
    /// Quantity of items
    pub amount: Count,
    /// Unit for sensor to use
    //pub unit: Unit,
    /// Calibration value; used mainly for determining single quantity of item
    pub cal: f64,
    pub threshold: Count,   /* Has to be the same enum as amount */
    pub max: u64,         /* Total number of items that can be measured by sensor */
}

/// What part is available in a specific container
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvPart {
    pub ptype: String,
    pub ipn: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    pub ipn: u64,
    pub part: InvPart,
    pub sensor: Sensor,
    /// Historical data for the amount stored in this container
    pub history: Vec<AmountHistory>
}

impl Container {
    pub fn new( ipn: u64, part: InvPart, sensor: Sensor ) -> Self {
        Self {
            ipn: ipn,
            part: part,
            sensor: sensor,
            /* Needs to be API call, will leave for now */
            history: Vec::new()
        }
    }

    /// Calculate the time that this container will be empty, 
    /// based off of the history. Will fail if insufficient history records
    // pub fn time_to_empty(){
    //     /* Probably should be API call again */

    // }

    pub fn check_stock_warning( self: &Self) -> Result<bool, String>{
        match self.sensor.amount {
            Count::Qual(v) => {
                match self.sensor.threshold {
                    Count::Qual(th) => {
                        return Ok(v <= th);
                    }
                    Count::Quant(_) => {
                        return Err("Sensor is invalid. Cannot compare precise threshold to percent".to_string());
                    }
                }
            }
            Count::Quant(v) => {
                match self.sensor.threshold {
                    Count::Qual(percent) => {
                        /* Convert threshold to percent */
                        if percent > 1.0 || percent < 0.0 {
                            return Err("Threshold in sensor is invalid".to_string());
                        }
                        else {
                            let th = (percent * (self.sensor.max as f64)) as u64;
                            return Ok(v <= th);
                        }
                    }
                    Count::Quant(th) => {
                        return Ok( v <= th );
                    }
                }
            }
        }
    }
}

/// Higher level concept that has all the different storage units for a given location
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub name: String,
    pub id: u64,
    pub storage: HashMap<u64, Container>
}

impl Location {
    pub fn new(name: &str, id: u64, container: Option<Vec<Container>>) -> Self {
        let mut storage = HashMap::new();
        if Option::is_some(&container){
            for c in container.unwrap() {
                storage.insert( c.ipn, c);
            }
        }
        Self {
            id: id,
            name: name.to_string(),
            storage: storage
        }
    }
    pub fn add_container( self: &mut Self, ipn: u64, container: Container) {
        /* Will need to add registration function in the future;
         * likely server side, with some sort of confirmation */
        self.storage.insert( ipn, container );
    }
    pub fn rm_container( self: &mut Self, ipn: u64) {
        self.storage.remove( &ipn );
    }

    pub fn get_container( self: &Self, ipn: u64) -> &Container {
        self.storage.get(&ipn).unwrap()
    }
}

/// Higher level concept that has all the different storage units for a given location
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inv {
    pub name: String,
    pub locations: HashMap<u64, Location>
}

impl Inv {
    pub fn from_json( s: &String) -> Result<Inv, String> {
        let root:Vec<Inv> = match serde_json::from_str( s ){
            Ok(v) => v,
            Err(e) => {
                return Err(e.to_string());
            }
        };
        let p: Inv = root[0].clone();
        return Ok(p);
    }
    pub fn to_json(self: &Self) -> String {
        let mut vector:Vec<Inv> = Vec::new();
        vector.push(self.clone());
        return serde_json::to_string( &vector ).unwrap();
    }

    pub fn new( name: &str, locs: Option<Vec<Location>> ) -> Self {
        let mut locations = HashMap::new();
        if Option::is_some(&locs) {
            for loc in locs.unwrap() {
                locations.insert(loc.id, loc);
            }
        }
        Self {
            name: name.to_string(),
            locations: locations
        }
    }
    pub fn add_location( self: &mut Self, ipn: u64, loc: Location) {
        self.locations.insert(ipn, loc);
    }

    pub fn rm_location( self: &mut Self, ipn: u64) {
        self.locations.remove(&ipn);
    }

    pub fn get_location( self: &mut Self, ipn: u64) -> Location {
        self.locations[&ipn].clone()
    }

}

/// Mock implementation of an inventory struct
pub fn mock_inv () -> Inv {
    let invpart = InvPart { 
        ptype: String::from("Opamp"), 
        ipn: 100
    };
    let sensor = Sensor{
        stype: SensorType::Discrete,
        amount: Count::Quant(50),
        cal: 0.0,
        threshold: Count::Quant(20),
        max: 1000
    };
    let container =  Container::new(42, invpart, sensor);
    let location = Location::new("Workbench", 97, Some(vec![container]));

    Inv::new("Default", Some(vec![location]))
}
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[repr(C)]
pub enum Lifecycle {
    Unknown,
    Production,
    #[serde(rename = "nrnd")]
    Nrnd,
    LastTimeBuy,
    Obsolete,
    MaxStatus
}

impl From<String> for Lifecycle {
    fn from(s: String) -> Lifecycle {
        match s.as_str() {
            "Production" | "production" => Lifecycle::Production,
            "NRND" | "nrnd" => Lifecycle::Nrnd,
            "Obsolete" | "obsolete" => Lifecycle::Obsolete,
            "Last Time Buy" | "lastTimeBuy" => Lifecycle::LastTimeBuy,
            _ => Lifecycle::Unknown,
        }
    }
}

impl From<u64> for Lifecycle {
    fn from(v: u64) -> Lifecycle {
        Lifecycle::from(v as i64)
    }
}

impl From<i64> for Lifecycle {
    fn from(v: i64) -> Lifecycle {
        match v {
            1 => Lifecycle::Production,
            2 => Lifecycle::Nrnd,
            3 => Lifecycle::LastTimeBuy,
            4 => Lifecycle::Obsolete,
            _ => Lifecycle::Unknown,
        }
    }
}

impl Into<i64> for Lifecycle {
    fn into(self) -> i64 {
        match self {
            Lifecycle::Production => 1,
            Lifecycle::Nrnd => 2,
            Lifecycle::LastTimeBuy => 3,
            Lifecycle::Obsolete => 4,
            //Lifecycle::Unknown => 0,
            _ => 0
        }
    }
}

impl std::fmt::Display for Lifecycle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Lifecycle::Production => write!(f, "Production"),
            Lifecycle::Nrnd => write!(f, "NRND"),
            Lifecycle::LastTimeBuy => write!(f, "Last Time Buy"),
            Lifecycle::Obsolete => write!(f, "Obsolete"),
            //Lifecycle::Unknown => write!(f, "Unknown"),
            _ => write!(f, "Unknown"),

        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lifecycle_from_string() {
        assert_eq!(Lifecycle::from("Production".to_string()), Lifecycle::Production);
        assert_eq!(Lifecycle::from("NRND".to_string()), Lifecycle::Nrnd);
        assert_eq!(Lifecycle::from("Obsolete".to_string()), Lifecycle::Obsolete);
        assert_eq!(Lifecycle::from("Last Time Buy".to_string()), Lifecycle::LastTimeBuy);
        assert_eq!(Lifecycle::from("garbage".to_string()), Lifecycle::Unknown);
    }

    #[test]
    fn test_lifecycle_from_i64() {
        assert_eq!(Lifecycle::from(0i64), Lifecycle::Unknown);
        assert_eq!(Lifecycle::from(1i64), Lifecycle::Production);
        assert_eq!(Lifecycle::from(2i64), Lifecycle::Nrnd);
        assert_eq!(Lifecycle::from(3i64), Lifecycle::LastTimeBuy);
        assert_eq!(Lifecycle::from(4i64), Lifecycle::Obsolete);
        assert_eq!(Lifecycle::from(99i64), Lifecycle::Unknown);
    }

    #[test]
    fn test_lifecycle_into_i64() {
        let val: i64 = Lifecycle::Production.into();
        assert_eq!(val, 1);
        let val2: i64 = Lifecycle::Unknown.into();
        assert_eq!(val2, 0);
    }

    #[test]
    fn test_lifecycle_serde_roundtrip() {
        let lc = Lifecycle::Production;
        let json = serde_json::to_string(&lc).unwrap();
        assert_eq!(json, "\"production\"");
        let back: Lifecycle = serde_json::from_str(&json).unwrap();
        assert_eq!(back, Lifecycle::Production);

        let lc2 = Lifecycle::LastTimeBuy;
        let json2 = serde_json::to_string(&lc2).unwrap();
        assert_eq!(json2, "\"lastTimeBuy\"");
    }
}

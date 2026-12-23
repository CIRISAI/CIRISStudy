//! A stand-in, so that the copy of CIRISPersist's `schema/study.rs` under `../persist/` compiles here unchanged.
//!
//! That file names one type from CIRISVerify, `ciris_verify_core::cde::Value`, and only its `check_row` reads it.
//! The gate never calls `check_row`. It calls `check_record`, which takes bytes. So the type here has the shape that
//! file asks for and nothing more. It was written for this gate and is not CIRISVerify's code: CIRISVerify was not
//! copied from.

pub mod cde {
    /// The kinds of value `check_row` asks about.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Value {
        Uint(u64),
        Nint(u64),
        Text(String),
        Bytes(Vec<u8>),
        Array(Vec<Value>),
        Map(Vec<(Value, Value)>),
    }

    impl Value {
        pub fn get_text(&self, k: &str) -> Option<&Value> {
            match self {
                Value::Map(m) => m.iter().find(|(x, _)| x.as_text() == Some(k)).map(|(_, v)| v),
                _ => None,
            }
        }

        pub fn as_text(&self) -> Option<&str> {
            match self {
                Value::Text(s) => Some(s),
                _ => None,
            }
        }

        pub fn as_map(&self) -> Option<&[(Value, Value)]> {
            match self {
                Value::Map(m) => Some(m),
                _ => None,
            }
        }

        pub fn as_array(&self) -> Option<&[Value]> {
            match self {
                Value::Array(a) => Some(a),
                _ => None,
            }
        }

        pub fn as_bytes(&self) -> Option<&[u8]> {
            match self {
                Value::Bytes(b) => Some(b),
                _ => None,
            }
        }

        pub fn as_i64(&self) -> Option<i64> {
            match self {
                Value::Uint(u) => i64::try_from(*u).ok(),
                Value::Nint(n) => i64::try_from(*n).ok().map(|n| -1 - n),
                _ => None,
            }
        }
    }
}

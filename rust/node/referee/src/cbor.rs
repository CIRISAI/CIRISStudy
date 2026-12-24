//! CBOR, as far as a row's payload needs it.
//!
//! `design/briefs/NODE.md`, 4.2: one map in a deterministic encoding. Every length is definite, every head is the
//! shortest, and a map's entries are in the bytewise order of their encoded names. Six forms are written and no other:
//! an unsigned integer, a negative integer, a byte string, a text, an array and a map. The test file holds this to the
//! examples of RFC 8949, appendix A.
//!
//! A seventh value is not a form: [`Value::Raw`] is one item a script gives already encoded, for an entry of
//! `evidence_refs` of a form the six do not write (`rust/node/pins-words/PINS_SHAPE.md`). Its bytes are put where the
//! item stands and are not read: nothing here decodes CBOR.

/// One value of the six forms a payload uses, or one item given as its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// An integer from 0 to 2^64 - 1.
    Uint(u64),
    /// The integer -1 - n: `Nint(15)` is -16.
    Nint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Value>),
    /// The entries in any order: they are put in order when the map is written.
    Map(Vec<(Value, Value)>),
    /// One item as its encoding, written as it is. Whether the bytes are one well-formed item is not asked.
    Raw(Vec<u8>),
}

impl Value {
    pub fn text(t: &str) -> Value {
        Value::Text(t.to_string())
    }

    /// An integer, below zero or not.
    pub fn int(n: i64) -> Value {
        if n >= 0 {
            Value::Uint(n.unsigned_abs())
        } else {
            Value::Nint(n.unsigned_abs() - 1)
        }
    }

    /// A map whose names are texts.
    pub fn map<const N: usize>(entries: [(&str, Value); N]) -> Value {
        Value::Map(entries.into_iter().map(|(name, v)| (Value::text(name), v)).collect())
    }

    /// The entry of a map under a name that is a text. None for anything that is no map.
    pub fn get(&self, name: &str) -> Option<&Value> {
        match self {
            Value::Map(entries) => {
                entries.iter().find(|(k, _)| matches!(k, Value::Text(t) if t == name)).map(|(_, v)| v)
            }
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }

    /// The number, where the value is an integer of either sign.
    pub fn as_int(&self) -> Option<i128> {
        match self {
            Value::Uint(n) => Some(i128::from(*n)),
            Value::Nint(n) => Some(-1 - i128::from(*n)),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Value::Bytes(b) => Some(b),
            _ => None,
        }
    }
}

/// The head of a value: its major type and its number, in the fewest bytes.
fn head(major: u8, n: u64, out: &mut Vec<u8>) {
    let m = major << 5;
    if n < 24 {
        out.push(m | n as u8);
    } else if let Ok(n) = u8::try_from(n) {
        out.push(m | 24);
        out.push(n);
    } else if let Ok(n) = u16::try_from(n) {
        out.push(m | 25);
        out.extend_from_slice(&n.to_be_bytes());
    } else if let Ok(n) = u32::try_from(n) {
        out.push(m | 26);
        out.extend_from_slice(&n.to_be_bytes());
    } else {
        out.push(m | 27);
        out.extend_from_slice(&n.to_be_bytes());
    }
}

fn put(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Uint(n) => head(0, *n, out),
        Value::Nint(n) => head(1, *n, out),
        Value::Bytes(b) => {
            head(2, b.len() as u64, out);
            out.extend_from_slice(b);
        }
        Value::Text(t) => {
            head(3, t.len() as u64, out);
            out.extend_from_slice(t.as_bytes());
        }
        Value::Array(items) => {
            head(4, items.len() as u64, out);
            for x in items {
                put(x, out);
            }
        }
        Value::Map(entries) => {
            let mut written: Vec<(Vec<u8>, Vec<u8>)> = entries.iter().map(|(k, x)| (encode(k), encode(x))).collect();
            written.sort();
            head(5, written.len() as u64, out);
            for (k, x) in written {
                out.extend_from_slice(&k);
                out.extend_from_slice(&x);
            }
        }
        Value::Raw(bytes) => out.extend_from_slice(bytes),
    }
}

/// The bytes of a value.
pub fn encode(v: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    put(v, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_of_either_sign() {
        assert_eq!(Value::int(0), Value::Uint(0));
        assert_eq!(Value::int(-1), Value::Nint(0));
        assert_eq!(Value::int(-16), Value::Nint(15));
        assert_eq!(Value::int(i64::MIN), Value::Nint(i64::MAX as u64));
        assert_eq!(Value::int(-1_000_000).as_int(), Some(-1_000_000));
        assert_eq!(Value::Nint(u64::MAX).as_int(), Some(-18_446_744_073_709_551_616));
    }

    #[test]
    fn a_map_is_written_in_the_order_of_its_encoded_names() {
        let v = Value::map([("score", Value::int(1)), ("refs", Value::int(2)), ("spec", Value::int(3))]);
        assert_eq!(
            encode(&v),
            [
                0xa3, 0x64, b'r', b'e', b'f', b's', 2, 0x64, b's', b'p', b'e', b'c', 3, 0x65, b's', b'c', b'o', b'r',
                b'e', 1
            ]
        );
        assert_eq!(v.get("refs"), Some(&Value::Uint(2)));
        assert_eq!(v.get("other"), None);
    }

    #[test]
    fn an_item_given_as_bytes_is_written_as_it_is() {
        // a text, the simple value null, and a head that is not the shortest: none is read or changed
        for given in [vec![0x61, b'a'], vec![0xf6], vec![0x18, 0x01]] {
            assert_eq!(encode(&Value::Raw(given.clone())), given);
            let within = Value::Array(vec![Value::Uint(1), Value::Raw(given.clone())]);
            assert_eq!(encode(&within), [vec![0x82, 0x01], given].concat());
        }
        let raw = Value::Raw(vec![0x61, b'a']);
        assert!(raw.as_text().is_none() && raw.as_array().is_none() && raw.as_bytes().is_none());
        assert!(raw.as_int().is_none() && raw.get("a").is_none());
    }
}

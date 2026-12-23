//! A CBOR reader of the gate's own, for N5: it shares no code with the module, the referee or CIRISVerify.
//!
//! It reads what 4.2 of the brief allows and refuses the rest: every length definite, every head the shortest, and
//! nothing after the value.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cbor {
    Uint(u64),
    /// The integer -1 - n.
    Nint(u64),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Cbor>),
    /// The entries in the order written, each with the bytes its name was written as.
    Map(Vec<(Vec<u8>, Cbor, Cbor)>),
    Tag(u64, Box<Cbor>),
    Simple(u8),
}

impl Cbor {
    pub fn text(&self) -> Option<&str> {
        match self {
            Cbor::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn array(&self) -> Option<&[Cbor]> {
        match self {
            Cbor::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn map(&self) -> Option<&[(Vec<u8>, Cbor, Cbor)]> {
        match self {
            Cbor::Map(entries) => Some(entries),
            _ => None,
        }
    }

    /// The entry of a map whose name is this text.
    pub fn get(&self, name: &str) -> Option<&Cbor> {
        self.map()?.iter().find(|(_, k, _)| k.text() == Some(name)).map(|(_, _, v)| v)
    }

    /// The entry of a map whose name is this unsigned integer.
    pub fn at(&self, label: u64) -> Option<&Cbor> {
        self.map()?.iter().find(|(_, k, _)| *k == Cbor::Uint(label)).map(|(_, _, v)| v)
    }

    /// The names of a map's entries, where each is a text.
    pub fn names(&self) -> Option<Vec<&str>> {
        self.map()?.iter().map(|(_, k, _)| k.text()).collect()
    }

    /// Whether a map's entries are in the bytewise order of their encoded names, with no name twice.
    pub fn in_order(&self) -> bool {
        self.map().is_some_and(|entries| entries.windows(2).all(|w| w[0].0 < w[1].0))
    }
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let end = self.i.checked_add(n)?;
        let got = self.b.get(self.i..end)?;
        self.i = end;
        Some(got)
    }

    /// A head: its major type and its argument, the shortest form only.
    fn head(&mut self) -> Option<(u8, u64)> {
        let first = *self.take(1)?.first()?;
        let (major, info) = (first >> 5, first & 0x1f);
        let arg = match info {
            0..=23 => u64::from(info),
            24 => {
                let n = u64::from(self.take(1)?[0]);
                (n >= 24).then_some(n)?
            }
            25 => {
                let n = u64::from(u16::from_be_bytes(self.take(2)?.try_into().ok()?));
                (n > 0xff).then_some(n)?
            }
            26 => {
                let n = u64::from(u32::from_be_bytes(self.take(4)?.try_into().ok()?));
                (n > 0xffff).then_some(n)?
            }
            27 => {
                let n = u64::from_be_bytes(self.take(8)?.try_into().ok()?);
                (n > 0xffff_ffff).then_some(n)?
            }
            _ => return None,
        };
        Some((major, arg))
    }

    fn value(&mut self, depth: usize) -> Option<Cbor> {
        if depth > 64 {
            return None;
        }
        let (major, arg) = self.head()?;
        let len = usize::try_from(arg).ok()?;
        Some(match major {
            0 => Cbor::Uint(arg),
            1 => Cbor::Nint(arg),
            2 => Cbor::Bytes(self.take(len)?.to_vec()),
            3 => Cbor::Text(String::from_utf8(self.take(len)?.to_vec()).ok()?),
            4 => {
                let mut items = Vec::new();
                for _ in 0..len {
                    items.push(self.value(depth + 1)?);
                }
                Cbor::Array(items)
            }
            5 => {
                let mut entries = Vec::new();
                for _ in 0..len {
                    let from = self.i;
                    let name = self.value(depth + 1)?;
                    let written = self.b[from..self.i].to_vec();
                    entries.push((written, name, self.value(depth + 1)?));
                }
                Cbor::Map(entries)
            }
            6 => Cbor::Tag(arg, Box::new(self.value(depth + 1)?)),
            // Simple values below 24 only: false, true, null. No float is read.
            _ => Cbor::Simple(u8::try_from(arg).ok().filter(|n| *n < 24)?),
        })
    }
}

/// The one value the bytes hold, or none where they are not one value in the forms above.
pub fn read(bytes: &[u8]) -> Option<Cbor> {
    let mut reader = Reader { b: bytes, i: 0 };
    let value = reader.value(0)?;
    (reader.i == bytes.len()).then_some(value)
}

/// The payload of a signed statement: the third of the four parts of a COSE_Sign1, tagged or not.
pub fn payload_of(statement: &[u8]) -> Option<Vec<u8>> {
    let whole = match read(statement)? {
        Cbor::Tag(18, inner) => *inner,
        other => other,
    };
    match whole.array()? {
        [_, _, Cbor::Bytes(payload), _] => Some(payload.clone()),
        _ => None,
    }
}

/// The `sub` of a signed statement. The first of the four parts of a COSE_Sign1 is its protected header, a map
/// written as bytes. Under the label 15 that map holds the statement's claims, and claim 2 is the subject.
pub fn sub_of(statement: &[u8]) -> Option<String> {
    let whole = match read(statement)? {
        Cbor::Tag(18, inner) => *inner,
        other => other,
    };
    match whole.array()? {
        [Cbor::Bytes(protected), _, _, _] => read(protected)?.at(15)?.at(2)?.text().map(str::to_owned),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortest_heads_only() {
        assert_eq!(read(&[0x18, 0x18]), Some(Cbor::Uint(24)));
        assert_eq!(read(&[0x18, 0x17]), None);
        assert_eq!(read(&[0x19, 0x00, 0xff]), None);
        assert_eq!(read(&[0x5f, 0xff]), None);
        assert_eq!(read(&[0x00, 0x00]), None);
        assert_eq!(read(&[0x2f]), Some(Cbor::Nint(15)));
    }

    #[test]
    fn the_sub_of_a_statement() {
        // [h'a10fa1026161', {}, h'', h'']: a protected header whose claims have 2 => "a".
        let statement = [0x84, 0x46, 0xa1, 0x0f, 0xa1, 0x02, 0x61, b'a', 0xa0, 0x40, 0x40];
        assert_eq!(sub_of(&statement), Some("a".to_owned()));
        // The same with no claim 2, and with a subject that is no text.
        assert_eq!(sub_of(&[0x84, 0x46, 0xa1, 0x0f, 0xa1, 0x01, 0x61, b'a', 0xa0, 0x40, 0x40]), None);
        assert_eq!(sub_of(&[0x84, 0x45, 0xa1, 0x0f, 0xa1, 0x02, 0x01, 0xa0, 0x40, 0x40]), None);
    }

    #[test]
    fn a_map_in_order() {
        let map = read(&[0xa2, 0x61, b'b', 0x01, 0x62, b'a', b'a', 0x02]).unwrap();
        assert!(map.in_order());
        assert_eq!(map.names(), Some(vec!["b", "aa"]));
        assert!(!read(&[0xa2, 0x62, b'a', b'a', 0x02, 0x61, b'b', 0x01]).unwrap().in_order());
    }
}

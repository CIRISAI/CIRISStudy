//! The writer: `design/briefs/NODE.md`, 4.1.
//!
//! The module reads JSON with the reader of `ciris-study`, and writes it by one rule and no other: no space and no
//! line break; an object's members in the bytewise order of their names; a text as its own bytes, with `"`, `\` and
//! the bytes below 0x20 escaped; integers in decimal; `null`, `true` and `false`.

use std::collections::BTreeMap;

/// A value this module writes. No other number than an integer is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i128),
    Text(String),
    List(Vec<Json>),
    /// The members, kept in the bytewise order of their names.
    Obj(BTreeMap<String, Json>),
}

impl Json {
    /// A text.
    pub fn text(s: impl Into<String>) -> Json {
        Json::Text(s.into())
    }

    /// A count.
    pub fn count(n: usize) -> Json {
        Json::Int(n as i128)
    }

    /// A text, or null where there is none.
    pub fn text_or_null(s: Option<&str>) -> Json {
        s.map_or(Json::Null, Json::text)
    }

    /// A list of texts.
    pub fn texts<S: AsRef<str>>(items: &[S]) -> Json {
        Json::List(items.iter().map(|s| Json::text(s.as_ref())).collect())
    }

    /// An object with these members.
    pub fn obj<const N: usize>(members: [(&str, Json); N]) -> Json {
        Json::Obj(members.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }
}

fn put(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Int(n) => out.push_str(&n.to_string()),
        Json::Text(s) => put_text(s, out),
        Json::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                put(item, out);
            }
            out.push(']');
        }
        Json::Obj(members) => {
            out.push('{');
            for (i, (name, value)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                put_text(name, out);
                out.push(':');
                put(value, out);
            }
            out.push('}');
        }
    }
}

fn put_text(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u00{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// One value, with no line feed: a route's body.
pub fn write(v: &Json) -> String {
    let mut out = String::new();
    put(v, &mut out);
    out
}

/// One value and a line feed: a file, or a line of a `.jsonl` file.
pub fn line(v: &Json) -> String {
    let mut out = write(v);
    out.push('\n');
    out
}

/// Bytes as hex digits in lower case: a row's id, a digest.
pub fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(b"0123456789abcdef"[usize::from(b >> 4)]));
        out.push(char::from(b"0123456789abcdef"[usize::from(b & 15)]));
    }
    out
}

/// The 32 bytes that 64 hex digits in lower case name, or none where the text is anything else.
pub fn unhex32(s: &str) -> Option<[u8; 32]> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    for (i, pair) in b.chunks(2).enumerate() {
        out[i] = digit(pair[0])? << 4 | digit(pair[1])?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rule() {
        let v = Json::obj([
            ("b", Json::List(vec![Json::Int(-1), Json::Null, Json::Bool(true), Json::Bool(false)])),
            ("a", Json::text("q\"\\\n\u{1f}é\u{7f}")),
            ("B", Json::Int(0)),
        ]);
        assert_eq!(write(&v), "{\"B\":0,\"a\":\"q\\\"\\\\\\u000a\\u001fé\u{7f}\",\"b\":[-1,null,true,false]}");
        assert_eq!(line(&Json::List(vec![])), "[]\n");
    }

    #[test]
    fn hex_both_ways() {
        let d: [u8; 32] = core::array::from_fn(|i| (i * 9) as u8);
        assert_eq!(unhex32(&hex(&d)), Some(d));
        assert_eq!(unhex32(&hex(&d).to_uppercase()), None);
        assert_eq!(unhex32(&hex(&d)[1..]), None);
        assert_eq!(unhex32(&format!("{}g", &hex(&d)[1..])), None);
    }
}

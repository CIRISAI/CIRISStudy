//! Writing JSON by the one rule of `design/briefs/NODE.md`, 4.1.
//!
//! - a value has no space and no line break in it;
//! - an object's members are in the bytewise order of their names;
//! - a text is its UTF-8 bytes between two `"`, with `"` written `\"`, `\` written `\\`, and a byte below 0x20 written
//!   `\u00` and its two hex digits in lower case;
//! - an integer is in decimal, with `-` before it where it is below zero. No other number is written;
//! - `null`, `true` and `false`.
//!
//! Reading is done with the reader of `ciris-study`, which takes no name twice.

use ciris_study::json::{read, Value};

/// One value that can be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i128),
    Text(String),
    List(Vec<Json>),
    /// The members in any order: they are put in order when the object is written.
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn text(t: &str) -> Json {
        Json::Text(t.to_string())
    }

    /// A text, or null where there is none.
    pub fn text_or_null(t: Option<&str>) -> Json {
        t.map_or(Json::Null, Json::text)
    }

    pub fn count(n: usize) -> Json {
        Json::Int(n as i128)
    }

    pub fn texts<S: AsRef<str>>(items: &[S]) -> Json {
        Json::List(items.iter().map(|t| Json::text(t.as_ref())).collect())
    }

    pub fn obj<const N: usize>(members: [(&str, Json); N]) -> Json {
        Json::Obj(members.into_iter().map(|(name, v)| (name.to_string(), v)).collect())
    }
}

fn put_text(t: &str, s: &mut String) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            c if u32::from(c) < 0x20 => s.push_str(&format!("\\u00{:02x}", u32::from(c))),
            c => s.push(c),
        }
    }
    s.push('"');
}

fn put(v: &Json, s: &mut String) {
    match v {
        Json::Null => s.push_str("null"),
        Json::Bool(true) => s.push_str("true"),
        Json::Bool(false) => s.push_str("false"),
        Json::Int(n) => s.push_str(&n.to_string()),
        Json::Text(t) => put_text(t, s),
        Json::List(items) => {
            s.push('[');
            for (n, x) in items.iter().enumerate() {
                if n > 0 {
                    s.push(',');
                }
                put(x, s);
            }
            s.push(']');
        }
        Json::Obj(members) => {
            let mut sorted: Vec<&(String, Json)> = members.iter().collect();
            sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
            s.push('{');
            for (n, (name, x)) in sorted.into_iter().enumerate() {
                if n > 0 {
                    s.push(',');
                }
                put_text(name, s);
                s.push(':');
                put(x, s);
            }
            s.push('}');
        }
    }
}

/// A value, as a route's body has it: no line feed.
pub fn write(v: &Json) -> String {
    let mut s = String::new();
    put(v, &mut s);
    s
}

/// A value and a line feed: a file, or one line of a `.jsonl` file.
pub fn line(v: &Json) -> String {
    let mut s = write(v);
    s.push('\n');
    s
}

/// Where a line of a `.jsonl` file ends for `ciris-study`: where Python's `str.splitlines` ends one.
fn ends_a_line(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// The lines of a `.jsonl` text, each one value, read as `ciris-study` reads a store's. None where one is unreadable.
pub fn read_lines(text: &str) -> Option<Vec<Value>> {
    text.split(ends_a_line).filter(|piece| !piece.is_empty()).map(|piece| read(piece.as_bytes())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_as_a_store_reads_them() {
        let lines = read_lines("{\"a\":1}\n\n[2]\r\n").expect("two lines");
        assert_eq!(lines.len(), 2);
        assert!(lines[0].is_obj() && lines[1].as_list().is_some());
        assert!(read_lines("{\"a\":1}\n{").is_none());
        assert_eq!(read_lines("").map(|lines| lines.len()), Some(0));
    }

    #[test]
    fn the_rule() {
        let v = Json::obj([
            ("b", Json::Int(-1_000_000)),
            ("a", Json::List(vec![Json::Null, Json::Bool(true), Json::Bool(false)])),
            ("B", Json::text("a\"b\\c\n\u{1f}\u{7f}é")),
        ]);
        assert_eq!(write(&v), "{\"B\":\"a\\\"b\\\\c\\u000a\\u001f\u{7f}é\",\"a\":[null,true,false],\"b\":-1000000}");
        assert_eq!(line(&Json::Obj(vec![])), "{}\n");
        assert_eq!(write(&Json::Int(18_446_744_073_709_551_615)), "18446744073709551615");
    }

    #[test]
    fn what_is_written_is_read_back() {
        let text = "a\"b\\c\n\t\u{0}é\u{2028}";
        let back = read(write(&Json::text(text)).as_bytes());
        assert_eq!(back.as_ref().and_then(|v| v.as_str()), Some(text));
    }
}

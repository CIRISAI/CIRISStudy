//! Reading a file as one JSON value, and writing a line of a store's row files.
//!
//! `design/briefs/ROWS.md`, 4.2 and 4.9. The reader does what Python's `json.loads` does with
//! `object_pairs_hook=once`, but for two things the brief names: half of a surrogate pair, and nesting
//! past [`MAX_OPEN`], make a file unreadable here.

use std::cmp::Ordering;
use std::collections::HashSet;

/// The most lists and objects that may be open at once.
pub const MAX_OPEN: usize = 512;
/// The most digits an integer may have, its sign not counted. Python's own limit.
pub const MAX_INT_DIGITS: usize = 4300;

/// An integer of any size, kept as its sign and its digits. `-0` is zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Int {
    neg: bool,
    digits: String,
}

impl Int {
    /// From digits with no leading zero, as JSON writes an integer.
    fn new(neg: bool, digits: &str) -> Int {
        let zero = digits == "0";
        Int { neg: neg && !zero, digits: digits.to_string() }
    }

    pub fn from_u64(n: u64) -> Int {
        Int { neg: false, digits: n.to_string() }
    }

    pub fn is_zero(&self) -> bool {
        self.digits == "0"
    }

    /// The value where it fits, for a schema's own small numbers.
    pub fn as_usize(&self) -> Option<usize> {
        if self.neg {
            return None;
        }
        self.digits.parse().ok()
    }

    /// As JSON writes it.
    pub fn text(&self) -> String {
        if self.neg {
            format!("-{}", self.digits)
        } else {
            self.digits.clone()
        }
    }
}

/// Compared by value.
impl Ord for Int {
    fn cmp(&self, other: &Int) -> Ordering {
        match (self.neg, other.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => magnitude(&self.digits, &other.digits),
            (true, true) => magnitude(&other.digits, &self.digits),
        }
    }
}

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Int) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn magnitude(a: &str, b: &str) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// One JSON value. An object keeps its members in the order they were written, and no name twice.
#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(Int),
    /// A number written with a fraction or an exponent, or one of `NaN`, `Infinity`, `-Infinity`. No
    /// place in the format takes one, so its value is not kept.
    Num,
    Str(String),
    List(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

impl Value {
    /// A member of an object, by name. None for anything that is no object.
    pub fn get(&self, name: &str) -> Option<&Value> {
        match self {
            Value::Obj(members) => members.iter().find(|(k, _)| k == name).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<&Int> {
        match self {
            Value::Int(n) => Some(n),
            _ => None,
        }
    }

    pub fn is_obj(&self) -> bool {
        matches!(self, Value::Obj(_))
    }

    /// The text of a member that is a string.
    pub fn str_of(&self, name: &str) -> Option<&str> {
        self.get(name).and_then(Value::as_str)
    }
}

/// The value a file's bytes hold. None where the file is unreadable.
pub fn read(bytes: &[u8]) -> Option<Value> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut p = Parser { b: text.as_bytes(), i: 0, open: 0 };
    p.space();
    let v = p.value()?;
    p.space();
    if p.i == p.b.len() {
        Some(v)
    } else {
        None
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    open: usize,
}

impl Parser<'_> {
    fn space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.b.get(self.i) {
            self.i += 1;
        }
    }

    fn word(&mut self, word: &str, v: Value) -> Option<Value> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Some(v)
        } else {
            None
        }
    }

    fn value(&mut self) -> Option<Value> {
        match *self.b.get(self.i)? {
            b'{' => self.object(),
            b'[' => self.list(),
            b'"' => self.string().map(Value::Str),
            b'n' => self.word("null", Value::Null),
            b't' => self.word("true", Value::Bool(true)),
            b'f' => self.word("false", Value::Bool(false)),
            b'N' => self.word("NaN", Value::Num),
            b'I' => self.word("Infinity", Value::Num),
            b'-' if self.b[self.i..].starts_with(b"-Infinity") => self.word("-Infinity", Value::Num),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.i;
        while let Some(b'0'..=b'9') = self.b.get(self.i) {
            self.i += 1;
        }
        self.i - start
    }

    fn number(&mut self) -> Option<Value> {
        let neg = self.b[self.i] == b'-';
        if neg {
            self.i += 1;
        }
        let start = self.i;
        match self.b.get(self.i)? {
            b'0' => self.i += 1,
            b'1'..=b'9' => {
                self.digits();
            }
            _ => return None,
        }
        let whole = self.i;
        let mut integer = true;
        if self.b.get(self.i) == Some(&b'.') && matches!(self.b.get(self.i + 1), Some(b'0'..=b'9')) {
            self.i += 1;
            self.digits();
            integer = false;
        }
        if let Some(b'e' | b'E') = self.b.get(self.i) {
            let back = self.i;
            self.i += 1;
            if let Some(b'+' | b'-') = self.b.get(self.i) {
                self.i += 1;
            }
            if self.digits() > 0 {
                integer = false;
            } else {
                self.i = back;
            }
        }
        if !integer {
            return Some(Value::Num);
        }
        if whole - start > MAX_INT_DIGITS {
            return None;
        }
        // the bytes are ASCII digits, so this is a string
        let digits = std::str::from_utf8(&self.b[start..whole]).ok()?;
        Some(Value::Int(Int::new(neg, digits)))
    }

    fn hex4(&mut self) -> Option<u32> {
        let h = self.b.get(self.i..self.i + 4)?;
        let mut n = 0u32;
        for &c in h {
            n = n * 16 + (c as char).to_digit(16)?;
        }
        self.i += 4;
        Some(n)
    }

    fn string(&mut self) -> Option<String> {
        self.i += 1; // the opening quote
        let mut out = String::new();
        loop {
            let start = self.i;
            while let Some(&c) = self.b.get(self.i) {
                if c == b'"' || c == b'\\' || c < 0x20 {
                    break;
                }
                self.i += 1;
            }
            // whole characters only: the stops are ASCII, and the text was checked as UTF-8
            out.push_str(std::str::from_utf8(&self.b[start..self.i]).ok()?);
            match *self.b.get(self.i)? {
                b'"' => {
                    self.i += 1;
                    return Some(out);
                }
                b'\\' => {
                    self.i += 1;
                    let c = *self.b.get(self.i)?;
                    self.i += 1;
                    match c {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut n = self.hex4()?;
                            if (0xD800..0xDC00).contains(&n) {
                                // the first half of a pair: the second must follow at once
                                if self.b.get(self.i..self.i + 2) != Some(b"\\u") {
                                    return None;
                                }
                                self.i += 2;
                                let low = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&low) {
                                    return None;
                                }
                                n = 0x10000 + ((n - 0xD800) << 10) + (low - 0xDC00);
                            }
                            out.push(char::from_u32(n)?); // None for a second half alone
                        }
                        _ => return None,
                    }
                }
                _ => return None, // a character below U+0020, not escaped
            }
        }
    }

    fn enter(&mut self) -> Option<()> {
        self.open += 1;
        if self.open > MAX_OPEN {
            None
        } else {
            self.i += 1;
            self.space();
            Some(())
        }
    }

    fn list(&mut self) -> Option<Value> {
        self.enter()?;
        let mut items = Vec::new();
        if self.b.get(self.i) == Some(&b']') {
            self.i += 1;
            self.open -= 1;
            return Some(Value::List(items));
        }
        loop {
            items.push(self.value()?);
            self.space();
            match *self.b.get(self.i)? {
                b',' => {
                    self.i += 1;
                    self.space();
                }
                b']' => {
                    self.i += 1;
                    self.open -= 1;
                    return Some(Value::List(items));
                }
                _ => return None,
            }
        }
    }

    fn object(&mut self) -> Option<Value> {
        self.enter()?;
        let mut members: Vec<(String, Value)> = Vec::new();
        let mut names: HashSet<String> = HashSet::new();
        if self.b.get(self.i) == Some(&b'}') {
            self.i += 1;
            self.open -= 1;
            return Some(Value::Obj(members));
        }
        loop {
            if self.b.get(self.i) != Some(&b'"') {
                return None;
            }
            let name = self.string()?;
            self.space();
            if self.b.get(self.i) != Some(&b':') {
                return None;
            }
            self.i += 1;
            self.space();
            let v = self.value()?;
            if !names.insert(name.clone()) {
                return None; // a name used twice
            }
            members.push((name, v));
            self.space();
            match *self.b.get(self.i)? {
                b',' => {
                    self.i += 1;
                    self.space();
                }
                b'}' => {
                    self.i += 1;
                    self.open -= 1;
                    return Some(Value::Obj(members));
                }
                _ => return None,
            }
        }
    }
}

/// What a row or a waiting line is made of.
#[derive(Clone, Debug)]
pub enum Out {
    Str(String),
    Int(i64),
    List(Vec<Out>),
    Obj(Vec<(&'static str, Out)>),
}

impl Out {
    pub fn strs<S: AsRef<str>>(items: &[S]) -> Out {
        Out::List(items.iter().map(|s| Out::Str(s.as_ref().to_string())).collect())
    }
}

/// One line of `rows.jsonl` or `waiting.jsonl`: the value, and a line feed.
///
/// Members go in the order of their names, at every depth, with nothing between the parts but `,` and
/// `:`. Every string a row holds is an id, a digest, a `spec` or a fixed name, so none needs an escape:
/// one that would is a fault of this program, and it stops.
pub fn line(v: &Out) -> String {
    let mut s = String::new();
    put(v, &mut s);
    s.push('\n');
    s
}

fn put(v: &Out, s: &mut String) {
    match v {
        Out::Str(t) => {
            assert!(
                t.bytes().all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b':' | b'/' | b'-')),
                "a string that a row cannot hold: {t:?}"
            );
            s.push('"');
            s.push_str(t);
            s.push('"');
        }
        Out::Int(n) => s.push_str(&n.to_string()),
        Out::List(items) => {
            s.push('[');
            for (n, x) in items.iter().enumerate() {
                if n > 0 {
                    s.push(',');
                }
                put(x, s);
            }
            s.push(']');
        }
        Out::Obj(members) => {
            let mut sorted: Vec<&(&'static str, Out)> = members.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(b.0));
            s.push('{');
            for (n, (k, x)) in sorted.into_iter().enumerate() {
                if n > 0 {
                    s.push(',');
                }
                s.push('"');
                s.push_str(k);
                s.push_str("\":");
                put(x, s);
            }
            s.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_brief_says() {
        assert!(read(b"{\"a\": 1, \"b\": [true, null, \"x\"]}").is_some());
        assert!(read(b"\xef\xbb\xbf{}").is_none(), "a byte-order mark");
        assert!(read(b"{\"a\": 1, \"a\": 2}").is_none(), "a name used twice");
        assert!(read(b"[\"\x01\"]").is_none(), "a control character");
        assert!(read(b"[\"\x7f\"]").is_some());
        assert!(matches!(read(b"NaN"), Some(Value::Num)));
        assert!(matches!(read(b"-Infinity"), Some(Value::Num)));
        assert!(read(b"-NaN").is_none());
        assert!(matches!(read(b"3.0"), Some(Value::Num)));
        assert!(matches!(read(b"3e0"), Some(Value::Num)));
        assert!(read(b"01").is_none());
        assert!(read(b"1.").is_none());
        assert!(read(b"1e").is_none());
        assert!(read(b"").is_none());
        assert!(read(b"\x0c{}").is_none(), "a form feed is no white space");
        assert!(read(b"{} x").is_none());
        assert!(read(b"[1,]").is_none());
        assert!(read(b"{\"a\":1,}").is_none());
    }

    #[test]
    fn integers_are_compared_by_value() {
        let n = |t: &str| match read(t.as_bytes()) {
            Some(Value::Int(n)) => n,
            _ => panic!("{t}"),
        };
        assert!(n("-0").is_zero() && n("-0").cmp(&n("0")) == Ordering::Equal);
        assert_eq!(n("2").cmp(&n("10")), Ordering::Less);
        assert_eq!(n("-2").cmp(&n("-10")), Ordering::Greater);
        assert_eq!(n("-1").cmp(&n("0")), Ordering::Less);
        assert!(read("1".repeat(MAX_INT_DIGITS).as_bytes()).is_some());
        assert!(read("1".repeat(MAX_INT_DIGITS + 1).as_bytes()).is_none());
        assert!(read(format!("-{}", "1".repeat(MAX_INT_DIGITS)).as_bytes()).is_some());
        assert!(read(format!("{}.5", "1".repeat(MAX_INT_DIGITS + 1)).as_bytes()).is_some());
    }

    #[test]
    fn escapes() {
        let s = |t: &str| read(t.as_bytes()).and_then(|v| v.as_str().map(str::to_string));
        assert_eq!(s(r#""a\u0062\n\/\"\\""#).as_deref(), Some("ab\n/\"\\"));
        assert_eq!(s(r#""\ud83d\ude00""#).as_deref(), Some("\u{1F600}"));
        assert_eq!(s(r#""\ud800""#), None, "half a pair");
        assert_eq!(s(r#""\ude00""#), None, "the second half alone");
        assert_eq!(s(r#""\ud800\u0041""#), None);
        assert_eq!(s(r#""\x""#), None);
        assert_eq!(s(r#""\u12""#), None);
    }

    #[test]
    fn nesting() {
        let nest = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
        assert!(read(nest(MAX_OPEN).as_bytes()).is_some());
        assert!(read(nest(MAX_OPEN + 1).as_bytes()).is_none());
    }

    #[test]
    fn writes_members_in_order() {
        let v = Out::Obj(vec![("b", Out::Int(-1000000)), ("a", Out::strs(&["x.y", "sha-256:0f"]))]);
        assert_eq!(line(&v), "{\"a\":[\"x.y\",\"sha-256:0f\"],\"b\":-1000000}\n");
    }
}

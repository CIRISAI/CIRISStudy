//! Whether a value fits the format's schema.
//!
//! `design/briefs/ROWS.md`, 4.3. The schema is `format/study.schema.json`, read into the program when
//! it is built. This reads the eighteen words that file uses and refuses any other, as the Python does,
//! and it refuses a use of a word that the Python leaves undefined.

use crate::json::{read, Int, Value};
use regex_lite::Regex;

/// The format's schema, as text.
pub const TEXT: &str = include_str!("../../../format/study.schema.json");

const WORDS: [&str; 18] = [
    "$schema",
    "title",
    "$defs",
    "$ref",
    "type",
    "const",
    "enum",
    "required",
    "properties",
    "additionalProperties",
    "oneOf",
    "items",
    "minItems",
    "uniqueItems",
    "minLength",
    "maxLength",
    "pattern",
    "minimum",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Object,
    Array,
    String,
    Integer,
}

/// One schema: the words it has.
#[derive(Debug, Default)]
struct Node {
    reference: Option<usize>,
    kind: Option<Kind>,
    constant: Option<String>,
    one_of_these: Option<Vec<String>>,
    one_of: Option<Vec<Node>>,
    required: Vec<String>,
    properties: Vec<(String, Node)>,
    closed: bool,
    items: Option<Box<Node>>,
    min_items: usize,
    unique: bool,
    min_length: usize,
    max_length: Option<usize>,
    pattern: Option<Regex>,
    minimum: Option<Int>,
}

/// The schema, ready to ask.
#[derive(Debug)]
pub struct Schema {
    names: Vec<String>,
    defs: Vec<Node>,
    top: Node,
    reference: usize,
    id: usize,
}

/// Why a schema cannot be used: what was met, in the words the Python uses where it has them.
pub type NotSupported = String;

impl Schema {
    /// The format's own schema.
    pub fn format() -> Result<Schema, NotSupported> {
        Schema::from_text(TEXT)
    }

    pub fn from_text(text: &str) -> Result<Schema, NotSupported> {
        let v = read(text.as_bytes()).ok_or("schema not readable")?;
        let names: Vec<String> = match v.get("$defs") {
            Some(Value::Obj(members)) => members.iter().map(|(k, _)| k.clone()).collect(),
            Some(_) => return Err("schema word not supported: $defs that is no object".into()),
            None => Vec::new(),
        };
        let mut defs = Vec::new();
        if let Some(Value::Obj(members)) = v.get("$defs") {
            for (_, d) in members {
                defs.push(node(d, &names, false)?);
            }
        }
        let top = node(&v, &names, true)?;
        let at =
            |name: &str| names.iter().position(|n| n == name).ok_or(format!("the schema has no definition {name}"));
        let (reference, id) = (at("ref")?, at("id")?);
        let schema = Schema { names, defs, top, reference, id };
        schema.only_strings_where_unique(&schema.top)?;
        for d in &schema.defs {
            schema.only_strings_where_unique(d)?;
        }
        Ok(schema)
    }

    /// Whether a value fits the whole format: one of the four records.
    pub fn fits(&self, v: &Value) -> bool {
        self.ask(v, &self.top)
    }

    /// Whether a value is a reference: it fits the definition `ref`.
    pub fn is_ref(&self, v: &Value) -> bool {
        self.ask(v, &self.defs[self.reference])
    }

    /// Whether a value is an id: it fits the definition `id`.
    pub fn is_id(&self, v: &Value) -> bool {
        self.ask(v, &self.defs[self.id])
    }

    /// The names of the schema's definitions, in the order written.
    pub fn definitions(&self) -> &[String] {
        &self.names
    }

    fn ask(&self, v: &Value, s: &Node) -> bool {
        if let Some(n) = s.reference {
            if !self.ask(v, &self.defs[n]) {
                return false;
            }
        }
        match s.kind {
            Some(Kind::Integer) if !matches!(v, Value::Int(_)) => return false,
            Some(Kind::Object) if !matches!(v, Value::Obj(_)) => return false,
            Some(Kind::Array) if !matches!(v, Value::List(_)) => return false,
            Some(Kind::String) if !matches!(v, Value::Str(_)) => return false,
            _ => {}
        }
        if let Some(c) = &s.constant {
            if v.as_str() != Some(c.as_str()) {
                return false;
            }
        }
        if let Some(words) = &s.one_of_these {
            if !matches!(v.as_str(), Some(t) if words.iter().any(|w| w == t)) {
                return false;
            }
        }
        if let Some(options) = &s.one_of {
            if options.iter().filter(|o| self.ask(v, o)).count() != 1 {
                return false;
            }
        }
        match v {
            Value::Obj(members) => {
                if s.required.iter().any(|name| !members.iter().any(|(k, _)| k == name)) {
                    return false;
                }
                if s.closed && members.iter().any(|(k, _)| !s.properties.iter().any(|(p, _)| p == k)) {
                    return false;
                }
                members.iter().all(|(k, x)| match s.properties.iter().find(|(p, _)| p == k) {
                    Some((_, p)) => self.ask(x, p),
                    None => true,
                })
            }
            Value::List(items) => {
                if items.len() < s.min_items {
                    return false;
                }
                if s.unique {
                    let strings: Vec<&str> = items.iter().filter_map(Value::as_str).collect();
                    if strings.iter().enumerate().any(|(n, a)| strings[..n].contains(a)) {
                        return false;
                    }
                }
                match &s.items {
                    Some(each) => items.iter().all(|x| self.ask(x, each)),
                    None => true,
                }
            }
            Value::Str(t) => {
                let length = t.chars().count();
                if length < s.min_length || s.max_length.is_some_and(|most| length > most) {
                    return false;
                }
                match &s.pattern {
                    Some(p) => p.is_match(t) && !t.ends_with('\n'),
                    None => true,
                }
            }
            other => match (&s.minimum, other) {
                (Some(least), Value::Int(n)) => n >= least,
                // a minimum stands beside `type: integer`, which has already refused anything else
                _ => true,
            },
        }
    }

    /// `uniqueItems` is asked only of lists that strings alone fit, so "the same" is never asked of
    /// anything but two strings.
    fn only_strings_where_unique(&self, s: &Node) -> Result<(), NotSupported> {
        if s.unique {
            let strings = match &s.items {
                Some(each) => self.takes_only_strings(each),
                None => false,
            };
            if !strings {
                return Err("schema word not supported: uniqueItems on a list that more than strings fit".into());
            }
        }
        for o in s.one_of.iter().flatten() {
            self.only_strings_where_unique(o)?;
        }
        for (_, p) in &s.properties {
            self.only_strings_where_unique(p)?;
        }
        if let Some(each) = &s.items {
            self.only_strings_where_unique(each)?;
        }
        Ok(())
    }

    fn takes_only_strings(&self, s: &Node) -> bool {
        s.one_of_these.is_some()
            || s.constant.is_some()
            || s.kind == Some(Kind::String)
            || s.reference.is_some_and(|n| self.takes_only_strings(&self.defs[n]))
    }
}

fn whole(v: &Value, word: &str) -> Result<usize, NotSupported> {
    v.as_int().and_then(Int::as_usize).ok_or(format!("schema word not supported: {word} that is no count"))
}

fn strings(v: &Value, word: &str) -> Result<Vec<String>, NotSupported> {
    let wrong = || format!("schema word not supported: {word} that is no list of strings");
    v.as_list().ok_or_else(wrong)?.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(wrong)).collect()
}

fn node(v: &Value, names: &[String], top: bool) -> Result<Node, NotSupported> {
    let Value::Obj(members) = v else {
        return Err("schema word not supported: a schema that is no object".into());
    };
    let mut unknown: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).filter(|k| !WORDS.contains(k)).collect();
    if !unknown.is_empty() {
        unknown.sort_unstable();
        return Err(format!("schema word not supported: {unknown:?}"));
    }
    let mut n = Node::default();
    for (word, x) in members {
        match word.as_str() {
            "$schema" | "title" => {}
            "$defs" => {
                if !top {
                    return Err("schema word not supported: $defs below the top".into());
                }
            }
            "$ref" => {
                let name = x.as_str().and_then(|r| r.rsplit_once('/')).map(|(_, name)| name);
                let at = name.and_then(|name| names.iter().position(|d| d == name));
                n.reference =
                    Some(at.ok_or(format!("schema word not supported: $ref that names no definition: {x:?}"))?);
            }
            "type" => {
                n.kind = Some(match x.as_str() {
                    Some("object") => Kind::Object,
                    Some("array") => Kind::Array,
                    Some("string") => Kind::String,
                    Some("integer") => Kind::Integer,
                    _ => return Err(format!("schema word not supported: type {x:?}")),
                })
            }
            "const" => {
                let wrong = "schema word not supported: const that is no string";
                n.constant = Some(x.as_str().ok_or(wrong)?.to_string())
            }
            "enum" => n.one_of_these = Some(strings(x, "enum")?),
            "required" => n.required = strings(x, "required")?,
            "properties" => {
                let Value::Obj(each) = x else {
                    return Err("schema word not supported: properties that is no object".into());
                };
                for (name, p) in each {
                    n.properties.push((name.clone(), node(p, names, false)?));
                }
            }
            "additionalProperties" => match x {
                Value::Bool(open) => n.closed = !open,
                _ => {
                    return Err("schema word not supported: additionalProperties that is neither true nor false".into())
                }
            },
            "oneOf" => {
                let wrong = "schema word not supported: oneOf that is no list";
                n.one_of =
                    Some(x.as_list().ok_or(wrong)?.iter().map(|o| node(o, names, false)).collect::<Result<_, _>>()?)
            }
            "items" => n.items = Some(Box::new(node(x, names, false)?)),
            "minItems" => n.min_items = whole(x, "minItems")?,
            "uniqueItems" => match x {
                Value::Bool(unique) => n.unique = *unique,
                _ => return Err("schema word not supported: uniqueItems that is neither true nor false".into()),
            },
            "minLength" => n.min_length = whole(x, "minLength")?,
            "maxLength" => n.max_length = Some(whole(x, "maxLength")?),
            "pattern" => {
                let text = x.as_str().ok_or("schema word not supported: pattern that is no string")?;
                n.pattern = Some(Regex::new(text).map_err(|_| format!("schema pattern not supported: {text}"))?)
            }
            "minimum" => {
                let wrong = "schema word not supported: minimum that is no integer";
                n.minimum = Some(x.as_int().ok_or(wrong)?.clone())
            }
            _ => unreachable!("every other word was refused above"),
        }
    }
    if n.minimum.is_some() && n.kind != Some(Kind::Integer) {
        return Err("schema word not supported: minimum without type integer".into());
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_is_read() {
        let s = Schema::format().expect("the format's schema");
        assert!(s.is_id(&Value::Str("a.b_1".into())));
        assert!(!s.is_id(&Value::Str("a.b\n".into())));
        assert!(!s.is_id(&Value::Str("A".into())));
        assert!(!s.is_id(&Value::Str("a".repeat(129))));
        assert!(s.is_id(&Value::Str("a".repeat(128))));
        assert!(!s.fits(&Value::Null));
        assert_eq!(s.definitions().len(), 19);
    }

    #[test]
    fn other_schemas_are_refused() {
        // each of these has the two definitions the program needs, and one thing it refuses
        let with = |t: &str| format!(r#"{{"$defs": {{"ref": {{}}, "id": {{}}, "x": {t}}}}}"#);
        let no = |t: &str| Schema::from_text(&with(t)).is_err();
        assert!(Schema::from_text(&with("{}")).is_ok());
        assert!(Schema::from_text("{}").is_err(), "no definition ref");
        assert!(no(r#"{"format": "date"}"#), "a word outside the eighteen");
        assert!(no(r#"{"type": "number"}"#));
        assert!(no(r#"{"const": 1}"#));
        assert!(no(r#"{"enum": ["a", 1]}"#));
        assert!(no(r#"{"minimum": 0}"#));
        assert!(no(r#"{"type": "array", "uniqueItems": true}"#));
        assert!(no(r#"{"type": "array", "uniqueItems": true, "items": {"type": "integer", "minimum": 0}}"#));
        assert!(no(r##"{"$ref": "#/$defs/nowhere"}"##));
        assert!(no(r#"{"properties": {"a": {"$defs": {}}}}"#));
        assert!(!no(r#"{"type": "array", "uniqueItems": true, "items": {"enum": ["a"]}}"#));
    }
}

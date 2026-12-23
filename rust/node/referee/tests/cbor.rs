//! The referee's CBOR, held to RFC 8949: `design/briefs/NODE.md`, 4.12.
//!
//! Every pair below is an example of the RFC's appendix A, for the six forms a payload uses: an unsigned integer, a
//! negative integer, a byte string, a text, an array and a map. The appendix has examples of other forms too, which
//! no payload uses and the referee does not write: a tag, a float, a simple value and a length that is not definite.

use study_node_referee::cbor::{encode, Value};
use study_node_referee::hash::hex;

fn ints(from: u64, to: u64) -> Vec<Value> {
    (from..=to).map(Value::Uint).collect()
}

fn text(t: &str) -> Value {
    Value::text(t)
}

#[test]
fn unsigned_integers() {
    for (n, want) in [
        (0, "00"),
        (1, "01"),
        (10, "0a"),
        (23, "17"),
        (24, "1818"),
        (25, "1819"),
        (100, "1864"),
        (1000, "1903e8"),
        (1_000_000, "1a000f4240"),
        (1_000_000_000_000, "1b000000e8d4a51000"),
        (18_446_744_073_709_551_615, "1bffffffffffffffff"),
    ] {
        assert_eq!(hex(&encode(&Value::Uint(n))), want, "{n}");
    }
}

/// The appendix has no negative integer whose head is four bytes more. The trial's fourth vector has one, a score of
/// -1,000,000, and `row_ids.rs` holds the referee to its bytes.
#[test]
fn negative_integers() {
    for (n, want) in [(-1, "20"), (-10, "29"), (-100, "3863"), (-1000, "3903e7")] {
        assert_eq!(hex(&encode(&Value::int(n))), want, "{n}");
    }
    // -18446744073709551616 is -1 - (2^64 - 1)
    assert_eq!(hex(&encode(&Value::Nint(u64::MAX))), "3bffffffffffffffff");
}

#[test]
fn byte_strings() {
    assert_eq!(hex(&encode(&Value::Bytes(vec![]))), "40");
    assert_eq!(hex(&encode(&Value::Bytes(vec![1, 2, 3, 4]))), "4401020304");
}

#[test]
fn texts() {
    for (t, want) in [
        ("", "60"),
        ("a", "6161"),
        ("IETF", "6449455446"),
        ("\"\\", "62225c"),
        ("\u{fc}", "62c3bc"),
        ("\u{6c34}", "63e6b0b4"),
        ("\u{10151}", "64f0908591"),
    ] {
        assert_eq!(hex(&encode(&text(t))), want, "{t:?}");
    }
}

#[test]
fn arrays() {
    assert_eq!(hex(&encode(&Value::Array(vec![]))), "80");
    assert_eq!(hex(&encode(&Value::Array(ints(1, 3)))), "83010203");
    let nested = Value::Array(vec![Value::Uint(1), Value::Array(ints(2, 3)), Value::Array(ints(4, 5))]);
    assert_eq!(hex(&encode(&nested)), "8301820203820405");
    assert_eq!(hex(&encode(&Value::Array(ints(1, 25)))), "98190102030405060708090a0b0c0d0e0f101112131415161718181819");
}

#[test]
fn maps() {
    assert_eq!(hex(&encode(&Value::Map(vec![]))), "a0");
    let numbered = Value::Map(vec![(Value::Uint(1), Value::Uint(2)), (Value::Uint(3), Value::Uint(4))]);
    assert_eq!(hex(&encode(&numbered)), "a201020304");
    let with_array = Value::map([("a", Value::Uint(1)), ("b", Value::Array(ints(2, 3)))]);
    assert_eq!(hex(&encode(&with_array)), "a26161016162820203");
    let in_array = Value::Array(vec![text("a"), Value::map([("b", text("c"))])]);
    assert_eq!(hex(&encode(&in_array)), "826161a161626163");
    let five = Value::map([("a", text("A")), ("b", text("B")), ("c", text("C")), ("d", text("D")), ("e", text("E"))]);
    assert_eq!(hex(&encode(&five)), "a56161614161626142616361436164614461656145");
}

/// Not an example of the appendix: the same two maps with their entries given in another order. A payload's entries
/// are in the bytewise order of their encoded names (NODE.md 4.2), whatever order they were made in.
#[test]
fn a_map_given_in_another_order_is_the_same_bytes() {
    let numbered = Value::Map(vec![(Value::Uint(3), Value::Uint(4)), (Value::Uint(1), Value::Uint(2))]);
    assert_eq!(hex(&encode(&numbered)), "a201020304");
    let five = Value::map([("e", text("E")), ("c", text("C")), ("a", text("A")), ("d", text("D")), ("b", text("B"))]);
    assert_eq!(hex(&encode(&five)), "a56161614161626142616361436164614461656145");
    // a shorter name is before a longer one, since a name's length is in its head
    let lengths = Value::map([("aa", Value::Uint(1)), ("b", Value::Uint(2))]);
    assert_eq!(hex(&encode(&lengths)), "a261620262616101");
}

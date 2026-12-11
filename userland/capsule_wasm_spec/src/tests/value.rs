// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Values written as the formatValueFloat of Python writes them; each expected text
//! is what that function gives for the same bits.

use crate::value::{combine, escape_field, format_value, normalize, parse_results};

#[test]
fn floats_as_python_writes_them() {
    let cases = [
        ("0", "f32", "0.0"),
        ("2147483648", "f32", "-0.0"),
        ("1065353216", "f32", "1.0"),
        ("1036831949", "f32", "0.1"),
        ("869711765", "f32", "0.0"),
        ("2139081118", "f32", "3.400000e+38"),
        ("2139095040", "f32", "inf"),
        ("4286578688", "f32", "-inf"),
        ("1", "f32", "0.0"),
        ("1206984805", "f32", "1.234568e+05"),
        ("1006632960", "f32", "0.007812"),
        ("3223322624", "f32", "-2.5"),
        ("1343554297", "f32", "1.000000e+10"),
        ("9094988921128908188", "f64", "1.0000000000e+300"),
        ("118622047889322841", "f64", "0.0"),
        ("4602678819172646912", "f64", "0.5"),
        ("1", "f64", "0.0"),
        ("4599676419421066581", "f64", "0.3333333333"),
        ("9223372036854775808", "f64", "-0.0"),
        ("14144428624847236944", "f64", "-1.0000000000e+21"),
        ("4757770298175782912", "f64", "12345678901.5"),
        ("4557642822898941952", "f64", "0.0004882812"),
    ];
    for (bits, ty, want) in cases {
        assert_eq!(format_value(bits, ty), want, "{bits}:{ty}");
    }
    assert_eq!(format_value("2143289344", "f32"), "nan");
    assert_eq!(format_value("4294967295", "i32"), "4294967295");
}

#[test]
fn every_nan_is_one() {
    let v = [
        ("f32".to_string(), "2143289344".to_string()),
        ("f64".to_string(), "nan:canonical".to_string()),
        ("f32".to_string(), "nan:arithmetic".to_string()),
        ("i32".to_string(), "7".to_string()),
    ];
    assert_eq!(combine(&normalize(&v)), "nan:any:f32, nan:any:f64, nan:any:f32, 7:i32");
}

#[test]
fn fields_escaped_as_the_driver_sends_them() {
    assert_eq!(escape_field(""), "\\x00");
    assert_eq!(escape_field("i32.add"), "i32.add");
    assert_eq!(escape_field("a b"), "\\x61\\x20\\x62");
    assert_eq!(escape_field("a\\"), "\\x61\\x5c");
    assert_eq!(escape_field("\u{e9}"), "\\xc3\\xa9");
}

#[test]
fn results_read_as_parseresults_reads_them() {
    let got = parse_results("1:i32, 0042:i64").expect("two values");
    assert_eq!(got, vec![("i32".into(), "1".into()), ("i64".into(), "42".into())]);
    assert_eq!(parse_results("<Empty Stack>"), None);
    assert_eq!(parse_results("x:i32"), None);
}

// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The JSON the files of the suite are written in, read without a dependency:
//! objects keep their keys in order, numbers stay text.

pub enum Json {
    Null,
    Bool,
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    /// A string field, or "" when the field is missing or not a string.
    pub fn text(&self, key: &str) -> &str {
        self.get(key).and_then(Json::str).unwrap_or("")
    }
    pub fn items(&self) -> &[Json] {
        match self {
            Json::Arr(v) => v,
            _ => &[],
        }
    }
    pub fn int(&self) -> Option<i64> {
        match self {
            Json::Num(n) => n.parse().ok(),
            _ => None,
        }
    }
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut p = Parser::new(text.as_bytes());
    let v = p.value()?;
    p.space();
    match p.at == p.b.len() {
        true => Ok(v),
        false => Err(format!("text after the value at byte {}", p.at)),
    }
}

mod compound;
mod parse;
mod string;

use parse::Parser;

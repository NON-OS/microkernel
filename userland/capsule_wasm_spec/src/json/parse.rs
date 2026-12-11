// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The values a JSON text is made of, read in one pass over its bytes.

use super::Json;

pub(super) struct Parser<'a> {
    pub(super) b: &'a [u8],
    pub(super) at: usize,
}

impl<'a> Parser<'a> {
    pub(super) fn new(b: &'a [u8]) -> Self {
        Parser { b, at: 0 }
    }
    pub(super) fn space(&mut self) {
        while self.b.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
    }
    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.space();
        if self.b.get(self.at) != Some(&c) {
            return Err(format!("wanted '{}' at byte {}", c as char, self.at));
        }
        self.at += 1;
        Ok(())
    }
    pub(super) fn value(&mut self) -> Result<Json, String> {
        self.space();
        let rest = &self.b[self.at..];
        for (word, v) in [("null", Json::Null), ("true", Json::Bool), ("false", Json::Bool)] {
            if rest.starts_with(word.as_bytes()) {
                self.at += word.len();
                return Ok(v);
            }
        }
        match rest.first() {
            Some(b'"') => self.string().map(Json::Str),
            Some(b'[') => self.list(),
            Some(b'{') => self.object(),
            Some(c) if *c == b'-' || c.is_ascii_digit() => Ok(self.number()),
            _ => Err(format!("no value at byte {}", self.at)),
        }
    }
    fn number(&mut self) -> Json {
        let start = self.at;
        while self.b.get(self.at).is_some_and(|c| b"+-.eE".contains(c) || c.is_ascii_digit()) {
            self.at += 1;
        }
        Json::Num(String::from_utf8_lossy(&self.b[start..self.at]).into_owned())
    }
    fn list(&mut self) -> Result<Json, String> {
        self.eat(b'[')?;
        let mut out = Vec::new();
        while !self.next_is(b']') {
            out.push(self.value()?);
            if !self.next_is(b']') {
                self.eat(b',')?;
            }
        }
        self.eat(b']').map(|_| Json::Arr(out))
    }
    fn object(&mut self) -> Result<Json, String> {
        self.eat(b'{')?;
        let mut out = Vec::new();
        while !self.next_is(b'}') {
            self.space();
            let key = self.string()?;
            self.eat(b':')?;
            out.push((key, self.value()?));
            if !self.next_is(b'}') {
                self.eat(b',')?;
            }
        }
        self.eat(b'}').map(|_| Json::Obj(out))
    }
    fn next_is(&mut self, c: u8) -> bool {
        self.space();
        self.b.get(self.at) == Some(&c)
    }
}

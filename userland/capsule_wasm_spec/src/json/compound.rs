// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A JSON array and object, read one value at a time between their brackets.

use super::parse::Parser;
use super::Json;

impl Parser<'_> {
    pub(super) fn list(&mut self) -> Result<Json, String> {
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
    pub(super) fn object(&mut self) -> Result<Json, String> {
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
    pub(super) fn next_is(&mut self, c: u8) -> bool {
        self.space();
        self.b.get(self.at) == Some(&c)
    }
}

// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The JSON that `docs/nav.json` uses: objects, arrays, strings with the
//! escapes `\"`, `\\` and `\/`, `true` and `false`. Numbers, `null` and
//! other escapes are errors, so the reader stays small and a file that
//! needs them is refused, not misread.

/// One value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Bool(bool),
    List(Vec<Value>),
    /// Keys in file order; a key given twice is an error.
    Map(Vec<(String, Value)>),
}

/// Read a whole document. The error names the byte offset.
pub fn parse(src: &str) -> Result<Value, String> {
    let mut r = Reader { b: src.as_bytes(), i: 0 };
    let v = r.value()?;
    r.ws();
    if r.i != r.b.len() {
        return Err(r.err("text after the value"));
    }
    Ok(v)
}

mod string;

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn err(&self, what: &str) -> String {
        format!("nav.json: byte {}: {what}", self.i)
    }

    fn ws(&mut self) {
        while self.b.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        let hit = self.b.get(self.i) == Some(&c);
        if hit {
            self.i += 1;
        }
        hit
    }

    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        let rest = &self.b[self.i..];
        if rest.starts_with(b"true") {
            self.i += 4;
            return Ok(Value::Bool(true));
        }
        if rest.starts_with(b"false") {
            self.i += 5;
            return Ok(Value::Bool(false));
        }
        match rest.first() {
            Some(b'"') => self.string().map(Value::Str),
            Some(b'[') => self.list(),
            Some(b'{') => self.map(),
            _ => Err(self.err("expected a string, a boolean, an array or an object")),
        }
    }

    fn list(&mut self) -> Result<Value, String> {
        self.eat(b'[');
        let mut out = Vec::new();
        if self.eat(b']') {
            return Ok(Value::List(out));
        }
        loop {
            out.push(self.value()?);
            if self.eat(b']') {
                return Ok(Value::List(out));
            }
            if !self.eat(b',') {
                return Err(self.err("expected , or ]"));
            }
        }
    }

    fn map(&mut self) -> Result<Value, String> {
        self.eat(b'{');
        let mut out: Vec<(String, Value)> = Vec::new();
        if self.eat(b'}') {
            return Ok(Value::Map(out));
        }
        loop {
            let k = self.string()?;
            if out.iter().any(|(o, _)| *o == k) {
                return Err(self.err(&format!("key `{k}` given twice")));
            }
            if !self.eat(b':') {
                return Err(self.err("expected :"));
            }
            out.push((k, self.value()?));
            if self.eat(b'}') {
                return Ok(Value::Map(out));
            }
            if !self.eat(b',') {
                return Err(self.err("expected , or }"));
            }
        }
    }
}

// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A node for the tests of the pin and the anchor: each request answered
//! by `answer(method, data)`, the result text whole, and each asked kept.

use nonos_eth_rpc::string_field;
use shield_pool_wallet::Chain;

pub(super) struct Fake<F: FnMut(&str, &str) -> String> {
    pub(super) answer: F,
    pub(super) asked: Vec<(String, String)>,
}

pub(super) fn fake<F: FnMut(&str, &str) -> String>(answer: F) -> Fake<F> {
    Fake { answer, asked: Vec::new() }
}

impl<F: FnMut(&str, &str) -> String> Chain for Fake<F> {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let text =
            |key: &[u8]| string_field(body, key).map(|v| String::from_utf8_lossy(v).into_owned());
        let (method, data) =
            (text(b"method").unwrap_or_default(), text(b"data").unwrap_or_default());
        let result = (self.answer)(&method, &data);
        self.asked.push((method, data));
        Ok(format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{result}}}").into_bytes())
    }
}

/// A word as an eth_call answers it.
pub(super) fn word_text(w: &[u8; 32]) -> String {
    format!("\"0x{}\"", w.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

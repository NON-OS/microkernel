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

use alloc::vec::Vec;

use crate::browser::dom::node::Node;

use super::key::hash_name;
use super::{Entry, RuleIndex};

impl RuleIndex {
    /* The buckets `node` draws candidates from, into `out`. */
    pub fn candidates<'a>(&'a self, node: &Node, out: &mut Vec<&'a [Entry]>) {
        out.clear();
        let mut take = |s: &'a [Entry]| {
            if !s.is_empty() {
                out.push(s)
            }
        };
        if let Some(id) = node.attr("id").filter(|_| !self.ids.is_empty()) {
            take(self.ids.get(hash_name(id, false)));
        }
        take(self.tags.get(hash_name(&node.tag, true)));
        if !self.attrs.is_empty() {
            for (name, _) in &node.attrs {
                take(self.attrs.get(hash_name(name, true)));
            }
        }
        take(&self.universal);
        if let Some(cls) = node.attr("class").filter(|_| !self.classes.is_empty()) {
            self.class_buckets(cls, out);
        }
    }

    /* The class buckets `cls` draws from, each once. The bucket of a token was
     * looked for among every earlier token, n squared steps for n tokens
     * that nothing charged: a 1 MiB class attribute was about 3e10
     * (NKA-2026-098). The buckets are now gathered in one pass, then sorted
     * by address and the repeats dropped; the cascade sorts its hits, so
     * the buckets' order is free. */
    fn class_buckets<'a>(&'a self, cls: &str, out: &mut Vec<&'a [Entry]>) {
        let start = out.len();
        for c in cls.split_whitespace() {
            let s = self.classes.get(hash_name(c, false));
            if !s.is_empty() {
                out.push(s);
            }
        }
        out[start..].sort_unstable_by_key(|s| s.as_ptr() as usize);
        let mut kept = start;
        for i in start..out.len() {
            if kept == start || !core::ptr::eq(out[kept - 1], out[i]) {
                out[kept] = out[i];
                kept += 1;
            }
        }
        out.truncate(kept);
    }
}

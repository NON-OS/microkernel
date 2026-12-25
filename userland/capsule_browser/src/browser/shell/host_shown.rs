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

//! How a host is shown in the address bar and wherever a site is named.
//! A label whose letters could pass for others, one that mixes alphabets,
//! or one that hides characters (a direction override, a joiner, a blank)
//! is shown in its ASCII form (punycode.rs), with words that say why; any
//! other host is shown as it is written. The scripts are told apart by
//! their blocks, and a character in no block named here is doubted.

use alloc::string::String;

use super::punycode::ascii_label;

/// Why a host is shown in its ASCII form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// Letters that could pass for others: alphabets mixed in one label,
    /// a label all of letters that look like Latin ones, or a character
    /// in no alphabet a name is written in.
    LookAlike,
    /// A character that is not drawn, or that turns the text around.
    Hidden,
}

/// What the address bar says beside a host it shows in its ASCII form.
pub fn words(d: Doubt) -> &'static str {
    match d {
        Doubt::LookAlike => "This address uses look-alike letters",
        Doubt::Hidden => "This address hides some of its characters",
    }
}

/// An address as shown: its host in doubt spelled out, the rest as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    pub doubt: Option<Doubt>,
}

/// `url` with its host as `host_shown` shows it.
pub fn url_shown(url: &str) -> Shown {
    let Some((start, end)) = host_span(url) else {
        return Shown { text: String::from(url), doubt: None };
    };
    let (host, doubt) = host_shown(&url[start..end]);
    let mut text = String::from(&url[..start]);
    text.push_str(&host);
    text.push_str(&url[end..]);
    Shown { text, doubt }
}

/// `host` as it is shown, and why it is spelled out when it is: each label
/// that is not ASCII is then in its ASCII form, the ASCII ones unchanged.
pub fn host_shown(host: &str) -> (String, Option<Doubt>) {
    let Some(doubt) = host_doubt(host) else {
        return (String::from(host), None);
    };
    let mut out = String::new();
    for (i, label) in host.split('.').enumerate() {
        if i > 0 {
            out.push('.');
        }
        let lower: String = label.chars().flat_map(char::to_lowercase).collect();
        match ascii_label(&lower) {
            Some(a) => out.push_str(&a),
            None => out.push_str("xn--"),
        }
    }
    (out, Some(doubt))
}

/// Why `host` is in doubt, or None for one shown as it is. A hidden
/// character outweighs a look-alike one.
pub fn host_doubt(host: &str) -> Option<Doubt> {
    if host.is_ascii() {
        return None;
    }
    if host.chars().any(hidden) {
        return Some(Doubt::Hidden);
    }
    host.split('.').any(label_looks_alike).then_some(Doubt::LookAlike)
}

/// A character that is not drawn or that turns the text around: the
/// controls, the direction marks, embeddings, overrides and isolates, the
/// joiners and blanks, the soft hyphen, and the variation selectors.
pub fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c as u32,
            0x00AD | 0x034F | 0x061C | 0x115F | 0x1160 | 0x17B4 | 0x17B5 | 0x180B..=0x180F
            | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F
            | 0x3164 | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xE0000..=0xE0FFF)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Neutral,
    Latin,
    Greek,
    Cyrillic,
    Armenian,
    Hebrew,
    Arabic,
    Indic,
    Thai,
    Georgian,
    Cjk,
    Doubted,
}

fn label_looks_alike(label: &str) -> bool {
    let mut seen: Option<Script> = None;
    let mut all_latin_like = true;
    let mut letters = 0;
    for c in label.chars().flat_map(char::to_lowercase) {
        let s = script(c);
        if s == Script::Doubted {
            return true;
        }
        if s == Script::Neutral {
            continue;
        }
        if seen.is_some_and(|t| t != s) {
            return true;
        }
        seen = Some(s);
        letters += 1;
        all_latin_like &= latin_like(c);
    }
    let wholly = matches!(seen, Some(Script::Cyrillic | Script::Greek | Script::Armenian));
    wholly && letters > 0 && all_latin_like
}

fn script(c: char) -> Script {
    match c as u32 {
        0x30..=0x39 | 0x2D | 0x5F => Script::Neutral,
        0x61..=0x7A | 0x41..=0x5A => Script::Latin,
        /* Letters that read as others or as strokes: dotless i and j, the
         * long s, kra, the click letters, and the IPA block. */
        0x0131 | 0x0138 | 0x017F | 0x01C0..=0x01C3 | 0x0237 | 0x0250..=0x02AF => Script::Doubted,
        0xC0..=0xD6 | 0xD8..=0xF6 | 0xF8..=0x024F | 0x1E00..=0x1EFF => Script::Latin,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => Script::Greek,
        0x0400..=0x052F => Script::Cyrillic,
        0x0531..=0x058F => Script::Armenian,
        0x0591..=0x05FF => Script::Hebrew,
        0x0600..=0x06FF | 0x0750..=0x077F => Script::Arabic,
        0x0900..=0x0DFF => Script::Indic,
        0x0E00..=0x0E7F => Script::Thai,
        0x10A0..=0x10FF => Script::Georgian,
        0x1100..=0x11FF | 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF => {
            Script::Cjk
        }
        _ => Script::Doubted,
    }
}

/* The letters of Cyrillic, Greek and Armenian that a reader takes for
 * Latin ones; a label of these alone spells a Latin name it is not. */
fn latin_like(c: char) -> bool {
    matches!(
        c,
        'а' | 'в'
            | 'е'
            | 'к'
            | 'м'
            | 'н'
            | 'о'
            | 'р'
            | 'с'
            | 'т'
            | 'у'
            | 'х'
            | 'ь'
            | 'һ'
            | 'і'
            | 'ј'
            | 'ѕ'
            | 'ԁ'
            | 'ԍ'
            | 'ԛ'
            | 'ԝ'
            | 'ӏ'
            | 'ү'
            | 'ɡ'
            | 'α'
            | 'ι'
            | 'κ'
            | 'ν'
            | 'ο'
            | 'ρ'
            | 'τ'
            | 'υ'
            | 'χ'
            | 'ϲ'
            | 'ϳ'
            | 'ε'
            | 'օ'
            | 'ս'
            | 'հ'
            | 'ո'
            | 'ց'
    )
}

/* Where the host of `url` is: after `://`, up to the path, query or
 * fragment, short of a port. None for an address with no host. */
pub fn host_span(url: &str) -> Option<(usize, usize)> {
    let start = url.find("://")? + 3;
    let rest = &url[start..];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let host_end = match authority.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) => h.len(),
        _ => authority.len(),
    };
    (host_end > 0).then_some((start, start + host_end))
}

/// Where the registrable domain of the host of `url` is in it: the one
/// label above its public suffix (cookie/site.rs), which says whose site
/// the page is; an address is its own. None for an address with no host.
pub fn domain_span(url: &str) -> Option<(usize, usize)> {
    let (start, end) = host_span(url)?;
    let host = &url[start..end];
    let site = crate::browser::cookie::site::site(host);
    let lower = host.to_ascii_lowercase();
    let at = lower.strip_suffix(site.as_str()).map_or(0, str::len);
    Some((start + at, end))
}

/// The part of address `url` shown at rest in room `fits` says it holds:
/// the whole when it fits, else without its scheme, else its host alone,
/// so the host, which says whose page it is, is never the part cut. The
/// host is the last to go: shown alone, past the room or not.
pub fn rest_span(url: &str, fits: impl Fn(&str) -> bool) -> (usize, usize) {
    let Some((start, end)) = host_span(url) else { return (0, url.len()) };
    [(0, url.len()), (start, url.len())]
        .into_iter()
        .find(|&(a, b)| fits(&url[a..b]))
        .unwrap_or((start, end))
}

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

//! The page a refused certificate is shown with, in plain words: what was
//! found, what it can mean, and that there is no way on to the site from
//! here. No certificate refusal offers to continue anyway, for any site.
//! A secure connection whose handshake or records did not hold together
//! has a page of its own, with the sentence its failure is said in.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::browser::fetch::tls_reason::clock;
use crate::browser::fetch::types::TlsWhy;
use crate::browser::tls13::CertProblem;

/// The last paragraph of every certificate page: why there is no button to
/// go on, and what the reader can do instead.
pub const NO_WAY_ON: &str = "This browser does not let you go on to a site whose certificate it \
could not check, so nobody in between can pass for the real one. You can try again later, or \
reach the site another way.";

/// The heading of a secure connection that could not be checked: what the
/// server sent did not read as a handshake or a record this browser can
/// open, so it cannot tell who answered.
pub const SECURITY_UNCHECKED: &str = "This site's security can't be checked";

/// A certificate page: its heading and its paragraphs, in order.
pub struct CertPage {
    pub heading: String,
    pub paragraphs: Vec<String>,
}

/// The page for a certificate refused on the way to `host`; `None` for a
/// refusal that is not about the certificate (the clock, TLS 1.2), which
/// keeps the page it has.
pub fn cert_page(why: TlsWhy, host: &str) -> Option<CertPage> {
    let (heading, found) = match why {
        TlsWhy::Cert(Some(CertProblem::Expired), now) => (
            "This site's certificate has expired",
            format!(
                "{host} showed a certificate that is no longer valid. A site renews its \
                 certificate before it runs out, so an old one can mean the site forgot to, or \
                 that someone else is answering for {host}. A wrong clock makes a good \
                 certificate look expired too: {}.",
                clock(now)
            ),
        ),
        TlsWhy::Cert(Some(CertProblem::NotYetValid), now) => (
            "This site's certificate is not valid yet",
            format!(
                "{host} showed a certificate whose time has not begun. That usually means this \
                 machine's clock is behind: {}.",
                clock(now)
            ),
        ),
        TlsWhy::Cert(Some(CertProblem::NameMismatch), _) => (
            "This certificate is for a different site",
            format!(
                "{host} showed a certificate made out to another name. The site may be set up \
                 wrongly, or someone else may be answering for {host}."
            ),
        ),
        TlsWhy::SelfSigned => (
            "This site vouches for itself",
            format!(
                "{host} showed a certificate it signed itself, with no authority to say it \
                 belongs to {host}. Anyone can make one, so this browser cannot tell the real \
                 site from someone in between."
            ),
        ),
        TlsWhy::Cert(Some(CertProblem::UnknownIssuer), _) => (
            "This site's certificate comes from an unknown authority",
            format!(
                "{host} showed a certificate from an authority that is not among those this \
                 browser trusts, so it cannot tell whether the certificate belongs to {host}."
            ),
        ),
        TlsWhy::Cert(Some(CertProblem::Unreadable), _) => (
            "This site's certificate could not be read",
            format!(
                "{host} sent a certificate this browser could not read, so it cannot tell who \
                 it is talking to."
            ),
        ),
        TlsWhy::Cert(None, _) => (
            "This site's certificate did not check out",
            format!(
                "The certificate {host} showed, or its signature on this connection, did not \
                 verify, so this browser cannot tell who it is talking to."
            ),
        ),
        TlsWhy::Clock(_) | TlsWhy::Tls12Only => return None,
    };
    Some(CertPage {
        heading: String::from(heading),
        paragraphs: Vec::from([found, String::from(NO_WAY_ON)]),
    })
}

/// The page for a fetch stopped with `code` because what the server sent
/// on the secure connection could not be read: a handshake that did not
/// complete, a record that did not open, a flight past its cap. `said` is
/// the sentence `words` gives the code. `None` for any other code, which
/// keeps the page it has.
pub fn security_page(code: &str, said: &str) -> Option<CertPage> {
    let unchecked =
        matches!(code, "tls handshake failed" | "tls record failed" | "tls flight too large");
    unchecked.then(|| CertPage {
        heading: String::from(SECURITY_UNCHECKED),
        paragraphs: Vec::from([String::from(said)]),
    })
}

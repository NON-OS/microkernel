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

//! A publish quote, made whole inside one call (ADR 0003): the publish key
//! of the developer key, PCR 8 and 9 read and quoted over the binding of
//! the head and that key, the quote judged, and the key flushed on every
//! path, a failed quote included. Nothing of the key outlives the call.

use super::error::AttestDocError;
use super::produce_quote::quote_pcrs;
use super::publish_binding::qualifying;
use super::publish_document::{PublishDoc, PUB_PCRS};
use crate::security::tpm::ak::publish_key::{create_publish, flush};

/// The document for the receipt whose head is `head`, published under
/// `app_key`. The caller computes the head from the receipt bytes it
/// copied in; this function never reads a head from a caller.
pub(crate) fn produce_publish(
    head: &[u8; 32],
    app_key: &[u8; 32],
) -> Result<PublishDoc, AttestDocError> {
    let key = create_publish(app_key).map_err(AttestDocError::Key)?;
    let quoted = quote_pcrs(key.handle, &qualifying(head, app_key), &PUB_PCRS);
    let ak_public = key.point;
    let flushed = flush(key).map_err(AttestDocError::Key);
    let quoted = quoted?;
    flushed?;
    Ok(PublishDoc {
        head: *head,
        app_key: *app_key,
        pcrs: quoted.pcrs,
        attest: quoted.attest,
        signature: quoted.signature,
        ak_public,
    })
}

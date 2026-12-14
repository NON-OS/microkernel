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

//! The publish key of ADR 0003: one primary of the owner hierarchy for one
//! developer key, made for one quote and flushed after it. Its handle and
//! point leave this file only inside `PublishKey`, and `flush` is the one
//! way to end it.

use alloc::vec::Vec;

use super::public::parse_public;
use super::publish_template::publish_template;
use crate::security::tpm::machine_key::consts::{
    TPM_CC_CREATE_PRIMARY, TPM_RH_OWNER, TPM_ST_SESSIONS,
};
use crate::security::tpm::machine_key::create::parse_create;
use crate::security::tpm::machine_key::flush::build_flush;
use crate::security::tpm::machine_key::primary::{create_with, current};
use crate::security::tpm::machine_key::run::run;
use crate::security::tpm::machine_key::wire::{checked, frame};
use crate::security::tpm::machine_key::KeyError;

/// A loaded publish key: the transient handle and the point the TPM made.
pub(crate) struct PublishKey {
    pub handle: u32,
    pub point: [u8; 64],
}

/// `TPM2_CreatePrimary` of the publish key of `app_key` under the owner,
/// authorised by `auth`: the empty password or a policy session.
pub(in crate::security::tpm) fn build_create_publish(app_key: &[u8; 32], auth: u32) -> Vec<u8> {
    let template = publish_template(app_key);
    let mut body = Vec::with_capacity(32 + template.len());
    body.extend_from_slice(&TPM_RH_OWNER.to_be_bytes());
    let mut area = [0u8; 9];
    area[..4].copy_from_slice(&auth.to_be_bytes());
    body.extend_from_slice(&(area.len() as u32).to_be_bytes());
    body.extend_from_slice(&area);
    // inSensitive: no auth value and no caller data, the TPM supplies the key.
    body.extend_from_slice(&[0, 4, 0, 0, 0, 0]);
    body.extend_from_slice(&template);
    // outsideInfo empty, creationPCR none: the key does not depend on the
    // boot state it is about to quote.
    body.extend_from_slice(&[0; 6]);
    frame(TPM_ST_SESSIONS, TPM_CC_CREATE_PRIMARY, &body)
}

/// Make the publish key of `app_key`. A point that is not of the template
/// flushes the handle before the refusal, so no path leaves it loaded.
pub(crate) fn create_publish(app_key: &[u8; 32]) -> Result<PublishKey, KeyError> {
    let parse = |resp: &[u8]| {
        let handle = parse_create(resp)?;
        match parse_public(resp) {
            Ok(point) => Ok(PublishKey { handle, point }),
            Err(e) => {
                let _ = run(&build_flush(handle));
                Err(KeyError::from(e))
            }
        }
    };
    create_with(current()?, |auth| build_create_publish(app_key, auth), parse)
}

/// End the key. The TPM forgets a transient object at reset as well; this
/// gives the slot back inside the call that made it.
pub(crate) fn flush(key: PublishKey) -> Result<(), KeyError> {
    checked(&run(&build_flush(key.handle))?).map(|_| ())
}

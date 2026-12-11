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
//! A proof bundle (§5): a receipt, then the attachments a stranger needs to
//! run every check with no network.

use alloc::vec::Vec;

use super::attachments::{attachment_head, split_attachments};
use super::files::{read_files, read_test_file, write_files, write_test_file, File};
use super::kind::Kind;
use crate::chain::Chain;
use crate::error::Error;
use crate::frame::split;
use crate::receipt::Receipt;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Attachments {
    pub elf: Option<Vec<u8>>,
    pub trailer: Option<Vec<u8>>,
    pub source: Option<Vec<File>>,
    pub test_files: Vec<File>,
    pub inferences: Vec<Vec<u8>>,
    pub events: Option<Vec<u8>>,
    pub proofs: Option<Vec<File>>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bundle {
    pub receipt: Receipt,
    pub attachments: Attachments,
}

impl Bundle {
    /// The bundle, and the chain over the bytes of its receipt.
    pub fn decode(bytes: &[u8]) -> Result<(Bundle, Chain), Error> {
        let f = split(bytes)?;
        let receipt = Receipt::of(&f)?;
        let mut a = Attachments::default();
        for raw in split_attachments(f.rest)? {
            let n = raw.kind.number();
            match raw.kind {
                Kind::Elf => a.elf = Some(raw.body.to_vec()),
                Kind::Trailer => a.trailer = Some(raw.body.to_vec()),
                Kind::Source => a.source = Some(read_files(raw.body, n)?),
                Kind::TestFile => {
                    let f = read_test_file(raw.body, n)?;
                    if a.test_files.iter().any(|t| t.path == f.path) {
                        return Err(Error::PathOrder { kind: n });
                    }
                    a.test_files.push(f);
                }
                Kind::Inference => a.inferences.push(raw.body.to_vec()),
                Kind::Events => a.events = Some(raw.body.to_vec()),
                Kind::Proofs => a.proofs = Some(read_files(raw.body, n)?),
            }
        }
        Ok((Bundle { receipt, attachments: a }, Chain::of(&f)))
    }

    /// The receipt, then each attachment in kind order.
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        let mut out = self.receipt.encode()?;
        let a = &self.attachments;
        let mut put = |kind: Kind, body: &[u8]| -> Result<(), Error> {
            out.extend_from_slice(&attachment_head(kind, body.len())?);
            out.extend_from_slice(body);
            Ok(())
        };
        if let Some(b) = &a.elf {
            put(Kind::Elf, b)?;
        }
        if let Some(b) = &a.trailer {
            put(Kind::Trailer, b)?;
        }
        if let Some(files) = &a.source {
            put(Kind::Source, &write_files(files, Kind::Source.number())?)?;
        }
        for (i, f) in a.test_files.iter().enumerate() {
            if a.test_files[..i].iter().any(|t| t.path == f.path) {
                return Err(Error::PathOrder { kind: Kind::TestFile.number() });
            }
            put(Kind::TestFile, &write_test_file(f, Kind::TestFile.number())?)?;
        }
        for b in &a.inferences {
            put(Kind::Inference, b)?;
        }
        if let Some(b) = &a.events {
            put(Kind::Events, b)?;
        }
        if let Some(files) = &a.proofs {
            put(Kind::Proofs, &write_files(files, Kind::Proofs.number())?)?;
        }
        Ok(out)
    }
}

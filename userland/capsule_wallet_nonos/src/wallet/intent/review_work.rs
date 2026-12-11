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

/*
 * Review rows for the work calls: a listing and the Statement of its machine,
 * and the registration of a machine. Every value the contract will act on is
 * shown whole; the signature and the quote are named by size, as the
 * person cannot judge their bytes.
 */

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use nonos_marketplace_abi::Keccak;

use super::call::Publisher;
use super::review_bond::Rows;
use super::text::{addr_text, hex};

fn kind_name(kind: u8) -> &'static str {
    match kind {
        1 => "an app",
        2 => "a skill pack",
        3 => "a model pack",
        _ => "a service",
    }
}

fn price_name(model: u8) -> &'static str {
    match model {
        0 => "free",
        1 => "paid once",
        2 => "pay per use",
        _ => "escrowed until delivery",
    }
}

fn iommu(enforcing: bool, unconfined: u32, identity: u32) -> String {
    let state = if enforcing { "enforcing" } else { "not enforcing" };
    format!("{state}, {unconfined} unconfined mappings, {identity} devices reaching all memory")
}

pub fn work_rows(p: &Publisher, k: &impl Keccak, nox: fn(u128) -> String) -> Option<Rows> {
    let s = |t: &str| t.to_string();
    Some(match p {
        Publisher::List { listing: l, statement: st, .. } => Vec::from([
            ("action", format!("list {} on the market", kind_name(l.kind))),
            ("price", format!("{} NOX, {}", nox(l.price), price_name(l.price_model))),
            ("unit", hex(&l.unit)),
            ("paid to", addr_text(k, &l.payout)),
            ("sealed tests", hex(&l.content_hash)),
            ("score claim", hex(&l.claim_hash)),
            ("bond locked behind it", format!("{} NOX", nox(l.stake))),
            ("machine", hex(&st.machine_id)),
            ("release it runs", hex(&st.release)),
            ("signed by", s("this machine's key, slashable if it lies")),
        ]),
        Publisher::Register { registration: r, posture: p, quote, amount, enrol_proof, .. } => {
            Vec::from([
                ("action", s("register this machine and bond NOX behind it")),
                ("bond", format!("{} NOX, withdrawable 21 days after exit", nox(*amount))),
                ("machine", hex(&r.machine_id(k))),
                ("image it boots", hex(&r.image)),
                ("release anchor", hex(&r.anchor_id)),
                ("signs as", addr_text(k, &r.operator)),
                ("bond returns to", addr_text(k, &r.owner)),
                (
                    "TPM evidence",
                    format!("a {}-byte quote, {} proof steps", quote.len(), enrol_proof.len()),
                ),
                ("capsules running", hex(&p.registry_root)),
                ("release set", hex(&p.release_set)),
                ("IOMMU", iommu(p.dma_enforcing, p.unconfined_grants, p.identity_devices)),
            ])
        }
        _ => return None,
    })
}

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

//! The EPYC generations, their pinned keys and their TCB layout. The ARK,
//! ASK and ASVK are the certificates the AMD Key Distribution Service serves
//! (kdsintf.amd.com, `/vcek/v1/{product}/cert_chain` and
//! `/vlek/v1/{product}/cert_chain`), kept here as DER. The client trusts
//! these bytes and nothing it is sent.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Product {
    Milan,
    Genoa,
    Turin,
}

pub const PRODUCTS: [Product; 3] = [Product::Milan, Product::Genoa, Product::Turin];

/// One TCB, by component. `fmc` exists on Turin alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tcb {
    pub fmc: u8,
    pub boot_loader: u8,
    pub tee: u8,
    pub snp: u8,
    pub microcode: u8,
}

impl Tcb {
    /// Whether every component is at least those of `min`.
    pub fn at_least(&self, min: &Tcb) -> bool {
        self.fmc >= min.fmc
            && self.boot_loader >= min.boot_loader
            && self.tee >= min.tee
            && self.snp >= min.snp
            && self.microcode >= min.microcode
    }
}

impl Product {
    /// The AMD Root Key, self-signed.
    pub fn ark(self) -> &'static [u8] {
        match self {
            Product::Milan => include_bytes!("../../roots/snp/milan/ark.der"),
            Product::Genoa => include_bytes!("../../roots/snp/genoa/ark.der"),
            Product::Turin => include_bytes!("../../roots/snp/turin/ark.der"),
        }
    }

    /// The AMD SEV Key, which signs every VCEK of this generation.
    pub fn ask(self) -> &'static [u8] {
        match self {
            Product::Milan => include_bytes!("../../roots/snp/milan/ask.der"),
            Product::Genoa => include_bytes!("../../roots/snp/genoa/ask.der"),
            Product::Turin => include_bytes!("../../roots/snp/turin/ask.der"),
        }
    }

    /// The AMD SEV VLEK Key, which signs every VLEK of this generation.
    pub fn asvk(self) -> &'static [u8] {
        match self {
            Product::Milan => include_bytes!("../../roots/snp/milan/asvk.der"),
            Product::Genoa => include_bytes!("../../roots/snp/genoa/asvk.der"),
            Product::Turin => include_bytes!("../../roots/snp/turin/asvk.der"),
        }
    }

    /// The bytes of the chip id the VCEK hwID extension carries: all 64
    /// on Milan and Genoa, the first 8 on Turin, whose other 56 are zero.
    pub fn hwid_len(self) -> usize {
        match self {
            Product::Turin => 8,
            _ => 64,
        }
    }

    /// A TCB_VERSION (56860, table 3; for Turin, 57230, 2.1).
    pub fn tcb(self, v: u64) -> Tcb {
        let b = v.to_le_bytes();
        match self {
            Product::Turin => {
                Tcb { fmc: b[0], boot_loader: b[1], tee: b[2], snp: b[3], microcode: b[7] }
            }
            _ => Tcb { fmc: 0, boot_loader: b[0], tee: b[1], snp: b[6], microcode: b[7] },
        }
    }

    /// The bytes of a TCB_VERSION a generation leaves reserved, as a mask;
    /// a report with any of them set is refused.
    pub fn tcb_reserved(self) -> u64 {
        match self {
            Product::Turin => 0x00ff_ffff_0000_0000,
            _ => 0x0000_ffff_ffff_0000,
        }
    }
}

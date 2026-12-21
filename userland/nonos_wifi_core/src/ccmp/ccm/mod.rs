// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! AES-CCM as CCMP uses it: the counter-mode keystream, and decryption
//! with its MIC checked.

mod apply_ctr;
mod ccm_decrypt;
mod m;
use super::aes::Aes128;
pub use apply_ctr::*;
pub use ccm_decrypt::*;
use m::*;

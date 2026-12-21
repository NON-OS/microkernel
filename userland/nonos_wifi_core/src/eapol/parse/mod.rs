// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! EAPOL frames read from the wire, and the EAPOL-Key body inside them.

mod eapol_type_key;
mod frame;
pub use eapol_type_key::*;
pub use frame::*;

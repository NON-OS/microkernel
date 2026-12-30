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
//! The small enumerations the bodies carry as u32, each refusing a value
//! abi/engine.toml does not define.

use crate::WireError;

macro_rules! wire_enum {
    ($(#[$doc:meta])* $name:ident { $($variant:ident = $value:expr),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u32)]
        pub enum $name {
            $($variant = $value),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn from_u32(v: u32) -> Result<$name, WireError> {
                $name::ALL.iter().copied().find(|e| *e as u32 == v).ok_or(WireError::BadValue)
            }
        }
    };
}

wire_enum!(
    /// When a session is served relative to the waves.
    Priority { Interactive = 0, Wave = 1, Background = 2 }
);

wire_enum!(
    /// Whether the tokens of a session are promised identical across machines of one class.
    Mode { Fast = 0, Deterministic = 1 }
);

wire_enum!(
    /// The kernel set a token was computed with.
    CpuClass {
        Scalar = 0,
        X86V2 = 1,
        X86V3 = 2,
        X86Avx512 = 3,
        X86Vnni = 4,
        X86Amx = 5,
        ArmNeon = 16,
        ArmDot = 17,
        ArmSme = 18,
        Wasm128 = 32,
    }
);

wire_enum!(
    /// Bits per value of the KV cache of a session.
    KvBits { Q4 = 4, Q8 = 8, F16 = 16 }
);

wire_enum!(
    /// Where a request stands, as poll and the receipt report it.
    EndState { Running = 0, Length = 1, Stop = 2, Cancelled = 3, Context = 4, Memory = 5 }
);

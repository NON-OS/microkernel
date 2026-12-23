// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The ceiling of the region (adr/0024, format, "The budget"), here so the
//! packer that refuses a region past it and the installer that sizes the
//! partition to it read one number.

/// Bytes the `NONOS-TOOLS` partition may take, the list included. An
/// installed region is sized to it, so raising it means a new install.
pub const REGION_CEILING: u64 = 6144 << 20;

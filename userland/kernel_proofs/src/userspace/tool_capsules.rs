// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The release strip of a tool start
//! (src/userspace/tool_capsules/release_strip.rs), at the path the kernel
//! gives it, so the mask of the install words (sign_mask.rs), mounted outside
//! the test build, names it as the kernel does, and the strip tests of
//! dev_serial read the same copy.

#[path = "../../../../src/userspace/tool_capsules/release_strip.rs"]
pub mod release_strip;

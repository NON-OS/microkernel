// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The unified memory API exposes the subsystem initializer.

const SYSTEM: &str = include_str!("../../../src/memory/unified/system.rs");
const UNIFIED: &str = include_str!("../../../src/memory/unified/mod.rs");
const MEMORY: &str = include_str!("../../../src/memory/mod.rs");

#[test]
fn the_unified_memory_api_excludes_the_unused_integrity_wrapper() {
    for source in [SYSTEM, UNIFIED, MEMORY] {
        assert!(!source.contains("verify_all_memory_integrity"));
        assert!(source.contains("init_all_memory_subsystems"));
    }
}

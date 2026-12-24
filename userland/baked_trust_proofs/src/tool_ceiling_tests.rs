// NONOS Operating System (AGPL-3.0-or-later)
//! The ceiling the build holds a start table to is the one the kernel
//! holds a start to: the same five caps, at the bits the kernel gives them.

use crate::starts_rule::CEILING;

const KERNEL: &str = include_str!("../../../src/security/local_build/tool_ceiling.rs");
const DEFS: &str = include_str!("../../../src/capabilities/types/defs.rs");

/// The bit of `cap` as src/capabilities/types/defs.rs declares it.
fn bit(cap: &str) -> u64 {
    let line = DEFS.lines().find(|l| l.trim().starts_with(&format!("{cap} = 1 << ")));
    let shift = line.and_then(|l| l.trim().trim_end_matches(',').rsplit(' ').next());
    1u64 << shift.and_then(|s| s.parse::<u32>().ok()).unwrap_or_else(|| panic!("no {cap}"))
}

#[test]
fn the_build_ceiling_is_the_kernel_ceiling() {
    let body = &KERNEL[KERNEL.find("pub const TOOLCHAIN_CEILING").expect("ceiling")..];
    let body = &body[..body.find(';').expect("end")];
    let named: Vec<&str> =
        body.split("Capability::").skip(1).map(|s| s.split('.').next().expect("name")).collect();
    assert_eq!(named, ["CoreExec", "IPC", "Memory", "FileSystem", "Crypto"]);
    assert_eq!(named.iter().map(|c| bit(c)).fold(0, |a, b| a | b), CEILING);
}

#[test]
fn the_ceiling_holds_none_of_the_caps_no_start_rule_covers() {
    for cap in ["SpawnWindow", "AppInstall", "ProcessSpawn", "Network", "LocalSign", "ForeignExec"]
    {
        assert_eq!(bit(cap) & CEILING, 0, "{cap}");
    }
}

/// The value of `const <name>: <type> = a * b * ...;` in `src`.
fn product(src: &str, name: &str) -> u64 {
    let line = src.lines().find(|l| l.contains(&format!("const {name}: "))).expect(name);
    let expr = line.split('=').nth(1).expect("a value").trim().trim_end_matches(';');
    expr.split('*').map(|f| f.trim().parse::<u64>().expect("a number")).product()
}

#[test]
fn the_start_row_bound_is_the_broker_class_of_the_route() {
    // The build holds a row to the bound of the bundle crate; the route
    // stages it in the broker class, so a lower class would refuse it.
    let route = include_str!("../../../src/syscall/microkernel/capsule_load/stage_bounds.rs");
    let rows = include_str!("../../nonos_toolchain_bundle/src/start_row.rs");
    assert_eq!(product(route, "IMAGE_BYTES_MAX"), product(rows, "START_IMAGE_MAX"));
}

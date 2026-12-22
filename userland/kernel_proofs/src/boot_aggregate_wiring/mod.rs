// NONOS Operating System (AGPL-3.0-or-later)
//! How the boot aggregate is wired, read from the sources as they stand: the
//! check runs before init is created, the build stages its table with the
//! rest of the trust set, and the build stops on an aggregate or root that is
//! absent or malformed (build_boot_aggregate.rs, mounted here).

#[path = "../../../../build_boot_aggregate.rs"]
mod build_boot_aggregate;

const MAIN: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_main.rs");
const BUILD: &str = include_str!("../../../../build.rs");
const STAGE: &str = include_str!("../../../../build_trust_stage.rs");
const RUN: &str = include_str!("../../../../src/security/boot_aggregate/run.rs");
const UPTIME: &str = include_str!("../../../../src/sys/timer/uptime.rs");
const MODULE: &str = include_str!("../../../../src/security/boot_aggregate/mod.rs");

fn at(text: &str, what: &str) -> usize {
    text.find(what).unwrap_or_else(|| panic!("{what} is not where it was"))
}

#[test]
fn the_check_runs_once_before_init_is_created() {
    let call = "crate::security::boot_aggregate::before_init();";
    assert_eq!(MAIN.matches(call).count(), 1, "the check is called once");
    assert!(at(MAIN, call) < at(MAIN, "create_process(\"init\""), "before init exists");
    assert!(at(MAIN, call) < at(MAIN, "run_init()"));
    // It checks the set built in, and only a blobs kernel, which links its
    // capsule pieces after the compile, goes on unproven, saying so.
    assert!(RUN.contains("run_with(MANIFESTS, AGGREGATE, ROOT, &mut clock)"));
    assert!(RUN.contains("uptime::uptime_us;") && UPTIME.contains("pub fn uptime_us() -> u64 {"));
    let gate = r#"all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs"))"#;
    assert!(MODULE.contains(&format!("#[cfg({gate})]\n    let (verdict, taken) = run::run();")));
    assert!(MODULE.contains("\"Capsule pieces linked after the compile: no boot aggregate\""));
}

#[test]
fn the_build_stages_the_table_with_the_trust_set() {
    assert!(
        at(BUILD, "declare_baked_trust()") < at(BUILD, "build_trust_stage::stage_all(&trust);")
    );
    assert_eq!(BUILD.matches("stage_all(").count(), 1);
    assert!(!BUILD.contains("build_boot_aggregate::stage("), "staged once, through stage_all");
    let all = &STAGE[at(STAGE, "pub(crate) fn stage_all(trust: &Path) {")..];
    let body = &all[..at(all, "\n}")];
    let order = ["stage_image_capability_ceiling(trust);", "stage_device_policy_key(trust);"];
    assert!(at(body, order[0]) < at(body, order[1]));
    assert!(at(body, order[1]) < at(body, "crate::build_boot_aggregate::stage(trust);"));
}

fn dir(blob: &[u8], root: &[u8]) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("nonos-agg-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("aggregate.bin"), blob).unwrap();
    std::fs::write(d.join("aggregate.root"), root).unwrap();
    d
}

fn stops(blob: &[u8], root: &[u8]) -> bool {
    let d = dir(blob, root);
    std::panic::catch_unwind(|| build_boot_aggregate::named(&d)).is_err()
}

#[test]
fn the_build_stops_on_an_aggregate_or_root_that_is_absent_or_malformed() {
    // stage itself reads cargo's environment; the build script runs it.
    let _ = build_boot_aggregate::stage;
    let blob = [b"NZKAGGR1".as_slice(), &[0u8; 40]].concat();
    let root = [7u8; 32];
    assert_eq!(build_boot_aggregate::named(&dir(&blob, &root)).1, root);
    assert!(stops(b"", &root), "an empty blob");
    assert!(stops(&blob[..18], &root), "a blob shorter than a header");
    assert!(stops(&[b"XZKAGGR1".as_slice(), &[0u8; 40]].concat(), &root), "a foreign magic");
    assert!(stops(&blob, &root[..31]), "a short root");
    let mut lane = root;
    lane[8..16].copy_from_slice(&0xFFFF_FFFF_0000_0001u64.to_le_bytes());
    assert!(stops(&blob, &lane), "a lane past the field");
    let none = std::env::temp_dir().join(format!("nonos-agg-none-{}", std::process::id()));
    assert!(std::panic::catch_unwind(|| build_boot_aggregate::named(&none)).is_err());
}

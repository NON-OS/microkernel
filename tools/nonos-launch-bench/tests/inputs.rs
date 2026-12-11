// NONOS Operating System (AGPL-3.0-or-later)
//! Check that an absent capsule set stops the benchmark before any timing.

use std::{io, path::PathBuf, process::Command};

#[test]
fn missing_inputs_stop_the_host_benchmark() -> io::Result<()> {
    let absent = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/absent-capsules");
    let output = Command::new(env!("CARGO_BIN_EXE_nonos-launch-bench")).arg(&absent).output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("nonos_trust_anchor.policy.bin"));
    Ok(())
}

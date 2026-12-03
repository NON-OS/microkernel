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

// The enrolled kernel measurement root the pre-jump self-attestation checks
// against. Every build but a dev one must say what it trusts, so a missing or
// zero root is a hard build error rather than a silent zero. A dev build may
// leave it unset and still compile, but the loader it makes boots nothing: a
// zero root admits no kernel, and a kernel that does not self-attest is
// refused in every mode (handle_failed_attestation), signature or not.
fn generate_kernel_attest_root() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    let dest = Path::new(&out_dir).join("kernel_attest_root.rs");
    let gate_on = !dev_mode();
    let root: [u8; 32] = match env::var("NONOS_KERNEL_ATTEST_ROOT") {
        Ok(path) if !path.trim().is_empty() => {
            println!("cargo:rerun-if-changed={path}");
            let bytes = fs::read(&path).unwrap_or_else(|e| {
                panic!("cannot read NONOS_KERNEL_ATTEST_ROOT at {path}: {e}")
            });
            if bytes.len() != 32 {
                panic!("NONOS_KERNEL_ATTEST_ROOT must be 32 bytes, got {}", bytes.len());
            }
            if gate_on && bytes == [0u8; 32] {
                panic!("NONOS_KERNEL_ATTEST_ROOT is all zeroes; enroll the kernel first");
            }
            bytes.try_into().expect("32-byte root")
        }
        _ if gate_on => panic!(
            "NONOS_KERNEL_ATTEST_ROOT is not set; enroll the kernel and point it at the 32-byte root"
        ),
        _ => [0u8; 32],
    };
    let fp = blake3::hash(&root);
    let fp_hex = fp.as_bytes().iter().take(8).map(|b| format!("{:02x}", b)).collect::<String>();
    if gate_on {
        eprintln!("NONOS kernel attest root fingerprint: {fp_hex}");
    }
    let body = root.iter().map(u8::to_string).collect::<Vec<_>>().join(", ");
    fs::write(&dest, format!("pub static KERNEL_ATTEST_ROOT: [u8; 32] = [{body}];\n"))
        .expect("write kernel_attest_root.rs");
}

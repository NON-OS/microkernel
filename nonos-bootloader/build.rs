use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_trust.rs");
    println!("cargo:rerun-if-changed=build_trust");
    println!("cargo:rerun-if-changed=src/");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-env-changed=NONOS_SIGNING_KEY");
    println!("cargo:rerun-if-env-changed=NONOS_MLDSA65_PUBKEY");
    println!("cargo:rerun-if-env-changed=NONOS_TRUST_ANCHOR_PUBKEY");
    println!("cargo:rerun-if-env-changed=NONOS_KERNEL_ATTEST_ROOT");
    println!("cargo:rerun-if-env-changed=NONOS_GOP_PREF");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    println!("cargo:rerun-if-changed=boot-splash.png");

    generate_keys();
    generate_kernel_attest_root();
    stage_device_policy_key();
    configure_uefi();
    configure_optimization();
    configure_crypto();
    compile_mldsa65();
    configure_security();
    embed_build_info();
}

// The trust anchors the loader is built with: its signing keys and the
// the attestation root of kernel. In their own file, so that every loader of the
// NONOS kernel is built against the same ones by the same code.
include!("build_trust.rs");

// Reproducible build timestamp. SOURCE_DATE_EPOCH is the de-facto
// standard env var for reproducible builds; the Makefile pins it
// to the latest git commit time. The SystemTime fallback only
// fires for ad-hoc builds outside the make pipeline; production
// builds set SOURCE_DATE_EPOCH explicitly.
fn build_timestamp_secs() -> u64 {
    if let Ok(s) = env::var("SOURCE_DATE_EPOCH") {
        if let Ok(v) = s.parse::<u64>() {
            return v;
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn cargo_feature(name: &str) -> bool {
    env::var_os(format!("CARGO_FEATURE_{name}")).is_some()
}

fn production_mode() -> bool {
    cargo_feature("PRODUCTION") || cargo_feature("HARDENED_PRODUCTION") || cargo_feature("HARDENED")
}

fn dev_mode() -> bool {
    cargo_feature("DEV_QEMU") || cargo_feature("DEV_MODE")
}

fn build_mode_name() -> &'static str {
    if production_mode() {
        "production"
    } else if dev_mode() {
        "dev-qemu"
    } else {
        "standard"
    }
}

// The P-256 policy key of the release, 64 bytes (x || y), staged into this crate
// own OUT_DIR for policy_key.rs include_bytes!. Mirrors the kernel crate
// build_trust_stage::stage_device_policy_key (repo-root build.rs) exactly,
// since this crate lives one directory below the trust set, not alongside it.
fn stage_device_policy_key() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    println!("cargo:rerun-if-env-changed=NONOS_DEVICE_POLICY_PUBKEY");
    let named = env::var_os("NONOS_DEVICE_POLICY_PUBKEY").map(PathBuf::from);
    let src = named
        .clone()
        .unwrap_or_else(|| PathBuf::from("../nonos-data/trust/policy/device_policy_p256.pub"));
    println!("cargo:rerun-if-changed={}", src.display());
    let dst = Path::new(&out_dir).join("device_policy_p256.pub");
    let bytes = match fs::read(&src) {
        Ok(b) if b.len() == 64 => b,
        Ok(b) => panic!("{} must be 64 bytes (x || y), got {}", src.display(), b.len()),
        Err(_) if named.is_some() => panic!("{} cannot be read", src.display()),
        Err(_) => vec![0u8; 64],
    };
    fs::write(&dst, bytes).expect("stage device policy key");
}

fn configure_uefi() {
    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("uefi") {
        return;
    }
    println!("cargo:rustc-link-arg=-nostdlib");
    println!("cargo:rustc-link-arg=-zmax-page-size=0x1000");
    println!("cargo:rustc-link-arg=-static");
    println!("cargo:rustc-link-arg=--gc-sections");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:EFI_APPLICATION");
    println!("cargo:rustc-link-arg=/ENTRY:efi_main");
    println!("cargo:rustc-link-arg=/MERGE:.rdata=.data");
}

fn configure_optimization() {
    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("uefi") {
        return;
    }
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    if profile == "release" {
        println!("cargo:rustc-env=CARGO_CFG_LTO=fat");
        println!("cargo:rustc-link-arg=-Os");
        println!("cargo:rustc-link-arg=--strip-all");
        println!("cargo:rustc-link-arg=-z,relro");
        println!("cargo:rustc-link-arg=-z,now");
        println!("cargo:rustc-link-arg=-z,noexecstack");
    }
}

fn configure_crypto() {
    if cfg!(feature = "efi-rng") {
        println!("cargo:rustc-cfg=feature=\"hardware_rng\"");
        println!("cargo:rustc-env=NONOS_HW_RNG=1");
    }
    println!("cargo:rustc-cfg=blake3_no_sse2");
    println!("cargo:rustc-cfg=blake3_no_sse41");
    println!("cargo:rustc-cfg=blake3_no_avx2");
    println!("cargo:rustc-cfg=blake3_no_avx512");
}

fn compile_mldsa65() {
    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("uefi") {
        return;
    }
    let mldsa = "../third_party/pqclean/crypto_sign/ml-dsa-65/clean";
    let common = "../third_party/pqclean/common";
    let mut build = cc::Build::new();
    build.compiler("clang");
    build.flag("-target");
    build.flag(format!("{}-unknown-windows", env::var("CARGO_CFG_TARGET_ARCH").unwrap()));
    // read_dir yields entries in the order of the filesystem, which differs between
    // machines; sort so the C sources are added, compiled and archived in the
    // same order everywhere and the bytes do not depend on the host.
    let mut mldsa_sources: Vec<_> = fs::read_dir(mldsa)
        .expect("cannot read ML-DSA-65 source directory")
        .map(|entry| entry.expect("bad ML-DSA-65 source entry").path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("c"))
        .collect();
    mldsa_sources.sort();
    for path in mldsa_sources {
        build.file(path);
    }
    build.file(format!("{common}/fips202.c"));
    build.file("src/crypto/mldsa65/chkstk.c");
    build.file("src/crypto/mldsa65/uefi_alloc.c");
    build.file("src/crypto/mldsa65/randombytes.c");
    build.file("src/crypto/mldsa65/mem.c");
    build.include("src/crypto/mldsa65/pqclean_shim");
    build.include(mldsa);
    build.include(common);
    build.flag_if_supported("-ffreestanding");
    build.flag_if_supported("-fno-stack-protector");
    build.flag_if_supported("-mno-stack-arg-probe");
    build.flag_if_supported("-ffunction-sections");
    build.flag_if_supported("-fdata-sections");
    build.compile("nonos_boot_mldsa65");
}

fn configure_security() {
    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("uefi") {
        return;
    }
    if cfg!(feature = "nonos-cet") {
        println!("cargo:rustc-link-arg=-fcf-protection=full");
        println!("cargo:rustc-env=NONOS_CET_ENABLED=1");
    }
    println!("cargo:rustc-link-arg=-fstack-protector-strong");
    println!("cargo:rustc-link-arg=-fpie");
    println!("cargo:rustc-link-arg=/DYNAMICBASE");
    println!("cargo:rustc-link-arg=/HIGHENTROPYVA");
    println!("cargo:rustc-link-arg=/NXCOMPAT");
}

fn embed_build_info() {
    let build_time = format!("{}", build_timestamp_secs());

    println!("cargo:rustc-env=NONOS_BUILD_TIME={build_time}");

    if let Ok(output) =
        std::process::Command::new("git").args(["rev-parse", "--short", "HEAD"]).output()
    {
        let commit = String::from_utf8_lossy(&output.stdout).trim().to_string();
        println!("cargo:rustc-env=NONOS_GIT_COMMIT={commit}");
    } else {
        println!("cargo:rustc-env=NONOS_GIT_COMMIT=unknown");
    }

    let rustc_version = std::process::Command::new("rustc")
        .arg("--version")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    println!("cargo:rustc-env=NONOS_RUSTC_VERSION={rustc_version}");
    println!("cargo:rustc-env=NONOS_BOOTLOADER_NAME=NONOS Bootloader");
    println!("cargo:rustc-env=NONOS_BOOTLOADER_VERSION=1.0.0");
    println!("cargo:rustc-env=NONOS_BOOT_BUILD_MODE={}", build_mode_name());
}

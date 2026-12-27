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

//! The release root of the boot aggregate, in two commands for the holder of
//! the release keys, who signs nothing here:
//!
//! - `aggregate-root bytes` writes the 136 bytes to sign: the domain, the
//!   epoch of the trust anchor, the BLAKE3 of the kernel ELF as built, the
//!   program set of the manifests it carries and the aggregate root
//!   (src/security/boot_aggregate/signed.rs).
//! - `aggregate-root install` takes those bytes and the detached Ed25519 and
//!   ML-DSA-65 signatures over them, makes every field again from the same
//!   inputs, checks both signatures against the trust anchor's keys, and
//!   writes the signed slot into the kernel ELF, where the kernel judges it
//!   at boot and the loader's kernel signature, made after, covers it.
//!
//! `aggregate-root sign` makes the two detached signatures from the seeds of
//! the trust anchor, on the machine that holds them; it never prints a key.
//!
//! A release names the key manifest the release publishes; a trust anchor
//! other than the one it lists is a development key and is refused.

use std::fmt;
use std::path::Path;

use nonos_capsule_sign::algs::ed25519::Ed25519;
use nonos_capsule_sign::algs::mldsa65::MlDsa65;
use nonos_capsule_sign::algs::{AlgId, Signer, Verifier};
use nonos_capsule_sign::keys::{pub_file, read_seed};
use nonos_capsule_sign::verify::decode::decode_trust_anchor_policy;

use crate::aggregate::signed::{self, Record, RECORD_LEN, SLOT_LEN, UNSIGNED};
use crate::aggregate::{check, manifests};

/// Where a trust set keeps its anchor policy.
pub const POLICY: &str = "policy/nonos_trust_anchor.policy.bin";

/// Why a step refused; each says what to do in one sentence.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Read(String),
    NotElf,
    NoSlot,
    Slots(usize),
    Root,
    Set,
    Epoch,
    Kernel,
    Record,
    Missing(&'static str, String),
    Length(&'static str, usize),
    WrongKey(&'static str),
    DevKey,
    Policy(String),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(why) => write!(f, "{why}"),
            Self::NotElf => write!(f, "the kernel named is not an ELF file"),
            Self::NoSlot => write!(
                f,
                "the kernel carries no unsigned aggregate slot: it was built without nonos-boot-aggregate \
                 and nonos-release, or a root is already installed in it"
            ),
            Self::Slots(n) => write!(f, "the kernel holds {n} unsigned aggregate slots; it must hold exactly one"),
            Self::Root => write!(f, "the bytes signed name another aggregate root than the one this kernel is built with"),
            Self::Set => write!(f, "the bytes signed name other capsule manifests than this trust set holds"),
            Self::Epoch => write!(f, "the bytes signed are for another epoch than the trust anchor's"),
            Self::Kernel => write!(f, "the bytes signed name another kernel than the ELF named; sign the bytes of this one"),
            Self::Record => write!(f, "the file of bytes signed is not a record aggregate-root bytes writes"),
            Self::Missing(alg, path) => write!(f, "no {alg} signature at {path}: both signatures are required"),
            Self::Length(alg, n) => write!(f, "the {alg} signature is {n} bytes, not a detached {alg} signature"),
            Self::WrongKey(alg) => write!(f, "the {alg} signature is not by a key of this trust anchor"),
            Self::DevKey => write!(
                f,
                "the trust anchor of this trust set is not the one the release publishes: a development key \
                 never signs a release"
            ),
            Self::Policy(why) => write!(f, "the trust anchor policy: {why}"),
        }
    }
}

fn read(path: &Path) -> Result<Vec<u8>, Refusal> {
    std::fs::read(path).map_err(|e| Refusal::Read(format!("{}: {e}", path.display())))
}

/// The epoch and keys of the trust anchor of `trust`.
pub struct Anchor {
    pub epoch: u64,
    pub ed25519: Vec<Vec<u8>>,
    pub mldsa65: Vec<Vec<u8>>,
}

pub fn anchor(trust: &Path) -> Result<Anchor, Refusal> {
    let p = decode_trust_anchor_policy(&read(&trust.join(POLICY))?)
        .map_err(|e| Refusal::Policy(e.to_string()))?;
    let keys =
        |alg| p.keys.iter().filter(|k| k.alg == alg).map(|k| k.pubkey.clone()).collect::<Vec<_>>();
    Ok(Anchor { epoch: p.epoch, ed25519: keys(AlgId::Ed25519), mldsa65: keys(AlgId::MlDsa65) })
}

/// Where the one unsigned slot of `elf` starts: its mark followed by zeros.
pub fn slot_at(elf: &[u8]) -> Result<usize, Refusal> {
    if !elf.starts_with(b"\x7fELF") {
        return Err(Refusal::NotElf);
    }
    let at: Vec<usize> = elf
        .windows(UNSIGNED.len())
        .enumerate()
        .filter(|(i, w)| {
            *w == UNSIGNED
                && elf
                    .get(i + UNSIGNED.len()..i + SLOT_LEN)
                    .is_some_and(|r| r.iter().all(|&b| b == 0))
        })
        .map(|(i, _)| i)
        .collect();
    match at.as_slice() {
        [] => Err(Refusal::NoSlot),
        [one] => Ok(*one),
        many => Err(Refusal::Slots(many.len())),
    }
}

/// The program set of the manifests of `trust`, as the kernel makes it.
pub fn program_set(trust: &Path) -> [u8; 32] {
    let all = manifests(trust);
    let refs: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
    let mut h = blake3::Hasher::new();
    signed::set_input(&check::measure_manifests(&refs), &mut |b| {
        h.update(b);
    });
    *h.finalize().as_bytes()
}

/// The record for the kernel ELF `elf`, built with the aggregate in
/// `aggregate` over the manifests of `trust`, under its trust anchor.
pub fn record(aggregate: &Path, trust: &Path, elf: &[u8]) -> Result<Record, Refusal> {
    slot_at(elf)?;
    let root: [u8; 32] = read(&aggregate.join("aggregate.root"))?.try_into().map_err(|_| {
        Refusal::Read(format!("{}: a root is 32 bytes", aggregate.join("aggregate.root").display()))
    })?;
    Ok(Record {
        epoch: anchor(trust)?.epoch,
        kernel: *blake3::hash(elf).as_bytes(),
        set: program_set(trust),
        root,
    })
}

/// Each anchor key of `trust` is one `published` lists, by the sha256 of its
/// public key file, header and key, as the manifest lists every key:
/// published is the key-manifest.json the release publishes.
pub fn published(trust: &Path, published: &Path) -> Result<(), Refusal> {
    use sha2::{Digest, Sha256};
    let listed = String::from_utf8(read(published)?)
        .map_err(|_| Refusal::Policy("the key manifest is not text".into()))?;
    let a = anchor(trust)?;
    let files = |alg, keys: &[Vec<u8>]| keys.iter().map(|k| pub_file(alg, k)).collect::<Vec<_>>();
    let mut keys = files(AlgId::Ed25519, &a.ed25519);
    keys.extend(files(AlgId::MlDsa65, &a.mldsa65));
    if keys.is_empty() {
        return Err(Refusal::DevKey);
    }
    for k in keys {
        let hex: String = Sha256::digest(k).iter().map(|b| format!("{b:02x}")).collect();
        if !listed.contains(&format!("\"{hex}\"")) {
            return Err(Refusal::DevKey);
        }
    }
    Ok(())
}

/// The slot `install` would write: the record checked field by field against
/// the one made again here, then both signatures against the anchor.
pub fn signed_slot(
    want: &Record,
    anchor: &Anchor,
    bytes: &[u8],
    ed: &[u8],
    ml: &[u8],
) -> Result<[u8; SLOT_LEN], Refusal> {
    let bytes: &[u8; RECORD_LEN] = bytes.try_into().map_err(|_| Refusal::Record)?;
    let got = signed::decode(bytes).ok_or(Refusal::Record)?;
    if got.root != want.root {
        return Err(Refusal::Root);
    }
    if got.set != want.set {
        return Err(Refusal::Set);
    }
    if got.epoch != want.epoch {
        return Err(Refusal::Epoch);
    }
    if got.kernel != want.kernel {
        return Err(Refusal::Kernel);
    }
    if ed.len() != signed::ED25519_SIG_LEN {
        return Err(Refusal::Length("Ed25519", ed.len()));
    }
    if ml.len() != signed::MLDSA65_SIG_LEN {
        return Err(Refusal::Length("ML-DSA-65", ml.len()));
    }
    if !anchor.ed25519.iter().any(|k| matches!(Ed25519::verify(k, bytes, ed), Ok(true))) {
        return Err(Refusal::WrongKey("Ed25519"));
    }
    if !anchor.mldsa65.iter().any(|k| matches!(MlDsa65::verify(k, bytes, ml), Ok(true))) {
        return Err(Refusal::WrongKey("ML-DSA-65"));
    }
    signed::join(bytes, ed, ml).ok_or(Refusal::Record)
}

/// What install is handed.
pub struct Install<'a> {
    pub aggregate: &'a Path,
    pub trust: &'a Path,
    pub kernel: &'a Path,
    pub bytes: &'a Path,
    pub ed25519: &'a Path,
    pub mldsa65: &'a Path,
    /// The key manifest a release publishes; None for a development install.
    pub release: Option<&'a Path>,
}

/// Install the signed root into the kernel ELF, in place; the offset of the slot.
pub fn install(i: &Install) -> Result<usize, Refusal> {
    if let Some(p) = i.release {
        published(i.trust, p)?;
    }
    let mut elf = read(i.kernel)?;
    let want = record(i.aggregate, i.trust, &elf)?;
    let bytes = read(i.bytes)?;
    let sig = |p: &Path, alg| {
        std::fs::read(p).map_err(|_| Refusal::Missing(alg, p.display().to_string()))
    };
    let ed = sig(i.ed25519, "Ed25519")?;
    let ml = sig(i.mldsa65, "ML-DSA-65")?;
    let slot = signed_slot(&want, &anchor(i.trust)?, &bytes, &ed, &ml)?;
    let at = slot_at(&elf)?;
    elf[at..at + SLOT_LEN].copy_from_slice(&slot);
    let tmp = i.kernel.with_extension("aggregate-root.tmp");
    std::fs::write(&tmp, &elf).map_err(|e| Refusal::Read(format!("{}: {e}", tmp.display())))?;
    std::fs::rename(&tmp, i.kernel)
        .map_err(|e| Refusal::Read(format!("{}: {e}", i.kernel.display())))?;
    Ok(at)
}

fn hex(b: &[u8]) -> String {
    crate::io::hex(b)
}

/// `aggregate-root bytes <aggregate-dir> <trust-dir> <kernel.elf> <out>`.
pub fn run_bytes(aggregate: &str, trust: &str, kernel: &str, out: &str) {
    let elf = crate::io::read(kernel);
    let r = record(Path::new(aggregate), Path::new(trust), &elf)
        .unwrap_or_else(|e| crate::io::die(&format!("aggregate-root: {e}")));
    let bytes = signed::encode(&r);
    crate::io::write(out, &bytes);
    println!("aggregate-root: wrote {} bytes to sign to {out}", bytes.len());
    println!("  epoch   {}", r.epoch);
    println!("  kernel  {}", hex(&r.kernel));
    println!("  set     {}", hex(&r.set));
    println!("  root    {}", hex(&r.root));
    println!("  blake3  {}", hex(blake3::hash(&bytes).as_bytes()));
}

/// `aggregate-root install <aggregate-dir> <trust-dir> <kernel.elf> <bytes>
/// <ed25519.sig> <mldsa65.sig> [--release <key-manifest.json>]`.
pub fn run_install(a: &[String]) {
    let (release, rest) = match a {
        [rest @ .., flag, manifest] if flag == "--release" => {
            (Some(Path::new(manifest.as_str())), rest)
        }
        rest => (None, rest),
    };
    let [aggregate, trust, kernel, bytes, ed, ml] = rest else {
        crate::io::die("usage: aggregate-root install <aggregate-dir> <trust-dir> <kernel.elf> <bytes> <ed25519.sig> <mldsa65.sig> [--release <key-manifest.json>]")
    };
    let i = Install {
        aggregate: Path::new(aggregate),
        trust: Path::new(trust),
        kernel: Path::new(kernel),
        bytes: Path::new(bytes),
        ed25519: Path::new(ed),
        mldsa65: Path::new(ml),
        release,
    };
    match install(&i) {
        Ok(at) => println!("aggregate-root: signed root installed in {kernel} at offset {at}; sign the kernel after this"),
        Err(e) => crate::io::die(&format!("aggregate-root: {e}")),
    }
}

/// The detached Ed25519 and ML-DSA-65 signatures over `bytes`, from the seeds
/// at `ed_seed` and `ml_seed`, written to `<prefix>.ed25519.sig` and
/// `<prefix>.mldsa65.sig`.
pub fn sign(bytes: &Path, ed_seed: &Path, ml_seed: &Path, prefix: &str) -> Result<(), Refusal> {
    let msg = read(bytes)?;
    if msg.len() != RECORD_LEN
        || signed::decode(msg.as_slice().try_into().map_err(|_| Refusal::Record)?).is_none()
    {
        return Err(Refusal::Record);
    }
    // Seeds as capsule-sign keeps them, each naming its algorithm.
    let seed = |p: &Path, alg: AlgId| match read_seed(p) {
        Ok(k) if k.alg == alg => Ok(k.bytes),
        Ok(_) => Err(Refusal::Policy(format!("{} is not a {} seed", p.display(), alg.label()))),
        Err(e) => Err(Refusal::Read(format!("{}: {e}", p.display()))),
    };
    let ed = Ed25519::sign(&seed(ed_seed, AlgId::Ed25519)?, &msg)
        .map_err(|e| Refusal::Policy(e.to_string()))?;
    let ml = MlDsa65::sign(&seed(ml_seed, AlgId::MlDsa65)?, &msg)
        .map_err(|e| Refusal::Policy(e.to_string()))?;
    for (ext, sig) in [("ed25519", ed), ("mldsa65", ml)] {
        let out = format!("{prefix}.{ext}.sig");
        std::fs::write(&out, sig).map_err(|e| Refusal::Read(format!("{out}: {e}")))?;
    }
    Ok(())
}

/// `aggregate-root sign <bytes> <ed25519.seed> <mldsa65.seed> <out-prefix>`.
pub fn run_sign(bytes: &str, ed: &str, ml: &str, prefix: &str) {
    match sign(Path::new(bytes), Path::new(ed), Path::new(ml), prefix) {
        Ok(()) => println!("aggregate-root: wrote {prefix}.ed25519.sig and {prefix}.mldsa65.sig"),
        Err(e) => crate::io::die(&format!("aggregate-root: {e}")),
    }
}

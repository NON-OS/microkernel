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

//! The release root of the boot aggregate end to end on the host, with
//! throwaway keys made here: the bytes to sign, the two detached signatures,
//! the install into a kernel ELF, and the slot judged as the kernel judges it
//! (src/security/boot_aggregate/release.rs). Each refusal has its case: a
//! wrong key for either algorithm, a development key in a release, a wrong
//! epoch, a swapped root, another set, another kernel, a missing signature,
//! and a kernel with no slot or one already signed; and the kernel's own
//! judgement refuses an unsigned slot, another root, set or epoch.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use nonos_capsule_sign::algs::ed25519::Ed25519;
use nonos_capsule_sign::algs::mldsa65::MlDsa65;
use nonos_capsule_sign::algs::{AlgId, KeyPair, Signer, Verifier};
use nonos_capsule_sign::keys::pub_file;
use nonos_capsule_sign::wire::trust_anchor_policy::{
    encode, TrustAnchorKeyInput, TrustAnchorPolicyInput,
};
use sha2::{Digest, Sha256};

use super::aggregate::record::{encode_root, Taken, REFUSED, ROOT_RELEASE_SIGNED};
use super::aggregate::rule::{Refusal as Boot, Verdict};
use super::aggregate::signed::{self, SignedRefusal, SLOT_LEN};
use super::aggregate_root::{install, published, record, slot_at, Install, Refusal, POLICY};
use super::aggregate_tests::{built, manifests};

const EPOCH: u64 = 3;

struct Keys {
    ed: KeyPair,
    ml: KeyPair,
}

fn keys() -> Keys {
    Keys { ed: Ed25519::keygen_random().unwrap(), ml: MlDsa65::keygen_random().unwrap() }
}

/// A trust set, an aggregate and a kernel ELF in a directory of their own.
struct Case {
    dir: PathBuf,
    anchor: Keys,
}

impl Case {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "aggregate-root-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        for sub in ["trust/capsules", "trust/policy", "aggregate"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        for (i, m) in manifests().iter().enumerate() {
            std::fs::write(dir.join(format!("trust/capsules/{i:02}.manifest.bin")), m).unwrap();
        }
        let anchor = keys();
        let c = Case { dir, anchor };
        c.policy(EPOCH, &c.anchor);
        let b = built();
        std::fs::write(c.dir.join("aggregate/aggregate.bin"), &b.blob).unwrap();
        std::fs::write(c.dir.join("aggregate/aggregate.root"), b.root).unwrap();
        let mut elf = b"\x7fELF\x02\x01\x01".to_vec();
        elf.extend((0..4000u32).map(|i| (i * 7) as u8 | 1));
        // The mark alone, as the kernel's own comparison holds it: not a slot.
        elf.extend_from_slice(&signed::UNSIGNED);
        elf.extend((0..64u32).map(|i| (i * 5) as u8 | 1));
        elf.extend_from_slice(&signed::unsigned_slot());
        elf.extend((0..2000u32).map(|i| (i * 13) as u8 | 1));
        std::fs::write(c.kernel(), elf).unwrap();
        c
    }

    fn policy(&self, epoch: u64, k: &Keys) {
        let key = |alg, pubkey: &[u8]| TrustAnchorKeyInput {
            alg,
            pubkey: pubkey.to_vec(),
            valid_from_ms: 1,
            valid_until_ms: 0,
        };
        let p = TrustAnchorPolicyInput {
            epoch,
            keys: vec![key(AlgId::Ed25519, &k.ed.pubkey), key(AlgId::MlDsa65, &k.ml.pubkey)],
            revoked_cert_serials: vec![],
            revoked_nonos_ids: vec![],
            revoked_publisher_key_ids: vec![],
            flags: 0,
        };
        std::fs::write(self.trust().join(POLICY), encode(&p).unwrap()).unwrap();
    }

    fn trust(&self) -> PathBuf {
        self.dir.join("trust")
    }
    fn aggregate(&self) -> PathBuf {
        self.dir.join("aggregate")
    }
    fn kernel(&self) -> PathBuf {
        self.dir.join("kernel.elf")
    }
    fn at(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// The bytes aggregate-root bytes writes, signed by `k`.
    fn sign_with(&self, bytes: &[u8], k: &Keys) {
        std::fs::write(self.at("bytes"), bytes).unwrap();
        std::fs::write(self.at("ed.sig"), Ed25519::sign(&k.ed.seed, bytes).unwrap()).unwrap();
        std::fs::write(self.at("ml.sig"), MlDsa65::sign(&k.ml.seed, bytes).unwrap()).unwrap();
    }

    fn bytes(&self) -> [u8; signed::RECORD_LEN] {
        let elf = std::fs::read(self.kernel()).unwrap();
        signed::encode(&record(&self.aggregate(), &self.trust(), &elf).unwrap())
    }

    /// A key manifest that publishes the keys `k`, as key-manifest.json does.
    fn publish(&self, k: &Keys) -> PathBuf {
        let hex =
            |b: &[u8]| Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect::<String>();
        let text = format!(
            "{{\"keys\": [{{\"sha256\": \"{}\"}}, {{\"sha256\": \"{}\"}}]}}",
            hex(&pub_file(AlgId::Ed25519, &k.ed.pubkey)),
            hex(&pub_file(AlgId::MlDsa65, &k.ml.pubkey))
        );
        std::fs::write(self.at("key-manifest.json"), text).unwrap();
        self.at("key-manifest.json")
    }

    fn install(&self, release: Option<&Path>) -> Result<usize, Refusal> {
        install(&Install {
            aggregate: &self.aggregate(),
            trust: &self.trust(),
            kernel: &self.kernel(),
            bytes: &self.at("bytes"),
            ed25519: &self.at("ed.sig"),
            mldsa65: &self.at("ml.sig"),
            release,
        })
    }

    /// The slot of the kernel ELF judged as release.rs judges it, against the
    /// root built in, the manifests carried and the anchor's epoch and keys.
    fn boot(&self, slot: &[u8; SLOT_LEN], epoch: u64) -> Result<(), SignedRefusal> {
        let s = signed::split(slot)?;
        let set = super::aggregate_root::program_set(&self.trust());
        signed::judge(s.record, &built().root, &set, epoch)?;
        let ed = matches!(Ed25519::verify(&self.anchor.ed.pubkey, s.record, s.ed25519), Ok(true));
        let ml = matches!(MlDsa65::verify(&self.anchor.ml.pubkey, s.record, s.mldsa65), Ok(true));
        if ed && ml {
            Ok(())
        } else {
            Err(SignedRefusal::Signature)
        }
    }

    fn slot(&self, at: usize) -> [u8; SLOT_LEN] {
        std::fs::read(self.kernel()).unwrap()[at..at + SLOT_LEN].try_into().unwrap()
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn the_root_signed_with_throwaway_keys_installs_and_the_kernel_passes_it() {
    let c = Case::new();
    let before = std::fs::read(c.kernel()).unwrap();
    let bytes = c.bytes();
    let r = signed::decode(&bytes).unwrap();
    assert_eq!((r.epoch, r.root), (EPOCH, built().root));
    assert_eq!(
        r.kernel,
        *blake3::hash(&before).as_bytes(),
        "the kernel as built, its slot unsigned"
    );
    c.sign_with(&bytes, &c.anchor);
    let at = c.install(Some(&c.publish(&c.anchor))).unwrap();
    let after = std::fs::read(c.kernel()).unwrap();
    assert_eq!(after.len(), before.len());
    assert_eq!((&after[..at], &after[at + SLOT_LEN..]), (&before[..at], &before[at + SLOT_LEN..]));
    assert_eq!(c.boot(&c.slot(at), EPOCH), Ok(()));
    let rec =
        encode_root(Some(Verdict::Passed { count: 5 }), Taken::default(), ROOT_RELEASE_SIGNED);
    assert_eq!(rec[10], ROOT_RELEASE_SIGNED);
}

#[test]
fn a_signature_by_another_key_is_refused_for_either_algorithm() {
    let c = Case::new();
    let bytes = c.bytes();
    let other = keys();
    std::fs::write(c.at("bytes"), bytes).unwrap();
    std::fs::write(c.at("ed.sig"), Ed25519::sign(&other.ed.seed, &bytes).unwrap()).unwrap();
    std::fs::write(c.at("ml.sig"), MlDsa65::sign(&c.anchor.ml.seed, &bytes).unwrap()).unwrap();
    assert_eq!(c.install(None), Err(Refusal::WrongKey("Ed25519")));
    std::fs::write(c.at("ed.sig"), Ed25519::sign(&c.anchor.ed.seed, &bytes).unwrap()).unwrap();
    std::fs::write(c.at("ml.sig"), MlDsa65::sign(&other.ml.seed, &bytes).unwrap()).unwrap();
    assert_eq!(c.install(None), Err(Refusal::WrongKey("ML-DSA-65")));
    assert!(slot_at(&std::fs::read(c.kernel()).unwrap()).is_ok(), "a refusal writes nothing");
}

#[test]
fn a_development_trust_anchor_in_a_release_is_refused() {
    let c = Case::new();
    let bytes = c.bytes();
    c.sign_with(&bytes, &c.anchor);
    let release_keys = keys();
    assert_eq!(c.install(Some(&c.publish(&release_keys))), Err(Refusal::DevKey));
    let tree =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../nonos-data/trust/keys/key-manifest.json");
    assert_eq!(
        c.install(Some(&tree)),
        Err(Refusal::DevKey),
        "the throwaway anchor is not the tree's"
    );
    assert!(c.install(None).is_ok(), "the same signatures install in a development image");
}

/// The committed key manifest lists the anchor of the committed policy, so a
/// seal with the keys of the release is taken.
#[test]
fn the_trust_anchor_of_the_tree_is_the_one_its_manifest_publishes() {
    let trust = Path::new(env!("CARGO_MANIFEST_DIR")).join("../nonos-data/trust");
    assert_eq!(published(&trust, &trust.join("keys/key-manifest.json")), Ok(()));
}

#[test]
fn bytes_for_another_epoch_are_refused_at_install_and_at_boot() {
    let c = Case::new();
    let mut r = signed::decode(&c.bytes()).unwrap();
    r.epoch = EPOCH + 1;
    c.sign_with(&signed::encode(&r), &c.anchor);
    assert_eq!(c.install(None), Err(Refusal::Epoch));
    c.sign_with(&c.bytes(), &c.anchor);
    let at = c.install(None).unwrap();
    assert_eq!(c.boot(&c.slot(at), EPOCH + 1), Err(SignedRefusal::Epoch));
}

#[test]
fn a_swapped_root_is_refused_at_install_and_at_boot() {
    let c = Case::new();
    let mut r = signed::decode(&c.bytes()).unwrap();
    r.root[0] ^= 1;
    let swapped = signed::encode(&r);
    c.sign_with(&swapped, &c.anchor);
    assert_eq!(c.install(None), Err(Refusal::Root));
    let ed = Ed25519::sign(&c.anchor.ed.seed, &swapped).unwrap();
    let ml = MlDsa65::sign(&c.anchor.ml.seed, &swapped).unwrap();
    let slot = signed::join(&swapped, &ed, &ml).unwrap();
    assert_eq!(c.boot(&slot, EPOCH), Err(SignedRefusal::Root), "signed, but for another root");
}

#[test]
fn bytes_for_other_manifests_or_another_kernel_are_refused() {
    let c = Case::new();
    let good = signed::decode(&c.bytes()).unwrap();
    let mut r = good;
    r.set[5] ^= 1;
    c.sign_with(&signed::encode(&r), &c.anchor);
    assert_eq!(c.install(None), Err(Refusal::Set));
    let mut r = good;
    r.kernel[31] ^= 1;
    c.sign_with(&signed::encode(&r), &c.anchor);
    assert_eq!(c.install(None), Err(Refusal::Kernel));
    let mut other = good;
    other.set[5] ^= 1;
    let other = signed::encode(&other);
    let ed = Ed25519::sign(&c.anchor.ed.seed, &other).unwrap();
    let ml = MlDsa65::sign(&c.anchor.ml.seed, &other).unwrap();
    let slot = signed::join(&other, &ed, &ml).unwrap();
    assert_eq!(c.boot(&slot, EPOCH), Err(SignedRefusal::Set), "signed, but for other manifests");
}

#[test]
fn a_missing_signature_is_refused_and_an_unsigned_kernel_does_not_boot() {
    let c = Case::new();
    c.sign_with(&c.bytes(), &c.anchor);
    std::fs::remove_file(c.at("ml.sig")).unwrap();
    let Err(Refusal::Missing("ML-DSA-65", _)) = c.install(None) else {
        panic!("installed without ML-DSA-65")
    };
    c.sign_with(&c.bytes(), &c.anchor);
    std::fs::remove_file(c.at("ed.sig")).unwrap();
    let Err(Refusal::Missing("Ed25519", _)) = c.install(None) else {
        panic!("installed without Ed25519")
    };
    std::fs::write(c.at("ed.sig"), [0u8; 10]).unwrap();
    assert_eq!(c.install(None), Err(Refusal::Length("Ed25519", 10)));
    assert_eq!(c.boot(&signed::unsigned_slot(), EPOCH), Err(SignedRefusal::Unsigned));
    let v = Verdict::Refused(Boot::Release(SignedRefusal::Unsigned));
    assert_eq!(encode_root(Some(v), Taken::default(), ROOT_RELEASE_SIGNED)[1..3], [REFUSED, 5]);
}

#[test]
fn a_kernel_with_no_slot_or_one_already_signed_is_refused() {
    let c = Case::new();
    c.sign_with(&c.bytes(), &c.anchor);
    c.install(None).unwrap();
    assert_eq!(c.install(None), Err(Refusal::NoSlot), "a root is installed once");
    let mut two = std::fs::read(c.kernel()).unwrap();
    two.extend_from_slice(&signed::unsigned_slot());
    two.extend_from_slice(&signed::unsigned_slot());
    assert_eq!(slot_at(&two), Err(Refusal::Slots(2)));
    assert_eq!(slot_at(b"not an elf"), Err(Refusal::NotElf));
    let mut bad = signed::unsigned_slot();
    bad[0] ^= 1;
    assert_eq!(signed::split(&bad).err(), Some(SignedRefusal::Malformed));
}

#[test]
fn the_two_commands_write_what_install_checks() {
    let c = Case::new();
    let s = |p: PathBuf| p.display().to_string();
    super::aggregate_root::run_bytes(
        &s(c.aggregate()),
        &s(c.trust()),
        &s(c.kernel()),
        &s(c.at("bytes")),
    );
    let bytes = std::fs::read(c.at("bytes")).unwrap();
    assert_eq!(bytes, c.bytes());
    c.sign_with(&bytes, &c.anchor);
    let published = c.publish(&c.anchor);
    let args: Vec<String> =
        [c.aggregate(), c.trust(), c.kernel(), c.at("bytes"), c.at("ed.sig"), c.at("ml.sig")]
            .into_iter()
            .map(s)
            .chain(["--release".to_string(), s(published)])
            .collect();
    super::aggregate_root::run_install(&args);
    let at = slot_at(&std::fs::read(c.kernel()).unwrap());
    assert_eq!(at, Err(Refusal::NoSlot), "installed: no unsigned slot is left");
    let elf = std::fs::read(c.kernel()).unwrap();
    let at = elf.windows(16).position(|w| w == signed::SIGNED).unwrap();
    assert_eq!(c.boot(&c.slot(at), EPOCH), Ok(()));
}

#[test]
fn a_new_anchor_epoch_is_a_new_record() {
    let c = Case::new();
    let before = signed::decode(&c.bytes()).unwrap();
    c.policy(EPOCH + 1, &c.anchor);
    assert_eq!(signed::decode(&c.bytes()).unwrap().epoch, before.epoch + 1);
}

#[test]
fn the_sign_command_makes_signatures_install_takes_and_refuses_other_bytes() {
    let c = Case::new();
    std::fs::write(c.at("bytes"), c.bytes()).unwrap();
    use nonos_capsule_sign::keys::write_seed;
    write_seed(&c.at("ed.seed"), AlgId::Ed25519, &c.anchor.ed.seed).unwrap();
    write_seed(&c.at("ml.seed"), AlgId::MlDsa65, &c.anchor.ml.seed).unwrap();
    assert!(
        super::aggregate_root::sign(&c.at("bytes"), &c.at("ml.seed"), &c.at("ed.seed"), "x")
            .is_err(),
        "each seed names its algorithm"
    );
    let prefix = c.at("root").display().to_string();
    super::aggregate_root::sign(&c.at("bytes"), &c.at("ed.seed"), &c.at("ml.seed"), &prefix)
        .unwrap();
    std::fs::rename(c.at("root.ed25519.sig"), c.at("ed.sig")).unwrap();
    std::fs::rename(c.at("root.mldsa65.sig"), c.at("ml.sig")).unwrap();
    let at = c.install(None).unwrap();
    assert_eq!(c.boot(&c.slot(at), EPOCH), Ok(()));
    std::fs::write(c.at("bytes"), [0u8; 136]).unwrap();
    assert_eq!(
        super::aggregate_root::sign(&c.at("bytes"), &c.at("ed.seed"), &c.at("ml.seed"), &prefix),
        Err(Refusal::Record),
        "only a record aggregate-root bytes writes is signed"
    );
}

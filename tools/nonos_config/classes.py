# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Which kernel features a person may choose, and why not the others. Every
feature of Cargo.toml is in exactly one class; a new one has to be put in one
(test_classes.py)."""

from .catalogue import ALL_PROGRAMS, BASE_FEATURES, REGISTRY
from .choice import DEV_OPTINS
from .options import NAMES

CHOSEN, IMPLIED, FIXED, TEST, PROOF = "chosen", "implied", "fixed", "test", "proof"
SAID = {
    CHOSEN: "chosen in this menu",
    IMPLIED: "turned on by what is chosen",
    FIXED: "fixed by the build",
    TEST: "for tests and traces alone",
    PROOF: "for a proof at boot alone",
}
# Neither a component nor an option: why the build decides.
BY_BUILD = {
    "default": "the empty set of cargo; make names its features",
    "nonos-smp": "every image drives all its processors; NONOS_SMP=0 on the make line leaves it out",
    "nonos-release": "make seal turns it on, with the release keys",
    "nonos-dev-attest": "make dev-image turns it on; make image proves every component",
    "nonos-dev-twin": "goes with nonos-dev-attest",
    "nonos-boot-aggregate": "goes with nonos-dev-twin: one proof over every component, checked at start",
    "nonos-staged-load": "loads programs outside the kernel heap; off until a start has shown that it works",
    "nonos-capsule-blobs": "links the components without a compile; off until a start has shown that it works",
    "nonos-ro-page-tables": "keeps the page tables read-only; off until a start has shown that it works",
    "nonos-arch-preview": "the aarch64 and riscv64 kernels, which make image does not build",
    "nonos-lab-raw-net": "make dev-image PROFILE=lab turns it on",
    "nonos-recon-probe-lab": "make dev-image PROFILE=recon-lab turns it on",
    "crypto-ed25519-dalek": "the other signature code; the kernel takes one of the two",
    "crypto-curve25519": "a part of the crypto code make names in no image",
    **{f: "a parameter set of the crypto code make names in no image"
       for f in ("mlkem512", "mlkem768", "mlkem1024", "mldsa2", "mldsa3", "mldsa5")},
    "pqc-unvetted": "post-quantum code make names in no image",
    "std": "the kernel has no standard library",
    "nonos-capsule-driver-gpio": "its driver is not checked against the kernel yet, and no image takes it",
    "nonos-capsule-driver-apple-hid": "the keyboard of an Apple silicon Mac; an x86_64 kernel does not compile with it",
    "nonos-capsule-ripgrep": "a program of its own test build", "nonos-capsule-sd": "a program of its own test build",
}
TESTS = ("nonos-bench-micro", "nonos-launch-trace", "nonos-bringup-trace", "nonos-syscall-token-mac-every-call",
         "nonos-apple-smc-probe", "nonos-shootdown-trace", "nonos-tool-selftest", "dbg-ring", "heap-track", "input-probe-inject",
         "nonos-capsule-tokio-smoke", "nonos-capsule-libc-test")
TEST_ENDS = ("-smoketest", "-input-probe", "-input-e2e-ps2", "-input-e2e-xhci", "-async-gate")
PROOF_STARTS = ("nonos-trap-proof-", "nonos-proof-")
PROOF_ENDS = ("-proof",)


def feature_class(feature, cat):
    """(class, why) of a feature of Cargo.toml, or (None, "") of one nobody has put in a class."""
    if feature in cat.by_feature:
        m = cat.metas[cat.by_feature[feature]]
        return CHOSEN, f"component {m.slug}"
    if feature in NAMES:
        return CHOSEN, "option on the Security page"
    if feature.startswith("nonos-dev-") and feature[len("nonos-dev-"):] in DEV_OPTINS:
        return CHOSEN, "development opt-in on the Security page"
    if any(feature in some for some in cat.markers.values()):
        slugs = sorted(s for s, some in cat.markers.items() if feature in some)
        return IMPLIED, f"goes with {' and '.join(slugs)}"
    if feature in (REGISTRY, ALL_PROGRAMS):
        return IMPLIED, ("turned on by each program of the Terminal" if feature == REGISTRY
                         else "every program of the Terminal at once, as the profiles name them")
    if feature in BY_BUILD:
        return FIXED, BY_BUILD[feature]
    if feature in TESTS or feature.endswith(TEST_ENDS):
        return TEST, "never in an image a person uses"
    if feature.startswith(PROOF_STARTS) or feature.endswith(PROOF_ENDS):
        return PROOF, "breaks something on purpose, or stops, to show that the kernel notices"
    if feature in cat.closure(BASE_FEATURES):
        return FIXED, "in every kernel make image builds"
    if feature.startswith("microkernel"):
        return IMPLIED, "a ready set of components: tools/nonos-config --seed takes it by this name"
    return None, ""


def by_class(cat):
    """{class: [(feature, why)]} of every feature, in order."""
    out = {}
    for f in sorted(cat.table):
        name, why = feature_class(f, cat)
        out.setdefault(name, []).append((f, why))
    return out

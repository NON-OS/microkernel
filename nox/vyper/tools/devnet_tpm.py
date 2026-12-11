#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A TPM 2.0 for the devnet flows (tools/devnet_flows.py), and the check a
TPM juror makes of a machine.

The TPM is swtpm, provisioned by swtpm_setup the way a manufacturer does:
an RSA 2048 endorsement key at 0x81010001 with a certificate issued by a
local CA under a local root, all made in a directory of the run. An ECDSA
P-256 attestation key is made under it and kept at 0x81010002. Every TPM
command is sent by tpm2-tools to that swtpm over a unix socket; nothing
here signs or decrypts in software.

The juror check is the one docs/specification-tpm-challenge.md gives: the
endorsement certificate chains to the pinned root and certifies the key
the machine shows; the BLAKE3 of the public area of that key is the key hash
the challenged machine id was derived from; the attestation key the
machine shows is the one the bond holds; and the machine returns the
secret of a credential made with TPM2_MakeCredential to that endorsement
key and the name of that attestation key, which only
TPM2_ActivateCredential in that TPM can open."""

import hashlib
import os
import shutil
import struct
import subprocess
import time

import blake3
from cryptography import x509
from cryptography.hazmat.primitives.asymmetric.utils import decode_dss_signature

EK, AK = "0x81010001", "0x81010002"
PCRS = "sha256:" + ",".join(str(i) for i in range(16))
TOOLS = ("swtpm", "swtpm_setup", "swtpm_localca", "tpm2_quote", "tpm2_createak",
         "tpm2_makecredential", "tpm2_activatecredential")
GENUINE, NOT_GENUINE = 1, 0


def missing():
    """The TPM tools not on PATH; empty when the flows can run."""
    return [t for t in TOOLS if not shutil.which(t)]


class Tpm:
    """One swtpm with a certified endorsement key and an attestation key."""

    def __init__(self, root, label):
        self.dir = os.path.join(root, label)
        ca, out = self.path("ca"), self.path("out")
        for d in (self.path("state"), ca, out):
            os.makedirs(d)
        self.write("localca.conf", f"statedir = {ca}\nsigningkey = {ca}/signkey.pem\n"
                   f"issuercert = {ca}/issuercert.pem\ncertserial = {ca}/certserial\n")
        self.write("localca.options", "--platform-manufacturer NONOS\n"
                   "--platform-version 2.1\n--platform-model devnet\n")
        self.write("setup.conf", f"create_certs_tool = {shutil.which('swtpm_localca')}\n"
                   f"create_certs_tool_config = {self.path('localca.conf')}\n"
                   f"create_certs_tool_options = {self.path('localca.options')}\n"
                   "active_pcr_banks = sha256\n")
        self.run("swtpm_setup", "--tpm2", "--tpmstate", self.path("state"), "--create-ek-cert",
                 "--config", self.path("setup.conf"), "--overwrite", "--write-ek-cert-files", out,
                 tcti=False)
        sock = self.path("tpm.sock")
        self.proc = subprocess.Popen(
            ["swtpm", "socket", "--tpm2", "--tpmstate", "dir=" + self.path("state"),
             "--server", "type=unixio,path=" + sock, "--ctrl", "type=unixio,path=" + sock + ".ctrl",
             "--flags", "not-need-init,startup-clear"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            if os.path.exists(sock):
                break
            time.sleep(0.05)
        self.tcti = "swtpm:path=" + sock
        self.run("tpm2_createak", "-C", EK, "-c", self.path("ak.ctx"), "-G", "ecc", "-g", "sha256",
                 "-s", "ecdsa", "-u", self.path("ak.pub"), "-n", self.path("ak.name"))
        self.run("tpm2_evictcontrol", "-c", self.path("ak.ctx"), AK)
        self.run("tpm2_flushcontext", "-t")
        self.ek_area = self.public(EK, "tpmt")
        self.ek_pem = self.path("ek.pem")
        self.public(EK, "pem", self.ek_pem)
        self.ak_area = self.public(AK, "tpmt")
        self.ek_cert = self.read("out/ek-rsa2048.crt")
        self.issuer = self.read("ca/issuercert.pem")
        self.root = self.read("ca/swtpm-localca-rootca-cert.pem")
        self.ek_hash = blake3.blake3(self.ek_area).digest()
        self.x, self.y = ak_point(self.ak_area)

    def path(self, name):
        return os.path.join(self.dir, name)

    def write(self, name, text):
        with open(self.path(name), "w") as f:
            f.write(text)

    def read(self, name):
        with open(self.path(name), "rb") as f:
            return f.read()

    def run(self, *argv, tcti=True, check=True):
        env = dict(os.environ, TPM2TOOLS_TCTI=self.tcti) if tcti else None
        p = subprocess.run(argv, env=env, capture_output=True, text=True)
        if check and p.returncode != 0:
            raise SystemExit(f"{argv[0]}: {p.stderr.strip() or p.stdout.strip()}")
        return p.returncode == 0

    def public(self, handle, fmt, out=None):
        out = out or self.path("public." + fmt)
        self.run("tpm2_readpublic", "-c", handle, "-f", fmt, "-o", out)
        with open(out, "rb") as f:
            return f.read()

    def extend(self, pcr, digest):
        """TPM2_PCR_Extend, as a measured boot extends a register."""
        self.run("tpm2_pcrextend", f"{pcr}:sha256={digest.hex()}")

    def quote(self, extra):
        """TPM2_Quote over PCRs 0 to 15 of the SHA-256 bank with `extra`
        as qualifying data: the TPMS_ATTEST bytes and the r and s of the
        ECDSA P-256 signature the TPM made with the attestation key."""
        msg, sig = self.path("quote.msg"), self.path("quote.sig")
        self.run("tpm2_quote", "-c", AK, "-l", PCRS, "-q", extra.hex(), "-m", msg, "-s", sig,
                 "-f", "plain", "-g", "sha256")
        r, s = decode_dss_signature(self.read("quote.sig"))
        return self.read("quote.msg"), r.to_bytes(32, "big"), s.to_bytes(32, "big")

    def activate(self, credential):
        """TPM2_ActivateCredential under the endorsement policy: the secret
        of the credential, or None when the TPM refuses it."""
        cred, out, sess = self.path("cred.in"), self.path("cred.out"), self.path("session.ctx")
        with open(cred, "wb") as f:
            f.write(credential)
        if os.path.exists(out):
            os.remove(out)
        self.run("tpm2_startauthsession", "--policy-session", "-S", sess)
        self.run("tpm2_policysecret", "-S", sess, "-c", "e")
        ok = self.run("tpm2_activatecredential", "-c", AK, "-C", EK, "-i", cred, "-o", out,
                      "-P", "session:" + sess, check=False)
        self.run("tpm2_flushcontext", sess)
        return self.read("cred.out") if ok else None

    def close(self):
        self.proc.terminate()
        self.proc.wait()


def ak_point(area):
    """The x and y of an ECC public area (TPMT_PUBLIC): its last two
    TPM2B fields, 32 bytes each for P-256."""
    if area[-68:-66] != b"\x00\x20" or area[-34:-32] != b"\x00\x20":
        raise SystemExit("not a P-256 public area")
    return area[-66:-34], area[-32:]


def ak_area(x, y):
    """The public area of a software key laid out as tpm2_createak lays
    out an ECDSA P-256 attestation key, so a machine with no TPM has a
    name to be challenged under."""
    head = struct.pack(">HHI", 0x0023, 0x000b, 0x00050072) + struct.pack(">H", 0)
    return head + struct.pack(">HHHHH", 0x0010, 0x0018, 0x000b, 0x0003, 0x0010) \
        + struct.pack(">H", 32) + x + struct.pack(">H", 32) + y


def name(area):
    """A TPM name: the SHA-256 name algorithm, then the SHA-256 of the
    public area."""
    return b"\x00\x0b" + hashlib.sha256(area).digest()


def make_credential(work, ek_pem, ak_name, secret):
    """TPM2_MakeCredential to the endorsement key in `ek_pem` and the name
    `ak_name`, computed by tpm2-tools with no TPM, as a juror does."""
    sec, out = os.path.join(work, "secret.bin"), os.path.join(work, "credential.bin")
    with open(sec, "wb") as f:
        f.write(secret)
    p = subprocess.run(["tpm2_makecredential", "-T", "none", "-u", ek_pem, "-G", "rsa", "-s", sec,
                        "-n", ak_name.hex(), "-o", out], capture_output=True, text=True)
    if p.returncode != 0:
        raise SystemExit(f"tpm2_makecredential: {p.stderr.strip()}")
    with open(out, "rb") as f:
        return f.read()


def certified(root_pem, issuer_pem, cert_der, ek_area):
    """The endorsement certificate chains to the pinned root and certifies
    the RSA key of `ek_area`."""
    try:
        root = x509.load_pem_x509_certificate(root_pem)
        issuer = x509.load_pem_x509_certificate(issuer_pem)
        cert = x509.load_der_x509_certificate(cert_der)
        issuer.verify_directly_issued_by(root)
        cert.verify_directly_issued_by(issuer)
        n = cert.public_key().public_numbers().n
    except Exception:
        return False
    return ek_area[-258:-256] == b"\x01\x00" and int.from_bytes(ek_area[-256:], "big") == n


def juror_vote(work, pinned_root, shown, registered, held, answer, secret):
    """One juror: GENUINE only when every check of the module docstring
    passes. `shown` is what the machine shows (ek_area, ek_pem, ek_cert,
    issuer, ak_area); `registered(ek_hash)` reads machineIdOf on the bond
    and says whether it is the challenged machine; `held` is the (x, y) of
    the attestation key the bond holds; `answer(credential)` asks the
    machine. Returns the vote and the reason."""
    if not certified(pinned_root, shown["issuer"], shown["ek_cert"], shown["ek_area"]):
        return NOT_GENUINE, "certificate"
    if not registered(blake3.blake3(shown["ek_area"]).digest()):
        return NOT_GENUINE, "not the key"
    if ak_point(shown["ak_area"]) != held:
        return NOT_GENUINE, "not the attestation key"
    credential = make_credential(work, shown["ek_pem"], name(shown["ak_area"]), secret)
    got = answer(credential)
    if got is None:
        return NOT_GENUINE, "silent"
    return (GENUINE, "answered") if got == secret else (NOT_GENUINE, "wrong answer")

# nsh/1 enrolment: credential activation

This page covers MakeCredential, what has been run against it, the registrar commands, and the state of the system.

## MakeCredential

To an EK public key, for an AK name (`TPM_ALG_SHA256 || SHA-256(TPMT_PUBLIC)`)
and a credential of 1 to 32 bytes (TPM 2.0 Part 1, 24.4;
[`userland/nsh_ek/src/make.rs:74`](../../userland/nsh_ek/src/make.rs#L74 "make_credential"), [`userland/nsh_ek/src/make.rs:42`](../../userland/nsh_ek/src/make.rs#L42 "MAX_CREDENTIAL")):

| Step | RSA EK | ECC EK |
|---|---|---|
| seed | 32 random bytes ([`userland/nsh_ek/src/make.rs:51`](../../userland/nsh_ek/src/make.rs#L51 "random")) | `KDFe(SHA-256, Z, "IDENTITY", Qe.x, Qek.x, 256)`, `Z` the x of an ephemeral ECDH with the EK ([`userland/nsh_ek/src/make.rs:65`](../../userland/nsh_ek/src/make.rs#L65 "kdfe")) |
| encrypted secret | RSA-OAEP, SHA-256, label `IDENTITY\0`, of the seed ([`userland/nsh_ek/src/make.rs:53`](../../userland/nsh_ek/src/make.rs#L53 "oaep_encrypt"), [`userland/nsh_ek/src/oaep.rs:42`](../../userland/nsh_ek/src/oaep.rs#L42 "oaep_encrypt")) | the ephemeral point `Qe` ([`userland/nsh_ek/src/make.rs:66`](../../userland/nsh_ek/src/make.rs#L66 "point")) |
| symmetric key | `KDFa(SHA-256, seed, "STORAGE", name, "", 128)` ([`userland/nsh_ek/src/make.rs:84`](../../userland/nsh_ek/src/make.rs#L84 "STORAGE"), [`userland/nsh_ek/src/kdf.rs:27`](../../userland/nsh_ek/src/kdf.rs#L27 "kdfa")) | the same |
| encrypted identity | AES-128-CFB, zero IV, of the credential as a TPM2B ([`userland/nsh_ek/src/make.rs:86`](../../userland/nsh_ek/src/make.rs#L86 "Encryptor")) | the same |
| integrity | `HMAC-SHA-256(KDFa(SHA-256, seed, "INTEGRITY", "", "", 256), encrypted identity \|\| name)` ([`userland/nsh_ek/src/make.rs:88`](../../userland/nsh_ek/src/make.rs#L88 "INTEGRITY"), [`userland/nsh_ek/src/kdf.rs:67`](../../userland/nsh_ek/src/kdf.rs#L67 "hmac")) | the same |

The blob is the integrity as a TPM2B, then the encrypted identity
([`userland/nsh_ek/src/make.rs:90`](../../userland/nsh_ek/src/make.rs#L90 "blob")). Every
random input comes from the caller: 64 bytes, the seed and the OAEP seed for
RSA, or the ephemeral scalar for ECC, drawn again when it is out of range
([`userland/nsh_ek/src/make.rs:48`](../../userland/nsh_ek/src/make.rs#L48 "seed")).

## What has been run

- The pinned roots sign themselves, and genuine Infineon RSA and ECC
  manufacturing CAs verify under their own roots and no other
  ([`userland/nsh_ek_proofs/src/tests/chain.rs:31`](../../userland/nsh_ek_proofs/src/tests/chain.rs#L31 "each_pinned_root_signs_itself"),
  [`userland/nsh_ek_proofs/src/tests/chain.rs:39`](../../userland/nsh_ek_proofs/src/tests/chain.rs#L39 "genuine_infineon_manufacturing_cas_chain_to_their_roots_alone")).
- An EK certificate from a software TPM passes for its own EK under its
  own CA, and is refused for another EK, under the vendor roots, and with
  one byte of its signature changed
  ([`userland/nsh_ek_proofs/src/tests/chain.rs:50`](../../userland/nsh_ek_proofs/src/tests/chain.rs#L50 "an_ek_certificate_passes_for_its_own_ek_through_a_root_held")).
- KDFa and KDFe give values computed independently
  ([`userland/nsh_ek_proofs/src/tests/make.rs:35`](../../userland/nsh_ek_proofs/src/tests/make.rs#L35 "the_kdfs_give_the_independent_values")).
- Against a software TPM, a credential made by `nsh_ek` activates with the
  kernel `activate_credential`, for both an RSA and an ECC EK; made for another
  AK name it does not activate
  ([`userland/tpm_enroll_proofs/src/security/tpm/live/nsh_ek_tests.rs:33`](../../userland/tpm_enroll_proofs/src/security/tpm/live/nsh_ek_tests.rs#L33 "round_trip"),
  [`userland/tpm_enroll_proofs/src/security/tpm/live/nsh_ek_tests.rs:53`](../../userland/tpm_enroll_proofs/src/security/tpm/live/nsh_ek_tests.rs#L53 "nsh_ek_credential_for_another_name_does_not_activate")).

## The registrar commands

```
nsh-enrol credential --ek-public F --ek-cert F [--ek-ca F ...] --ak-public F --out DIR
nsh-enrol activated --expect F --answer F
```

`credential` reads the EK public area and the AK public area, each a
TPM2B_PUBLIC as `TPM2_ReadPublic` returns it. The AK is accepted only in
the exact shape of the kernel AK template ([`src/security/tpm/ak/template.rs:47`](../../src/security/tpm/ak/template.rs#L47 "OBJECT_ATTRIBUTES")):
a restricted P-256 ECDSA signing key over SHA-256, attributes `0x00050072`,
no policy, both coordinates 32 bytes, nothing trailing
([`tools/nsh-enrol/src/ak.rs:27`](../../tools/nsh-enrol/src/ak.rs#L27 "SHAPE"), [`tools/nsh-enrol/src/ak.rs:42`](../../tools/nsh-enrol/src/ak.rs#L42 "ak_public")). Its name is
`0x000B` then SHA-256 of its TPMT_PUBLIC ([`tools/nsh-enrol/src/ak.rs:36`](../../tools/nsh-enrol/src/ak.rs#L36 "name")). The EK certificate must reach a
pinned root ([the pinned roots](nsh-v1-ek-chain.md#the-pinned-roots); [`tools/nsh-enrol/src/credential.rs:63`](../../tools/nsh-enrol/src/credential.rs#L63 "check_ek")). The command then draws a 32-byte credential and 64
random bytes from the system, runs MakeCredential, and writes into a new
directory `credential.blob` and `credential.secret` for the machine, and
`credential.expect` (mode 0600) for the operator ([`tools/nsh-enrol/src/cli/credential.rs:37`](../../tools/nsh-enrol/src/cli/credential.rs#L37 "make")): `NSHX`, version 1, the
AK point, and SHA-256 of the credential ([`tools/nsh-enrol/src/credential.rs:31`](../../tools/nsh-enrol/src/credential.rs#L31 "MAGIC")). The credential itself is wiped
and never written ([`tools/nsh-enrol/src/cli/credential.rs:47`](../../tools/nsh-enrol/src/cli/credential.rs#L47 "wipe")).

`activated` prints the AK point, x then y in hex, only when the answer of
the machine hashes to the digest in the expect file; any other answer, of
any length, is refused
([`tools/nsh-enrol/src/credential.rs:76`](../../tools/nsh-enrol/src/credential.rs#L76 "activated"), [`tools/nsh-enrol/src/cli/credential.rs:59`](../../tools/nsh-enrol/src/cli/credential.rs#L59 "activated")). `body` takes the same
expect file and answer and makes the same judgement before it reads the
document ([`tools/nsh-enrol/src/cli/make.rs:33`](../../tools/nsh-enrol/src/cli/make.rs#L33 "activated")):
it has no flag for an AK given any other way
([`tools/nsh-enrol/src/cli/make.rs:28`](../../tools/nsh-enrol/src/cli/make.rs#L28 "ak")).

Tests: [credential.rs](../../tools/nsh-enrol/tests/credential.rs#L44 "the_credential_is_made_and_only_it_is_accepted_back") (a
credential made under the software TPM local CA as root, only that
credential accepted back), [an EK under the vendor roots](../../tools/nsh-enrol/tests/credential.rs#L60 "an_ek_under_no_root_held_or_another_ek_is_refused") refused as
`Chain`, another EK as `Key`, [every byte of the AK shape](../../tools/nsh-enrol/tests/credential.rs#L72 "an_ak_outside_the_kernel_template_is_refused") and every cut
refused; [cli_credential.rs](../../tools/nsh-enrol/tests/cli_credential.rs#L27 "an_ek_under_no_vendor_root_gets_nothing") (nothing written for a refused EK;
[only the credential prints the AK](../../tools/nsh-enrol/tests/cli_credential.rs#L57 "only_the_credential_prints_the_ak");
[`body` with `--ak`, or with another answer](../../tools/nsh-enrol/tests/cli_credential.rs#L72 "body_takes_the_ak_only_from_the_activation") refused).

## State of the system

- No genuine vendor-issued EK certificate is among the vectors: the
  chain to the vendor roots is proved on genuine manufacturing CAs, and
  the EK end of it on a software TPM certificate
  ([`userland/nsh_ek_proofs/vectors/SOURCES.md:7`](../../userland/nsh_ek_proofs/vectors/SOURCES.md#L7 "infineon")).
- nsh.attest writes `ek.public`, `ek.cert` (when the TPM holds one) and
  `ak.public` beside the enrolment request under `/nonos/nsh`
  (`userland/capsule_nsh_attest/src/tpm_keys.rs`), through `MkEnroll`
  under the `Enrol` capability: every operation but `AkSign`
  (`src/syscall/microkernel/device_proof/enroll/request.rs`, `permitted`).
  It activates the `credential.blob` and `credential.secret` the operator
  puts there and writes `credential.answer`, once a boot for each pair
  ([`userland/capsule_nsh_attest/src/credential.rs:76`](../../userland/capsule_nsh_attest/src/credential.rs#L76 "step"), [`userland/capsule_nsh_attest/src/activation.rs:32`](../../userland/capsule_nsh_attest/src/activation.rs#L32 "tend")),
  proved against `credential` and `activated` with a stand-in TPM
  ([`userland/nsh_front_proofs/src/tests/credential.rs:42`](../../userland/nsh_front_proofs/src/tests/credential.rs#L42 "the_pair_the_registrar_made_is_answered_once_and_accepted_back")).
  The kernel activation is proved on a software TPM; the whole step on a
  booted machine is not yet recorded. `body` takes the AK only from that
  answer, judged as `activated` judges it.

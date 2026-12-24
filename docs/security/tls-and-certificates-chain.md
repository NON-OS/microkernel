# TLS and certificate trust: the chain check and the roots

This page covers how a certificate chain is checked and where the trusted roots come from.

## The chain check

`verify_chain` runs on the server Certificate message, for the host the caller asked for, at the clock reading the caller passes ([`userland/nonos_tls/src/chain_walk.rs:29-36`](../../userland/nonos_tls/src/chain_walk.rs#L29-L36 "verify_chain"), `verify_chain`). Anything it cannot parse refuses the chain.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A["Certificate message"] --> B{"1 to MAX_CHAIN certificates"}
    B -->|"no"| R["refuse"]
    B -->|"yes"| C{"leaf: cert_dns_match and cert_valid_now"}
    C -->|"no"| R
    C -->|"yes"| D{"each link: verify_link, cert_valid_now, cert_is_ca"}
    D -->|"no"| R
    D -->|"yes"| E{"top key pinned: is_trusted_spki_hash"}
    E -->|"yes"| T["trusted"]
    E -->|"no"| F{"root by issuer: find_spki_by_subject, verify_link"}
    F -->|"yes"| T
    F -->|"no"| R
```

1. The message must hold 1 to `MAX_CHAIN`, ten, certificates. A longer list is refused before any signature is checked ([`userland/nonos_tls/src/chain_walk.rs:20-36`](../../userland/nonos_tls/src/chain_walk.rs#L20-L36 "MAX_CHAIN"), `MAX_CHAIN`).
2. The leaf must name the host (`cert_dns_match`) and be inside its validity window (`cert_valid_now`) ([`userland/nonos_tls/src/chain_walk.rs:38-45`](../../userland/nonos_tls/src/chain_walk.rs#L38-L45 "cert_valid_now")).
3. Each certificate must be signed by the next one up (`verify_link`), and that issuer must be inside its own window and be a CA (`cert_is_ca`) ([`userland/nonos_tls/src/chain_walk.rs:57-74`](../../userland/nonos_tls/src/chain_walk.rs#L57-L74 "cert_is_ca")).
4. The top certificate is trusted if the SHA-256 of its key is pinned (`is_trusted_spki_hash`). Otherwise the store is searched for a root whose subject equals the issuer of the top certificate (`find_spki_by_subject`), and the signature of the top certificate must verify under the key of that root (`anchor` in [`userland/nonos_tls/src/chain_anchor.rs:22-37`](../../userland/nonos_tls/src/chain_anchor.rs#L22-L37 "anchor")). A `devnet` build asks its throwaway local root first, which answers only for the name of the local RPC and no for every other name before any signature is checked ([`userland/nonos_tls/src/chain_walk.rs:66-72`](../../userland/nonos_tls/src/chain_walk.rs#L66-L72 "devnet")); no release builds `devnet` (`scripts/check_devnet_feature.py`). If none of these holds, the chain is refused.

Names. `matches` finds subjectAltName by walking the extension list of the certificate, not by searching its bytes, so a name planted in a public key is never read ([`userland/nonos_tls/src/cert_dns_match.rs:30-58`](../../userland/nonos_tls/src/cert_dns_match.rs#L30-L58 "matches"), `matches`). Only dNSName entries count, compared without regard to ASCII case. A `*.` wildcard covers exactly one leftmost label (`wildcard` in [`userland/nonos_tls/src/cert_dns_match.rs:59-69`](../../userland/nonos_tls/src/cert_dns_match.rs#L59-L69 "wildcard")). There is no fallback to the common name of the subject, and iPAddress entries are not read, so a host given as an address fails unless a dNSName spells it out.

Dates. A certificate is valid when notBefore is at or before the clock and notAfter at or after it, both read as `YYYYMMDDhhmmss` numbers (`cert_valid_now` in [`userland/nonos_tls/src/cert_valid_now.rs:17-34`](../../userland/nonos_tls/src/cert_valid_now.rs#L17-L34 "cert_valid_now")). Only times ending in `Z` are read, and a UTCTime year below 50 is 20xx (`cert_time_value` in [`userland/nonos_tls/src/cert_time_value.rs:17-36`](../../userland/nonos_tls/src/cert_time_value.rs#L17-L36 "cert_time_value")).

Authority. An issuer needs basicConstraints with cA true. When it carries keyUsage, keyCertSign must be set. Absent or unreadable constraints deny (`cert_is_ca` in [`userland/nonos_tls/src/cert_is_ca.rs:31-45`](../../userland/nonos_tls/src/cert_is_ca.rs#L31-L45 "cert_is_ca")).

Signatures on certificates. ECDSA P-256 with SHA-256, ECDSA P-384 with SHA-384, RSA PKCS#1 v1.5 with SHA-256 or SHA-384, RSASSA-PSS and Ed25519 are accepted (`verify_link` in [`userland/nonos_tls/src/verify_link/link.rs:21-36`](../../userland/nonos_tls/src/verify_link/link.rs#L21-L36 "verify_link")). RSASSA-PSS is checked as SHA-256 without reading its parameters (`RsaPssSha256` in [`userland/nonos_tls/src/cert_sig_alg.rs:44-47`](../../userland/nonos_tls/src/cert_sig_alg.rs#L44-L47 "RsaPssSha256")). RSA with SHA-512 and every other algorithm are refused.

Not checked. The walk reads three extensions, basicConstraints, keyUsage and subjectAltName (`OID_BASIC_CONSTRAINTS` in [`userland/nonos_tls/src/cert_is_ca.rs:18-21`](../../userland/nonos_tls/src/cert_is_ca.rs#L18-L21 "OID_BASIC_CONSTRAINTS")). Name constraints, path length limits, extended key usage and unknown critical extensions are not read. A root found by subject lends its key and nothing else: the store holds no dates, so the expiry of a root is not checked (`STORE` in [`userland/nonos_tls/src/roots/store.rs:24-31`](../../userland/nonos_tls/src/roots/store.rs#L24-L31 "STORE")). There is no revocation check of any kind.

When a chain is refused, `cert_problem` names the first finding for the error message: `NameMismatch`, `Expired`, `NotYetValid`, `UnknownIssuer` or `Unreadable`. It runs after the refusal and decides nothing (`CertProblem` in [`userland/nonos_tls/src/cert_problem.rs:22-36`](../../userland/nonos_tls/src/cert_problem.rs#L22-L36 "CertProblem")). The browser words an expired certificate as `certificate expired: the certificate of the site has expired, or this machine clock is wrong` and adds the clock reading (`sentence` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:49-68`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L49-L68 "sentence")).

## Where the roots come from

Two tables are compiled into the crate, under `userland/nonos_tls/src/roots`:

- `store.bin` holds 145 records, each the subject of a root and its SubjectPublicKeyInfo, generated from `nonos-data/cacert.pem` (`find_spki_by_subject` in [`userland/nonos_tls/src/roots/store.rs:33-49`](../../userland/nonos_tls/src/roots/store.rs#L33-L49 "find_spki_by_subject")). Every record matches a certificate in that bundle byte for byte, and the bundle holds 145 certificates. This is the issuer lookup in step 4.
- 129 pinned SHA-256 hashes of SubjectPublicKeyInfo: four generated chunks of 32 and one extra, ISRG Root X2, added by hand (`EXTRA_ROOTS` in [`userland/nonos_tls/src/roots/extra.rs:28-31`](../../userland/nonos_tls/src/roots/extra.rs#L28-L31 "EXTRA_ROOTS")). This is the pinned test in step 4 (`is_trusted_spki_hash` in [`userland/nonos_tls/src/roots/lookup.rs:19-25`](../../userland/nonos_tls/src/roots/lookup.rs#L19-L25 "is_trusted_spki_hash")).

The bundle is the root list of Mozilla in the PEM form [curl publishes](https://curl.se/docs/caextract.html). Run from the repository root:

```sh
grep -c 'BEGIN CERTIFICATE' nonos-data/cacert.pem
sed -n 4p nonos-data/cacert.pem
```

```text
145
## Certificate data from Mozilla last updated on: Wed Feb 11 18:26:30 2026 GMT
```

The two tables are not the same list. When the key of every certificate in the bundle is hashed, 98 of the 129 pinned hashes match one and 31 match none. `extract_root_cas.py` names two of those 31: `GlobalSign Root CA R1` and `Baltimore CyberTrust Root` (`STORE_GROUPS` in [`nonos-utils/extract_root_cas.py:37-95`](../../nonos-utils/extract_root_cas.py#L37-L95 "STORE_GROUPS")), and `generate_ca_store.py` lists the second as excluded (`EXCLUDED` in [`nonos-utils/generate_ca_store.py:22-29`](../../nonos-utils/generate_ca_store.py#L22-L29 "EXCLUDED")). The bundle holds neither. A server whose top certificate carries one of the 31 keys is still anchored by the hash. The 47 roots in the bundle without a pinned hash anchor through the issuer lookup.

No tool in this tree writes `store.bin` or the chunk tables. The list of committed binaries classes `store.bin` as `generated`, an output of a tool in this repository ([`scripts/baselines/prebuilt.txt:4-10`](../../scripts/baselines/prebuilt.txt#L4-L10 "generated"), `generated`), yet nothing here produces it. `generate_ca_store.py` writes one Rust file per root around a `TrustedRootCa` type that `nonos_tls` does not have (`generate_ca_file` in [`nonos-utils/generate_ca_store.py:196-216`](../../nonos-utils/generate_ca_store.py#L196-L216 "generate_ca_file")). `extract_root_cas.py` writes `TrustedRootCa` tables too, one file per group, into a `generated_store` directory beside itself (`out_dir` in [`nonos-utils/extract_root_cas.py:566`](../../nonos-utils/extract_root_cas.py#L566 "out_dir")). Files of that shape sit in `nonos-data/generated_store`, and nothing builds them. Anyone can check the tables against the bundle, as above, but no script at this commit regenerates them.

The bundle itself is pinned. `check_prebuilt.py` refuses an `upstream` file whose SHA-256 differs from its line in `scripts/baselines/upstream.sha256` ([`scripts/check_prebuilt.py:58-59`](../../scripts/check_prebuilt.py#L58-L59 "upstream"), `upstream`), and `nonos-data/cacert.pem` is classed `upstream` ([`scripts/baselines/prebuilt.txt:14`](../../scripts/baselines/prebuilt.txt#L14 "upstream")). At this commit the SHA-256 of `nonos-data/cacert.pem` matches its line in `scripts/baselines/upstream.sha256`.

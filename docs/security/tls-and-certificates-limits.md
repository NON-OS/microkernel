# TLS and certificate trust: the clock, the unauthenticated path, limits and tests

This page covers how certificate validity reads the clock, the unauthenticated path of `net.anon`, what the library does not do, and its tests.

## The clock

Callers read the clock with `rtc_now`. It asks the kernel for the hardware clock with `mk_time_rtc` and packs it as `YYYYMMDDhhmmss`. When the clock cannot be read it returns zero ([`userland/nonos_tls/src/rtc_now.rs:20-37`](../../userland/nonos_tls/src/rtc_now.rs#L20-L37 "YYYYMMDDhhmmss"), `rtc_now`). The wallet reads the clock the same way through its own copy, `rtc_stamp`, which answers `None` instead ([`userland/capsule_wallet_nonos/src/wallet/net/rtc_stamp.rs:19-32`](../../userland/capsule_wallet_nonos/src/wallet/net/rtc_stamp.rs#L19-L32 "rtc_stamp"), `rtc_stamp`).

A zero clock refuses every chain, since no notBefore is at or before zero. When the leaf names the host, the reason `cert_problem` gives is `NotYetValid`, not `Expired` (`window_problem` in [`userland/nonos_tls/src/cert_problem.rs:100-111`](../../userland/nonos_tls/src/cert_problem.rs#L100-L111 "window_problem")). The comment on `rtc_now` says expired; `cert_problem` says not yet valid.

`MkTimeRtc` reads the battery-backed clock on every call (`sys_time_rtc` in [`src/syscall/microkernel/time/rtc.rs:35-55`](../../src/syscall/microkernel/time/rtc.rs#L35-L55 "sys_time_rtc")). On x86_64 that is the CMOS clock, and `unix_timestamp` always returns a value there ([`src/arch/wall_clock.rs:29-31`](../../src/arch/wall_clock.rs#L29-L31 "unix_timestamp"), `unix_timestamp`). On aarch64 it is a PL031 at the address the device tree names. On riscv64 no hardware clock is read. Where the hardware gives nothing on those two, the answer is the running clock, which the loader set from the UEFI time (`civil_time` in [`src/arch/wall_clock.rs:40-45`](../../src/arch/wall_clock.rs#L40-L45 "civil_time")). Where neither knows a date, every chain is refused. The CMOS reading is converted to Unix seconds with no zone offset (`read_unix_timestamp` in [`src/arch/x86_64/time/rtc/read.rs:107-112`](../../src/arch/x86_64/time/rtc/read.rs#L107-L112 "read_unix_timestamp")), so it is read as UTC. A machine that keeps local time in its clock is off by its zone offset.

The desktop image has no network time. The time client, `net.ntp.client`, is compiled in by the feature its `CAPSULE_FEATURE` names, `nonos-capsule-net-ntp` ([`userland/capsule_net_ntp/Capsule.mk:9`](../../userland/capsule_net_ntp/Capsule.mk#L9 "CAPSULE_FEATURE")), and of the kernel feature sets only `microkernel-net-ntp` lists it. `make` builds `microkernel-full-gui`, which does not include it (`Cargo.toml:627-647`, `make`). Where the time client does run, `MkTimeAdjust` moves only the millisecond clock (`sys_time_adjust` in [`src/syscall/microkernel/time/read.rs:46-53`](../../src/syscall/microkernel/time/read.rs#L46-L53 "sys_time_adjust")), so certificates are still read against the hardware clock, or the running clock without that correction ([`src/sys/clock/core/time.rs:72-75`](../../src/sys/clock/core/time.rs#L72-L75 "running_unix_seconds")).

Nothing in NONOS sets the hardware clock. `write_rtc` exists, and nothing outside its own module calls it (`write_rtc` in [`src/arch/x86_64/time/rtc/write.rs:29`](../../src/arch/x86_64/time/rtc/write.rs#L29 "write_rtc")). A clock that is wrong has to be set outside NONOS, in UTC. To see what NONOS reads, run this in the Terminal. It prints the same clock, marked UTC, or `date: clock unavailable` (`run` in [`userland/capsule_terminal/src/command/builtin/nox/date.rs:22-45`](../../userland/capsule_terminal/src/command/builtin/nox/date.rs#L22-L45 "run")):

```text
date
```

Not tested in this release.

What callers do when the clock cannot be read:

- The shield refuses before the handshake, with `no clock to check the certificate against` (`run` in `userland/shield_core/src/net/tor/tls.rs:45-50`).
- The wallet refuses with a message that starts `this machine clock could not be read` (`NO_CLOCK` in [`userland/capsule_wallet_nonos/src/wallet/net/step/exchange/said.rs:34-35`](../../userland/capsule_wallet_nonos/src/wallet/net/step/exchange/said.rs#L34-L35 "NO_CLOCK")).
- The browser runs the walk with zero and shows the refusal with `the clock could not be read` in place of the clock reading (`clock` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:92-95`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L92-L95 "clock")).
- The Terminal, the model download, the audio player and `net.nym` pass zero to the walk, which refuses every chain.

The Python dates come from the clock the personality answers for Linux programs, `mk_time_millis` (`now_ms` in [`userland/capsule_linux/src/linux/call/clock.rs:37-46`](../../userland/capsule_linux/src/linux/call/clock.rs#L37-L46 "now_ms")). The kernel anchors that clock at boot to the time in the [boot handoff](../overview/glossary-amnesic-boot.md#boot-handoff), or to the hardware clock when the handoff carries none (`resolve_epoch_ms` in [`src/sys/clock/core/init.rs:45-51`](../../src/sys/clock/core/init.rs#L45-L51 "resolve_epoch_ms")). The loader fills the handoff from the firmware `GetTime`, read as UTC (`get_uefi_time_epoch` in [`nonos-bootloader/src/handoff/timing.rs:25-48`](../../nonos-bootloader/src/handoff/timing.rs#L25-L48 "get_uefi_time_epoch")). On the desktop image, with no network time, a wrong firmware clock breaks the Python certificate checks too.

## The unauthenticated path

`stream::connect_unauthenticated` and `server_complete_unauthenticated` finish a handshake without `verify_chain` (`server_complete_unauthenticated` in [`userland/nonos_tls/src/server_complete/entry.rs:37-42`](../../userland/nonos_tls/src/server_complete/entry.rs#L37-L42 "server_complete_unauthenticated")). CertificateVerify and Finished are still checked, so the peer proves it holds the key of the leaf it sent. Nothing ties that key to a name: the caller must do that itself (`settle` in [`userland/nonos_tls/src/stream/settle.rs:35-55`](../../userland/nonos_tls/src/stream/settle.rs#L35-L55 "settle")).

`net.anon` is the only caller, for links to relays of the Tor network, whose certificates are not expected to chain to a public root (`connect_unauthenticated` in [`userland/nonos_tls/src/stream/connect.rs:36-40`](../../userland/nonos_tls/src/stream/connect.rs#L36-L40 "connect_unauthenticated")). The SNI it sends is the address of the relay, so no fixed name marks a NONOS client (`userland/capsule_net_anon/src/link/open.rs:45-52`, `connect_unauthenticated`). After the handshake, `bind` reads the CERTS cell of the relay. It checks that the identity key the consensus published signed a signing key, that the signing key certifies the SHA-256 of exactly the TLS leaf this handshake received, and that neither certificate has expired (`bind` in `userland/capsule_net_anon/src/link/bind/verify.rs:26-57`).

`net.anon` also carries the only TLS 1.2 client among the NONOS capsules, `tls12`; Linux programs built on OpenSSL bring their own. It is tried once, on a fresh connection, only when a relay answers the TLS 1.3 hello with `handshake_failure` (40) or `protocol_version` (70) (`refuses_tls13` in [`userland/capsule_net_anon/src/link/fallback.rs:28-30`](../../userland/capsule_net_anon/src/link/fallback.rs#L28-L30 "refuses_tls13")). It offers ECDHE over P-256 with ChaCha20-Poly1305 or AES-256-GCM, refuses a server whose random carries the TLS 1.3 downgrade mark, and binds the certificate of the relay through the same CERTS cell ([`userland/capsule_net_anon/src/link/tls12/mod.rs:59-61`](../../userland/capsule_net_anon/src/link/tls12/mod.rs#L59-L61 "Tls12Error"), `Tls12Error`). `nonos_tls` itself has no downgrade path.

## What it does not do

- No TLS 1.2 or older. The browser says `This site only speaks TLS 1.2, which this browser does not support yet.` (`Tls12Only` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:56-58`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L56-L58 "Tls12Only")).
- No HelloRetryRequest: the handshake ends instead.
- No session resumption, pre-shared keys or 0-RTT. A NewSessionTicket is read past and dropped (`take` in `userland/nonos_tls/src/app_reader.rs:67-72`).
- No client certificates. A CertificateRequest gets an empty Certificate.
- No revocation: no OCSP, no CRL and no stapled status.
- No KeyUpdate. A `Stream` ends at one (`KEY_UPDATE` in [`userland/nonos_tls/src/stream/dispatch.rs:34-39`](../../userland/nonos_tls/src/stream/dispatch.rs#L34-L39 "KEY_UPDATE")).
- No ALPN and no Encrypted Client Hello.
- No `rsa_pss_rsae_sha512` and no RSA with SHA-512 on certificates.
- No name constraints, path length limits or extended key usage.
- CertificateVerify accepts `rsa_pkcs1_sha256` (0x0401), which RFC 8446 section 4.4.3 does not allow in that message (`verify_cert_verify` in [`userland/nonos_tls/src/cert_verify_msg/verify_cert_verify.rs:21-44`](../../userland/nonos_tls/src/cert_verify_msg/verify_cert_verify.rs#L21-L44 "verify_cert_verify")).

## Tests

`userland/tls_proofs` is the [proof crate](../overview/glossary-peer-list.md#proof-crate) for this client. It compiles the source files of the crate itself by `#[path]` ([`userland/tls_proofs/src/modules_cert.rs:20-24`](../../userland/tls_proofs/src/modules_cert.rs#L20-L24 "cert_at"), `cert_at`), and its stand-in libc answers crypto calls with the handlers of the crypto capsule itself ([`userland/tls_proofs/shim/src/server.rs:20-24`](../../userland/tls_proofs/shim/src/server.rs#L20-L24 "dispatch"), `dispatch`). Its inputs are the RFC 8448 handshake trace, a chain served by a re-signing gateway, a server played in `userland/tls_proofs/src/tests/fake_server.rs`, and a certificate and hello shape taken from a live relay of the Anyone network, which `net.anon` joined before it moved to Tor.

Among its tests:

- `a_chain_longer_than_ten_is_refused_before_any_signature` ([`userland/tls_proofs/src/tests/chain_length.rs:38`](../../userland/tls_proofs/src/tests/chain_length.rs#L38 "a_chain_longer_than_ten_is_refused_before_any_signature")).
- `a_zero_clock_refuses_everything` ([`userland/tls_proofs/src/tests/chain_validity.rs:47`](../../userland/tls_proofs/src/tests/chain_validity.rs#L47 "a_zero_clock_refuses_everything")).
- `a_name_hidden_in_the_public_key_is_not_claimed` ([`userland/tls_proofs/src/tests/chain_names_forged.rs:43`](../../userland/tls_proofs/src/tests/chain_names_forged.rs#L43 "a_name_hidden_in_the_public_key_is_not_claimed")).
- `a_certificate_after_the_signature_is_refused` ([`userland/tls_proofs/src/tests/flight_order.rs:40-41`](../../userland/tls_proofs/src/tests/flight_order.rs#L40-L41 "a_certificate_after_the_signature_is_refused")).
- `the_hello_offers_tls13_alone` ([`userland/tls_proofs/src/tests/tls13/only.rs:41-42`](../../userland/tls_proofs/src/tests/tls13/only.rs#L41-L42 "the_hello_offers_tls13_alone")).
- `a_key_update_ends_the_session_and_a_ticket_does_not` ([`userland/tls_proofs/src/tests/stream_records.rs:79`](../../userland/tls_proofs/src/tests/stream_records.rs#L79 "a_key_update_ends_the_session_and_a_ticket_does_not")).

`cargo test` in the crate runs 166 tests on this tree, all passing. Two more compile only behind a feature, because they need the network or a TLS 1.2 server: `live_relays_complete_the_handshake` under `live-relays` ([`userland/tls_proofs/src/tests/live_relay.rs:50-52`](../../userland/tls_proofs/src/tests/live_relay.rs#L50-L52 "live_relays_complete_the_handshake")) and `record_openssl_tls12` under `record-fixtures` ([`userland/tls_proofs/src/tests/tls13/record.rs:25-29`](../../userland/tls_proofs/src/tests/tls13/record.rs#L25-L29 "record_openssl_tls12"), [`userland/tls_proofs/Cargo.toml:39-43`](../../userland/tls_proofs/Cargo.toml#L39-L43 "features")). The fuzz workflow runs three targets on it, `tls_cert`, `tls_record` and `tls_inproc_verify`, from the `ci` list of `fuzz/targets.json` ([`fuzz/targets.json:39-51`](../../fuzz/targets.json#L39-L51 "tls_record")). The TLS 1.2 client of `net.anon` has its own crate, `userland/anon_tls12_proofs`, which replays handshakes recorded from an OpenSSL server; `proofs-anon_tls12_proofs` passed with 34 tests.

To run the TLS tests on a build machine:

```sh
cd userland/tls_proofs && cargo test --release
```

Not tested in this release.

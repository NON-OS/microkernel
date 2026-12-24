# nsh on a NØNOS guest: what has been run

The runs of this runbook on booted guests, step by step, with what each one showed. Part of [the runbook](nsh-vps-runbook.md), which says what a development guest can prove and what runs where.

- **Host side, over real TCP (done).** `nshd` and `nsh-fixture-client` from
  `userland/nsh_server_proofs`, with attestation enforced by the real
  NONOSATT checker: admitted, a command run (`nsh-live-42`), a clean exit.
  With `NSHD_RECORDS=<dir>`, the host kept the record owner-only in that
  directory ([`userland/nsh_server_proofs/src/bin/nshd.rs:23-24`](../../userland/nsh_server_proofs/src/bin/nshd.rs#L23-L24 "NSHD_RECORDS"),
  [`userland/nsh_record_store/src/store.rs:17-18`](../../userland/nsh_record_store/src/store.rs#L17-L18 "owner-only")).
- **The session, in memory (done).** `nsh_server_proofs` `session_shell`:
  the real client logs in to the real server, and lines run through the
  shared shell exactly as nsh.front wires it ([`userland/nsh_server_proofs/src/tests/session_shell.rs:17-21`](../../userland/nsh_server_proofs/src/tests/session_shell.rs#L17-L21 "nsh")).
- **The line editor over the session, in memory and over TCP (done).**
  `nsh_server_proofs` `session_term`: the raw keys of the real client reach the
  shell behind a terminal as nsh.front wires it, are echoed and drawn back
  sealed, and each command is recorded once, whole. Host side, `nshd` with
  `NSHD_SHELL=nonos` ([`userland/nsh_server_proofs/src/bin/nshd.rs:51`](../../userland/nsh_server_proofs/src/bin/nshd.rs#L51 "NSHD_SHELL")) served that shell to `nsh-fixture-client --tty` over
  real TCP through the full attested handshake, recorded with asciinema; the
  record `NSHD_RECORDS` kept held exactly the commands run.
- **Step 1, up to the seal (done).** `nonos-dev-image --nsh` made the copy
  and its throwaway keys, wrote both features into the copy `nonos.toml`,
  and baked the devkit identity into the nsh.front of the copy. The seal then
  needs every derivation of the image, including the Linux userland, whose
  sources a build machine fetches over the network.
- **The probe and the live enrolment, in memory and over loopback TCP
  (done).** `nsh_server_proofs` `probe` and `devkit_live`
  ([`userland/nsh_server_proofs/src/tests/mod.rs:64`](../../userland/nsh_server_proofs/src/tests/mod.rs#L64 "probe"), [`userland/nsh_server_proofs/src/tests/mod.rs:32`](../../userland/nsh_server_proofs/src/tests/mod.rs#L32 "devkit_live")).
- **Steps 1 and 2 on a guest (done, under TCG).** `nonos-dev-image
  --profile standard --nsh --offline` sealed in about two hours on 4 cores
  with no KVM; `tools/nonos-drive` booted it with `--forward 2222:2222`
  (QEMU ran `hostfwd=tcp:127.0.0.1:2222-:2222`). The serial log shows
  `[SPAWN] name=nsh.attest ... caps=0x0000000080000019` and
  `[SPAWN] name=nsh.front ... caps=0x000000000000001D`, both
  `[ZK-ATTEST] ok ... vendor`, then the setup wizard. Setup has a lock-screen step (a passphrase of at least 8
  characters, typed twice) after the computer name; a drive script must
  type it. With Direct chosen and applied, the Terminal `ping 10.0.2.2`
  was answered and `ps` showed nsh.attest and nsh.front idle.
- **Step 3 on a guest (refused).** nsh-probe, before and after Direct:
  `the host closed the connection before its HOST_PROOF`, the guest
  answering the forwarded SYN with a reset. nsh.front never listens on
  these images: every desktop profile, its development twin included,
  builds `nonos-capsule-net-core`, whose `net.tcp` service answers CONNECT,
  SEND, RECV, CLOSE, STATE and POLL and refuses LISTEN and ACCEPT as an
  unknown operation (`capsule_net_core/src/server/handlers/tcp/dispatch.rs`).
  net.sockets reports that to nsh.front as no transport, and nsh.front asks
  again every 500 ms. Only the input test kernels build the separate
  `capsule_net_tcp`, which has both. Steps 3 to 6 wait on a listening
  `net.tcp` in net.core; any capsule holding Network can reach that service
  directly, so it would have to keep the Direct-only rule net.sockets keeps.
  net.core now answers LISTEN and ACCEPT for net.sockets alone and only on
  the Direct route ([`userland/capsule_net_core/src/listeners/gate.rs:27-28`](../../userland/capsule_net_core/src/listeners/gate.rs#L27-L28 "listen_allowed")); this step is to be
  run again on an image built with it.
- **Step 3 again, with the listener (refused at HOST_PROOF).** An image
  with the passive open and nsh.front
  reopened listener, booted the same way on 3 CPUs and 6 GiB.
  With Direct chosen nsh.front now listens: the connection of nsh-probe through
  127.0.0.1:2222 is taken, its HELLO read and answered. Every probe ended
  at once with `nsh-probe: the host was refused before its attestation:
  Aborted(Busy)`. Before HOST_PROOF the server answers `BUSY` only for
  `Why::Attest` ([`userland/nsh_server/src/server/proof.rs:34-35`](../../userland/nsh_server/src/server/proof.rs#L34-L35 "Attest"), [`userland/nsh_server/src/why.rs:59`](../../userland/nsh_server/src/why.rs#L59 "Attest")): the document or the
  entries nsh.front asked nsh.attest for did not come back. The kernel
  printed no `[ATTEST] refused` line, which `MkAttestDoc` prints on every
  refusal ([`src/syscall/microkernel/attest_doc.rs:81`](../../src/syscall/microkernel/attest_doc.rs#L81 "ATTEST")), so the kernel was not asked for a document, or the entries call
  failed; both capsules stayed up (`ps`: nsh.attest idle, nsh.front
  running). nsh.front drops `Event::Refused` and holds no Debug, so the
  host `Why` is shown nowhere on the guest. Which of the two relayed
  calls fails is the next thing to find; steps 4 to 6 wait on it.
  A second image, a later build, on the QEMU 8 of this host.2, OVMF and
  swtpm (TCG, 4 CPUs, 8 GiB) gave the same: before Direct was chosen a
  connection to 2222 closed at once; with Direct the probe was refused
  `Aborted(Busy)` about 50 ms after it connected.
- **Saying which relay fails.** nsh.front writes one line when a relay to
  nsh.attest fails (`[NSH-FRONT] attest relay doc: ...` or `entries`, with
  the reason and how long it took; [`userland/capsule_nsh_front/src/relay_said.rs:59-63`](../../userland/capsule_nsh_front/src/relay_said.rs#L59-L63 "line")). `MkDebug` needs the
  Debug capability, so nsh.front takes Debug as an optional capability,
  folded in by `serial_debug_cap()` ([`userland/capsule_nsh_front/Capsule.mk:20-23`](../../userland/capsule_nsh_front/Capsule.mk#L20-L23 "Debug")): a development twin, built with
  `capsule-serial-debug`, grants it, and every image a release loader boots
  is built without that feature ([`tools/nix/config.nix:74-76`](../../tools/nix/config.nix#L74-L76 "serial")), so its nsh.front
  holds 0x1D as before ([`userland/capsule_nsh_front/Capsule.mk:19`](../../userland/capsule_nsh_front/Capsule.mk#L19 "CAPSULE_REQUIRED_CAPS")). Boot an image with both and read the serial log
  for that line after a probe.
- **Steps 3 and 3a on a guest (done, under TCG).** An image with
  the answers of the nsh.attest carrying their header, on this host
  QEMU 8.2, OVMF and swtpm through tools/nonos-qemu, 4 CPUs, 8 GiB, a
  fresh data disk, `--forward 2222:2222`, setup walked by keys with Direct
  (two Down presses on step 6). nsh.attest spawned with caps 0x80000019 and
  nsh.front with 0x11D, both `[ZK-ATTEST] ok ... vendor`. nsh-probe took
  the host proof in about a second and wrote `doc`, `entries`, `found`
  and `releases`: one PCR 4 application (the loader), PCRs 8 and 9, and 15
  Network holders with nsh.front the one at 0x11d. `nsh` with that
  `releases` file was refused at PCR 14 as above, exit 255. On the image
  before that change the probe was refused BUSY at HOST_PROOF and the guest
  said `[NSH-FRONT] attest relay doc: the answer was not a whole frame`.
- **Quiet clients and reconnects on a guest (done, under TCG).** Images
  from three successive builds booted by tools/nonos-drive on
  the flake QEMU 11.1.1 with `--forward 2222:2222` and Direct chosen. A
  client that connected and sent nothing was closed after 30.2 s, the
  handshake bound, not at the first empty read of nsh.front; probes
  run back to back were each taken by the listener nsh.front keeps open.
  On the second build the serial line read `[NSH-FRONT] attest relay doc: the
  answer was not a whole frame, after 12 ms` on the first probe of the boot;
  on the third the probe passed HOST_PROOF with a 27,288-byte document.
  The hello bound is now 5,000 ms ([`userland/capsule_nsh_front/src/hello.rs:25`](../../userland/capsule_nsh_front/src/hello.rs#L25 "HELLO_MS")),
  so a silent client is closed sooner than in these runs.
- **Driving setup.** Under TCG the slow hash of the lock screen can take the
  second entry before the field is ready; check the review screen (step 14
  of 14) reads `Network: direct` before the last Enter, and type the
  passphrase again where the screen still asks for it.

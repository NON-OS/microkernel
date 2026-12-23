# 0.9.4 rows: applications, runtimes, installation

Roadmap: [os.md](../../roadmap/os.md), [city.md](../../roadmap/city.md),
[runtimes.md](../../roadmap/runtimes.md),
[updates.md](../../roadmap/updates.md),
[accessibility.md](../../roadmap/accessibility.md).

## Desktop applications

Each measured against what macOS, Windows and GNOME ship, on the same
machine, from booted screenshots.

| Row | Gate | Area | Status |
|---|---|---|---|
| O-A1 | the City, window manager and compositor at 60 frames per second at 1080p and 4K (existing D2, U6) | desktop | open |
| O-A2 | input to photon under 16 ms, measured with a camera | desktop | open |
| O-A3 | terminal: vttest passes; Unicode, emoji, true colour, ligatures | platform | open |
| O-A4 | terminal: 10,000 lines per second scroll; latency against the fastest terminals (existing CMP-TRM) | platform | open |
| O-A5 | browser: the top 100 sites usable, recorded | desktop | open |
| O-A6 | browser: WPT subsets and test262 pass counts, published | desktop | open |
| O-A7 | browser: page load and memory against Firefox and Chromium (existing CMP-BRW) | desktop | open |
| O-A8 | browser: every fetch over Tor or Nym; no fingerprintable field beyond the set of the Tor Browser; script sandboxed; parsers fuzzed | desktop | open |
| O-A9 | files: copy, move, search, previews, external drives | desktop | open |
| O-A10 | settings: every setting the system has, searchable | desktop | open |
| O-A11 | login and lock | desktop | open |
| O-A12 | setup wizard: first boot to a working desktop in every step. Every screen setup draws keeps a golden at 1080p and 4K, with the review naming refused answers and on an install, and the Qwen step with its tier rows (`userland/setup_screen_proofs`). Open: a booted run through every step | desktop | built (goldens on the host; no booted run) |
| O-A13 | editor with language servers for Rust, C, Python, Go and JavaScript | platform | open |
| O-A14 | wallet: receive, send, history on a mainnet fork | desktop | open |
| O-A15 | chat over SimpleX | desktop | open |
| O-A16 | media: images, audio and video play; formats listed | desktop | open |
| O-A17 | calculator, clock and document viewers | desktop | open |
| O-A18 | process manager: the City and the kernel process list agree every frame (existing I1) | desktop | open |
| O-A19 | proof panel: each running program proof and receipt | desktop | open |
| O-A20 | the Agora window: search, reviews, receipts, the eleven install gates in words | desktop | built: one sentence per gate (`userland/capsule_app_store/src/store/ui/gates.rs`) for the gates of `userland/market_proto/src/readiness.rs`; not yet recorded on a booted image at 1080p and 4K |

## Linux applications

| Row | Gate | Area | Status |
|---|---|---|---|
| O-L1 | the 200 most installed packages run their own test suites, pass counts against Linux (existing O-LNX) | platform | open |
| O-L2 | graphical Wayland applications in a City window | platform | open |
| O-L3 | aarch64 Linux binaries on the M5 | platform | open |
| O-L4 | every escape attempt from the Linux box refused and shown in the attack suite | platform | open |

## Runtimes and compilers

Each with its upstream test suite on a booted NØNOS and the pass count
against Linux on the same machine.
A booted measurement of seven of these suites, outside any gate, is in
[runtime suites booted on NØNOS](runtimes-booted.md).

| Row | Gate | Area | Status |
|---|---|---|---|
| O-R1 | Rust: the std test suite (A1: 502 of 504 booted, 0 failed; 511 of 512 on Linux) | platform | passed |
| O-R2 | C: the NØNOS libc against libc-test. On a development image with the `nonos-tool-capsules` feature (sha256 2a314d95…512f432c37, KVM), libc-test 63e36e9 gives SUMMARY total 343 pass 305 fail 27 crash 4 timeout 2 skip 5; stock musl 1.2.6 on Linux gives 343 pass 316 fail 19 crash 2 timeout 1 skip 5. `tools/nonos_libc_compare`: 301 pass on both, 4 pass only on NØNOS, 15 pass only on Linux. The 15: functional popen, pthread_cancel (timeout), sem_open (crash), socket, spawn, utime, vfork; regression lseek-large, malloc-oom (crash), pthread_cond_wait-cancel_ignored, pthread_create-oom (crash), sem_close-unmap (crash), sigaltstack, sigreturn, statvfs. Fixed since, awaiting a booted run: the path of the utime through a file is ENOTDIR; a seek past the largest file is kept and only the write there refused; a signal a thread raises at itself is delivered, with the mask of its handler, SA_RESETHAND, SA_SIGINFO and SA_ONSTACK on the sigaltstack, for sigaltstack and sigreturn; statvfs reports the byte budget of the store and what is free of it, which vfs USAGE now answers. Decided for 0.9.4: socket gets loopback listen for a capsule holding the network grant, with listening on any other address still nsh.front alone; statvfs reads a capacity figure the vfs USAGE op reports; spawn runs against an `echo` program in the store; popen runs the system shell installed as /bin/sh. Documented divergences, each a stated refusal rather than a failure: vfork (no fork), named semaphores of another process (no memory shared between processes; sem_open of a name another process made answers EACCES, while a name works within the process that made it, awaiting a booted run), a signal from another process (none reach a native process; one from another thread of the process is taken as the call the target is in returns, awaiting a booted run), and the second half of so popen, whose shell sends its parent SIGUSR1 with kill: /bin/sh (userland/capsule_sh, development images) runs its `read` and `test`, and the test fails there. spawn runs against /capsules/echo (userland/capsule_echo). From the same run console: pthread_cancel times out with no cancellation delivered, and pthread_cond_wait-cancel_ignored fails because the wait does not act on cancellation, which deferred cancellation now handles: a cancel ends a futex wait at once with EINTR, masked included, as pthread_cond_wait masks it (awaiting a booted run); the first case of pthread_cancel, asynchronous cancellation of a thread spinning in for (), needs the kernel to interrupt a running thread; the two oom crashes were charged to the wrong test: malloc-oom and pthread_create-oom pass, and the test after each (pthread-robust-detach, pthread_exit-cancel) dies once pthread_create answers EAGAIN in memory the oom test keeps, while the runner progress mark, rewritten by truncate and write, was left naming the oom test. The mark is now one fixed-width write that says on the console when it fails. A later booted run, on a third image (sha256 657ff4ec…227fe4947e, KVM) on 2026-12-16, gives total 345 pass 317 fail 19 crash 3 timeout 1 skip 5, against pass 322 for stock musl on Linux ([runtimes-booted.md](runtimes-booted.md#a-third-image-2026-12-16)). Done when NØNOS passes every test Linux passes except these divergences | platform | open |
| O-R3 | C++: libc++ test suite. `userland/nonos_libcxx/build.sh` builds libc++.a for x86_64, and `build-libcxx-test.sh` with ONLY=std/containers links 1521 tests into one static-pie runner (sha256 9f154476…20fc43db), 516 left out by the selector (requires 373, expected 66, unsupported 62, reads 14, other 1) and one that failed to build in that run: list.modifiers/insert_range, given the GCC-only `-fconstexpr-ops-limit`. The selector keeps a conditioned flag only when its feature is one of FEATURES ([`select.py:74`](../../../tools/nonos_libcxx_tests/select.py#L74 "cond not in FEATURES")), so that test now gets `-fconstexpr-steps` alone, pinned by `test_a_gcc_only_flag_never_reaches_clang`; the runner has not been rebuilt since. Not yet run on a booted image; the other std/ directories not yet built | platform | open |
| O-R4 | Go: go test std. Partial run, batches 1-3 of 22 (the third cut short): 16 packages, 6 pass (crypto/x509, encoding/gob, encoding/json/internal/jsonwire, encoding/json/v2, html/template, runtime), 6 fail (compress/gzip, encoding/json, net/http, net/http/cookiejar, net/http/httptest, net/rpc), 3 crash (crypto/tls exits 1 before any test, net/http/pprof exits 2 at start, net/http/internal/http2 passes 219 tests then hits the per-package timeout), 1 unfinished (net/http/httputil); 4,795 tests pass, 13 fail, 216 skip. Five packages reached the 1,320 s per-package timeout, which points to hangs in net/* and encoding/json. The Linux reference for the same batches passes 258, skips 121 and fails 2. The full 22 batches need about 20-30 hours | platform | open |
| O-R5 | Python: the full regrtest; pip installs offline from the package drive | platform | open |
| O-R6 | JavaScript: test262 standalone; the Node core subset | platform | open |
| O-R7 | WASM: the spec tests | platform | open |
| O-R8 | Zig, Java and Ruby: each its upstream suite, added on demand | platform | open |
| O-R9 | rustc and cargo build ripgrep on NØNOS (A2.2) | platform | open |
| O-R10 | clang and lld build sqlite, and sqlite passes its own tests | platform | open |
| O-R11 | go build builds a real program | platform | open |
| O-R12 | NØNOS builds its own userland tools on NØNOS | platform | open |
| O-R13 | every Linux call the stock toolchains make is served (A2.0). The row measures the Linux personality, `userland/capsule_linux`. Of the 88 calls the host builds of cargo, clang, gcc, clang++ with lld and go made under strace (`userland/capsule_linux/abi/toolchain-calls.txt`), 88 are served. Of the 373 x86_64 calls, 256 are served, 117 are refused on purpose and none is unserved (`python3 tools/nonos-linux-coverage --list --needed userland/capsule_linux/abi/toolchain-calls.txt`): `splice`, `tee`, `vmsplice` and `remap_file_pages` answer `ENOSYS`, the answer Go and Rust std read as no zero-copy path before they copy with read and write, and `process_mrelease` answers `EPERM`, as `process_vm_readv` does ([`refused_own.rs:34`](../../../userland/capsule_linux/src/linux/serve/refused_own.rs#L34 "process_mrelease")). The calls of the musl toolchains on the packages drive are named only by a booted run, which is not yet shown | platform | open |
| O-R14 | every runtime above on aarch64 (A3) | platform | open |
| O-R15 | `nonos dev`: new, grant, build (which signs: the tag, the v5 trailer and the receipt), prove, run, publish, and `import` to install on another machine, end to end on a booted image | platform | open |
| O-R16 | an SDK and documentation an outside developer follows to publish an application, tested by one | platform | open |

## Installer, updates, recovery

| Row | Gate | Area | Status |
|---|---|---|---|
| O-I1 | install beside Windows and instead of Windows, encrypted, under 10 minutes. Over a whole disk, Windows included, the install leaves the NONOS table alone in both copies and writes only its own regions; the data volume is keyed by the TPM on the first boot (`userland/nonos_disk/tests`). Open: beside Windows on one disk, which the fixed sectors of the store and plan rule out; a timed booted install | platform | partial (whole disk only; no booted run) |
| O-I2 | install beside macOS on the M5 (see M5 rows) | apple | open |
| O-I3 | a reproducible build: a second machine rebuilds the release image to the same digest | release | open: two builds of cb91f77aab on one machine (`tools/nonos-image-twice --profile city`) differ in 136 bytes (f3987f76…5976 and d9fb0ad8…7dac): the GPT disk and partition GUIDs and their CRCs, which `nonos-mk-usb-img` in mk/20-build.mk draws at random, and FAT entry timestamps from the build clock (STARTUP.NSH, two directories, one firmware file). Every other byte matches. The aarch64 ESP is byte-identical across two clean builds of fa813933f3 |
| O-I4 | self-update fetched over Tor or Nym from any mirror or peer, verified by signature, installed to the spare slot (existing O-UPD) | platform | open |
| O-I5 | automatic rollback after a failed boot | platform | open |
| O-I6 | delta updates, verified as the full image digest | platform | open |
| O-I7 | the rollback floor refuses an older signed image | platform | open |
| O-I8 | data migration between versions, user data intact | platform | open |
| O-I9 | uninstall leaves the other system booting and its data intact. X on the disks screen of the installer, and `install-cli remove`, clear what makes a disk start and open as NONOS and refuse, unwritten, any disk whose table is not the four NONOS partitions alone (`userland/nonos_disk/src/remove`). Open: a booted run | platform | built (no booted run) |
| O-I10 | recovery mode from the boot menu. Key 5 boots Recovery: no network driver or service, no setup, Files and the Editor of the optional apps (`userland/recovery_proofs`). Open: a booted run | platform | built (no booted run) |
| O-I11 | restore from backup to a new machine. Open: no backup exists; the data volume is keyed by the TPM of the machine that made it, so a restore needs a way to carry that key | platform | open |

## Localisation and accessibility

| Row | Gate | Area | Status |
|---|---|---|---|
| O-T1 | a translation workflow; English, then Spanish, French, German, Portuguese, Chinese, Japanese, Arabic, Russian, Hindi | desktop | open |
| O-T2 | right-to-left layouts correct in every window | desktop | open |
| O-T3 | every keyboard layout; input methods for Chinese, Japanese and Korean | desktop | open |
| O-T4 | keyboard-only use of every screen (existing U5) | desktop | open |
| O-T5 | a screen reader reads every screen | desktop | open |
| O-T6 | contrast at least 4.5:1 everywhere, checked from screenshots | desktop | open |
| O-T7 | text scaling to 200% with no clipped text | desktop | open |
| O-T8 | reduced motion honoured by the City and every animation | desktop | open |

## Power

| Row | Gate | Area | Status |
|---|---|---|---|
| O-P1 | battery life idle, browsing and inference against the stock system on the same laptop | platform | open |
| O-P2 | the Hardware Oracle re-plans on battery and heat (T15) | engine | open |

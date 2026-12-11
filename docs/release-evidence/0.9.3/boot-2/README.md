# Boot 2: Linux catalogue apps on the Standard development image

- **Run:** `make dev-image PROFILE=standard` of the 0.9.3 tree with the 30 s prove wait of the store, the Terminal echo fix and the relay `b3sum` check, plus five security recipes (gpg, yara, radare2, curl, wget). Throwaway keys. QEMU (TCG), 8 GiB, 4 vCPUs, `intel-iommu`, a fresh disk, an amnesic session, driven by `tools/nonos-drive`; packages from `tools/nonos-mirror-relay` with the 24 pins of the image. 27 October 2026.
- **How results were read:** a Terminal run keeps its output in its window, so each result below is read from the Terminal. Each run printed `[LINUX] policy bound: from=market listing=<its listing> mask=...` with the mask its recipe asks.

## Works

| App | Run | Result |
|---|---|---|
| age | encrypt `/etc/passwd` with a passphrase typed twice, then decrypt it | status 0 twice; the plaintext prints; the passphrase is not shown |
| flac | encode raw input read from stdin, then decode it | status 0 twice; input redirected from a file now reaches the program |
| minisign | generate a key, sign `/etc/passwd`, verify | status 0 each; `Signature and comment signature verified` |
| vim | `vim -es -c 'put ="hello"' -c wq /root/a.txt`; `vim --version` | status 0 twice |
| yara | a rule matching "root" against `/etc/passwd` | `r /etc/passwd`, status 0 |
| curl | `curl --version` | status 0, curl 8.14.1; the run asked for the network role |
| curl | `curl -sS -o /root/e.html https://example.com/` | `curl: (6) Could not resolve host`, status 6: no anonymity directory was reachable, and the request never went direct |

git also committed in a fresh repository (status 0).

## Fails

- **gpg:** every run ended with status 2 and `can't disable core dumps`, because prlimit64 refused RLIMIT_CORE = 0. Fixed in boot 3.
- **lame:** encoding and decoding both end on signal 11 after four ioctl calls and an mmap. Open.
- **radare2:** started before its install ended, so its program was still held, which is correct; the message now says "still being installed". `r2 -v` failed to load `libr_io.so.5.9.0` with `Permission denied`. Open; radare2 is not listed.
- **git:** `cannot run maintenance` after a commit, and `git log` drew its pager over the scrollback.

## Slowdown

About 4 h 20 min into the boot, `[DIAG] ipc.call unanswered vfs_pool` lines start, and later installs fail (`the store never settled`, `no package index`). No prove job ran in this boot, so the prover is not the cause.

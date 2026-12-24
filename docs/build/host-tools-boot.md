# Host tools: boot and drive

The host tools that boot a sealed image, drive it and serve package mirrors to a guest; part of [Host tools](host-tools.md).

## Boot and drive

| tool | what it does | run by | example |
|---|---|---|---|
| `tools/nonos_qemu`, started by `tools/nonos-qemu` | boots a sealed image under QEMU on a q35 machine with UEFI firmware; `devices` adds a virtio display and RNG, a USB controller, Intel HD Audio, a network card unless `--net off`, a [TPM](../overview/glossary-stark-proof.md#tpm) on a CRB interface with `--tpm`, and a QMP control socket ([`tools/nonos_qemu/machine.py:130-142`](../../tools/nonos_qemu/machine.py#L130-L142 "ingress_path")); each boot lays the system partition and the variable store fresh, and `--keep-machine` boots on that of the last boot instead (`disk.vars_store`, `tools/nonos_qemu/disk.py`) | `make boot`, `make dev-boot` and `nix run .#qemu` (`qemu`, [`tools/nix/apps.nix:43-53`](../../tools/nix/apps.nix#L43-L53 "qemu")) | `nix run .#qemu -- --tpm --headless --timeout 600` |
| `tools/nonos-dev-image` | builds the [development image](../overview/glossary-claim-epoch.md#development-image) of a [build profile](../overview/glossary-boot-root-record.md#build-profile), that of the `qemu` profile unless `--profile` names another, in a copy of the checkout under `target/dev/tree`, and seals it with throwaway keys made in that copy (`TREE`, `tools/nonos-dev-image:18-45`) | `make dev-image` (`DEV_ATTR`, [`mk/top/dev.mk:9`](../../mk/top/dev.mk#L9 "DEV_ATTR")) | `make dev-image PROFILE=hardened` |
| `tools/nonos-drive` | boots an image headless with a software TPM, then drives it from a list of input steps over the QEMU control socket, taking screenshots (`QMP`, `tools/nonos-drive`, `tools/nonos_drive/`); an `until` step that times out first writes the registers of every CPU and the code at the PC of each one to `DIR/stuck.txt` (`tools/nonos_drive/dump.py`) | by hand | `python3 tools/nonos-drive --image IMG --out target/drive shot:start` |
| `tools/nonos-drive-batch` | boots an image once and runs a file of rows on it, each row a list of drive steps, writing one evidence record per row to `evidence.jsonl` in the output folder; a row that fails or errors does not stop the rows after it (`run_rows`, `tools/nonos_drive/batch.py`) | by hand | `python3 tools/nonos-drive-batch --rows rows.txt --image IMG --out target/batch` |
| `tools/nonos-test-image`, `tools/nonos-drive-rows` | the first builds the shared test image with `tools/nonos-dev-image` and stamps it by sha256; the second walks every row of `tools/nonos_test_image/rows.toml` on that image in the fewest boots, one result per row (`plan`, `tools/nonos_test_image/rows.py`; `walk`, `tools/nonos_test_image/walk.py`) | `make test-image`, `make test-rows` | `python3 tools/nonos-drive-rows --plan` |
| `tools/nonos-kernel-replay` | boots the real loader of a sealed image under QEMU with kernels it must refuse, each after a control boot of the image as sealed, and judges each refusal by the loader's own line on serial (`walk`, `tools/nonos_kernel_replay/walk.py`; the lines, `tools/nonos_kernel_replay/words.py`) | by hand | `python3 tools/nonos-kernel-replay --image IMG --plan` |
| `tools/nonos-mirror-relay` | serves five package mirrors to a booted guest over plain HTTP on loopback, fetching each path over HTTPS and caching it, and a package the market catalogue lists only as the bytes its lock pins (`HOSTS`, `tools/nonos-mirror-relay:52`; `tools/nonos_mirror_relay/pins.py`) | by hand | `nix develop --command python3 tools/nonos-mirror-relay --cache target/mirror-cache` |

[Make targets](make-targets.md) lists every option of a QEMU boot.

### Drive a booted image

`nonos-drive` starts `nix run .#qemu` with your image, `--tpm`, `--headless` and the [serial console](../overview/glossary-rollback-index.md#serial-console) written to `serial.log` in the output folder. It waits up to 600 seconds for the QEMU control socket, runs the steps in order, and stops the machine at the end (`main`, `tools/nonos-drive:95-128`). Each step is a word and an argument (`run`, `tools/nonos-drive:67-92`):

| step | what it does |
|---|---|
| `until:TEXT` or `until:TEXT:SECS` | waits for `TEXT` on the serial console, 600 seconds unless `SECS` says otherwise |
| `wait:SECS` | sleeps |
| `shot:NAME` | saves a screenshot as `NAME.png` in the output folder |
| `key:A+B` | presses keys together, by QEMU key name: `ret`, `tab`, `esc`, `ctrl`, `alt`, `shift`, `f1`, a letter |
| `type:TEXT` | types the text |
| `move:DX,DY` | moves the mouse by `DX`, `DY` |
| `click` or `click:right` | presses and releases a mouse button |

`--steps FILE` reads more steps from a file, one per line, and skips blank lines and lines that start with `#` (`steps`, `tools/nonos-drive:104-106`). A wait that does not see its text stops the run, and the tool exits 1. Init writes `Capsules spawned` once it has started the [capsules](../overview/glossary-boot-root-record.md#capsule), and only when none failed to spawn; otherwise it writes `[INIT] capsule spawn incomplete: N failed` and the wait never ends (`report`, `src/userspace/init/spawn_report.rs`). So this boots the development image, waits for that line and takes a screenshot:

```
python3 tools/nonos-drive --image target/dev/tree/target/release/qemu-dev/nonos.img \
  --out target/drive 'until:Capsules spawned:900' wait:20 shot:desktop
```

Not tested in this release.

### Run many rows on one boot

`nonos-drive-batch --rows FILE` reads a file of rows. A row starts with a line `[id] title`, and the lines under it are its steps, one per line, in the words of `nonos-drive` and two more: `expect:TEXT` or `expect:TEXT:SECS` waits for `TEXT` on the serial console written since the row started, 60 seconds unless `SECS` says otherwise, and `absent:TEXT` fails the row when `TEXT` appears on the serial console while it runs. Blank lines and lines that start with `#` are skipped. A file with a step before any row, an id used twice, a row with no steps or a step it does not know is refused with the number of its line (`parse`, `tools/nonos_drive/batch.py`), and `--check` reads the file and stops there.

It boots the image once, like `nonos-drive`, and runs the rows in order. Each row writes its screenshots to a folder named after its id, and its record to `evidence.jsonl` as soon as it ends: its status (`pass`, `fail`, `error` or `skipped`), the step that failed and why, when it started and how long it took, the span of the serial console it covers and the last lines of that span. A row that fails or errors does not stop the next one. Before a row passes, and when one of its steps does not happen, QEMU is asked for the state of the machine; a closed monitor or a guest that panicked or shut down makes that row an `error`, and every row left is recorded as `skipped` (`run_rows`, `tools/nonos_drive/batch.py`). So does a line in which the kernel stopped for good, a `[FATAL]` or a panic line on the serial console, though QEMU still runs the guest; a row whose `expect:` waited for that very line keeps its verdict, and the rows after it are skipped (`kernel_death`, `tools/nonos_drive/batch.py`). `--out` must be an empty folder, so no screenshot of an earlier run is read as evidence of this one. `batch.json` holds the SHA-256 of the image and of the rows file, the commit and the count of each status, and the tool exits 0 only when every row passed (`main`, `tools/nonos-drive-batch`).

```
[desktop] the desktop comes up
until:Capsules spawned:900
wait:20
shot:desktop
absent:panic
```

Not tested in this release.

### Walk every row on one test image

`tools/nonos_test_image/rows.toml` lists the rows that wait for a boot, each a steps file of `nonos-drive`, and the steps files under `userland/` it leaves out, each with why; a steps file in neither list stops both tools (`unlisted`, `tools/nonos_test_image/rows.py`). Most rows walk the same way from power-on to the console of Terminal, the steps of `userland/nonos_musl/test/libc-test.steps`. That walk, up to the first Ctrl+` and the wait after it, is the prelude of a row, and the rest is its body. Rows with the same prelude and the same QEMU options share one boot: the prelude runs once, then each body, and before every body but the first the unlock and Ctrl-C that `libc-test.steps` types at the console. In a shared boot the `until:` of each body becomes `expect:`, so a line another row printed never meets it. A row that never opens the console has a boot of its own (`plan`, `tools/nonos_test_image/rows.py`). `--plan` prints the boots and their rows without booting.

The test image is made from the rows: the features the header of each row names, the image viewer, Tide and the packages drive when a row asks for it (`build_args`, `tools/nonos_test_image/__init__.py`). The walk runs only on the image whose sha256 `target/dev/test-image.json` names, since `make full` writes the same path. Every boot starts with `--fresh`, a new data disk and TPM, and `--out` must be an empty folder (`main`, `tools/nonos-drive-rows`). A row passes only when its steps all happened and its own span of the serial log holds what its tests print when they pass: each row of `rows.toml` names that in `pass`, `summary` for the `SUMMARY total` line of a suite with tests passed and no failure, crash or timeout, or a line it must or must not print, and a row without it is refused (`verdict`, `tools/nonos_test_image/judge.py`). The walk exits 0 only when every row passed and was judged. `main-stack` boots alone, since the marker it leaves in `/tmp` would read as a crash to `libc-test resume`. When the machine goes away, the row that was running is recorded as an error and the rows not yet run get one more boot; a row whose unlock lost the machine has not run, and goes first in the next boot; a row never runs twice. A prelude that fails on a machine still up skips its rows with the step it stopped at (`walk`, `tools/nonos_test_image/walk.py`). `go-std` runs the one batch of the Go std tests that the image is built with, `[store] go_std` of `nonos.toml`, 1 unless set ([`tools/nix/config.nix:265-267`](../../tools/nix/config.nix#L265-L267 "go_std")), not the whole library. Each boot has its own folder, `boot-N`, and `results.jsonl` holds one record per row with the boot that ran it.

Not tested in this release.

### Replay refused kernels on the real loader

`nonos-kernel-replay --image IMG --out DIR` offers the loader of the sealed image `IMG` six kernels it must refuse (`CASES`, `tools/nonos_kernel_replay/cases.py`). Four are cut from the image's own `EFI/nonos/kernel.bin`, read from its system partition without mounting it (`kernel_of`, `tools/nonos_kernel_replay/esp.py`): the last byte of the signature changed, a byte of the kernel changed after signing, a byte of the self-attestation proof changed, and the file cut to half its length so its footer is gone (`made`, `tools/nonos_kernel_replay/footer.py`). Two need a kernel no key here may sign: `--older OLD.img`, sealed with the same keys at a lower rollback index, and `--epoch EPOCH.img`, whose proof was made for another boot epoch; each is held to what its case needs before any boot (`given`), and a case with none is blocked. Each case boots twice on one machine of `nix run .#qemu`, headless with a software TPM: its control, `IMG` as sealed on a new data disk and TPM, which must reach the kernel; then the case, with `--keep-machine`, so the TPM, data disk, EFI variables and system partition of the control stay, and `kernel.bin` on that system partition swapped for the case's (`walk`, `tools/nonos_kernel_replay/walk.py`). An older kernel thus meets the rollback floor the control raised. A case passes only when the loader refused it with the `[FATAL]` line of the check that should refuse it, no other `[FATAL]` line, and no line of the kernel; a control passes only when the kernel ran and nothing was refused; an empty log or a boot in development mode passes neither (`tools/nonos_kernel_replay/judge.py`). Every line judged is in one table, `tools/nonos_kernel_replay/words.py`, and a test holds each to the place in the loader or the kernel that writes it. `DIR`, empty or new, gets the serial log of every boot, `results.jsonl` with one record per case and the sha256 of its kernel, and `replay.json`; the exit status is 0 only when every case was refused by its own check. `--plan` makes the kernels and says what would run, `--only CASE` runs one case, and `--timeout` bounds each boot, 300 seconds unless set. The lane uses `target/qemu`, as every boot of `nix run .#qemu` does, so it runs alone.

Not tested in this release.

### Serve package mirrors to a guest

`nonos-mirror-relay` listens on `127.0.0.1`, port 8080 unless `--port` names another (`main`, `tools/nonos-mirror-relay:109-137`). It answers a GET only when the Host line names `dl-cdn.alpinelinux.org`, `geo.mirror.pkgbuild.com`, `www.blackarch.org`, `deb.debian.org` or `kali.download`; any other Host line, and any path that holds `..` or does not start with `/`, gets 403 (`do_GET`, `tools/nonos-mirror-relay:67-73`). It fetches the path over HTTPS through the proxy `HTTPS_PROXY` names, or directly when none is set, and keeps each file it fetched in the `--cache` folder under the SHA-256 of host and path (`fetcher` and `do_GET`, `tools/nonos-mirror-relay:55-83`). The relay checks no signature: the guest does. It does hold one thing to a pin. A package `userland/capsule_market/linux-catalogue.lock.json` lists, at its locked version from Alpine v3.20 x86_64, is served only when its BLAKE3 is the `B` of the lock; otherwise the relay answers 502 and drops the cached copy (`checked`, `tools/nonos_mirror_relay/pins.py`; tests in `test_pins.py`, run with the static checks). It holds a package to its pin with `b3sum`, so it runs inside the shell of the flake and refuses to start when `b3sum` is not on the PATH (`main`, `tools/nonos-mirror-relay`). `--tamper APP`, repeatable, serves the package of that locked app with its last byte changed, and logs it `TAMPERED`, so a boot can show the guest refusing bytes its pin does not name. `--content DIR` makes it the NONOS package mirror of a development image as well: a GET for `/linux/<64 hex>.tar` with `10.0.2.2` as the Host line is answered from DIR, never fetched, and only when the BLAKE3 of the file is its name; otherwise 502, or 404 when DIR has no such file (`answer`, `tools/nonos_mirror_relay/content.py`; tests in `test_content.py`).

This was run on this tree, with `$CACHE` set to an empty folder:

```
python3 tools/nonos-mirror-relay --port 18080 --cache "$CACHE" &
curl -s -o /dev/null -w '%{http_code}\n' --noproxy '*' -H 'Host: example.com' http://127.0.0.1:18080/index.html
```

It printed `403`, and the relay logged `refused example.com/index.html`.

A QEMU guest on user networking reaches the host loopback at `10.0.2.2` (`tools/nonos-mirror-relay:17-34`). A guest uses the relay for Alpine only when its [Linux personality](../overview/glossary-linux-personality.md#linux-personality) is a development build, compiled with the `dev-mirror` feature of capsule_linux, which the capsule set of every `<profile>-dev` image has: its Alpine mirror is then `10.0.2.2` port 8080, asked with `dl-cdn.alpinelinux.org` as the Host line, and the Alpine signatures still authenticate the bytes (`AT` and `mirror`, [`userland/capsule_linux/src/linux/install/mirror.rs:38-51`](../../userland/capsule_linux/src/linux/install/mirror.rs#L38-L51 "mirror")). No release build has that path, and every build refuses `NONOS_ALPINE_MIRROR` ([The development mirror](dev-mirror.md)). Every other download goes over [Tor](../overview/glossary-stark-proof.md#tor-network). The Debian and pacman installers have no default mirror: they fetch nothing unless the build sets `NONOS_DEB_MIRROR` with `NONOS_DEB_HOST`, `NONOS_DEB_ROOT` and `NONOS_DEB_SUITE` (`source`, [`userland/capsule_linux/src/linux/install/deb/source.rs:39-45`](../../userland/capsule_linux/src/linux/install/deb/source.rs#L39-L45 "source")), or `NONOS_PACMAN_MIRROR` with `NONOS_PACMAN_HOST` and `NONOS_PACMAN_PATH` (`source`, [`userland/capsule_linux/src/linux/install/pacman/source.rs:36-42`](../../userland/capsule_linux/src/linux/install/pacman/source.rs#L36-L42 "source")). The flake sets the Debian ones from `linux_debian` in `nonos.toml`: the Kali archive, `kali.download:80` under `/kali`, suite `kali-rolling`, reached over the route the person chose (`tools/nix/capsules.nix`), and in a development build at the relay, asked as `kali.download` ([The development mirror](dev-mirror.md)). Nothing sets the pacman ones.

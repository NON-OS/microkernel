# 0.9.4 reproducibility: what is shown the same bytes, and what is not yet

Row SC-4 of [security.md](security.md) asks that a second machine rebuild
the release to the same digest. This page says where each part of that
stands. A part counts as shown only when a build of it ran twice from one
commit on a named machine and every file came out the same; a check that
exists but has not run on main shows nothing yet. Each part names the
command that shows it.

## Shown today

Built twice from one clean checkout, every file the same, on a 4-processor
x86-64 Linux build machine (a build only: nothing here was booted):

| What | Commit | Result | Command |
|---|---|---|---|
| The kernel, unsigned | 6b931975ba | `2 files identical` | `tools/nonos-repro-twice --unsigned-kernel` |
| 12 capsules: acpi, attack, browser, city, compositor, desktop-shell, driver-nvme, terminal, toolkit, user-files, vfs, wm | 6b931975ba | `12 files identical` | `tools/nonos-repro-twice --only SLUG...` |
| The capsules browser, city and settings, again after their changes | c1c8f3e821 | `3 files identical` | `tools/nonos-repro-twice --only browser city settings` |
| 24 host crates with their test programs: audio_proto, bench_switch_proofs and its libc_shim, capsule_browser_proofs, city_proofs, city_screen_proofs, compositor_proofs, demo_screen_proofs and its libc_shim, desktop_proofs, desktop_screen_proofs, fs_proofs, kernel_proofs, nonos_aml_proofs, nonos_dev, nonos_shell, nonos_shell_proofs, nvme_proofs, spawn_bound_proofs, spawn_report_proofs, terminal_host_proofs, terminal_line_proofs, usb_msc_proofs, user_files_proofs | 6b931975ba | each `N files identical` | `tools/nonos-crate-twice DIR --tests` |
| 10 crates changed after that, with their test programs: acpi_replay_proofs, capsule_acpi_proofs, capsule_browser_proofs, city_proofs, city_screen_proofs, desktop_proofs, nonos_aml, nonos_aml_proofs, route_link_proofs, settings_screen_proofs | c1c8f3e821 | each `N files identical` | `tools/nonos-crate-twice DIR --tests` |
| 56 proof crates changed since c1c8f3e821, with their test programs: acpi_replay_proofs, acpi_table_proofs, ahci_link_proofs, anon_ntor_proofs, apps_proofs, audio_proto_proofs, browser_http_proofs, bt_usb_proofs, capsule_acpi_proofs, capsule_browser_proofs, capsule_settings_proofs, capsule_socks5_proofs, compositor_proofs, demo_screen_proofs, desktop_proofs, desktop_screen_proofs, dhcp_proofs, dns_proofs, driver_proofs, editor_screen_proofs, files_screen_proofs, fs_proofs, image_paint_proofs, image_viewer_screen_proofs, intel_display_proofs, kernel_proofs, mt7921_proofs, nonos_aml_proofs, nonos_bt_hci_proofs, nonos_bt_smp_proofs, nonos_shell_proofs, nonos_wifi_core_proofs, nvme_proofs, policy_proofs, processes_screen_proofs, rng_callers_proofs, settings_screen_proofs, std_pal_proofs, tcp_proofs, terminal_host_proofs, terminal_line_proofs, theme_proofs, tls_proofs, usb_audio_proofs, usb_hub_proofs, usb_mic_proofs, usb_msc_proofs, usb_proofs, usbnet_proofs, uvc_proofs, virtio_blk_proofs, virtio_gpu_proofs, virtio_transport_proofs, wifi_panel_proofs, xhci_proofs, zerostate_proofs | 5cf17a4ed4 | each `N files identical`, 341 files in all | `tools/nonos-crate-twice DIR --tests --offline` |

The linux capsule is not built from a bare tree: it needs the Linux
userland its build is given. The libraries app_skeleton and libc have no
test program of their own and were compared as libraries, the same.

None of the whole builds, the image, the release outputs or the tool
packs, has been run twice on main to the same bytes yet. The last recorded
comparison, two builds of commit cb91f77aab, differed in 136 bytes; the two
causes, the GPT GUIDs and the clock of the FAT, are fixed since (row SC-4).

What is held on every change is the tools that write and compare the
builds. Their tests run in the flake checks:

| What | Held to | Tests |
|---|---|---|
| The bill of materials | two builds of one checkout write the same bytes: other hash seed, other directory, files written in the other order; no time, serial number, clock or random source in it (commit ffebe6186) | `tools/nonos_sbom/test_reproducible.py` |
| The licence column of every source | each source, tool and flake input names its licence (commit 85659c6a2) | `tools/nonos_sbom/test_source_licences.py` |
| One crate built twice | each library, program and test program is named, with what differs; a failed build compares nothing (commit 52d6b9bf5d) | `tools/nonos_crate_twice/test_crate_twice.py` |
| The comparison of two builds | each file, GPT region or partition that differs is named; a pack is compared file by file | `tools/nonos_image_twice/test_diff.py`, `tools/nonos_image_twice/test_packs.py`, `tools/nonos_image_twice/test_release.py` |

## Not shown yet, and the command for each

Each runs on one machine from a clean checkout of main. A run counts once
its log names the commit, the machine and the result line.

| Part | Command | Where it stands |
|---|---|---|
| The two test-image packs, java-test and r-test | `tools/nonos-image-twice --packs` (`--pack java-test` or `--pack r-test` for one alone) | queued as job 077 on the image host, at most 2 hours and 50 GB of disk; passes on `2 packs the same bytes twice` |
| The development image of the standard profile | `make twice PROFILE=standard` | queued as job 075 on the image host, after 077 |
| The release outputs of the standard profile, unsigned | `tools/nonos-image-twice --release standard` | not run; the sha256 of each file goes to `target/image-twice/release-standard.json`, to compare with a second machine |
| The bill of materials, as the flake builds it | `tools/nonos-image-twice --release standard --attr sbom` | not run; needs the git sources the bill reads, which a machine with no git access cannot fetch |
| The bootloader | `make nonos-mk-verify-reproducible-boot` | not run on main |
| What comes before signing, from two clean trees, all at once | `tools/nonos-repro-twice` | the kernel and 13 capsules shown above, one part at a time; every capsule in one run not yet |
| The release image on a second machine | the release procedure check of `nonos-build.json` (row SC-4) | no second machine has rebuilt a release tree |
| rtl8852_proofs, the one proof crate changed since c1c8f3e821 not shown | `tools/nonos-crate-twice userland/rtl8852_proofs --tests` | at 5cf17a4ed4 the build stopped before anything was compared: `crypto-common v0.1.6` is not in the offline cache of the build machine, so it waits for a machine that has it |

The flake output `default` is also built on three platforms in CI and
compared there (`.github/workflows/ci-reproducible.yml`). The verdict of
that workflow is not kept in the tree, so it is not counted here.

## How a result is added

When a run ends, its row moves to the table above with the commit, the
machine, the job and the result line. When a run names a file that
differs, the row stays here with that file named, until a build that
gives the same bytes lands and runs again.

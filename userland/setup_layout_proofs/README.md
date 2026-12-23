# setup_layout_proofs

Host-runnable proofs for the layouts of first-boot setup and for the parts of
the installer that draw nothing. The scale rule and the screen layout of the
installer brand crate, the compositor canvas rule
(`compositor/src/setup/canvas_scale.rs`) and the setup wizard are the real
sources, included through `#[path]`. The toolkit, app_skeleton,
`nonos_policy_proto` and `nonos_keymap` are dependencies.

The layout is checked on every display NONOS targets, from 1366 by 768 to
3840 by 2160 (`displays.rs`), against the real Geist and JetBrains Mono faces:

| Tests | What they hold |
|---|---|
| `scale_tests` | the brand scale and the compositor half-size canvas never scale the same screen twice |
| `wizard_layout_tests`, `wizard_fit_tests` | the regions of the setup wizard stand in order on the canvas, its lengths keep one proportion, and every word fits its line; `setup_screen_proofs` holds the drawn screens |
| `row_bands_tests`, `copy_changed_tests` | a frame is drawn off the screen, and only the rows that differ are copied and sent |
| `installer_rescan_tests`, `proofs_subtitle_tests` | when the installer looks at the disks again, and what its proofs screen says of the boot; `install_screen_proofs` holds its drawn screens |
| `qwen_default_tests` | the Qwen step over the real pins: for an install the largest Qwen3 that fits, the smallest under the software CPU of QEMU; on an amnesic stick only what fits the memory of the session (0.5B, 0.6B and 4B by name), starting on none; with no disk nothing |

`literals.rs` holds the strings the included files expect.

Run: `cargo test` in this directory. The installer and setup are
described in [Installer](../../docs/install/install-to-disk.md).

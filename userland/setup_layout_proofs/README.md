# setup_layout_proofs

Host-runnable proofs for the layouts of first-boot setup and the
installer. The scale of the installer brand crate, palette, faces, type set,
labels and release text, the compositor canvas rule
(`compositor/src/setup/canvas_scale.rs`), the setup wizard layout and
theme, and the installer UI metrics, text, wrap and full-screen layout
are the real sources, included through `#[path]`. The toolkit,
app_skeleton, `nonos_policy_proto` and `nonos_keymap` are dependencies.

Every display NONOS targets, from 1366 by 768 to 3840 by 2160
(`displays.rs`), is checked against the real Geist and JetBrains Mono
faces:

| Tests | What they hold |
|---|---|
| `scale_tests` | the brand scale and the compositor half-size canvas never scale the same screen twice |
| `wizard_layout_tests`, `wizard_fit_tests` | the regions of the setup wizard stand in order on the canvas, its lengths keep one proportion, and every word fits its line; `setup_screen_proofs` holds the drawn screens |
| `installer_layout_tests`, `installer_fit_tests` | the same for the installer |
| `qwen_default_tests` | the Qwen step over the real pins: for an install the largest Qwen3 that fits, the smallest under the software CPU of QEMU; on an amnesic stick only what fits the memory of the session (0.5B, 0.6B and 4B by name), starting on none; with no disk nothing |

`literals.rs` and `installer.rs` hold the strings and the module tree the
included files expect.

Run: `cargo test` in this directory. The installer and setup are
described in [Installer](../../docs/install/install-to-disk.md).

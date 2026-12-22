# capsule_qrgen

`qrgen` opens a 420 by 470 pixel window titled "qr generator"
([`userland/capsule_qrgen/src/qrgen/manifest.rs:19-28`](src/qrgen/manifest.rs#L19-L28 "HEIGHT")) and draws the QR code for one fixed string,
`https://nonos.systems` ([`userland/capsule_qrgen/src/qrgen/code.rs:19`](src/qrgen/code.rs#L19 "PAYLOAD")). It is a demonstration that an unmodified
crates.io crate (`qrcode` 0.14.1, default features off, [`userland/capsule_qrgen/Cargo.toml:23`](Cargo.toml#L23 "qrcode")) builds
against the NONOS std layer and paints through the toolkit; there is no input field, so it is
not yet a tool an end user would reach for.

## Role

A std application: `Capsule.mk` sets `CAPSULE_BUILD_STD := std,panic_abort`
([`userland/capsule_qrgen/Capsule.mk:1`](Capsule.mk#L1 "CAPSULE_BUILD_STD")) and `src/main.rs` is an ordinary `fn main` that calls
`nonos_app_skeleton::run_loop` ([`userland/capsule_qrgen/src/main.rs:19-21`](src/main.rs#L19-L21 "run_loop")). Like the other skeleton apps it waits on its
service inbox for a focus control frame from `desktop_shell` before opening the window
([`userland/app_skeleton/src/runner/idle.rs:24-29`](../app_skeleton/src/runner/idle.rs#L24-L29 "DESKTOP_SHELL")). The `Cargo.toml` header says it ships only through the
on-disk package store and is never embedded in the kernel image.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x1819` ([`userland/capsule_qrgen/Capsule.mk:11`](Capsule.mk#L11 "CAPSULE_REQUIRED_CAPS")):

| Bit | Name | Use |
|---|---|---|
| `0x0001` | CoreExec | run |
| `0x0008` | IPC | compositor, wm, input_router and toolkit |
| `0x0010` | Memory | heap for the module matrix |
| `0x0800`, `0x1000` | GraphicsDisplayQuery, GraphicsSurfaceCreate | its window surface |

Endpoints: service `service:4924:com.example.qrgen`, reply
`reply:4925:endpoint.com.example.qrgen.reply` ([`userland/capsule_qrgen/Capsule.mk:8-9`](Capsule.mk#L8-L9 "CAPSULE_SERVICE_ENDPOINT")). The domain is `com.example`
([`userland/capsule_qrgen/Capsule.mk:4`](Capsule.mk#L4 "CAPSULE_DOMAIN")). It serves no IPC requests of its own.

## Encoding and drawing

`encode` runs once, when the app object is made at start, and turns `PAYLOAD` into a `Matrix`
of dark and light modules; an encoder error leaves no matrix
([`userland/capsule_qrgen/src/qrgen/code.rs:32-37`](src/qrgen/code.rs#L32-L37 "encode"), [`userland/capsule_qrgen/src/qrgen/app.rs:28-31`](src/qrgen/app.rs#L28-L31 "QrGen")). The QR version and error
correction level are the defaults of `QrCode::new`.

`draw_matrix` adds a quiet zone of 4 modules on each side (`QUIET`), picks the largest integer
module size that fits the window less a 24-pixel scaled margin, at least 1 pixel, and centres the
code horizontally ([`userland/capsule_qrgen/src/qrgen/draw.rs:25-66`](src/qrgen/draw.rs#L25-L66 "draw_matrix")). The lighter of the background and text
colours of the theme is used for light modules and the darker for dark ones, so the code stays
dark on light in either theme ([`userland/capsule_qrgen/src/qrgen/draw.rs:35-43`](src/qrgen/draw.rs#L35-L43 "inks")).

`paint` draws an accent band, the title, the payload text, the code and the hint
`esc closes this window`, or `encode failed` in place of the code when there is no matrix
([`userland/capsule_qrgen/src/qrgen/paint.rs:38-53`](src/qrgen/paint.rs#L38-L53 "paint")). `on_event` handles only Esc, which closes the window
([`userland/capsule_qrgen/src/qrgen/event.rs:19-24`](src/qrgen/event.rs#L19-L24 "KEY_ESC")).

## State and privacy

The only state is the encoded matrix in memory ([`userland/capsule_qrgen/src/qrgen/app.rs:24-26`](src/qrgen/app.rs#L24-L26 "matrix")). It reads no files,
writes nothing, and holds no FileSystem, Network or Debug bit.

## Build and test

- `make nonos-mk-qrgen` builds the ELF (the include is in `mk/20-build.mk`,
  [`mk/20-build.mk:756`](../../mk/20-build.mk#L756 "capsule_qrgen")); `make nonos-mk-qrgen-sign` produces the certificate, manifest and
  trailer.

No proof crate or host test covers this capsule.

## Not done yet

- The payload is the constant `PAYLOAD` in `src/qrgen/code.rs`; there is no way to enter text.
- The `Cargo.toml` header says it ships through the on-disk package store, but `mk/40-boot-disk.mk` does
  not pack `qrgen` into the store image, and no launch path for it was found outside this directory
  and the signed artifacts under `nonos-data/trust/capsules/`.

Handbook: [app model](../../docs/userland/writing-an-app.md),
[capsule catalogue](../../docs/using/apps.md).

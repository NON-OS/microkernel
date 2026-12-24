# capsule_mdview

`mdview` is a read-only markdown viewer: it reads `/readme.txt` from the vfs capsule, parses it
with the crates.io `pulldown-cmark` parser (0.13, default features off,
[`userland/capsule_mdview/Cargo.toml:24`](Cargo.toml#L24 "pulldown-cmark")) and paints headings, paragraphs, bullets, inline code
and code blocks in a 680 by 520 pixel window
([`userland/capsule_mdview/src/mdview/manifest.rs:19-20`](src/mdview/manifest.rs#L19-L20 "WIDTH")). It is for a desktop user reading the seeded
readme, and it shows that an unmodified parser runs on the NONOS std layer.

## Role

A std application: `Capsule.mk` sets `CAPSULE_BUILD_STD := std,panic_abort`
([`userland/capsule_mdview/Capsule.mk:1`](Capsule.mk#L1 "CAPSULE_BUILD_STD")) and `src/main.rs` calls `nonos_app_skeleton::run_loop`
([`userland/capsule_mdview/src/main.rs:19-21`](src/main.rs#L19-L21 "run_loop")). The skeleton waits for a focus control frame from `desktop_shell`
before opening the window ([`userland/app_skeleton/src/runner/idle.rs:24-29`](../app_skeleton/src/runner/idle.rs#L24-L29 "DESKTOP_SHELL")). The `Cargo.toml` header says it
ships only through the on-disk package store and is never embedded in the kernel image.

## Capabilities and endpoints

`CAPSULE_REQUIRED_CAPS := 0x1859` ([`userland/capsule_mdview/Capsule.mk:11`](Capsule.mk#L11 "CAPSULE_REQUIRED_CAPS")):

| Bit | Name | Use |
|---|---|---|
| `0x0001` | CoreExec | run |
| `0x0008` | IPC | vfs, compositor, wm, input_router and toolkit |
| `0x0010` | Memory | heap for the document and laid out lines |
| `0x0040` | FileSystem | the `vfs::stat` and `vfs::read_file` calls ([`userland/capsule_mdview/src/mdview/load.rs:29-34`](src/mdview/load.rs#L29-L34 "read_file")) |
| `0x0800`, `0x1000` | GraphicsDisplayQuery, GraphicsSurfaceCreate | its window surface |

Endpoints: service `service:4922:com.example.mdview`, reply
`reply:4923:endpoint.com.example.mdview.reply` ([`userland/capsule_mdview/Capsule.mk:8-9`](Capsule.mk#L8-L9 "CAPSULE_SERVICE_ENDPOINT")). The domain is
`com.example` ([`userland/capsule_mdview/Capsule.mk:4`](Capsule.mk#L4 "CAPSULE_DOMAIN")). It serves no IPC requests of its own.

## Loading

`read_doc` stats `/readme.txt` and refuses a directory or anything over 64 KiB. It reads with a
limit one byte past 64 KiB, so a file the read cut short is refused rather than shown in part,
and it requires UTF-8 ([`userland/capsule_mdview/src/mdview/load.rs:22-39`](src/mdview/load.rs#L22-L39 "read_doc"), [`userland/capsule_mdview/src/mdview/verdict.rs:26-41`](src/mdview/verdict.rs#L26-L41 "READ_LIMIT")). A failed load
is retried at most three times, once per paint
([`userland/capsule_mdview/src/mdview/doc.rs:24-64`](src/mdview/doc.rs#L24-L64 "MAX_ATTEMPTS")). A file that parses to no blocks, empty or only blank
lines, is named in the window as `mdview: /readme.txt is empty` and not read again
([`userland/capsule_mdview/src/mdview/verdict.rs:44-50`](src/mdview/verdict.rs#L44-L50 "empty_page")). A load error is painted in place of the document with the hint
`esc closes this window` ([`userland/capsule_mdview/src/mdview/paint.rs:38-43`](src/mdview/paint.rs#L38-L43 "esc closes this window")).

## Layout and painting

`parse` turns pulldown-cmark events into blocks of six styles: H1, H2, H3 (every deeper level),
body, bullet and code; text and inline code become plain and monospace spans
([`userland/capsule_mdview/src/mdview/layout/parse.rs:22-52`](src/mdview/layout/parse.rs#L22-L52 "parse"), [`userland/capsule_mdview/src/mdview/layout/heading.rs:21-27`](src/mdview/layout/heading.rs#L21-L27 "heading")). A paragraph inside a list item is a
bullet. A code block keeps its line breaks, one line per source line
([`userland/capsule_mdview/src/mdview/layout/code.rs:19-36`](src/mdview/layout/code.rs#L19-L36 "code_lines")). `wrap` breaks the other blocks to the window
width less the margins, at least 80 scaled pixels, using the TrueType measure
([`userland/capsule_mdview/src/mdview/layout/wrap.rs:24`](src/mdview/layout/wrap.rs#L24 "wrap"), [`userland/capsule_mdview/src/mdview/app.rs:53-61`](src/mdview/app.rs#L53-L61 "relayout")). It re-wraps only when the width changes or
the document reloads.

The mouse wheel scrolls by three body lines a notch, stopping at the top and with the last line
on screen ([`userland/capsule_mdview/src/mdview/scroll.rs:53-67`](src/mdview/scroll.rs#L53-L67 "max_scroll"), [`userland/app_skeleton/src/scroll.rs:28`](../app_skeleton/src/scroll.rs#L28 "WHEEL_LINES")); the skeleton adds the wheel to every
input mask ([`userland/app_skeleton/src/setup/input_mask.rs:27-34`](../app_skeleton/src/setup/input_mask.rs#L27-L34 "INPUT_WHEEL_BIT")). Only lines wholly inside the window are drawn,
and the accent band is painted again over the top edge
([`userland/capsule_mdview/src/mdview/paint.rs:44-51`](src/mdview/paint.rs#L44-L51 "draw_line")). Esc closes the window
([`userland/capsule_mdview/src/mdview/event.rs:19-24`](src/mdview/event.rs#L19-L24 "KEY_ESC")).

## State and privacy

It holds the parsed blocks, the wrapped lines and the scroll offset in memory
([`userland/capsule_mdview/src/mdview/app.rs:32-40`](src/mdview/app.rs#L32-L40 "MdView")). It reads exactly one path, `/readme.txt`, and writes nothing. It
holds no Network or Debug bit.

## Build and test

- `make nonos-mk-mdview` builds the ELF; `make nonos-mk-mdview-sign` produces the certificate,
  manifest and trailer. `mk/20-build.mk` includes its `Capsule.mk`
  ([`mk/20-build.mk:760`](../../mk/20-build.mk#L760 "capsule_mdview")).
- `userland/capsule_mdview/layout_tests` is a host crate that includes `src/mdview/layout/` and
  `src/mdview/verdict.rs` through `#[path]` ([`userland/capsule_mdview/layout_tests/src/lib.rs:17-20`](layout_tests/src/lib.rs#L17-L20 "path")) and tests them
  against fixtures (`tests/markdown.rs`, `tests/nested.rs`, `tests/readme.rs`, `tests/empty.rs`).
  Its name does not end in `_proofs`, so `nix flake check` does not run it.
- `apps_proofs` includes `verdict.rs`, the block, metrics, draw, manifest and scroll files
  ([`userland/apps_proofs/src/lib.rs:202-224`](../apps_proofs/src/lib.rs#L202-L224 "mdview_page")) and checks the refusals, the page at every scale and the wheel
  step and stops.
- `fuzz/` holds the cargo-fuzz target `readme`, which lays out any bytes the viewer would read
  through the same `layout_tests` crate ([fuzz](fuzz/README.md)).

## Not done yet

- The path is the constant `PATH` in `src/mdview/load.rs`; no other file can be opened.
- `mk/40-boot-disk.mk` does not pack `mdview` into the store image, and no launch path for it was found
  outside this directory and the signed artifacts under `nonos-data/trust/capsules/`.
- Emphasis, strong text and links come out as plain body text, and images, tables and block
  quotes have no style of their own.

Handbook: [app model](../../docs/userland/writing-an-app.md),
[capsule catalogue](../../docs/using/apps.md).

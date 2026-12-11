# The Browser: What renders

The second part of [The Browser](browser.md).

- HTML goes through a tokenizer and a tree builder with the insertion modes of the standard, tables and SVG content. Text is converted to UTF-8 from the encoding its header, a `meta` tag or its bytes declare.
- CSS: selectors with hover, focus and target states, custom properties with `var()`, `calc()` and `clamp()`, nesting and `@media` queries.
- Layout: block and inline flow with bidirectional text, flexbox, grid with named areas, tables, floats, positioned boxes and transforms.
- Images: PNG, JPEG, GIF (its first frame only), BMP, WebP lossy and lossless, SVG, ICO and `data:` images.
- Web fonts: TrueType, OpenType, WOFF and WOFF2. EOT and SVG fonts are passed over.
- `text/html` and XHTML show as pages, other `text/` types and JSON as plain text, and a response with no `Content-Type` as a page. Anything else, an image address opened on its own included, shows `Unsupported content:` with its status and size, and cannot be saved.
- Pages get no video or audio playback, no `canvas` drawing and no frames: nothing in the fetch code of the Browser loads the source of a `video`, `audio` or `iframe` element, and scripts get no `canvas` context.

## What page scripts can do

- Scripts run in QuickJS-ng through `nonos_qjs`, in document order, with module scripts and `defer` scripts that have a `src` after the rest.
- Every script is evaluated as a classic script, so a module that uses `import` or `export` fails.
- They get the document and its elements, events for clicks, input, submits and keys, timers, `location`, `history`, `matchMedia`, scrolling, and cookies through `document.cookie`, never the HttpOnly ones.
- When the script engine cannot start, most likely for want of memory, the page shows without its scripts and a notice says so.
- A script cannot open a connection of its own: there is no `fetch`, `XMLHttpRequest` or `WebSocket`. It can still send the window to another address through `location`, and that page loads under the same network rules as any other.
- `localStorage` and `sessionStorage` last only as long as the page. There is no WebAssembly, WebGL or worker.
- `alert`, `confirm` and `prompt` open no dialog. The page is answered at once, `confirm` with No and `prompt` with no text, and a notice says what it asked, for example `This page says:` followed by its message.
- The scripts of a page share 32 MiB of heap. Each script may run 10 seconds as the page loads, and each later call, an event or a timer, 2 seconds.
- A script past either limit is stopped, the page stays as it left it, and a notice says `A script on this page ran too long and was stopped.` or `A script on this page ran out of memory and was stopped.`
- A page runs at most 24 external scripts.

## What the Browser keeps

The Browser is a [capsule](../overview/glossary-boot-root-record.md#capsule) whose manifest requires `0x187d`: CoreExec, Network, IPC, Memory, Crypto, FileSystem, GraphicsDisplayQuery and GraphicsSurfaceCreate. Its only optional bit is Debug, so its [capability word](../overview/glossary-boot-root-record.md#capability-word) is `0x187d`, or `0x197d` in an image built with `capsule-serial-debug`. FileSystem is what lets it keep bookmarks in `/home/.browser/state.bin` and save downloads to `/home/Downloads`. History is not saved, and nothing is cached on disk. To fetch a URL outside the Browser, the Terminal `curl` uses the network chosen in Settings; see [Terminal](terminal.md).

| What | Held | Gone |
|---|---|---|
| Cookies | in memory, one jar per network | when the window process ends, which is when you close it |
| History, for Back and Forward | in memory, up to 100 entries a window | when the window closes |
| `localStorage`, `sessionStorage` | in memory | when the page is left |
| Network choice, `about:loads` | in memory, per process | when the process ends |
| Your SOCKS5 proxy | in memory | when the window closes |
| Name lookups on Direct | in memory, up to 64 names | after 5 minutes each |

- The jar keeps at most 300 cookies, and 50 for one domain, the oldest going first. That is below the 3000 RFC 6265 asks for, since nothing is kept past the process. A script cannot replace an HttpOnly cookie, and a plain http page cannot replace a Secure one.
- Each network has its own jar, so a cookie set over Nym is never sent over Direct or Tor.
- The boot-time `app.browser` process, when it does draw a window, outlives that window, so what it holds stays until the process ends, at the latest at restart.

## Limits

| Limit | Value |
|---|---|
| Browser heap | 96 MiB |
| One response, as received | 4 MiB |
| A body after gzip or deflate | 4 MiB, a page cut there shows what arrived |
| A server TLS handshake | 512 KiB |
| Redirects | five followed, then `too many redirects` |
| Connections | eight in all, six to one host |
| Connections through Nym or Tor | four |
| A kept connection | closed after 20 seconds unused |
| One document | 60,000 nodes, past which the address bar shows `page truncated` |
| A PNG, GIF or BMP image | 4,000,000 pixels |
| Back and Forward history | 100 entries a window |

## When a page does not load

The error page reads `Navigation failed`, then the reason, then `The browser stopped before rendering untrusted or incomplete content.` The address bar keeps the address that failed, Reload tries it again, and `about:loads` has the detail.

| The page says | What it means |
|---|---|
| `The Nym mixnet is chosen, but its service net.socks5 is not running, so nothing was sent.` | The service of the mixnet is down. Choose another network in the panel, or wait. Tor says the same of `net.anon`. |
| `A .onion address is reached only over Tor, through net.anon, which is not running.` | `net.anon` is down, and a `.onion` page goes no other way. |
| `The Nym mixnet did not finish connecting in 3 minutes, so nothing was sent.` | The mixnet never came up. The page offers the switch to Tor. |
| `Nym exits are not answering right now; try Tor.` | `net.socks5` gave up on exits that stayed silent. The page offers the switch to Tor. |
| `No answer came back through the Nym mixnet in 3 minutes.` | Nothing arrived within the wait. Through Tor the wait is 30 seconds. |
| `example.org did not answer in 12 seconds.` | Direct: the site is down or overloaded. |
| `No address was found for example.org.` | The name does not exist. Check the spelling. |
| `Name lookup is not answering: no DNS server is reachable` | Direct: no DNS server answered. Check the network, or choose Nym or Tor, whose exits look names up. |
| `certificate not trusted: it was issued by an authority this browser does not trust` | The chain ends at a root that is not compiled in. |
| `certificate name mismatch: the certificate is for a different name, not example.org` | The certificate belongs to another host. |
| `certificate expired: the certificate of the site has expired, or this machine clock is wrong` | Check the clock the message shows. |
| `This site only speaks TLS 1.2, which this browser does not support yet.` | The site offers no TLS 1.3. |
| `The page is larger than 4 MB, the most this browser reads.` | The response passed the size limit. |
| `The SOCKS proxy you set did not take the request.` | Your own proxy is not running or refused. Type `proxy off` to clear it. |
| `The page was cut short:` and how many bytes arrived | The connection closed before the whole page came. Reload. |

## What is tested

The [proof crates](../overview/glossary-peer-list.md#proof-crate) that compile the modules of the Browser itself on the host pass on this commit: `capsule_browser_proofs` (612 tests), `capsule_browser_html_proofs` (43) and `browser_http_proofs` (32), with `tls_proofs` (129) for the TLS client, `route_link_proofs` (73) for the route rules, and the `qjs-prelude` check of the script bindings. They hold, among other rules, the way each connection takes and the sentence each failure gets. A booted image loading pages through a live Nym gateway or a live Tor circuit is not tested in this release.

The real-hardware report for this path covers browser traffic over Wi-Fi on the Realtek RTL8821CE, PCI `10ec:c821`: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), maintainer hardware report, 6 October 2026; the image commit was not recorded. See [Wi-Fi and networking](wifi-and-networking.md).

## Where this comes from

- Open the Browser
  - Launcher entries: `LAUNCHER_APPS` in [`userland/capsule_desktop_shell/src/state/apps/table.rs:23-56`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23-L56 "LAUNCHER_APPS"); home page shortcuts: `SHORTCUTS` in [`userland/capsule_browser/src/browser/paint/start/shortcut_data.rs:23-28`](../../userland/capsule_browser/src/browser/paint/start/shortcut_data.rs#L23-L28 "SHORTCUTS").
  - Optional at setup: `OPTIONAL` in `userland/policy_proto/src/apps/table.rs`; off on three boot profiles: `withheld` in [`src/userspace/init/app_choice/profile.rs:36-42`](../../src/userspace/init/app_choice/profile.rs#L36-L42 "withheld").
  - Left out of airgapped images: `networkFeatures` in [`tools/nix/config.nix:50-58`](../../tools/nix/config.nix#L50-L58 "networkFeatures"); the toolbar: `on_toolbar` in `userland/capsule_browser/src/browser/event/on_toolbar.rs`.
- Open a page or search
  - A `proxy` command is read first and the rest is sorted by kind: `commit` in [`userland/capsule_browser/src/browser/event/omnibox_commit.rs:25-43`](../../userland/capsule_browser/src/browser/event/omnibox_commit.rs#L25-L43 "commit"), `classify` in [`userland/capsule_browser/src/browser/omnibox/classify.rs:41-73`](../../userland/capsule_browser/src/browser/omnibox/classify.rs#L41-L73 "classify").
  - The search address: `SEARCH_TEMPLATE` in [`userland/capsule_browser/src/browser/omnibox/classify_host.rs:19`](../../userland/capsule_browser/src/browser/omnibox/classify_host.rs#L19 "HostKind"); plain http for `.onion` names: `HostKind` in [`userland/capsule_browser/src/browser/omnibox/classify_host.rs:19-28`](../../userland/capsule_browser/src/browser/omnibox/classify_host.rs#L19-L28 "HostKind").
  - The page on screen stays until the new one arrives: `commit_doc` in [`userland/capsule_browser/src/browser/fetch/commit_doc.rs:26`](../../userland/capsule_browser/src/browser/fetch/commit_doc.rs#L26 "commit_doc"); load stages: `phase_label` in [`userland/capsule_browser/src/browser/fetch/progress.rs:24-35`](../../userland/capsule_browser/src/browser/fetch/progress.rs#L24-L35 "phase_label").
  - The status line shows only without a page: `paint` in [`userland/capsule_browser/src/browser/paint/document.rs:28-33`](../../userland/capsule_browser/src/browser/paint/document.rs#L28-L33 "paint"); six-second notices: `tell` in [`userland/capsule_browser/src/browser/state/tell.rs:31-35`](../../userland/capsule_browser/src/browser/state/tell.rs#L31-L35 "tell").
- Keys
  - The keys: `edit_key` in `userland/capsule_browser/src/browser/omnibox/edit_key_map.rs` and `on_page_key` in `userland/capsule_browser/src/browser/event/on_page_key.rs`; scripts hear keys first: `on_keydown` in `userland/capsule_browser/src/browser/event/on_keydown.rs`; no other `Ctrl` letters: `shortcut` in [`userland/capsule_browser/src/browser/omnibox/edit_key_map.rs:57-66`](../../userland/capsule_browser/src/browser/omnibox/edit_key_map.rs#L57-L66 "shortcut").
- Links, forms and windows
  - Link schemes: `link_action` in `userland/capsule_browser/src/browser/omnibox/link_action.rs`; the 512-field cap: `MAX_FIELDS` in [`userland/capsule_browser/src/browser/event/form_fields.rs:27`](../../userland/capsule_browser/src/browser/event/form_fields.rs#L27 "MAX_FIELDS").
  - Three window endpoints: `CAPSULE_INSTANCE_ENDPOINTS` in [`userland/capsule_browser/Capsule.mk:13-16`](../../userland/capsule_browser/Capsule.mk#L13-L16 "CAPSULE_INSTANCE_ENDPOINTS"); a fourth request raises one: `spawn_next` in [`src/kernel_core/process_spawn/capsule_spawn/instance/mod.rs:67-88`](../../src/kernel_core/process_spawn/capsule_spawn/instance/mod.rs#L67-L88 "spawn_next").
  - Dock and menu bar raise an open window: `handle` in [`userland/capsule_desktop_shell/src/server/handlers/launcher_focus.rs:25-40`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_focus.rs#L25-L40 "handle"), `launch` in [`userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs:48-56`](../../userland/capsule_desktop_shell/src/server/handlers/menubar_action.rs#L48-L56 "launch"); the Launchpad opens a new one: `open` in [`userland/capsule_desktop_shell/src/apps_off/open.rs:44-62`](../../userland/capsule_desktop_shell/src/apps_off/open.rs#L44-L62 "open").
  - A closed window memory goes with it: `ephemeral` in [`userland/app_skeleton/src/runner/entry.rs:72-76`](../../userland/app_skeleton/src/runner/entry.rs#L72-L76 "ephemeral"); when the boot-time process draws a window: `request_service` in [`userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs:54-66`](../../userland/capsule_desktop_shell/src/server/handlers/launcher_request/outcome.rs#L54-L66 "request_service").
- The about: pages
  - The last 60 loads: `KEPT` in [`userland/capsule_browser/src/browser/fetch/load_log.rs:32`](../../userland/capsule_browser/src/browser/fetch/load_log.rs#L32 "KEPT"); the optional Debug capability: `CAPSULE_OPTIONAL_CAPS` in [`userland/capsule_browser/Capsule.mk:21-23`](../../userland/capsule_browser/Capsule.mk#L21-L23 "CAPSULE_OPTIONAL_CAPS").
  - Left out of hardened and airgapped images: `debugFeatures` in [`tools/nix/config.nix:76`](../../tools/nix/config.nix#L76 "debugFeatures"); every other `about:` name: `about_page` in [`userland/capsule_browser/src/browser/fetch/about_page.rs:30-41`](../../userland/capsule_browser/src/browser/fetch/about_page.rs#L30-L41 "about_page").
- Which network a page leaves through
  - The panel labels: `label` in [`userland/capsule_browser/src/browser/net/mixnet/choice.rs:38-44`](../../userland/capsule_browser/src/browser/net/mixnet/choice.rs#L38-L44 "label"); the starting network: `from_system_default` in [`userland/capsule_browser/src/browser/net/mixnet/system_default.rs:25-33`](../../userland/capsule_browser/src/browser/net/mixnet/system_default.rs#L25-L33 "from_system_default").
  - The switch notice: `on_click` in [`userland/capsule_browser/src/browser/net/mixnet/system_default.rs:25-33`](../../userland/capsule_browser/src/browser/net/mixnet/system_default.rs#L25-L33 "from_system_default"); the way of each connection: `way` in [`userland/capsule_browser/src/browser/net/mixnet/way.rs:101-114`](../../userland/capsule_browser/src/browser/net/mixnet/way.rs#L101-L114 "way").
  - The `.onion` names: `is_onion` and `for_host` in [`userland/nonos_route_link/src/pick.rs:103-126`](../../userland/nonos_route_link/src/pick.rs#L103-L126 "for_host"); everything a `.onion` page loads: `for_page` in [`userland/capsule_browser/src/browser/net/mixnet/way.rs:95-98`](../../userland/capsule_browser/src/browser/net/mixnet/way.rs#L95-L98 "for_page").
  - No fallback: `absent` in [`userland/capsule_browser/src/browser/net/mixnet/refusal.rs:58-71`](../../userland/capsule_browser/src/browser/net/mixnet/refusal.rs#L58-L71 "direct"), `direct` in [`userland/capsule_browser/src/browser/net/mixnet/way.rs:120-122`](../../userland/capsule_browser/src/browser/net/mixnet/way.rs#L120-L122 "direct"); the switch to Tor: `SWITCH` in [`userland/capsule_browser/src/browser/fetch/exits/rule.rs:55`](../../userland/capsule_browser/src/browser/fetch/exits/rule.rs#L55 "SWITCH"), `switch_to_anyone` in [`userland/capsule_browser/src/browser/fetch/exits/offer.rs:54-63`](../../userland/capsule_browser/src/browser/fetch/exits/offer.rs#L54-L63 "SWITCH").
- Your own SOCKS5 proxy
  - The address bar line: `network_line` in [`userland/capsule_browser/src/browser/settings/network_line.rs:33-40`](../../userland/capsule_browser/src/browser/settings/network_line.rs#L33-L40 "network_line"); no password: `hello` in [`userland/capsule_browser/src/browser/fetch/socks/hello.rs:20-26`](../../userland/capsule_browser/src/browser/fetch/socks/hello.rs#L20-L26 "hello").
  - Host and port rules: `parse_socks5` in [`userland/capsule_browser/src/browser/proxy/parse_socks5.rs:21-34`](../../userland/capsule_browser/src/browser/proxy/parse_socks5.rs#L21-L34 "parse_socks5"); the name sent to the proxy: `request` in `userland/capsule_browser/src/browser/fetch/socks/request.rs`.
- How long a page may wait
  - The waits: `budget` in [`userland/capsule_browser/src/browser/fetch/budget.rs:68-74`](../../userland/capsule_browser/src/browser/fetch/budget.rs#L68-L74 "budget"); a response shown as far as it got: `expire` in [`userland/capsule_browser/src/browser/fetch/expire.rs:24-37`](../../userland/capsule_browser/src/browser/fetch/expire.rs#L24-L37 "expire"); asking again every second: `HOLD_MS` in [`userland/capsule_browser/src/browser/fetch/socks/hold.rs:38`](../../userland/capsule_browser/src/browser/fetch/socks/hold.rs#L38 "HOLD_MS").
  - Two more tries: `MAX_RETRIES` in [`userland/capsule_browser/src/browser/fetch/constants.rs:20`](../../userland/capsule_browser/src/browser/fetch/constants.rs#L20 "MAX_RETRIES"); failures never tried again: `retry_nav` in [`userland/capsule_browser/src/browser/fetch/retryable_error.rs:39-43`](../../userland/capsule_browser/src/browser/fetch/retryable_error.rs#L39-L43 "retry_nav").
- Secure connections
  - TLS 1.3 and its ciphers: `TLS13` in [`userland/nonos_tls/src/constants.rs:21-25`](../../userland/nonos_tls/src/constants.rs#L21-L25 "TLS13"); the certificate rules: `verify_chain` in [`userland/nonos_tls/src/chain_walk.rs:29-67`](../../userland/nonos_tls/src/chain_walk.rs#L29-L67 "verify_chain").
  - The 145 roots: `nonos-data/cacert.pem`, compiled under `userland/nonos_tls/src/roots/`; the clock in the message: `clock` in [`userland/capsule_browser/src/browser/fetch/tls_reason.rs:79-92`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L79-L92 "clock").
- What a site learns
  - The headers: `request` in [`userland/capsule_browser/src/browser/http/request.rs:46-76`](../../userland/capsule_browser/src/browser/http/request.rs#L46-L76 "request"); the user agent: `USER_AGENT` in [`userland/capsule_browser/src/browser/http/request.rs:30`](../../userland/capsule_browser/src/browser/http/request.rs#L30 "USER_AGENT").
- What renders
  - HTML: `userland/capsule_browser/src/browser/html/tokenizer/` and `userland/capsule_browser/src/browser/dom/builder/`; character sets: `userland/capsule_browser/src/browser/http/response/charset/`; CSS: `userland/capsule_browser/src/browser/css/`; layout: `userland/capsule_browser/src/browser/layout/boxmodel/`; image formats: `userland/capsule_browser/src/browser/image/decode.rs`.
  - Font formats: `pick_src` in [`userland/capsule_browser/src/browser/fonts/pick_src.rs:29-43`](../../userland/capsule_browser/src/browser/fonts/pick_src.rs#L29-L43 "pick_src"); content types: `content_kind` in [`userland/capsule_browser/src/browser/http/response/parse.rs:51-64`](../../userland/capsule_browser/src/browser/http/response/parse.rs#L51-L64 "content_kind").
- What page scripts can do
  - Script order: `plan` in [`userland/capsule_browser/src/browser/js/script_plan.rs:26-59`](../../userland/capsule_browser/src/browser/js/script_plan.rs#L26-L59 "MAX_EXTERNAL"); 24 external scripts: `MAX_EXTERNAL` in [`userland/capsule_browser/src/browser/js/script_plan.rs:26`](../../userland/capsule_browser/src/browser/js/script_plan.rs#L26 "MAX_EXTERNAL").
  - Every script classic: `JS_EVAL_TYPE_GLOBAL` in [`userland/nonos_qjs/vendor/eval_shim.c:166`](../../userland/nonos_qjs/vendor/eval_shim.c#L166 "JS_EVAL_TYPE_GLOBAL"); the bindings: `userland/nonos_qjs/vendor/`, such as `dom_prelude_2.inc` and `dom_cookie.inc`.
  - The notice when scripts cannot run: `SCRIPTS_NOT_RUN` in [`userland/capsule_browser/src/browser/fetch/commit_html.rs:76-78`](../../userland/capsule_browser/src/browser/fetch/commit_html.rs#L76-L78 "SCRIPTS_NOT_RUN"); navigation from a script: `take_script_nav` in [`userland/capsule_browser/src/browser/event/script_nav.rs:32-57`](../../userland/capsule_browser/src/browser/event/script_nav.rs#L32-L57 "take_script_nav").
  - Dialogs: `dialog_line` in [`userland/capsule_browser/src/browser/event/dialog_line.rs:45-63`](../../userland/capsule_browser/src/browser/event/dialog_line.rs#L45-L63 "dialog_line"); heap and time: `SCRIPT_HEAP` in [`userland/capsule_browser/src/browser/qjs_run.rs:33`](../../userland/capsule_browser/src/browser/qjs_run.rs#L33 "SCRIPT_HEAP"), `PAGE_SCRIPT_BUDGET_MS` in [`userland/capsule_browser/src/browser/qjs_run.rs:61`](../../userland/capsule_browser/src/browser/qjs_run.rs#L61 "PAGE_SCRIPT_BUDGET_MS").
- What the Browser keeps
  - Required capabilities: `CAPSULE_REQUIRED_CAPS` in [`userland/capsule_browser/Capsule.mk:18-19`](../../userland/capsule_browser/Capsule.mk#L18-L19 "CAPSULE_REQUIRED_CAPS"); the capability word: `browser_caps` in [`src/userspace/capsule_browser/spawn.rs:39-48`](../../src/userspace/capsule_browser/spawn.rs#L39-L48 "browser_caps").
  - Cookie limits: `MAX_COOKIES` in [`userland/capsule_browser/src/browser/cookie/jar.rs:26`](../../userland/capsule_browser/src/browser/cookie/jar.rs#L26 "MAX_COOKIES"); one jar per network: `Jars` in [`userland/capsule_browser/src/browser/cookie/jars.rs:29-33`](../../userland/capsule_browser/src/browser/cookie/jars.rs#L29-L33 "Jars").
- Limits
  - Heap: `BROWSER_HEAP` in [`userland/capsule_browser/src/main.rs:33`](../../userland/capsule_browser/src/main.rs#L33 "BROWSER_HEAP"); after gzip or deflate: `MAX_OUT` in [`userland/inflate/src/tables.rs:21`](../../userland/inflate/src/tables.rs#L21 "MAX_OUT").
  - Response, handshake and redirects: `MAX_BODY` in [`userland/capsule_browser/src/browser/fetch/constants.rs:17`](../../userland/capsule_browser/src/browser/fetch/constants.rs#L17 "MAX_BODY"), `MAX_TLS_FLIGHT` in [`userland/capsule_browser/src/browser/fetch/constants.rs:18`](../../userland/capsule_browser/src/browser/fetch/constants.rs#L18 "MAX_TLS_FLIGHT"), `MAX_REDIRECTS` in [`userland/capsule_browser/src/browser/fetch/constants.rs:19`](../../userland/capsule_browser/src/browser/fetch/constants.rs#L19 "MAX_REDIRECTS").
  - Connections: `IN_ALL` in [`userland/capsule_browser/src/browser/fetch/pool/limits.rs:25-26`](../../userland/capsule_browser/src/browser/fetch/pool/limits.rs#L25-L26 "IN_ALL"), `PROXIED_IN_ALL` in [`userland/capsule_browser/src/browser/fetch/pool/limits.rs:32-33`](../../userland/capsule_browser/src/browser/fetch/pool/limits.rs#L32-L33 "PROXIED_IN_ALL"); kept connections: `IDLE_MAX_MS` in [`userland/capsule_browser/src/browser/fetch/pool/kept.rs:26`](../../userland/capsule_browser/src/browser/fetch/pool/kept.rs#L26 "IDLE_MAX_MS").
  - Nodes, pixels and history: `MAX_NODES` in [`userland/capsule_browser/src/browser/dom/limits.rs:17`](../../userland/capsule_browser/src/browser/dom/limits.rs#L17 "MAX_NODES"), `MAX_PIXELS` in [`userland/capsule_browser/src/browser/image/decode_full.rs:27`](../../userland/capsule_browser/src/browser/image/decode_full.rs#L27 "MAX_PIXELS"), `HISTORY_CAP` in [`userland/capsule_browser/src/browser/omnibox/history.rs:21`](../../userland/capsule_browser/src/browser/omnibox/history.rs#L21 "HISTORY_CAP").
- When a page does not load
  - The error page: `render_error` in [`userland/capsule_browser/src/browser/fetch/render_error.rs:26-36`](../../userland/capsule_browser/src/browser/fetch/render_error.rs#L26-L36 "render_error"); the reasons: `words` in `userland/capsule_browser/src/browser/fetch/words.rs` and `reason` in `userland/capsule_browser/src/browser/fetch/tls_reason.rs`.
- What is tested
  - The PCI IDs of the Wi-Fi chip: `PCI_VENDOR_REALTEK` and `RTL8821CE_DEVICE_IDS` in [`userland/capsule_driver_rtl8821ce/src/constants/pci.rs:21-25`](../../userland/capsule_driver_rtl8821ce/src/constants/pci.rs#L21-L25 "PCI_VENDOR_REALTEK").

## See also

- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md)
- [Settings](settings.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Terminal](terminal.md)
- [Boot modes](../install/boot-modes.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [What NONOS protects against](../security/protections-and-limits.md)

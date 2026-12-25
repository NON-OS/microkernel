# The Browser: What renders

What the Browser draws, what page scripts can do, what it keeps and where it stops. Part of [The Browser](browser.md).

- HTML goes through a tokenizer ([mod.rs:17](../../userland/capsule_browser/src/browser/html/tokenizer/mod.rs#L17 "tokenizer")) and a tree builder with the insertion modes of the standard, tables and SVG content. Text is converted to UTF-8 from the encoding its header, a `meta` tag or its bytes declare ([mime.rs:57](../../userland/capsule_browser/src/browser/http/response/mime.rs#L57 "charset_param")).
- CSS: selectors with hover, focus and target states, custom properties with `var()`, `calc()` and `clamp()`, nesting and `@media` queries.
- Layout: block and inline flow with bidirectional text, flexbox, grid with named areas, tables, floats, positioned boxes and transforms.
- Images: PNG, JPEG, GIF (its first frame only), BMP, WebP lossy and lossless, SVG, ICO and `data:` images ([decode_full.rs:43](../../userland/capsule_browser/src/browser/image/decode_full.rs#L43 "Gif")).
- Web fonts: TrueType, OpenType, WOFF and WOFF2 ([ingest.rs:19](../../userland/capsule_browser/src/browser/fonts/ingest.rs#L19 "WOFF2")). EOT and SVG fonts are passed over.
- `text/html` and XHTML show as pages, other `text/` types and JSON as plain text, and a response with no `Content-Type` as a page. Anything else, an image address opened on its own included, shows `Unsupported content:` with its status and size, and is saved to `/home/Downloads` when you opened it yourself ([unsupported_content.rs:24](../../userland/capsule_browser/src/browser/fetch/unsupported_content.rs#L24 "Unsupported content")).
- Pages get no video or audio playback, no `canvas` drawing and no frames: nothing in the fetch code of the Browser loads the source of a `video`, `audio` or `iframe` element, and scripts get no `canvas` context.

## What page scripts can do

- Scripts run in QuickJS-ng through `nonos_qjs` ([qjs_run.rs:21](../../userland/capsule_browser/src/browser/qjs_run.rs#L21 "nonos_qjs")), in document order, with module scripts and `defer` scripts that have a `src` after the rest ([script_plan.rs:52](../../userland/capsule_browser/src/browser/js/script_plan.rs#L52 "defer")).
- Every script is evaluated as a classic script, so a module that uses `import` or `export` fails.
- They get the document and its elements, events for clicks, input, submits and keys, timers, `location`, `history`, `matchMedia`, scrolling, and cookies through `document.cookie`, never the HttpOnly ones ([`userland/capsule_browser/src/browser/cookie/attrs.rs:68`](../../userland/capsule_browser/src/browser/cookie/attrs.rs#L68 "http_only")).
- When the script engine cannot start, most likely for want of memory, the page shows without its scripts and a notice says so.
- A script cannot open a connection of its own: there is no `fetch`, `XMLHttpRequest` or `WebSocket`. It can still send the window to another address through `location`, and that page loads under the same network rules as any other.
- `localStorage` and `sessionStorage` last only as long as the page. There is no WebAssembly, WebGL or worker.
- `alert`, `confirm` and `prompt` open no dialog. The page is answered at once, `confirm` with No and `prompt` with no text, and a notice says what it asked, for example `This page says:` followed by its message ([dialog_line.rs:50](../../userland/capsule_browser/src/browser/event/dialog_line.rs#L50 "This page says")).
- The scripts of a page share 32 MiB of heap ([qjs_run.rs:33](../../userland/capsule_browser/src/browser/qjs_run.rs#L33 "SCRIPT_HEAP")), and the scripts of all tabs together at most 48 MiB ([pool.rs:30](../../userland/nonos_qjs/src/pool.rs#L30 "ALL_SCRIPTS")). Each script may run 10 seconds as the page loads ([qjs_run.rs:61](../../userland/capsule_browser/src/browser/qjs_run.rs#L61 "PAGE_SCRIPT_BUDGET_MS")), and each later call, an event or a timer, 2 seconds ([qjs_run.rs:51](../../userland/capsule_browser/src/browser/qjs_run.rs#L51 "SCRIPT_BUDGET_MS")).
- A script past either limit is stopped, the page stays as it left it, and a notice says `A script on this page ran too long and was stopped.` or `A script on this page ran out of memory and was stopped.` ([script_stop.rs:48](../../userland/capsule_browser/src/browser/event/script_stop.rs#L48-L49 "ran too long"))
- A page runs at most 24 external scripts ([script_plan.rs:26](../../userland/capsule_browser/src/browser/js/script_plan.rs#L26 "MAX_EXTERNAL")).

## What the Browser keeps

The Browser is a [capsule](../overview/glossary-boot-root-record.md#capsule) whose manifest requires `0x187d` ([Capsule.mk:18](../../userland/capsule_browser/Capsule.mk#L18 "0x187d")): CoreExec, Network, IPC, Memory, Crypto, FileSystem, GraphicsDisplayQuery and GraphicsSurfaceCreate. Its only optional bit is Debug, so its [capability word](../overview/glossary-boot-root-record.md#capability-word) is `0x187d`, or `0x197d` in an image built with `capsule-serial-debug`. FileSystem is what lets it keep bookmarks in `/home/.browser/state.bin` ([paths.rs:18](../../userland/capsule_browser/src/browser/shell/store/paths.rs#L18 "STATE")) and save downloads to `/home/Downloads` ([`userland/capsule_browser/src/browser/shell/save_vfs.rs:31`](../../userland/capsule_browser/src/browser/shell/save_vfs.rs#L31 "DIR")). History is not saved, and nothing is cached on disk. To fetch a URL outside the Browser, the Terminal `curl` uses the network chosen in Settings; see [Terminal](terminal.md).

| What | Held | Gone |
|---|---|---|
| Cookies | in memory, one jar per network | when the window process ends, which is when you close it |
| History, for Back and Forward | in memory, up to 100 entries a tab ([history.rs:21](../../userland/capsule_browser/src/browser/omnibox/history.rs#L21 "HISTORY_CAP")) | when the window closes |
| `localStorage`, `sessionStorage` | in memory | when the page is left |
| Network choice, `about:loads` | in memory, per process | when the process ends |
| Your SOCKS5 proxy | in memory | when the window closes |
| Name lookups on Direct | in memory, up to 64 names | after 5 minutes each ([resolve_cache.rs:25](../../userland/capsule_browser/src/browser/net/resolve_cache.rs#L25-L26 "KEEP_MS")) |

- The jar keeps at most 300 cookies, and 50 for one domain, the oldest going first ([`userland/capsule_browser/src/browser/cookie/jar.rs:29-31`](../../userland/capsule_browser/src/browser/cookie/jar.rs#L29-L31 "MAX_COOKIES")). That is below the 3000 RFC 6265 asks for, since nothing is kept past the process. A script cannot replace an HttpOnly cookie, and a plain http page cannot replace a Secure one.
- Each network has its own jar, so a cookie set over Nym is never sent over Direct or Tor.
- The boot-time `app.browser` process, when it does draw a window, outlives that window, so what it holds stays until the process ends, at the latest at restart.

## Limits

| Limit | Value |
|---|---|
| Browser heap | 96 MiB ([main.rs:33](../../userland/capsule_browser/src/main.rs#L33 "BROWSER_HEAP")) |
| One response, as received | 4 MiB ([constants.rs:17](../../userland/capsule_browser/src/browser/fetch/constants.rs#L17 "MAX_BODY")) |
| A body after gzip or deflate | 4 MiB, a page cut there shows what arrived |
| A server TLS handshake | 512 KiB ([constants.rs:18](../../userland/capsule_browser/src/browser/fetch/constants.rs#L18 "MAX_TLS_FLIGHT")) |
| Redirects | five followed, then `too many redirects` ([redirect.rs:30](../../userland/capsule_browser/src/browser/fetch/redirect.rs#L30-L32 "MAX_REDIRECTS")) |
| Connections | eight in all, six to one host ([limits.rs:24](../../userland/capsule_browser/src/browser/fetch/pool/limits.rs#L24-L25 "PER_HOST")) |
| Connections through Nym or Tor | four ([limits.rs:32](../../userland/capsule_browser/src/browser/fetch/pool/limits.rs#L32 "PROXIED_IN_ALL")) |
| A kept connection | closed after 20 seconds unused ([kept.rs:26](../../userland/capsule_browser/src/browser/fetch/pool/kept.rs#L26 "IDLE_MAX_MS")) |
| One document | 60,000 nodes ([limits.rs:17](../../userland/capsule_browser/src/browser/dom/limits.rs#L17 "MAX_NODES")), past which the address bar shows `page truncated` ([`userland/capsule_browser/src/browser/omnibox/notice.rs:33`](../../userland/capsule_browser/src/browser/omnibox/notice.rs#L33 "page truncated")) |
| A PNG, GIF or BMP image | 4,000,000 pixels ([decode_full.rs:27](../../userland/capsule_browser/src/browser/image/decode_full.rs#L27 "MAX_PIXELS")) |
| Back and Forward history | 100 entries a tab ([history.rs:21](../../userland/capsule_browser/src/browser/omnibox/history.rs#L21 "HISTORY_CAP")) |

## When a page does not load

The error page reads `Navigation failed`, then the reason ([rule.rs:70](../../userland/capsule_browser/src/browser/fetch/exits/rule.rs#L70 "Navigation failed")). The address bar keeps the address that failed, Reload tries it again, and `about:loads` has the detail.

| The page says | What it means |
|---|---|
| `The Nym mixnet is chosen, but its service net.socks5 is not running, so nothing was sent.` ([`userland/capsule_browser/src/browser/net/mixnet/refusal.rs:63`](../../userland/capsule_browser/src/browser/net/mixnet/refusal.rs#L63 "The Nym mixnet is chosen")) | The service of the mixnet is down. Choose another network in the panel, or wait. Tor says the same of `net.anon`. |
| `A .onion address is reached only over Tor, through net.anon, which is not running.` ([pick.rs:47](../../userland/nonos_route_link/src/pick.rs#L47 "reached only over Tor")) | `net.anon` is down, and a `.onion` page goes no other way. |
| `The Nym mixnet did not finish connecting in 3 minutes, so nothing was sent, by it or any other way.` ([words_exit.rs:68](../../userland/capsule_browser/src/browser/fetch/words_exit.rs#L68 "did not finish connecting")) | The mixnet never came up, and nothing went around it. The page says to look at Settings, Network, and offers the switch to Tor. Tor not up reads the same way. |
| `Nym exits are not answering right now; try Tor.` ([`userland/capsule_browser/src/browser/fetch/words_exit.rs:80`](../../userland/capsule_browser/src/browser/fetch/words_exit.rs#L80 "Nym exits")) | `net.socks5` gave up on exits that stayed silent. The page offers the switch to Tor. |
| `No answer came back through the Nym mixnet in 3 minutes.` ([`userland/capsule_browser/src/browser/fetch/words.rs:76`](../../userland/capsule_browser/src/browser/fetch/words.rs#L76 "No answer came back")) | Nothing arrived within the wait. Through Tor the wait is 30 seconds. |
| `example.org did not answer in 12 seconds.` ([`userland/capsule_browser/src/browser/fetch/words.rs:82`](../../userland/capsule_browser/src/browser/fetch/words.rs#L82 "did not answer")) | Direct: the site is down or overloaded. |
| `No address was found for example.org.` ([words.rs:50](../../userland/capsule_browser/src/browser/fetch/words.rs#L50 "No address was found")) | The name does not exist. Check the spelling. |
| `Name lookup is not answering: no DNS server is reachable` ([`userland/capsule_browser/src/browser/fetch/words.rs:58`](../../userland/capsule_browser/src/browser/fetch/words.rs#L58 "Name lookup")) | Direct: no DNS server answered. Check the network, or choose Nym or Tor, whose exits look names up. |
| `This network has not named a DNS server, so` the name `was not looked up and nothing was sent.` ([`userland/capsule_browser/src/browser/fetch/words.rs:67`](../../userland/capsule_browser/src/browser/fetch/words.rs#L67 "has not named a DNS server")) | Direct: the network gave no DNS server, so no name was asked of anyone. Reconnect to a network that names one, or choose Nym or Tor. |
| `certificate not trusted: it was issued by an authority this browser does not trust` ([`userland/capsule_browser/src/browser/fetch/tls_reason.rs:68`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L68 "certificate not trusted")) | The chain ends at a root that is not compiled in. |
| `certificate name mismatch: the certificate is for a different name, not example.org` ([`userland/capsule_browser/src/browser/fetch/tls_reason.rs:71`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L71 "certificate name mismatch")) | The certificate belongs to another host. |
| `certificate expired: the certificate of the site has expired, or this machine clock is wrong` ([`userland/capsule_browser/src/browser/fetch/tls_reason.rs:75`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L75 "certificate expired")) | Check the clock the message shows. |
| `This site only speaks TLS 1.2, which this browser does not support yet.` ([`userland/capsule_browser/src/browser/fetch/tls_reason.rs:57`](../../userland/capsule_browser/src/browser/fetch/tls_reason.rs#L57 "TLS 1.2")) | The site offers no TLS 1.3. |
| `The page is larger than 4 MB, the most this browser reads.` ([words_site.rs:40](../../userland/capsule_browser/src/browser/fetch/words_site.rs#L40 "larger than 4 MB")) | The response passed the size limit. |
| `The SOCKS proxy you set did not take the request.` ([`userland/capsule_browser/src/browser/fetch/words.rs:103`](../../userland/capsule_browser/src/browser/fetch/words.rs#L103 "did not take the request")) | Your own proxy is not running or refused. Type `proxy off` to clear it. |
| `This page is too large to show on this computer.`, then its size and what building it takes ([`userland/capsule_browser/src/browser/mem_room.rs:121`](../../userland/capsule_browser/src/browser/mem_room.rs#L121 "needs about")) | The memory the machine has left would not hold the page once built; on a machine of 256 MB a large page stops here instead of the Browser running out. Close other tabs or programs, then reload. |
| `The page was cut short:` and how many bytes arrived ([refusal.rs:82](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L82 "cut short")) | The connection closed before the whole page came. Reload. |
| `The server did not answer with an HTTP response this browser can read` ([refusal.rs:57](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L57 "HTTP response")) | The bytes that came do not start with an HTTP/1.0 or HTTP/1.1 status line. Nothing from them is shown. |
| `The server sent more than 256 KB of headers` ([refusal.rs:61](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L61 "KB of headers")) | The header section passed the size limit. |
| `The server gave the length of its answer in a way that cannot be read, or gave two lengths that disagree` ([refusal.rs:66](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L66 "length of its answer")) | `Content-Length` is not a plain number, or two of them differ, so the page could be the wrong bytes. Nothing from it is shown. |
| `The server sent its answer in pieces whose sizes or ends are malformed` ([refusal.rs:70](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L70 "in pieces")) | The chunked framing is broken. |
| `The server packed its answer in a way this browser cannot unpack` ([refusal.rs:74](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L74 "cannot unpack")) | A coding other than gzip, deflate or Brotli, or more than four stacked. |
| `The server packed its answer, and it did not unpack cleanly` ([refusal.rs:78](../../userland/capsule_browser/src/browser/http/response/refusal.rs#L78 "did not unpack cleanly")) | The coded body is damaged. Reload. |

## What is tested

The [proof crates](../overview/glossary-peer-list.md#proof-crate) that compile the modules of the Browser itself on the host passed on 2026-12-21: `capsule_browser_proofs` (902 tests), `capsule_browser_html_proofs` (44) and `browser_http_proofs` (32), with `tls_proofs` (167) for the TLS client, `route_link_proofs` (96) for the route rules, and the `qjs-prelude` check of the script bindings. They hold, among other rules, the way each connection takes and the sentence each failure gets. A booted image loading pages through a live Nym gateway or a live Tor circuit is not tested in this release.

The real-hardware report for this path covers browser traffic over Wi-Fi on the Realtek RTL8821CE, PCI `10ec:c821`: Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded. See [Wi-Fi and networking](wifi-and-networking.md).

## See also

- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md)
- [Settings](settings.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Terminal](terminal.md)
- [Boot modes](../install/boot-modes.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [What NONOS protects against](../security/protections-and-limits.md)

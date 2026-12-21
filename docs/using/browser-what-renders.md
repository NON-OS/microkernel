# The Browser: What renders

What the Browser draws, what page scripts can do, what it keeps and where it stops. Part of [The Browser](browser.md).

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

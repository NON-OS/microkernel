# The Browser

Use the Browser to open web pages and search over the network you choose, and learn what it renders, what it keeps and where it stops.

## Open the Browser

- Choose `Go` then `Browser` on the menu bar ([`userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs:57-58`](../../userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs#L57-L58 "GO_ITEMS")), or type `browser` in a Terminal. The window is titled `NONOS Browser`.
- It opens on its home page with the caret in the address bar. The home page has a search field, `Search or enter a URL`, and four shortcuts to plain http sites: `neverssl.com`, `example.com`, `info.cern.ch` and `httpforever.com`.
- The Browser is one of the eight optional apps first-boot setup can turn off. Asking for it then says the app was `turned off at setup`.
- Init keeps it off on the Safe Mode, Air-Gapped and Recovery [boot profiles](../overview/glossary-amnesic-boot.md#boot-profile).
- An image built with the `airgapped` [build profile](../overview/glossary-boot-root-record.md#build-profile) does not carry it at all: that profile drops `nonos-capsule-browser` with every other network feature.

The toolbar holds, from the left, Back, Forward, Reload (a Stop cross while a page loads), Home, the address bar, and at the right end the menu button that opens the Settings panel of the Browser itself. The right end of the address bar always names the network the next request leaves through, for example `Network: Nym mixnet`.

## Open a page or search

Type in the address bar and press `Enter`. What you typed decides what happens:

| You type | The Browser |
|---|---|
| An address that starts `http://` or `https://` | opens it as typed |
| A host name with a real top-level name, such as `example.org/news` | opens it over `https://` |
| `localhost` or a name ending in `.localhost`, an IPv4 address, or a name ending in `.onion` | opens it over plain `http://` |
| `about:loads`, `about:engine` or any other `about:` name | shows a page the Browser serves itself |
| `proxy socks5://host:port` or `proxy off` | sets or clears your own SOCKS5 proxy, see below |
| Anything else, words with spaces included | searches for it |

Searches go to `https://html.duckduckgo.com/html/?q=%s`, the version of DuckDuckGo that works without scripts. The Settings panel shows it as `Search: html.duckduckgo.com`, and nothing changes it. Another scheme typed in the bar, such as `ftp:` or `file:`, is searched for, not opened.

A `.onion` name opens over plain http because the onion circuit already encrypts the stream end to end and proves the service key, and few certificate authorities sign `.onion` names.

While a page loads, Reload turns into a Stop cross, and the page on screen, or the home page, stays until the new page arrives to replace it. The stage a load has reached and its host, `Connecting to`, `Securing`, `Requesting`, `Downloading` or `Rendering`, go to the window status line, which the page area shows only while it has no page to draw. Short messages, such as the notice when you change network, also show for six seconds in a bubble at the foot of the page, when a page is on screen.

## Keys

| Key | Where | What it does |
|---|---|---|
| `Ctrl+L`, `Alt+D`, `F6` | anywhere | puts the caret in the address bar |
| `Enter` | address bar | opens the address or searches |
| `Esc` | address bar | puts back the address of the page on screen and hands the keyboard to the page |
| `Ctrl+A`, `Ctrl+C`, `Ctrl+X`, `Ctrl+V` | address bar | select all, copy, cut and paste, through the desktop clipboard |
| `Ctrl+Left`, `Ctrl+Right`, `Ctrl+Backspace`, `Ctrl+Delete` | address bar | move or delete by word; `Shift` extends the selection |
| `Up`, `Down`, `Page Up`, `Page Down`, `Space`, `Shift+Space`, `Home`, `End` | page | scroll |
| `Tab`, `Shift+Tab` | page | move between form fields |
| `Esc` | page | leaves a form field, or stops a page that is loading |

While the page has the keyboard, its scripts hear each key first, and a script that cancels a key keeps it. The wheel scrolls the page. There are no keys for Back, Forward, Reload, zoom or find in page: in the address bar, `Ctrl` with any letter but `A`, `C`, `X`, `V` and `L` does nothing.

## Links, forms and windows

- A click on a link opens it in the same window, and a link to another part of the page scrolls there. Links to `javascript:`, `mailto:`, `tel:` or any scheme other than http and https do nothing. Pointing at a link shows its address at the bottom of the page.
- Text fields, text areas, check boxes, radio buttons, lists and buttons work. A form is sent as a GET or a urlencoded POST. A file field is left out, so nothing can be uploaded, and a form with more than 512 fields is not sent.
- There are no tabs. Each window is a process of its own, with its own cookies, history and network choice.
- One process, `app.browser`, starts at boot with the other apps and waits without a window. A window you open is normally a new process, `app.browser.1`, `app.browser.2` or `app.browser.3`, each an [endpoint](../overview/glossary-dma-pool.md#endpoint) declared in the signed [manifest](../overview/glossary-linux-personality.md#manifest). With all three open, a request for another raises one of them instead.
- `Go` then `Browser`, and `browser` typed in a Terminal, raise a Browser window that is already open, and open a new one only when there is none ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs:36-40`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs#L36-L40 "go_step")).
- Closing a window ends its process, and what the process held in memory goes with it. The boot-time `app.browser` process draws a window only when the kernel will not queue a new one; it then goes back to waiting when that window closes, and keeps what it holds in memory.

## The about: pages

- `about:loads` lists how this window page loads ended, newest last: the stage each stopped in and why, how long it took, how much arrived, and the network it went over. It keeps the last 60. Open it when a page will not load.
- The same lines go to the [serial console](../overview/glossary-rollback-index.md#serial-console) as `[BROWSER]` lines, but only in an image built with `capsule-serial-debug`, which gives the Browser its optional Debug [capability](../overview/glossary-boot-root-record.md#capability). The `hardened` and `airgapped` build profiles leave it out.
- `about:engine` is a demo page for the layout and script engines, and every other `about:` name shows it too.
- Both are served from memory and never touch the network.

## Which network a page leaves through

The Browser uses the same three networks as the rest of NONOS: the [Nym mixnet](../overview/glossary-linux-personality.md#nym-mixnet), [Tor](../overview/glossary-stark-proof.md#tor-network) and Direct. The panel calls them `Nym mixnet`, `Tor` and `Direct, not anonymised`.

```mermaid
flowchart TD
    bar["address bar"] --> about["about: page, served from memory"]
    bar --> host["each connection host"]
    host -->|".onion name"| anon["net.anon"]
    host -->|"Nym mixnet chosen"| socks["net.socks5"]
    host -->|"Tor chosen"| anon
    host -->|"Direct chosen"| sockets["net.sockets"]
    sockets -->|"proxy set"| proxy["your own SOCKS5 proxy"]
    host -->|"service not running"| refused["Navigation failed: nothing is sent"]
```

### The network a window starts on

A Browser process reads the system `Default network` once, when it starts, from the [policy store](../overview/glossary-peer-list.md#policy-store). With no value, a value it does not know, or no answer, it starts on Nym. Each new window is a new process, so a window opened after you change `Default network` in [Settings](settings.md) starts on the new network, and a window already open keeps the one it has.

### Switch the network for this window

1. Open the menu at the right end of the toolbar. The Settings panel lists the three networks with the chosen one marked, then the proxy row and the search engine.
2. Click a network. The panel closes and a notice says, for example, `Tor from the next request.`

A page already loading keeps the network it started on, with one exception: once you leave Direct, nothing more of it leaves directly (see No fallback below). While the panel is open, keys do nothing, and a click outside it closes it. The choice lasts as long as the window process, is written nowhere, and leaves the system default as it was.

### How each connection leaves

Every connection takes its way from its own host when it opens:

- Nym mixnet chosen: through `net.socks5`, the SOCKS5 front of the mixnet. The exit looks the name up.
- Tor chosen: through `net.anon`. The exit looks the name up.
- Direct chosen: through `net.sockets`, with names looked up in the clear by `net.dns`.
- A `.onion` name always goes through `net.anon`, whatever you chose, and is refused when `net.anon` is not running.
- A page reached at a `.onion` address is a page of the Tor network: everything it loads leaves through Tor, its images on ordinary hosts too.

### No fallback

When the chosen network service is not running, the page fails and nothing is sent: `The Nym mixnet is chosen, but its service net.socks5 is not running, so nothing was sent.` Nothing is tried over another network. Nothing leaves directly unless the network of the page is Direct and Direct is still your choice.

The Browser offers one switch of its own. When Nym exits stop answering, or the mixnet does not connect within its wait, the error page carries a link, `Switch to Tor and load this page again`, which points at `about:tor`. The switch lasts until you choose another network in the panel. A page cannot make it for you: the link works only on that error page.


## Your own SOCKS5 proxy

- Type `proxy socks5://host:port` in the address bar and press `Enter`, or click `Set proxy (type host:port)` in the Settings panel, which fills in `proxy socks5://` for you. Type `proxy off`, or click `Turn proxy off`, to clear it.
- It carries traffic only on Direct: with a proxy set and Direct chosen, connections go to your proxy instead of straight to the site, and the address bar reads `Network: direct, SOCKS5 proxy host:port`. With Nym or Tor chosen it is kept for Direct and carries nothing: the proxy of a network is never stacked on yours.
- The proxy must take connections without a password: the Browser offers only the no-authentication method. One that asks gets `The SOCKS proxy you set asks for a password, which this browser cannot give.`
- The host may not hold `/`, `@` or spaces, and the port must be 1 to 65535.
- The name of the site travels to the proxy inside the SOCKS5 request, so the proxy looks it up.
- Each window opens without a proxy, and the proxy is forgotten when its window closes.

## How long a page may wait

A mixnet holds every packet at every hop on purpose, so its waits are the longest:

| Network | With nothing arriving | Whole fetch |
|---|---|---|
| Direct | 12 seconds, and 8 seconds to connect | 2 minutes |
| Nym mixnet | 3 minutes | 15 minutes |
| Tor | 30 seconds | 5 minutes |

- A response whose headers have arrived when time runs out is shown as far as it got.
- While Nym or Tor is still coming up, or its service has no room, the fetch asks again every second for up to 3 minutes.
- A failure that might not happen again (no connection, a send that broke, no answer, a proxy that restarted, silent Nym exits) is tried up to twice more before the error page shows. A certificate or TLS failure is never tried again, nor a form sent with POST once its request may have left.

## Secure connections

- HTTPS is TLS 1.3 only, through the shared `nonos_tls` client, with ChaCha20-Poly1305 or AES-128-GCM and an X25519 or P-256 key exchange. A site that speaks only TLS 1.2 fails with `This site only speaks TLS 1.2, which this browser does not support yet.`
- The Browser accepts a server certificates only when the first names the host among the DNS names of its subjectAltName (a `*.` name covers one label), every certificate is inside its validity window by this machine clock, each is signed by the next, each issuer is a CA, there are at most ten, and the top one is a trusted root or was signed by one.
- The roots are fixed at build: 145 root certificates, the Mozilla root set as last updated by Mozilla on 11 February 2026, compiled into `nonos_tls`. Nothing adds a root, removes one, or lets you go past a refused certificate.
- There is no revocation check, no OCSP and no CRL. A revoked certificate still inside its validity window is accepted.
- A wrong clock makes good certificates look expired or not yet valid. The message then shows the time the check used, as `it reads 2026-10-06 12:00 UTC` or `the clock could not be read`.

## What a site learns

- Every request carries `Host`, `User-Agent`, `Accept`, `Accept-Language: en-US,en;q=0.5`, `Accept-Encoding: gzip, deflate` and `Connection`, plus `Cookie` when the jar holds one and the form headers on a POST. It carries no `Referer` and nothing else.
- The `User-Agent` is the Firefox 128 ESR on Windows string that Tor Browser sends from every platform, so a site sees a common string, not one only NONOS sends. The `navigator.userAgent` of a page says the same.
- Over Direct with no proxy of your own, every site sees this machine address and your local network sees each name looked up. Over Nym or Tor, the exit sees the host name and the content of a plain http page. A `.onion` service is reached inside the Tor network, with no exit.

Continued in [The Browser: What renders](browser-what-renders.md).

## See also

- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md)
- [Settings](settings.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Terminal](terminal.md)
- [Boot modes](../install/boot-modes.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [What NONOS protects against](../security/protections-and-limits.md)

# The Browser

Use the Browser to open web pages and search over the network you choose, and learn what it renders, what it keeps and where it stops.

## Parts

- [Networks, proxies and waiting](browser-networks.md)
- [What renders, what scripts can do, what the Browser keeps](browser-what-renders.md)
- [Where this comes from](browser-sources.md)

## Open the Browser

- Choose `Go` then `Browser` on the menu bar ([`userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs:57-58`](../../userland/capsule_desktop_shell/src/render/menubar_menu/rows.rs#L57-L58 "GO_ITEMS")), or type `browser` in a Terminal. The window is titled `NONOS Browser`.
- It opens on its home page with the caret in the address bar. The home page has a search field, `Search or enter address`, and four shortcuts to plain http sites: `neverssl.com`, `example.com`, `info.cern.ch` and `httpforever.com`.
- The Browser is one of the eight optional apps first-boot setup can turn off. Asking for it then says the app was `turned off at setup`.
- Init keeps it off on the Safe Mode, Air-Gapped and Recovery [boot profiles](../overview/glossary-amnesic-boot.md#boot-profile).
- An image built with the `airgapped` [build profile](../overview/glossary-boot-root-record.md#build-profile) does not carry it at all: that profile drops `nonos-capsule-browser` with every other network feature.

The toolbar holds, from the left, Back, Forward, Reload (a Stop cross while a page loads), Home, the address bar, and at the right end the menu button that opens the Settings panel of the Browser itself. The right end of the address bar always names the network the next request leaves through, for example `Network: Nym mixnet`.

An address whose host could pass for another is shown spelled out in its ASCII form, as `xn--80ak6aa92e.com` for a host written in Cyrillic letters that look like `apple.com`. That happens when one part of the host mixes alphabets, is written only in letters that look like Latin ones, holds a character in no alphabet a name is written in, or hides a character that is not drawn or that turns the text around ([host_doubt](../../userland/capsule_browser/src/browser/shell/host_shown.rs#L88 "host_doubt")). While you are not typing there, the right end of the bar then says why: `This address uses look-alike letters` or `This address hides some of its characters` ([words](../../userland/capsule_browser/src/browser/shell/host_shown.rs#L40 "words")). Tabs, history and bookmarks name the site the same way. A page's title is drawn only on its own tab, with any such character taken out ([title](../../userland/capsule_browser/src/browser/shell/site_label.rs#L37 "title")).

## Open a page or search

Type in the address bar and press `Enter`. What you typed decides what happens:

| You type | The Browser |
|---|---|
| An address that starts `http://` or `https://` | opens it as typed |
| A host name with a real top-level name, such as `example.org/news` | opens it over `https://` |
| `localhost` or a name ending in `.localhost`, an IPv4 address, or a name ending in `.onion` | opens it over plain `http://` |
| `about:loads`, `about:engine` or any other `about:` name | shows a page the Browser serves itself |
| `proxy socks5://host:port` or `proxy off` | sets or clears your own SOCKS5 proxy, see [Your own SOCKS5 proxy](browser-networks.md#your-own-socks5-proxy) |
| Anything else, words with spaces included | searches for it |

Searches go to `https://html.duckduckgo.com/html/?q=%s`, the version of DuckDuckGo that works without scripts. That is the default: in the Settings panel you can choose `Custom` and give your own address, starting with `https://` or `http://`, with `%s` where the words go. Another scheme typed in the bar, such as `ftp:` or `file:`, is searched for, not opened.

A `.onion` name opens over plain http because the onion circuit already encrypts the stream end to end and proves the service key, and few certificate authorities sign `.onion` names.

While a page loads, Reload turns into a Stop cross, and the page on screen, or the home page, stays until the new page arrives to replace it. The stage a load has reached and its host, `Connecting to`, `Securing`, `Requesting`, `Downloading` or `Rendering`, go to the window status line, which the page area shows only while it has no page to draw. Short messages, such as the notice when you change network, also show for six seconds in a bubble at the foot of the page, when a page is on screen.

## Keys

| Key | Where | What it does |
|---|---|---|
| `Ctrl+L`, `Alt+D`, `F6` | anywhere | puts the caret in the address bar |
| `Alt+Left`, `Alt+Right` | anywhere | Back and Forward |
| `F5`, `Ctrl+R` | anywhere | Reload, or Stop while a page loads |
| `Alt+Home` | anywhere | Home |
| `Ctrl+D` | anywhere | stars the page, or takes the star off |
| `F9` | anywhere | Reader |
| `Ctrl+B` | anywhere | shows, narrows or hides the sidebar, as its button does |
| `Ctrl+Shift+A` | anywhere | the Tabs page |
| `Ctrl+,` | anywhere | the Settings panel of the Browser, as the network name in the address bar does |
| `Ctrl+Shift+Delete` | anywhere | forgets the site of the page on screen, in every tab: its cookies on every network, its kept connections, its history, its page loads and the addresses remembered for it |
| `Enter` | address bar | opens the address or searches |
| `Esc` | address bar | puts back the address of the page on screen and hands the keyboard to the page |
| `Ctrl+A`, `Ctrl+C`, `Ctrl+X`, `Ctrl+V` | address bar | select all, copy, cut and paste, through the desktop clipboard |
| `Shift+Delete`, `Ctrl+Insert`, `Shift+Insert` | address bar | cut, copy and paste, as `Ctrl+X`, `Ctrl+C` and `Ctrl+V` do ([`edit_key_map.rs:39`](../../userland/capsule_browser/src/browser/omnibox/edit_key_map.rs#L39 "Cut")) |
| `Home`, `End` | address bar | the start or end of the address; `Shift` extends the selection |
| `Ctrl+Left`, `Ctrl+Right`, `Ctrl+Backspace`, `Ctrl+Delete` | address bar | move or delete by word; `Shift` extends the selection |
| `Up`, `Down`, `Page Up`, `Page Down`, `Space`, `Shift+Space`, `Home`, `End` | page | scroll |
| `Tab`, `Shift+Tab` | page | move between the links, buttons, check boxes, lists and form fields of the page, drawing a ring round the one reached |
| `Enter`, `Space` | page | clicks the link, button, check box or list `Tab` reached, as a press on it would; `Space` scrolls past a link |
| `Esc` | page | leaves what `Tab` reached or a form field, or stops a page that is loading |

While the page has the keyboard, its scripts hear each key first, and a script that cancels a key keeps it. The wheel scrolls the page. The toolbar keys work wherever the keyboard is, and the page does not hear them. There are no keys for zoom or find in page: in the address bar, `Ctrl` with any letter but `A`, `C`, `X`, `V`, `L`, `T`, `W` and those of the toolbar does nothing. Anywhere in the window, `Ctrl+T` opens a tab, `Ctrl+W` closes the current one, and `Ctrl+Tab` and `Ctrl+Shift+Tab` go to the next and the previous ([`on_tabbar.rs:39`](../../userland/capsule_browser/src/browser/event/on_tabbar.rs#L39 "tab_key")).

## Links, forms and windows

- A click on a link opens it in the same window, and a link to another part of the page scrolls there. Links to `javascript:`, `mailto:`, `tel:` or any scheme other than http and https do nothing. Pointing at a link shows its address at the bottom of the page.
- Text fields, text areas, check boxes, radio buttons, lists and buttons work. A form is sent as a GET or a urlencoded POST. A file field is left out, so nothing can be uploaded, and a form with more than 512 fields is not sent.
- A page follows the desktop's text size as a zoom: at `Largest`, twice the usual size, it is drawn twice as large and laid out again to the width of the window, so its text wraps rather than running off the side.
- A window holds up to 10 tabs, and an eleventh says `No more tabs can be opened. Close a tab to open another.` ([`tab_rest.rs:48`](../../userland/capsule_browser/src/browser/ui/tab_rest.rs#L48 "FULL")). Each window is a process of its own, with its own cookies, history and network choice. When memory runs short, the tab out of view that was in view longest ago lets go of its page, and loads it again when shown, saying `This tab was unloaded to save memory, so it is loading again.` ([`tab_rest.rs:45`](../../userland/capsule_browser/src/browser/ui/tab_rest.rs#L45 "UNLOADED")); text typed into a form on that page is not kept.
- One process, `app.browser`, starts at boot with the other apps and waits without a window. A window you open is normally a new process, `app.browser.1`, `app.browser.2` or `app.browser.3`, each an [endpoint](../overview/glossary-dma-pool.md#endpoint) declared in the signed [manifest](../overview/glossary-linux-personality.md#manifest). With all three open, a request for another raises one of them instead.
- `Go` then `Browser`, and `browser` typed in a Terminal, raise a Browser window that is already open, and open a new one only when there is none ([`userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs:36-40`](../../userland/capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs#L36-L40 "go_step")).
- Closing a window ends its process, and what the process held in memory goes with it. The boot-time `app.browser` process draws a window only when the kernel will not queue a new one; it then goes back to waiting when that window closes, and keeps what it holds in memory.

## The about: pages

- `about:loads` lists how this window page loads ended, newest last: the stage each stopped in and why, how long it took, how much arrived, and the network it went over. It keeps the last 60. Open it when a page will not load. The system log is given each of these lines with the site put as `a site`, so it says how a load ended, never where.
- The same lines go to the [serial console](../overview/glossary-rollback-index.md#serial-console) as `[BROWSER]` lines, but only in an image built with `capsule-serial-debug`, which gives the Browser its optional Debug [capability](../overview/glossary-boot-root-record.md#capability). The `hardened` and `airgapped` build profiles leave it out.
- `about:engine` is a demo page for the layout and script engines, and every other `about:` name shows it too.
- Both are served from memory and never touch the network.

## Secure connections

- HTTPS is TLS 1.3 only, through the shared `nonos_tls` client, with ChaCha20-Poly1305 or AES-128-GCM and an X25519 or P-256 key exchange. A site that speaks only TLS 1.2 fails with `This site only speaks TLS 1.2, which this browser does not support yet.`
- The Browser accepts a server certificates only when the first names the host among the DNS names of its subjectAltName (a `*.` name covers one label), every certificate is inside its validity window by this machine clock, each is signed by the next, each issuer is a CA, there are at most ten, and the top one is a trusted root or was signed by one.
- The roots are fixed at build: 145 root certificates, the Mozilla root set as last updated by Mozilla on 11 February 2026, compiled into `nonos_tls`. Nothing adds a root, removes one, or lets you go past a refused certificate.
- A refused certificate fills the tab with a page in plain words: what was wrong (expired, not valid yet, made out to another name, signed by the site itself, from an authority the Browser does not trust, unreadable), what that can mean, and that there is no way on. No page offers to continue anyway, for any site. There is no HSTS list, because no site can be opened past a certificate refusal in the first place.
- There is no revocation check, no OCSP and no CRL. A revoked certificate still inside its validity window is accepted.
- A wrong clock makes good certificates look expired or not yet valid. The message then shows the time the check used, as `it reads 2026-10-06 12:00 UTC` or `the clock could not be read`.

## What a site learns

- Every request carries `Host`, `User-Agent`, `Accept`, `Accept-Language: en-US,en;q=0.5`, `Accept-Encoding: gzip, deflate, br` and `Connection`, plus `Cookie` when the jar holds one and the form headers on a POST. It carries no `Referer` and nothing else. Its `Accept` is the one Firefox 128 sends for what it fetches: a page, an image, a stylesheet, a script or a font.
- Cookies are kept in memory only, one jar for each network, and go with the window's process when it ends. Nothing a site sets is written to disk; the only file the Browser writes holds your bookmarks, tab groups, reader and appearance settings and search engine.
- Third-party cookies are off. What a page pulls in from another site, such as an image or a script, carries no cookie and keeps none it sets, so a site embedded in many pages cannot follow you between them. Hosts of the page's own site, the name one label above its public suffix, share its cookies.
- `Ctrl+Shift+Delete` forgets the site of the page on screen, in every tab: its cookies go from all three jars, its kept connections close, its visits leave the History page and its pages leave each tab's Back and Forward (the page on screen stays), its page loads leave `about:loads`, and the addresses remembered for its hosts go. No other site's are touched, and your bookmarks and saved downloads stay. The status line and a notice over the page say what went, as `Forgot example.com: 3 cookies removed`.
- Settings, under Privacy & data, has `See what each site keeps`. It opens the Site data page, which lists every site that keeps anything in the window, by name, with what it keeps in plain words, as `2 cookies, 1 visit in History, 1 open connection` ([words](../../userland/capsule_browser/src/browser/shell/site_data.rs#L92 "words")). It counts across every tab, from the same places `Ctrl+Shift+Delete` clears ([site_keeps](../../userland/capsule_browser/src/browser/app/site_keeps.rs#L33 "site_keeps")). The button on a row forgets that site in the same way ([forget_named](../../userland/capsule_browser/src/browser/event/forget_site.rs#L53 "forget_named")). The line under its title says that all of it is in memory only and goes when the Browser closes.
- History and the download list are kept in memory only, are never written to disk or sent anywhere, and go with the window's process. A file you save stays where you saved it. In Settings, `Clear history now` takes the visits the History page lists, each tab's Back and Forward (the page on screen stays), the page loads `about:loads` keeps, the addresses remembered for hosts lately visited, the connections kept open to them, and the copy of a page the reader kept, unless the reader is on screen; each is wiped to zeros before it goes ([`history_clear_tests.rs:94`](../../userland/capsule_browser_proofs/src/history_clear_tests.rs#L94 "what_clear_history_lets_go_is_wiped_to_zeros_first")). `Clear download list` takes the list and leaves the saved files. `Clear all` takes the visits, the cookies of every site, the whole download list and kept records at once, and wipes to zeros any download still waiting to be saved, so it is never written; bookmarks, settings and files already saved stay, and it says what it cleared ([`kept_now.rs:53`](../../userland/capsule_browser/src/browser/shell/kept_now.rs#L53 "CLEARS")). Images and style sheets are held only for the page on screen.
- The `User-Agent` is the Firefox 128 ESR on Windows string that Tor Browser sends from every platform, so a site sees a common string, not one only NONOS sends. The `navigator.userAgent` of a page says the same, and its `platform` and `languages` agree with the agent string and `Accept-Language`.
- A page reads the same of every NONOS machine: `document.referrer` is empty, as no request carries a `Referer`; the time zone is UTC; every clock moves in tenths of a second; `navigator.hardwareConcurrency` is 2 whatever the cores; `devicePixelRatio` is 1 at every scale; and there is no canvas read-back, so a page cannot fingerprint the way this machine draws. A web page is drawn in a letterbox: the page area cut to whole steps of 200 by 100 CSS px, centred, with the margins in the background colour, and the page and its `screen` read that box. The one thing a page reads of you is `prefers-reduced-motion`, which says `reduce` when you have turned UI animations off in Settings, so a page can show you a still version. There is no WebRTC and no network API for scripts, so no page can learn a local or public address of this machine.
- Over Direct with no proxy of your own, every site sees this machine address and your local network sees each name looked up. Over Nym or Tor, the exit sees the host name and the content of a plain http page. A `.onion` service is reached inside the Tor network, with no exit.

## Downloads

A response the Browser cannot show, such as an archive, a PDF or a picture opened on its own, is saved to `/home/Downloads` when you opened it yourself under the last part of its address, with ` (2)` and so on added when that name is taken. The Downloads page lists each one this session, newest first. A file is at most 4 MB, the most the Browser reads of any response ([downloads.rs:29](../../userland/capsule_browser/src/browser/shell/downloads.rs#L29 "MAX_SAVE")). A file a script of the page sends the tab to is listed and not saved: its row says `The page started it, not you`.

A download that was not saved says why on its row, and what to do on the line under its name: `The disk is full`, then `Free some space, then download it again` ([`userland/capsule_browser/src/browser/shell/dl_words.rs:46`](../../userland/capsule_browser/src/browser/shell/dl_words.rs#L46 "The disk is full")). A disk only read says `The disk can only be read`, then `Download it again once the disk can be written to`; a disk taken out says `The disk was taken out`, then `Put the disk back, then download it again`; a write the disk took only part of says `The disk took only part of it`; and a file whose every free name was taken says `Every free name was taken` ([`userland/capsule_browser/src/browser/shell/dl_words.rs:48-51`](../../userland/capsule_browser/src/browser/shell/dl_words.rs#L48-L51 "Every free name was taken")). A file is never opened or run after it is saved: the Browser has no way to start a program or hand a file to one, and a test reads its sources to hold that ([`userland/capsule_browser_proofs/src/dl_words_tests.rs:83`](../../userland/capsule_browser_proofs/src/dl_words_tests.rs#L83 "mk_spawn_instance")). A download whose connection closed before it was whole is listed as cut off, with how much of it came, and nothing of it is kept. On an amnesic boot a saved file stays in memory and goes at shutdown, and the Downloads page says so under its title: `Downloads go at power off unless copied to a kept drive`.

## What the Browser keeps

Everything but two files lives in the memory of the Browser and goes when its window closes. The two files go through the file server's persist, which an Amnesic boot refuses: on such a boot they too stay in memory, and go when the machine shuts down.

| What | Where it lives | `Ctrl+Shift+Delete` | Amnesic boot |
|---|---|---|---|
| Cookies | memory, one jar for each network | the site's go, from every jar | memory only |
| Kept connections | memory, each tab | the site's close, in every tab | memory only |
| Visits on the History page | memory | the site's go; `Clear history now` takes all | memory only |
| Back and Forward | memory, each tab | the site's pages go, in every tab, but the page on screen | memory only |
| Page loads (`about:loads`) | memory, the last 60 | the site's go | memory only |
| Remembered addresses | memory, five minutes each | the site's hosts' go | memory only |
| Images and style sheets | memory, the page on screen only | kept while its page is shown | memory only |
| Page storage (`localStorage`, `sessionStorage`) | memory, the page only: the next page starts empty | goes with the page | memory only |
| The download list | memory | stays; `Clear download list` takes it | memory only |
| Saved downloads | `/home/Downloads` | stay: you saved them | refused on disk, in memory until shutdown |
| Bookmarks, tab groups, reader and appearance settings, search engine | `/home/.browser/state.bin` | stay: you made them | refused on disk, in memory until shutdown |

## See also

- [Privacy networks](privacy-network.md)
- [The desktop](desktop.md)
- [Settings](settings.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Terminal](terminal.md)
- [Boot modes](../install/boot-modes.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [What NONOS protects against](../security/protections-and-limits.md)

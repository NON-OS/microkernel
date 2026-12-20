# The Browser: networks, proxies and waiting

Which network a page of the Browser leaves through, how to use a SOCKS5 proxy of your own, and how long a page may wait.

## Which network a page leaves through

The Browser uses the same three networks as the rest of NONOS: the [Nym mixnet](../overview/glossary-linux-personality.md#nym-mixnet), [Tor](../overview/glossary-stark-proof.md#tor-network) and Direct. The panel calls them `Nym mixnet`, `Tor` and `Direct, not anonymised`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

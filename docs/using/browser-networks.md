# The Browser: networks, proxies and waiting

Which network a page of the Browser leaves through, how to use a SOCKS5 proxy of your own, and how long a page may wait.

## Which network a page leaves through

The Browser uses the same three networks as the rest of NONOS: the [Nym mixnet](../overview/glossary-linux-personality.md#nym-mixnet), [Tor](../overview/glossary-stark-proof.md#tor-network) and Direct. The panel calls them `Nym mixnet`, `Tor` and `Direct, not anonymised` ([choice.rs:40](../../userland/capsule_browser/src/browser/net/mixnet/choice.rs#L40 "Direct, not anonymised")).

Direct is built into the Browser only in a development image: its `direct-route` feature is a development feature ([Capsule.mk:26](../../userland/capsule_browser/Capsule.mk#L26 "direct-route")). A release Browser lists Nym and Tor alone ([network_line.rs:28](../../userland/capsule_browser/src/browser/settings/network_line.rs#L28 "NETWORKS")), and Direct asked of it is the Nym mixnet ([choice.rs:67](../../userland/capsule_browser/src/browser/net/mixnet/choice.rs#L67-L76 "direct-route")). What this page says of Direct and of your own proxy holds for a development image.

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

A Browser process reads the system `Default network` once, when it starts, from the [policy store](../overview/glossary-peer-list.md#policy-store). With no value, a value it does not know, or no answer, it starts on Nym ([system_default.rs:25](../../userland/capsule_browser/src/browser/net/mixnet/system_default.rs#L25 "from_system_default"), [choice.rs:64](../../userland/route_choice/src/choice.rs#L64-L65 "Nym")). Each new window is a new process, so a window opened after you change `Default network` in [Settings](settings.md) starts on the new network, and a window already open keeps the one it has.

### Switch the network for this window

1. Open the menu at the right end of the toolbar. The Settings panel lists the three networks with the chosen one marked, then the proxy row and the search engine.
2. Click a network. The panel closes and a notice says, for example, `Tor from the next request.` ([net_act.rs:35](../../userland/capsule_browser/src/browser/settings/net_act.rs#L35 "from the next request"))

A page already loading keeps the network it started on, with one exception: once you leave Direct, nothing more of it leaves directly (see No fallback below). While the panel is open, keys do nothing, and a click outside it closes it. The choice lasts as long as the window process, is written nowhere, and leaves the system default as it was.

### How each connection leaves

Every connection takes its way from its own host when it opens ([way.rs:96](../../userland/capsule_browser/src/browser/net/mixnet/way.rs#L96 "is_onion")):

- Nym mixnet chosen: through `net.socks5`, the SOCKS5 front of the mixnet. The exit looks the name up.
- Tor chosen: through `net.anon`. The exit looks the name up.
- Direct chosen: through `net.sockets`, with names looked up in the clear by `net.dns`.
- A `.onion` name always goes through `net.anon`, whatever you chose, and is refused when `net.anon` is not running.
- A page reached at a `.onion` address is a page of the Tor network: everything it loads leaves through Tor, its images on ordinary hosts too.

### No fallback

When the chosen network service is not running, the page fails and nothing is sent: `The Nym mixnet is chosen, but its service net.socks5 is not running, so nothing was sent.` ([`userland/capsule_browser/src/browser/net/mixnet/refusal.rs:63`](../../userland/capsule_browser/src/browser/net/mixnet/refusal.rs#L63 "The Nym mixnet is chosen")) Nothing is tried over another network ([choice.rs:25](../../userland/capsule_browser/src/browser/net/mixnet/choice.rs#L25 "not a fallback")). Nothing leaves directly unless the network of the page is Direct and Direct is still your choice.

The Browser offers one switch of its own. When Nym exits stop answering, or the mixnet does not connect within its wait, the error page carries a link, `Switch to Tor and load this page again`, which points at `about:tor` ([rule.rs:55](../../userland/capsule_browser/src/browser/fetch/exits/rule.rs#L55 "SWITCH"), [rule.rs:71](../../userland/capsule_browser/src/browser/fetch/exits/rule.rs#L71 "Switch to Tor")). The switch lasts until you choose another network in the panel. A page cannot make it for you: the link works only on that error page.


## Your own SOCKS5 proxy

- Type `proxy socks5://host:port` in the address bar and press `Enter` ([said.rs:48](../../userland/capsule_browser/src/browser/proxy/said.rs#L48 "proxy socks5://host:port")), or type `host:port` in the proxy field of the Settings panel ([net_act.rs:41](../../userland/capsule_browser/src/browser/settings/net_act.rs#L41 "set_proxy")). Type `proxy off`, or use the control in the panel, to clear it ([net_act.rs:62](../../userland/capsule_browser/src/browser/settings/net_act.rs#L62 "proxy_off")).
- It carries traffic only on Direct: with a proxy set and Direct chosen, connections go to your proxy instead of straight to the site, and the address bar reads `Network: direct, SOCKS5 proxy host:port` ([network_line.rs:36](../../userland/capsule_browser/src/browser/settings/network_line.rs#L36 "SOCKS5 proxy")). With Nym or Tor chosen it is kept for Direct and carries nothing: the proxy of a network is never stacked on yours.
- The proxy must take connections without a password: the Browser offers only the no-authentication method. One that asks gets `The SOCKS proxy you set asks for a password, which this browser cannot give.` ([`userland/capsule_browser/src/browser/fetch/words.rs:102`](../../userland/capsule_browser/src/browser/fetch/words.rs#L102 "asks for a password"))
- The host may not hold `/`, `@` or spaces, and the port must be 1 to 65535 ([parse_socks5.rs:24](../../userland/capsule_browser/src/browser/proxy/parse_socks5.rs#L24-L29 "port")).
- The name of the site travels to the proxy inside the SOCKS5 request, so the proxy looks it up.
- Each window opens without a proxy, and the proxy is forgotten when its window closes.

## How long a page may wait

A mixnet holds every packet at every hop on purpose, so its waits are the longest ([budget.rs:43](../../userland/capsule_browser/src/browser/fetch/budget.rs#L43-L62 "DIRECT")):

| Network | With nothing arriving | Whole fetch |
|---|---|---|
| Direct | 12 seconds, and 8 seconds to connect | 2 minutes |
| Nym mixnet | 3 minutes | 15 minutes |
| Tor | 30 seconds | 5 minutes |

- A response whose headers have arrived when time runs out is shown as far as it got.
- While Nym or Tor is still coming up, or its service has no room ([hold.rs:21](../../userland/capsule_browser/src/browser/fetch/types/hold.rs#L21 "Wait")), the fetch asks again every second for up to 3 minutes.
- A failure that might not happen again (no connection, a send that broke, no answer, a proxy that restarted, silent Nym exits) is tried up to twice more before the error page shows ([constants.rs:20](../../userland/capsule_browser/src/browser/fetch/constants.rs#L20 "MAX_RETRIES")). A certificate or TLS failure is never tried again, nor a form sent with POST once its request may have left ([`userland/capsule_browser/src/browser/fetch/retryable_error.rs:36`](../../userland/capsule_browser/src/browser/fetch/retryable_error.rs#L36 "POST")).

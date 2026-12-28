# App images: Telegram Desktop 6.3.4-r0

The Telegram app image is built from Alpine v3.23, with Qt 6.10.3, rather
than from the 5.0.1 of v3.20, which runs on Qt 6.6.3.

## Which release

A program is placed whole in one member, which holds 128 MiB, never in
pieces. Each newer Alpine release carries a larger Telegram:

| Alpine | Telegram | program |
|---|---|---|
| v3.20 | 5.0.1-r6 | 83391088 bytes |
| v3.23 | 6.3.4-r0 | 101873896 bytes |
| v3.24 | 6.8.5-r0 | 113297960 bytes, but its package needs `libada.so.3`, which no package of v3.24 provides |
| v3.25 | 7.4.4-r1 | 140931408 bytes, past one member |

6.3.4 is the newest that builds. Its program is `/usr/bin/Telegram`:

```
python3 -m nonos_linux_pack image --package telegram-desktop --release v3.23 \
  --mask 'WAYLAND FILES_HOME NET_ANON' --program /usr/bin/Telegram --out OUT --cache CACHE
```

| | 5.0.1-r6 | 6.3.4-r0 |
|---|---|---|
| measurement | `720f7756…941dc8` | `47692736…41b484` ([entry](../../nonos-data/market/images/linux.nonos-image-telegram-desktop.json#L7 "measurement")) |
| image | 100635589 bytes | 167471589 bytes |
| packages | 253 | 253 |
| image version | 1 | 2 |

Laid out on a Linux host with `python3 -m nonos_linux_pack unpack` and
started in a chroot without a display, it names itself 6.3.4 and keeps
running. Its first start, before any sign-in, writes 14.8 MB at scale 1
and 56.3 MB at scale 2, which the larger home of its listing holds
([home_listings.rs](../../userland/capsule_linux/src/linux/app/home_listings.rs#L65 "TELEGRAM_IMAGE")).
The catalogue listing `linux.telegram-desktop` installs 5.0.1-r6 from the
release the catalogue reads, and keeps its own larger home.

The test image carries this image on its stick, and its row
`telegram-start` installs it from there by the market's install and opens it
from the Marketplace, waiting on the name Telegram gives its window
([telegram-start.steps](../../userland/capsule_linux/test/telegram-start.steps)).

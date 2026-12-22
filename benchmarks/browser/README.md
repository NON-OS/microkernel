# Browser page loads

The method and the Linux side of the CMP-BRW row of the 0.9.4 release
table: Firefox and Chromium, each from a pinned upstream release, loading
the same fixed pages from a local server on the machine that runs NONOS,
so the NONOS browser can be read against both.

## How it works

`fetch_pins.sh` fetches each browser and refuses any file whose sha256
differs from its pin: Firefox 162.0.2, pinned to the sum Mozilla
publishes beside it
([`benchmarks/browser/fetch_pins.sh:31`](fetch_pins.sh#L31 "firefox_sha")),
and Chrome for Testing 159.0.8154.112, which has no published sum, so its
pin is the sha256 of the file as fetched
([`benchmarks/browser/fetch_pins.sh:33`](fetch_pins.sh#L33 "chrome_sha")).
Both were the newest stable release on 2026-12-21. Nothing fetched is
committed. The Chrome zip is unpacked with the mode bits it records, so its
helper programs stay executable, and a member that would land outside the
pins directory is refused
([`benchmarks/browser/unzip.py:30`](unzip.py#L30 "extract")).

Four pages, generated from a fixed seed, so every browser gets the same
bytes
([`benchmarks/browser/pages.py:72`](pages.py#L72 "PAGES")):

| Page | What it asks of the browser |
|---|---|
| text | 400 paragraphs of 120 words to wrap |
| grid | a CSS grid of 3000 coloured cells |
| table | a table of 2000 rows |
| svg | an inline SVG of 4000 circles |

Each page ends with a script that, after the load event, reports to the
page server the Navigation Timing load end the browser measured and its first
contentful paint, waiting up to 2 s for the paint entry
([`benchmarks/browser/pages.py:28`](pages.py#L28 "REPORT")). The figure is
the one the browser measured, with no automation framework in between. The
server takes only a report that names a page it serves and carries numbers
([`benchmarks/browser/server.py:61`](server.py#L61 "take")).

A load
([`benchmarks/browser/run.py:69`](run.py#L69 "one")) starts the browser
headless at 1920 by 1080 with a profile of its own, removed after, so every
load is cold
([`benchmarks/browser/browsers.py:30`](browsers.py#L30 "command")). The
browsers take turns, page by page, 10 loads each by default. A load waits
30 s for its report, and fails at once if the browser exits first
([`benchmarks/browser/server.py:70`](server.py#L70 "wait")). The table
gives per browser and page the load end and the first paint, median and
range, and counts every load that never reported
([`benchmarks/browser/run.py:49`](run.py#L49 "table")). `summary.md` heads
it with the date, the commit, the version each browser printed, the screen
size and the loads.

The tests serve the pages, send the server bad and good reports, and read
the table, with no browser
([`benchmarks/browser/test_browser.py:47`](test_browser.py#L47 "server")).

On 2026-12-21 at 78295fa6d, on an AMD Ryzen 9 7900, headless, with
`run.py --pins <pins> --loads 10`, all 80 loads reported and none failed.
Median of 10 cold loads, load end / first paint, in ms:

| Browser | grid | svg | table | text |
|---|---|---|---|---|
| Chrome for Testing 159 | 76 / 96 | 50 / 72 | 72 / 100 | 70 / 92 |
| Firefox 162 | 161 / 173 | 150 / 155 | 169 / 170 | 168 / 169 |

## Limits

- The browsers run headless on the host, not in a Linux guest: headless
  mode paints offscreen, so a figure ranks the two browsers on these pages,
  not the frame a person sees.
- Chrome for Testing has no published sum. Its pin holds the file to what
  was fetched on the pin date; it cannot show that file was the one
  released.
- The NONOS browser is booted under QEMU and loads the same pages from the
  host; that side is a later unit.

## Check it yourself

```sh
python3 -m unittest benchmarks/browser/test_browser.py benchmarks/browser/test_unzip.py
bash benchmarks/browser/fetch_pins.sh <pins>
python3 benchmarks/browser/run.py --pins <pins> --loads 10
cat target/browser/summary.md
```

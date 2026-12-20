# capsule_city: frame rate on a booted image

This page covers what the City writes to the serial line with
`city-frametime`, and the paint rates of the 0.9.4 gate.

## Frame rate on a booted image

With `city-frametime`, the City opens the 16-agent recorded log
(`city_proofs/vectors/terminal16.nevl`) held at its last record. Every 60
paints it writes `[CITY-FT]` to the serial line: the paints so far and the
milliseconds spent painting them, by the uptime clock, with the heap held,
its high-water mark and its size. `[CITY-FRAMES]` follows with the median,
the 99th percentile and the slowest of those 60 paints, and `[CITY-SLOW]`
with the split of the slowest one: `look_ms` (the moment and its look drawn),
`grade_ms` (the art direction over it), `rest_ms` (the display over that)
and `heap_mapped_kb`, what the heap mapped while it painted.

### The 0.9.4 gate

Measured on the city development image built (SHA-256
`71c08cec0106…`), booted with
`nix run .#qemu -- --image target/dev/tree/target/release/city-dev/nonos.img --fresh --headless --smp 1 --net isolated --size <W>x<H> --serial <log>`
on QEMU 11.1.1 under TCG (no KVM), one vCPU (`-cpu max,-avx2`), 8 GB, on 4
cores of an Intel Xeon at 2.30 GHz, with nothing else running on the host.
The City was opened from the Terminal (`city`) and left on Watch: no key,
no picture. After two minutes, the paints of the next five minutes were
counted from the `[CITY-FT]` lines: the difference between the last line
before the window and the last line in it.

| Screen | Window | Paints | ms painting | Paint rate | Shown |
|---|---|---|---|---|---|
| 1920x1080 | 1918x976 | 4020 | 171,488 | 23.4 per second | about 13.4 per second |
| 3840x2160 | 3836x1994 | 1500 | 111,304 | 13.5 per second | about 5.0 per second |

The paint rate is paints over the time spent painting: how fast the City
draws a frame. "Shown" is paints over the five minutes of the window: how
often a new frame reached the screen, since the City paints when the
compositor takes a frame, not as fast as it can. It is "about" because the
lines come every 60 paints. The readings and every line are kept in
`gate_<size>-71c08cec0106.json` and `.lines.txt`, beside this page.

These are QEMU figures under software emulation, not hardware ones. The
Agora ran with no network, its Nym client unable to reach a gateway; a run
with it online needs a host whose QEMU user network reaches the internet.
Three earlier boots read 23.7, 23.8
and 22.0 paints per second at 1918x976.

The City as it was drawn on a boot:
[booted_city_1920x1080.png](booted_city_1920x1080.png). The
design review set, at both sizes, is in `docs/release-evidence/0.9.4/city-design-shots/`.

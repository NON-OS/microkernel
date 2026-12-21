# Terminal: the street

The street the Terminal opens on, and the keys that move along it.

## The street

The Terminal first opens on a street, not a prompt: a neon city at dusk in pixel art, drawn from the counters of the machine itself, along which a runner goes to the places the machine is used from. The shell is one of those places, the console at the west end. The first time, a walkthrough of three steps shows the way to the signboard and the console; `Esc` skips it, and `F1` shows the keys at any time. After that the Terminal opens on the side it was left on: closed from the shell, it opens at the prompt, and `` Ctrl+` `` steps out to the street.

| Key | On the street |
|---|---|
| `←` `→` or `A` `D` | run along the street; any two walking keys at once go diagonally |
| `E`, or `↑` / `W` at a place | use the place the runner stands at |
| a click on the street | run there; a click on a place runs to it and uses it, and any walking key takes the runner back |
| `` Ctrl+` `` | step into the shell, or back out to the street, from anywhere |
| `F1` | the card of keys |
| `Esc` | close what is open, or skip the walkthrough |

The switch at the left of the title bar, `WORLD` and `CONSOLE`, does what `` Ctrl+` `` does and always says which is in front. Stepping in, a frame grows from the console to the whole window in 280 ms, and stepping out it shrinks back; with motion turned off in Settings the step lands at once, without the frame.

Six places can be used, each opening a real part of the system. An `[E]` with a word over a place says the runner is in reach and what it is for.

| Place | `[E]` | What it opens |
|---|---|---|
| The console | `SHELL` | the shell, in the tab in front; `` Ctrl+` `` comes back out |
| The tall neon sign | `MACHINE` | the machine in numbers: uptime, memory in use, what the file store files hold, capsules, CPU and load, context switches, IPC, network traffic, whether the Nym mixnet and Tor are up, and the busiest capsules |
| The hotel door | `APPS` | the desktop apps, open or not; `Enter` opens one |
| The almanac on the box of the banner | `COMMANDS` | every command, by chapter (`←` `→`), with what it takes and does; `Enter` types the one picked at the prompt and steps into the shell |
| The market stall | `MARKET` | the signed catalogue of the market; picking a package takes `market install <id>` or `market info <id>` to the prompt |
| The jobs board | `JOBS` | the jobs of the jobs of every tab, as `jobs` lists them, each with its tab when there is more than one; `Enter` on a running one brings its tab in front and steps into the shell with `fg <id>` at the prompt |

Everything that lights or moves on the street has a cause in the machine, read from the kernel four times a second:

- Lit windows in the towers: the rate of context switches, on a log scale.
- Sparks that arc between lit windows, and the monitor of the console changing face: surges of IPC messages.
- The street lights: network traffic, one lamp each way, held ten seconds after the last of it.
- Steam from the vent of the console, and the speed of the lights of the signboard: how busy the processors are.
- The sign of the hotel: the apps open on the machine.
- The jobs board lights and the words across its screen: the jobs running in any of the tabs of the console, each command in turn.
- The beacon on the antenna of the console: green while the Nym mixnet holds a gateway, amber and blinking while it has none, red while its client is not running.

A machine at its usual pace gives a still street, but for the breath of the runner.

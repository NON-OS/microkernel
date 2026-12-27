# PS/2 bring-up

The order in which `capsule_driver_ps2_input` claims the i8042 and brings the
keyboard and the mouse up, and how a failed attempt is retried. How it finds
the controller is in [PS/2 keyboard and mouse](ps2.md).

## Bring-up

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  P[controller_answers] -->|no| A[EXIT_ABSENT]
  P -->|yes| C[claim, port grant, IRQ1, IRQ12]
  C --> K[enable_keyboard]
  K -->|failed| R[bounded retry]
  R --> C
  R -->|out of attempts| G[EXIT_GAVE_UP]
  K --> M[enable_mouse]
  M -->|failed| O[aux port off]
  M --> S[serve driver.ps2_kbd0]
  O --> S
```

`run` performs one attempt in this order
([`userland/capsule_driver_ps2_input/src/setup/sequence.rs:30-75`](../../../userland/capsule_driver_ps2_input/src/setup/sequence.rs#L30-L75 "run")):

1. Claim the keyboard record and take the grant for the i8042 ports. Bind IRQ1.
   If IRQ1 cannot be bound, the driver takes the port grant again and goes on
   without the line.
2. Claim the aux record and bind IRQ12 (`setup_aux`,
   `userland/capsule_driver_ps2_input/src/setup/setup_aux.rs`). If IRQ12
   cannot be bound, the claim is kept and the mouse goes on without the line,
   as the keyboard does without IRQ1.
3. Empty the output buffer, then bring the keyboard up: hold its port off, read
   the configuration byte, waited for up to 2.5 s as an embedded controller
   busy after a reset answers it late (`CONFIG_TIMEOUT_MS`,
   `userland/capsule_driver_ps2_input/src/init/wait.rs`), set the IRQ1 and
   translation bits, enable the port and send Enable Scanning (0xF4). Only a keyboard that does not acknowledge
   that is reset with 0xFF, then asked again. A keyboard that answers neither is
   tolerated, so one plugged in later still works (`enable_keyboard`,
   [`userland/capsule_driver_ps2_input/src/init/enable_keyboard/enable.rs:28-38`](../../../userland/capsule_driver_ps2_input/src/init/enable_keyboard/enable.rs#L28-L38 "enable_keyboard")).
4. If the aux record was claimed, bring the mouse up: enable the aux port, set the IRQ12
   bit, set defaults, try the wheel knock (sample rates 200, 100, 80, then read
   the id, 3 means a wheel), enable reporting (`enable_mouse`,
   [`userland/capsule_driver_ps2_input/src/init/enable_mouse/enable.rs:32-58`](../../../userland/capsule_driver_ps2_input/src/init/enable_mouse/enable.rs#L32-L58 "enable_mouse")).
   Without an aux record the mouse step is skipped. A port with no line is
   polled: the serve loop drains the controller on every pass whatever woke
   it, and sleeps 1 ms rather than 100 ms between passes while either port
   is polled (`Driver::polled`,
   `userland/capsule_driver_ps2_input/src/setup/driver.rs`). A keystroke that lands while
   the reply of the mouse is awaited is dropped and counted, as nothing serves the
   keyboard yet.
5. If the mouse step fails, turn the aux port back off and restore the keyboard,
   so a port with nothing behind it does not stream bytes for ever. The keyboard
   keeps working (`disable_aux`,
   [`userland/capsule_driver_ps2_input/src/setup/sequence.rs:61-69`](../../../userland/capsule_driver_ps2_input/src/setup/sequence.rs#L61-L69 "disable_aux")).
6. Open both lines and serve `driver.ps2_kbd0`. The first pass of the serve loop sets
   the lock LEDs, whatever firmware left lit.

If a claim, the port grant or the keyboard step fails, the attempt fails. After
a keyboard failure the driver gives back both claims, with the port grant and
both lines, and tries again; that is the bounded retry in the diagram
(`release`, [`userland/capsule_driver_ps2_input/src/setup/sequence.rs:48-54`](../../../userland/capsule_driver_ps2_input/src/setup/sequence.rs#L48-L54 "release")). It
tries 7 times, sleeping 100 ms after the first failure and doubling up to 3200
ms, about six seconds asleep in all (`BRINGUP_ATTEMPTS`,
[`userland/libc/src/bringup/schedule.rs:21-25`](../../../userland/libc/src/bringup/schedule.rs#L21-L25 "BRINGUP_ATTEMPTS")). Then it exits with status 6,
`EXIT_GAVE_UP` ([`userland/libc/src/bringup/policy.rs:34`](../../../userland/libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP")).

## See also

- [PS/2 keyboard and mouse](ps2.md)
- [PS/2 authority, limits and checks](ps2-authority.md)
- [PS/2 keys](ps2-input.md)
- [Hardware broker](../../kernel/hardware-broker.md)

# What MTP asks of the host

Besides the init and ready events ([input-mtp.md](input-mtp.md)), MTP may ask
the host to work a line, call a function, or note a change of power. The full
forms below are those of macOS 26.7.3 (25G342) on a MacBook Air M5. Nothing
here has run on an M5 under NONOS, and whether a normal start there sends any
of them is not known.

## No event ends the transport

An event that cannot be read, answered or queued is counted and dropped
([`route`](../../src/arch/aarch64/apple/dchid_pump_route.rs#L30 "route")). Before, an event longer than an
acknowledgement, or more of them than the queue held, took MTP down with the
keyboard.

At most [`ANSWERS`](../../src/arch/aarch64/apple/dchid_asks.rs#L33 "ANSWERS") answers wait to go out, four; the queue has room for
them and for the enable of every interface ([`QUEUE`](../../src/arch/aarch64/apple/dchid_start_types.rs#L21 "QUEUE")). A flood that
is never answered holds the enable of a new interface back by five commands
of a second each.

## The events

| First byte | Form | Answer |
|---|---|---|
| 0xa0, work a line | interface, resource le16 at 2, action le32 at 4, reason, time: 20 bytes; actions 6 to 9 add a le32 length and the data | 0xa1, a result le32, the first 20 bytes back |
| 0xa0, as Linux reads it | 5 bytes: interface, resource at 2, action at 4 | the same, with the 5 bytes back |
| 0xb5, call a function | interface at 2, name at 4, 12 bytes to give back, le32 length at 24, the data | 0xb6, 1, interface, 0, bytes 4 to 23 back, a result le32, 40 bytes |
| 0x43, 0xa2, 0xa3 | power, and two not known | none |

A line in the full form is answered only where macOS answers it: for an
interface and a resource that are known, and actions 3, 4, 5, 7 and 9
([`line`](../../src/arch/aarch64/apple/dchid_asks.rs#L78 "line")). In the form of Linux it is always answered, as Linux does
(AsahiLinux/linux at 201be96, `dchid_handle_gpio`). Any other length is
dropped.

Action 3 pulses the line, when the interface asked for that line and the
kernel can pulse it. It cannot yet: [`gpio_pulse`](../../src/arch/aarch64/apple/dchid_start.rs#L46 "gpio_pulse") stays unset, so every
answer is the refusal 0xe000f00d ([`GPIO_REFUSED`](../../src/arch/aarch64/apple/dchid_start_types.rs#L35 "GPIO_REFUSED")), as an
acknowledgement says only what was done. A call gets the same result: no
function of the host is run by a name MTP sends. That 0xb6 goes out as a
feature report set, as 0xa1 does in Linux, is inferred.

## What the console says

One line for an event, when the count of its kind is a power of two
([`Heard::event`](../../src/arch/aarch64/apple/dchid_heard.rs#L56 "event")). Those taken and those dropped are
counted apart, so at most 32 lines of each however many come:

```
[MTP] event kind=0x00000000000000B5 iface=1 name=fn-name count=1
```

`dropped` stands for `count` when the event was dropped. The line holds
the kind, the interface, a printable name and the status of a ready that says
something went wrong, and nothing of a report of a device. An init is said
only when dropped, a ready only when dropped or with such a status.

## What is shown

On the host, against a model of MTP:

| Property | Shown by |
|---|---|
| A line is refused for the actions macOS answers and no other | [`dchid_asks_tests.rs:45`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L45 "a_line_is_refused_for_the_actions_macos_answers_and_no_other") |
| A line of any other length is dropped, and the keyboard types on | [`dchid_asks_tests.rs:64`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L64 "a_line_of_any_other_length_is_dropped") |
| The action and the resource count whole | [`dchid_asks_tests.rs:84`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L84 "a_pulse_is_the_whole_action_on_the_whole_resource") |
| A call is answered as failed, in its exact length | [`dchid_asks_tests.rs:96`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L96 "a_call_is_answered_as_failed_and_only_in_its_exact_length") |
| A flood leaves the next interface its enable | [`dchid_asks_tests.rs:117`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L117 "a_flood_waits_in_four_places_and_the_next_interface_is_enabled"), [`dchid_asks_tests.rs:135`](../../userland/apple_proofs/src/dchid_asks_tests.rs#L135 "a_flood_never_answered_keeps_an_enable_back_by_five_commands") |
| A kind is said a bounded number of times | [`dchid_heard_tests.rs:28`](../../userland/apple_proofs/src/dchid_heard_tests.rs#L28 "a_kind_is_said_at_each_power_of_two_and_a_name_only_when_printable") |
| No sequence of events takes a keyboard down | the fuzz target [`dchid_asks`](../../userland/apple_proofs/fuzz/fuzz_targets/dchid_asks.rs) |

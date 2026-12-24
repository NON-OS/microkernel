# 10. Userland and desktop

The desktop is a set of capsules in ring 3, and none of them can see
another window, read another keystroke or draw over a system prompt. The
compositor is the only capsule that may drive a display; a window reaches
the screen only as a surface its owner shared with it. Keys go to the
focused window alone, focus moves only by a press or a grant of the shell,
and prompts the shell draws sit in a trusted band no window can cover.

## 10.1 From a key to a window

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    d["input driver capsule<br/>MkInputEventPost"]:::ring3
    k["kernel input ring<br/>every keystroke"]:::ring0
    r["input_router<br/>sole drainer"]:::trusted
    w["capsule_wm<br/>decides focus"]:::trusted
    f["focused window"]:::ring3
    s["desktop_shell<br/>trusted band, reserved chords"]:::trusted
    a["app surface<br/>MkSurfaceRegister, shared"]:::ring3
    c["compositor<br/>only display caller"]:::trusted
    x["another capsule<br/>its surface or keys"]:::refused
    d --> k
    k -->|"MkInputEventDrain"| r
    w -->|"focus"| r
    r -->|"key press"| f
    r -->|"lock, band held, Ctrl+Alt+Del"| s
    a -->|"MkSurfaceAttach, owner or named receiver"| c
    s -->|"z at or above 0x40000000"| c
    x -.->|"refused"| c
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## 10.2 Surfaces and the screen

Only the compositor may call a display driver
([`src/services/registry/held_table.rs:79`](../src/services/registry/held_table.rs#L79 "DISPLAY_CALLERS")).
Registering, sharing and releasing a surface need `GraphicsSurfaceCreate`;
attaching one needs `GraphicsSurfaceMap`
([`mk_surface.rs:22`](../src/syscall/contract/cap_table/mk_surface.rs#L22 "check")).
The kernel attaches a surface only for its owner or a receiver the owner
named, at most four, and a refusal looks the same whether or not the
handle exists
([`rights_attach.rs:33`](../src/kernel_core/surface_registry/share/rights_attach.rs#L33 "attach")).
The compositor shows a surface only as the window of the client that
answers for it
([`content_rule.rs:32`](../userland/compositor/src/state/content_rule.rs#L32 "may_show")),
and holds at most 16 layers per owner
([`layer.rs:28`](../userland/compositor/src/state/scene/layer.rs#L28 "MAX_LAYERS_PER_OWNER")).

A layer at z `0x40000000` or above is the trusted band, and only the desktop
shell may submit one
([`trusted_rule.rs:47`](../userland/compositor/src/state/trusted_rule.rs#L47 "may_submit")).
A screenshot leaves the band out, and a mark in the frame band is white only
while the band is held, so a lookalike drawn by a window shows no mark.

## 10.3 Keys, focus and the clipboard

Only `input_router` drains the raw input ring, which carries every
keystroke ([`mk_surface.rs:43`](../src/syscall/contract/cap_table/mk_surface.rs#L43 "MkInputEventPost")).
A press goes to the focused window, or to the shell when none is focused,
and its release to whoever had the press
([`keyboard.rs:24`](../userland/capsule_input_router/src/route/keyboard.rs#L24 "route_keyboard")).
Focus moves without a press only to the shell, a process the shell granted,
or a child of the holder within 5 s of its spawn
([`grant.rs:50`](../userland/capsule_wm/src/focus/grant.rs#L50 "may_take")).
Reserved chords go to the shell, and while the trusted band is held every
event goes to its holder ([`preempt.rs:44`](../userland/capsule_input_router/src/route/preempt.rs#L44 "preempt"));
while the session is locked every event goes to the shell
([`session_lock.rs:132`](../userland/capsule_input_router/src/route/session_lock.rs#L132 "route_locked")).
Only the owner of the focused window or the shell may copy, paste or clear
the clipboard; anyone else gets `E_ACCES`
([`at_hand.rs:22`](../userland/capsule_clipboard/src/server/handlers/at_hand.rs#L22 "at_hand")).

## 10.4 What the shell and the Terminal may start

The desktop shell holds `SpawnWindow`, the bit that `MkSpawnInstance` needs,
and no driver, crypto or display-query bit
([`Capsule.mk:27`](../userland/capsule_desktop_shell/Capsule.mk#L27 "CAPSULE_REQUIRED_CAPS")). A Terminal runs tools by name
with `MkToolRun`, which refuses a local build or a rooted caller
([`tool_run.rs:48`](../src/syscall/microkernel/tool_run.rs#L48 "sys_tool_run")),
and a tool whose caps exceed those of the caller is refused with
`[CAP-DENY]` ([`bound.rs:25`](../src/userspace/tool_capsules/bound.rs#L25 "check")).
A release Terminal holds neither `LocalSign` nor `ProcessSpawn`; a
development image offers both
([`Capsule.mk:33`](../userland/capsule_terminal/Capsule.mk#L33 "CAPSULE_DEV_OPTIONAL_CAPS")).

## 10.5 Limits

- No capsule holds `ScreenCapture` until a signed policy names one, so no
  screenshot can be taken
  ([`screenshot_rule.rs:23`](../userland/compositor/src/display/screenshot_rule.rs#L23 "SCREEN_CAPTURE")).
  Camera and microphone indicators have no holder yet either.
- Hiding the screen with the chord is not a lock: there are no accounts
  yet, so anyone at the keyboard can show it again.
- Five named capsules, the boot splash, setup, the input probe, the shell
  and the installer, may grab input while they hold focus, and with no
  window manager running the name alone decides.
- The input router has no input method, macros or global hotkeys.
- More: [desktop shell](../userland/capsule_desktop_shell/README.md),
  [compositor](../userland/compositor/README.md), [records](desktop/records.md).

## 10.6 Check it yourself

```
grep -n "TRUSTED_Z\|TRUSTED_SOURCES" userland/compositor/src/state/trusted_rule.rs
grep -n "GRABBERS" -A3 userland/capsule_input_router/src/route/grab_rule.rs
git ls-files '*/Capsule.mk' | wc -l    # every capsule in the tree
```

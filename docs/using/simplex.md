# SimpleX Chat

SimpleX Chat is a messenger with no user identifiers: no phone number, no account name and no ID
a server can tie your contacts together by. On NØNOS it comes in two parts:

- **The SimpleX window**, a native app with no network of its own
  (`userland/capsule_simplex_ui`). It is in the desktop image
  (`Cargo.toml:1232`).
- **SimpleX Chat core**, the `simplex-chat` program of SimpleX itself, in a Linux box with no
  window. The window starts it as the listing `linux.kali.nonos-simplex-core`
  ([`userland/capsule_simplex_ui/src/serve/launch.rs:23`](../../userland/capsule_simplex_ui/src/serve/launch.rs#L23 "listing")); its listing calls it the engine of the
  SimpleX window, not for direct use ([`nonos-data/market/catalogue/linux.kali.nonos-simplex-core.json:8-14`](../../nonos-data/market/catalogue/linux.kali.nonos-simplex-core.json#L8-L14 "listing_id")).

## Who asks before a yes

- **Setup decides whether the core may run.** It is software installed here: on the setup screen
  of installed software, `Only NØNOS software` is the default and `Also software installed here`
  lets it run ([`userland/capsule_setup_wizard/src/render/screens/local_software.rs:25-40`](../../userland/capsule_setup_wizard/src/render/screens/local_software.rs#L25-L40 "MODES")). With
  the default, nothing is installed or started ([`src/userspace/init/linux_jobs/served.rs:41-53`](../../src/userspace/init/linux_jobs/served.rs#L41-L53 "request"))
  and the window says what to choose. On a computer that keeps its answers, Settings, Security,
  `Ask about installed software at the next start` asks that one question again
  ([`userland/capsule_settings/src/settings/schema/blocks/security.rs:54`](../../userland/capsule_settings/src/settings/schema/blocks/security.rs#L54 "installed")).
- **The core installs itself on first open, with no further question.** When the window starts
  the core and it is not installed in this session, the system installs that one listing in
  its box, then runs it; nothing else is installed and nothing outlives the boot
  ([`src/userspace/init/linux_jobs/queue.rs:72-89`](../../src/userspace/init/linux_jobs/queue.rs#L72-L89 "request_served_run")).
- **A contact request is taken only with its asker named on screen.** The first Ctrl+A or
  `/accept` shows who asks; the next takes the request
  ([`userland/capsule_simplex_ui/src/model/asking.rs:17-41`](../../userland/capsule_simplex_ui/src/model/asking.rs#L17-L41 "WHOLE")).
- **Deleting and forgetting ask first.** Deleting a message or a contact asks, with Esc keeping
  it ([`userland/capsule_simplex_ui/src/model/delete.rs:91-99`](../../userland/capsule_simplex_ui/src/model/delete.rs#L91-L99 "notice")), and so does `/forget`
  ([`userland/capsule_simplex_ui/src/model/keep.rs:38-39`](../../userland/capsule_simplex_ui/src/model/keep.rs#L38-L39 "FORGET_ASK")).

## The first screens

1. While the core installs: `SimpleX is being set up`, a few minutes, up to about fifteen on a
   slow machine; the window goes on by itself
   ([`userland/capsule_simplex_ui/src/model/says.rs:64-68`](../../userland/capsule_simplex_ui/src/model/says.rs#L64-L68 "SETTING_UP")).
2. Its first start: `Starting SimpleX`, while it makes its databases, up to ten minutes on a slow
   machine ([`userland/capsule_simplex_ui/src/model/says.rs:81-85`](../../userland/capsule_simplex_ui/src/model/says.rs#L81-L85 "STARTING")). If it stops, `Try again
   (Ctrl+R)` starts it again ([`userland/capsule_simplex_ui/src/model/says.rs:62`](../../userland/capsule_simplex_ui/src/model/says.rs#L62 "TRY_AGAIN")).
3. Your name: `Your name in SimpleX`; your contacts see it, and Enter starts SimpleX with it
   ([`userland/capsule_simplex_ui/src/ui/paint_name.rs:32`](../../userland/capsule_simplex_ui/src/ui/paint_name.rs#L32 "ABOUT"), `:56`). Letters, digits and single
   spaces, at most 50 characters ([`userland/capsule_simplex_ui/src/model/start_name.rs:38-59`](../../userland/capsule_simplex_ui/src/model/start_name.rs#L38-L59 "CORE_CHARS")).
   The same card says the session is live and that `/keep` keeps it
   ([`userland/capsule_simplex_ui/src/model/says.rs:154-155`](../../userland/capsule_simplex_ui/src/model/says.rs#L154-L155 "HOME_LIVE")).
4. With no chat open, three ways to begin stand where the message field would be:
   **Invite someone with a one-time link** (Ctrl+N), **Show your address, for anyone to
   connect** (Ctrl+D) and **Paste a link someone gave you** (Ctrl+L)
   ([`userland/capsule_simplex_ui/src/model/begin.rs:34-38`](../../userland/capsule_simplex_ui/src/model/begin.rs#L34-L38 "WAYS")). Press a row or its key. A line
   starting with `/` is still taken as a command
   ([`userland/capsule_simplex_ui/src/model/begin.rs:46-48`](../../userland/capsule_simplex_ui/src/model/begin.rs#L46-L48 "begins")).

## With a phone on the other side

The phone side follows the guide of SimpleX
([making connections](https://simplex.chat/docs/guide/making-connections.html)). Not yet walked
with a phone.

- **You invite.** Ctrl+N shows `One-time invitation`: one person connects with it, once
  ([`userland/capsule_simplex_ui/src/ui/paint_panel.rs:46-56`](../../userland/capsule_simplex_ui/src/ui/paint_panel.rs#L46-L56 "words")). The code is drawn dark on white,
  each module at least three pixels ([`userland/capsule_simplex_ui/src/ui/paint_panel.rs:36-44`](../../userland/capsule_simplex_ui/src/ui/paint_panel.rs#L36-L44 "DARK")),
  with the link under it; Ctrl+C copies the link. On the phone, scan it from the new chat
  button. Once they connect, the link closes and their chat opens for the first message
  ([`userland/capsule_simplex_ui/src/model/connect.rs:85-100`](../../userland/capsule_simplex_ui/src/model/connect.rs#L85-L100 "open_joined")).
- **They invite.** Ctrl+L, paste with Ctrl+V, Enter. A link must start with `https://` or
  `simplex:/`, in any case, so the short links of recent phone apps are taken too
  ([`userland/capsule_simplex_ui/src/model/connect.rs:33-44`](../../userland/capsule_simplex_ui/src/model/connect.rs#L33-L44 "SCHEMES")). `/connect <link>` does the same
  ([`userland/capsule_simplex_ui/src/model/compose.rs:51-57`](../../userland/capsule_simplex_ui/src/model/compose.rs#L51-L57 "argument")).
- **Waiting.** After a link: `connecting over Tor, which can take a few minutes; the chat appears
  once their app is online, and for an address once they accept`
  ([`userland/capsule_simplex_ui/src/model/says.rs:164-165`](../../userland/capsule_simplex_ui/src/model/says.rs#L164-L165 "CONNECTING")).
- **Delivery.** Under a sent message: `sending`, `sent`, `not sent yet, trying again`,
  `delivered` or `not sent` ([`userland/capsule_simplex_ui/src/proto/status.rs:57-66`](../../userland/capsule_simplex_ui/src/proto/status.rs#L57-L66 "label")). A phone
  can turn delivery receipts off, so `delivered` may never come.
- **Files.** `/attach` sends a file you pick in Files, `/file <name>` one in the files folder of
  the core; `/saveas` saves the newest received file where you pick, `/save` keeps it in that
  folder ([`userland/capsule_simplex_ui/src/model/compose.rs:66-83`](../../userland/capsule_simplex_ui/src/model/compose.rs#L66-L83 "argument")).
- **Disappearing messages.** Ctrl+T steps the open chat through off, 5 minutes, 1 hour, 1 day
  and 1 week, set with the contact
  ([`userland/capsule_simplex_ui/src/model/delete.rs:130-143`](../../userland/capsule_simplex_ui/src/model/delete.rs#L130-L143 "step_timer")).
- **Calls.** The window takes none; a call from the phone shows as `they tried to call: calls do
  not work in this window, so write instead`
  ([`userland/capsule_simplex_ui/src/model/says.rs:170`](../../userland/capsule_simplex_ui/src/model/says.rs#L170 "NO_CALLS")).

## On half the screen

SimpleX lays out down to 600 by 440, under half of a 1366 by 768 screen, so it opens on the free
half beside the Terminal ([`userland/capsule_simplex_ui/src/ui/manifest.rs:22-25`](../../userland/capsule_simplex_ui/src/ui/manifest.rs#L22-L25 "LEAST")). The Terminal
takes the right half and the next window the left
([`userland/capsule_wm/src/server/handlers/window_open/open_rule.rs:17-22`](../../userland/capsule_wm/src/server/handlers/window_open/open_rule.rs#L17-L22 "Where")), 16 pixels apart
([`userland/capsule_wm/src/server/handlers/window_open/halves.rs:32`](../../userland/capsule_wm/src/server/handlers/window_open/halves.rs#L32 "GAP")). At half width the list of
chats takes at most two fifths ([`userland/capsule_simplex_ui/src/ui/metrics.rs:56-59`](../../userland/capsule_simplex_ui/src/ui/metrics.rs#L56-L59 "FULL_HD_QUARTERS")) and a
way to begin wraps to two lines. The half is tested at 1366 by 768, 1920 by 1080 and 3840 by
2160 ([`userland/simplex_screen_proofs/tests/screens/simplex.rs:45`](../../userland/simplex_screen_proofs/tests/screens/simplex.rs#L45 "HALVES")), and at the largest text
and in high contrast ([`userland/simplex_screen_proofs/tests/large_contrast/main.rs:94-140`](../../userland/simplex_screen_proofs/tests/large_contrast/main.rs#L94-L140 "the_first_screens_read_whole_at_the_largest_text_in_high_contrast")).

## A live session or a kept home

- **Live, the default.** The profile, contacts and messages last until the computer powers off,
  and their keys with them.
- **Kept.** `/keep` keeps them on an installed system; a boot that keeps nothing says it cannot
  ([`userland/capsule_simplex_ui/src/model/says.rs:159-160`](../../userland/capsule_simplex_ui/src/model/says.rs#L159-L160 "NOT_KEPT")). The header says `live`, `saving`,
  `saved`, `not saved yet` or `saved, nearly out of room`
  ([`userland/capsule_simplex_ui/src/model/keep.rs:38-46`](../../userland/capsule_simplex_ui/src/model/keep.rs#L38-L46 "keep_word")), and `/room` asks how much room is
  left ([`userland/capsule_simplex_ui/src/model/keep.rs:168-181`](../../userland/capsule_simplex_ui/src/model/keep.rs#L168-L181 "ask_room")).
- **The size limit.** A kept home holds 16 MiB and 128 names
  ([`userland/capsule_linux/src/linux/file/system/declared/home.rs:35-37`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L35-L37 "HOME")); only the Monero and
  Telegram homes are allowed 64 MiB
  ([`userland/capsule_linux/src/linux/app/home_listings.rs:76-81`](../../userland/capsule_linux/src/linux/app/home_listings.rs#L76-L81 "LARGER")). Save large files with
  `/saveas`.

## How it reaches SimpleX servers

The box has one network, outbound streams over Tor or Nym, never directly, as
[Privacy apps](privacy-apps.md#what-every-networked-app-here-shares) says for every networked
app. The first command of the window to the core is `/network socks=on host-mode=public
timeout=15` ([`userland/capsule_simplex_ui/src/proto/cmd.rs:41`](../../userland/capsule_simplex_ui/src/proto/cmd.rs#L41 "NETWORK")): each relay is reached through
the SOCKS endpoint of the box at `127.0.0.1:9050` by its public name, which both networks reach,
not its `.onion` host ([`userland/capsule_simplex_ui/src/proto/cmd.rs:33-35`](../../userland/capsule_simplex_ui/src/proto/cmd.rs#L33-L35 "carries")). The window talks
to the core over a WebSocket on the loopback of the box
([`userland/capsule_simplex_ui/src/link/ws_hello.rs:31`](../../userland/capsule_simplex_ui/src/link/ws_hello.rs#L31 "nConnection")).

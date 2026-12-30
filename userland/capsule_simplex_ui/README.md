# capsule_simplex_ui

## Role

simplex.ui, the native SimpleX chat window, a no_std capsule on
`nonos_app_skeleton` and the toolkit ([`userland/capsule_simplex_ui/src/main.rs:32-35`](src/main.rs#L32-L35 "_start")). It holds no network and
no key. It speaks the official simplex-chat core chat API, JSON text frames
over the WebSocket the CLI serves when started with `-p PORT`, and the core
runs in its own box with its own database (simplex.core).

## Endpoint and capabilities

| Item | Value |
|---|---|
| Handle | `app.simplex` ([`userland/capsule_simplex_ui/Capsule.mk:11`](Capsule.mk#L11 "CAPSULE_HANDLE")) |
| Endpoints | `service:5014:app.simplex`, `reply:5015:endpoint.app.simplex.reply` ([`userland/capsule_simplex_ui/Capsule.mk:17-18`](Capsule.mk#L17-L18 "CAPSULE_SERVICE_ENDPOINT")) |
| Capabilities | `0x1819`: CoreExec, IPC, Memory, GraphicsDisplayQuery, GraphicsSurfaceCreate ([`userland/capsule_simplex_ui/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_REQUIRED_CAPS")) |
| Optional | `0x100` Debug, only in a `capsule-serial-debug` build ([`userland/capsule_simplex_ui/Capsule.mk:22`](Capsule.mk#L22 "CAPSULE_OPTIONAL_CAPS")) |
| Window | "SimpleX", 980 by 660 pixels ([`userland/capsule_simplex_ui/src/ui/manifest.rs:19-22`](src/ui/manifest.rs#L19-L22 "TITLE")) |

It serves no requests of its own; it is a client of the serve channel below.

## Layout

- `src/proto/`: the API. Commands (`/_get chats 1 pcc=on`,
  `/_get chat @<id> count=50`, `/_send @<id> json [...]`, `/_read chat`,
  `/_connect`, `/_address`, `/_show_address`, `/_accept`)
  ([`userland/capsule_simplex_ui/src/proto/cmd.rs:66-88`](src/proto/cmd.rs#L66-L88 "text")), the frame `{"corrId","cmd"}`
  ([`userland/capsule_simplex_ui/src/proto/frame.rs:25-30`](src/proto/frame.rs#L25-L30 "frame")), and the readers for the `resp` envelope: chats, one
  chat, new items, status updates, contact requests, connections, links and
  errors ([`userland/capsule_simplex_ui/src/proto/resp.rs:26-51`](src/proto/resp.rs#L26-L51 "Resp")). A small JSON reader, nesting at most 32 deep
  ([`userland/capsule_simplex_ui/src/proto/json/parse.rs:24`](src/proto/json/parse.rs#L24 "MAX_DEPTH")), since no JSON crate in the tree builds for capsules.
- `src/model/`: chats, the open chat, the compose, name and search lines,
  focus, connection state and the outbox of commands. Pure.
- `src/link/`: the `Transport` trait ([`userland/capsule_simplex_ui/src/link/mod.rs:46-61`](src/link/mod.rs#L46-L61 "Transport")); `CoreChannel`, the
  WebSocket chat API over a `Pipe`; and `Transcript`, a recorded session in
  the v6 shapes the host proofs replay. All pure.
- `src/serve/`: the pipe of the window and the start of the core.
- `src/ui/`: the window. Chat list on the left (name, last message, time,
  unread count), the chat on the right (bubbles, the user on the right, time
  and delivery status), the compose line at the bottom. Colours from the live
  theme; boxes grow with the text scale of the toolkit.

## Channel to the core

`ServePipe` looks up `linux.serve.app.simplex` and opens one SERVE_ONE
connection in the `nonos_serve_wire` frames; each call waits 2000 ms and is
tried twice, a full write is retried up to 200 times, and dropping the pipe
closes the connection ([`userland/capsule_simplex_ui/src/serve/pipe.rs:27-75`](src/serve/pipe.rs#L27-L75 "ServePipe"), [`userland/capsule_simplex_ui/src/serve/call.rs:29-54`](src/serve/call.rs#L29-L54 "CALL_WAIT_MS")). Over it
`CoreChannel` sends an HTTP/1.1 upgrade to `127.0.0.1`, needs a `101` answer
within 4096 bytes of header ([`userland/capsule_simplex_ui/src/link/ws_hello.rs:29-56`](src/link/ws_hello.rs#L29-L56 "answer")), then writes masked text frames,
reads text, answers pings and goes down on close
([`userland/capsule_simplex_ui/src/link/ws_frame.rs:28-54`](src/link/ws_frame.rs#L28-L54 "frame"), [`userland/capsule_simplex_ui/src/link/core_pump.rs:26-56`](src/link/core_pump.rs#L26-L56 "pump")).

The outbox starts with `/network`, the chat list and the address
([`userland/capsule_simplex_ui/src/model/state.rs:63`](src/model/state.rs#L63 "ShowAddress")). The first command is `/network socks=on host-mode=public
timeout=15`: the core reaches its relays through the SOCKS endpoint at
127.0.0.1:9050 by their public names, a preset relay on port 443, never a
`.onion` host, which no Tor exit can reach
([`userland/capsule_simplex_ui/src/proto/cmd.rs:30-40`](src/proto/cmd.rs#L30-L40 "NETWORK")). After a lost channel the network command and the chat
list are queued again ([`userland/capsule_simplex_ui/src/model/lost.rs:55-57`](src/model/lost.rs#L55-L57 "Network")).

## Starting the core

`open` starts the core with MkAppLaunch of `linux.kali.nonos-simplex-core`
([`userland/capsule_simplex_ui/src/serve/launch.rs:24-31`](src/serve/launch.rs#L24-L31 "CORE")) and looks for the endpoint every 250 ms
([`userland/capsule_simplex_ui/src/serve/lazy.rs:51-69`](src/serve/lazy.rs#L51-L69 "tick")). After 20 000 ms with no answer it asks for the core again:
a busy answer is its run still going, a first start migrating its databases
on a slow machine, and is waited for up to 600 000 ms; an answer of 0 is a
core that had ended ([`userland/capsule_simplex_ui/src/model/start_phase.rs:21-33`](src/model/start_phase.rs#L21-L33 "LOOK_MS"), [`userland/capsule_simplex_ui/src/model/start_probe.rs:29-46`](src/model/start_probe.rs#L29-L46 "ran_out")). A core with no
profile yet exits before it listens, so then the window asks the person for
the name contacts see, and starts the core again with
`--user-display-name=<name>`, the name at most 76 bytes with no control
characters ([`userland/capsule_simplex_ui/src/model/start_name.rs:25-36`](src/model/start_name.rs#L25-L36 "NAME_MAX")); a named core that ends is started at most 3
times ([`userland/capsule_simplex_ui/src/model/start.rs:80-95`](src/model/start.rs#L80-L95 "launched")). A channel the core closes more than 3 times in a row
stops the window with `the chat program of SimpleX keeps stopping: press Try
again, and if it goes on, restart the computer and open SimpleX once more`
([`userland/capsule_simplex_ui/src/model/start_lost.rs:26-46`](src/model/start_lost.rs#L26-L46 "MAX_LOSSES")). Until it answers the window is offline and says so; it
never shows a recorded session ([`userland/capsule_simplex_ui/src/link/mod.rs:29-30`](src/link/mod.rs#L29-L30 "recorded")).

## Keys

Up and Down move through the chats, Tab moves between the list and the
compose line, Ctrl+K searches the chats by name, Enter sends, Esc goes back
to the list, Ctrl+V pastes, Ctrl+C copies the link shown, else the address
of the user, else the newest message (`src/model/key.rs`, `src/model/copy.rs`).
Typing in the list starts a message. Ctrl+N asks for a one-time invitation
and Ctrl+D shows the address, made first when there is none; either opens
as a QR code above its whole link (`src/model/panel.rs`,
`src/ui/paint_panel.rs`), closed with Esc. Ctrl+L opens a field for a link
someone sent, handed to the core once it reads as a SimpleX link
(`src/model/connect.rs`). Page Up, Page Down and the wheel read back through
the open chat, older pages fetched as the view nears the oldest item kept
(`src/model/history.rs`). With the compose line empty, Up and Down pick a
message and Delete asks before it deletes it, for everyone when the person
sent it; Delete in the list deletes the contact and its chat. Ctrl+T sets
the contact's disappearing time (`src/model/delete.rs`). Ctrl+A accepts the oldest contact request. Ctrl+R,
or a click on its button, starts a stopped core again, which is also tried
again by itself after a wait that grows with each try
(`src/model/start_again.rs`). The keys are named under the chat list. The
compose line still takes `/invite`, `/address`, `/connect <link>` and
`/accept` (`src/model/command.rs`), and `/server smp://<key>@<host>`, which
the core tests before it becomes the person's own server
(`src/model/servers.rs`). A message in a chat that is not open raises one
desktop notice of fixed words, never its text or a name
(`src/model/notify.rs`). `/file <name>` sends a file in the core's files
folder and `/save` takes the newest one offered there, by the names the box
takes (`src/model/files.rs`, `src/model/box_file.rs`). A file whose file
server cannot be reached says so while the core keeps trying, and one the
file server no longer has says it expired or was taken back, in fixed words
(`src/proto/file.rs`); a picture's preview
is drawn in its message, decoded only within limits on its size, width,
height and pixels, and a picture it cannot read is said in words
(`src/proto/picture.rs`). `/group <name>`
makes a group; in a group `/add <contact>` invites, `/join` takes an
invitation, `/leave` leaves and `/members` lists who is in it, and a group
the person left, was removed from or that ended takes no message
(`src/model/groups.rs`). `/keep` keeps the chats on this computer and the
header says whether they are saved; `/forget` asks first and only Enter
forgets them; `/room` says how much room the files folder has
(`src/model/keep.rs`). `/attach` says the files folder's room, then the person
picks a file in Files, which hands over that one file; it goes into the
box a chunk at a time with its progress in the header and is then sent.
`/saveas` saves the newest received file where the person picks in Files,
and the box's copy is dropped after. `/cancel` or Esc stops either, and a
file half put in the box is dropped (`src/model/transfer.rs`). The window
holds no file right of its own.

Before the core answers, the right pane says whether it is installing,
starting or stopped and why (`src/model/screen.rs`); a relay the core cannot
reach is said as no route, above the chats (`src/model/route.rs`). Every
name, message, link and error from the core is held to a length and loses
control characters and the marks that reorder text (`src/proto/clean.rs`).

## State and privacy

Everything is in memory and goes with the window. The chats, keys and
database are those of the core, in the home of the core.

## Build and test

- `cargo check` or `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem` here.
- `userland/simplex_ui_proofs` mounts `src/link/`, `src/model/` and
  `src/proto/` by `#[path]` ([`userland/simplex_ui_proofs/src/lib.rs:24-28`](../simplex_ui_proofs/src/lib.rs#L24-L28 "path")) and holds the JSON reader, the
  commands, the replies, the model, the keys, the compose commands and the
  transcript loop on the host.

## Wiring

`Capsule.mk` declares `simplex-ui`; `mk/20-build.mk` includes it
([`mk/20-build.mk:769`](../../mk/20-build.mk#L769 "capsule_simplex_ui")), `microkernel-desktop-offline` turns on `nonos-capsule-simplex-ui`
([`Cargo.toml:283`](../../Cargo.toml#L283 "nonos-capsule-simplex-ui")), and the kernel mirror in `src/userspace/capsule_simplex_ui` starts one
window when a person opens SimpleX, never at boot
([`src/userspace/capsule_simplex_ui/instance.rs:17-22`](../../src/userspace/capsule_simplex_ui/instance.rs#L17-L22 "never at boot")). The publisher keys, the signed certificate,
manifest and trailer and their key manifest entries are in `nonos-data/trust/`
([`nonos-data/trust/MANIFEST.sha256:400-402`](../../nonos-data/trust/MANIFEST.sha256#L400-L402 "simplex_ui")).

## Not done yet

- Run against SERVE_ONE and the core on a boot: not yet.
- Disappearing messages are set per contact, not per group.

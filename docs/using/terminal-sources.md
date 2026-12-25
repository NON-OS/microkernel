# Terminal: where this comes from

Where each fact on the pages of [Terminal](terminal.md) comes from in the code.

## Where this comes from

The source behind the facts of the Terminal pages, at the commit in the footer.

- What it is
  - One capsule, no separate shell process: `capsule_terminal` in [`userland/capsule_terminal/README.md:5-11`](../../userland/capsule_terminal/README.md#L5-L11 "capsule_terminal").
  - The four routes `type` names: `describe` in [`userland/capsule_terminal/src/command/builtin/which.rs:46-55`](../../userland/capsule_terminal/src/command/builtin/which.rs#L46-L55 "describe").
  - History keeps only `qwen` and the tier: `recorded` in [`userland/capsule_terminal/src/command/builtin/qwen/ask.rs:41`](../../userland/capsule_terminal/src/command/builtin/qwen/ask.rs#L41 "recorded").
  - The eight installed tools: `TOOLS` in [`userland/capsule_terminal/src/command/builtin/tool.rs:31-40`](../../userland/capsule_terminal/src/command/builtin/tool.rs#L31-L40 "TOOLS").
  - The three store tools: `STORE_TOOLS` in [`userland/capsule_terminal/src/jobs/classify_tool.rs:31`](../../userland/capsule_terminal/src/jobs/classify_tool.rs#L31 "STORE_TOOLS").
- The street
  - The places, the words of the street and what drives each light: `userland/nonos_scene/README.md`; the words over each place: `what` in [`userland/nonos_scene/src/spot.rs:53-62`](../../userland/nonos_scene/src/spot.rs#L53-L62 "what").
  - The keys: `World::key` in `userland/capsule_terminal/src/world/keys.rs` and `World::act` in `userland/capsule_terminal/src/world/act.rs`; the words of the walkthrough in `userland/capsule_terminal/src/world/guide_text.rs`.
  - The lines of the signboard: `userland/capsule_terminal/src/world/panel/text.rs`, the networks and the store in `panel/nets.rs` and `panel/nets_ask.rs`.
  - The beacon of the antenna: `userland/nonos_scene/src/beacon.rs`, asked of net.nym in `userland/capsule_terminal/src/world/work/net.rs`.
- The prompt
  - The branch and the job count, and which fit: `branch`, `heads` and `fit` in `userland/capsule_terminal/src/term/prompt_bits.rs`; read after each line by `probe` in `userland/capsule_terminal/src/term/git_probe.rs`.
- Tabs and windows
  - The drop-down: `key` and `rect` in `userland/capsule_terminal/src/term/drop.rs`; the window placed by `RectAsk::step` in `userland/app_skeleton/src/runner/rect_ask.rs`.
  - The split: `halves`, `sides`, `retarget` and `after_close` in `userland/capsule_terminal/src/term/split.rs`.
  - The size and place it opens at: `manifest` in `userland/capsule_terminal/src/term/manifest.rs`.
  - The prompt under the last output: `follow` in `userland/capsule_terminal/src/layout/follow.rs`.
  - Twenty tabs at most: `MAX_TABS` in [`userland/capsule_terminal/src/term/terminal/tabs.rs:27`](../../userland/capsule_terminal/src/term/terminal/tabs.rs#L27 "MAX_TABS").
  - SIGTERM to the programs of a closed tab: `hang_up` in [`userland/capsule_terminal/src/jobs/hang_up.rs:32-42`](../../userland/capsule_terminal/src/jobs/hang_up.rs#L32-L42 "hang_up").
  - What the palette lists: `build` in [`userland/capsule_terminal/src/palette/index.rs:33-39`](../../userland/capsule_terminal/src/palette/index.rs#L33-L39 "build").
  - Font scale 1 to 6: `MAX_FONT_SCALE` in [`userland/capsule_terminal/src/term/dimensions.rs:32`](../../userland/capsule_terminal/src/term/dimensions.rs#L32 "MAX_FONT_SCALE").
- Editing a line
  - `Esc` leaving a search, and `Enter` running nothing on `no match`: `escape` and `runs` in `userland/capsule_terminal/src/term/search_step.rs`.
  - What the prompt shows while searching: `head` in `userland/capsule_terminal/src/paint/search_head.rs`.
  - The keys list: `KEYS` in `userland/capsule_terminal/src/command/builtin/help_pages.rs`.
  - The keys the bar names in each state: `hints` in `userland/capsule_terminal/src/paint/hint_sets.rs`.
  - `Ctrl+K` opens the palette, `Ctrl+Shift+K` cuts: `opens` in [`userland/capsule_terminal/src/palette/keys.rs:72-74`](../../userland/capsule_terminal/src/palette/keys.rs#L72-L74 "opens").
- The list of Tab
  - Its columns, rows and place: `grid`, `cell`, `label` and `top` in `userland/capsule_terminal/src/term/complete_list.rs`.
- Pipes, redirects and chains
  - The ten built-ins that read a pipe, `grep` and the rest: [`userland/capsule_terminal/docs/commands.md:14-19`](../../userland/capsule_terminal/docs/commands.md#L14-L19 "builtins").
- Background jobs
  - Built-ins that run as jobs: `is_job_command` in [`userland/capsule_terminal/src/jobs/classify.rs:55-63`](../../userland/capsule_terminal/src/jobs/classify.rs#L55-L63 "is_job_command"); `network` in [`userland/capsule_terminal/src/jobs/classify_network.rs:32`](../../userland/capsule_terminal/src/jobs/classify_network.rs#L32 "network"); `package` in [`userland/capsule_terminal/src/jobs/classify_package.rs:32`](../../userland/capsule_terminal/src/jobs/classify_package.rs#L32 "package").
- What Ctrl+C does
  - Each case in the table: `interrupt` in [`userland/capsule_terminal/src/event/interrupt.rs:29-39`](../../userland/capsule_terminal/src/event/interrupt.rs#L29-L39 "interrupt").
- Built-in commands
  - The 70 documented commands: `USAGE` in `userland/capsule_terminal/src/command/builtin/help_one.rs:35`.
  - The other names, `write`, `keep`, `pull` and `push`: `dispatch` in [`userland/capsule_terminal/src/command/builtin/nox/dispatch.rs:24-43`](../../userland/capsule_terminal/src/command/builtin/nox/dispatch.rs#L24-L43 "dispatch").
- neofetch
  - The emblem of the splash: `beside` in `userland/capsule_terminal/src/paint/fetch_emblem.rs`.
  - The emblem: `emblem_shape.rs`, `emblem_light.rs`, `emblem.rs` and `emblem_cell.rs` in `userland/capsule_terminal/src/command/builtin/neofetch/`; the figures: `facts.rs` and `gather.rs` there.
- Git
  - A client written for NONOS: `nonos_git` in [`userland/nonos_git/README.md:3-5`](../../userland/nonos_git/README.md#L3-L5 "nonos_git").
  - The subcommands: `usage` in [`userland/capsule_terminal/src/command/builtin/git/dispatch.rs:62-64`](../../userland/capsule_terminal/src/command/builtin/git/dispatch.rs#L62-L64 "usage").
  - 64 MiB per response: `MAX_RESPONSE` in [`userland/capsule_terminal/src/command/builtin/git/clone/job_ask.rs:29`](../../userland/capsule_terminal/src/command/builtin/git/clone/job_ask.rs#L29 "MAX_RESPONSE") and [`userland/capsule_terminal/src/git/transport/round_trip.rs:40`](../../userland/capsule_terminal/src/git/transport/round_trip.rs#L40 "MAX_RESPONSE").
  - The credentials message: `say_failure` in [`userland/capsule_terminal/src/command/builtin/git/clone/fail.rs:40-51`](../../userland/capsule_terminal/src/command/builtin/git/clone/fail.rs#L40-L51 "say_failure").
- The network a command uses
  - The refusal that ends `so nothing was sent`: `refusal_line` in [`userland/capsule_terminal/src/command/builtin/direct_gate.rs:47-55`](../../userland/capsule_terminal/src/command/builtin/direct_gate.rs#L47-L55 "refusal_line").
- Colour
  - The keys of the picker: `Pick::key` in `userland/capsule_terminal/src/term/theme_pick.rs`.
  - The text of every theme at 4.5 to 1 or more: `contrast_tests.rs` in `userland/terminal_line_proofs/src/paint/`.
- What is kept
  - The kept preferences: `load` and `save` in [`userland/capsule_terminal/src/term/prefs/store.rs:32-49`](../../userland/capsule_terminal/src/term/prefs/store.rs#L32-L49 "load").

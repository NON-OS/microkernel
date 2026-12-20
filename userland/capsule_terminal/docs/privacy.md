# capsule_terminal: privacy, failures and tests

This page covers what the terminal keeps, how it fails, and how it is
tested.

## Privacy and persistence

Theme and font zoom are kept in `/etc/terminal/prefs.dat` through vfs.
History, aliases, variables and scrollback live in capsule memory and go with
the tab. A line that starts with `qwen` is the question of the local model: it is
sent to the stdin of the model and kept out of history. With no tier named, `qwen`
runs the tier the policy store holds (`Field::QwenTier`, chosen at setup or in
Settings), asked afresh on every `qwen` command so a change in Settings takes
effect at the next one.

## Failure model

A refused network route, a missing service or a failed child prints one line
in the scrollback and sets `$?`; it never panics the capsule. Closing a tab or
the window sends SIGTERM to every program that tab started.

## Tests

`userland/terminal_line_proofs` compiles the parser, expansion, filters, the
help text, the `qwen` line handling and the direct-only gate on the host;
`pipe_filter_tests` holds the pipe filters to their flags and
`tables/` holds `help`, dispatch and completion to the tables the shell
routes by, and `help_truth_tests` the identity lines to the registry.
`userland/terminal_host_proofs` holds the host tests for layout, the rail,
the prefs codec and `pull` framing; `cargo test` runs them in the proof lane.

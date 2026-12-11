# city_proofs

The city drawn on the host through the shipping code (`nonos_city`).

- `tests/frames/replay.rs`: exact replay.
  - A log replayed twice draws the same frame.
  - Folding in pieces equals folding whole.
  - A rewind to record n is the city as it stood at n.
  - The 1280x720 frame of the fixture has one SHA-256, held in the test.
    Integer-only rendering keeps that hash the same on every architecture.
  - The cached `Renderer` draws exactly what `render` draws.
- `tests/frames/recorder.rs`: the gate of the flight recorder. A game is
  recorded frame by frame while the owner halts agents. Rewound to each
  moment, replayed from its bytes alone, and forked and replayed on its
  parent, it draws every frame it drew, pixel for pixel.
- `tests/frames/trace.rs`: every pixel traces to a record.
  - An empty city is one frame at every moment.
  - Each kind the city draws changes the frame.
  - Seals, forks and unknown kinds change nothing.
- `tests/frames/bounds.rs`: frames down to 1x1 and padded strides draw
  without touching the padding. A frame that does not fit is refused.
- `tests/frames/shots.rs`: writes PNGs when `DEMO_SHOTS` names a directory.
  It uses `demo_screen_proofs`' `png.rs`. One shot shows the fixture with
  the trace proofs' records applied, so every landmark appears at work.
- `tests/frames/street.rs`: the fixture from the street, written as PNGs
  when `DEMO_SHOTS` names a directory.
  - Views stand only where a walker could.
  - One view is in the alley before an agent at work, one behind an agent
    on its way to its next file.
- `tests/hud`: the capsule modes and heads-up display, mounted whole and
  painted over the fixture in Watch, Command and Spectate, with the legend,
  and with the Agora panel open, closed and while a message is written.
  - The keys are tested, and so is the pick staying among the agents.
  - `street.rs` covers Street:
    - its keys;
    the walk of - a second at two tick rates, turning and letting go;
    - standing behind an agent;
    - the street drawn with its tags, radar and display.
- `examples/bench.rs`: frame cost at the 16-agent fixture. Run it with
  `cargo run --release --example bench [WxH]`.
- `examples/street_bench.rs`: the cost of walking the street for 600
  frames. Run it with `cargo run --release --example street_bench [WxH]`.

`vectors/terminal16.nevl` is the 16-agent load fixture: real files, dealt
to builders by `city_feed tree` (see `userland/city_feed`).

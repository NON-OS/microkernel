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
  recorded frame by frame while the user halts agents. Rewound to each
  moment, replayed from its bytes alone, and forked and replayed on its
  parent, it draws every frame it drew, pixel for pixel.
- `tests/frames/trace.rs`: every pixel traces to a record.
  - An empty city is one frame at every moment.
  - Each kind the city draws changes the frame.
  - Seals, forks and unknown kinds change nothing.
- `tests/save_cut.rs`: a save cut off at each of its steps keeps the last
  good save (`capsule_city/src/city/save_steps.rs`). The save's name holds
  the last good log or the new one, whole, and the recordings list holds it
  once, never the part being written. A log that grew is saved every half
  minute, and at once as the window closes.
- `tests/frames/bounds.rs`: frames down to 1x1 and padded strides draw
  without touching the padding. A frame that does not fit is refused.
- `tests/frames/neon_hash.rs`: the neon and ASCII looks of the fixture,
  three frames each on a 1920x1080 screen, held to one SHA-256 per look.
- `tests/frames/heap_hour.rs`: an hour of the City, a frame every five
  seconds of its clock, so its buildings age and its kept towers are drawn
  again: the heap of the ASCII and neon looks holds within 4 KiB over the
  second half hour, once its caches have filled.
- `tests/frames/motion_off.rs`: with the Motion setting off, frames of
  every look 60 apart are the same; with it on, the neon city changes.
- `tests/frames/shots.rs`: writes PNGs when `DEMO_SHOTS` names a directory.
  It uses `demo_screen_proofs`' `png.rs`. One shot shows the fixture with
  the trace proofs' records applied, so every landmark appears at work.
- `tests/frames/scene.rs`: the street of the fixture in pixel art, as Street
  draws it (`city_scene`): from the square of the hall, among the towers, and
  behind an agent running to its next file, written as PNGs when
  `DEMO_SHOTS` names a directory.
- `tests/hud`: the capsule modes and heads-up display, mounted whole and
  painted over the fixture in Watch, Command and Spectate, with the legend,
  and with the Agora panel open, closed and while a message is written.
  - The keys are tested, and so is the pick staying among the agents.
  - `street.rs` covers Street:
    - its keys;
    - a second walk at two tick rates, and letting go;
    - standing behind an agent;
    - the street drawn with its tags, map and display.
  - `text_sizes.rs`: at every text size the numbers panel's seven rows stay
    seven lines apart, since the rows, pills and panels of the display grow
    with its type.
  - `give_way.rs`: at Larger, Very large and Largest, in the 1280x720 window
    the City opens at and at 1920x1080, where the panels do not fit where they
    stand the lower ones give way to pages Page Down and Page Up turn. No two
    panels on a page meet, every panel is on a page whole or in all its rows,
    each page says what the next holds, and the keys wrap whole. At the usual
    size the panels stand where they always have. Three frames are held to one
    SHA-256 each.
  - `work_pages.rs`: the Work view at the same three sizes in the 1280x720
    window, and at 960x1080, 800x600 and 640x720. Where its parts do not fit
    where they stand they are laid one under another across the window, on
    pages Page Down and Page Up turn. The task gives way between its lines,
    the steps between their rows and the agents between their cards, and the
    first page, where the modes stand, takes only what fits under them. No
    two parts on a page meet, every line, row of steps and agent is on a
    page once, each page names what the next holds in a pill that fits it,
    and the steps wrap so no name is cut. Three frames are held to one
    SHA-256 each.
  - `agora_apart.rs`: below 960x720 at the largest sizes, the Agora panel's
    address stands on its second page; the first page says in words that it
    is there and that Page Down shows it, and the second that Page Up
    returns. At 960x720 the panel stands whole. Frames of both pages at
    800x600 and of the whole panel at 960x720, at Largest, are held to one
    SHA-256 each.
  - `agora_sizes.rs`: the Agora panel at every text size, in the 1280x720
    window, at 1920x1080, and in windows down to 640x720 and 800x600. It
    stands clear of the slider, rising where the text is large, then showing
    fewer peers at a time, then widening to the window so the address takes
    fewer lines; where it has no room over the slider it stands over the
    slider and under the keys. In a window narrower than the panel it is as
    wide as the window and its foot breaks at spaces. Below 960x720 at the
    largest sizes the address stands on the panel's second page. Its list
    follows the picked peer, so each of up to 32 peers can be seen, and
    where it shows only some its foot says which. A
    peer whose line has no room takes two, its name over what it holds, even
    a name of 48 bytes with no space in it; a long message being written
    shows its end, from the start of a word. Every line fits inside it. At
    the usual size it is drawn where it always was. Three frames are held to
    one SHA-256 each.
  - `recordings_sizes.rs`: the list of recordings at every text size, in
    the 1280x720 window and at 1920x1080. It stands inside the margins and
    over the keys at the window's foot, showing fewer recordings at a time
    where the text is large. It follows the picked one, and where it shows
    only some, its keys say which. At the usual size it shows twelve, centred,
    as it always has. Three frames are held to one SHA-256 each.
  - `fault_sizes.rs`: the fault pill at every text size, in the 1280x720
    window and at 1920x1080, for every fault the log can give and reasons
    longer than any the store gives. Its words are broken at spaces into as
    many lines as the width needs, and it grows upward from just over the
    slider, inside the window; no word is lost. On one line it is drawn
    where it always was. Three frames are held to one SHA-256 each.
  - `tile_sizes.rs`: the City in a narrow window, such as half a screen the
    window manager tiles, at every text size and every width from 480 to
    1920. The card of the modes is no wider than the window and its chips
    take a second row where they need one; the slider puts its words under
    the track where beside it the track would be too short. Every word stays
    inside, and the card and the slider never meet. From 1280 wide up both
    are drawn as they always were. Three frames at 640x720 are held to one
    SHA-256 each. Its heights, and the windows of give_way.rs,
    work_pages.rs, recordings_sizes.rs and fault_sizes.rs, take 1024x768.
  - `framebuffer.rs`: the City on a 1024x768 screen with no GPU, the
    firmware's framebuffer alone, at the largest text size: each mode, the
    legend, the recordings, a receipt and the Agora, every word whole. The
    nine frames are held to one SHA-256 each.
- `examples/bench.rs`: frame cost at the 16-agent fixture. Run it with
  `cargo run --release --example bench [WxH]`.

`vectors/terminal16.nevl` is the 16-agent load fixture: real files, dealt
to builders by `city_feed tree` (see `userland/city_feed`).

# capsule_city: the modules

This page lists the source files of the City and what each does, from the look
at the machine to the heads-up display.

- `userland/capsule_city/src/city/look.rs`: reads `MkProcStat`, `MkAttestEntries` and
  `MkLogTail` into buffers that grow when the kernel says they are too
  small, and hands them to `city_sense`. That crate writes capsule starts
  and exits, the load of the machine, the kernel refusals and the box
  reports.
- `userland/capsule_city/src/city/clock.rs`: log time is monotonic milliseconds since the log
  opened. The header holds the wall-clock moment it opened. The log id
  comes from `crypto_random`.
- `userland/capsule_city/src/city/mode.rs`: five modes.
  - **Work**, on W, the mode the City opens on: the agents at work, in
    plain words. The goal, the five steps (plan, write code, test, review,
    ship) with the one happening now lit, a card per agent with its model,
    what it is doing and what its answers cost, the code it wrote, every
    test case with its result, the words of the reviewer, the story of the
    run, and one sentence of what is happening now (`src/city/hud/work`).
  - **Watch**, on Q: the city as it happens. A recording that holds no
    goal and no crew, as the one a frame-time build opens, opens here
    (`src/city/hud/state.rs`, `opens_on`).
  - **Command**: the user picks an agent with Up and Down, and H halts it
    or sets it back to its task. Each act is a `command` record in the log.
  - **Spectate**: cities visited over Nym, read-only.
  - **Street**: the user on foot among the agents, entered and left with
    E (Esc also leaves). It is the neon street of the terminal, in its art,
    drawn by `city_scene`: every file a tower lit by its tests and by work
    at its door, every agent running where its records send it.
    - Left and Right walk while held, paced by the clock
      (`userland/capsule_city/src/city/feet.rs`).
    - Tab goes to stand just behind the next agent.
    - The agent within two strides is picked as the user walks, and H
      halts it or sets it back to its task. On the hall square, Y and N
      approve or refuse the oldest sealed suite. These are the same records
      Command writes.
    - Each agent in sight has a name tag with the file it is writing. A map
      of the whole street runs over the time slider.
- `userland/capsule_city/src/city/timeline.rs`: the time slider. It is live, held or playing at
  1, 4, 16 or 64 times.
  - Left and Right seek by 10 s; Space plays or pauses; `[` and `]` change
    the speed; End goes back to live.
  - F forks the live city at the moment shown. A new log begins with a
    `fork` record naming the chain of its parent. The city goes on from there
    at the present, and the parent is saved.
- `userland/capsule_city/src/city/store.rs`: every log is written whole to
  `/home/.city/<id>.nevl` every half minute it has grown, and when it
  becomes the parent of a fork, then persisted.
- `userland/capsule_city/src/city/recordings.rs`: R lists the kept logs, and Enter replays one.
  - The forks it was cut from are opened too.
  - Each file chain and seals are checked whole before a tape folds it.
  - Each fork is checked against its parent.
  - The replay has its own slider, and Esc returns to the live city.
- `src/city/agora`: the Agora over net.nym, with no account and no
  server.
  - The city opens a session of its own and asks net.nym for its address
    (`OP_ADDRESS`). The user gives that address to people.
  - Once a look it reads what was delivered. `city_agora` decides what
    each frame does:
    - an ask to visit is answered with the log of the city, or refused;
    - the parts of a visit are laid and checked by their seals;
    - a message is recorded;
    - a review is put to the market of this machine (`OP_PUT_REVIEW`),
      which checks it whole (`userland/capsule_city/src/city/agora/reviews.rs`).
  - Once a minute it asks the market for the reviews written here
    (`OP_SHARE_REVIEWS`) and sends each to each peer once, a few frames a
    look, and all again each hour.
  - Messages and visits, made and served, are `message` and `peer_visit`
    records in the log.
  - Keys:
    - A opens the panel. Up and Down pick a peer.
    - P pastes the address of a peer from the clipboard. G greets every peer.
    - V visits the picked peer. M writes it a message (Enter sends).
    - O opens or closes the city to visitors. That is a `visitors` law,
      so the log keeps the choice of the user, and the city is closed until
      opened.
  - Spectate draws the city of the picked peer as far as its seals prove,
    read-only.
- `src/city/hud`: glass panels.
  - The mode chips.
  - The view of agents at work, over the city it hides.
  - The city in numbers (`nonos_city::Stats`).
  - The agents panel in Command.
  - In Street: the walking keys and what the hand of the user can do where
    they stand (`street.rs`), name tags (`tags.rs`) and the street map
    (`map.rs`).
  - The legend of what each thing is, on L.
  - The time slider.
  - The recordings list and the replay banner.
  - The Agora panel.
  - The key line.

# Pictures of the neon city

Every picture here is drawn from a real NEVL log: the history of this repository, one task for each commit, opened and closed by its author, with an
edit for each file it touched. Nothing in them comes from a fixture or a
hand-written record.

- Commit: a later change on `arcology/w4-city`.
- Machine: a Linux x86_64 development container, on the host. These are not
  pictures from a booted NØNOS image.
- Commands, from the repository root:

  ```
  cargo run --release --manifest-path userland/city_feed/Cargo.toml -- \
      git . /tmp/kernel.nevl
  DEMO_SHOTS=userland/city_neon/docs/shots cargo run --release \
      --manifest-path userland/city_proofs/Cargo.toml \
      --example neon_shots -- /tmp/kernel.nevl
  ```

- Contents of the log: 154 commits by 3 authors, 63,088 records. The city
  it builds has 61,756 buildings in 1,738 districts and 3 agents. It has no
  ships, because the history holds no build records.
- Time drawn: one minute after the last record of the log.
- Each picture comes at 1280x720 and 1920x1080: the whole city, halfway in,
  the busiest district, the town hall and plant, the harbour, and the agent
  that moved last.
- The PNGs were recompressed losslessly with Pillow after `neon_shots` wrote
  them.

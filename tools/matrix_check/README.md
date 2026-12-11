# matrix_check

`matrix_check` holds the hardware support matrix (`docs/hardware/matrix-*.md`
and `docs/hardware/gpu*.md`) to the image a build profile makes. For every
table row that names a driver capsule in its third column, it reads the
state in the fourth:

- a state that begins `Not supported`, or says `not in the image` or `not
  in Standard`, claims the image does not carry the driver;
- any other state claims the image carries it.

The image carries a capsule when the kernel enables its feature, as `shipped`
in `tools/nix/image.nix` decides: the feature is in the closure, through the
`[features]` table of `Cargo.toml`, of the `kernel` list the profile names in
`tools/nix/config.nix`, less that profile `drop` list. A capsule absent from
`tools/nix/capsules.json` is never carried.

```
python3 tools/matrix_check/matrix_check.py                     # the standard profile
python3 tools/matrix_check/matrix_check.py --profile hardened
```

`nonos-ci/check-docs.sh` runs it on every unit, so a change that moves a
driver into or out of the Standard image fails until the matrix row says so.

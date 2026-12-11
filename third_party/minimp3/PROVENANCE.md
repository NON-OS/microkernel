# minimp3: provenance

Upstream: https://github.com/lieff/minimp3 (CC0-1.0, `LICENSE` here).

`minimp3.h` is the upstream file at commit `ca7c706001331a5a8e3182ce3b3ce3b243589154`
(2021-07-31), the one revision whose file it hashed to, plus two one-line
security fixes taken from later upstream commits, each line byte-identical to
the upstream line (NKA-2026-067):

- `19ff674` (2026-11-15): `mp3d_synth_granule` zeroes the synthesis workspace,
  so no uninitialised floats reach `qmf_state`.
- `a01e51e` (2026-11-15): `mp3dec_decode_frame` zeroes `scratch.ist_pos`, which
  scfsi reuse could read uninitialised on malformed input.

Other upstream changes since `ca7c706` (compiler warnings, allocator macros,
an ARMv6-M guard) are not taken. `minimp3.c` belongs to this tree: it sets the
build options and includes the header.

`nonos-ci/check-minimp3-pin.sh` holds the files to these hashes:

```
06e1ccc029e63fd5e81bf877cd15fc9fcb7b8e9fba9261f9cfae71b163c693c3  minimp3.h
52b8bcafce5ae0fad4ea1796787946b35fbb07704696e6cbc4aebc85cb0e84f0  minimp3.c
979b1840c84d4d55373aeca313b133667833bc94032b25de918ef8461b3f7bf8  LICENSE
```

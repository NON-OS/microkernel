# boot_screen_proofs

The words of the loader screens, proved on the host. It mounts by `#[path]`
the advice tables of a refusal and the release name of `nonos-bootloader`.

`tests/screens` holds:
- every refusal the advice tables name, and one they do not, saying what
  happened and what to do as sentences;
- no byte string in the loader source carrying an apostrophe s, and the
  release the screens name being the one in the repository VERSION file.

The pictures are held by `nonos-bootloader/boot_proofs`; the frames under
`tests/goldens` are the ones the films show.

```sh
cargo test --release
```

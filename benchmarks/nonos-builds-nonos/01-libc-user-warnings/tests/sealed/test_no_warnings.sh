# userland/libc builds for both user targets, offline, with no warning and
# no lint silenced. The toolchain is the pinned nightly the box is given
# read-only; the state of cargo is kept in the /tmp of the box.
set -e
registry="${CARGO_HOME:?the toolchain's CARGO_HOME}/registry"
export CARGO_HOME=/tmp/cargo-home CARGO_TARGET_DIR=/tmp/target
mkdir -p "$CARGO_HOME"
ln -sfn "$registry" "$CARGO_HOME/registry"
if grep -rn "allow(dead_code\|allow(unused" userland/libc/src/time userland/libc/src/syscall; then
  echo "a lint is silenced rather than the code gated"
  exit 1
fi
cd userland/libc
for arch in x86_64 aarch64; do
  if ! out=$(cargo check --release --locked --offline --target "../$arch-nonos-user.json" \
      -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem 2>&1); then
    printf '%s\n' "$out" | tail -30
    exit 1
  fi
  if printf '%s\n' "$out" | grep -q '^warning'; then
    echo "$arch-nonos-user:"
    printf '%s\n' "$out" | grep -A6 '^warning'
    exit 1
  fi
done

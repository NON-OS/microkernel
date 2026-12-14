// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The script that builds a box inside its new namespaces, given the stage,
//! the worktree, the added tests, then the toolchains, `--`, the task
//! folders, `--`, and the program: system folders bound read-only, with
//! every mount inside them read-only too, on a
//! tmpfs root, the worktree read-only with the folders of the task bound back
//! writable, a /dev of its own with only the few devices a program needs,
//! the loopback brought up (SIOCSIFFLAGS, through the python3 of the system where
//! there is one); then the root pivoted onto the stage, the host root
//! unmounted from under it, and the program run in /tmp/wt with no
//! capability left and no way to gain one, so it can neither remount what
//! the box made read-only nor chroot its way back out, nor raise the cap
//! on its tasks that prlimit set inside its user namespace.

pub(super) const SCRIPT: &str = r#"set -e
root=$1; wt=$2; added=$3; shift 3
tasks=$NONOS_BOX_TASKS
unset NONOS_BOX_TASKS
# Binds $1 at $2 read-only, with every mount inside it read-only too.
ro_tree() {
  mount -n --rbind "$1" "$2"
  findmnt -R -n -l -o TARGET "$2" | while IFS= read -r m; do
    mount -n -o remount,ro,bind "$m" || exit 1
  done
}
mount -n -t tmpfs tmpfs "$root"
for d in bin sbin lib lib32 lib64 usr etc opt nix; do
  if [ -d "/$d" ]; then
    mkdir -p "$root/$d"
    ro_tree "/$d" "$root/$d"
  fi
done
mkdir -p "$root/dev" "$root/proc" "$root/tmp/wt" "$root/tmp/added"
mount -n -t tmpfs -o nosuid,nodev,noexec,mode=755 tmpfs "$root/dev"
for d in null zero full random urandom; do
  touch "$root/dev/$d"
  mount -n --bind "/dev/$d" "$root/dev/$d"
done
mkdir "$root/dev/pts" "$root/dev/shm"
mount -n -t devpts -o newinstance,ptmxmode=0666,mode=0620 devpts "$root/dev/pts"
ln -s pts/ptmx "$root/dev/ptmx"
mount -n -t tmpfs -o nosuid,nodev tmpfs "$root/dev/shm"
ln -s /proc/self/fd "$root/dev/fd"
ln -s /proc/self/fd/0 "$root/dev/stdin"
ln -s /proc/self/fd/1 "$root/dev/stdout"
ln -s /proc/self/fd/2 "$root/dev/stderr"
mount -n -o remount,bind,ro,nosuid,nodev,noexec "$root/dev"
mount -n -t proc proc "$root/proc"
while [ "$1" != "--" ]; do
  mkdir -p "$root$1"
  ro_tree "$1" "$root$1"
  shift
done
shift
if command -v python3 >/dev/null 2>&1; then
  python3 -c 'import fcntl, socket, struct
s = socket.socket()
f = struct.unpack("16sH14x", fcntl.ioctl(s, 0x8913, struct.pack("16sH14x", b"lo", 0)))[1]
fcntl.ioctl(s, 0x8914, struct.pack("16sH14x", b"lo", f | 1))'
fi
mount -n --bind "$wt" "$root/tmp/wt"
mount -n -o remount,ro,bind "$root/tmp/wt"
if [ -n "$added" ]; then
  mount -n --bind "$added" "$root/tmp/added"
  mount -n -o remount,ro,bind "$root/tmp/added"
fi
while [ "$1" != "--" ]; do
  mount -n --bind "$wt/$1" "$root/tmp/wt/$1"
  mount -n -o remount,rw,bind "$root/tmp/wt/$1"
  shift
done
shift
cd "$root"
mkdir .old
pivot_root . .old
umount -n -l /.old
rmdir /.old
cd /tmp/wt
exec prlimit --nproc="$tasks" setpriv --no-new-privs --inh-caps=-all --bounding-set=-all -- "$@"
"#;

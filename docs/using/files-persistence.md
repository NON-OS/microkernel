# Files: what is kept after power off

What survives a power off on NONOS, and where a Linux app keeps its home.

## What is kept after power off

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    apps["Files, Editor, Music"] --> vfs_pool["file store in memory"]
    terminal["Terminal keep"] --> vfs_pool
    vfs_pool -->|"installed disk only"| store["capsule store on the NONOS disk"]
    models["Qwen models"] --> volume["data volume"]
```

The file store is memory. A file reaches the disk only when the program that created it asks the store to keep it, and the store agrees only when the `Keep data across reboots` field of the policy store is on ([`persist_gate.rs:45`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L45 "refused")). That field is on when the Mode step of setup chose `Install to this computer` ([`mode.rs:34`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L34 "Install")), and on every boot of a disk NONOS was installed to, since the installer carries the answers of setup there ([`mod.rs:17-18`](../../userland/nonos_disk/src/carry/mod.rs#L17-L18 "carries")). Settings shows it without letting you change it ([`read_only.rs:29`](../../userland/capsule_settings/src/settings/schema/read_only.rs#L29 "Persistent")).

On an amnesic boot, the default, nothing is kept:

- Every request to keep a file is refused ([`persist_gate.rs:36`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L36 "amnesic")). The store logs `[VFS] refused persist: amnesic boot (pid N)` the first time each program asks, and counts the rest ([`persist_said.rs:58`](../../userland/capsule_vfs/src/server/handlers/persist_said.rs#L58 "amnesic")).
- On a live stick, the [data volume](../overview/glossary-claim-epoch.md#data-volume) that holds Qwen models is held in memory, and nothing of this machine is written to the stick ([`src/fs/blockfs_volume/session.rs:37-66`](../../src/fs/blockfs_volume/session.rs#L37-L66 "LEAST")).
- Setup asks its questions again at the next boot. If you install NONOS from this boot, the installer carries your answers to the new disk ([`gather.rs:17`](../../userland/nonos_disk/src/carry/gather.rs#L17 "setup")).

On a machine where `Keep data across reboots` is on, as on a NONOS installed to a disk, these are kept:

- The answers of setup: your name, keyboard layout, time zone, wallpaper, the wallpapers kept, Qwen model, the apps turned off, the name of the computer and the network route ([`commit.rs:40-50`](../../userland/capsule_setup_wizard/src/render/screens/commit.rs#L40-L50 "Username")).
- Every value you change in [Settings](settings.md) that the policy store keeps ([`live.rs:3`](../../userland/capsule_policy/src/keep/live.rs#L3 "settings")).
- Saved Wi-Fi networks, sealed with the TPM machine key ([`key.rs:6-7`](../../userland/nonos_wifi_client/src/saved/key.rs#L6-L7 "TPM")).
- The theme of the Terminal, font size and side rail ([`types.rs:25-30`](../../userland/capsule_terminal/src/term/prefs/types.rs#L25-L30 "theme")), and Files' tags, favourites and view settings ([`userland/capsule_file_manager/src/fm/persist_meta.rs:39`](../../userland/capsule_file_manager/src/fm/persist_meta.rs#L39 "persist_meta")).
- The wallet files under `/data`, a folder of the file store, not the data volume: its account key and recovery words, which the keyring seals, and three small files that are not secret ([`path.rs:23`](../../userland/capsule_wallet_nonos/src/wallet/vault/path.rs#L23 "VAULT_PATH")). See [Wallet](wallet.md).
- Files the Browser downloads into `/home/Downloads` ([`userland/capsule_browser/src/browser/shell/save_vfs.rs:78`](../../userland/capsule_browser/src/browser/shell/save_vfs.rs#L78 "persist")).
- Qwen models installed from the store, in the data volume ([`model_dep.rs:22`](../../userland/capsule_linux/src/linux/install/model_dep.rs#L22 "volume")).
- The data volume, on the disk, under a random key wrapped by a key the TPM of this machine gives an approved kernel ([`key_pick.rs:18-20`](../../src/fs/blockfs_volume/key_pick.rs#L18-L20 "random")).
- Files and folders you kept in Files with Keep ([`userland/capsule_file_manager/src/fm/keep.rs:124`](../../userland/capsule_file_manager/src/fm/keep.rs#L124 "keep_on")). See [Keep a file from Files](#keep-a-file-from-files).
- Files you created in the Terminal and kept with `keep` ([`userland/capsule_terminal/src/command/builtin/nox/keep.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/keep.rs#L33 "persisted")).
- NONOS packages installed with the `pkg install` of the Terminal, or from a `.nonos` file in `/pkgs`. See [Install a package file](marketplace-install-a-package-file.md). ([`classify_package.rs:17`](../../userland/capsule_terminal/src/jobs/classify_package.rs#L17 "install"))

Everything in this list but the Qwen models and the data volume that holds them is kept in the package [store](../overview/glossary-linux-personality.md#store) on the disk, which is not encrypted. Anyone who holds the disk can read a kept file there, unless the program that kept it sealed it first, as the Wi-Fi list and the wallet key and recovery words are.

These are not kept, even on an installed disk:

- Files you create or change in Files or in Editor, until you keep them in Files or with Save and Keep in Editor. Neither app keeps a file you did not ask it to keep ([`userland/capsule_file_manager/src/fm/keep.rs:124`](../../userland/capsule_file_manager/src/fm/keep.rs#L124 "keep_on")).
- Music downloads in `/home/nonos/music` ([`downloads.rs:58`](../../userland/capsule_audio_player/src/ui/screen/downloads.rs#L58 "music")).
- Terminal history, scrollback, variables and aliases ([`types.rs:23`](../../userland/capsule_terminal/src/term/prefs/types.rs#L23 "Prefs")).
- Linux packages installed from the store. Each is held in memory until restart ([`mod.rs:17`](../../userland/capsule_linux/src/linux/install/place/mod.rs#L17 "Placing")).
- The home of a Linux app. See [The home of a Linux app](#the-home-of-a-linux-app).

## What an install carries

The installer writes a new GPT disk: the store, the plan and key header, the data volume, an
optional toolchains partition and the ESP of at least 1 GiB
([`userland/nonos_disk/src/layout/plan.rs:59-79`](../../userland/nonos_disk/src/layout/plan.rs#L59-L79 "plan")). The smallest disk it takes is 2177 MiB
([`userland/nonos_disk/src/layout/sizes.rs:35-39`](../../userland/nonos_disk/src/layout/sizes.rs#L35-L39 "MIN_DISK_SECTORS")).

- **The ESP** holds `EFI/BOOT/BOOTX64.EFI`, and under `EFI/nonos` the kernel, the boot trailer,
  the boot-root record and `boot.cfg`, with the kernel and floor approvals and the MediaTek
  firmware when this boot has them ([`userland/nonos_disk/src/image/nonos.rs:60-82`](../../userland/nonos_disk/src/image/nonos.rs#L60-L82 "tree")).
- **The store** takes the answers of setup and the consent setup held for the installer
  ([`userland/nonos_disk/src/carry/setup.rs:37-53`](../../userland/nonos_disk/src/carry/setup.rs#L37-L53 "carry_answers")), then the files programs read under `/linux/`
  and `/usr/`, then the signed programs under `/linux/`, `/capsules/` and `/bin/`
  ([`userland/nonos_disk/src/carry/gather.rs:40-46`](../../userland/nonos_disk/src/carry/gather.rs#L40-L46 "TREES")). Files you made on this boot are not carried.

## Folders you cannot write

`/capsules`, `/usr`, `/bin`, `/etc/nonos-recon`, `/pkg` and `/toolchains` hold what the image
lays down: the programs, the standard library of CPython, the shell
([`userland/capsule_vfs/src/server/handlers/path/is_read_only.rs:18-31`](../../userland/capsule_vfs/src/server/handlers/path/is_read_only.rs#L18-L31 "READ_ONLY_ROOTS")). Opening a file there to
write, making a folder, removing or renaming is refused
([`userland/capsule_vfs/src/server/handlers/open.rs:71-74`](../../userland/capsule_vfs/src/server/handlers/open.rs#L71-L74 "is_read_only")), and the Terminal says
`Permission denied` ([`userland/capsule_terminal/src/command/builtin/fs/fs_said.rs:44`](../../userland/capsule_terminal/src/command/builtin/fs/fs_said.rs#L44 "Permission")). A program
that installs for you, pip among them, writes under your home instead.

## Keep a file from Files

In Files, select the files or folders, then press Keep in the bar under the list. A folder keeps every file below it. Under the name of each file, Files says what a power off does to it:

- `kept after power off`: the disk keeps the file as it is.
- `an older copy is kept`: the file changed since it was kept, and a power off brings the older copy back. Press Keep again to keep it as it is now.
- `gone at power off`: the disk does not keep it.

Remove from disk takes the kept copy off the disk: the file stays until you power off, and is gone at the next start. Its bytes on the disk are written over with zeros ([`userland/capsule_vfs/src/blk/store_withdraw.rs:51`](../../userland/capsule_vfs/src/blk/store_withdraw.rs#L51 "zeroed")).

- A file another program made, such as one you saved in Editor, or one a power off brought back, is first copied whole beside its place and moved over it, so that Files may keep it ([`userland/capsule_file_manager/src/fm/keep.rs:205`](../../userland/capsule_file_manager/src/fm/keep.rs#L205 "take_over")).
- Keeping a file again replaces the copy on the disk whole or not at all. Kept files have a room of their own, a fixed part of the disk. If that room has no space left, Files says `The room for kept files is full` and the copy kept before stays as it was ([`userland/capsule_file_manager/src/fm/keep.rs:50`](../../userland/capsule_file_manager/src/fm/keep.rs#L50 "KEEP_FULL")).
- On a start that keeps nothing, as from a live stick, Keep and Remove from disk are drawn shut, and Files says that this computer was started so that nothing is kept after power off ([`userland/capsule_file_manager/src/fm/keep.rs:42`](../../userland/capsule_file_manager/src/fm/keep.rs#L42 "SHUT")).

## Keep a file from Editor

In Editor, choose File, then Save and Keep. Editor saves the file where it is, then asks Files to keep it ([`userland/capsule_text_editor/src/editor/save_keep.rs:55`](../../userland/capsule_text_editor/src/editor/save_keep.rs#L55 "ask_keep")). Files must be open.

1. Files names Editor and the whole path of the file at the foot of its window.
2. Press Enter or Keep after power off in Files to keep it, or Esc or Say no to keep nothing ([`userland/capsule_file_manager/src/fm/pick.rs:133`](../../userland/capsule_file_manager/src/fm/pick.rs#L133 "KeepFile")).
3. Editor says how it went: `saved and kept: it will be here after power off`, or why the file was not kept ([`userland/capsule_text_editor/src/editor/keep_ask.rs:26`](../../userland/capsule_text_editor/src/editor/keep_ask.rs#L26 "KEPT")).

Editor keeps nothing itself: Files keeps the file as its own Keep does ([`userland/capsule_file_manager/src/fm/keep.rs:176`](../../userland/capsule_file_manager/src/fm/keep.rs#L176 "keep_asked")). Save and Keep again after a change, or the disk keeps the older copy. When the room for kept files is full, the copy kept before stays. On a start that keeps nothing, Save and Keep is drawn shut, with `nothing kept` beside it ([`userland/capsule_text_editor/src/editor/menubar/items.rs:58`](../../userland/capsule_text_editor/src/editor/menubar/items.rs#L58 "nothing kept")).

A path Files can keep is at most 96 characters of plain ASCII names, none starting with a dot.

To keep a file from the Terminal, make it there and keep it there:

```sh
write /home/nonos/notes.txt remember the backup
keep /home/nonos/notes.txt
```

Not tested in this release.

`keep` prints `persisted` when the file reached the disk ([`userland/capsule_terminal/src/command/builtin/nox/keep.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/keep.rs#L33 "persisted")). Three rules hold it:

- Only the process that created a file may keep it, so a file made in Files, or in another Terminal window, cannot be kept from this one ([`userland/capsule_vfs/src/store/fdtable/persist.rs:41`](../../userland/capsule_vfs/src/store/fdtable/persist.rs#L41 "owner")).
- Once a path is kept, `keep` replaces its copy on disk with the new contents, of any length: they go to free space first, and one sector then points the entry at them ([`userland/capsule_vfs/src/blk/store_replace.rs:79`](../../userland/capsule_vfs/src/blk/store_replace.rs#L79 "patch_entry")). Removing a kept file frees no disk space.
- The disk store holds at most 512 entries and 96 MiB of loaded files, the signed programs it already carries included ([`container.rs:41`](../../userland/nonos_disk_map/src/container.rs#L41 "MAX_ENTRIES"), [`container.rs:50`](../../userland/nonos_disk_map/src/container.rs#L50 "MAX_TOTAL_BYTES")). A kept path is at most 96 printable ASCII characters ([`container.rs:88`](../../userland/nonos_disk_map/src/container.rs#L88 "printable")).

## The home of a Linux app

A Linux app whose box grants FILES_HOME gets a home: its `/root`, which is its `HOME`, and its `/home` ([`home.rs:17`](../../userland/capsule_linux/src/linux/file/private/home.rs#L17 "FILES_HOME")). What it writes there is still there the next time it runs, until you restart. Its `/tmp` and other scratch folders are emptied after every run ([`life.rs:17`](../../userland/capsule_linux/src/linux/file/private/life.rs#L17 "private")).

- Each listing has its own home. A new release of an app keeps the home, and two apps never see the home of each other, even if two publishers use the same listing name ([`home_key.rs:24`](../../userland/capsule_linux/src/linux/app/home_key.rs#L24 "publishers")).
- A home lives in memory and lasts the boot ([`home.rs:20-21`](../../userland/capsule_linux/src/linux/file/private/home.rs#L20-L21 "memory")), unless its app keeps it on an installed system, as SimpleX does with `/keep` ([`userland/capsule_linux/src/linux/file/kept_view.rs:16-19`](../../userland/capsule_linux/src/linux/file/kept_view.rs#L16-L19 "whole"), [SimpleX Chat](simplex.md#a-live-session-or-a-kept-home)).
- Uninstalling an app erases its home, so if you install it again it starts with an empty one ([`home.rs:17-19`](../../userland/capsule_linux/src/linux/install/remove/home.rs#L17-L19 "uninstall")).
- A home holds at most 16 MiB and 128 files and folders ([`home.rs:35-38`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L35-L38 "HOME")). The Monero wallet home holds 64 MiB, because its wallet saves a cache of more than 16 MiB beside the last one ([`userland/capsule_linux/src/linux/app/home_listings.rs:40`](../../userland/capsule_linux/src/linux/app/home_listings.rs#L40 "MONERO_HOME"), `MONERO_HOME`). The home of a toolchain image (gcc, clang23, rust, go, nodejs and python3) is sized as it opens from what the file store holds on this machine: half its bytes, and the names one program may make there less the 1536 of its scratch folders, so 80 MiB and 512 names on the smallest machine and 1 GiB and 6656 names from 8 GiB of memory ([`home.rs:66-78`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L66-L78 "build_home"), [`home_listings.rs:163`](../../userland/capsule_linux/src/linux/app/home_listings.rs#L163 "BUILDS"), [`home_size.rs:65-83`](../../userland/capsule_linux/src/linux/file/system/space/home_size.rs#L65-L83 "store")). All homes together hold three quarters of the bytes of the store, at least 128 MiB ([`home.rs:76`](../../userland/capsule_linux/src/linux/file/system/declared/home.rs#L76 "homes_for")). A write past any limit fails with "No space left on device", and the Terminal says once per run that the app home is full, with its size and names ([`home_room.rs:48`](../../userland/capsule_linux/src/linux/file/system/space/home_room.rs#L48 "full")). Removing files always works.
- Moving a file into or out of the home is a copy, as moving between two disks is.

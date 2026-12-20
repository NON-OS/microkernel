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

The file store is memory. A file reaches the disk only when the program that created it asks the store to keep it, and the store agrees only when the `Keep data across reboots` field of the policy store is on. That field is on when the Mode step of setup chose `Install to this computer`, and on every boot of a disk NONOS was installed to, since the installer carries the answers of setup there. Settings shows it without letting you change it.

On an amnesic boot, the default, nothing is kept:

- Every request to keep a file is refused, and the store logs `[VFS] refused persist: amnesic boot`.
- On a live stick, the [data volume](../overview/glossary-claim-epoch.md#data-volume) that holds Qwen models is held in memory, and nothing of this machine is written to the stick.
- Setup asks its questions again at the next boot. If you install NONOS from this boot, the installer carries your answers to the new disk.

On a machine where `Keep data across reboots` is on, as on a NONOS installed to a disk, these are kept:

- The answers of setup: your name, keyboard layout, time zone, wallpaper, the wallpapers kept, Qwen model, the apps turned off, the name of the computer and the network route.
- Every value you change in [Settings](settings.md) that the policy store keeps.
- Saved Wi-Fi networks, sealed with the TPM machine key.
- The theme of the Terminal, font size and side rail, and Files' tags, favourites and view settings.
- The wallet files under `/data`, a folder of the file store, not the data volume: its account key and recovery words, which the keyring seals, and three small files that are not secret. See [Wallet](wallet.md).
- Qwen models installed from the store, in the data volume.
- The data volume, on the disk, keyed by a key the TPM derives for this machine.
- Files you created in the Terminal and kept with `keep`.
- NONOS packages installed with the `pkg install` of the Terminal, or from a `.nonos` file in `/pkgs`. See [Install a package file](marketplace-install-a-package-file.md).

Everything in this list but the Qwen models and the data volume that holds them is kept in the package [store](../overview/glossary-linux-personality.md#store) on the disk, which is not encrypted. Anyone who holds the disk can read a kept file there, unless the program that kept it sealed it first, as the Wi-Fi list and the wallet key and recovery words are.

These are not kept, even on an installed disk:

- Files you create or change in Files or in Editor. Neither app asks for a file to be kept.
- Music downloads in `/home/nonos/music`.
- Terminal history, scrollback, variables and aliases.
- Linux packages installed from the store. Each is held in memory until restart.
- The home of a Linux app. See [The home of a Linux app](#the-home-of-a-linux-app).

To keep a file, make it in the Terminal and keep it there:

```sh
write /home/nonos/notes.txt remember the backup
keep /home/nonos/notes.txt
```

Not tested in this release.

`keep` prints `persisted` when the file reached the disk. Three rules hold it:

- Only the process that created a file may keep it, so a file made in Files, or in another Terminal window, cannot be kept from this one.
- Once a path is kept, `keep` can replace its copy on disk only with contents of exactly the same length. Any other change is refused, and removing a kept file frees no disk space.
- The disk store holds at most 512 entries and 96 MiB of loaded files, the signed programs it already carries included. A kept path is at most 96 printable ASCII characters.

## The home of a Linux app

A Linux app whose box grants FILES_HOME gets a home: its `/root`, which is its `HOME`, and its `/home`. What it writes there is still there the next time it runs, until you restart. Its `/tmp` and other scratch folders are emptied after every run.

- Each listing has its own home. A new release of an app keeps the home, and two apps never see the home of each other, even if two publishers use the same listing name.
- A home lives in memory and never reaches the disk. It is gone after a restart, on every kind of boot.
- Uninstalling an app erases its home, so if you install it again it starts with an empty one.
- A home holds at most 16 MiB and 128 files and folders, and all homes together hold at most 128 MiB. The Monero wallet home holds 64 MiB, because its wallet saves a cache of more than 16 MiB beside the last one (`userland/capsule_linux/src/linux/app/home_listings.rs`, `MONERO_HOME`). A write past any limit fails with "No space left on device", and the Terminal says once per run that the app home is full, with its size. Removing files always works.
- Moving a file into or out of the home is a copy, as moving between two disks is.

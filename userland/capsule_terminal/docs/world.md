# capsule_terminal: the world and the microkernel contract

This page covers the world the terminal runs in and what it asks of the
microkernel.

## The world

The window opens on the world, a street drawn by `nonos_scene` from the
kernel counters, and the shell is the console at its west end
(`src/world`; the places and keys are in
[docs/using/terminal.md](../../../docs/using/terminal-street.md#the-street)).
`term/terminal/front.rs` routes a key or a click to the world first while
it is in front, then to the shell; `` Ctrl+` `` and the title bar switch step
between them through a door that grows from the screen of the console. The
world reads `MkProcStat` four times a second, the same table the rail
reads, and feeds the scene the jobs of every tab, the desktop shell
list of apps and, every five seconds, the state of net.nym; the signboard
asks net.nym, net.anon and the VFS only while it is open, each with a
short wait. A frame is painted whole and names only the cells that
changed for the compositor (`world/damage.rs`); the door ends in the
the tick of terminal, never in a paint, so the shell is always drawn after
it. The world logs `[WORLD]` lines for what the player did and what the
street follows (places reached, steps through the door, jobs, apps,
the mixnet, frame timing), which is how a recorded run is checked.

## Microkernel contract

- Service `service:4722:app.terminal`, reply
  `reply:4723:endpoint.app.terminal.reply`. Three more windows can open on the
  instance endpoints `app.terminal.1` to `app.terminal.3` (ports 4740 to 4745).
- `CAPSULE_REQUIRED_CAPS = 0xc100187d`: CoreExec, Network, IPC, Memory, Crypto,
  FileSystem, GraphicsDisplayQuery, GraphicsSurfaceCreate, SpawnWindow,
  AppInstall and AttestRead. AppInstall lets `market` ask for an install or a
  removal and read where it stands. SpawnWindow makes the Terminal a launcher:
  what it loads or runs gets the capabilities of its own manifest, not those of the Terminal.
  Network is what the network services and `MkToolRun` check for the network
  commands and the model fetcher; FileSystem is what vfs serves; Crypto backs
  the TLS handshake; AttestRead lets `receipt` read the attestation registry
  with `MkAttestEntries`, `capsules` read the capabilities of every capsule,
  and `attest export FILE` read the kernel's proof trailer (`MkBootFacts`
  selector 1) to write it, with its statement, for `nonos-proof-verify boot`.
  `whoami`, `version` and the fresh-tab splash read the entry of the terminal
  there to say who signed it, and say "unknown" with the reason when the
  kernel does not hand the registry over.
- The kernel mirror is `src/userspace/capsule_terminal`. The capsule is turned
  on by `nonos-capsule-terminal` in `microkernel-desktop-offline`, so every
  desktop image carries it.

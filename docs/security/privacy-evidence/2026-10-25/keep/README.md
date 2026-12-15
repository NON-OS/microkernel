# vfs no longer waits on policy: before and after

- **Change:** vfs asks the kernel whether the boot keeps (`MkKeeping`) and never calls the policy service. Before, the policy keeper wrote the settings record through vfs and waited for the reply while vfs asked policy back with a 200 ms deadline; each waited on the other, vfs took the boot as keeping nothing and refused the write, and the keeper tried again every 5 s.
- **Run:** the development twin of the standard profile (`tools/nonos-dev-image --profile standard`, test keys), under QEMU (TCG, q35, `--tpm`, the `iommu=intel` lane), driven by keys and clicks. The install runs use `--fresh --install-target`, setup in Install mode, then the installer disks, Confirm and ten minutes of writing.
- **Result:**

| Run | `unanswered policy` or `late policy` lines | What else |
|---|---|---|
| Install, before the fix | 60: 59 from vfs_pool, 1 from input_router | the vfs lines start after `[ZS] keeping turned on`; the install stopped at -110 on an NVMe fault fixed separately (`pre-install-09-stopped.png`) |
| Install, fixed | 0 | keeping turned on; installed, every sector read back (`install-09-installed.png`) |
| Amnesic, fixed | 0 | setup with the defaults, then ten minutes on the desktop; keeping never turned on (`amnesic-30-desktop.png`) |
| Kept, boot A, fixed | 0 | setup in Install mode; Settings opened from the dock of that build (no image now builds it, [`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../../../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")), the timezone raised from 0 to +3, the clock moved from 18:49 to 21:49 (`keepA-22-settings.png`, `keepA-23-timezone-3.png`); no `[VFS] refused persist`; Power Off went through the wipe |
| Kept, boot A2, fixed | 0 from vfs; 1 later, from the desktop indicators | setup skipped, keeping turned on by the restore, the clock three hours ahead of UTC (`keepA2-10-desktop.png`) |

  After boot A the stick held `/nonos/settings/values`, 129 bytes, with the timezone at 3. Before the fix that write was refused every time, so no Settings change made after setup was kept.
- **Limits:** one run of each under TCG on one virtual machine. Policy is still late to other callers now and then (66 ms for the desktop indicators, which wait 64 ms), because the policy loop makes its own blocking calls to vfs.

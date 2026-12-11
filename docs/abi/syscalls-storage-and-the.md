# Syscalls: Storage and the data volume

Part of [Syscalls](syscalls.md).

### Storage and the data volume

The store calls read and write the [package
store](../overview/glossary-linux-personality.md#package-store), the part of the disk from sector
256 up to the [disk plan](../overview/glossary-claim-epoch.md#disk-plan). The data calls
work on files in the encrypted [data
volume](../overview/glossary-claim-epoch.md#data-volume) the plan names.

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MSWR` | `0x5257534D` | `MkStoreWrite` | StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:42` | Write up to 8 KiB of whole 512-byte sectors of the package store, at block 256 and above and below the disk plan. |
| `MSRR` | `0x5252534D` | `MkStoreRead` | StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:42` | Read up to 32 KiB of whole sectors from the same window of the package store. |
| `MKEP` | `0x50454B4D` | `MkKeeping` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | 1 once this boot keeps what it writes, which only the policy service turns on; 0 before. |
| `MDIM` | `0x4D49444D` | `MkDataImport` | FileSystem and StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:45` | Import a file into the data volume, kept only if it matches its SHA-256. |
| `MDST` | `0x5453444D` | `MkDataStat` | FileSystem | `can_open_files` `src/syscall/contract/cap_table/mk_device.rs:46` | The size of a file on the data volume. |
| `MDRD` | `0x4452444D` | `MkDataRead` | FileSystem | `can_open_files` `src/syscall/contract/cap_table/mk_device.rs:46` | Read a range of a file on the data volume. |
| `MDVR` | `0x5256444D` | `MkDriveRead` | DrivePackages or DriveModels, by role | `can_drive_read` `src/syscall/contract/cap_table/mk_device.rs:57`, then `can_drive_role` | Read up to 32 KiB of whole sectors of the read-only data drive of a role (1 packages, 2 models), a second disk holding a package drive image; ENODEV with no drive of that role. No handle: any thread of a holder may read. The kernel checks nothing of the bytes. |
| `MDVP` | `0x5056444D` | `MkDriveProof` | DrivePackages or ForeignExec | `can_drive_proof` `src/syscall/contract/cap_table/mk_device.rs:62` | Read the file of the packages drive at a path through the header kept at boot, every chunk checked, into its proof digest, and prove the image of the caller is that file (EACCES if not). Answers the digest, the serial of the drive, the file size and the class of the image (release or dev); ESTALE when the drive is swapped or kept again during the walk; no file at the path answers EACCES as a mismatch does. Grants nothing, and reveals nothing of the drive beyond a digest of the bytes of the caller. |
| `MDIR` | `0x5249444D` | `MkDataImportRead` | FileSystem and StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:51` | Read a range of a plaintext model file the disk plan lays down, written by the drive straight into the surface of the caller through a write-only IOMMU lend for the call; ENODEV where the disk cannot be lent to ([Tide direct reads](../kernel/tide-direct-read.md)). |
| `MDPW` | `0x5750444D` | `MkDataPassphrase` | FileSystem and StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:45` | Key the data volume with a passphrase, or create it. |
| `MDHO` | `0x4F48444D` | `MkDataHandover` | FileSystem and StoreWrite | `can_store_write` `src/syscall/contract/cap_table/mk_device.rs:45` | Prepare the data volume for an update: its key sealed once more for the first boot of the next release. |
| `MDFB` | `0x4246444D` | `MkDataFeedBegin` | StreamImport | `can_stream_import` `src/syscall/contract/cap_table/mk_device.rs:49` | Begin an import fed chunk by chunk, pinned to a digest. |
| `MDFD` | `0x4446444D` | `MkDataFeed` | StreamImport | `can_stream_import` `src/syscall/contract/cap_table/mk_device.rs:49` | Feed the next chunk of that import. |
| `MDRM` | `0x4D52444D` | `MkDataRemove` | StreamImport | `can_stream_import` `src/syscall/contract/cap_table/mk_device.rs:49` | Take an imported file off the data volume, with its record. |
| `MUOP` | `0x504F554D` | `MkUserObjPut` | UserFiles | `can_user_files` `src/syscall/contract/cap_table/mk_device.rs:54` | Write one of the person files' objects whole, at most 1 MiB, by number, under `/u/` on the data volume. |
| `MUOR` | `0x524F554D` | `MkUserObjRead` | UserFiles | `can_user_files` `src/syscall/contract/cap_table/mk_device.rs:54` | Read a range of such an object, at most 1 MiB. |
| `MUOS` | `0x534F554D` | `MkUserObjSize` | UserFiles | `can_user_files` `src/syscall/contract/cap_table/mk_device.rs:54` | The length of such an object, or ENOENT. |
| `MUOD` | `0x444F554D` | `MkUserObjDrop` | UserFiles | `can_user_files` `src/syscall/contract/cap_table/mk_device.rs:54` | Remove such an object. |

### Attestation, signing roots and installs

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MAST` | `0x5453414D` | `MkAttestStatus` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | The boot-chain attestation result the bootloader recorded. |
| `MADC` | `0x4344414D` | `MkAttestDoc` | AttestRead, without Network | `can_attest_doc` `src/syscall/contract/cap_table/mk.rs:58` | A TPM-signed attestation document over a challenge the caller chose. |
| `MAEN` | `0x4E45414D` | `MkAttestEntries` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:65` | The entries the signed registry root folds, to recompute it. |
| `MLOG` | `0x474F4C4D` | `MkLogTail` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:71` | The last of what the kernel wrote to its serial console, kept in memory. |
| `MCEN` | `0x4E45434D` | `MkBootCensus` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:71` | The boot census the kernel last said: each device class up, absent, missing or held, and the verdict. |
| `MTPV` | `0x5650544D` | `MkTpmVendor` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:71` | The TPM manufacturer, its four vendor-string words, its vendor TPM type and its two firmware-version words, as eight big-endian u32, from one read-only TPM2_GetCapability (`src/syscall/microkernel/tpm_vendor.rs`). ENODEV with no TPM. For the hardware report. |
| `MSCA` | `0x4143534D` | `MkSendConsentAsk` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:71` | Arm the consent of the person to send one receipt: the kernel shows a six-digit code, with the first eight bytes of the digest, on the console alone, never into the log tail (`src/security/send_consent`). EAGAIN when the generator will not answer. After a wrong code the next ask waits, 1 s doubling to an hour, EBUSY until then; a boot allows 64 asks not ended by an approval, EACCES after (`src/security/consent_throttle.rs`). |
| `MSCR` | `0x5243534D` | `MkSendConsentRedeem` | AttestRead | `can_attest_read` `src/syscall/contract/cap_table/mk.rs:71` | One try at the open ask: the digest and the code typed back. A match approves that digest once, for the send path to take; EPERM otherwise, and the ask is closed either way. |
| `MSCT` | `0x5443534D` | `MkSendConsentTake` | Network | `can_network` `src/syscall/contract/cap_table/mk.rs:73` | The call of the send path, from the capsule carrying a receipt off the machine: takes the approval of the person for the digest it computed of the bytes, once. EPERM when no approval is open for that digest. |
| `MAPY` | `0x5950414D` | `MkAttestPolicy` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | The roots, depths and epochs the gates check against, as a versioned record. |
| `MBTA` | `0x4154424D` | `MkBootAttest` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | The verdict of the kernel on the bootloader that started it, as a versioned record. |
| `MDVS` | `0x5356444D` | `MkDeviceSecret` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk.rs:75` | The TPM-derived device secret of this machine. |
| `MBSL` | `0x4C53424D` | `MkBootSlots` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk.rs:77` | The slots of the bootloader and of the kernel in the device proof. |
| `MENR` | `0x524E454D` | `MkEnroll` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk.rs:77` | The TPM half of enrolment: endorsement key, certificate, attestation key, activation, signing. |
| `MISR` | `0x5253494D` | `MkInstallSource` | DeviceEnum | `can_install_source` `src/syscall/contract/cap_table/mk.rs:83` | A chunk of the image this machine booted, for the installer to write. Kind `0x101` is instead a four-byte record naming the disk the block layer of this boot chose, backend and instance, which the installer never offers (`record` in `src/syscall/microkernel/install_source_records.rs`). |
| `MDRQ` | `0x5152444D` | `MkDevRootRequest` | EnrolDevRoot | `can_enrol_dev_root` `src/syscall/contract/cap_table/mk_proc.rs:34` | Ask to enrol a signing root; prints a confirmation code and enrols nothing on its own. |
| `MDRC` | `0x4352444D` | `MkDevRootConfirm` | EnrolDevRoot | `can_enrol_dev_root` `src/syscall/contract/cap_table/mk_proc.rs:34` | Complete a pending enrolment with the code the kernel displayed. |
| `MDRO` | `0x4F52444D` | `MkDevRootLocal` | EnrolDevRoot | `can_enrol_dev_root` `src/syscall/contract/cap_table/mk_proc.rs:34` | Ask to enrol the build root of this machine. |
| `MLCG` | `0x47434C4D` | `MkLocalConsent` | EnrolDevRoot | `can_enrol_dev_root` `src/syscall/contract/cap_table/mk_proc.rs:34` | Grant or withdraw consent to run what this machine installs. |
| `MLCR` | `0x52434C4D` | `MkLocalRestore` | EnrolDevRoot | `can_enrol_dev_root` `src/syscall/contract/cap_table/mk_proc.rs:34` | Restore that consent at setup, from the token a grant returned. |
| `MDGR` | `0x5247444D` | `MkDevGrant` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_trust.rs` | `nonos dev grant`: op 0 asks for one capability, as a manifest phrase names it (`src/security/dev_grants/grant_rule.rs`, `UNITS`), for an app this machine tagged, and the kernel writes a code to the console that no capsule can read; op 1 grants it when that code is typed back, and returns the grants of the app; op 2 returns what an app has been granted. A request is refused unless the trailer is the tag of this machine on those bytes for that ceiling and the capability is one the ceiling holds whole; a code that is not the one shown is refused and logged. After a wrong code the next request waits, 1 s doubling to an hour (EBUSY), and a boot allows 64 requests not confirmed (EACCES after; `src/security/consent_throttle.rs`). |
| `MLSG` | `0x47534C4D` | `MkLocalSign` | LocalSign | `can_local_sign` `src/syscall/contract/cap_table/mk_trust.rs:28` | Mint a trailer for something this machine is installing, or for a program it built that `MkProcSpawn` local form then starts. The caps a trailer names stay inside CoreExec, IPC, Memory and FileSystem, and inside the caller. |
| `MLVF` | `0x46564C4D` | `MkLocalVerify` | ForeignExec | `can_foreign_exec` `src/syscall/contract/cap_table/mk_trust.rs:31` | Ask whether an image is proved under a root this machine trusts. |
| `MSNT` | `0x544E534D` | `MkSealNote` | ForeignExec | `can_foreign_exec` `src/syscall/contract/cap_table/mk_trust.rs:38` | the note of a supervisor in the record of its family: the app, or a diagnostic. |
| `MSLR` | `0x524C534D` | `MkSealRead` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk_trust.rs:39` | Take the newest final record sealed for an app, with its witness and measurements; it is dropped as it is read. |
| `MSLP` | `0x504C534D` | `MkSealPeek` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk_trust.rs:41` | Copy the newest final record sealed for an app, as MkSealRead hands it, and leave it sealed, for a receipt. |
| `MSLD` | `0x444C534D` | `MkSealDrop` | DeviceSecret | `can_device_secret` `src/syscall/contract/cap_table/mk_trust.rs:41` | Drop the one record sealed for an app under a seal number, once its receipt is delivered; ENOENT when none. |
| `MAIN` | `0x4E49414D` | `MkAppInstall` | AppInstall | `can_app_install` `src/syscall/contract/cap_table/mk_trust.rs:45` | Ask for a marketplace listing to be installed. |
| `MAPL` | `0x4C50414D` | `MkAppLaunch` | AppInstall, the desktop shell, or a capsule SERVES lists | `can_app_install` `src/syscall/contract/cap_table/mk_trust.rs:64` | Start the program an installed package provides. The desktop shell may ask too, for a dock or Launchpad tile: it is known by the `desktop_shell` endpoint the kernel registered for it at spawn, which no capsule may claim at run time, and gains no other install call (`caller_launches` in `src/syscall/contract/capability.rs`). A capsule SERVES lists, known the same way, may launch its own listing alone (`LISTINGS` in `src/services/registry/serves.rs`, `src/syscall/microkernel/app_launch_rule.rs`), else EPERM; that run ends when the process of the capsule does. Such a capsule may give its run one word (`word_ptr`, `word_len`; zero for none), which reaches the program as its last argument: at most 96 bytes of UTF-8 with no control byte, beginning with the prefix `WORDS` in `src/services/registry/serves.rs` names for it (the core of SimpleX: `--user-display-name=`), else EINVAL, as for any word from AppInstall or the shell (`src/syscall/microkernel/app_launch_word.rs`). The run installs nothing and holds no more than its own box. |
| `MAIS` | `0x5349414D` | `MkAppInstallStatus` | AppInstall | `can_app_install` `src/syscall/contract/cap_table/mk_trust.rs:45` | Where an asked-for install stands. |
| `MAUN` | `0x4E55414D` | `MkAppUninstall` | AppInstall | `can_app_install` `src/syscall/contract/cap_table/mk_trust.rs:45` | Ask for an installed Linux package to be removed. |
| `MPJB` | `0x424A504D` | `MkProveJob` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_trust.rs:47` | Ask for the headless prover, `app.prove.job`: PROVE for the store, DELIVER for a vendor supervisor of a live family. |

### Capabilities and administration

See [Capabilities](capabilities.md) for the bits.

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MCGT` | `0x5447434D` | `MkCapGrant` | Admin | `can_admin` `src/syscall/contract/cap_table/mk_ipc.rs:61` | Grant capability bits to a process; the caller must hold Admin and every bit it grants. |
| `MCRV` | `0x5652434D` | `MkCapRevoke` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_ipc.rs:62` | Revoke capability bits: from the caller itself with a valid token alone, from another process with Admin as init or its parent (`grant_rule::revoke_decision`). |
| `MCCK` | `0x4B43434D` | `MkCapCheck` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | 1 when a process holds every bit of a mask, else 0. |
| `KCPY` | `0x5950434B` | `MkObjCopy` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | A derived copy of a capability into an empty slot of the table of the caller, rights only narrowed; refused if the class of the slot is outside the mask of the table. |
| `KMNT` | `0x544E4D4B` | `MkObjMint` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | As copy, setting a badge, only from an unbadged endpoint or notification. |
| `KMOV` | `0x564F4D4B` | `MkObjMove` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | A capability to another empty slot of the table of the caller; what was derived from it follows it. |
| `KDEL` | `0x4C45444B` | `MkObjDelete` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Empty a slot; what was derived from it hangs off its own parent. |
| `KRVK` | `0x4B56524B` | `MkObjRevoke` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Empty every slot derived from this one, in the table of every process; the slot itself stays. |
| `KIDN` | `0x4E44494B` | `MkObjIdentify` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | The kind, rights and badge of the capability in a slot, 11 bytes. |
| `KNEW` | `0x57454E4B` | `MkObjNew` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | A new endpoint or notification, its root capability with every right of the kind in an empty slot of the table of the caller; refused without the IPC class, or when 65,536 objects are live. |
| `KSND` | `0x444E534B` | `MkEpSend` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Send up to 64 bytes through an endpoint, with one capability if given, which goes only to a receiver already waiting; blocks until a receiver takes them. |
| `KCAL` | `0x4C41434B` | `MkEpCall` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Send, then wait for the one reply; returns its length. EPIPE when the server ended or the capability was revoked first. |
| `KRCV` | `0x5643524B` | `MkEpReceive` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Wait, up to a timeout in nanoseconds (0 does not wait, all ones waits forever), for a message; returns its length and writes the badge of the sender and the slot a capability carried with it landed in, which the caller named. |
| `KRPY` | `0x5950524B` | `MkEpReplyReceive` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Answer the call taken, then, unless the endpoint is 0, wait for the next message as receive does. |
| `KSIG` | `0x4749534B` | `MkNtfSignal` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | OR bits into a notification and wake the threads waiting on it. |
| `KWAI` | `0x4941574B` | `MkNtfWait` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Take and clear the pending bits of a notification, waiting up to a timeout for a signal; the bits are written, eight bytes. |
| `ARBT` | `0x54425241` | `AdminReboot` | PowerControl | `can_power_control` `src/syscall/contract/cap_table/admin.rs:22` | Reboot. |
| `ASDN` | `0x4E445341` | `AdminShutdown` | PowerControl | `can_power_control` `src/syscall/contract/cap_table/admin.rs:22` | Shut down. |
| `APPS` | `0x53505041` | `AdminPolicyPush` | PolicyPush | `can_policy_push` `src/syscall/contract/cap_table/admin.rs:23` | Push one policy field, or, as kind 4 with no value, bump the appearance of the clock page epoch (field `0x0006`). |

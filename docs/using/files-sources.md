# Files: where this comes from

Where each fact on the pages of [Files](files.md) comes from in the code.

## Where this comes from

The code behind each section, at the commit in the footer.

- The short version
  - The setup modes, the amnesic one first: `MODES` in [`userland/capsule_setup_wizard/src/render/screens/mode.rs:18-40`](../../userland/capsule_setup_wizard/src/render/screens/mode.rs#L18-L40 "MODES").
- What Files shows
  - Files browses only the file store: `capsule_file_manager` in [`userland/capsule_file_manager/README.md:5-7`](../../userland/capsule_file_manager/README.md#L5-L7 "capsule_file_manager").
  - The sidebar rows: `side_rows` in [`userland/capsule_file_manager/src/fm/sidebar_rows.rs:28-47`](../../userland/capsule_file_manager/src/fm/sidebar_rows.rs#L28-L47 "side_rows"), with the places in `PLACES` in [`userland/capsule_file_manager/src/fm/sidebar_model.rs:37-38`](../../userland/capsule_file_manager/src/fm/sidebar_model.rs#L37-L38 "PLACES").
  - What a fresh boot holds, with no Downloads folder: `seed` in [`userland/capsule_vfs/src/store/fdtable/seed.rs:28-48`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L28-L48 "seed").
  - Ordinary writes refused under Capsules: `is_read_only` in [`userland/capsule_vfs/src/server/handlers/path/is_read_only.rs:25-26`](../../userland/capsule_vfs/src/server/handlers/path/is_read_only.rs#L25-L26 "is_read_only").
  - The sample media: `NONOS_STORE_MEDIA_ENTRIES` in [`mk/40-boot-disk.mk:75-78`](../../mk/40-boot-disk.mk#L75-L78 "NONOS_STORE_MEDIA_ENTRIES"), made by `tools/nonos-sample-media`.
  - One store, and no reader for other file systems: `vfs_pool` in [`userland/capsule_vfs/README.md:5-20`](../../userland/capsule_vfs/README.md#L5-L20 "vfs_pool").
- Opening a file
  - Which app opens which extension: `TABLE` in [`userland/capsule_file_manager/src/fm/open_with_table.rs:45-61`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L45-L61 "TABLE").
  - The preview when no app starts: `open_selected` in [`userland/capsule_file_manager/src/fm/event_open.rs:26-48`](../../userland/capsule_file_manager/src/fm/event_open.rs#L26-L48 "open_selected").
- Working with files
  - The key list, closed by any key: `KEYS` in [`userland/capsule_file_manager/src/fm/help.rs:43`](../../userland/capsule_file_manager/src/fm/help.rs#L43 "KEYS"), and `on_key` in [`userland/capsule_file_manager/src/fm/help.rs:61`](../../userland/capsule_file_manager/src/fm/help.rs#L61 "on_key").
  - Content search skips files over 1 MiB and binary files: `SEARCH_MAX_FILE_BYTES` in [`userland/capsule_vfs/src/store/fdtable/search.rs:24`](../../userland/capsule_vfs/src/store/fdtable/search.rs#L24 "SEARCH_MAX_FILE_BYTES"), applied in [`userland/capsule_vfs/src/store/fdtable/search.rs:24-28`](../../userland/capsule_vfs/src/store/fdtable/search.rs#L24-L28 "SEARCH_MAX_FILE_BYTES").
- Limits of the file store
  - 8192 names and 256 MiB for one file: `MAX_FILES` and `MAX_FILE_BYTES` in [`userland/capsule_vfs/src/store/fdtable/types.rs:22-28`](../../userland/capsule_vfs/src/store/fdtable/types.rs#L22-L28 "MAX_FILE_BYTES").
  - More names on a larger machine, one for every 32 KiB of the budget, at most 32768: `names_for` in [`userland/capsule_vfs/src/store/fdtable/budget_size.rs:65-67`](../../userland/capsule_vfs/src/store/fdtable/budget_size.rs#L65-L67 "names_for").
  - A quarter of the names for one program, the memory share, and a refusal the store survives: `NAMES_PER_OWNER` in [`userland/capsule_vfs/src/store/fdtable/budget.rs:52-72`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L52-L72 "NAMES_PER_OWNER"), `for_ram` in `userland/capsule_vfs/src/store/fdtable/budget_size.rs`, and the heap sized from it in `userland/capsule_vfs/src/main.rs`.
- What is kept after power off
  - The keep gate: `require_persistent` in [`userland/capsule_vfs/src/server/handlers/persist_gate.rs:40-47`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L40-L47 "require_persistent").
  - An installed disk turns the field back on: `apply` in [`userland/capsule_policy/src/restore/apply.rs:31-33`](../../userland/capsule_policy/src/restore/apply.rs#L31-L33 "apply").
  - A live stick volume stays in memory: `is_live` in [`src/fs/blockfs_volume/plan_types.rs:57`](../../src/fs/blockfs_volume/plan_types.rs#L57 "is_live"), and `open_session_volume` in [`src/fs/blockfs_volume/open_machine.rs:58-59`](../../src/fs/blockfs_volume/open_machine.rs#L58-L59 "open_session_volume").
  - The answers of Setup handed to the installer: `stage` in [`userland/capsule_setup_wizard/src/keep/save.rs:52`](../../userland/capsule_setup_wizard/src/keep/save.rs#L52 "stage").
  - The answers of Setup kept: `record_of` in [`userland/capsule_setup_wizard/src/keep/save.rs:68`](../../userland/capsule_setup_wizard/src/keep/save.rs#L68 "record_of").
  - The Settings values kept: `KEPT` in [`userland/policy_proto/src/settings_record.rs:60`](../../userland/policy_proto/src/settings_record.rs#L60 "KEPT").
  - Packages kept only on a boot that keeps data: `may_persist` in [`userland/capsule_vfs/src/server/handlers/store_install.rs:63`](../../userland/capsule_vfs/src/server/handlers/store_install.rs#L63 "may_persist").
  - Kept files written to the store as they are: `append` in [`userland/capsule_vfs/src/blk/store_write.rs:39-84`](../../userland/capsule_vfs/src/blk/store_write.rs#L39-L84 "append").
  - Linux packages held in memory until restart: `installed_line` in [`userland/market_proto/src/reason/line.rs:25-32`](../../userland/market_proto/src/reason/line.rs#L25-L32 "installed_line").
  - A Linux app home, keyed by its listing: `home_key` in `userland/capsule_linux/src/linux/app/home_key.rs`, kept under `/linux-home` by `userland/capsule_linux/src/linux/file/private/home.rs`.
  - The limits of the home: `HOME`, `HOME_NAMES` and `HOMES` in `userland/capsule_linux/src/linux/file/system/declared/home.rs`, held by `home_allows` in `userland/capsule_linux/src/linux/file/system/space/quota/allow.rs`.
  - A home erased on uninstall: `userland/capsule_linux/src/linux/install/remove/home.rs`.
  - Only the creating process may keep a file: `persistable` in [`userland/capsule_vfs/src/store/fdtable/persist.rs:27`](../../userland/capsule_vfs/src/store/fdtable/persist.rs#L27 "persistable").
  - A kept path replaced at any length, repointed in one sector: `patch_entry` in [`userland/capsule_vfs/src/blk/store_replace.rs:79`](../../userland/capsule_vfs/src/blk/store_replace.rs#L79 "patch_entry").
  - 512 entries, 96 MiB and 96-byte paths: `NAME_LEN`, `MAX_ENTRIES` and `MAX_TOTAL_BYTES` in [`userland/nonos_disk_map/src/container.rs:50-66`](../../userland/nonos_disk_map/src/container.rs#L50-L66 "MAX_TOTAL_BYTES"), in printable ASCII by `valid_name` in [`userland/nonos_disk_map/src/container.rs:92-99`](../../userland/nonos_disk_map/src/container.rs#L92-L99 "valid_name").

# Configure a build by script

Everything the menu does to a configuration, `tools/nonos-config` does from a command line: both work through the package [`tools/nonos_config`](../../tools/nonos_config/__init__.py). It needs python3 3.9 or later and nothing else, and it runs from any directory. With no option at all it asks the same choices as numbered questions.

```
tools/nonos-config --seed qemu --remove calculator,browser --add driver-nvme
tools/nonos-config --keep --boot-smp 8 --boot-iommu intel
tools/nonos-config --check --json
make image
```

## The file

The choice is saved in `.nonos-config`, or in the file `NONOS_CONFIG_FILE` names. It is a Make fragment with one `NAME := VALUE` a line, and these are all the names it can hold ([`tools/nonos_config/file.py:19-21`](../../tools/nonos_config/file.py#L19-L21 "KEYS")):

| name | value |
|---|---|
| `NONOS_PROFILE` | `custom`, or a `microkernel-` feature of `Cargo.toml` |
| `NONOS_CUSTOM_SLUGS` | the components, separated by spaces |
| `NONOS_CUSTOM_FEATURES` | the kernel features of those, separated by commas; the tool writes it from the components |
| `NONOS_ATTEST`, `NONOS_STARK_KERNEL_ATTEST` | `1` or `0`, kept for files that hold them: no build reads either, since every image attests its capsules and its kernel |
| `NONOS_ROLLBACK_INDEX` | the anti-rollback index, a number from 1 on; the loader refuses 0 |
| `NONOS_BOOT_` and the name of a boot variable, such as `NONOS_BOOT_SMP` | the machine a boot starts, one line for each row of [the table](build-your-own.md#3-choose-the-machine-a-boot-starts) |
| `NONOS_DEV_FEATURES` | the development opt-ins, for `make dev-image` alone |
| `BOOTLOADER_POLICY` | the loader: `standard-qemu`, `standard` or `production` |
| `NONOS_NAME` | the name you gave the system, up to 32 letters, digits, spaces, dots, `-` or `_`; no build reads it |

The same choice gives the same bytes: components are sorted, and nothing of the machine, the user or the clock is written (`render`, [`tools/nonos_config/file.py:107-113`](../../tools/nonos_config/file.py#L107-L113 "render")). The file is replaced whole or not at all, and a file marked read-only is left alone (`write`, [`tools/nonos_config/file.py:128-159`](../../tools/nonos_config/file.py#L128-L159 "write")).

Reading is strict. A line that is no assignment, a name the file does not have, a name given twice and a value with `$` in it are each refused by their line (`values`, [`tools/nonos_config/file.py:38-58`](../../tools/nonos_config/file.py#L38-L58 "values")). A list of features that does not match the components is refused by `--check`, because the build reads the features; `--keep` alone writes the file anew. `make image` runs `--check` before it builds ([`mk/top/config.mk:39-40`](../../mk/top/config.mk#L39-L40 "image")).

`make` reads the file once more before it includes it, because an include runs what is in it. A line that is neither a comment nor a plain value of a name above, such as one with `$(`, a backquote or a backslash, stops every target that builds or starts something ([`mk/top/choice.sh:22`](../../mk/top/choice.sh#L22 "grep")). So a file from somebody else can be tried without reading it for commands.

## Where a choice starts

| option | the choice the changes are made to |
|---|---|
| `--goal GOAL` | a goal of `make menu`, `Desktop`, `Private laptop`, `Server`, `Air-gapped`, `Small system` or `Everything`, in any case: its components, options and loader exactly as the menu makes them (`goal`, `tools/nonos_config/cli.py`, and `choice_of`, `tools/nonos_config/goals.py`) |
| `--seed SEED` | `full` (every component but the tests), `minimal`, `everything` (what `make full` builds and the Everything goal of the menu chooses, [`tools/nonos_config/catalogue.py:156-160`](../../tools/nonos_config/catalogue.py#L156-L160 "everything")), a profile of `tools/nix/config.nix`, or a `microkernel-` feature of `Cargo.toml`; a profile gives its components, its options and its loader. A feature named after one program that carries a whole desktop, such as `microkernel-clock`, is refused with the command for that program alone |
| `--components A,B` | exactly these components and the required ones |
| `--keep` | the saved file |
| `--import NAME`, a path or `-` | a named choice, a file, or standard input |

Without one of these, an action that only reads starts from the saved file, `--add` starts from the required components alone, and any other change starts from `full` (`start`, [`tools/nonos_config/cli.py:173-188`](../../tools/nonos_config/cli.py#L173-L188 "start")). `full` is every component but the tests, those only a lab image takes, and those that never start beside another one, such as `net-dns` beside `net-core` (`seed`, [`tools/nonos_config/catalogue.py:149-170`](../../tools/nonos_config/catalogue.py#L149-L170 "seed")).

## What changes it

`--add`, `--remove`, `--attest`, `--kernel-attest`, `--rollback`, `--options`, `--loader`, `--name`, the `--boot-` options and `--dev-optin` each set one thing, in the order given. `--with-needs` also turns on what the components on need, as the menu does; without it a component whose need is off is named in a note. `--options` takes the kernel features that are no component, such as `nonos-log-tail`, or `none` ([`tools/nonos_config/options.py:18`](../../tools/nonos_config/options.py#L18 "OPTIONS")). `tools/nonos-config --help` lists every value ([`tools/nonos_config/cli.py:19-48`](../../tools/nonos_config/cli.py#L19-L48 "CHANGE")).

## What it does with it

| action | what it does |
|---|---|
| none | writes the saved file |
| `--dry-run` | prints the file and writes nothing |
| `--show` | the choice in words |
| `--check [FILE]` | whether `make image` can build it, with each refusal of the kernel in its own words (`refused`, [`tools/nonos_config/verdict.py:15-20`](../../tools/nonos_config/verdict.py#L15-L20 "refused")) |
| `--diff NAME`, a path, a seed or `-` | what changes from that to the choice |
| `--export NAME`, a path or `-` | writes it under a name, to a file or to standard output |
| `--names` | the named choices, kept in `.nonos-configs/` of the checkout, which git ignores ([`tools/nonos_config/store.py:14`](../../tools/nonos_config/store.py#L14 "FOLDER")) |
| `--list` | every component of the tree, by group; a program of the Terminal, in Programs and languages, with what it does and how large make built it, or `not built yet` |
| `--print-features` | the kernel features on one line |

## Exit status

| status | meaning |
|---|---|
| 0 | done; for `--check`, it can be built; for `--diff`, no difference |
| 1 | refused: an unknown component or setting, a value out of range, a file that cannot be read or written, or a choice the kernel does not build |
| 3 | `--diff` found a difference |
| 64 | an option the command does not have |

## JSON

`--json` prints one object on standard output for `--list`, `--show`, `--check`, `--diff`, `--names`, for a file written and for a refusal. Each carries `"schema": 1`, and within one schema no key is renamed or dropped (`SCHEMA`, [`tools/nonos_config/show.py:15`](../../tools/nonos_config/show.py#L15 "SCHEMA")).

| of | keys |
|---|---|
| `--list` | `components`, each with `slug`, `feature`, `service`, `group`, `about`, `needs`, `needs_one_of`, `needs_words`, `works_with_less_without`, `may`, `required`, `program` and `built_bytes` (the size of the program make built, or null) and more; `seeds` |
| `--show` | `source`, `config`, `notes` |
| `--check` | `source`, `ok`, `refused`, `notes` |
| `--diff` | `from`, `to`, `same`, `changes`, each with `change`, `kind`, `name`, `was` and `now`; `kind` is `unread` for a setting no build reads (the name, `NONOS_ATTEST`, `NONOS_STARK_KERNEL_ATTEST`), and the text says so beside it |
| `--names` | `names` |
| a file written | `file`, `written`, `config`, `notes` |
| a refusal | `error`, a list of lines, and `status` |

`make doctor JSON=1` says in the same way which targets a machine can run ([toolchain.md](toolchain.md)).

## See also

- [An image of your own](build-your-own.md) walks from a fresh clone to a boot.
- [Build profiles](profiles.md) describes each profile a seed can name.

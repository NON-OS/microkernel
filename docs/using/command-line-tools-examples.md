# Command-line tools: Each tool, with an example

One example per tool, part of [Command-line tools](command-line-tools.md).

Every example below writes its own small file in `/home/nonos` with the built-in `echo` first ([`text.rs:39`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L39 "echo")), so it works on a fresh boot ([`seed.rs:39`](../../userland/capsule_vfs/src/store/fdtable/seed.rs#L39 "workspace")).

### grex

`grex` writes one regular expression, anchored with `^` and `$`, that matches every example string it is given ([`main.rs:56`](../../userland/upstream-src/grex/src/main.rs#L56 "input")).

```sh
echo 2026-10-05 > /home/nonos/dates.txt
echo 2026-10-06 >> /home/nonos/dates.txt
echo 2026-11-01 >> /home/nonos/dates.txt
grex -f /home/nonos/dates.txt
```

Not tested in this release beyond the `grex --version` run of the boot self-test ([`tool_runs.rs:33`](../../src/userspace/init/tool_runs.rs#L33 "grex")).

`-d` turns digits into `\d` ([`main.rs:87`](../../userland/upstream-src/grex/src/main.rs#L87 "digits")), `-r` folds repeated parts into quantifiers ([`main.rs:163`](../../userland/upstream-src/grex/src/main.rs#L163 "repetitions")), and `-i` ignores case ([`main.rs:252`](../../userland/upstream-src/grex/src/main.rs#L252 "ignore")). A few examples fit on the line itself, as in `grex cat car cart`.

### dotenv-linter

`dotenv-linter check` reads `.env` files and prints one line for each problem: the file, the line number, the name of the check and a message, then a count of the problems found ([`check.rs:71`](../../userland/upstream-src/dotenv-linter/src/output/check.rs#L71 "problems")). The upstream checks include `DuplicatedKey` and `LowercaseKey` ([`README.md:123`](../../userland/upstream-src/dotenv-linter/README.md#L123 "LowercaseKey")).

```sh
echo DB_HOST=localhost > /home/nonos/workspace/.env
echo db_port=5432 >> /home/nonos/workspace/.env
echo DB_HOST=example.org >> /home/nonos/workspace/.env
dotenv-linter check /home/nonos/workspace/.env
```

Not tested in this release beyond the `dotenv-linter --version` run of the boot self-test ([`tool_runs.rs:39`](../../src/userspace/init/tool_runs.rs#L39 "dotenv-linter")).

`fix` rewrites the files and makes a backup first unless you add `--no-backup` ([`cli.rs:80`](../../userland/upstream-src/dotenv-linter/src/cli.rs#L80 "no_backup")). `fix --dry-run` prints the fixed text and saves nothing ([`cli.rs:84`](../../userland/upstream-src/dotenv-linter/src/cli.rs#L84 "dry_run")). `diff` compares the keys of the files you name, and `--plain` turns colours off ([`cli.rs:36`](../../userland/upstream-src/dotenv-linter/src/cli.rs#L36 "plain")). The upstream check for newer versions is not built in, since the tools are built without their default features ([`mk/20-build.mk:571`](../../mk/20-build.mk#L571 "NONOS_TOOL_FEATURES_DEFAULT")).

### pastel

`pastel` shows, converts and mixes colours. A colour can be a name such as `lightslategray`, a hex code such as `#778899`, or `'rgb(119, 136, 153)'` ([`named.rs:98`](../../userland/upstream-src/pastel/src/named.rs#L98 "lightslategray")); quote a colour that holds spaces.

```sh
pastel color lightslategray
pastel format hsl lightslategray
pastel format hex lightslategray > /home/nonos/colour.txt
```

Not tested in this release beyond the `pastel --version` run of the boot self-test ([`tool_runs.rs:36`](../../src/userspace/init/tool_runs.rs#L36 "pastel")).

`pastel color` describes a colour, `pastel format` converts it, and `pastel mix red blue` blends two ([`cli.rs:315`](../../userland/upstream-src/pastel/src/cli/cli.rs#L315 "mix")). `pastel list` shows the named colours ([`cli.rs:68`](../../userland/upstream-src/pastel/src/cli/cli.rs#L68 "list")). Always name the colour on the line: with no colour, and the keyboard as its input, `pastel` stops and says that a colour argument needs to be provided ([`error.rs:31`](../../userland/upstream-src/pastel/src/cli/error.rs#L31 "color")).

### jsonxf

`jsonxf` pretty-prints JSON with a two-space indent, or minimises it with `-m` ([`main.rs:57-58`](../../userland/upstream-src/jsonxf/src/main.rs#L57-L58 "m")).

```sh
echo '{"name":"nonos","tools":["grex","tokei"]}' > /home/nonos/tools.json
jsonxf -i /home/nonos/tools.json
jsonxf -m -i /home/nonos/tools.json -o /home/nonos/tools.min.json
```

Not tested in this release beyond the `jsonxf -h` run of the boot self-test ([`tool_runs.rs:37`](../../src/userspace/init/tool_runs.rs#L37 "jsonxf")).

The second line prints the object over several indented lines. The third writes it back on one line to `/home/nonos/tools.min.json`. `-t` sets another indent ([`main.rs:51`](../../userland/upstream-src/jsonxf/src/main.rs#L51 "t")), and `-s` takes the JSON from the line instead of a file, as in `jsonxf -s '{"a":1}'` ([`main.rs:33`](../../userland/upstream-src/jsonxf/src/main.rs#L33 "s")). With neither `-i` nor `-s`, `jsonxf` reads the keyboard ([`main.rs:85`](../../userland/upstream-src/jsonxf/src/main.rs#L85 "stdin")).

### tokei

`tokei` counts the lines of code, comments and blank lines in a folder, per language ([`cli.rs:109`](../../userland/upstream-src/tokei/src/cli.rs#L109 "input")).

```sh
tokei /home/nonos/workspace
tokei -o json /home/nonos/workspace > /home/nonos/lines.json
jsonxf -i /home/nonos/lines.json
```

Not tested in this release beyond the `tokei --version` run of the boot self-test ([`tool_runs.rs:34`](../../src/userspace/init/tool_runs.rs#L34 "tokei")).

Always give a path: with none, `tokei` does not count the directory of the Terminal ([`tool_argv.rs:23`](../../userland/capsule_terminal/src/command/builtin/tool_argv.rs#L23 "argv")). `--files` lists each file ([`cli.rs:87`](../../userland/upstream-src/tokei/src/cli.rs#L87 "files")), `-s code` sorts by a column (`files`, `lines`, `blanks`, `code` or `comments`) ([`cli.rs:182`](../../userland/upstream-src/tokei/src/cli.rs#L182 "comments")), `-t Rust` keeps one language, and `-l` lists the languages `tokei` knows ([`cli.rs:115`](../../userland/upstream-src/tokei/src/cli.rs#L115 "languages")). `-o` writes JSON only. The YAML and CBOR outputs are not built in ([`Cargo.toml:67`](../../userland/upstream-src/tokei/Cargo.toml#L67 "yaml")).

### huniq

`huniq` prints each line of its input once, the first time it sees it ([`main.rs:114`](../../userland/upstream-src/huniq/src/main.rs#L114 "insert")). It reads only the keyboard: it takes no file name, `<` is refused ([`tool_admit.rs:44`](../../userland/nonos_shell/src/tool_admit.rs#L44 "Terminal")), and it cannot follow a `|` ([`tool_admit.rs:33`](../../userland/nonos_shell/src/tool_admit.rs#L33 "plan")). In this release it works on lines you type.

```sh
huniq
```

Not tested in this release beyond the `huniq --version` run of the boot self-test ([`tool_runs.rs:38`](../../src/userspace/init/tool_runs.rs#L38 "huniq")).

Type a line and press `Enter`. A line it has not seen before is printed back, and a repeat is not. Press `Ctrl+C` when you are done. `-c`, `-s` and `-S` count and sort, and print when the input ends: press `Ctrl+D` on an empty line ([`stdin_end.rs:37`](../../userland/capsule_terminal/src/jobs/stdin_end.rs#L37 "end")).

For a file, use the built-ins: `sort -u /home/nonos/names.txt` prints each line once, sorted ([`text.rs:48`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L48 "sort")), and `uniq -c /home/nonos/names.txt` counts runs of the same line ([`text.rs:49`](../../userland/capsule_terminal/src/command/builtin/help_usage/text.rs#L49 "uniq")).

### csview

`csview` draws a CSV file as a table with aligned columns. The first row is the header ([`cli.rs:30`](../../userland/upstream-src/csview/src/cli.rs#L30 "headers")).

```sh
echo tool,version > /home/nonos/tools.csv
echo grex,1.4.6 >> /home/nonos/tools.csv
echo csview,1.3.4 >> /home/nonos/tools.csv
csview /home/nonos/tools.csv
csview -s markdown /home/nonos/tools.csv > /home/nonos/tools.md
```

Not tested in this release beyond the `csview --version` run of the boot self-test ([`tool_runs.rs:35`](../../src/userspace/init/tool_runs.rs#L35 "csview")).

`-H` says there is no header row, `-t` reads tab-separated files ([`cli.rs:38`](../../userland/upstream-src/csview/src/cli.rs#L38 "short")), `-d ';'` sets another separator, and `-n` numbers the rows ([`cli.rs:34`](../../userland/upstream-src/csview/src/cli.rs#L34 "alias")). `-s` picks the border: `none`, `ascii`, `ascii2`, `sharp` (the default, [`cli.rs:46`](../../userland/upstream-src/csview/src/cli.rs#L46 "Sharp")), `rounded`, `reinforced`, `markdown` or `grid` ([`cli.rs:76-84`](../../userland/upstream-src/csview/src/cli.rs#L76-L84 "TableStyle")). The last line above writes a Markdown table, which Files opens in Editor ([`open_with_table.rs:47`](../../userland/capsule_file_manager/src/fm/open_with_table.rs#L47 "md")). There is no pager in this build ([`Cargo.toml:81`](../../userland/upstream-src/csview/Cargo.toml#L81 "default")), so a long table scrolls in the Terminal.

### rg

`rg` prints each line of the files it searches that matches a pattern, with the name of the file and the line number. Give it the pattern and then a file or a folder; a folder is searched through.

```sh
rg TODO /home/nonos/workspace
```

Not run in a boot yet: the boot self-test starts `rg --version` ([`tool_runs.rs:40`](../../src/userspace/init/tool_runs.rs#L40 "rg")), and no boot of that image has been read since `rg` became a tool.

`-i` ignores case, `-w` matches whole words, `-l` prints only the names of the files that match, and `-c` counts the matching lines of each file. Always give a path, as for `tokei`.

### sd

`sd` replaces every match of the first text with the second in the files it is given, and writes each file back. `-F` takes the first text as it is written instead of as a regular expression ([`cli.rs:24-26`](../../userland/upstream-src/sd-1.0.0/src/cli.rs#L24-L26 "fixed-strings")), and `-p` shows the changes and writes nothing ([`cli.rs:18`](../../userland/upstream-src/sd-1.0.0/src/cli.rs#L18 "short")).

```sh
sd -p 'localhost' 'example.org' /home/nonos/workspace/.env
```

Not run in a boot yet: the boot self-test starts `sd --version` ([`tool_runs.rs:41`](../../src/userspace/init/tool_runs.rs#L41 "sd")), and no boot of that image has been read since `sd` became a tool.

Always give the files: with none, `sd` reads the keyboard, as `huniq` does.

## See also

- [Terminal](terminal.md)
- [The desktop](desktop.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [The capsule model](../userland/README.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Capsule isolation](../security/capsule-isolation.md)

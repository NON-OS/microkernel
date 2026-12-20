# Command-line tools: Each tool, with an example

One example per tool, part of [Command-line tools](command-line-tools.md).

Every example below writes its own small file in `/home/nonos` with the built-in `echo` first, so it works on a fresh boot.

### grex

`grex` writes one regular expression, anchored with `^` and `$`, that matches every example string it is given.

```sh
echo 2026-10-05 > /home/nonos/dates.txt
echo 2026-10-06 >> /home/nonos/dates.txt
echo 2026-11-01 >> /home/nonos/dates.txt
grex -f /home/nonos/dates.txt
```

Not tested in this release.

`-d` turns digits into `\d`, `-r` folds repeated parts into quantifiers, and `-i` ignores case. A few examples fit on the line itself, as in `grex cat car cart`.

### dotenv-linter

`dotenv-linter check` reads `.env` files and prints one line for each problem: the file, the line number, the name of the check and a message, then a count of the problems found. The upstream checks include `DuplicatedKey` and `LowercaseKey`.

```sh
echo DB_HOST=localhost > /home/nonos/workspace/.env
echo db_port=5432 >> /home/nonos/workspace/.env
echo DB_HOST=example.org >> /home/nonos/workspace/.env
dotenv-linter check /home/nonos/workspace/.env
```

Not tested in this release.

`fix` rewrites the files and makes a backup first unless you add `--no-backup`. `fix --dry-run` prints the fixed text and saves nothing. `diff` compares the keys of the files you name, and `--plain` turns colours off. The upstream check for newer versions is not built in, since the tools are built without their default features.

### pastel

`pastel` shows, converts and mixes colours. A colour can be a name such as `lightslategray`, a hex code such as `#778899`, or `'rgb(119, 136, 153)'`; quote a colour that holds spaces.

```sh
pastel color lightslategray
pastel format hsl lightslategray
pastel format hex lightslategray > /home/nonos/colour.txt
```

Not tested in this release.

`pastel color` describes a colour, `pastel format` converts it, and `pastel mix red blue` blends two. `pastel list` shows the named colours. Always name the colour on the line: with no colour, and the keyboard as its input, `pastel` stops and says that a colour argument needs to be provided.

### jsonxf

`jsonxf` pretty-prints JSON with a two-space indent, or minimises it with `-m`.

```sh
echo '{"name":"nonos","tools":["grex","tokei"]}' > /home/nonos/tools.json
jsonxf -i /home/nonos/tools.json
jsonxf -m -i /home/nonos/tools.json -o /home/nonos/tools.min.json
```

Not tested in this release.

The second line prints the object over several indented lines. The third writes it back on one line to `/home/nonos/tools.min.json`. `-t` sets another indent, and `-s` takes the JSON from the line instead of a file, as in `jsonxf -s '{"a":1}'`. With neither `-i` nor `-s`, `jsonxf` reads the keyboard.

### tokei

`tokei` counts the lines of code, comments and blank lines in a folder, per language.

```sh
tokei /home/nonos/workspace
tokei -o json /home/nonos/workspace > /home/nonos/lines.json
jsonxf -i /home/nonos/lines.json
```

Not tested in this release.

Always give a path: with none, `tokei` does not count the directory of the Terminal. `--files` lists each file, `-s code` sorts by a column (`files`, `lines`, `blanks`, `code` or `comments`), `-t Rust` keeps one language, and `-l` lists the languages `tokei` knows. `-o` writes JSON only. The YAML and CBOR outputs are not built in.

### huniq

`huniq` prints each line of its input once, the first time it sees it. It reads only the keyboard: it takes no file name, `<` is refused, and it cannot follow a `|`. In this release it works on lines you type.

```sh
huniq
```

Not tested in this release.

Type a line and press `Enter`. A line it has not seen before is printed back, and a repeat is not. Press `Ctrl+C` when you are done. `-c`, `-s` and `-S` count and sort, and print only when the input ends, which keyboard input to a tool never does in this release.

For a file, use the built-ins: `sort -u /home/nonos/names.txt` prints each line once, sorted, and `uniq -c /home/nonos/names.txt` counts runs of the same line.

### csview

`csview` draws a CSV file as a table with aligned columns. The first row is the header.

```sh
echo tool,version > /home/nonos/tools.csv
echo grex,1.4.6 >> /home/nonos/tools.csv
echo csview,1.3.4 >> /home/nonos/tools.csv
csview /home/nonos/tools.csv
csview -s markdown /home/nonos/tools.csv > /home/nonos/tools.md
```

Not tested in this release.

`-H` says there is no header row, `-t` reads tab-separated files, `-d ';'` sets another separator, and `-n` numbers the rows. `-s` picks the border: `none`, `ascii`, `ascii2`, `sharp` (the default), `rounded`, `reinforced`, `markdown` or `grid`. The last line above writes a Markdown table, which Files opens in Editor. There is no pager in this build, so a long table scrolls in the Terminal.

## See also

- [Terminal](terminal.md)
- [The desktop](desktop.md)
- [Files](files.md)
- [Linux programs](linux-programs.md)
- [The capsule model](../userland/README.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Capsule isolation](../security/capsule-isolation.md)

# nonos_shell: the line editor

This page covers the `edit` line editor and `edit::Catalog`, the one place
every name it completes comes from.

## The line editor: `edit`

One editor for the remote nsh session and the local terminal alike. It reads
the bytes a terminal sends and writes the bytes a terminal draws, so it runs
the same over a sealed nsh session as in the grid of a terminal emulator. A host
keeps one `edit::Editor` for as long as its shell lives:

```rust
let mut ed = Editor::new(Caps { utf8: true, colour: Colour::Rgb, cols, rows });
ed.probe_encoding(now, &mut out);           // asks the terminal: UTF-8 or ASCII
// on Event::Probed: ed.set_prompt(prompt); ed.read_line(&cat, &mut out)
for e in ed.feed(&bytes, now, &cat, &mut out) {
    match e {
        Event::Line(line) => { /* run it, then read_line again */ }
        Event::Interrupt | Event::Suspend | Event::EndOfInput => { /* for the running program */ }
        Event::Eof => { /* end */ }
        Event::Probed { .. } => {}
    }
}
ed.tick(now, &cat, &mut out);               // a lone Escape, an unanswered probe
ed.resize(cols, rows, &cat, &mut out);
ed.print_above(job_output, &cat, &mut out); // the line is drawn again below it
ed.detach(); ed.attach(cols, rows, &cat, &mut out);
```

What it gives the person typing:

- a two-line prompt: user and host, the directory (its start given up when
  the row is too narrow), the attestation of the machine when the host knows it,
  the jobs running, and the last exit status when it failed; `╰─Ø` to type
  after, `╰─#` for root; ASCII (`.-`, `'-$`) on a terminal without UTF-8;
- Emacs-style editing: character, word and line moves, cut to either end and
  by word with cuts joined, put back and cycle (`Ctrl-Y`, `Alt-Y`), the last
  word of the previous command (`Alt-.`), swap, case, undo and redo a word at
  a time, `Ctrl-V` for a literal key; the full table is in `edit/keys.rs`;
- commands over several lines: Enter runs a command only when it is whole
  (quotes closed, no trailing `\`, `|`, `&&` or `||`, every block closed) and
  starts another line otherwise; `Alt-Enter` always starts one. The lines are
  joined into the one line the session reads (`edit/join.rs`);
- bracketed paste: pasted text goes in as text, line ends included, and runs
  only on Enter;
- colours as the line is typed, from the shell reading of it
  (`edit/lex.rs`): known and unknown commands, a filter that only works after
  `|`, keywords, flags, quoted text, `$NAME`, operators, redirects, and paths
  the host says exist; brand tokens on 16, 256 and 24-bit colour terminals,
  bold and underline only on a terminal without colour;
- a suggestion after the cursor from the newest matching history entry,
  taken whole with Right or End, a word at a time with Alt-F;
- Up and Down move between the lines of a command, then walk the history
  entries that start with what was typed;
- Tab completion of commands, arguments, paths and `$NAME`, best matches
  first (exact start, then any case, then anywhere in the name), quoted when
  a name needs it; a shared start goes in, then a menu with descriptions or
  a grid, walked with Tab, Shift-Tab and the arrows, scrolled with a line
  saying where;
- Ctrl-R search through the history, Ctrl-S back, with the match marked;
- `read_secret` for a passphrase: nothing shown, kept, cut, undone,
  suggested or completed, and nothing left once it is read or given up;
- resizing, output above the line, detaching and attaching without losing
  the line, its undo steps, a search or a menu;
- any terminal size the client reports, down to one column or one row:
  a glyph wider than the whole row is drawn as a one-cell `?`, and nothing
  is drawn further below the cursor than the screen holds (the rest of the
  line, a suggestion, the search line, the menu), so the editor always knows
  where the cursor stands and can bring it back to the line;
- UTF-8 with wide characters and combining marks (widths from the Unicode
  Character Database, in `edit/width_table.rs`, written by
  `tools/nonos-unicode-width/gen.py`; `gen.py --check` fails when the table
  is not what the Unicode of the running Python gives), or ASCII, decided by
  asking the terminal (`probe_encoding`: one column for `Ø` means UTF-8; no
  answer in 750 ms means ASCII).

### Every name from one place: `edit::Catalog`

Completion, the menu, the colour of a command word and "is this a command"
all read one `Catalog`: the commands with their kind (keyword, builtin,
filter, alias, tool, app, installed app), what a command takes, the entries
of a directory, whether a path exists, the variables. The catalog of a host holds
what it can reach. `edit::SessionCatalog` is that of the headless session: its
names, filters, keywords, aliases and variables, and no files or apps, since
it holds neither. The catalog of the terminal adds its files and the desktop
launchable apps, and the game wraps of the terminal either to hide commands not
yet earned.

# Everyday apps: the Editor

How to write, save, export and close text files in the Editor, and what it refuses.

## Editor

Editor edits text and code. Every file opens in the code view, with line numbers, and with colours when it is code. `Ctrl+M` switches to the page view, which lays the text out on pages under a formatting ribbon, and back again.

To open a file, use any of these. A file that is already open in a tab is brought to the front, not opened twice.

- Click a desktop icon that is neither a folder nor a picture.
- Open a `.txt`, `.md`, `.log`, `.rs`, `.toml`, `.json` or `.html` file in [Files](files.md).
- In Editor, `Ctrl+O` asks for a path, `Ctrl+P` finds a file by part of its name, and `Ctrl+B` shows the file tree of the whole store.
- The Home screen, second on the activity bar at the left, lists every file in the store and the last 8 files this window opened.

The status bar names the language from the extension of the file: Rust, C, C++, Python, JavaScript, TypeScript, Go, Shell, TOML, JSON, YAML, HTML, CSS, Java, Kotlin, Ruby, PHP, Lua or SQL. All of these are coloured by one shared lexer, not a grammar per language: `//`, `#` and `--` comments, `/* */` blocks, strings, numbers and one common set of keywords. Markdown and any other extension are shown as plain text.

### Editor keys

Help, then Keyboard Shortcuts, opens this list as a document. The `editor_proofs` [proof crate](../overview/glossary-peer-list.md#proof-crate) checks it against the key handlers.

| Keys | Action |
|---|---|
| `Ctrl+N`, `Ctrl+W` | New tab, close tab |
| `Ctrl+O`, `Ctrl+P` | Open by path, open by part of the name |
| `Ctrl+S`, `Ctrl+Shift+S` | Save, save as |
| `Ctrl+E` | Export to Markdown, DOCX or PDF |
| `Ctrl+Z`, then `Ctrl+Y` or `Ctrl+Shift+Z` | Undo, then redo |
| `Ctrl+X`, `Ctrl+C`, `Ctrl+V`, `Ctrl+A` | Cut, copy, paste, select all |
| `Ctrl+Backspace` | Delete a word |
| `Ctrl+F`, `Ctrl+H`, `Ctrl+Shift+H` | Find, replace, replace all |
| `Ctrl+G` | Go to a line by number |
| `Ctrl+D`, `Ctrl+Shift+K`, `Ctrl+/` | Duplicate the line, delete the line, comment or uncomment |
| `Tab`, `Shift+Tab` | Indent, dedent |
| `Ctrl+Left`, `Ctrl+Right`, `Ctrl+Home`, `Ctrl+End` | Move by word, or to either end |
| `Ctrl+=`, `Ctrl+-`, `Ctrl+0` | Zoom in, zoom out, reset |
| `Ctrl+M`, `Ctrl+B`, `Ctrl+K` then `T` | Page or code view, file tree, next theme |
| `Ctrl+1`, `Ctrl+2`, `Ctrl+3` | Editor, Home or Settings, in the order of the activity bar; `Esc` on Home or Settings goes back to Editor |
| `Ctrl+Shift+B`, `Ctrl+I`, `Ctrl+U` | Bold, italic, underline |
| `F10`, then the arrows and `Enter` | The menu bar, so every menu row runs from the keyboard, the ones with no key of their own included |

`Esc` closes a prompt or the find bar, and in the text it clears the selection. It never closes the window. While the menu bar or a panel is open it takes every key: `Esc`, or any key it has no use for, closes it. In the Special Character panel `Up` and `Down` move through the characters and `Enter` puts the one held at the caret.

On the Home screen `Down` or `Tab` moves the focus to the next control, the lists, `View all` and then the documents, `Up` or `Shift+Tab` to the one before, and `Enter` acts on it as a click does, so a document opens from the keyboard.

On the Settings screen `Down` or `Tab` moves the focus to the next control, the sections and then their rows, `Up` or `Shift+Tab` to the one before, and `Enter` or `Space` acts on it as a click does.

### Saving and exporting

`Ctrl+S` writes the document to its own path. A new document, or `Ctrl+Shift+S`, asks for a path first. Saving over a different file that already exists asks once more: `a file with that name exists: Enter again replaces it`.

Save writes the text alone. Headings are text, a leading `#`, so they are saved. Bold, italic, underline, strike, colour, font, size and alignment from the ribbon stay beside the text in the window memory, and the status line says so: `saved the text; formatting goes out with Export (.docx, .pdf, .md)`.

`Ctrl+E` exports. Type a path that ends in `.md`, `.docx` or `.pdf`. Any other ending is refused with `export needs .md, .docx or .pdf`. Export writes out the formatting that Save leaves behind, and Markdown as far as Markdown can say it. A finished export says `exported`. Export does not ask before it replaces a file that is already at that path.

Save does not reach the disk. Editor writes into the file store, which holds every file in memory, and it never asks the store to keep one. The Terminal command `keep` cannot keep a file Editor created either, because only the process that created a file may keep it. A file you save in Editor is gone at power off, even on a NONOS installed to a disk. [Files](files.md) says what is kept, and how.

### Closing and deleting

- On a tab with unsaved changes, the first `Ctrl+W` or close says `unsaved changes: close again to discard them, Ctrl+S to save`. A second close discards them.
- The window close button does the same for the whole window: `unsaved changes: close the window again to discard them`.
- `Delete` in the file tree right-click menu acts at once, without asking. On a folder it removes everything inside. There is no trash.

### Editor limits

- A document holds at most 256 KiB.
- A larger file does not open, and no tab opens for it. The status line says `open refused: file is larger than 256 KiB`. A file that is not UTF-8 says `open refused: file is not valid UTF-8`. The open reads one byte past the limit, so a file cut off at 256 KiB is never opened and saved back short.
- Typing that would take a document past 256 KiB does nothing, and the status line says nothing.
- Paste takes at most the first 512 bytes of the clipboard. A longer copy is cut there. A cut that splits a character, or a paste that would take the document past 256 KiB, is refused with `paste rejected`.
- `Ctrl+C` with nothing selected copies the whole document. The clipboard holds at most 64 KiB in one copy and refuses more, and the status line then says `clipboard unavailable`. [Copy and paste](desktop-copy-and-paste.md) says what the clipboard keeps and for how long.
- Undo reaches back at least 400 steps. A run of typing at one place counts as one step.
- The Settings screen has one section, Editing, with two switches: `Highlight the current line` starts on and `Show invisible characters` off. Like the theme and the zoom, they last only as long as the window.

### Editor messages

| Status line | Cause |
|---|---|
| `open failed: file service not reachable` | Editor could not find the file store. |
| `open failed: file could not be read` | The store refused the read. |
| `save failed: file service not reachable` | Editor could not find the file store. |
| `save failed: the file store did not answer; try again` | The store did not answer. |
| `save failed: the file could not be made there; check the folder exists` | The store would not open the file at that path: a missing folder, a folder of that name, a read-only place such as `/capsules`, or no free file slot. |
| `save failed: the file store is full; delete files to make room` | The store ran out of room while writing, at one of the limits listed on [Files](files.md). |

The table lists what a save can reach. Every failure to open the file at a path comes back from the store client as one reason, so a folder of that name says `could not be made there`, not the `a folder has that name` the editor gives. An export that fails says the same things, starting `export failed:`.

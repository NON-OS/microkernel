# capsule_text_editor layout tests

Host tests for the text editor document model and layout
(`capsule_text_editor/src/doc/`), mounted with `#[path]` so they run on the
host as the capsule compiles them. The library holds only the mount and one
shared check, `covered`: every byte of the text of a block is under exactly one
run.

The tests in `tests/` cover blocks and their runs, restyling, line breaking,
measuring with the bundled faces and with the TrueType reader, hit testing,
pagination, the bridge to plain text, and each export: DOCX (with its XML),
Markdown (with inline styles), PDF (with its layout) and the ZIP container.

    cd userland/capsule_text_editor/layout_tests
    cargo test

Its limits: the tests hold the model and layout, not the window of the editor;
the proofs of the window are in `editor_proofs`.

# nonos dev templates

`nonos dev new NAME LANGUAGE` copies one of these folders and writes NAME
where each says `app-name`. Every template is a whole app: it runs, keeps a
file in its own folder, and asks for nothing more. Its `app.manifest` says,
in plain words, what it needs and what it may ask for
(`userland/nonos_dev/src/words.rs` lists every phrase), and
`tests/templates.rs` holds each manifest to the parser `nonos dev` reads it
with.

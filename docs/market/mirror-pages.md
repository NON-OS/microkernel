# The mirror on GitHub Pages

The NØNOS package mirror, `mirror.nonos.software`, is served by GitHub Pages
over plain HTTP. A repository takes no file over 100 MB and a Pages site is
at most 1 GB, so the mirror is seventeen sites, and no file it serves is
larger than a chunk list, a content tar or one 4 MiB chunk
([`pages.py:41`](../../tools/nonos_mirror_folder/pages.py#L41 "FILE_MAX"),
[`pages.py:42`](../../tools/nonos_mirror_folder/pages.py#L42 "SITE_MAX")).

## What a device asks for

- **A chunk list** at `/linux/<measurement>.chunks`
  ([`named.rs:29`](../../userland/capsule_linux/src/linux/install/image/named.rs#L29 "list_path")),
  taken only when its BLAKE3 is the measurement the signed entry pins
  ([`chunks.rs:37`](../../userland/nonos_app_image/src/chunks.rs#L37 "parse")).
- **Each chunk** of the image as a file of its own, named by its BLAKE3, in
  the site of that name's first hex digit: `/files-<h>/<blake3>`
  ([`named.rs:37`](../../userland/capsule_linux/src/linux/install/image/named.rs#L37 "chunk_path")).
  The name is the row the list gives the chunk
  ([`chunks.rs:79`](../../userland/nonos_app_image/src/chunks.rs#L79 "digest")), and the
  installer asks for the whole file ([`span.rs:19`](../../userland/capsule_linux/src/linux/install/image/span.rs#L19 "place"))
  and keeps it only when it is that row
  ([`chunks.rs:84`](../../userland/nonos_app_image/src/chunks.rs#L84 "holds")). The host
  is trusted with nothing: a file that is not its name is asked again or
  refused.
- **A content tar** at `/linux/<blake3>.tar`, held to the pin of the sources
  lock, as before.

A build fetches a pinned source the same way, by its sha256 at
`/files-<h>/<sha256>` ([`__init__.py:115`](../../tools/nonos_source_fetch/__init__.py#L115 "places")).
Every file is asked of the one name `mirror.nonos.software`, over the same
route as before.

## The sites

| Site | Repository | Holds |
|---|---|---|
| `mirror.nonos.software/` | `NON-OS/non-os.github.io`, the organisation's site, with the CNAME | `linux/*.chunks`, `linux/*.tar` |
| `mirror.nonos.software/files-0/` to `/files-f/` | `NON-OS/files-0` to `NON-OS/files-f`, project sites, which Pages serves under the organisation site's name | the chunks and sources whose names start with that digit |

The chunks of every image spread evenly over the sixteen sites, and a chunk
two images share is one file
([`pages.py:75`](../../tools/nonos_mirror_folder/pages.py#L75 "plan")).

## The folder to push

`tools/nonos-mirror-folder --out DIR` lays `DIR/pages/`, one directory for
each repository, from the files of `DIR/linux` that hold their pins
([`main.py:113`](../../tools/nonos_mirror_folder/main.py#L113 "paged")). It
writes no whole image, removes every file no pin names (a `.git` checkout
in a site is kept), and refuses the run when a file is over 100 MB or a
site over 1 GB ([`pages.py:108`](../../tools/nonos_mirror_folder/pages.py#L108 "over")). A pinned
source over 100 MB is left out and named; a build fetches it from upstream.
`--check` holds `DIR/pages` to the pins and the limits and makes nothing
([`pages.py:176`](../../tools/nonos_mirror_folder/pages.py#L176 "problems")). A run with `--only`
leaves `DIR/pages` as it is.

The development relay serves the same paths from its `--content` folder
([`image.py:72`](../../tools/nonos_mirror_relay/image.py#L72 "chunk")), and
`tools/nonos-fetch-reach --only chunks` asks for every chunk where the mirror
serves it, after holding its list to the pin
([`collect.py:102`](../../tools/nonos_fetch_reach/collect.py#L102 "chunks")).

## Publishing it

Pushing is the owner's step. Once, the repository that serves the name
today becomes the organisation's site, and the sixteen file sites are made:

```
gh api -X PATCH repos/NON-OS/nonos-mirror -f name=non-os.github.io
tmp=$(mktemp -d)
git clone --no-checkout https://github.com/NON-OS/non-os.github.io.git "$tmp/site"
mv "$tmp/site/.git" DIR/pages/non-os.github.io/
for h in 0 1 2 3 4 5 6 7 8 9 a b c d e f; do
  gh api orgs/NON-OS/repos -f name=files-$h -F private=false \
    -f description="mirror.nonos.software/files-$h: chunks and sources by digest"
  git -C DIR/pages/files-$h init -b main
  git -C DIR/pages/files-$h remote add origin https://github.com/NON-OS/files-$h.git
done
```

The DNS entry of `mirror.nonos.software` is a CNAME to `non-os.github.io`,
not proxied. Then each release, after `tools/nonos-mirror-folder --out DIR`:

```
for site in non-os.github.io files-0 files-1 files-2 files-3 files-4 files-5 files-6 files-7 \
            files-8 files-9 files-a files-b files-c files-d files-e files-f; do
  git -C DIR/pages/$site add -A
  git -C DIR/pages/$site commit -q -m "Serve the files the release pins" || true
  git -C DIR/pages/$site push -u origin HEAD
done
for h in 0 1 2 3 4 5 6 7 8 9 a b c d e f; do
  gh api -X POST repos/NON-OS/files-$h/pages -f "source[branch]=main" -f "source[path]=/" 2>/dev/null || true
done
tools/nonos-fetch-reach --only chunks
tools/nonos-fetch-reach --only catalogue
```

Pages is turned on once for each file site; the call answers an error once it
is on. Organisation project sites with no domain of their own are served
under the organisation site's name, so a project site of the organisation
other than these moves under `mirror.nonos.software` too.

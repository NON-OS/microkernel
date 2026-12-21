# 0.9.4 rows: website, public source, documentation, films

What the public sees of 0.9.4: the website, the public source series, the
documentation and the films. Each row has one gate. The website and the
public series are pushed only after the release decision.

## Website

| Row | Gate | Area | Status |
|---|---|---|---|
| WEB-1 | every page built from public repositories at pinned commits only | release | open |
| WEB-2 | the leak gate passes over the source range and the built site | release | open |
| WEB-3 | every page text present in 20 locales | release | open |
| WEB-4 | /verify/ reports byte-identical to the command-line verifier on the same release, image and proof | release | open |
| WEB-5 | axe reports no serious or critical violation on any page kind, both themes | release | open |
| WEB-6 | the server template tested on the web server version it deploys to | release | open |
| WEB-7 | the mirror served over https | release | open |
| WEB-8 | pushed only after the release decision | release | open |

## Public source

| Row | Gate | Area | Status |
|---|---|---|---|
| PUB-1 | every commit of the catch-up series signed and passing the public gates | release | open |
| PUB-2 | 0 broken links in the public tree | release | open |
| PUB-3 | grammar of rewritten lines correct in 100% of the sample | release | open |
| PUB-4 | no private text in the public tree or its history | release | open |
| PUB-5 | pushed only after the release decision | release | open |

## Documentation

| Row | Gate | Area | Status |
|---|---|---|---|
| DOC-1 | every code citation under docs/ resolves (`python3 tools/doc_cite/doc_cite.py --report`, [`tools/doc_cite/doc_cite.py:91`](../../../tools/doc_cite/doc_cite.py#L91 "report"), 0 broken) | release | open |
| DOC-2 | the generated reference covers every system call, capsule and shell command | release | open |
| DOC-3 | the install guides tested on QEMU, VirtualBox, VMware, Hyper-V and UTM | release | open |
| DOC-4 | the Docs app ships in the image | release | open |

## Films

| Row | Gate | Area | Status |
|---|---|---|---|
| FILM-1 | every number on screen has a source | release | open |
| FILM-2 | every music track credited with its licence | release | open |
| FILM-3 | every film approved before it is published | release | open |

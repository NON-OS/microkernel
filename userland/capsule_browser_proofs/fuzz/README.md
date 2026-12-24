# capsule_browser_proofs fuzz targets

cargo-fuzz targets for the browser parsers and decoders on input a page or
a server controls. Each never panics and always ends (a hang is a libFuzzer
timeout) and holds the properties its file states at the top. They are
registered in `fuzz/targets.json` under `ci`.

| Target | Input |
|---|---|
| `browser_state` | Any bytes as the state kept across runs; what it reads, written back and read again, writes the same bytes |
| `cookie` | Set-Cookie lines read for a page and a secure page, as a server and as those of a script; no cookie can add a request header |
| `css` | A stylesheet and a style attribute, cascaded over markup from the same input |
| `html` | The document parser, fragments in several contexts and the text-flow reader; every tree is whole |
| `reader` | Any page through reader mode: at most 400 paragraphs of two words or more, a word count that is theirs, a title of at most 80 characters, and no more words than the page shows outside its scripts |
| `http_response` | A server bytes through the response parser, the framing checks and the chunked decoder |
| `media_query` | A media query list from an attribute or an @media prelude at any viewport; min- and max- bounds on width and height only turn on, or off, as the viewport grows |
| `page_image` | An image a page serves through the decode path of the browser: SVG, ICO, JPEG, WebP, PNG, GIF and BMP |
| `url` | Any text as an address: refused, or a URL that writes back as itself, and joins that never panic |
| `omnibox` | Any text in the address bar, edited by any keys: blank does nothing, an address is an http(s) URL that reads as itself (http only for a local or onion host) or a scheme the loader refuses, never `javascript:` loaded; a search reads back exactly with no byte that starts another parameter; the editor stays within `MAX_LEN` on character boundaries |
| `webfont` | WOFF2 and WOFF unwrapping, the face parse, and text measured and drawn in an installed face |
| `gpos` | the GPOS kerning readers over any bytes as a face, held to their lookup and subtable bounds |
| `data_uri` | the data: URI decoder of image and font sources: a payload never decodes past its bound, and any bytes written as a percent-encoded or base64 URI decode back to themselves |
| `glyph_tables` | any bytes as a face, its cmap and glyf drawn through the toolkit glyph path up to 1500 px: a glyph cmap names past the count of the face has no outline, nothing is drawn past the clip, and the glyph cache stays within its budget |

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/capsule_browser_proofs/fuzz
    cargo fuzz run url -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. CI runs each through
`nonos-ci/fuzz-run.sh`.

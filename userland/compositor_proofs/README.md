# compositor_proofs

Host-runnable proofs for the compositor, on the real source included
through `#[path]`: the damage accumulator, the scene table and its submit,
raise and remove steps, the raise rule, the software blitter and the
request protocol (`../compositor/src/state/`, `sw_blitter/`, `protocol/`).

| Tests | What they hold |
|---|---|
| `damage_tests`, `damage_full_tests` | damage coverage is never lost across a merge |
| `damage_edge_tests` | the damage set is empty until damaged and again once drained, which decides whether a frame was drawn; two rectangles whose box costs exactly `SLACK` more fold into one (`state/damage/`) |
| `coalesce_tests` | drained rectangles never touch, never number more than eight, cover every damaged pixel and reach no further than the damage (`state/damage/accumulate.rs`) |
| `bound_tests`, `bound_session_tests` | the damage of a client counts only on its own layers, and in random sessions of drawing, over-damage, moves, resizes and a hostile client, the screen kept by bounded damage equals a full frame (`state/damage_bound.rs`) |
| `scale_damage_tests` | at every scale step and on a smaller screen, a screen kept by damaged rectangles equals the canvas taken onto it afresh |
| `blitter_tests`, `blitter_place_tests`, `upscale_tests`, `upscale_edge_tests` | the blitter never writes outside the destination, and the 2x upscale fills what it should |
| `parse_tests`, `parse_boundary_tests` | every frame through the real header decode: served, or refused with a status and the request it answers |
| `batch_tests` | a frame reaches a wire driver in one FLUSH of up to 15 rectangles, and the rectangles of a refused FLUSH are all damaged again (`frame_pacer/drain_batch.rs`) |
| `backoff_tests` | on GOP, one display name asked a tick, 500 ms apart, the gap doubling each fruitless round up to 30 s (`display/backoff.rs`) |
| `poll_tests` | the poll of a wire driver: a new pid re-primes, a new serial or a stale FLUSH asks SURFACE again, LOST repaints, nothing else acts (`display/poll_rule.rs`) |
| `return_tests`, `return_poll_tests` | back to a display whose device came back only when it ranks above the one driven and its driver is announced under another pid, the better-ranked display left is kept, and after any poll nothing kept ranks at or below the display driven (`display/return_rule.rs`) |
| `heal_tests` | an idle desktop composes nothing; a layer whose surface attaches late is drawn whole, by the idle heal or by any other frame (`state/visible.rs`, `state/visible_drop.rs`) |
| `band_dma_tests` | without an IOMMU the bottom two rows of the band are red across its width, the marks kept, nothing outside the band, only the damaged part drawn; with one the band is as before (`frame_pacer/indicator_band.rs`) |
| `band_session_tests` | through capturers, screenshots, the trusted band held and let go and damage anywhere, the band on screen always equals one drawn whole for what it shows; without the rule a change under part damage is left mixed (`frame_pacer/band_rule.rs`) |
| `head_tests` | the poll of a mirrored output: a new serial or a stale FLUSH asks SURFACE again, LOST repaints, silence waits; up to three heads past output 0 (`display/head_rule.rs`) |
| `mirror_tests` | the screen fitted whole and centred onto another output, nearest pixel, the bars and everything outside the damage untouched (`sw_blitter/resample.rs`) |
| `hint_tests` | NCMP 0x0009 body, and only a service in the HINT_SOURCES of the kernel (empty today) heard (`display/hint_rule.rs`) |
| `raise_tests` | the pid of only the window manager may raise a layer (`state/raise_rule.rs`) |
| `stacking_tests`, `stacking_band_tests`, `stacking_click_tests` | layers draw in raise order inside a band and never leave their band |
| `trusted_tests`, `trusted_notice_tests` | only a trusted source places a layer in the trusted band, its holder is the project of its topmost layer, a raise never lifts a client into it, and the router is told on every change and each second while held (`state/trusted_rule.rs`) |
| `trusted_capture_tests` | a screenshot never holds a pixel of the trusted band, even where a prompt covers a window, nor the cursor, and stops where the canvas or the shot ends (`frame_pacer/canvas_copy.rs`) |
| `srgb_tests`, `cvd_tests`, `cvd_gap_tests`, `colour_tests`, `access_tests` | the sRGB tables round-trip every level; the protan and deutan rows come out as published and every simulation keeps its anchors and is a projection; corrections keep the greys and pull red and green apart for the viewer; contrast rises; the settings parse (`display/srgb_rule.rs`, `cvd_rule.rs`, `cvd_filter.rs`, `colour_rule.rs`, `access_rule.rs`) |
| `look_tests`, `look_ref_tests` | a look over real pixels: greyscale is grey, white and grey kept, and the fixed-point pass within one level of floating point on every channel (`frame_pacer/look.rs`) |
| `lens_tests`, `magnify_tests`, `magnify_damage_tests` | the magnifier centred on what it follows and held inside the canvas; every screen pixel the canvas pixel under its centre; a damaged rectangle redraws exactly what it covers (`display/magnifier_rule.rs`, `sw_blitter/magnify.rs`) |
| `repaint_tests`, `repaint_raise_tests`, `repaint_random_tests`, `repaint_reap_tests`, `repaint_blank_tests` | after every move, raise, open and close, the screen kept current through the reported damage equals the scene composed from scratch |

`frame_model.rs` (read back by `frame_check.rs`, with `frame_util.rs`
layer and generator) is the small paint model the repaint tests compare
against; the shared parts of a split file are in the helper files beside its tests
(the names without `_tests`). What a boot exercises and these do not: the attach cache, the
present paths and the IPC loop.

Run: `cargo test` in this directory. The compositor is described in
[Compositor](../../docs/using/desktop.md).

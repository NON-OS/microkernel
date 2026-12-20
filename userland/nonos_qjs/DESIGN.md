# nonos_qjs: a no_std JavaScript engine for the browser capsule

This crate embeds QuickJS-ng as a freestanding, no_std JavaScript engine and
binds it to the DOM of the browser. It exists because the tree-walk of the browser
interpreter, while good for light dynamic pages, cannot run production framework
bundles: React, Vue and Svelte lean on Symbol, getters and setters, Proxy,
prototypes, typed arrays, precise microtask timing and ES modules, and they are
performance sensitive. Reimplementing all of that as an interpreter is a
multi-year engine project. Embedding a complete engine is not.

The engine question people assume cannot be answered in no_std is answered here:
a full ES2020+ engine compiles, links, and drives the DOM inside a sovereign
capsule, with no libc and no operating system underneath it.

## Layers

```
  page <script>  ->  qjs_run::run_scripts  ->  Engine (this crate)
                                                  |
                          QuickJS-ng core (C, compiled freestanding)
                                                  |
                          C stub layer  +  Rust stub layer
                                                  |
                          Rust global allocator, libm crate, compiler_builtins
```

- `Engine` (src/engine/, split into lifecycle.rs, eval.rs and events.rs) is
  the safe Rust surface: `new()`, `eval()`, `install_dom(host)`,
  `dispatch_event(node, type)`, `flush_timers(now_ms)` and
  `take_navigation()`. Values never cross the
  FFI boundary; only handles and strings do.
- The C core (vendor/) is QuickJS-ng: quickjs.c, libregexp.c, libunicode.c,
  dtoa.c. It is compiled freestanding by build.rs.
- The DOM glue (vendor/dom_bindings.c) and the eval shim (vendor/eval_shim.c)
  wrap the parts of the QuickJS API that are inline in the headers and so cannot
  be called from Rust directly.
- The stub layer supplies the C-ABI symbols the freestanding core references.

## Parts

- [The freestanding build, the stub layer and the fixes](docs/freestanding.md)
- [The DOM bindings and the page executor](docs/dom.md)

## Verification

Every layer is proven on the host, without QEMU, the same way the tree-walk
features were:

- The engine evaluates the full ES2020+ surface (classes, generators, spread,
  destructuring, optional chaining, async, regex, template literals).
- The DOM bindings build a real tree from script, including a framework-style
  `Component(mount, data)` render producing a correct nested list.
- Events fire with closure state preserved across dispatches.
- Inline styles accumulate correctly with camelCase conversion.

The crate compiles for x86_64-nonos-user, links into the browser capsule, and
the archive carries the QuickJS symbols. It also runs on the real kernel: a
startup probe that created a runtime and evaluated an expression ran to
completion on hardware with no fault, which is how the input-termination and
stack-anchor [fixes](docs/freestanding.md#the-freestanding-fixes) were confirmed. The probe has since been retired in
favour of the live render path.

## Honest status and remaining work

The engine is the script executor of the browser: page scripts run through QuickJS,
the engine is retained for event dispatch, and the tree relays out after input.
The engine, the DOM write and query surface, events and inline style are done,
building and running on the kernel. What remains to render an arbitrary React or
Svelte site:

- External `<script src>` files are fetched and run in document order, but
  module scripts run as classic scripts: import graphs are not resolved.
- setTimeout and setInterval live in the prelude, and the browser drives them
  with `flush_timers` on each tick. fetch, XMLHttpRequest and WebSocket are not
  bound, so a script has no network.
- Node identity, so getElementById returns the same object twice.
- WebGL, WebAssembly and Web Workers remain out of scope, so canvas-and-shader
  pages will not fully render.

The ceiling is honest, but the DOM-based majority of the modern web, including
framework single-page apps once their bundle is fed in, is now reachable.

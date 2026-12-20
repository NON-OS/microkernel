# nonos_qjs: the DOM bindings and the page executor

How page scripts reach the document, and how a page is run.

## The DOM bindings

A DOM element is a JS object carrying a hidden `__node` integer, its index in
the host DOM. Every mutating method and property accessor routes through an
`njs_dom_*` callback that the host (the browser capsule) implements over its
real node tree. The host pointer travels as the QuickJS context opaque, so the
callbacks reach the tree without globals.

Bound today:

- document.createElement, getElementById, querySelector, querySelectorAll (the
  last two backed by the css of the browser::select), and document.body.
- element.appendChild, removeChild, setAttribute, getAttribute, innerHTML
  (parsed and grafted with the browser HTML parser).
- element.textContent (get and set), className (get and set), id, tagName.
- element.style.<prop> = <val> through a Proxy set-trap, accumulating into the
  the inline style of node, with camelCase keys converted to kebab-case.
- element.addEventListener and event dispatch: listeners are held with a
  duplicated function reference so they survive between the script run and a
  later UI event; dispatch fires them with an event object and drains the job
  queue.

## The page executor

`qjs_run::run_scripts(dom)` collects a page `<script>` elements, runs them
through QuickJS with the DOM installed, and returns the engine. Because the
engine holds the page listeners and closure state, it is returned rather than
dropped, so later UI events can be dispatched into it. The caller lays the
mutated tree out afterwards, which is the reflow.

The browser wires this in at page commit. `fetch::render_response` now hands
back the parsed DOM alone; the page state homes it in `state.page_dom` and then
`fetch::commit_html` runs its scripts through QuickJS against that stable
address, keeps the engine in `state.engine`, and lays the mutated tree out. The
engine holds a pointer into `page_dom`, which keeps its address for the page
life, so a navigation drops the engine before it replaces the DOM. A click, a
form field edit or a submit dispatches straight into the retained engine and the
page relays out, so a script that mutates the tree in response to input is
reflected on screen. QuickJS is the only script executor of the browser. The earlier
tree-walk interpreter under capsule_browser/src/browser/js is still compiled,
but `World::empty` is an inert companion that no script runs in.

/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0
 *
 * Installing the document object and running the prelude.
 */

void njs_install_dom(JSContext *ctx, void *host) {
    JS_SetContextOpaque(ctx, host);
    JSValue global = JS_GetGlobalObject(ctx);
    JSValue doc = JS_NewObject(ctx);
    JS_SetPropertyStr(ctx, doc, "createElement", JS_NewCFunction(ctx, doc_create_element, "createElement", 1));
    JS_SetPropertyStr(ctx, doc, "createDocumentFragment",
                      JS_NewCFunction(ctx, doc_create_fragment, "createDocumentFragment", 0));
    JS_SetPropertyStr(ctx, doc, "createTextNode", JS_NewCFunction(ctx, doc_create_text, "createTextNode", 1));
    JS_SetPropertyStr(ctx, doc, "getElementById", JS_NewCFunction(ctx, doc_get_by_id, "getElementById", 1));
    JS_SetPropertyStr(ctx, doc, "querySelector", JS_NewCFunction(ctx, doc_query, "querySelector", 1));
    JS_SetPropertyStr(ctx, doc, "querySelectorAll", JS_NewCFunction(ctx, doc_query_all, "querySelectorAll", 1));
    JS_SetPropertyStr(ctx, doc, "addEventListener", JS_NewCFunction(ctx, el_add_listener, "addEventListener", 2));
    JS_SetPropertyStr(ctx, doc, "removeEventListener",
                      JS_NewCFunction(ctx, el_remove_listener, "removeEventListener", 2));
    JS_SetPropertyStr(ctx, doc, "getElementsByTagName",
                      JS_NewCFunction(ctx, doc_by_tag, "getElementsByTagName", 1));
    JS_SetPropertyStr(ctx, doc, "getElementsByClassName",
                      JS_NewCFunction(ctx, doc_by_class, "getElementsByClassName", 1));
    JS_SetPropertyStr(ctx, doc, "body", make_element(ctx, njs_dom_body(host)));
    JS_SetPropertyStr(ctx, doc, "documentElement", make_element(ctx, njs_dom_query(host, "html")));
    JS_SetPropertyStr(ctx, doc, "head", make_element(ctx, njs_dom_query(host, "head")));
    JS_SetPropertyStr(ctx, global, "document", doc);
    /* The page's own address goes on before the prelude runs, because the
     * prelude builds location out of it. */
    install_page_address(ctx, global, host);
    JS_FreeValue(ctx, global);
    njs_enter(JS_GetRuntime(ctx));
    JSValue r = JS_Eval(ctx, PRELUDE, __builtin_strlen(PRELUDE), "<prelude>", JS_EVAL_TYPE_GLOBAL);
    njs_leave();
    JS_FreeValue(ctx, r);
}

/* Let go of every listener `ctx` registered, before the context is freed
 * (Engine's Drop). Left in the table, each would be called on the next
 * page's events as a function of a runtime already gone. */
void njs_dom_forget(JSContext *ctx) {
    for (int i = 0; i < g_lcount; i++) {
        if (!owned(i, ctx)) continue;
        JS_FreeValue(ctx, g_listeners[i].fn);
        g_listeners[i].fn = JS_UNDEFINED;
        g_listeners[i].live = 0;
        g_listeners[i].ctx = NULL;
    }
    while (g_lcount > 0 && !g_listeners[g_lcount - 1].live) g_lcount--;
    /* A navigation or history step this page parked and the browser never
     * took goes with the page (g_parked_by, dom_events.inc). */
    if (g_parked_by == ctx) {
        g_nav[0] = 0;
        g_step = 0;
        g_parked_by = NULL;
    }
}

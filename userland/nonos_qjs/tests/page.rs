// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The real engine with the DOM bindings installed over a host with no
//! tree: the page load events, document.cookie, and the time budget on
//! timers and event listeners.
//!
//! Run with `cargo test --release --features hosted`.

use core::ffi::c_void;
use core::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Instant;

use nonos_qjs::{Dialog, Engine, Key, Limits, Press, Stop, MOD_ALT, MOD_CTRL, MOD_SHIFT};

static START: OnceLock<Instant> = OnceLock::new();
/* The bindings keep one listener table per process, as the browser runs
 * one page per process: the tests here take turns rather than share it. */
static SERIAL: Mutex<()> = Mutex::new(());
fn one_page_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}
static COOKIES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static STYLE_SETS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
static WIDTH: AtomicU32 = AtomicU32::new(1024);
static VALUES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static SCROLL: AtomicU32 = AtomicU32::new(0);
static INTO_VIEW: Mutex<Vec<(i32, i32)>> = Mutex::new(Vec::new());

extern "C" fn clock() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

extern "C" fn wall() -> i64 {
    1_767_225_600_000 + clock() as i64
}

extern "C" {
    fn malloc(n: usize) -> *mut u8;
}

/// A C string the bindings free, as every string a host returns is.
fn owned(s: &str) -> *mut u8 {
    // SAFETY: `p` is checked non-null, and malloc gave it s.len() + 1
    // bytes: the copy and the NUL fill exactly that.
    unsafe {
        let p = malloc(s.len() + 1);
        assert!(!p.is_null(), "malloc");
        core::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len());
        *p.add(s.len()) = 0;
        p
    }
}

/* The host callbacks. The tree is a lone root, node 0, with nothing in it;
 * what these tests drive is the engine around it. */
#[no_mangle]
pub extern "C" fn njs_dom_cookie_get(_h: *mut c_void) -> *mut u8 {
    owned("theme=dark; lang=en")
}
#[no_mangle]
pub extern "C" fn njs_dom_cookie_set(_h: *mut c_void, line: *const u8) {
    // SAFETY: the bindings call this with a NUL-terminated cookie line they
    // keep alive for the call.
    let s = unsafe { core::ffi::CStr::from_ptr(line as *const core::ffi::c_char) };
    COOKIES.lock().expect("lock").push(s.to_string_lossy().into_owned());
}
fn text(p: *const u8) -> String {
    // SAFETY: every caller passes a NUL-terminated string the bindings keep
    // alive for the call.
    let s = unsafe { core::ffi::CStr::from_ptr(p as *const core::ffi::c_char) };
    s.to_string_lossy().into_owned()
}
/* The body is node 0. Its inline style gives display:none, and every write
 * to it is kept, so the style proxy is seen to read and write through the
 * host rather than answer for it. */
#[no_mangle]
pub extern "C" fn njs_dom_body(_h: *mut c_void) -> i32 {
    0
}
#[no_mangle]
pub extern "C" fn njs_dom_get_style(_h: *mut c_void, node: i32, prop: *const u8) -> *mut u8 {
    match (node, text(prop).as_str()) {
        (0, "display") => owned("none"),
        (0, "cssText") => owned("display: none;"),
        _ => owned(""),
    }
}
#[no_mangle]
pub extern "C" fn njs_dom_set_style(_h: *mut c_void, node: i32, prop: *const u8, val: *const u8) {
    assert_eq!(node, 0, "the style written is the body's");
    STYLE_SETS.lock().expect("lock").push((text(prop), text(val)));
}
/* How far the page of the host is scrolled. */
#[no_mangle]
pub extern "C" fn njs_dom_scroll_y(_h: *mut c_void) -> i32 {
    SCROLL.load(Ordering::SeqCst) as i32
}
/* The scrollTo of a script: the host holds the page to 0..=1000 and answers
 * where it is. */
#[no_mangle]
pub extern "C" fn njs_dom_scroll_to(_h: *mut c_void, y: i32) -> i32 {
    let y = y.clamp(0, 1000);
    SCROLL.store(y as u32, Ordering::SeqCst);
    y
}
/* scrollIntoView: which node and which block the host was asked for. */
#[no_mangle]
pub extern "C" fn njs_dom_scroll_into_view(_h: *mut c_void, node: i32, block: i32) -> i32 {
    INTO_VIEW.lock().expect("lock").push((node, block));
    SCROLL.load(Ordering::SeqCst) as i32
}
/* The value of the control comes from the host, not from an attribute. */
#[no_mangle]
pub extern "C" fn njs_dom_get_value(_h: *mut c_void, node: i32) -> *mut u8 {
    owned(if node == 0 { "top" } else { "" })
}
#[no_mangle]
pub extern "C" fn njs_dom_set_value(_h: *mut c_void, node: i32, v: *const u8) {
    assert_eq!(node, 0, "the value written is the body's");
    VALUES.lock().expect("lock").push(text(v));
}
/* The cascade of the host: the body is a block with a red background, and the
 * name asked is echoed for anything else, as the host saw it. */
#[no_mangle]
pub extern "C" fn njs_dom_computed(_h: *mut c_void, node: i32, prop: *const u8) -> *mut u8 {
    assert_eq!(node, 0, "the style read is the body's");
    match text(prop).as_str() {
        "display" => owned("block"),
        "background-color" | "backgroundColor" => owned("rgb(255, 0, 0)"),
        other => owned(&format!("?{other}")),
    }
}
/* The history of the reader: four entries, the second of them shown. */
#[no_mangle]
pub extern "C" fn njs_dom_history(_h: *mut c_void, which: i32) -> i32 {
    if which == 0 {
        4
    } else {
        1
    }
}
/* The measures of the window: the width of the test, 384 tall, at 1.25x. */
#[no_mangle]
pub extern "C" fn njs_dom_window(_h: *mut c_void, which: i32) -> i32 {
    match which {
        0 => WIDTH.load(Ordering::SeqCst) as i32,
        1 => 384,
        2 => 5,
        _ => 0,
    }
}
/* The media judge of the host, for the one query the test asks. */
#[no_mangle]
pub extern "C" fn njs_dom_media_matches(_h: *mut c_void, query: *const u8) -> i32 {
    assert_eq!(text(query), "(min-width: 768px)");
    (WIDTH.load(Ordering::SeqCst) >= 768) as i32
}
#[no_mangle]
pub extern "C" fn njs_dom_base_url(_h: *mut c_void) -> *mut u8 {
    owned("https://page.example/a/b")
}
#[no_mangle]
pub extern "C" fn njs_dom_resolve(_h: *mut c_void, _r: *const u8) -> *mut u8 {
    null_mut()
}
macro_rules! none_str {
    ($($name:ident($($a:ty),*);)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name(_h: *mut c_void $(, _: $a)*) -> *mut u8 { null_mut() }
    )*};
}
macro_rules! int {
    ($v:expr; $($name:ident($($a:ty),*);)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name(_h: *mut c_void $(, _: $a)*) -> i32 { $v }
    )*};
}
macro_rules! nothing {
    ($($name:ident($($a:ty),*);)*) => {$(
        #[no_mangle]
        pub extern "C" fn $name(_h: *mut c_void $(, _: $a)*) {}
    )*};
}
none_str! {
    njs_dom_attr_name_at(i32, i32);
    njs_dom_get_attr(i32, *const u8);
    njs_dom_get_inner_html(i32);
    njs_dom_get_outer_html(i32);
    njs_dom_get_tag(i32);
    njs_dom_get_text(i32);
}
int! { -1;
    njs_dom_child_at(i32, i32);
    njs_dom_clone_node(i32, i32);
    njs_dom_closest(i32, *const u8);
    njs_dom_create_element(*const u8);
    njs_dom_create_fragment();
    njs_dom_create_text(*const u8);
    njs_dom_get_by_id(*const u8);
    njs_dom_last_child(i32);
    njs_dom_next_sibling(i32);
    njs_dom_parent(i32);
    njs_dom_prev_sibling(i32);
    njs_dom_query(*const u8);
    njs_dom_replace_child(i32, i32, i32);
}
int! { 0;
    njs_dom_attr_count(i32);
    njs_dom_box(i32, i32);
    njs_dom_child_count(i32);
    njs_dom_contains(i32, i32);
    njs_dom_has_attr(i32, *const u8);
    njs_dom_matches(i32, *const u8);
    njs_dom_node_kind(i32);
    njs_dom_query_all(*const u8, *mut i32, i32);
}
nothing! {
    njs_dom_append(i32, i32);
    njs_dom_insert_before(i32, i32, i32);
    njs_dom_remove_attr(i32, *const u8);
    njs_dom_remove_child(i32, i32);
    njs_dom_set_attr(i32, *const u8, *const u8);
    njs_dom_set_inner_html(i32, *const u8);
    njs_dom_set_text(i32, *const u8);
}

const BUDGET_MS: u64 = 300;

fn page() -> Engine {
    let limits =
        Limits { memory: 32 * 1024 * 1024, stack: 1024 * 1024, budget_ms: BUDGET_MS, clock, wall };
    let e = Engine::with_limits(limits).expect("an engine");
    let host = Box::leak(Box::new(0u8));
    // SAFETY: no callback here reads the host, so any address will do;
    // this one is leaked, so it outlives the engine.
    unsafe { e.install_dom(host as *mut u8 as *mut c_void) };
    e
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, u64) {
    let at = Instant::now();
    let out = f();
    (out, at.elapsed().as_millis() as u64)
}

/* One test: the stop flag is process wide, as it is in the capsule. */
#[test]
fn a_page_loads_keeps_its_cookies_and_survives_runaway_code() {
    let _turn = one_page_at_a_time();
    let e = page();

    // The load events, in order, with readyState as each listener sees it.
    e.eval(
        "var seen=[];\
         document.addEventListener('DOMContentLoaded',function(){seen.push('dcl:'+document.readyState)});\
         window.addEventListener('load',function(){seen.push('load:'+document.readyState)});\
         seen.push('script:'+document.readyState);",
    );
    assert!(e.advance_ready_state(false));
    assert!(e.advance_ready_state(true));
    assert!(!e.advance_ready_state(true), "load fires once");
    assert_eq!(e.eval("seen.join()"), "script:loading,dcl:interactive,load:complete");

    // document.cookie goes to the host and back.
    assert_eq!(e.eval("document.cookie"), "theme=dark; lang=en");
    e.eval("document.cookie='seen=1; path=/'");
    assert_eq!(COOKIES.lock().expect("lock").as_slice(), ["seen=1; path=/"]);

    // el.style reads what the inline style of the host gives, and writes go to
    // it, as do the CSSStyleDeclaration methods.
    assert_eq!(e.eval("document.body.style.display"), "none");
    assert_eq!(e.eval("document.body.style.color"), "");
    assert_eq!(e.eval("document.body.style.cssText"), "display: none;");
    assert_eq!(e.eval("document.body.style.getPropertyValue('display')"), "none");
    assert_eq!(
        e.eval(
            "var s=document.body.style; s.display = s.display === 'none' ? 'block' : 'none';\
             s.setProperty('margin-top','4px'); s.backgroundColor=null;\
             s.removeProperty('display')"
        ),
        "none",
        "removeProperty answers the value it removed"
    );
    let sets = STYLE_SETS.lock().expect("lock").clone();
    let want =
        [("display", "block"), ("margin-top", "4px"), ("backgroundColor", ""), ("display", "")];
    let want: Vec<(String, String)> =
        want.iter().map(|(p, v)| (p.to_string(), v.to_string())).collect();
    assert_eq!(sets, want);

    // location.href = url and location = url are navigations; a hash is not.
    assert_eq!(e.eval("location.pathname"), "/a/b");
    e.eval("location.href = 'https://page.example/next'");
    assert_eq!(e.take_navigation().as_deref(), Some("https://page.example/next"));
    e.eval("window.location = 'https://page.example/other'");
    assert_eq!(e.take_navigation().as_deref(), Some("https://page.example/other"));
    e.eval("location.hash = 'part'");
    assert_eq!(e.take_navigation(), None, "a new hash stays on the page");
    assert_eq!(e.eval("document.URL"), "https://page.example/a/b#part");

    // history.back() and go(n) are parked for the browser, read once.
    assert_eq!(e.take_history_step(), None);
    e.eval("history.back()");
    assert_eq!(e.take_history_step(), Some(-1));
    assert_eq!(e.take_history_step(), None, "a step is taken once");
    e.eval("history.forward(); history.go(-2)");
    assert_eq!(e.take_history_step(), Some(-2), "the last step asked wins");

    // history.length is the history of the reader as the host keeps it (four
    // entries, the second shown); a push drops what was ahead of it.
    assert_eq!(e.eval("history.length"), "4");
    e.eval("history.pushState({}, '')");
    assert_eq!(e.eval("history.length"), "3", "two kept, and the push");
    e.eval("history.pushState({}, ''); history.replaceState({}, '')");
    assert_eq!(e.eval("history.length"), "4");

    // el.value is the host reading of the control, both ways.
    assert_eq!(e.eval("document.body.value"), "top");
    e.eval("document.body.value = 'new'");
    assert_eq!(VALUES.lock().expect("lock").as_slice(), ["new"]);

    // matchMedia asks the host, every time it is read; a resize tells the
    // lists that are listened to and changed, then window.
    assert_eq!(e.eval("matchMedia('(min-width: 768px)').matches"), "true");
    e.eval(
        "var mq=matchMedia('(min-width: 768px)'), heard=[];\
         mq.addEventListener('change', function(ev){heard.push('change:'+ev.matches)});\
         mq.onchange=function(ev){heard.push('onchange:'+ev.media)};\
         window.addEventListener('resize', function(){heard.push('resize')});",
    );
    WIDTH.store(600, Ordering::SeqCst);
    assert_eq!(e.eval("mq.matches"), "false", "matches is read afresh");
    e.viewport_changed();
    assert_eq!(e.eval("heard.join()"), "change:false,onchange:(min-width: 768px),resize");
    e.viewport_changed();
    assert_eq!(
        e.eval("heard.join()"),
        "change:false,onchange:(min-width: 768px),resize,resize",
        "an answer that did not change is not reported again"
    );

    // The window size and scale come from the host on every read.
    assert_eq!(e.eval("typeof devicePixelRatio"), "number");
    assert_eq!(e.eval("devicePixelRatio"), "1.25");
    assert_eq!(e.eval("innerWidth + 'x' + innerHeight + ' ' + screen.width"), "600x384 600");

    // An interval that never returns is stopped, and then dropped.
    e.eval("var spins=0; setInterval(function(){spins++; while(true){}}, 10);");
    let (ran, took) = timed(|| e.flush_timers(100));
    assert!(ran > 0, "the flush reports that something ran");
    assert!((BUDGET_MS..BUDGET_MS * 4).contains(&took), "stopped near its budget: {took} ms");
    assert_eq!(e.take_stop(), Some(Stop::Time));
    let (_, again) = timed(|| e.flush_timers(1_000));
    assert!(again < BUDGET_MS / 2, "the runaway interval is not run again: {again} ms");
    assert_eq!(e.take_stop(), None);
    assert_eq!(e.eval("spins"), "1");

    // A well-behaved timer still runs afterwards.
    e.eval("var later=0; setTimeout(function(){later=1}, 5);");
    e.flush_timers(2_000);
    assert_eq!(e.eval("later"), "1");

    // A UI event bubbles on past the document to document.on<type> and to
    // window, with the time it happened on it.
    e.eval(
        "var order=[], stamp=-1;\
         document.addEventListener('click', function(ev){order.push('doc'); stamp=ev.timeStamp});\
         document.onclick=function(){order.push('doc.onclick')};\
         window.addEventListener('click', function(ev){order.push('window:'+(ev.currentTarget===window))});\
         window.onclick=function(){order.push('window.onclick')};",
    );
    assert_eq!(e.dispatch_event(0, "click"), 4, "every listener counts as fired");
    assert_eq!(e.eval("order.join()"), "doc,doc.onclick,window:true,window.onclick");
    assert_eq!(e.eval("stamp > 0 && stamp <= performance.now()"), "true", "a real timeStamp");
    e.eval(
        "order=[]; document.addEventListener('input', function(ev){ev.stopPropagation()});\
         window.addEventListener('input', function(){order.push('window')});",
    );
    e.dispatch_event(0, "input");
    assert_eq!(e.eval("order.join()"), "", "a stopped event goes no further");
    assert_eq!(e.eval("new Event('x').timeStamp > 0"), "true");

    // window.scrollY is where the reader scrolled to, a rect is measured
    // from the top of the window, and a scroll is heard on document and window.
    SCROLL.store(120, Ordering::SeqCst);
    assert_eq!(e.eval("scrollY + ',' + pageYOffset + ',' + scrollX"), "120,120,0");
    assert_eq!(e.eval("document.body.getBoundingClientRect().top"), "-120");
    e.eval(
        "var scrolled=[]; document.onscroll=function(ev){scrolled.push('doc:'+(ev.target===document))};\
         window.addEventListener('scroll', function(){scrolled.push('window:'+scrollY)});",
    );
    assert_eq!(e.dispatch_event(-1, "scroll"), 2);
    assert_eq!(e.eval("scrolled.join()"), "doc:true,window:120");

    // scrollTo, scroll and scrollBy move the page through the host, which
    // holds it to what can scroll, and scrollY reads the new place at once.
    assert_eq!(e.eval("scrollTo(0, 300); scrollY"), "300");
    assert_eq!(e.eval("scrollBy(0, -100); scrollY"), "200");
    assert_eq!(e.eval("scrollBy({top: 50, behavior: 'smooth'}); scrollY"), "250");
    assert_eq!(e.eval("scroll({top: 5000}); scrollY"), "1000", "held to the page");
    assert_eq!(e.eval("scrollTo(-20, -20); pageYOffset"), "0");
    assert_eq!(e.eval("scrollTo(0, 40); scrollTo({left: 9}); scrollTo(7); scrollY"), "40");
    assert_eq!(e.eval("scrollTo(0, NaN); scrollY"), "0");
    // scrollIntoView asks the host for the element and where it goes.
    e.eval(
        "var b=document.body; b.scrollIntoView(); b.scrollIntoView(false);\
         b.scrollIntoView({block:'center'}); b.scrollIntoView({block:'nearest'});\
         b.scrollIntoView({behavior:'smooth'}); b.scrollIntoView(true);",
    );
    assert_eq!(
        INTO_VIEW.lock().expect("lock").as_slice(),
        [(0, 0), (0, 2), (0, 1), (0, 3), (0, 0), (0, 0)]
    );

    // A key reaches the element, the document and window with what it is,
    // and a listener that cancels it is heard.
    e.eval(
        "var keys=[]; document.body.addEventListener('keydown', function(ev){\
         keys.push(ev.type+':'+ev.key+':'+ev.code+':'+ev.keyCode+':'+ev.shiftKey+ev.ctrlKey);\
         if(ev.key==='Escape')ev.preventDefault();});\
         window.addEventListener('keydown', function(ev){keys.push('window:'+ev.key)});\
         document.addEventListener('keyup', function(ev){keys.push('up:'+ev.key)});",
    );
    let esc = Key { key: "Escape", code: "Escape", key_code: 27, mods: 0 };
    assert_eq!(e.dispatch_key(0, "keydown", &esc), 2);
    assert!(e.default_prevented(), "the page kept Esc for itself");
    let a = Key { key: "A", code: "KeyA", key_code: 65, mods: MOD_SHIFT | MOD_CTRL };
    e.dispatch_key(0, "keydown", &a);
    assert!(!e.default_prevented());
    e.dispatch_key(0, "keyup", &a);
    assert_eq!(
        e.eval("keys.join()"),
        "keydown:Escape:Escape:27:falsefalse,window:Escape,\
         keydown:A:KeyA:65:truetrue,window:A,up:A"
    );

    // A press carries where it was: in the window, and on the page below
    // what is scrolled away.
    SCROLL.store(50, Ordering::SeqCst);
    e.eval(
        "var at=[]; document.body.onmousedown=function(ev){\
         at.push(ev.type+':'+ev.clientX+','+ev.clientY+':'+ev.pageY+':'+ev.button+ev.buttons)};\
         document.addEventListener('pointerdown', function(ev){\
         at.push(ev.type+':'+ev.pointerType+':'+ev.isPrimary+':'+ev.offsetY)});\
         window.addEventListener('click', function(ev){at.push('click:'+ev.clientX+':'+ev.altKey)});",
    );
    let down = Press { x: 30, y: 40, button: 0, buttons: 1, mods: 0 };
    e.dispatch_press(0, "pointerdown", &down);
    e.dispatch_press(0, "mousedown", &down);
    let click = Press { buttons: 0, mods: MOD_ALT, ..down };
    e.dispatch_press(0, "click", &click);
    assert_eq!(
        e.eval("at.join()"),
        "pointerdown:mouse:true:90,mousedown:30,40:90:01,click:30:true"
    );

    // getComputedStyle asks the host for the style of the element, in either
    // spelling, and answers empty for what is not an element.
    assert_eq!(e.eval("getComputedStyle(document.body).display"), "block");
    assert_eq!(
        e.eval("getComputedStyle(document.body).getPropertyValue('background-color')"),
        "rgb(255, 0, 0)"
    );
    assert_eq!(e.eval("getComputedStyle(document.body).backgroundColor"), "rgb(255, 0, 0)");
    assert_eq!(e.eval("getComputedStyle(document.body)['--gap']"), "?--gap");
    assert_eq!(e.eval("getComputedStyle(null).color + '|' + getComputedStyle({}).display"), "|");
    assert_eq!(e.eval("typeof getComputedStyle(document.body).getPropertyValue"), "function");

    // alert, confirm and prompt answer at once, never yes, and leave what
    // was asked for the browser to say, read once.
    assert_eq!(e.take_dialog(), None);
    assert_eq!(e.eval("String(alert('Saved'))"), "undefined");
    let said = e.take_dialog().expect("the alert");
    assert_eq!((said.kind, said.text.as_str(), said.count), (Dialog::Alert, "Saved", 1));
    assert_eq!(e.take_dialog(), None, "a dialog is said once");
    assert_eq!(e.eval("confirm('Leave this page?')"), "false");
    assert_eq!(e.eval("String(prompt('Your name?', 'Ann'))"), "null");
    let said = e.take_dialog().expect("the prompt");
    assert_eq!((said.kind, said.text.as_str(), said.count), (Dialog::Prompt, "Your name?", 2));
    assert_eq!(e.eval("confirm(); 'went on'"), "went on");
    assert_eq!(e.take_dialog().map(|a| a.text), Some(String::new()));
    // A long message is cut to a whole character.
    e.eval("alert('\u{e9}'.repeat(300))");
    let said = e.take_dialog().expect("the long alert");
    assert_eq!(said.text, "\u{e9}".repeat(255));

    // A listener that never returns is stopped, and the page goes on.
    e.eval("document.addEventListener('click', function(){ while(true){} });");
    let (_, took) = timed(|| e.dispatch_event(0, "click"));
    assert!((BUDGET_MS..BUDGET_MS * 4).contains(&took), "the listener stopped: {took} ms");
    assert_eq!(e.take_stop(), Some(Stop::Time));
    assert_eq!(e.eval("'usable'"), "usable");

    // A promise chain that never ends is stopped too.
    let (out, took) = timed(|| e.eval("(function f(){ Promise.resolve().then(f); })(); 'queued'"));
    assert_eq!(out, "queued");
    assert!((BUDGET_MS..BUDGET_MS * 4).contains(&took), "the job queue stopped: {took} ms");
    assert_eq!(e.take_stop(), Some(Stop::Time));
}

/// A listener belongs to the page whose engine registered it. The browser
/// drops the engine at every navigation and makes a new one in the same
/// process, so a listener left in the bindings' table would be called on
/// the next page, as a function of a runtime already freed.
#[test]
fn a_listener_does_not_outlive_the_engine_that_registered_it() {
    let _turn = one_page_at_a_time();
    {
        let old = page();
        old.eval("document.addEventListener('stale-check', function(){ globalThis.ran = 1 })");
        assert_eq!(old.dispatch_event(0, "stale-check"), 1, "the old page's own listener fires");
    }
    let new = page();
    assert_eq!(
        new.dispatch_event(0, "stale-check"),
        0,
        "the old page's listener fired on the new page"
    );
}

/// A listener that removes itself while it runs, with nothing else holding
/// it, keeps running: its function is held for the length of the call.
#[test]
fn a_listener_that_removes_itself_runs_to_its_end() {
    let _turn = one_page_at_a_time();
    let e = page();
    e.eval(
        "globalThis.after = 0;\
         document.addEventListener('self-remove', function f(){\
           document.removeEventListener('self-remove', f);\
           var junk = []; for (var i = 0; i < 200; i++) junk.push({i: i});\
           globalThis.after = junk.length;\
         });",
    );
    assert_eq!(e.dispatch_event(0, "self-remove"), 1);
    assert_eq!(
        e.eval("String(globalThis.after)"),
        "200",
        "the listener ran on after removing itself"
    );
    assert_eq!(e.dispatch_event(0, "self-remove"), 0, "and is gone");
}

/// Listeners let go by one page do not use up the room of the next page: three
/// pages of 400 are 1,200, past the table 1,024, and every one registers.
#[test]
fn a_dropped_engine_gives_its_listener_slots_back() {
    let _turn = one_page_at_a_time();
    for _ in 0..3 {
        let e = page();
        e.eval(
            "for (var i = 0; i < 400; i++) document.addEventListener('room-check', function(){});",
        );
        assert_eq!(e.dispatch_event(0, "room-check"), 400, "every listener registered");
    }
}

/// A navigation or history step a page parked and the browser never took
/// (it leaves them while the navigation of the reader is pending) goes with
/// that page: the first read of the next page finds nothing.
#[test]
fn a_parked_navigation_does_not_outlive_its_page() {
    let _turn = one_page_at_a_time();
    {
        let old = page();
        old.eval("location.href = 'https://elsewhere.test/'; history.back();");
    }
    let new = page();
    assert_eq!(new.take_navigation(), None, "the old page's address was taken on the new page");
    assert_eq!(
        new.take_history_step(),
        None,
        "the old page's history step was taken on the new page"
    );
}

/// An event type that is not a string throws, as the does of a browser, and
/// registers nothing: a Symbol has no name for the bindings to copy.
#[test]
fn a_listener_type_with_no_string_throws_and_registers_nothing() {
    let _turn = one_page_at_a_time();
    let e = page();
    let got = e.eval(
        "var r = []; try { document.addEventListener(Symbol('t'), function(){}); r.push('none') }\
         catch (x) { r.push(x instanceof TypeError) }\
         try { document.addEventListener({toString(){ throw 7 }}, function(){}); r.push('none') }\
         catch (x) { r.push(x) } r.join(',')",
    );
    assert_eq!(got, "true,7");
}

/* What a page reads of the machine says no more than the requests do, and
 * the same for every NONOS: the agent, platform and languages the headers
 * carry, no referrer, UTC, and a clock in whole milliseconds. */
#[test]
fn a_page_reads_what_the_requests_say_and_nothing_of_the_machine() {
    let _turn = one_page_at_a_time();
    let e = page();
    let req = include_str!("../../capsule_browser/src/browser/http/request.rs");
    let ua = req.split("pub const USER_AGENT: &str =").nth(1).and_then(|s| s.split('"').nth(1));
    assert_eq!(Some(e.eval("navigator.userAgent").as_str()), ua);
    assert!(req.contains("Accept-Language: en-US,en;q=0.5\\r\\n"));
    assert_eq!(e.eval("navigator.language+'|'+navigator.languages.join()"), "en-US|en-US,en");
    assert_eq!(e.eval("navigator.platform"), "Win32", "as the agent string says");
    assert_eq!(e.eval("String(navigator.hardwareConcurrency)"), "2", "one count on every machine");
    assert_eq!(e.eval("typeof document.referrer+':'+document.referrer"), "string:");
    assert_eq!(e.eval("String(new Date(0).getTimezoneOffset())"), "0", "UTC");
    assert_eq!(e.eval("String(performance.now()%100)"), "0", "whole tenths of a second");
    assert_eq!(e.eval("String(Date.now()%100)"), "0", "the wall clock too");
}

/* What a page stores lasts as long as the page: the next page, of the
 * same site or any other, starts with both stores empty, and nothing of
 * them reaches the disk. */
#[test]
fn a_pages_storage_goes_with_the_page() {
    let _turn = one_page_at_a_time();
    let first = page();
    assert_eq!(first.eval("localStorage.setItem('seen','1');sessionStorage.setItem('s','1');localStorage.length+sessionStorage.length"), "2");
    drop(first);
    let next = page();
    assert_eq!(
        next.eval("String(localStorage.getItem('seen'))+','+sessionStorage.length"),
        "null,0"
    );
}

/* Two pages open at once, as two tabs are, each of its own site, share
 * neither store: each engine has its own, and neither reads the other's. */
#[test]
fn two_pages_open_at_once_share_no_storage() {
    let _turn = one_page_at_a_time();
    let (a, b) = (page(), page());
    a.eval("localStorage.setItem('k','from a');sessionStorage.setItem('s','a')");
    b.eval("localStorage.setItem('k','from b')");
    assert_eq!(a.eval("localStorage.getItem('k')+','+sessionStorage.getItem('s')"), "from a,a");
    assert_eq!(b.eval("localStorage.getItem('k')+','+sessionStorage.length"), "from b,0");
    b.eval("localStorage.clear()");
    assert_eq!(a.eval("localStorage.length"), "1", "a clear on one page is that page's");
}

/* The stores are plain objects in the page's own heap: nothing of them
 * goes to the host, so no host path can hand one site's store to another,
 * or keep it past the page. */
#[test]
fn storage_never_reaches_the_host() {
    let _turn = one_page_at_a_time();
    let prelude = include_str!("../vendor/dom_prelude_3.inc");
    let from = prelude.find("\"var mkstore=function(){").expect("the stores");
    let to = from + prelude[from..].find("globalThis.sessionStorage=mkstore();").expect("end");
    let stores = &prelude[from..to];
    assert!(stores.contains("var m={};"), "an object of the page's");
    assert!(!stores.contains("njs_") && !stores.contains("__host"), "{stores}");
    assert_eq!(prelude.matches("mkstore()").count(), 2, "one each, made once");
    let e = page();
    assert_eq!(
        e.eval("typeof indexedDB+','+typeof caches+','+typeof openDatabase"),
        "undefined,undefined,undefined",
        "no other store to share"
    );
}

/* A date reads as Firefox writes it in UTC, with the zone's name. */
#[test]
fn a_date_reads_as_firefox_writes_it_in_utc() {
    let _turn = one_page_at_a_time();
    let e = page();
    let utc = "Thu Jan 01 1970 00:00:00 GMT+0000 (Coordinated Universal Time)";
    assert_eq!(e.eval("new Date(0).toString()"), utc);
    assert_eq!(e.eval("String(new Date(0))"), utc);
    assert_eq!(e.eval("new Date(0)+''"), utc);
    assert_eq!(
        e.eval("new Date(0).toTimeString()"),
        "00:00:00 GMT+0000 (Coordinated Universal Time)"
    );
    assert_eq!(e.eval("String(new Date(NaN))"), "Invalid Date");
    assert_eq!(e.eval("new Date(0).toISOString()"), "1970-01-01T00:00:00.000Z");
    assert_eq!(e.eval("Object.keys(Date.prototype).length"), "0", "nothing enumerable added");
}

/* performance.timeOrigin is the page's start on the wall clock, in Unix
 * milliseconds as in Firefox, so it and performance.now() add up to
 * Date.now() within a tick. */
#[test]
fn the_time_origin_is_the_start_of_the_page_on_the_wall_clock() {
    let _turn = one_page_at_a_time();
    let e = page();
    let origin: f64 = e.eval("String(performance.timeOrigin)").parse().expect("a number");
    assert!(origin >= 1_767_225_600_000.0, "{origin}: Unix milliseconds");
    assert_eq!(origin % 100.0, 0.0, "{origin}: a whole tick");
    let gap: f64 = e
        .eval("String(Date.now()-(performance.timeOrigin+performance.now()))")
        .parse()
        .expect("a number");
    assert!(gap.abs() <= 100.0, "{gap} ms between the two clocks");
    assert_eq!(e.eval("typeof performance.now"), "function");
}

/* A page has no way to learn an address of this machine: there is no
 * WebRTC to gather candidates with, no network API at all, and nothing in
 * the bindings answers with an address. */
#[test]
fn a_page_has_no_way_to_learn_an_address_of_this_machine() {
    let _turn = one_page_at_a_time();
    let e = page();
    for api in [
        "RTCPeerConnection",
        "webkitRTCPeerConnection",
        "mozRTCPeerConnection",
        "RTCDataChannel",
        "RTCIceCandidate",
        "WebSocket",
        "XMLHttpRequest",
        "fetch",
        "EventSource",
    ] {
        assert_eq!(e.eval(&format!("typeof globalThis.{api}")), "undefined", "{api}");
    }
    assert_eq!(e.eval("typeof (navigator.mediaDevices||{}).getUserMedia"), "undefined");
    assert_eq!(e.eval("typeof navigator.connection"), "undefined");
    let walk = String::from(
        "(function(){var out=[],seen=[];function walk(o,d){if(d>3||!o||seen.indexOf(o)>=0)return;",
    ) + "seen.push(o);for(var k in o){var v;try{v=o[k];}catch(x){continue;}"
            + "if(typeof v==='string'&&/\\b\\d{1,3}(\\.\\d{1,3}){3}\\b|[0-9a-f]{1,4}(:[0-9a-f]{0,4}){4,}/i.test(v))out.push(k+'='+v);"
            + "else if(typeof v==='object')walk(v,d+1);}}walk(navigator,0);walk(document,0);"
            + "walk(location,0);walk(screen,0);return out.join();})()";
    assert_eq!(e.eval(&walk), "", "an address read from a page global");
}

/* What a page can ask of the machine is the agent's few fixed fields and
 * the window's size, and nothing else: no plugin, battery, memory, touch,
 * canvas, audio or font list to tell one NONOS from another. A field or
 * an API added to what a page sees fails here until it is chosen. */
#[test]
fn a_page_sees_no_surface_beyond_the_fixed_fields_and_the_window() {
    let _turn = one_page_at_a_time();
    let e = page();
    let names = |o: &str| e.eval(&format!("Object.getOwnPropertyNames({o}).sort().join()"));
    assert_eq!(
        names("navigator"),
        "appVersion,cookieEnabled,hardwareConcurrency,language,languages,platform,product,userAgent,vendor"
    );
    assert_eq!(names("screen"), "availHeight,availWidth,colorDepth,height,pixelDepth,width");
    assert_eq!(
        e.eval("screen.width+'x'+screen.height"),
        e.eval("innerWidth+'x'+innerHeight"),
        "the window, not the display"
    );
    let none = [
        "navigator.plugins",
        "navigator.mimeTypes",
        "navigator.deviceMemory",
        "navigator.getBattery",
        "navigator.maxTouchPoints",
        "navigator.oscpu",
        "navigator.buildID",
        "navigator.doNotTrack",
        "navigator.webdriver",
        "navigator.gpu",
        "navigator.keyboard",
        "navigator.storage",
        "navigator.permissions",
        "navigator.serviceWorker",
        "navigator.getGamepads",
        "navigator.userAgentData",
        "document.fonts",
        "globalThis.FontFace",
        "globalThis.Intl",
        "globalThis.HTMLCanvasElement",
        "globalThis.OffscreenCanvas",
        "globalThis.CanvasRenderingContext2D",
        "globalThis.WebGLRenderingContext",
        "globalThis.AudioContext",
        "globalThis.OfflineAudioContext",
        "globalThis.webkitAudioContext",
        "globalThis.speechSynthesis",
        "globalThis.Notification",
        "globalThis.indexedDB",
        "globalThis.caches",
        "globalThis.crypto",
    ];
    let mut seen = Vec::new();
    for api in none {
        if e.eval(&format!("typeof {api}")) != "undefined" {
            seen.push(api);
        }
    }
    assert!(seen.is_empty(), "a page can read: {seen:?}");
    /* An element here is a node of the browser's tree, so the prelude is
     * where a canvas to draw on and read back would be bound: it is not. */
    for part in [
        include_str!("../vendor/dom_prelude.inc"),
        include_str!("../vendor/dom_prelude_1.inc"),
        include_str!("../vendor/dom_prelude_2.inc"),
        include_str!("../vendor/dom_prelude_3.inc"),
    ] {
        for word in ["getContext", "toDataURL", "getImageData", "measureText", "toBlob"] {
            assert!(!part.contains(word), "the prelude binds {word}");
        }
    }
}

/* The bindings keep one listener table, one entry depth and one budget
 * deadline per process. A test that makes an engine without its turn runs
 * beside another and moves those under it, which is how the listener test
 * above failed one run in fifteen; so every test here takes its turn first. */
#[test]
fn every_test_here_takes_its_turn_first() {
    let _turn = one_page_at_a_time();
    let src = include_str!("page.rs");
    let mut tests = 0;
    for part in src.split("#[test]\nfn ").skip(1) {
        let name = part.split('(').next().unwrap_or("");
        let first = part.lines().nth(1).unwrap_or("").trim();
        assert_eq!(first, "let _turn = one_page_at_a_time();", "{name}");
        tests += 1;
    }
    assert!(tests >= 9, "{tests} tests found");
}

/* What an engine holds, as its allocator counts it: one with the DOM
 * bindings and nothing run costs a tab little, what a page builds shows
 * in the count as it is built, and the count never passes the limit. */
#[test]
fn what_a_page_engine_holds() {
    let _turn = one_page_at_a_time();
    const MIB: usize = 1024 * 1024;
    let e = page();
    let base = e.heap_used();
    e.eval("var a = []; for (var i = 0; i < 1000; i++) a.push({i: i, s: 'x' + i});");
    let small = e.heap_used();
    e.eval("var b = []; for (var i = 0; i < 100000; i++) b.push({i: i, s: 'y' + i});");
    let big = e.heap_used();
    e.eval("var t = 'z'.repeat(4 * 1024 * 1024);");
    let text = e.heap_used();
    println!("ENGINE base {base}, 1k objects {small}, 100k objects {big}, a 4 MiB string {text}");
    assert!(0 < base && base < MIB, "an engine with nothing run: {base}");
    assert!(base < small && small < big, "{base} {small} {big}");
    assert!(text >= big + 4 * MIB, "the string is counted: {big} then {text}");
    assert!(text <= 32 * MIB, "under the engine's limit: {text}");
}

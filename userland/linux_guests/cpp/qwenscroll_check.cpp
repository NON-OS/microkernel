/*
 * qwenscroll_check: a host check that qwenchat's conversation scrolls
 * (qwenui_scroll.cpp, qwenwl_wheel.cpp). ui_from holds `back` in range,
 * a history a resize left shorter than `back` included; Up, Down, Page
 * Up/Down, Home, End and the wheel move it by their steps, clamped at both
 * ends, and no other key does. Over a socketpair standing in for the
 * display: the server's Linux key codes arrive as the scroll keys, Up
 * repeats when held and Home does not; a vertical axis_value120 becomes
 * a wheel Key, 120 a notch, with a part notch kept until it is whole or
 * the pointer leaves, and the axis after it in the frame not counted
 * again; an axis alone counts 15 units a notch and a smaller step as one;
 * a horizontal axis and the pointer's other events make none. A scrolled
 * view is presented whole and draws nothing over the input box. Built and
 * run on the host by
 * `make nonos-mk-qwenscroll-check NONOS_LINUX_GUESTS=1 NONOS_QWEN=1`
 * (QwenWindow.mk); exits 0 when every check holds, else names each that
 * does not.
 */
#include "qwenui.h"
#include "qwenwl_ids.h"
#include "qwenwl_keys.h"

#include <cstdio>
#include <cstring>
#include <fcntl.h>
#include <sys/socket.h>
#include <unistd.h>

static int bad = 0;
static void expect(bool ok, const char *what) {
    if (!ok) printf("qwenscroll_check: %s\n", what), bad = 1;
}

/* One event from the display's side: object, opcode, words. */
static void tell(int display, uint32_t object, uint16_t op, std::vector<uint32_t> words) {
    std::vector<uint32_t> m = {object, (uint32_t)((8 + words.size() * 4) << 16) | op};
    m.insert(m.end(), words.begin(), words.end());
    if (write(display, m.data(), m.size() * 4) != (ssize_t)(m.size() * 4)) perror("write");
}

/* The keys wl_poll makes of what the display told since the last call. */
static std::vector<Key> heard(Wl &w) {
    std::vector<Key> keys;
    wl_poll(w, keys);
    return keys;
}

static bool one(const std::vector<Key> &k, uint32_t code, int32_t wheel) {
    return k.size() == 1 && k[0].code == code && k[0].wheel == wheel;
}

/* A wheel step as the server sends it at wl_seat 8: value120, axis, frame. */
static void step(int display, uint32_t axis, int32_t v120, int32_t units) {
    tell(display, PTR, 9, {axis, (uint32_t)v120});
    tell(display, PTR, 4, {1, axis, (uint32_t)units});
    tell(display, PTR, 5, {});
}

static std::vector<uint8_t> words(std::vector<uint32_t> w) {
    std::vector<uint8_t> b(w.size() * 4);
    memcpy(b.data(), w.data(), b.size());
    return b;
}

/* `back` after key `k` from `from` is `to`, and the key was taken. */
static bool moves(const Wl &w, View &v, size_t from, Key k, size_t to) {
    v.back = from;
    return ui_scroll_key(w, v, k) && v.back == to;
}

/* Every wl_surface.damage the client sent since the last call is the whole buffer. */
static bool whole(int display, const Wl &w) {
    std::vector<uint8_t> bytes;
    uint8_t buf[4096];
    for (ssize_t n; (n = read(display, buf, sizeof buf)) > 0;) bytes.insert(bytes.end(), buf, buf + n);
    int damages = 0;
    for (size_t at = 0; at + 8 <= bytes.size();) {
        uint32_t object, word, r[4];
        memcpy(&object, &bytes[at], 4), memcpy(&word, &bytes[at + 4], 4);
        const size_t size = word >> 16;
        if (size < 8 || at + size > bytes.size()) return false;
        if (object == SURF && (word & 0xFFFF) == 2 && size == 24) {
            memcpy(r, &bytes[at + 8], 16), damages++;
            if (r[0] || r[1] || r[2] != (uint32_t)w.w || r[3] != (uint32_t)w.h) return false;
        }
        at += size;
    }
    return damages == 1;
}

static std::vector<uint32_t> rows(const Wl &w, int y, int h) {
    return std::vector<uint32_t>(w.px + (size_t)y * w.w, w.px + (size_t)(y + h) * w.w);
}

int main() {
    expect(ui_from(5, 19, 0) == 0 && ui_from(19, 19, 7) == 0 && ui_from(0, 19, 0) == 0, "a short chat scrolls");
    expect(ui_from(100, 19, 0) == 81 && ui_from(100, 19, 10) == 71, "back does not count up from the newest");
    expect(ui_from(100, 19, 81) == 0 && ui_from(100, 19, 500) == 0 && ui_from(100, 60, 50) == 0, "past the top");
    expect(ui_from(100, 0, 0) == 100 && ui_from(100, 0, 30) == 70, "no rows does not hold back in range");

    int pair[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, pair) != 0) return puts("qwenscroll_check: no socketpair"), 1;
    fcntl(pair[0], F_SETFL, O_NONBLOCK), fcntl(pair[1], F_SETFL, O_NONBLOCK);
    const int display = pair[1];
    Wl w;
    w.fd = pair[0], w.w = w.own_w = 880, w.h = w.own_h = 560, w.pool = POOL, w.buf = BUF, w.configured = true;
    if (!wl_buffer(w, w.w, w.h, w.pool, w.buf, w.px, w.memfd)) return puts("qwenscroll_check: no buffer"), 1;
    View v;
    for (int i = 0; i < 60; i++) v.said.push_back({i % 2 == 0, "line " + std::to_string(i)});
    const size_t fit = ui_fit(w), max = ui_lines(w, v).size() - fit, page = fit - 1;
    expect(fit > 2 && max > 3 * page, "the conversation does not overflow the window");
    expect(moves(w, v, 0, {KEY_UP}, 1) && moves(w, v, max, {KEY_UP}, max), "Up");
    expect(moves(w, v, 5, {KEY_DOWN}, 4) && moves(w, v, 0, {KEY_DOWN}, 0), "Down");
    expect(moves(w, v, 0, {KEY_PAGE_UP}, page) && moves(w, v, max - 1, {KEY_PAGE_UP}, max), "Page Up");
    expect(moves(w, v, max, {KEY_PAGE_DOWN}, max - page) && moves(w, v, 2, {KEY_PAGE_DOWN}, 0), "Page Down");
    expect(moves(w, v, 0, {KEY_HOME}, max) && moves(w, v, max, {KEY_END}, 0), "Home or End");
    expect(moves(w, v, 10, {0, 1}, 7) && moves(w, v, 4, {0, 2}, 0), "the wheel toward the newest");
    expect(moves(w, v, 0, {0, -1}, 3) && moves(w, v, max - 1, {0, -4}, max), "the wheel toward the oldest");
    for (uint32_t code : {(uint32_t)'a', 0x0Du, 0x08u, 0x1Bu, 0u})
        expect(!moves(w, v, 5, {code}, 5) && v.back == 5, "a key that does not scroll moved back");

    /* The keyboard: Linux key codes as the scroll keys, Up held repeats, Home does not. */
    tell(display, KBD, 5, {25, 600});
    const uint32_t codes[] = {103, 108, 104, 109, 102, 107};
    const uint32_t want[] = {KEY_UP, KEY_DOWN, KEY_PAGE_UP, KEY_PAGE_DOWN, KEY_HOME, KEY_END};
    for (int i = 0; i < 6; i++) {
        tell(display, KBD, 3, {1, 0, codes[i], 1}), tell(display, KBD, 3, {2, 0, codes[i], 0});
        expect(one(heard(w), want[i], 0), "a Linux scroll key is not its scroll key");
    }
    std::vector<Key> keys;
    wl_key(w, words({3, 0, 103, 1}), keys, 0);
    wl_repeat(w, keys, 620);
    expect(keys.size() == 2 && keys[1].code == KEY_UP, "a held Up does not repeat");
    keys.clear(), wl_key(w, words({4, 0, 102, 1}), keys, 0);
    wl_repeat(w, keys, 2000);
    expect(keys.size() == 1 && keys[0].code == KEY_HOME, "a held Home repeats");
    w.held = 0;

    /* The wheel on the wire. */
    step(display, 0, 3 * 120, 3 * 15 * 256);
    expect(one(heard(w), 0, 3), "three notches down are not three, once");
    step(display, 0, -2 * 120, -2 * 15 * 256);
    expect(one(heard(w), 0, -2), "two notches up are not two, once");
    step(display, 0, 60, 7 * 256);
    expect(heard(w).empty(), "half a notch scrolls");
    step(display, 0, 60, 7 * 256);
    expect(one(heard(w), 0, 1), "two halves are not a notch");
    step(display, 0, 60, 7 * 256), step(display, 0, -60, -7 * 256);
    expect(heard(w).empty(), "a half turned back scrolls");
    step(display, 0, 60, 7 * 256), tell(display, PTR, 1, {5, SURF}), step(display, 0, 60, 7 * 256);
    expect(heard(w).empty(), "a leave keeps a part notch");
    tell(display, PTR, 1, {6, SURF});
    tell(display, PTR, 4, {1, 0, 2 * 15 * 256}), tell(display, PTR, 5, {});
    expect(one(heard(w), 0, 2), "an axis alone is not 15 units a notch");
    tell(display, PTR, 4, {1, 0, 5}), tell(display, PTR, 5, {});
    expect(one(heard(w), 0, 1), "a sub-notch axis is not one notch");
    tell(display, PTR, 4, {1, 0, (uint32_t)-5}), tell(display, PTR, 5, {});
    expect(one(heard(w), 0, -1), "a sub-notch axis up is not one notch");
    step(display, 1, 120, 15 * 256), tell(display, PTR, 4, {1, 0, 0}), tell(display, PTR, 5, {});
    expect(heard(w).empty(), "a horizontal axis or an axis of 0 scrolls");
    tell(display, PTR, 0, {1, SURF, 0, 0}), tell(display, PTR, 2, {1, 0, 0});
    tell(display, PTR, 3, {1, 1, 0x110, 1});
    tell(display, PTR, 6, {0}), tell(display, PTR, 5, {});
    expect(heard(w).empty(), "a pointer enter, motion, button, source or frame is a key");

    /* What is shown. */
    ui_show(w, v);
    whole(display, w);
    const int by = ui_box_y(w);
    const std::vector<uint32_t> box = rows(w, by, w.h - by);
    v.back = max;
    ui_show(w, v);
    expect(whole(display, w), "a scroll is not presented whole");
    expect(rows(w, by, w.h - by) == box, "a scrolled view drew over the input box");
    return bad ? 1 : (puts("qwenscroll_check: ok"), 0);
}

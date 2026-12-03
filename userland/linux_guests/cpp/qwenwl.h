/*
 * qwenwl: the few Wayland requests qwenchat's window needs, spoken on the
 * wire with no library: a toplevel, one shared-memory buffer it paints
 * into, the keyboard, and the pointer for its wheel. The personality's
 * display server answers them; it copies the buffer on every commit, so
 * one buffer is enough.
 */
#pragma once
#include <cstdint>
#include <string>
#include <vector>

struct Wl {
    int fd = -1;
    std::vector<uint8_t> rx;
    uint32_t *px = nullptr;
    int w = 0, h = 0;
    bool closed = false;
    bool configured = false;
    /* The pool and buffer the pixels are in now, and the memfd behind them. */
    uint32_t pool = 0, buf = 0;
    int memfd = -1;
    /* The size the window opened at, taken back on a configure of 0 by 0. */
    int own_w = 0, own_h = 0;
    /* The size the last toplevel configure named, taken when it is acked. */
    int want_w = 0, want_h = 0;
    /* Pixels at a new size, not drawn yet: the caller draws and presents. */
    bool resized = false;
    /* Presents sent, and whether one showed the whole frame at this
     * buffer's size: rows alone (wl_present_rows) only once one has. */
    uint32_t presents = 0;
    bool whole_shown = false;
    /* The keyboard (qwenwl_keys.cpp): xkb's held and locked modifiers, the
     * key held for repeating and when it next types, and the server's rate
     * a second and delay in ms. */
    uint32_t depressed = 0, locked = 0, held = 0;
    long long next_ms = 0;
    int rate = 0, delay_ms = 0;
    /* The wheel (qwenwl_wheel.cpp): 120ths of a notch not yet a whole one,
     * and whether this frame's axis_value120 already told the vertical step. */
    int wheel120 = 0;
    bool wheel_told = false;
};

/* One request under construction: object, opcode, then arguments. */
struct Req {
    std::vector<uint8_t> b;
    uint16_t op;
    Req(uint32_t object, uint16_t opcode);
    Req &u32(uint32_t v);
    Req &str(const std::string &s);
};

/* A key the user typed: the character, or 0x0D Enter, 0x08 Backspace, 0x1B Escape,
 * or one of the keys that move through the conversation below. A turn of
 * the wheel is a Key of code 0, which no key takes, and its notches. */
struct Key {
    uint32_t code;
    int32_t wheel = 0; /* notches, Wayland's sign: positive toward the newest */
};
/* Up, Down, Home, End, Page Up and Page Down as NONOS key codes, which no
 * character takes; hand-synced with userland/app_skeleton/src/input/keys.rs. */
static const uint32_t KEY_UP = 0x1201, KEY_DOWN = 0x1202, KEY_HOME = 0x1205, KEY_END = 0x1206;
static const uint32_t KEY_PAGE_UP = 0x1207, KEY_PAGE_DOWN = 0x1208;

bool wl_send(Wl &w, Req &r);
bool wl_send_fd(Wl &w, Req &r, int fd);
/* The next whole event, or false when none is queued (or the socket died). */
bool wl_event(Wl &w, uint32_t &object, uint16_t &op, std::vector<uint8_t> &body);
uint32_t wl_word(const std::vector<uint8_t> &body, size_t at);

bool wl_open(Wl &w, int width, int height, const char *title);
/* A pool and buffer of `width` by `height` under ids `pool` and `buf`. */
bool wl_buffer(Wl &w, int width, int height, uint32_t pool, uint32_t buf, uint32_t *&px, int &memfd);
/*
 * The pixels moved to a buffer of `width` by `height` (the other id pair),
 * the old pair destroyed, and `resized` set. False, keeping the old buffer,
 * when there is no memory for the new one.
 */
bool wl_resize(Wl &w, int width, int height);
/* Answer pings and configures; append keys typed and repeated. False once closed. */
bool wl_poll(Wl &w, std::vector<Key> &keys);
void wl_present(Wl &w);
/*
 * Rows [y, y + h) presented alone, clipped to the buffer: the buffer holds
 * the whole frame and the server keeps what it was shown of the rest. The
 * whole frame instead while none was shown at this buffer's size.
 */
void wl_present_rows(Wl &w, int y, int h);
/*
 * Take the window down in order: the surface unmapped (a null buffer
 * committed), then the toplevel, its xdg surface and the surface destroyed,
 * then the buffer and its pool, and only then the connection closed and the
 * pixels unmapped. Nothing the compositor holds outlives what it refers to.
 */
void wl_close(Wl &w);

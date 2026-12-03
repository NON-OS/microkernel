/*
 * qwenwl: the pointer's wheel as Keys of notches. A pointer at wl_seat 8
 * is told each step as axis_value120, 120 a notch, then as axis, its
 * distance in 24.8 fixed point, then a frame. The 120ths are kept until
 * they make a whole notch, so a wheel finer than a notch adds up, and the
 * axis that follows in the same frame is not counted again. An axis with
 * no axis_value120 before it counts 15 units a notch, as the display
 * server and libinput send one, and a smaller step as one notch. Only the
 * vertical axis scrolls the conversation.
 */
#include "qwenwl_keys.h"

static const uint32_t VERTICAL = 0;
static const int32_t NOTCH_120 = 120, NOTCH_UNITS = 15 << 8;

/* wl_pointer.axis_value120: axis, value120. */
void wl_axis_value120(Wl &w, const std::vector<uint8_t> &body, std::vector<Key> &keys) {
    if (wl_word(body, 0) != VERTICAL) return;
    const int32_t v = (int32_t)wl_word(body, 4);
    w.wheel_told = true;
    if (v == 0) return;
    /* A turn the other way starts afresh. */
    if (w.wheel120 && (w.wheel120 < 0) != (v < 0)) w.wheel120 = 0;
    w.wheel120 += v;
    const int32_t notches = w.wheel120 / NOTCH_120;
    w.wheel120 -= notches * NOTCH_120;
    if (notches) keys.push_back(Key{0, notches});
}

/* wl_pointer.axis: time, axis, value. */
void wl_axis(Wl &w, const std::vector<uint8_t> &body, std::vector<Key> &keys) {
    const int32_t v = (int32_t)wl_word(body, 8);
    if (wl_word(body, 4) != VERTICAL || v == 0 || w.wheel_told) return;
    const int32_t notches = v / NOTCH_UNITS;
    keys.push_back(Key{0, notches ? notches : v > 0 ? 1 : -1});
}

/* A frame ends the step; a leave also drops a part notch. */
void wl_wheel_end(Wl &w, bool left) {
    w.wheel_told = false;
    if (left) w.wheel120 = 0;
}

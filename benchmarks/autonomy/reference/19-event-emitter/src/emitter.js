'use strict';

class EventEmitter {
  constructor() {
    this._events = new Map();
  }

  _add(event, listener, once) {
    if (typeof listener !== 'function') throw new TypeError('listener must be a function');
    if (!this._events.has(event)) this._events.set(event, []);
    const entry = { listener, once };
    this._events.get(event).push(entry);
    return () => this._removeEntry(event, entry);
  }

  _removeEntry(event, entry) {
    const list = this._events.get(event);
    if (!list) return;
    const i = list.indexOf(entry);
    if (i !== -1) list.splice(i, 1);
  }

  on(event, listener) {
    return this._add(event, listener, false);
  }

  once(event, listener) {
    return this._add(event, listener, true);
  }

  off(event, listener) {
    const list = this._events.get(event);
    if (!list) return;
    const i = list.findIndex((e) => e.listener === listener);
    if (i !== -1) list.splice(i, 1);
  }

  emit(event, ...args) {
    const list = this._events.get(event);
    if (!list || list.length === 0) {
      if (event === 'error') throw args[0];
      return 0;
    }
    const snapshot = list.slice();
    for (const entry of snapshot) {
      if (entry.once) this._removeEntry(event, entry);
      entry.listener(...args);
    }
    return snapshot.length;
  }

  listenerCount(event) {
    const list = this._events.get(event);
    return list ? list.length : 0;
  }
}

module.exports = { EventEmitter };

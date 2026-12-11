'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { EventEmitter } = require('../../src/emitter.js');

test('on and emit in order with args', () => {
  const e = new EventEmitter();
  const calls = [];
  e.on('x', (a, b) => calls.push(['first', a, b]));
  e.on('x', (a, b) => calls.push(['second', a, b]));
  assert.equal(e.emit('x', 1, 2), 2);
  assert.deepEqual(calls, [['first', 1, 2], ['second', 1, 2]]);
  assert.equal(e.emit('nothing'), 0);
});

test('unsubscribe function and off', () => {
  const e = new EventEmitter();
  let n = 0;
  const f = () => n++;
  const unsub = e.on('a', f);
  e.on('a', f);
  assert.equal(e.listenerCount('a'), 2);
  unsub();
  assert.equal(e.listenerCount('a'), 1);
  e.off('a', f);
  assert.equal(e.listenerCount('a'), 0);
  e.off('a', f);
  e.off('missing', f);
  assert.equal(e.emit('a'), 0);
  assert.equal(n, 0);
});

test('once fires only once', () => {
  const e = new EventEmitter();
  const got = [];
  e.once('o', (v) => got.push(v));
  assert.equal(e.listenerCount('o'), 1);
  assert.equal(e.emit('o', 'a'), 1);
  assert.equal(e.emit('o', 'b'), 0);
  assert.deepEqual(got, ['a']);
  assert.equal(e.listenerCount('o'), 0);
});

test('changes during emit do not affect current emit', () => {
  const e = new EventEmitter();
  const calls = [];
  const second = () => calls.push('second');
  e.on('z', () => {
    calls.push('first');
    e.off('z', second);
    e.on('z', () => calls.push('late'));
  });
  e.on('z', second);
  assert.equal(e.emit('z'), 2);
  assert.deepEqual(calls, ['first', 'second']);
  calls.length = 0;
  e.emit('z');
  assert.deepEqual(calls.slice(0, 2), ['first', 'late']);
});

test('non-function listener throws TypeError', () => {
  const e = new EventEmitter();
  assert.throws(() => e.on('a', 'nope'), TypeError);
  assert.throws(() => e.once('a', null), TypeError);
  assert.equal(e.listenerCount('a'), 0);
});

test('unhandled error event throws the error', () => {
  const e = new EventEmitter();
  const err = new Error('boom');
  assert.throws(() => e.emit('error', err), (x) => x === err);
  let seen = null;
  e.on('error', (x) => { seen = x; });
  assert.equal(e.emit('error', err), 1);
  assert.equal(seen, err);
});

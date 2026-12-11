'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { deepEqual } = require('../../src/deepEqual.js');

test('primitives use SameValueZero without coercion', () => {
  assert.equal(deepEqual(1, 1), true);
  assert.equal(deepEqual('a', 'a'), true);
  assert.equal(deepEqual(NaN, NaN), true);
  assert.equal(deepEqual(0, -0), true);
  assert.equal(deepEqual(1, '1'), false);
  assert.equal(deepEqual(null, undefined), false);
  assert.equal(deepEqual(null, {}), false);
});

test('nested objects and arrays', () => {
  assert.equal(deepEqual({ a: [1, { b: 2 }], c: 'x' }, { c: 'x', a: [1, { b: 2 }] }), true);
  assert.equal(deepEqual({ a: [1, { b: 2 }] }, { a: [1, { b: 3 }] }), false);
  assert.equal(deepEqual([1, 2], [1, 2, 3]), false);
  assert.equal(deepEqual({ a: 1 }, { a: 1, b: undefined }), false);
  assert.equal(deepEqual([], {}), false);
  assert.equal(deepEqual({ 0: 'a', length: 1 }, ['a']), false);
});

test('prototype must match', () => {
  class P { constructor() { this.x = 1; } }
  assert.equal(deepEqual(new P(), { x: 1 }), false);
  assert.equal(deepEqual(new P(), new P()), true);
});

test('dates', () => {
  assert.equal(deepEqual(new Date(1000), new Date(1000)), true);
  assert.equal(deepEqual(new Date(1000), new Date(2000)), false);
  assert.equal(deepEqual({ d: new Date(5) }, { d: new Date(5) }), true);
});

test('maps and sets', () => {
  assert.equal(deepEqual(new Map([['a', { v: 1 }], [1, [2]]]), new Map([[1, [2]], ['a', { v: 1 }]])), true);
  assert.equal(deepEqual(new Map([['a', 1]]), new Map([['a', 2]])), false);
  assert.equal(deepEqual(new Map([['a', 1]]), new Map([['b', 1]])), false);
  assert.equal(deepEqual(new Set([1, 2, NaN]), new Set([NaN, 2, 1])), true);
  assert.equal(deepEqual(new Set([1, 2]), new Set([1, 3])), false);
  assert.equal(deepEqual(new Set([1]), new Map([[1, 1]])), false);
});

test('functions only equal when identical', () => {
  const f = () => 1;
  assert.equal(deepEqual(f, f), true);
  assert.equal(deepEqual(f, () => 1), false);
  assert.equal(deepEqual({ f }, { f }), true);
});

test('cyclic structures', () => {
  const a = { name: 'n' }; a.self = a;
  const b = { name: 'n' }; b.self = b;
  assert.equal(deepEqual(a, b), true);
  const c = { name: 'm' }; c.self = c;
  assert.equal(deepEqual(a, c), false);
  const x = [1]; x.push(x);
  const y = [1]; y.push(y);
  assert.equal(deepEqual(x, y), true);
});

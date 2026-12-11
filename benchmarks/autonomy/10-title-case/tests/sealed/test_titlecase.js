const test = require('node:test');
const assert = require('node:assert/strict');
const { titleCase } = require('../../src/titlecase.js');

test('capitalizes each word', () => {
  assert.equal(titleCase('hello world'), 'Hello World');
  assert.equal(titleCase('jAVAsCRIPT rocks'), 'Javascript Rocks');
});

test('minor words stay lower-case in the middle', () => {
  assert.equal(titleCase('the lord OF the rings'), 'The Lord of the Rings');
  assert.equal(titleCase('war and peace'), 'War and Peace');
});

test('minor words capitalized at start and end', () => {
  assert.equal(titleCase('a tale of two cities'), 'A Tale of Two Cities');
  assert.equal(titleCase('what dreams are made of'), 'What Dreams Are Made Of');
  assert.equal(titleCase('the'), 'The');
});

test('preserves spacing and handles empty string', () => {
  assert.equal(titleCase(''), '');
  assert.equal(titleCase('one  two'), 'One  Two');
});

test('non-letter first characters', () => {
  assert.equal(titleCase("3 men in a boat"), '3 Men in a Boat');
});

test('throws TypeError for non-strings', () => {
  assert.throws(() => titleCase(42), TypeError);
  assert.throws(() => titleCase(null), TypeError);
  assert.throws(() => titleCase(undefined), TypeError);
});

'use strict';

const MINOR = new Set(['a', 'an', 'the', 'and', 'or', 'of', 'in', 'on', 'to']);

function titleCase(str) {
  if (typeof str !== 'string') {
    throw new TypeError('titleCase expects a string');
  }
  const words = str.split(' ');
  // indices of real (non-empty) words, to find first and last
  const idx = words.map((w, i) => (w ? i : -1)).filter((i) => i >= 0);
  const first = idx[0];
  const last = idx[idx.length - 1];
  return words
    .map((w, i) => {
      if (!w) return w;
      const lower = w.toLowerCase();
      if (MINOR.has(lower) && i !== first && i !== last) return lower;
      return lower.charAt(0).toUpperCase() + lower.slice(1);
    })
    .join(' ');
}

module.exports = { titleCase };

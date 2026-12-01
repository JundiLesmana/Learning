/* Utilitas RNG deterministik (seeded) + generator array acak.
   Murni, tanpa DOM. Jalan di browser (global SortRng) dan Node (module.exports). */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.SortRng = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  // mulberry32: PRNG 32-bit cepat & deterministik dari satu seed integer.
  function mulberry32(seed) {
    var a = (seed == null ? 1 : seed) >>> 0;
    return function () {
      a |= 0;
      a = (a + 0x6d2b79f5) | 0;
      var t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  // Array acak deterministik. opts: {min, max}. Default min=10,max=99.
  function randomArray(n, seed, opts) {
    opts = opts || {};
    var min = opts.min != null ? opts.min : 10;
    var max = opts.max != null ? opts.max : 99;
    var rnd = mulberry32(seed);
    var out = [];
    for (var i = 0; i < n; i++) out.push(min + Math.floor(rnd() * (max - min + 1)));
    return out;
  }

  // Acak bilangan bulat di [lo,hi] inklusif dari generator rnd.
  function randInt(rnd, lo, hi) {
    return lo + Math.floor(rnd() * (hi - lo + 1));
  }

  return { mulberry32: mulberry32, randomArray: randomArray, randInt: randInt };
});
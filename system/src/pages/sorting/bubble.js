/* Mesin langkah Bubble Sort — FUNGSI MURNI, tanpa DOM.
   Mirror logika halaman bubble_sorting.rs, ditambah ids (deteksi stabilitas).
   buildSteps(input, opts) -> { steps, result, resultIds, comparisons, swaps,
                                 stable, pseudocode, n }
   opts.direction: 'asc' (default) | 'desc'. */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.BubbleEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE = [
    'for i = 0 to n-2:',
    '  swapped = false',
    '  for j = 0 to n-i-2:',
    '    if A[j] > A[j+1]:',
    '      swap A[j], A[j+1]; swapped = true',
    '  if not swapped: break',
    'return A'
  ];

  function buildSteps(input, opts) {
    opts = opts || {};
    var desc = opts.direction === 'desc';
    var n = input.length;
    var values = input.slice();
    var ids = [];
    for (var k = 0; k < n; k++) ids.push(k);
    var steps = [];
    var comparisons = 0, swaps = 0;

    function snap(type, extra) {
      var s = {
        type: type, arr: values.slice(), ids: ids.slice(),
        i: -1, j: -1, sortedCount: n, comparisons: comparisons, swaps: swaps,
        pass: 0, activeLine: -1, swapPair: null, comparePair: null, msg: ''
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    snap('init', { activeLine: 0, msg: 'Array awal: [' + values.join(', ') + ']' });
    if (n <= 1) {
      snap('done', { sortedCount: n, activeLine: 6, msg: n === 0 ? 'Array kosong.' : 'Satu elemen, sudah terurut.' });
      return finish(steps, values, ids, comparisons, swaps);
    }

    for (var i = 0; i < n - 1; i++) {
      var swapped = false;
      for (var j = 0; j < n - i - 1; j++) {
        comparisons++;
        var cond = desc ? (values[j] < values[j + 1]) : (values[j] > values[j + 1]);
        snap('compare', {
          i: i, j: j, sortedCount: n - i, pass: i + 1, activeLine: 3, comparePair: [j, j + 1],
          msg: 'Pass ' + (i + 1) + ': bandingkan ' + values[j] + ' (indeks ' + j + ') dan ' +
            values[j + 1] + ' (indeks ' + (j + 1) + ')? ' + (cond ? 'ya, tukar' : 'tidak') + '.'
        });
        if (cond) {
          var oi = values[j], oj = values[j + 1];
          var t = values[j]; values[j] = values[j + 1]; values[j + 1] = t;
          var ti = ids[j]; ids[j] = ids[j + 1]; ids[j + 1] = ti;
          swaps++; swapped = true;
          snap('swap', {
            i: i, j: j, sortedCount: n - i, pass: i + 1, activeLine: 4, swapPair: [j, j + 1],
            msg: 'Tukar A[' + j + ']=' + oi + ' dengan A[' + (j + 1) + ']=' + oj + '.'
          });
        }
      }
      snap('pass_done', {
        i: i, j: -1, sortedCount: n - i - 1, pass: i + 1, activeLine: 5,
        msg: 'Pass ' + (i + 1) + ' selesai. Elemen ' + (desc ? 'terkecil' : 'terbesar') +
          ' (' + values[n - i - 1] + ') di posisi benar.'
      });
      if (!swapped) {
        snap('done', { sortedCount: 0, activeLine: 6, msg: 'Tidak ada pertukaran. Array sudah terurut: [' + values.join(', ') + '].' });
        return finish(steps, values, ids, comparisons, swaps);
      }
    }
    snap('done', { sortedCount: n, activeLine: 6, msg: 'Selesai. Array terurut: [' + values.join(', ') + '].' });
    return finish(steps, values, ids, comparisons, swaps);
  }

  function finish(steps, values, ids, comparisons, swaps) {
    var stable = isStable(values, ids);
    return { steps: steps, result: values.slice(), resultIds: ids.slice(), comparisons: comparisons, swaps: swaps, stable: stable, pseudocode: PSEUDOCODE, n: values.length };
  }

  function isStable(values, ids) {
    var groups = {}, k;
    for (k = 0; k < values.length; k++) { var key = String(values[k]); (groups[key] = groups[key] || []).push(ids[k]); }
    for (var g in groups) {
      if (!groups.hasOwnProperty(g)) continue;
      var arr = groups[g];
      for (var m = 1; m < arr.length; m++) if (arr[m] < arr[m - 1]) return false;
    }
    return true;
  }

  return { buildSteps: buildSteps, PSEUDOCODE: PSEUDOCODE };
});
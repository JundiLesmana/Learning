/* Mesin langkah Insertion Sort — FUNGSI MURNI, tanpa DOM.
   Mirror logika halaman insert_sorting.rs, ditambah ids (deteksi stabilitas).
   "swaps" = jumlah pergeseran/penulisan elemen (biaya tulis).
   buildSteps(input, opts) -> { steps, result, resultIds, comparisons, swaps,
                                 stable, pseudocode, n }
   opts.direction: 'asc' (default) | 'desc'. */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.InsertionEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE = [
    'for i = 1 to n-1:',
    '  key = A[i]',
    '  j = i - 1',
    '  while j >= 0 and A[j] > key:',
    '    A[j+1] = A[j]; j--',
    '  A[j+1] = key',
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
        i: -1, j: -1, key: -1, sortedCount: 0, comparisons: comparisons, swaps: swaps,
        pass: 0, activeLine: -1, swapPair: null, comparePair: null, msg: ''
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    snap('init', { activeLine: 0, sortedCount: n, msg: 'Array awal: [' + values.join(', ') + ']' });
    if (n <= 1) {
      snap('done', { sortedCount: n, activeLine: 6, msg: n === 0 ? 'Array kosong.' : 'Satu elemen, sudah terurut.' });
      return finish(steps, values, ids, comparisons, swaps);
    }

    for (var i = 1; i < n; i++) {
      var key = values[i];
      var keyId = ids[i];
      snap('key', { i: i, key: i, sortedCount: i, pass: i, activeLine: 1, msg: 'Ambil key = ' + key + ' (indeks ' + i + ').' });
      var j = i - 1;
      while (j >= 0) {
        comparisons++;
        var cond = desc ? (values[j] < key) : (values[j] > key);
        snap('compare', {
          i: i, key: i, j: j, sortedCount: i, pass: i, activeLine: 3, comparePair: [j, i],
          msg: 'Bandingkan ' + values[j] + ' (indeks ' + j + ') ' + (desc ? '<' : '>') + ' key ' + key + '? ' + (cond ? 'ya, geser' : 'tidak, berhenti') + '.'
        });
        if (!cond) break;
        values[j + 1] = values[j]; ids[j + 1] = ids[j];
        swaps++;
        snap('shift', {
          i: i, key: j + 1, j: j, sortedCount: i, pass: i, activeLine: 4, swapPair: [j, j + 1],
          msg: 'Geser ' + values[j] + ' ke kanan (indeks ' + (j + 1) + ').'
        });
        j--;
      }
      values[j + 1] = key; ids[j + 1] = keyId;
      snap('insert', { i: i, key: j + 1, j: -1, sortedCount: i + 1, pass: i, activeLine: 5, msg: 'Sisipkan key = ' + key + ' pada indeks ' + (j + 1) + '.' });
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
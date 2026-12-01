/* Mesin langkah Selection Sort — FUNGSI MURNI, tanpa DOM.
   buildSteps(input, opts) -> { steps, result, resultIds, comparisons, swaps,
                                 unstable, pseudocode, n }
   Setiap step adalah snapshot lengkap (array + pointer + penghitung) sehingga
   Step Maju/Mundur cukup mengindeks array steps. UI hanya memutar ulang.
   opts.direction: 'asc' (default) | 'desc'. */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.SelectionEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE = [
    'for i = 0 to n-2:',
    '  min = i',
    '  for j = i+1 to n-1:',
    '    if A[j] < A[min]:',
    '      min = j',
    '  if min != i:',
    '    swap A[i], A[min]',
    'return A'
  ];

  function buildSteps(input, opts) {
    opts = opts || {};
    var desc = opts.direction === 'desc';
    var n = input.length;
    var values = input.slice();
    var ids = [];
    for (var k = 0; k < n; k++) ids.push(k); // indeks asal untuk deteksi stabilitas
    var steps = [];
    var comparisons = 0;
    var swaps = 0;

    function snap(type, extra) {
      var s = {
        type: type,
        arr: values.slice(),
        ids: ids.slice(),
        i: -1, j: -1, min: -1,
        sortedCount: 0,
        comparisons: comparisons,
        swaps: swaps,
        pass: 0,
        activeLine: -1,
        swapPair: null,
        comparePair: null,
        msg: ''
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    snap('init', { activeLine: 0, msg: 'Array awal: [' + values.join(', ') + ']' });

    if (n <= 1) {
      snap('done', {
        sortedCount: n, activeLine: 7,
        msg: n === 0
          ? 'Array kosong, tidak ada yang perlu diurutkan.'
          : 'Hanya satu elemen, sudah terurut: [' + values.join(', ') + ']'
      });
      return finish(steps, values, ids, comparisons, swaps);
    }

    for (var i = 0; i < n - 1; i++) {
      var min = i;
      snap('pass_start', {
        i: i, min: min, sortedCount: i, pass: i + 1, activeLine: 1,
        msg: 'Putaran ' + (i + 1) + ': mulai, ' + (desc ? 'maksimum' : 'minimum') +
          ' sementara = ' + values[i] + ' (indeks ' + i + ').'
      });

      for (var j = i + 1; j < n; j++) {
        comparisons++;
        var a = values[j];
        var b = values[min];
        var cond = desc ? (a > b) : (a < b);
        snap('compare', {
          i: i, j: j, min: min, sortedCount: i, pass: i + 1, activeLine: 3,
          comparePair: [j, min],
          msg: 'Putaran ' + (i + 1) + ': bandingkan ' + a + ' (indeks ' + j + ') ' +
            (desc ? '>' : '<') + ' ' + b + ' (indeks ' + min + ')? ' + (cond ? 'ya' : 'tidak') + '.'
        });
        if (cond) {
          min = j;
          snap('new_min', {
            i: i, j: j, min: min, sortedCount: i, pass: i + 1, activeLine: 4,
            msg: '  ' + (desc ? 'maksimum' : 'minimum') + ' baru = ' + values[min] +
              ' (indeks ' + min + ').'
          });
        }
      }

      if (min !== i) {
        var oldI = values[i];
        var oldMin = values[min];
        var tmp = values[i]; values[i] = values[min]; values[min] = tmp;
        var tid = ids[i]; ids[i] = ids[min]; ids[min] = tid;
        swaps++;
        snap('swap', {
          i: i, j: -1, min: min, sortedCount: i, pass: i + 1, activeLine: 6,
          swapPair: [i, min],
          msg: 'Tukar A[' + i + ']=' + oldI + ' dengan A[' + min + ']=' + oldMin + '.'
        });
      }

      snap('pass_done', {
        i: i, j: -1, min: -1, sortedCount: i + 1, pass: i + 1, activeLine: 6,
        msg: 'Putaran ' + (i + 1) + ' selesai. Elemen ' + (desc ? 'terbesar' : 'terkecil') +
          ' (' + values[i] + ') sudah di posisi benar (indeks ' + i + ').'
      });
    }

    snap('done', {
      sortedCount: n, activeLine: 7,
      msg: 'Selesai. Array terurut ' + (desc ? 'menurun' : 'menaik') + ': [' + values.join(', ') + ']'
    });

    return finish(steps, values, ids, comparisons, swaps);
  }

  function finish(steps, values, ids, comparisons, swaps) {
    // Deteksi ketidakstabilan: pada kelompok nilai sama, indeks asal harus naik.
    var unstable = false;
    var groups = {};
    var k;
    for (k = 0; k < values.length; k++) {
      var key = String(values[k]);
      (groups[key] = groups[key] || []).push(ids[k]);
    }
    for (var g in groups) {
      if (!groups.hasOwnProperty(g)) continue;
      var arr = groups[g];
      for (var m = 1; m < arr.length; m++) {
        if (arr[m] < arr[m - 1]) { unstable = true; break; }
      }
      if (unstable) break;
    }
    return {
      steps: steps,
      result: values.slice(),
      resultIds: ids.slice(),
      comparisons: comparisons,
      swaps: swaps,
      unstable: unstable,
      pseudocode: PSEUDOCODE,
      n: values.length
    };
  }

  return { buildSteps: buildSteps, PSEUDOCODE: PSEUDOCODE };
});
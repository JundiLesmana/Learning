/* Mesin langkah Quick Sort — FUNGSI MURNI, tanpa DOM.
   buildSteps(input, opts) -> { steps, result, comparisons, swaps, callCount,
                                 maxDepth, tree, pseudocode, n }
   opts:
     direction: 'asc' (default) | 'desc'
     scheme:    'lomuto' (default) | 'hoare'
     pivot:     'last' (default) | 'first' | 'middle' | 'median' | 'random'
     seed:      integer untuk pivot 'random' (deterministik)
   Setiap step adalah snapshot lengkap (array, pointer, call stack, pohon aktif)
   sehingga Step Maju/Mundur cukup mengindeks array steps. */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.QuickEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE = [
    'quickSort(A, lo, hi):',
    '  if lo >= hi: return',
    '  p = partition(A, lo, hi)',
    '  quickSort(A, lo, p-1)',
    '  quickSort(A, p+1, hi)',
    'partition(A, lo, hi):',
    '  pivot = pilihPivot(A, lo, hi)',
    '  i = lo - 1',
    '  for j = lo to hi-1:',
    '    if A[j] < pivot: i++; swap A[i], A[j]',
    '  swap A[i+1], A[hi]; return i+1'
  ];

  function buildSteps(input, opts) {
    opts = opts || {};
    var desc = opts.direction === 'desc';
    var scheme = opts.scheme === 'hoare' ? 'hoare' : 'lomuto';
    var pivot = opts.pivot || 'last';
    var seed = (opts.seed == null ? 12345 : opts.seed) >>> 0;

    var n = input.length;
    var values = input.slice();
    var ids = [];
    for (var k = 0; k < n; k++) ids.push(k);
    var final = []; // true bila elemen sudah di posisi akhir (pivot Lomuto)
    for (k = 0; k < n; k++) final.push(false);

    var steps = [];
    var comparisons = 0;
    var swaps = 0;
    var callCount = 0;
    var maxDepth = 0;
    var tree = [];
    var nodeSeq = 0;
    var callStack = [];
    var currentParent = null;
    var curPivotVal = null; // nilai pivot aktif (untuk pewarnaan < / >= pivot di UI)

    // RNG deterministik lokal (mirror mulberry32) agar tidak bergantung file lain.
    var rngState = seed;
    function rnd() {
      rngState |= 0; rngState = (rngState + 0x6d2b79f5) | 0;
      var t = Math.imul(rngState ^ (rngState >>> 15), 1 | rngState);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    }

    function snap(type, extra) {
      var s = {
        type: type,
        arr: values.slice(),
        ids: ids.slice(),
        final: final.slice(),
        lo: -1, hi: -2, i: -1, j: -1, pivot: -1,
        pivotVal: curPivotVal,
        depth: 0,
        nodeCount: tree.length,
        comparisons: comparisons,
        swaps: swaps,
        callCount: callCount,
        maxDepth: maxDepth,
        activeNode: -1,
        callStack: callStack.map(function (c) { return { lo: c.lo, hi: c.hi, id: c.id }; }),
        activeLine: -1,
        swapPair: null,
        comparePair: null,
        msg: ''
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    function swap(a, b) {
      var t = values[a]; values[a] = values[b]; values[b] = t;
      var ti = ids[a]; ids[a] = ids[b]; ids[b] = ti;
      swaps++;
    }

    function choosePivotIndex(lo, hi) {
      if (pivot === 'first') return lo;
      if (pivot === 'middle') return (lo + hi) >> 1;
      if (pivot === 'random') return lo + Math.floor(rnd() * (hi - lo + 1));
      if (pivot === 'median') {
        var mid = (lo + hi) >> 1;
        var a = values[lo], b = values[mid], c = values[hi];
        // indeks dari nilai median
        if ((a <= b && b <= c) || (c <= b && b <= a)) return mid;
        if ((b <= a && a <= c) || (c <= a && a <= b)) return lo;
        return hi;
      }
      return hi; // 'last'
    }

    function partition(lo, hi, depth, node) {
      if (scheme === 'lomuto') return partitionLomuto(lo, hi, depth, node);
      return partitionHoare(lo, hi, depth, node);
    }

    function partitionLomuto(lo, hi, depth, node) {
      var pi = choosePivotIndex(lo, hi);
      if (pi !== hi) {
        var oldPi = values[pi], oldHi = values[hi];
        swap(pi, hi);
        snap('swap', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 7,
          swapPair: [pi, hi],
          msg: 'Pindahkan pivot ' + oldHi + ' ke ujung kanan: tukar A[' + pi + ']=' +
            oldPi + ' dengan A[' + hi + ']=' + oldHi + '.'
        });
      }
      var pivotVal = values[hi];
      curPivotVal = pivotVal;
      node.pivot = pivotVal;
      snap('pivot', {
        lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: hi, activeLine: 7,
        msg: 'Sub-array [' + values.slice(lo, hi + 1).join(', ') + '], pivot = ' +
          pivotVal + ' (elemen terakhir).'
      });

      var i = lo - 1;
      for (var j = lo; j < hi; j++) {
        comparisons++;
        var cond = desc ? (values[j] > pivotVal) : (values[j] < pivotVal);
        snap('compare', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: hi, i: i, j: j,
          activeLine: 9, comparePair: [j, hi],
          msg: 'Bandingkan ' + values[j] + ' (indeks ' + j + ') ' + (desc ? '>' : '<') +
            ' pivot ' + pivotVal + '? ' + (cond ? 'ya' : 'tidak') + '.'
        });
        if (cond) {
          i++;
          if (i !== j) {
            var oi = values[i], oj = values[j];
            swap(i, j);
            snap('swap', {
              lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: hi, i: i, j: j,
              activeLine: 9, swapPair: [i, j],
              msg: '  ' + oj + ' ' + (desc ? '>' : '<') + ' pivot: tukar A[' + i + ']=' +
                oi + ' dengan A[' + j + ']=' + oj + '.'
            });
          } else {
            snap('place', {
              lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: hi, i: i, j: j,
              activeLine: 9,
              msg: '  ' + values[j] + ' sudah di posisi benar (indeks ' + i + ').'
            });
          }
        }
      }

      var oldA = values[i + 1], oldB = values[hi];
      swap(i + 1, hi);
      final[i + 1] = true;
      node.pivotIndex = i + 1;
      snap('pivot_done', {
        lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: i + 1, i: i, activeLine: 11,
        swapPair: [i + 1, hi],
        msg: 'Pivot ' + pivotVal + ' menempati posisi akhirnya di indeks ' + (i + 1) +
          ' (tukar A[' + (i + 1) + ']=' + oldA + ' dengan A[' + hi + ']=' + oldB + ').'
      });
      return i + 1;
    }

    function partitionHoare(lo, hi, depth, node) {
      // Pilih pivot via strategi, lalu PINDAHKAN ke posisi lo. Skema Hoare klasik
      // dengan pivot = A[lo] menjamin lo <= j < hi sehingga rekursi selalu mengecil
      // (mencegah infinite loop saat pivot adalah nilai maksimum pada rentang).
      var pi = choosePivotIndex(lo, hi);
      if (pi !== lo) {
        var oldPi = values[pi], oldLo = values[lo];
        swap(pi, lo);
        snap('swap', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 7,
          swapPair: [pi, lo],
          msg: 'Pindahkan pivot ' + oldPi + ' ke ujung kiri: tukar A[' + pi + ']=' +
            oldPi + ' dengan A[' + lo + ']=' + oldLo + '.'
        });
      }
      var pivotVal = values[lo];
      curPivotVal = pivotVal;
      node.pivot = pivotVal;
      snap('pivot', {
        lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: -1, activeLine: 7,
        msg: 'Sub-array [' + values.slice(lo, hi + 1).join(', ') + '], pivot = ' +
          pivotVal + ' (skema Hoare).'
      });

      var i = lo - 1;
      var j = hi + 1;
      while (true) {
        // geser i ke kanan selama A[i] "salah" (di sisi kiri seharusnya < pivot)
        while (true) {
          i++;
          comparisons++;
          if (i > hi) break;
          if (desc ? values[i] <= pivotVal : values[i] >= pivotVal) break;
          snap('scan', {
            lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: -1, i: i, j: j,
            activeLine: 9,
            msg: 'i menuju kanan: A[' + i + ']=' + values[i] + ' masih ' +
              (desc ? '>' : '<') + ' pivot ' + pivotVal + ', lanjut.'
          });
        }
        // geser j ke kiri selama A[j] "salah" (di sisi kanan seharusnya >= pivot)
        while (true) {
          j--;
          comparisons++;
          if (j < lo) break;
          if (desc ? values[j] >= pivotVal : values[j] <= pivotVal) break;
          snap('scan', {
            lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: -1, i: i, j: j,
            activeLine: 9,
            msg: 'j menuju kiri: A[' + j + ']=' + values[j] + ' masih ' +
              (desc ? '<' : '>') + ' pivot ' + pivotVal + ', lanjut.'
          });
        }
        if (i >= j) {
          snap('pivot_done', {
            lo: lo, hi: hi, depth: depth, activeNode: node.id, i: i, j: j, activeLine: 11,
            msg: 'Pointer bertemu (i=' + i + ', j=' + j + '). Indeks partisi = ' + j + '.'
          });
          return j;
        }
        var oi = values[i], oj = values[j];
        swap(i, j);
        snap('swap', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, pivot: -1, i: i, j: j,
          activeLine: 9, swapPair: [i, j],
          msg: 'Tukar A[' + i + ']=' + oi + ' dengan A[' + j + ']=' + oj + ' (salah posisi).'
        });
      }
    }

    function qs(lo, hi, depth) {
      callCount++;
      if (depth > maxDepth) maxDepth = depth;
      var node = { id: nodeSeq++, lo: lo, hi: hi, parent: currentParent, depth: depth, pivot: null, sub: values.slice(lo, hi + 1) };
      tree.push(node);
      var savedParent = currentParent;
      currentParent = node.id;
      callStack.push({ lo: lo, hi: hi, id: node.id });

      snap('call', {
        lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 0,
        msg: lo > hi
          ? 'Panggil quickSort(' + lo + ', ' + hi + '): sub-array kosong.'
          : 'Panggil quickSort(' + lo + ', ' + hi + ') pada sub-array [' +
            values.slice(lo, hi + 1).join(', ') + '].'
      });

      if (lo >= hi) {
        snap('return', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 1,
          msg: lo > hi
            ? 'Sub-array kosong (lo > hi), kembali.'
            : 'Sub-array satu elemen (' + values[lo] + '), sudah terurut, kembali.'
        });
        callStack.pop();
        currentParent = savedParent;
        return;
      }

      var p = partition(lo, hi, depth, node);

      if (scheme === 'lomuto') {
        qs(lo, p - 1, depth + 1);
        qs(p + 1, hi, depth + 1);
      } else {
        qs(lo, p, depth + 1);
        qs(p + 1, hi, depth + 1);
      }

      snap('return', {
        lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 4,
        msg: 'Selesai quickSort(' + lo + ', ' + hi + '), kembali.'
      });
      callStack.pop();
      currentParent = savedParent;
    }

    if (n === 0) {
      snap('done', {
        activeLine: 2,
        msg: 'Array kosong, tidak ada yang perlu diurutkan.'
      });
      return finish(steps, values, comparisons, swaps, callCount, maxDepth, tree);
    }

    qs(0, n - 1, 1);

    snap('done', {
      activeLine: 2,
      msg: 'Selesai. Array terurut ' + (desc ? 'menurun' : 'menaik') + ': [' + values.join(', ') + '].'
    });

    return finish(steps, values, comparisons, swaps, callCount, maxDepth, tree);
  }

  function finish(steps, values, comparisons, swaps, callCount, maxDepth, tree) {
    return {
      steps: steps,
      result: values.slice(),
      comparisons: comparisons,
      swaps: swaps,
      callCount: callCount,
      maxDepth: maxDepth,
      tree: tree,
      pseudocode: PSEUDOCODE,
      n: values.length
    };
  }

  return { buildSteps: buildSteps, PSEUDOCODE: PSEUDOCODE };
});
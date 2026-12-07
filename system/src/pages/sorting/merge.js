/* Mesin langkah Merge Sort — FUNGSI MURNI, tanpa DOM.
   Varian: top-down (rekursif) dan bottom-up (iteratif).
   buildSteps(input, opts) -> { steps, result, resultIds, comparisons, writes,
                                  merges, calls, maxDepth, tree, pseudocode, n }
   opts:
     direction: 'asc' (default) | 'desc'
     variant:   'topdown' (default) | 'bottomup'
     seed:      untuk shuffle seeded (opsional, future) */

(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.MergeEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE_TOP = [
    'mergeSort(A, lo, hi):',
    '  if lo >= hi: return',
    '  mid = floor((lo + hi) / 2)',
    '  mergeSort(A, lo, mid)',
    '  mergeSort(A, mid + 1, hi)',
    '  merge(A, lo, mid, hi)',
    'merge(A, lo, mid, hi):',
    '  L = copy A[lo..mid]; R = copy A[mid+1..hi]',
    '  i = 0; j = 0; k = lo',
    '  while i < |L| and j < |R|:',
    '    if L[i] <= R[j]: A[k++] = L[i++]',
    '    else: A[k++] = R[j++]',
    '  copy remaining L to A',
    '  copy remaining R to A'
  ];

  var PSEUDOCODE_BOTTOM = [
    'mergeSortBottomUp(A):',
    '  n = A.length',
    '  for sz = 1; sz < n; sz *= 2:',
    '    for lo = 0; lo < n; lo += 2*sz:',
    '      mid = min(lo + sz - 1, n - 1)',
    '      hi = min(lo + 2*sz - 1, n - 1)',
    '      merge(A, lo, mid, hi)',
    'merge(A, lo, mid, hi):',
    '  L = copy A[lo..mid]; R = copy A[mid+1..hi]',
    '  i = 0; j = 0; k = lo',
    '  while i < |L| and j < |R|:',
    '    if L[i] <= R[j]: A[k++] = L[i++]',
    '    else: A[k++] = R[j++]',
    '  copy remaining L to A',
    '  copy remaining R to A'
  ];

  function buildSteps(input, opts) {
    opts = opts || {};
    var desc = opts.direction === 'desc';
    var variant = opts.variant === 'bottomup' ? 'bottomup' : 'topdown';
    var n = input.length;
    var values = input.slice();
    var ids = [];
    for (var k = 0; k < n; k++) ids.push(k);

    var steps = [];
    var comparisons = 0;
    var writes = 0;
    var merges = 0;
    var calls = 0;
    var maxDepth = 0;
    var tree = [];
    var nodeSeq = 0;
    var activeMerge = null;
    var curDepth = 0;

    function snap(type, extra) {
      var s = {
        type: type,
        arr: values.slice(),
        ids: ids.slice(),
        lo: -1, mid: -1, hi: -1,
        i: -1, j: -1, k: -1,
        L: [], R: [],
        depth: curDepth,
        activeNode: -1,
        comparisons: comparisons,
        writes: writes,
        merges: merges,
        calls: calls,
        maxDepth: maxDepth,
        activeLine: -1,
        msg: '',
        phase: '' // 'divide' | 'merge' | 'done'
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    function cmp(a, b) {
      comparisons++;
      return desc ? (a > b) : (a < b);
    }
    function leq(a, b) {
      comparisons++;
      return desc ? (a >= b) : (a <= b);
    }

    function writeArr(idx, val, id) {
      values[idx] = val;
      ids[idx] = id;
      writes++;
    }

    // Top-down implementation
    if (variant === 'topdown') {
      function td(lo, hi, depth, parentId) {
        calls++;
        if (depth > maxDepth) maxDepth = depth;
        var node = { id: nodeSeq++, lo: lo, hi: hi, parent: parentId, depth: depth, sub: values.slice(lo, hi + 1), result: null };
        tree.push(node);
        var savedDepth = curDepth;
        curDepth = depth;

        snap('call', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 0,
          msg: lo > hi
            ? 'Panggil mergeSort(' + lo + ', ' + hi + '): sub-array kosong.'
            : 'Panggil mergeSort(' + lo + ', ' + hi + ') pada [' + values.slice(lo, hi + 1).join(', ') + '].',
          phase: 'divide'
        });

        if (lo >= hi) {
          snap('return', {
            lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 1,
            msg: lo > hi
              ? 'Sub-array kosong (lo > hi), kembali.'
              : 'Sub-array satu elemen (' + values[lo] + '), sudah terurut, kembali.',
            phase: 'divide'
          });
          curDepth = savedDepth;
          return;
        }

        var mid = (lo + hi) >> 1;
        snap('divide', {
          lo: lo, mid: mid, hi: hi, depth: depth, activeNode: node.id, activeLine: 2,
          msg: 'Bagi [' + values.slice(lo, hi + 1).join(', ') + '] di mid = ' + mid +
            ' \u2192 kiri [' + values.slice(lo, mid + 1).join(', ') + '], kanan [' +
            values.slice(mid + 1, hi + 1).join(', ') + '].',
          phase: 'divide'
        });

        td(lo, mid, depth + 1, node.id);
        td(mid + 1, hi, depth + 1, node.id);

        // merge
        merge(lo, mid, hi, depth, node.id);
        node.result = values.slice(lo, hi + 1);

        snap('return', {
          lo: lo, hi: hi, depth: depth, activeNode: node.id, activeLine: 5,
          msg: 'Selesai mergeSort(' + lo + ', ' + hi + '), hasil: [' + node.result.join(', ') + '].',
          phase: 'merge'
        });
        curDepth = savedDepth;
      }

      function merge(lo, mid, hi, depth, nodeId) {
        merges++;
        var L = values.slice(lo, mid + 1);
        var R = values.slice(mid + 1, hi + 1);
        var Lids = ids.slice(lo, mid + 1);
        var Rids = ids.slice(mid + 1, hi + 1);
        var i = 0, j = 0, k = lo;

        snap('merge_start', {
          lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 7,
          L: L.slice(), R: R.slice(), i: i, j: j, k: k,
          msg: 'Merge [' + L.join(', ') + '] dan [' + R.join(', ') + '] \u2192 A[' + lo + '..' + hi + '].',
          phase: 'merge'
        });

        while (i < L.length && j < R.length) {
          var takeLeft = leq(L[i], R[j]);
          snap('compare', {
            lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 9,
            L: L.slice(), R: R.slice(), i: i, j: j, k: k,
            msg: 'Bandingkan L[' + i + ']=' + L[i] + ' \u2264 R[' + j + ']=' + R[j] + '? ' +
              (takeLeft ? 'ya, ambil L' : 'tidak, ambil R') + '.',
            phase: 'merge'
          });

          if (takeLeft) {
            writeArr(k, L[i], Lids[i]);
            snap('take_left', {
              lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 10,
              L: L.slice(), R: R.slice(), i: i, j: j, k: k,
              msg: 'Ambil L[' + i + ']=' + L[i] + ' ke A[' + k + '].',
              phase: 'merge'
            });
            i++; k++;
          } else {
            writeArr(k, R[j], Rids[j]);
            snap('take_right', {
              lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 11,
              L: L.slice(), R: R.slice(), i: i, j: j, k: k,
              msg: 'Ambil R[' + j + ']=' + R[j] + ' ke A[' + k + '].',
              phase: 'merge'
            });
            j++; k++;
          }
        }

        while (i < L.length) {
          writeArr(k, L[i], Lids[i]);
          snap('copy_left', {
            lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 12,
            L: L.slice(), R: R.slice(), i: i, j: j, k: k,
            msg: 'Sisa kiri: salin L[' + i + ']=' + L[i] + ' ke A[' + k + '].',
            phase: 'merge'
          });
          i++; k++;
        }
        while (j < R.length) {
          writeArr(k, R[j], Rids[j]);
          snap('copy_right', {
            lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 13,
            L: L.slice(), R: R.slice(), i: i, j: j, k: k,
            msg: 'Sisa kanan: salin R[' + j + ']=' + R[j] + ' ke A[' + k + '].',
            phase: 'merge'
          });
          j++; k++;
        }

        snap('merge_done', {
          lo: lo, mid: mid, hi: hi, depth: depth, activeNode: nodeId, activeLine: 14,
          L: L.slice(), R: R.slice(),
          msg: 'Merge selesai A[' + lo + '..' + hi + '] = [' + values.slice(lo, hi + 1).join(', ') + '].',
          phase: 'merge'
        });
      }

      if (n === 0) {
        snap('done', { activeLine: 0, msg: 'Array kosong, tidak ada yang perlu diurutkan.' });
        return finish(steps, values, ids, comparisons, writes, merges, calls, maxDepth, tree);
      }

      td(0, n - 1, 1, null);

      snap('done', {
        activeLine: 6,
        msg: 'Selesai. Array terurut ' + (desc ? 'menurun' : 'menaik') + ': [' + values.join(', ') + '].'
      });

      return finish(steps, values, ids, comparisons, writes, merges, calls, maxDepth, tree);
    }

    // Bottom-up implementation
    var buTree = [];
    var buNodeSeq = 0;

    function buMerge(lo, mid, hi, sz, passIdx) {
      merges++;
      var L = values.slice(lo, mid + 1);
      var R = values.slice(mid + 1, hi + 1);
      var Lids = ids.slice(lo, mid + 1);
      var Rids = ids.slice(mid + 1, hi + 1);
      var i = 0, j = 0, k = lo;

      var node = { id: buNodeSeq++, lo: lo, mid: mid, hi: hi, sz: sz, pass: passIdx, L: L.slice(), R: R.slice(), result: null };
      buTree.push(node);

      snap('merge_start', {
        lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 4,
        L: L.slice(), R: R.slice(), i: i, j: j, k: k,
        msg: 'Pass ' + (passIdx + 1) + ' (sz=' + sz + '): merge [' + L.join(', ') + '] dan [' + R.join(', ') + '] \u2192 A[' + lo + '..' + hi + '].',
        phase: 'merge'
      });

      while (i < L.length && j < R.length) {
        var takeLeft = leq(L[i], R[j]);
        snap('compare', {
          lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 6,
          L: L.slice(), R: R.slice(), i: i, j: j, k: k,
          msg: 'Bandingkan L[' + i + ']=' + L[i] + ' \u2264 R[' + j + ']=' + R[j] + '? ' +
            (takeLeft ? 'ya, ambil L' : 'tidak, ambil R') + '.',
          phase: 'merge'
        });

        if (takeLeft) {
          writeArr(k, L[i], Lids[i]);
          snap('take_left', {
            lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 7,
            L: L.slice(), R: R.slice(), i: i, j: j, k: k,
            msg: 'Ambil L[' + i + ']=' + L[i] + ' ke A[' + k + '].',
            phase: 'merge'
          });
          i++; k++;
        } else {
          writeArr(k, R[j], Rids[j]);
          snap('take_right', {
            lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 8,
            L: L.slice(), R: R.slice(), i: i, j: j, k: k,
            msg: 'Ambil R[' + j + ']=' + R[j] + ' ke A[' + k + '].',
            phase: 'merge'
          });
          j++; k++;
        }
      }

      while (i < L.length) {
        writeArr(k, L[i], Lids[i]);
        snap('copy_left', {
          lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 9,
          L: L.slice(), R: R.slice(), i: i, j: j, k: k,
          msg: 'Sisa kiri: salin L[' + i + ']=' + L[i] + ' ke A[' + k + '].',
          phase: 'merge'
        });
        i++; k++;
      }
      while (j < R.length) {
        writeArr(k, R[j], Rids[j]);
        snap('copy_right', {
          lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 10,
          L: L.slice(), R: R.slice(), i: i, j: j, k: k,
          msg: 'Sisa kanan: salin R[' + j + ']=' + R[j] + ' ke A[' + k + '].',
          phase: 'merge'
        });
        j++; k++;
      }

      node.result = values.slice(lo, hi + 1);

      snap('merge_done', {
        lo: lo, mid: mid, hi: hi, depth: 1, activeNode: node.id, activeLine: 11,
        L: L.slice(), R: R.slice(),
        msg: 'Merge selesai A[' + lo + '..' + hi + '] = [' + values.slice(lo, hi + 1).join(', ') + '].',
        phase: 'merge'
      });
    }

    if (n === 0) {
      snap('done', { activeLine: 0, msg: 'Array kosong, tidak ada yang perlu diurutkan.' });
      return finish(steps, values, ids, comparisons, writes, merges, 0, 1, buTree);
    }

    snap('call', {
      activeLine: 0,
      msg: 'Mulai bottom-up merge sort pada [' + values.join(', ') + '].',
      phase: 'divide'
    });

    for (var sz = 1; sz < n; sz *= 2) {
      var passIdx = Math.log2(sz);
      for (var lo = 0; lo < n; lo += 2 * sz) {
        var mid = Math.min(lo + sz - 1, n - 1);
        var hi = Math.min(lo + 2 * sz - 1, n - 1);
        if (mid < hi) {
          buMerge(lo, mid, hi, sz, passIdx);
        }
      }
    }

    calls = n > 1 ? 2 * n - 1 : 1; // approximate for bottom-up
    maxDepth = Math.ceil(Math.log2(n)) + 1;

    snap('done', {
      activeLine: 2,
      msg: 'Selesai. Array terurut ' + (desc ? 'menurun' : 'menaik') + ': [' + values.join(', ') + '].'
    });

    return finish(steps, values, ids, comparisons, writes, merges, calls, maxDepth, buTree);
  }

  function finish(steps, values, ids, comparisons, writes, merges, calls, maxDepth, tree) {
    var stable = isStable(values, ids);
    var pseudocode = (tree[0] && tree[0].sub !== undefined && tree[0].parent !== undefined) ? PSEUDOCODE_TOP : PSEUDOCODE_BOTTOM;
    return {
      steps: steps,
      result: values.slice(),
      resultIds: ids.slice(),
      comparisons: comparisons,
      writes: writes,
      merges: merges,
      calls: calls,
      maxDepth: maxDepth,
      tree: tree,
      pseudocode: pseudocode,
      n: values.length,
      stable: stable
    };
  }

  function isStable(values, ids) {
    var groups = {};
    for (var k = 0; k < values.length; k++) {
      var key = String(values[k]);
      (groups[key] = groups[key] || []).push(ids[k]);
    }
    for (var g in groups) {
      if (!groups.hasOwnProperty(g)) continue;
      var arr = groups[g];
      for (var m = 1; m < arr.length; m++) if (arr[m] < arr[m - 1]) return false;
    }
    return true;
  }

  return { buildSteps: buildSteps, PSEUDOCODE: PSEUDOCODE_TOP, PSEUDOCODE_BOTTOM: PSEUDOCODE_BOTTOM };
});
/* Uji unit mesin langkah Quick Sort (pure, tanpa DOM).
   Jalankan: node system/test_quick_sort.js */
'use strict';

var assert = require('assert');
var Q = require('../src/pages/sorting/quick.js');
var Rng = require('../src/pages/sorting/rng.js');

var passed = 0;
function test(name, fn) {
  try { fn(); passed++; console.log('  ok  - ' + name); }
  catch (e) { console.error('  FAIL- ' + name + '\n       ' + e.message); process.exitCode = 1; }
}
function eq(a, b, msg) { assert.deepStrictEqual(a, b, msg); }
function sortedCopy(arr) { return arr.slice().sort(function (x, y) { return x - y; }); }

console.log('Quick Sort');

test('Lomuto pivot terakhir [10,7,8,9,1,5]: partisi pertama [1,5,8,9,10,7] pivot idx 1', function () {
  var r = Q.buildSteps([10, 7, 8, 9, 1, 5], { scheme: 'lomuto', pivot: 'last', direction: 'asc' });
  var firstPivotDone = r.steps.filter(function (s) { return s.type === 'pivot_done'; })[0];
  eq(firstPivotDone.arr, [1, 5, 8, 9, 10, 7]);
  eq(firstPivotDone.pivot, 1);
  eq(r.result, [1, 5, 7, 8, 9, 10]);
});

test('semua kombinasi skema x pivot = Array.sort pada banyak array acak seeded', function () {
  var schemes = ['lomuto', 'hoare'];
  var pivots = ['first', 'last', 'middle', 'median', 'random'];
  var seeds = [1, 2, 3, 7, 42, 100, 2024];
  var sizes = [0, 1, 2, 5, 10, 20];
  var nTested = 0;
  schemes.forEach(function (scheme) {
    pivots.forEach(function (pivot) {
      seeds.forEach(function (seed) {
        sizes.forEach(function (sz) {
          var arr = Rng.randomArray(sz, seed, { min: -9, max: 9 }); // duplikat & negatif
          var r = Q.buildSteps(arr, { scheme: scheme, pivot: pivot, direction: 'asc', seed: seed });
          eq(r.result, sortedCopy(arr),
            scheme + '/' + pivot + ' seed=' + seed + ' n=' + sz + ' arr=' + JSON.stringify(arr));
          nTested++;
        });
      });
    });
  });
  assert.ok(nTested > 100, 'cukup banyak kasus diuji (' + nTested + ')');
});

test('pivot terakhir pada array terurut = kasus terburuk: cmp n(n-1)/2, depth n', function () {
  var n = 8;
  var arr = [];
  for (var i = 1; i <= n; i++) arr.push(i);
  var r = Q.buildSteps(arr, { scheme: 'lomuto', pivot: 'last', direction: 'asc' });
  eq(r.comparisons, n * (n - 1) / 2);
  eq(r.maxDepth, n);
});

test('pivot tengah pada array terurut jauh lebih sedikit dari kasus terburuk', function () {
  var n = 8;
  var arr = [];
  for (var i = 1; i <= n; i++) arr.push(i);
  var worst = Q.buildSteps(arr, { scheme: 'lomuto', pivot: 'last' });
  var mid = Q.buildSteps(arr, { scheme: 'lomuto', pivot: 'middle' });
  var nlogn = n * Math.log2(n);
  assert.ok(mid.comparisons < worst.comparisons, 'tengah < terburuk');
  assert.ok(mid.comparisons <= Math.ceil(nlogn) + n, 'tengah mendekati n log n (' + mid.comparisons + ' vs ' + nlogn.toFixed(1) + ')');
  assert.ok(mid.maxDepth < worst.maxDepth, 'kedalaman tengah < terburuk');
});

test('arah menurun menghasilkan urutan terbalik (desc)', function () {
  var arr = [10, 7, 8, 9, 1, 5];
  var r = Q.buildSteps(arr, { scheme: 'lomuto', pivot: 'last', direction: 'desc' });
  eq(r.result, sortedCopy(arr).reverse());
});

test('input sama + seed sama -> langkah identik (pivot acak deterministik)', function () {
  var a = Q.buildSteps([9, 3, 7, 1, 8, 2, 5], { pivot: 'random', seed: 99 });
  var b = Q.buildSteps([9, 3, 7, 1, 8, 2, 5], { pivot: 'random', seed: 99 });
  eq(JSON.stringify(a.steps), JSON.stringify(b.steps));
});

test('edge case: kosong, 1 elemen, semua sama tidak crash', function () {
  eq(Q.buildSteps([], {}).result, []);
  eq(Q.buildSteps([42], {}).result, [42]);
  eq(Q.buildSteps([7, 7, 7, 7], { scheme: 'lomuto' }).result, [7, 7, 7, 7]);
  eq(Q.buildSteps([7, 7, 7, 7], { scheme: 'hoare' }).result, [7, 7, 7, 7]);
});

test('call stack & pohon konsisten: callCount = jumlah simpul pohon', function () {
  var r = Q.buildSteps([5, 2, 8, 1, 9], { scheme: 'lomuto', pivot: 'middle' });
  eq(r.callCount, r.tree.length);
  // kedalaman maksimum >= 1
  assert.ok(r.maxDepth >= 1);
});

console.log('\n' + passed + ' skenario lulus.');
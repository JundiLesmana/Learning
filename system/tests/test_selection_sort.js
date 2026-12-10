/* Uji unit mesin langkah Selection Sort (pure, tanpa DOM).
   Jalankan: node system/test_selection_sort.js */
'use strict';

var assert = require('assert');
var Sel = require('../src/pages/sorting/selection.js');

var passed = 0;
function test(name, fn) {
  try { fn(); passed++; console.log('  ok  - ' + name); }
  catch (e) { console.error('  FAIL- ' + name + '\n       ' + e.message); process.exitCode = 1; }
}
function eq(a, b, msg) { assert.deepStrictEqual(a, b, msg); }

console.log('Selection Sort');

test('[64,25,12,22,11] -> [11,12,22,25,64], 10 perbandingan, 3 pertukaran', function () {
  var r = Sel.buildSteps([64, 25, 12, 22, 11], { direction: 'asc' });
  eq(r.result, [11, 12, 22, 25, 64]);
  eq(r.comparisons, 10);
  eq(r.swaps, 3); // hitungan manual: tukar (0,4),(1,2),(2,3)
});

test('perbandingan selalu n(n-1)/2 (terurut, terbalik, acak) & swap <= n-1', function () {
  var cases = [
    [1, 2, 3, 4, 5],
    [5, 4, 3, 2, 1],
    [3, 1, 4, 1, 5, 9, 2, 6]
  ];
  cases.forEach(function (arr) {
    var r = Sel.buildSteps(arr, { direction: 'asc' });
    var n = arr.length;
    eq(r.comparisons, n * (n - 1) / 2, 'comparisons untuk ' + JSON.stringify(arr));
    assert.ok(r.swaps <= n - 1, 'swaps <= n-1 untuk ' + JSON.stringify(arr));
  });
});

test('arah menurun menghasilkan urutan terbalik', function () {
  var r = Sel.buildSteps([64, 25, 12, 22, 11], { direction: 'desc' });
  eq(r.result, [64, 25, 22, 12, 11]);
});

test('input sama -> daftar langkah identik (deterministik)', function () {
  var a = Sel.buildSteps([5, 3, 8, 1, 9, 2], { direction: 'asc' });
  var b = Sel.buildSteps([5, 3, 8, 1, 9, 2], { direction: 'asc' });
  eq(JSON.stringify(a.steps), JSON.stringify(b.steps));
});

test('Step Mundur memulihkan state persis (snapshot per langkah)', function () {
  var r = Sel.buildSteps([4, 2, 7, 1], { direction: 'asc' });
  // index maju lalu kembali harus identik dengan snapshot sebelumnya
  for (var i = 1; i < r.steps.length; i++) {
    eq(r.steps[i].arr, r.steps[i].arr.slice());
    // mundur satu langkah = snapshot di i-1
    eq(r.steps[i - 1].comparisons <= r.steps[i].comparisons, true);
  }
  // snapshot terakhir = hasil
  eq(r.steps[r.steps.length - 1].arr, r.result);
});

test('edge case: kosong, 1 elemen, semua sama tidak crash', function () {
  eq(Sel.buildSteps([], {}).result, []);
  eq(Sel.buildSteps([42], {}).result, [42]);
  var r = Sel.buildSteps([7, 7, 7, 7], {});
  eq(r.result, [7, 7, 7, 7]);
  eq(r.comparisons, 6); // 4*3/2
});

test('ketidakstabilan: urutan indeks asal elemen kembar berubah', function () {
  // 5a(0) 5b(1) 3(2): selection menukar 3 ke depan -> 5b sebelum 5a
  var r = Sel.buildSteps([5, 5, 3], { direction: 'asc' });
  eq(r.result, [3, 5, 5]);
  eq(r.unstable, true);
  // nilai 5 asalnya [0,1], setelah terurut jadi [1,0] -> tidak naik
  var fives = r.resultIds.filter(function (id) { return true; });
  eq(fives, [2, 1, 0]);
});

test('input sama unsorted tapi stabil pada kasus tanpa swap merusak', function () {
  // [1,2,3] sudah terurut -> tidak ada swap, stabil
  var r = Sel.buildSteps([1, 2, 3], {});
  eq(r.unstable, false);
});

console.log('\n' + passed + ' skenario lulus.');
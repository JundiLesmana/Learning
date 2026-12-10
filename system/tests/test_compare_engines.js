/* Uji unit mesin Bubble & Insertion (dipakai mode perbandingan).
   Jalankan: node system/test_compare_engines.js */
'use strict';

var assert = require('assert');
var B = require('../src/pages/sorting/bubble.js');
var I = require('../src/pages/sorting/insertion.js');

var passed = 0;
function test(name, fn) {
  try { fn(); passed++; console.log('  ok  - ' + name); }
  catch (e) { console.error('  FAIL- ' + name + '\n       ' + e.message); process.exitCode = 1; }
}
function eq(a, b, m) { assert.deepStrictEqual(a, b, m); }
function sortedCopy(a) { return a.slice().sort(function (x, y) { return x - y; }); }

console.log('Bubble & Insertion (mode perbandingan)');

test('Bubble & Insertion mengurutkan dengan benar (asc/desc)', function () {
  var arr = [5, 1, 4, 2, 8, 5, -3];
  eq(B.buildSteps(arr, { direction: 'asc' }).result, sortedCopy(arr));
  eq(I.buildSteps(arr, { direction: 'asc' }).result, sortedCopy(arr));
  eq(B.buildSteps(arr, { direction: 'desc' }).result, sortedCopy(arr).reverse());
  eq(I.buildSteps(arr, { direction: 'desc' }).result, sortedCopy(arr).reverse());
});

test('Bubble & Insertion stabil pada duplikat', function () {
  var arr = [5, 5, 3, 3, 1];
  eq(B.buildSteps(arr, {}).stable, true);
  eq(I.buildSteps(arr, {}).stable, true);
});

test('Edge case kosong/1/semua sama tidak crash', function () {
  eq(B.buildSteps([], {}).result, []);
  eq(I.buildSteps([], {}).result, []);
  eq(B.buildSteps([9], {}).result, [9]);
  eq(I.buildSteps([9], {}).result, [9]);
  eq(B.buildSteps([2, 2, 2], {}).result, [2, 2, 2]);
  eq(I.buildSteps([2, 2, 2], {}).result, [2, 2, 2]);
});

test('Snapshot deterministik & monotonic (perbandingan tidak berkurang)', function () {
  [B, I].forEach(function (Eng) {
    var r = Eng.buildSteps([4, 2, 7, 1, 3], {});
    var a = Eng.buildSteps([4, 2, 7, 1, 3], {});
    eq(JSON.stringify(r.steps), JSON.stringify(a.steps));
    for (var i = 1; i < r.steps.length; i++) assert.ok(r.steps[i].comparisons >= r.steps[i - 1].comparisons);
  });
});

console.log('\n' + passed + ' skenario lulus.');
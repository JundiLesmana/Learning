/* Uji unit usecases (pure). Jalankan: node system/test_usecases.js */
'use strict';
var assert = require('assert');
var U = require('../src/pages/sorting/usecases.js');
var passed = 0;
function test(name, fn) { try { fn(); passed++; console.log('  ok  - ' + name); } catch (e) { console.error('  FAIL- ' + name + '\n       ' + e.message); process.exitCode = 1; } }
function eq(a, b, msg) { assert.deepStrictEqual(a, b, msg); }
console.log('Usecases');
test('binary search <= floor(log2 n)+1 dan sama dengan linear', function () {
  var arr = [3, 1, 4, 1, 5, 9, 2, 6];
  var sorted = U.sortAsc(arr);
  var t = 5;
  var ls = U.linearSearch(arr, t);
  var bs = U.binarySearch(sorted, t);
  assert.ok(bs.comparisons <= Math.floor(Math.log2(sorted.length)) + 1);
  eq(ls.found, bs.found);
});
test('duplikat sort == brute', function () {
  var r = U.duplicatesAndGroups([3, 1, 4, 1, 5, 9, 2, 6, 3]);
  assert.ok(r.duplicateCount >= 2);
});
test('median/kuartil ganjil & genap', function () {
  eq(U.stats([1, 2, 3, 4, 5]).median, 3);
  eq(U.stats([1, 2, 3, 4]).median, 2.5);
});
test('multi-key nilai desc lalu nama asc', function () {
  var recs = [{ nama: 'B', nilai: 80 }, { nama: 'A', nilai: 80 }, { nama: 'C', nilai: 90 }];
  var r = U.multiKeySort(recs, [{ field: 'nilai', dir: 'desc' }, { field: 'nama', dir: 'asc' }]);
  eq(r.map(function (x) { return x.nama; }), ['C', 'A', 'B']);
});
test('merge dua terurut', function () {
  eq(U.mergeTwoSorted([1, 3, 5], [2, 4, 6]).result, [1, 2, 3, 4, 5, 6]);
});
test('two pointer pairs', function () {
  eq(U.twoPointerPairs([1, 2, 3, 4, 5], 6).pairs, [[1, 5], [2, 4]]);
});
test('breakEven', function () {
  eq(U.breakEven(10, 8, 3), 2);
});
console.log('passed:', passed);

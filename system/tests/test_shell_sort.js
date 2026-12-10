/* Uji unit mesin langkah Shell Sort (pure, tanpa DOM).
   Jalankan: node system/test_shell_sort.js */
'use strict';

var assert = require('assert');
var S = require('../src/pages/sorting/shell.js');
var I = require('../src/pages/sorting/insertion.js');
var Rng = require('../src/pages/sorting/rng.js');

var passed = 0;
function test(name, fn) {
  try { fn(); passed++; console.log('  ok  - ' + name); }
  catch (e) { console.error('  FAIL- ' + name + '\n       ' + e.message); process.exitCode = 1; }
}
function eq(a, b, msg) { assert.deepStrictEqual(a, b, msg); }

console.log('Shell Sort');

test('Urutan gap n=8: Shell [4,2,1], Knuth [4,1], Hibbard [7,3,1], Ciura [4,1]', function () {
  var arr = [35, 33, 42, 10, 14, 19, 27, 44];
  eq(S.buildSteps(arr, { gapSeq: 'shell' }).gapList, [4, 2, 1]);
  eq(S.buildSteps(arr, { gapSeq: 'knuth' }).gapList, [4, 1]);
  eq(S.buildSteps(arr, { gapSeq: 'hibbard' }).gapList, [7, 3, 1]);
  eq(S.buildSteps(arr, { gapSeq: 'ciura' }).gapList, [4, 1]);
});

test('Urutan gap lain: Shell n=7 [3,1]; Knuth n=50 [40,13,4,1]; Hibbard n=20 [15,7,3,1]', function () {
  eq(S.buildSteps([1,2,3,4,5,6,7], { gapSeq: 'shell' }).gapList, [3, 1]);
  eq(S.buildSteps(Array.from({length: 50}, function (_, i) { return i + 1; }), { gapSeq: 'knuth' }).gapList, [40, 13, 4, 1]);
  eq(S.buildSteps(Array.from({length: 20}, function (_, i) { return i + 1; }), { gapSeq: 'hibbard' }).gapList, [15, 7, 3, 1]);
});

test('Contoh [35,33,42,10,14,19,27,44] gap Shell [4,2,1] -> terurut, snapshot akhir gap 4 dan gap 2', function () {
  var arr = [35, 33, 42, 10, 14, 19, 27, 44];
  var r = S.buildSteps(arr, { gapSeq: 'shell' });
  eq(r.result, [10, 14, 19, 27, 33, 35, 42, 44]);
  var gapsDone = r.steps.filter(function (s) { return s.type === 'gap_done'; });
  eq(gapsDone.length, 3);
  eq(gapsDone[0].arr, [14, 19, 27, 10, 35, 33, 42, 44]);
  eq(gapsDone[1].arr, [14, 10, 27, 19, 35, 33, 42, 44]);
  eq(gapsDone[2].arr, [10, 14, 19, 27, 33, 35, 42, 44]);
});

test('Hitungan contoh: gap 4 -> 4 cmp/3 geser; gap 2 -> 6 cmp/1 geser; gap 1 -> 9 cmp/3 geser; total 19/7', function () {
  var arr = [35, 33, 42, 10, 14, 19, 27, 44];
  var r = S.buildSteps(arr, { gapSeq: 'shell' });
  eq(r.perGap[0], { g: 4, comparisons: 4, shifts: 3, placements: 4 });
  eq(r.perGap[1], { g: 2, comparisons: 6, shifts: 1, placements: 6 });
  eq(r.perGap[2], { g: 1, comparisons: 9, shifts: 3, placements: 7 });
  eq(r.comparisons, 19);
  eq(r.shifts, 7);
});

test('Gap Knuth [4,1] pada contoh: total 14 cmp, 7 geser (gap 1 = 10 cmp, 4 geser)', function () {
  var arr = [35, 33, 42, 10, 14, 19, 27, 44];
  var r = S.buildSteps(arr, { gapSeq: 'knuth' });
  eq(r.gapList, [4, 1]);
  eq(r.perGap[0], { g: 4, comparisons: 4, shifts: 3, placements: 4 });
  eq(r.perGap[1], { g: 1, comparisons: 10, shifts: 4, placements: 7 });
  eq(r.comparisons, 14);
  eq(r.shifts, 7);
});

test('Insertion Sort pada contoh: geser = 13 (jumlah inversi), lebih banyak dari 7 geser Shell', function () {
  var arr = [35, 33, 42, 10, 14, 19, 27, 44];
  var ins = I.buildSteps(arr, { direction: 'asc' });
  var sh = S.buildSteps(arr, { gapSeq: 'shell' });
  eq(ins.swaps, 13);
  eq(ins.result, sh.result);
  assert.ok(ins.swaps > sh.shifts, 'insertion geser ' + ins.swaps + ' > shell geser ' + sh.shifts);
});

test('Array sudah terurut n=8 gap [4,2,1]: 17 perbandingan (4+6+7), 0 geser', function () {
  var arr = [1, 2, 3, 4, 5, 6, 7, 8];
  var r = S.buildSteps(arr, { gapSeq: 'shell' });
  eq(r.gapList, [4, 2, 1]);
  eq(r.perGap[0], { g: 4, comparisons: 4, shifts: 0, placements: 4 });
  eq(r.perGap[1], { g: 2, comparisons: 6, shifts: 0, placements: 6 });
  eq(r.perGap[2], { g: 1, comparisons: 7, shifts: 0, placements: 7 });
  eq(r.comparisons, 17);
  eq(r.shifts, 0);
});

test('Array terbalik [8,7,6,5,4,3,2,1] gap [4,2,1]: 22 cmp, 12 geser (gap 4: 4/4; gap 2: 8/4; gap 1: 10/4); insertion 28 geser', function () {
  var arr = [8, 7, 6, 5, 4, 3, 2, 1];
  var r = S.buildSteps(arr, { gapSeq: 'shell' });
  eq(r.perGap[0], { g: 4, comparisons: 4, shifts: 4, placements: 4 });
  eq(r.perGap[1], { g: 2, comparisons: 8, shifts: 4, placements: 6 });
  eq(r.perGap[2], { g: 1, comparisons: 10, shifts: 4, placements: 7 });
  eq(r.comparisons, 22);
  eq(r.shifts, 12);
  var ins = I.buildSteps(arr, { direction: 'asc' });
  eq(ins.swaps, 28);
});

test('Gap [1] saja perilaku identik dengan Insertion Sort (hasil, perbandingan, geser sama)', function () {
  var cases = [
    [35, 33, 42, 10, 14, 19, 27, 44],
    [8, 7, 6, 5, 4, 3, 2, 1],
    [1, 2, 3, 4, 5],
    [5, 1, 4, 2, 3],
    [2, 2, 2],
    [-3, 1.5, 0, -1]
  ];
  cases.forEach(function (arr) {
    var ins = I.buildSteps(arr, { direction: 'asc' });
    var sh = S.buildSteps(arr, { gapSeq: 'custom', customGaps: '1' });
    eq(sh.result, ins.result, 'result ' + arr);
    eq(sh.comparisons, ins.comparisons, 'comparisons ' + arr);
    eq(sh.shifts, ins.swaps, 'shifts ' + arr);
    // Langkah-langkahnya identik hingga event gap_start/gap_done Shell (urutkan filter tipe inti)
    var core = function (steps) { return steps.filter(function (s) { return s.type === 'key' || s.type === 'compare' || s.type === 'shift' || s.type === 'insert'; }); };
    eq(JSON.stringify(core(sh.steps).map(function (s) { return s.arr.join(','); })),
       JSON.stringify(core(ins.steps).map(function (s) { return s.arr.join(','); })), 'core steps ' + arr);
  });
});

test('Tidak stabil: kunci [2,1,1,0] label a,b,c,d gap [2,1] -> (0,d),(1,c),(1,b),(2,a)', function () {
  var r = S.buildSteps([2, 1, 1, 0], { gapSeq: 'custom', customGaps: '2, 1' });
  eq(r.result, [0, 1, 1, 2]);
  eq(r.resultIds, [3, 2, 1, 0]);
  eq(r.stable, false);
});

test('Semua urutan gap bawaan menghasilkan array yang sama dengan Array.sort pada banyak array acak seeded', function () {
  var seqs = ['shell', 'knuth', 'hibbard', 'sedgewick', 'ciura'];
  var seeds = [1, 2, 3, 7, 42, 100, 2024, 999];
  var sizes = [0, 1, 2, 3, 5, 7, 8, 10, 15, 20, 30];
  var nTested = 0;
  seeds.forEach(function (seed) {
    sizes.forEach(function (sz) {
      var arr = Rng.randomArray(sz, seed, { min: -9, max: 9 });
      var expected = arr.slice().sort(function (x, y) { return x - y; });
      seqs.forEach(function (seq) {
        var r = S.buildSteps(arr, { gapSeq: seq });
        eq(r.result, expected, 'seq=' + seq + ' seed=' + seed + ' n=' + sz);
      });
      nTested += seqs.length;
    });
  });
  assert.ok(nTested > 100, 'cukup banyak kasus diuji (' + nTested + ')');
});

test('Gap kustom yang tidak diakhiri 1 -> peringatan, tetap dieksekusi; gap tidak menurun atau >= n -> ditolak', function () {
  var w = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '3, 2' });
  assert.ok(w.customWarning.indexOf('tidak diakhiri dengan 1') >= 0, 'peringatan muncul: ' + w.customWarning);
  assert.ok(w.result !== null, 'masih dieksekusi');

  var e1 = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '2, 3' });
  assert.ok(e1.error.indexOf('menurun ketat') >= 0, 'error menurun: ' + e1.error);

  var e2 = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '5, 1' });
  assert.ok(e2.error.indexOf('lebih kecil dari ukuran array n = 4') >= 0, 'error >= n: ' + e2.error);

  var e3 = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '0, 1' });
  assert.ok(e3.error.indexOf('bilangan bulat positif') >= 0, 'error positif: ' + e3.error);

  var e4 = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: 'abc, 1' });
  assert.ok(e4.error.indexOf('bilangan bulat positif') >= 0, 'error non-angka: ' + e4.error);
});

test('Arah menurun menghasilkan urutan terbalik', function () {
  var arr = [10, 7, 8, 9, 1, 5, 3, 6, 2, 4];
  var asc = S.buildSteps(arr, { gapSeq: 'shell', direction: 'asc' });
  var desc = S.buildSteps(arr, { gapSeq: 'shell', direction: 'desc' });
  eq(desc.result, asc.result.slice().reverse());
  eq(S.buildSteps([1, 2, 3], { gapSeq: 'shell', direction: 'desc' }).result, [3, 2, 1]);
});

test('Input sama -> daftar langkah identik (deterministik)', function () {
  var a = S.buildSteps([35, 33, 42, 10, 14, 19, 27, 44], { gapSeq: 'shell' });
  var b = S.buildSteps([35, 33, 42, 10, 14, 19, 27, 44], { gapSeq: 'shell' });
  eq(JSON.stringify(a.steps), JSON.stringify(b.steps));
  var c = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '2, 1' });
  var d = S.buildSteps([5, 2, 8, 1], { gapSeq: 'custom', customGaps: '2, 1' });
  eq(JSON.stringify(c.steps), JSON.stringify(d.steps));
});

test('Step Mundur memulihkan state persis (snapshot per langkah, immutable)', function () {
  var r = S.buildSteps([8, 7, 6, 5, 4, 3, 2, 1], { gapSeq: 'shell' });
  for (var i = 1; i < r.steps.length; i++) {
    eq(r.steps[i].arr, r.steps[i].arr.slice(), 'step ' + i + ' arr is a copy');
    assert.ok(r.steps[i - 1].comparisons <= r.steps[i].comparisons, 'comparisons monotonic at step ' + i);
    assert.ok(r.steps[i - 1].shifts <= r.steps[i].shifts, 'shifts monotonic at step ' + i);
  }
  eq(r.steps[r.steps.length - 1].arr, r.result);
});

test('Edge case: kosong, 1 elemen, semua sama, negatif, desimal tidak crash dan terurut', function () {
  eq(S.buildSteps([], { gapSeq: 'shell' }).result, []);
  eq(S.buildSteps([42], { gapSeq: 'shell' }).result, [42]);
  eq(S.buildSteps([42], { gapSeq: 'shell' }).gapList, []);
  var r = S.buildSteps([7, 7, 7, 7], { gapSeq: 'shell' });
  eq(r.result, [7, 7, 7, 7]);
  var r2 = S.buildSteps([-5, 3.14, 0, -2.5, 7], { gapSeq: 'shell' });
  eq(r2.result, [-5, -2.5, 0, 3.14, 7]);
  var r3 = S.buildSteps([3, 1, 2], { gapSeq: 'custom', customGaps: '1' });
  eq(r3.result, [1, 2, 3]);
});

console.log('\n' + passed + ' skenario lulus.');

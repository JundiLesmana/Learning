/* Mesin langkah Shell Sort — FUNGSI MURNI, tanpa DOM.
   buildSteps(input, opts) -> { steps, result, resultIds, comparisons, shifts,
                                placements, perGap, gapList, stable, error,
                                customWarning, pseudocode, n }

   opts.direction: 'asc' (default) | 'desc'
   opts.gapSeq:   'shell'|'knuth'|'hibbard'|'sedgewick'|'ciura'|'custom' (default 'shell')
   opts.customGaps: string untuk gapSeq 'custom', contoh "5, 3, 1"

   Urutan gap: semua nilai < n, diurutkan menurun, diakhiri dengan 1.
   Definisi hitungan:
   - perbandingan: tiap evaluasi A[j-gap] > temp (hanya saat j >= gap)
   - pergeseran:   tiap A[j] = A[j-gap]
   - penempatan:   A[j] = temp */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.ShellEngine = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var PSEUDOCODE = [
    'for gap in gapSequence (menurun, akhiri di 1):',
    '  for i = gap to n-1:',
    '    temp = A[i]; j = i',
    '    while j >= gap and A[j-gap] > temp:',
    '      A[j] = A[j-gap]; j = j - gap',
    '    A[j] = temp',
    'return A'
  ];

  var CIURA = [1, 4, 10, 23, 57, 132, 301, 701];

  function shellSeq(n) {
    var out = [];
    for (var h = Math.floor(n / 2); h >= 1; h = Math.floor(h / 2)) out.push(h);
    return out;
  }

  function knuthSeq(n) {
    var seq = [];
    for (var h = 1; h < n; h = 3 * h + 1) seq.push(h);
    return seq.reverse();
  }

  function hibbardSeq(n) {
    var seq = [];
    var k = 1;
    while (true) {
      var h = (1 << k) - 1;
      if (h >= n) break;
      seq.push(h);
      k++;
    }
    return seq.reverse();
  }

  function sedgewickSeq(n) {
    var set = {};
    var k = 0;
    while (true) {
      var f1 = 9 * Math.pow(4, k) - 9 * Math.pow(2, k) + 1;
      var f2 = Math.pow(4, k) - 3 * Math.pow(2, k) + 1;
      var added = false;
      if (f1 > 0 && f1 < n) { set[f1] = true; added = true; }
      if (f2 > 0 && f2 < n) { set[f2] = true; added = true; }
      if (k >= 1 && f1 >= n && f2 >= n) break;
      k++;
    }
    var seq = Object.keys(set).map(Number).sort(function (a, b) { return a - b; });
    return seq.reverse();
  }

  function ciuraSeq(n) {
    var out = [];
    for (var i = 0; i < CIURA.length; i++) {
      if (CIURA[i] < n) out.push(CIURA[i]);
    }
    return out.reverse();
  }

  function gapSeqByName(name, n) {
    if (name === 'shell') return shellSeq(n);
    if (name === 'knuth') return knuthSeq(n);
    if (name === 'hibbard') return hibbardSeq(n);
    if (name === 'sedgewick') return sedgewickSeq(n);
    if (name === 'ciura') return ciuraSeq(n);
    return shellSeq(n);
  }

  function parseCustomGaps(s, n) {
    var parts = String(s == null ? '' : s).split(/[,\s]+/).filter(function (p) { return p !== ''; });
    var gaps = [];
    for (var i = 0; i < parts.length; i++) {
      var v = Number(parts[i]);
      if (!isFinite(v) || Math.floor(v) !== v || v <= 0) {
        return { error: 'Gap harus bilangan bulat positif: "' + parts[i] + '".' };
      }
      gaps.push(v);
    }
    if (gaps.length === 0) return { error: 'Masukkan setidaknya satu gap.' };
    for (var i = 0; i < gaps.length; i++) {
      if (gaps[i] >= n) {
        return { error: 'Gap ' + gaps[i] + ' harus lebih kecil dari ukuran array n = ' + n + '.' };
      }
    }
    for (var i = 1; i < gaps.length; i++) {
      if (gaps[i] >= gaps[i - 1]) {
        return { error: 'Gap harus menurun ketat (setiap gap harus lebih kecil dari gap sebelumnya).' };
      }
    }
    return { gaps: gaps, endsWithOne: gaps[gaps.length - 1] === 1 };
  }

  function buildSteps(input, opts) {
    opts = opts || {};
    var desc = opts.direction === 'desc';
    var gapName = opts.gapSeq || 'shell';
    var n = input.length;
    var values = input.slice();
    var ids = [];
    for (var k = 0; k < n; k++) ids.push(k);
    var steps = [];
    var comparisons = 0, shifts = 0, placements = 0;
    var gapList = [];
    var perGap = [];
    var error = null;
    var customWarning = null;

    var gapRes;
    if (gapName === 'custom') {
      gapRes = parseCustomGaps(opts.customGaps, n);
      if (gapRes.error) {
        return {
          error: gapRes.error, steps: [], result: null, resultIds: null,
          comparisons: 0, shifts: 0, placements: 0, perGap: [], gapList: [],
          stable: false, customWarning: null, pseudocode: PSEUDOCODE, n: n
        };
      }
      gapList = gapRes.gaps;
      if (!gapRes.endsWithOne) {
        customWarning = 'Perhatian: urutan gap tidak diakhiri dengan 1, hasil mungkin belum terurut (gap terakhir = ' + gapList[gapList.length - 1] + ').';
      }
    } else {
      gapList = gapSeqByName(gapName, n);
    }

    function snap(type, extra) {
      var s = {
        type: type, arr: values.slice(), ids: ids.slice(),
        g: curG, r: curR, i: -1, j: -1, cmpIdx: -1, tempIdx: -1, tempVal: null,
        comparisons: comparisons, shifts: shifts, placements: placements,
        gapIndex: curGapIdx, gapTotal: gapList.length, activeLine: -1, msg: ''
      };
      if (extra) for (var key in extra) if (extra.hasOwnProperty(key)) s[key] = extra[key];
      steps.push(s);
    }

    var curG = -1, curR = -1, curGapIdx = -1;
    var gapCmpStart = 0, gapShiftStart = 0, gapPlaceStart = 0;

    snap('init', { msg: 'Array awal: [' + values.join(', ') + ']', gapTotal: gapList.length });

    if (n <= 1) {
      snap('done', { activeLine: 6, msg: n === 0 ? 'Array kosong.' : 'Satu elemen, sudah terurut.' });
      return finish();
    }

    for (var gi = 0; gi < gapList.length; gi++) {
      curG = gapList[gi];
      curGapIdx = gi;
      curR = -1;
      gapCmpStart = comparisons; gapShiftStart = shifts; gapPlaceStart = placements;
      snap('gap_start', { r: -1, i: -1, j: -1, cmpIdx: -1, tempIdx: -1, tempVal: null,
        activeLine: 0, msg: 'Gap = ' + curG + '. Mulai insertion sort berjarak ' + curG + '.' });

      for (var r = 0; r < curG && r < n; r++) {
        curR = r;
        for (var m = 1; r + m * curG < n; m++) {
          var i = r + m * curG;
          var temp = values[i];
          var tempId = ids[i];
          var j = i;
          snap('key', { i: i, j: i, cmpIdx: -1, tempIdx: i, tempVal: temp,
            activeLine: 2, msg: 'Ambil temp = A[' + i + '] = ' + temp + '.' });
          while (j >= curG) {
            var cmpIdx = j - curG;
            comparisons++;
            var cond = desc ? (values[cmpIdx] < temp) : (values[cmpIdx] > temp);
            snap('compare', {
              i: i, j: j, cmpIdx: cmpIdx, tempIdx: i, tempVal: temp, activeLine: 3,
              comparePair: [cmpIdx, j],
              msg: 'Bandingkan A[' + cmpIdx + '] = ' + values[cmpIdx] + ' dengan temp = ' + temp + ': ' +
                (cond ? 'ya, geser' : 'tidak, berhenti') + '.'
            });
            if (!cond) break;
            values[j] = values[cmpIdx]; ids[j] = ids[cmpIdx];
            shifts++;
            snap('shift', {
              i: i, j: j, cmpIdx: cmpIdx, tempIdx: i, tempVal: temp, activeLine: 4,
              msg: 'Geser A[' + cmpIdx + '] = ' + values[cmpIdx] + ' ke indeks ' + j + '.'
            });
            j = cmpIdx;
          }
          values[j] = temp; ids[j] = tempId;
          placements++;
          snap('insert', {
            i: i, j: j, cmpIdx: j >= curG ? j - curG : -1, tempIdx: j, tempVal: temp, activeLine: 5,
            msg: 'Tempatkan ' + temp + ' pada indeks ' + j + '.'
          });
        }
      }
      perGap.push({
        g: curG,
        comparisons: comparisons - gapCmpStart,
        shifts: shifts - gapShiftStart,
        placements: placements - gapPlaceStart
      });
      curR = -1;
      snap('gap_done', { r: -1, i: -1, j: -1, cmpIdx: -1, tempIdx: -1, tempVal: null,
        activeLine: 0, msg: 'Gap ' + curG + ' selesai. Array sekarang ' + curG + '-sorted: [' + values.join(', ') + '].' });
    }

    snap('done', { activeLine: 6, msg: 'Selesai. Array terurut: [' + values.join(', ') + '].' });
    return finish();

    function finish() {
      var stable = isStable(values, ids);
      var sorted = isSorted(values);
      return {
        steps: steps, result: values.slice(), resultIds: ids.slice(),
        comparisons: comparisons, shifts: shifts, placements: placements,
        perGap: perGap, gapList: gapList,
        stable: stable, sorted: sorted,
        error: error, customWarning: customWarning,
        pseudocode: PSEUDOCODE, n: values.length
      };
    }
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

  function isSorted(values) {
    for (var i = 1; i < values.length; i++) if (values[i] < values[i - 1]) return false;
    return true;
  }

  return {
    buildSteps: buildSteps,
    PSEUDOCODE: PSEUDOCODE,
    shellSeq: shellSeq,
    knuthSeq: knuthSeq,
    hibbardSeq: hibbardSeq,
    sedgewickSeq: sedgewickSeq,
    ciuraSeq: ciuraSeq,
    parseCustomGaps: parseCustomGaps
  };
});

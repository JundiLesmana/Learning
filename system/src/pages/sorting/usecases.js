/* Pure use-cases untuk halaman "Sorting: Alasan & Contoh Program".
   Murni, tanpa DOM. Jalan di browser (global SortUsecases) dan Node (module.exports). */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.SortUsecases = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  function linearSearch(arr, target) {
    var steps = 0;
    for (var i = 0; i < arr.length; i++) {
      steps++;
      if (arr[i] === target) return { found: true, index: i, comparisons: steps };
    }
    return { found: false, index: -1, comparisons: steps };
  }

  function binarySearch(sorted, target) {
    var lo = 0, hi = sorted.length - 1, steps = 0;
    while (lo <= hi) {
      var mid = Math.floor((lo + hi) / 2);
      steps++;
      if (sorted[mid] === target) return { found: true, index: mid, comparisons: steps };
      if (sorted[mid] < target) lo = mid + 1;
      else hi = mid - 1;
    }
    return { found: false, index: -1, comparisons: steps };
  }

  function sortAsc(arr) { return arr.slice().sort(function (a, b) { return a - b; }); }

  function duplicatesAndGroups(arr) {
    var sorted = sortAsc(arr);
    var dupCount = 0, groups = [];
    for (var i = 1; i < sorted.length; i++) {
      if (sorted[i] === sorted[i - 1]) {
        if (groups.length === 0 || groups[groups.length - 1].value !== sorted[i]) {
          groups.push({ value: sorted[i], count: 2 });
        } else {
          groups[groups.length - 1].count++;
        }
      }
    }
    groups.forEach(function (g) { dupCount += g.count - 1; });
    // brute force comparisons count
    var brute = 0;
    for (var i = 0; i < arr.length; i++)
      for (var j = i + 1; j < arr.length; j++) { brute++; if (arr[i] === arr[j]) {} }
    return { sorted: sorted, duplicateCount: dupCount, groups: groups, sortComparisons: arr.length - 1 >= 0 ? (arr.length * (arr.length - 1)) / 2 : 0, bruteComparisons: brute };
  }

  function stats(arr) {
    var s = sortAsc(arr);
    var n = s.length;
    function q(p) {
      if (n === 0) return null;
      var idx = (n - 1) * p;
      var lo = Math.floor(idx), hi = Math.ceil(idx);
      if (lo === hi) return s[lo];
      return s[lo] + (s[hi] - s[lo]) * (idx - lo);
    }
    var median = n === 0 ? null : (n % 2 ? s[Math.floor(n / 2)] : (s[n / 2 - 1] + s[n / 2]) / 2);
    return {
      min: n ? s[0] : null,
      max: n ? s[n - 1] : null,
      median: median,
      q1: q(0.25),
      q3: q(0.75),
      topN: function (k) { return s.slice(-k).reverse(); }
    };
  }

  function multiKeySort(records, keys) {
    // keys: [{field, dir:'asc'|'desc'}]
    return records.slice().sort(function (a, b) {
      for (var k = 0; k < keys.length; k++) {
        var key = keys[k];
        var av = a[key.field], bv = b[key.field];
        var cmp;
        if (typeof av === 'string') cmp = av.localeCompare(bv);
        else cmp = av - bv;
        if (cmp !== 0) return key.dir === 'desc' ? -cmp : cmp;
      }
      return 0;
    });
  }

  function mergeTwoSorted(a, b) {
    var i = 0, j = 0, out = [], steps = 0;
    while (i < a.length && j < b.length) {
      steps++;
      if (a[i] <= b[j]) out.push(a[i++]);
      else out.push(b[j++]);
    }
    while (i < a.length) out.push(a[i++]);
    while (j < b.length) out.push(b[j++]);
    return { result: out, steps: steps };
  }

  function twoPointerPairs(sorted, target) {
    var lo = 0, hi = sorted.length - 1, pairs = [], steps = 0;
    while (lo < hi) {
      steps++;
      var sum = sorted[lo] + sorted[hi];
      if (sum === target) { pairs.push([sorted[lo], sorted[hi]]); lo++; hi--; }
      else if (sum < target) lo++;
      else hi--;
    }
    return { pairs: pairs, steps: steps };
  }

  function breakEven(sortCost, searchLinear, searchBinary) {
    // number of searches after which sort cost paid off
    var saving = searchLinear - searchBinary;
    if (saving <= 0) return null;
    return Math.ceil(sortCost / saving);
  }

  return {
    linearSearch: linearSearch,
    binarySearch: binarySearch,
    sortAsc: sortAsc,
    duplicatesAndGroups: duplicatesAndGroups,
    stats: stats,
    multiKeySort: multiKeySort,
    mergeTwoSorted: mergeTwoSorted,
    twoPointerPairs: twoPointerPairs,
    breakEven: breakEven,
    buildAnswer: function (cfg) {
      var lines = [];
      lines.push('# Jawaban Soal: Sorting');
      lines.push('');
      lines.push('## 1. Alasan menggunakan sorting');
      if (cfg && cfg.reasons) {
        cfg.reasons.forEach(function (r) { if (r.proven) lines.push('- ' + r.text); });
      }
      lines.push('');
      lines.push('## 2. Algoritma yang dipilih');
      lines.push((cfg && cfg.algo) ? cfg.algo : '(belum dipilih)');
      lines.push('');
      lines.push('## 3. Program');
      lines.push('```');
      lines.push((cfg && cfg.code) ? cfg.code : '(kode belum dihasilkan)');
      lines.push('```');
      lines.push('');
      lines.push('## 4. Hasil eksekusi');
      lines.push((cfg && cfg.result) ? JSON.stringify(cfg.result) : '(belum dijalankan)');
      lines.push('');
      lines.push('## 5. Analisis kompleksitas');
      lines.push((cfg && cfg.analysis) ? cfg.analysis : '(belum dianalisis)');
      lines.push('');
      lines.push('## 6. Kesimpulan');
      lines.push('Sorting memudahkan pencarian, deteksi duplikat, statistik, penyajian, dan prasyarat algoritma lain.');
      return lines.join('\n');
    }
  };
});

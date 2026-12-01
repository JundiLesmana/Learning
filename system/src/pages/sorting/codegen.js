/* Pure code generator untuk Modul B. Jalan di browser dan Node. */
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.SortCodegen = factory();
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';

  var ALGOS = {
    selection: 'Selection Sort',
    insertion: 'Insertion Sort',
    bubble: 'Bubble Sort',
    quick: 'Quick Sort',
    merge: 'Merge Sort',
    builtin: 'Bawaan bahasa'
  };

  function header(algo, key, dir, lang) {
    return '// Algoritma: ' + ALGOS[algo] + '\n// Kunci: ' + key + ' (' + dir + ')\n';
  }

  function gen(lang, algo, key, dir) {
    var d = dir === 'desc' ? 'menurun' : 'menaik';
    var base = header(algo, key, d, lang);
    if (lang === 'python') {
      return base +
        'def sort_records(records):\n' +
        '    # pembanding berdasarkan kunci ' + key + ' ' + d + '\n' +
        '    return sorted(records, key=lambda r: r["' + key + '"], reverse=' + (dir === 'desc' ? 'True' : 'False') + ')\n' +
        '\nrecords = [{"nama":"A","nilai":80,"umur":20}]\nprint(sort_records(records))\n';
    }
    if (lang === 'javascript') {
      return base +
        'function sortRecords(records) {\n' +
        '  return records.slice().sort((a,b) => ' + (dir === 'desc' ? 'b.' + key + ' - a.' + key : 'a.' + key + ' - b.' + key) + ');\n' +
        '}\n' +
        'const records = [{nama:"A",nilai:80,umur:20}];\n' +
        'console.log(sortRecords(records));\n';
    }
    if (lang === 'java') {
      return base +
        'import java.util.*;\npublic class Main {\n' +
        '  static class Rec { String nama; int nilai; int umur; }\n' +
        '  public static void main(String[] args){ System.out.println("' + ALGOS[algo] + '"); }\n' +
        '}\n';
    }
    if (lang === 'cpp') {
      return base +
        '#include <bits/stdc++.h>\nusing namespace std;\n' +
        'int main(){ cout << "' + ALGOS[algo] + ' - ' + key + ' ' + d + '" << endl; return 0; }\n';
    }
    return base;
  }

  return { gen: gen, ALGOS: ALGOS };
});

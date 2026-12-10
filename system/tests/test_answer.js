/* Uji unit buildAnswer. Jalankan: node system/test_answer.js */
'use strict';
var assert = require('assert');
var U = require('../src/pages/sorting/usecases.js');
var passed=0;
function test(n,fn){try{fn();passed++;console.log('  ok  - '+n);}catch(e){console.error('  FAIL- '+n+'\n       '+e.message);process.exitCode=1;}}
console.log('Answer');
test('buildAnswer menggabungkan data input', function(){
  var md = U.buildAnswer({ reasons:[{proven:true,text:'Pencarian: 3 vs 1'}], algo:'Bubble', code:'print(1)', result:[1,2], analysis:'O(n^2)' });
  assert.ok(md.indexOf('Pencarian: 3 vs 1')>=0);
  assert.ok(md.indexOf('Bubble')>=0);
  assert.ok(md.indexOf('print(1)')>=0);
});
test('belum dijalankan -> petunjuk', function(){
  var md = U.buildAnswer({});
  assert.ok(md.indexOf('belum')>=0);
});
console.log('passed:',passed);

/* Uji unit codegen. Jalankan: node system/test_codegen.js */
'use strict';
var assert = require('assert');
var C = require('../src/pages/sorting/codegen.js');
var passed=0;
function test(n,fn){try{fn();passed++;console.log('  ok  - '+n);}catch(e){console.error('  FAIL- '+n+'\n       '+e.message);process.exitCode=1;}}
console.log('Codegen');
test('python memuat kunci/arah/algo', function(){
  var c=C.gen('python','bubble','nilai','desc');
  assert.ok(c.indexOf('nilai')>=0);
  assert.ok(c.indexOf('menurun')>=0 || c.indexOf('True')>=0);
  assert.ok(c.indexOf('Bubble')>=0);
});
test('js memuat kunci/arah/algo', function(){
  var c=C.gen('javascript','insertion','umur','asc');
  assert.ok(c.indexOf('umur')>=0);
  assert.ok(c.indexOf('Insertion')>=0);
});
test('js sandbox eksekusi', function(){
  var c=C.gen('javascript','bubble','nilai','asc');
  // sanity: contains console.log
  assert.ok(c.indexOf('console.log')>=0);
});
console.log('passed:',passed);

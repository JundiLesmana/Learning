'use strict';

const assert = require('node:assert/strict');
const Tree = require('../src/tree_learning');

let passed = 0;
let failed = 0;

function test(name, fn) {
  try {
    fn();
    passed += 1;
    console.log('PASS: ' + name);
  } catch (error) {
    failed += 1;
    console.error('FAIL: ' + name + '\n' + error.stack);
  }
}

function same(actual, expected, message) {
  assert.deepEqual(actual, expected, message);
}

function sampleTree() {
  return Tree.parseGeneralTree([
    'A: B C',
    'B: D E',
    'C: F G H',
    'D: I',
    'E: J K',
    'G: L M',
    'M: N O'
  ].join('\n'));
}

function binaryFromTraversals(preorder, inorder) {
  return Tree.reconstructFromTraversals('preorder', preorder, inorder).tree;
}

test('Terminologi tree umum menghitung properti Contoh Gambar 1', function () {
  const parsed = sampleTree();
  assert.equal(parsed.isTree, true);
  const properties = Tree.getGeneralProperties(parsed);
  assert.equal(properties.height, 4);
  assert.equal(properties.maxLevel, 5);
  assert.equal(properties.nodeCount, 15);
  assert.equal(properties.maxDegree, 3);
  same(properties.leaves.slice().sort(), ['F', 'H', 'I', 'J', 'K', 'L', 'N', 'O']);
  const byNode = Object.fromEntries(properties.rows.map((row) => [row.node, row]));
  assert.equal(byNode.A.degree, 2);
  same(byNode.L.ancestors, ['A', 'C', 'G']);
  assert.equal(byNode.J.parent, 'E');
  same(byNode.J.siblings, ['K']);
  same(byNode.E.descendants, ['J', 'K']);
});

test('Parser menolak siklus, parent ganda, forest, dan format rusak', function () {
  const cycle = Tree.parseGeneralTree('A: B\nB: A');
  assert.equal(cycle.isTree, false);
  assert.ok(cycle.errors.some((error) => error.code === 'cycle'));

  const multipleParents = Tree.parseGeneralTree('A: C\nB: C');
  assert.ok(multipleParents.errors.some((error) => error.code === 'multiple-parents'));
  assert.ok(multipleParents.errors.some((error) => error.code === 'forest'));

  const forest = Tree.parseGeneralTree('A: B\nC: D');
  const forestError = forest.errors.find((error) => error.code === 'forest');
  assert.equal(forestError.components.length, 2);
  same(forestError.roots, ['A', 'C']);

  const malformed = Tree.parseGeneralTree('A B');
  assert.ok(malformed.errors.some((error) => error.code === 'invalid-line'));
  assert.equal(Tree.parseGeneralTree('').isTree, false);

  const invalidBinary = Tree.parseBinaryTree('A: B C D');
  assert.equal(invalidBinary.isTree, false);
  assert.ok(invalidBinary.errors.some((error) => error.code === 'too-many-children'));
  assert.ok(Tree.parseBinaryTree('').errors.some((error) => error.code === 'empty-tree'));
});

test('Traversal binary menghasilkan urutan dan event yang dapat diputar ulang', function () {
  const tree = binaryFromTraversals('ABDGCEHIF', 'DGBAHEICF');
  assert.ok(tree);
  same(Tree.traverseBinary(tree, 'preorder').order, Array.from('ABDGCEHIF'));
  same(Tree.traverseBinary(tree, 'inorder').order, Array.from('DGBAHEICF'));
  same(Tree.traverseBinary(tree, 'postorder').order, Array.from('GDBHIEFCA'));
  const events = Tree.traverseBinary(tree, 'preorder').events;
  assert.ok(events.some((event) => event.type === 'enter' && event.stack.length > 1));
  assert.ok(events.some((event) => event.type === 'visit' && event.index === 1));
  assert.ok(Tree.traverseBinary(tree, 'unknown').error);
});

test('BST HAKCBLJ menghasilkan traversal sesuai contoh diktat', function () {
  const result = Tree.buildBst('H A K C B L J');
  assert.deepEqual(result.errors, []);
  assert.equal(result.comparison, 'alphabetical');
  same(Tree.traverseBinary(result.tree, 'preorder').order, Array.from('HACBKJL'));
  same(Tree.traverseBinary(result.tree, 'inorder').order, Array.from('ABCHJKL'));
  same(Tree.traverseBinary(result.tree, 'postorder').order, Array.from('BCAJ LKH'.replaceAll(' ', '')));
  const insertedB = result.events.find((event) => event.type === 'insert' && event.value === 'B');
  assert.match(insertedB.explanation, /B < H.*B > A.*B < C/);
});

test('BST memakai perbandingan numerik dan memperingatkan nilai duplikat', function () {
  const result = Tree.buildBst('10 2 1 2');
  assert.equal(result.comparison, 'numeric');
  same(Tree.traverseBinary(result.tree, 'inorder').order, ['1', '2', '10']);
  assert.equal(result.warnings.length, 1);
  assert.ok(result.events.some((event) => event.type === 'duplicate' && event.value === '2'));
  assert.equal(Tree.isBinarySearchTree(result.tree), true);
  assert.equal(Tree.isBinarySearchTree(Tree.completeBinaryTree(7).tree), false);
});

test('Level-order mengeluarkan event antrean dan urutan breadth-first', function () {
  const tree = Tree.buildBst('H A K C B L J').tree;
  const result = Tree.traverseLevelOrder(tree);
  same(result.order, ['H', 'A', 'K', 'C', 'J', 'L', 'B']);
  assert.ok(result.events.some((event) => event.type === 'enqueue' && event.child === 'A'));
});

test('BST latihan diktat menghasilkan tiga traversal yang tepat', function () {
  const result = Tree.buildBst('J R D G T E M H P A F Q');
  same(Tree.traverseBinary(result.tree, 'inorder').order, Array.from('ADEFGH JMPQRT'.replaceAll(' ', '')));
  same(Tree.traverseBinary(result.tree, 'preorder').order, Array.from('JDAGEFHRMPQT'));
  same(Tree.traverseBinary(result.tree, 'postorder').order, Array.from('AFEHGDQPMTRJ'));
});

test('Complete tree n=12 mengikuti rumus indeks dan batas level', function () {
  const result = Tree.completeBinaryTree(12);
  assert.equal(result.error, null);
  assert.equal(result.tree.nodes['5'].left, '10');
  assert.equal(result.tree.nodes['5'].right, '11');
  assert.equal(result.tree.nodes['6'].left, '12');
  assert.equal(result.tree.nodes['6'].right, null);
  const properties = Tree.getBinaryProperties(result.tree);
  assert.equal(properties.isComplete, true);
  assert.equal(properties.levels[3].actual, 5);
  assert.equal(properties.levels[3].maximum, 8);
  assert.equal(Tree.completeBinaryTree(32).error !== null, true);
  assert.equal(Tree.getBinaryProperties(Tree.completeBinaryTree(1).tree).leafCount, 1);
});

test('Properti tree biner membedakan lengkap, extended, sempurna, dan miring', function () {
  const full = Tree.completeBinaryTree(31).tree;
  const properties = Tree.getBinaryProperties(full);
  assert.equal(properties.nodeCount, 31);
  assert.equal(properties.leafCount, 16);
  assert.equal(properties.nodeCount - properties.leafCount, 15);
  assert.equal(properties.height, 4);
  assert.equal(properties.isComplete, true);
  assert.equal(properties.isExtended, true);
  assert.equal(properties.isPerfect, true);

  const skewed = Tree.buildBst('A B C D').tree;
  assert.equal(Tree.getBinaryProperties(skewed).isSkewed, true);

  const gapBeforeLaterNode = {
    root: 'A',
    nodes: {
      A: { left: 'B', right: 'C' },
      B: { left: 'D', right: null },
      C: { left: 'E', right: null },
      D: { left: null, right: null },
      E: { left: null, right: null }
    }
  };
  assert.equal(Tree.getBinaryProperties(gapBeforeLaterNode).isComplete, false);
});

test('Konversi extended menambahkan satu external lebih banyak dari internal', function () {
  const tree = Tree.buildBst('A B C D E F').tree;
  const extended = Tree.extendBinaryTree(tree);
  assert.equal(extended.error, null);
  assert.equal(extended.internalCount, 6);
  assert.equal(extended.externalCount, 7);
  assert.equal(extended.invariantHolds, true);
});

test('Rekonstruksi preorder+inorder dan postorder+inorder menghasilkan tree yang sama', function () {
  const preorder = Tree.reconstructFromTraversals('preorder', 'ABDGCEHIF', 'DGBAHEICF');
  const postorder = Tree.reconstructFromTraversals('postorder', 'GDBHIEFCA', 'DGBAHEICF');
  assert.equal(preorder.error, null);
  assert.equal(postorder.error, null);
  assert.equal(preorder.verified, true);
  assert.equal(postorder.verified, true);
  same(Tree.traverseBinary(preorder.tree, 'postorder').order, Array.from('GDBHIEFCA'));
  same(Tree.traverseBinary(postorder.tree, 'preorder').order, Array.from('ABDGCEHIF'));
  assert.deepEqual(preorder.tree, postorder.tree);
});

test('Contoh Gambar 2 menghasilkan subtree dan postorder yang benar', function () {
  const result = Tree.reconstructFromTraversals(
    'preorder',
    'ABDEHCFGIKJ',
    'DBHEAFCKIGJ'
  );
  assert.equal(result.error, null);
  const properties = Tree.getBinaryProperties(result.tree);
  same(properties.leftSubtree, Array.from('BDEH'));
  same(properties.rightSubtree, Array.from('CFGI KJ'.replaceAll(' ', '')));
  same(Tree.traverseBinary(result.tree, 'postorder').order, Array.from('DHEB FKIJ GCA'.replaceAll(' ', '')));
});

test('Latihan rekonstruksi preorder+inorder menghasilkan postorder diktat', function () {
  const result = Tree.reconstructFromTraversals('preorder', 'FAEKCDHGB', 'EACKFHDBG');
  assert.equal(result.error, null);
  same(Tree.traverseBinary(result.tree, 'postorder').order, Array.from('ECKAHBGDF'));
});

test('Rekonstruksi menolak input tidak cukup, duplikat, label berbeda, dan susunan mustahil', function () {
  assert.match(Tree.reconstructWithoutInorder().error, /salah satu.*inorder/i);
  assert.match(Tree.reconstructFromTraversals('preorder', 'AAB', 'ABA').error, /duplikat/i);
  assert.match(Tree.reconstructFromTraversals('preorder', 'ABC', 'ABD').error, /himpunan label/i);
  assert.match(Tree.reconstructFromTraversals('preorder', 'ABC', 'CAB').error, /tidak konsisten/i);
  assert.match(Tree.reconstructFromTraversals('preorder', 'AB', 'A').error, /panjang/i);
  assert.match(Tree.reconstructFromTraversals('preorder', 'LONG A B', 'LONG A B').error, /maksimal 3/i);
});

test('Pemeriksaan similar membandingkan bentuk, bukan label', function () {
  const first = binaryFromTraversals('ABC', 'BAC');
  const sameShape = binaryFromTraversals('XYZ', 'YXZ');
  const differentShape = binaryFromTraversals('XYZ', 'XYZ');
  assert.equal(Tree.areSimilar(first, sameShape).similar, true);
  const result = Tree.areSimilar(first, differentShape);
  assert.equal(result.similar, false);
  assert.equal(result.firstDifferencePath, 'root.left');
});

test('Parser binary manual menjaga posisi anak kiri dan kanan', function () {
  const parsed = Tree.parseBinaryTree('A: - B\nB: C -');
  assert.equal(parsed.isTree, true);
  assert.equal(parsed.tree.nodes.A.left, null);
  assert.equal(parsed.tree.nodes.A.right, 'B');
  assert.equal(parsed.tree.nodes.B.left, 'C');
});

test('Rekonstruksi deterministik pada banyak tree acak seeded', function () {
  let seed = 20261201;
  function random() {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 0x100000000;
  }
  for (let trial = 0; trial < 80; trial++) {
    const count = 1 + Math.floor(random() * 15);
    const labels = Array.from({ length: count }, (_, index) => String.fromCharCode(65 + index));
    const tree = { root: labels[0], nodes: Object.create(null) };
    labels.forEach((label) => { tree.nodes[label] = { left: null, right: null }; });
    let openSlots = [{ node: labels[0], side: 'left' }, { node: labels[0], side: 'right' }];
    for (let index = 1; index < count; index++) {
      const selected = Math.floor(random() * openSlots.length);
      const slot = openSlots.splice(selected, 1)[0];
      tree.nodes[slot.node][slot.side] = labels[index];
      openSlots.push({ node: labels[index], side: 'left' }, { node: labels[index], side: 'right' });
    }
    const pre = Tree.traverseBinary(tree, 'preorder').order;
    const ino = Tree.traverseBinary(tree, 'inorder').order;
    const post = Tree.traverseBinary(tree, 'postorder').order;
    const fromPre = Tree.reconstructFromTraversals('preorder', pre, ino);
    const fromPost = Tree.reconstructFromTraversals('postorder', post, ino);
    assert.equal(fromPre.error, null);
    assert.equal(fromPost.error, null);
    assert.deepEqual(Tree.traverseBinary(fromPre.tree, 'preorder').order, pre);
    assert.deepEqual(Tree.traverseBinary(fromPre.tree, 'inorder').order, ino);
    assert.deepEqual(Tree.traverseBinary(fromPost.tree, 'postorder').order, post);
    assert.deepEqual(Tree.traverseBinary(fromPost.tree, 'inorder').order, ino);
  }
});

test('Tree kosong, satu simpul, miring, dan siklus ditangani dengan aman', function () {
  const empty = { root: null, nodes: Object.create(null) };
  assert.equal(Tree.getBinaryProperties(empty).nodeCount, 0);
  same(Tree.traverseBinary(empty, 'preorder').order, []);

  const single = Tree.completeBinaryTree(1).tree;
  same(Tree.traverseBinary(single, 'preorder').order, ['1']);

  const leftSkewed = Tree.buildBst('D C B A').tree;
  assert.equal(Tree.getBinaryProperties(leftSkewed).isSkewed, true);
  same(Tree.traverseBinary(leftSkewed, 'inorder').order, ['A', 'B', 'C', 'D']);

  const cyclic = {
    root: 'A',
    nodes: { A: { left: 'B', right: null }, B: { left: 'A', right: null } }
  };
  assert.match(Tree.traverseBinary(cyclic, 'preorder').error, /siklus/i);
});

console.log('\n' + passed + ' lulus, ' + failed + ' gagal.');
if (failed) process.exitCode = 1;

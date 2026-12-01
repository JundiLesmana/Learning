(function (root, factory) {
  'use strict';
  var api = factory();
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  root.TreeLearning = api;
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  'use strict';

  var MAX_LABEL_LENGTH = 3;
  var MAX_NODES = 31;

  function own(object, key) {
    return Object.prototype.hasOwnProperty.call(object, key);
  }

  function makeObject() {
    return Object.create(null);
  }

  function labelError(label) {
    if (!label) return 'Label simpul tidak boleh kosong.';
    if (/\s/.test(label) || label.indexOf(':') !== -1) return 'Label simpul tidak boleh memuat spasi atau titik dua.';
    if (label === '-' || label === '–') return 'Tanda "-" khusus untuk menandai anak yang kosong.';
    if (label.length > MAX_LABEL_LENGTH) return 'Label simpul maksimal 3 karakter.';
    return null;
  }

  function weakComponents(nodes, children) {
    var parent = makeObject();
    nodes.forEach(function (node) { parent[node] = node; });

    function find(node) {
      while (parent[node] !== node) {
        parent[node] = parent[parent[node]];
        node = parent[node];
      }
      return node;
    }

    function join(a, b) {
      var rootA = find(a);
      var rootB = find(b);
      if (rootA !== rootB) parent[rootB] = rootA;
    }

    nodes.forEach(function (node) {
      children[node].forEach(function (child) { join(node, child); });
    });

    var groups = makeObject();
    nodes.forEach(function (node) {
      var key = find(node);
      if (!groups[key]) groups[key] = [];
      groups[key].push(node);
    });
    return Object.keys(groups).map(function (key) { return groups[key]; });
  }

  function parseGeneralTree(source, options) {
    options = options || {};
    var maxNodes = options.maxNodes === undefined ? MAX_NODES : options.maxNodes;
    var children = makeObject();
    var declared = makeObject();
    var nodeOrder = [];
    var errors = [];

    function addNode(label) {
      if (!own(children, label)) {
        children[label] = [];
        nodeOrder.push(label);
      }
    }

    String(source || '').split(/\r?\n/).forEach(function (rawLine, index) {
      var line = rawLine.trim();
      if (!line) return;
      var separator = line.indexOf(':');
      if (separator < 0 || line.indexOf(':', separator + 1) >= 0) {
        errors.push({ code: 'invalid-line', line: index + 1, message: 'Baris ' + (index + 1) + ' harus memakai format "Simpul: anak1 anak2".' });
        return;
      }

      var parent = line.slice(0, separator).trim();
      var parentError = labelError(parent);
      if (parentError) {
        errors.push({ code: 'invalid-label', line: index + 1, node: parent, message: parentError });
        return;
      }
      if (declared[parent]) {
        errors.push({ code: 'duplicate-parent', line: index + 1, node: parent, message: 'Simpul ' + parent + ' didefinisikan lebih dari sekali.' });
        return;
      }

      var childLabels = line.slice(separator + 1).trim().split(/\s+/).filter(Boolean);
      var validChildren = [];
      var localChildren = makeObject();
      childLabels.forEach(function (child) {
        var childError = labelError(child);
        if (childError) {
          errors.push({ code: 'invalid-label', line: index + 1, node: child, message: childError });
        } else if (localChildren[child]) {
          errors.push({ code: 'duplicate-child', line: index + 1, node: child, message: 'Simpul ' + child + ' tercantum lebih dari sekali sebagai anak ' + parent + '.' });
        } else {
          localChildren[child] = true;
          validChildren.push(child);
        }
      });

      declared[parent] = true;
      addNode(parent);
      validChildren.forEach(addNode);
      children[parent] = validChildren;
    });

    if (nodeOrder.length > maxNodes) {
      errors.push({ code: 'too-many-nodes', message: 'Tree dibatasi maksimal ' + maxNodes + ' simpul.' });
    }

    var indegree = makeObject();
    nodeOrder.forEach(function (node) { indegree[node] = 0; });
    nodeOrder.forEach(function (node) {
      children[node].forEach(function (child) {
        indegree[child] += 1;
      });
    });

    var multipleParents = nodeOrder.filter(function (node) { return indegree[node] > 1; });
    multipleParents.forEach(function (node) {
      errors.push({ code: 'multiple-parents', node: node, message: 'Simpul ' + node + ' memiliki lebih dari satu parent.' });
    });

    var roots = nodeOrder.filter(function (node) { return indegree[node] === 0; });
    var color = makeObject();
    var cycles = [];
    function visit(node, path) {
      if (color[node] === 1) {
        cycles.push(path.concat(node));
        return;
      }
      if (color[node] === 2) return;
      color[node] = 1;
      children[node].forEach(function (child) { visit(child, path.concat(node)); });
      color[node] = 2;
    }
    nodeOrder.forEach(function (node) { visit(node, []); });
    cycles.forEach(function (cycle) {
      errors.push({ code: 'cycle', path: cycle, message: 'Siklus ditemukan: ' + cycle.join(' → ') + '.' });
    });

    var components = weakComponents(nodeOrder, children);
    if (roots.length > 1) {
      errors.push({
        code: 'forest',
        roots: roots.slice(),
        components: components.map(function (component) { return component.slice(); }),
        message: 'Input ini hutan (forest), bukan satu tree: ditemukan ' + roots.length + ' akar.'
      });
    }

    var reachable = makeObject();
    function markReachable(node) {
      if (reachable[node]) return;
      reachable[node] = true;
      children[node].forEach(markReachable);
    }
    if (roots.length === 1) markReachable(roots[0]);
    var isTree = nodeOrder.length > 0 &&
      roots.length === 1 &&
      multipleParents.length === 0 &&
      cycles.length === 0 &&
      nodeOrder.every(function (node) { return reachable[node]; }) &&
      errors.length === 0;

    return {
      children: children,
      nodes: nodeOrder.slice(),
      roots: roots,
      components: components,
      errors: errors,
      isTree: isTree
    };
  }

  function getGeneralProperties(tree) {
    if (!tree || !tree.isTree) {
      return { error: 'Properti hanya dapat dihitung untuk satu tree yang valid.' };
    }

    var parent = makeObject();
    var level = makeObject();
    var rootNode = tree.roots[0];
    level[rootNode] = 1;
    function assign(node) {
      tree.children[node].forEach(function (child) {
        parent[child] = node;
        level[child] = level[node] + 1;
        assign(child);
      });
    }
    assign(rootNode);

    var rows = tree.nodes.map(function (node) {
      var ancestors = [];
      var cursor = node;
      while (own(parent, cursor)) {
        cursor = parent[cursor];
        ancestors.unshift(cursor);
      }
      var descendants = [];
      function collect(current) {
        tree.children[current].forEach(function (child) {
          descendants.push(child);
          collect(child);
        });
      }
      collect(node);
      var nodeParent = own(parent, node) ? parent[node] : null;
      var siblings = nodeParent === null
        ? []
        : tree.children[nodeParent].filter(function (sibling) { return sibling !== node; });
      var nodeChildren = tree.children[node].slice();
      return {
        node: node,
        level: level[node],
        degree: nodeChildren.length,
        parent: nodeParent,
        children: nodeChildren,
        siblings: siblings,
        ancestors: ancestors,
        descendants: descendants,
        predecessor: nodeParent,
        successor: nodeChildren,
        isLeaf: nodeChildren.length === 0
      };
    });

    var maxLevel = rows.reduce(function (maximum, row) { return Math.max(maximum, row.level); }, 0);
    return {
      root: rootNode,
      rows: rows,
      nodeCount: rows.length,
      leaves: rows.filter(function (row) { return row.isLeaf; }).map(function (row) { return row.node; }),
      leafCount: rows.filter(function (row) { return row.isLeaf; }).length,
      maxDegree: rows.reduce(function (maximum, row) { return Math.max(maximum, row.degree); }, 0),
      maxLevel: maxLevel,
      height: maxLevel - 1
    };
  }

  function validateBinaryTree(tree) {
    var errors = [];
    if (!tree || !tree.nodes || typeof tree.nodes !== 'object') {
      return ['Representasi binary tree tidak valid.'];
    }
    if (tree.root === null || tree.root === undefined) {
      return Object.keys(tree.nodes).length ? ['Tree tidak memiliki akar.'] : [];
    }
    if (!own(tree.nodes, tree.root)) return ['Akar ' + tree.root + ' tidak ditemukan.'];

    var parent = makeObject();
    Object.keys(tree.nodes).forEach(function (node) {
      var entry = tree.nodes[node];
      if (!entry || typeof entry !== 'object') {
        errors.push('Data simpul ' + node + ' tidak valid.');
        return;
      }
      ['left', 'right'].forEach(function (side) {
        var child = entry[side];
        if (child === null || child === undefined) return;
        if (!own(tree.nodes, child)) {
          errors.push('Anak ' + child + ' dari ' + node + ' tidak ditemukan.');
        } else if (own(parent, child)) {
          errors.push('Simpul ' + child + ' memiliki lebih dari satu parent.');
        } else {
          parent[child] = node;
        }
      });
    });
    if (own(parent, tree.root)) errors.push('Akar tidak boleh memiliki parent.');

    var visiting = makeObject();
    var visited = makeObject();
    function walk(node) {
      if (visiting[node]) {
        errors.push('Siklus ditemukan pada simpul ' + node + '.');
        return;
      }
      if (visited[node]) return;
      visiting[node] = true;
      ['left', 'right'].forEach(function (side) {
        var child = tree.nodes[node][side];
        if (child !== null && child !== undefined && own(tree.nodes, child)) walk(child);
      });
      visiting[node] = false;
      visited[node] = true;
    }
    walk(tree.root);
    if (Object.keys(visited).length !== Object.keys(tree.nodes).length) {
      errors.push('Tree memiliki simpul yang tidak terhubung ke akar.');
    }
    return errors;
  }

  function parseBinaryTree(source, options) {
    options = options || {};
    var maxNodes = options.maxNodes === undefined ? MAX_NODES : options.maxNodes;
    var nodes = makeObject();
    var declared = makeObject();
    var errors = [];
    var order = [];

    function ensureNode(label) {
      if (!own(nodes, label)) {
        nodes[label] = { left: null, right: null };
        order.push(label);
      }
    }

    String(source || '').split(/\r?\n/).forEach(function (rawLine, index) {
      var line = rawLine.trim();
      if (!line) return;
      var separator = line.indexOf(':');
      if (separator < 0 || line.indexOf(':', separator + 1) >= 0) {
        errors.push({ code: 'invalid-line', line: index + 1, message: 'Baris ' + (index + 1) + ' harus memakai format "Simpul: kiri kanan".' });
        return;
      }
      var parent = line.slice(0, separator).trim();
      var parentError = labelError(parent);
      if (parentError) {
        errors.push({ code: 'invalid-label', line: index + 1, node: parent, message: parentError });
        return;
      }
      if (declared[parent]) {
        errors.push({ code: 'duplicate-parent', line: index + 1, node: parent, message: 'Simpul ' + parent + ' didefinisikan lebih dari sekali.' });
        return;
      }

      var childSlots = line.slice(separator + 1).trim().split(/\s+/).filter(Boolean);
      if (childSlots.length > 2) {
        errors.push({ code: 'too-many-children', line: index + 1, node: parent, message: 'Simpul binary hanya boleh memiliki anak kiri dan kanan.' });
        return;
      }
      declared[parent] = true;
      ensureNode(parent);
      for (var sideIndex = 0; sideIndex < childSlots.length; sideIndex++) {
        var child = childSlots[sideIndex];
        if (child === '-' || child === '–') continue;
        var childError = labelError(child);
        if (childError) {
          errors.push({ code: 'invalid-label', line: index + 1, node: child, message: childError });
          continue;
        }
        ensureNode(child);
        nodes[parent][sideIndex === 0 ? 'left' : 'right'] = child;
      }
    });

    if (order.length > maxNodes) {
      errors.push({ code: 'too-many-nodes', message: 'Binary tree dibatasi maksimal ' + maxNodes + ' simpul.' });
    }
    if (!order.length) {
      errors.push({ code: 'empty-tree', message: 'Input binary tree kosong; masukkan setidaknya satu simpul.' });
    }
    var indegree = makeObject();
    order.forEach(function (node) { indegree[node] = 0; });
    order.forEach(function (node) {
      ['left', 'right'].forEach(function (side) {
        var child = nodes[node][side];
        if (child !== null) indegree[child] += 1;
      });
    });
    var roots = order.filter(function (node) { return indegree[node] === 0; });
    if (roots.length > 1) {
      errors.push({ code: 'forest', roots: roots.slice(), message: 'Input ini hutan (forest), bukan satu binary tree.' });
    }
    if (order.length && roots.length === 0) {
      errors.push({ code: 'cycle', message: 'Binary tree tidak memiliki akar; kemungkinan terdapat siklus.' });
    }
    var tree = { root: roots.length === 1 ? roots[0] : null, nodes: nodes };
    validateBinaryTree(tree).forEach(function (message) {
      if (!errors.some(function (error) { return error.message === message; })) {
        errors.push({ code: 'invalid-tree', message: message });
      }
    });
    return { tree: tree, roots: roots, errors: errors, isTree: order.length > 0 && errors.length === 0 };
  }

  function traverseBinary(tree, order) {
    order = String(order || 'preorder').toLowerCase();
    var operations = {
      preorder: ['visit', 'left', 'right'],
      inorder: ['left', 'visit', 'right'],
      postorder: ['left', 'right', 'visit']
    };
    if (!operations[order]) {
      return { order: [], events: [], error: 'Jenis traversal harus preorder, inorder, atau postorder.' };
    }
    var validationErrors = validateBinaryTree(tree);
    if (validationErrors.length) return { order: [], events: [], error: validationErrors.join(' ') };

    var sequence = [];
    var events = [];
    var lineByOrder = {
      preorder: { visit: 1, left: 2, right: 3 },
      inorder: { left: 1, visit: 2, right: 3 },
      postorder: { left: 1, right: 2, visit: 3 }
    };
    function walk(node, stack) {
      if (node === null || node === undefined) return;
      var currentStack = stack.concat(node);
      events.push({ type: 'enter', node: node, depth: currentStack.length, stack: currentStack.slice() });
      operations[order].forEach(function (operation) {
        if (operation === 'visit') {
          sequence.push(node);
          events.push({
            type: 'visit',
            node: node,
            index: sequence.length,
            stack: currentStack.slice(),
            pseudocodeLine: lineByOrder[order].visit
          });
        } else {
          var child = tree.nodes[node][operation];
          events.push({
            type: 'descend',
            node: node,
            child: child === undefined ? null : child,
            branch: operation,
            stack: currentStack.slice(),
            pseudocodeLine: lineByOrder[order][operation]
          });
          walk(child, currentStack);
          events.push({ type: 'return', node: node, branch: operation, stack: currentStack.slice() });
        }
      });
      events.push({ type: 'leave', node: node, stack: currentStack.slice() });
    }
    walk(tree.root, []);
    return { order: sequence, events: events, error: null };
  }

  function traverseLevelOrder(tree) {
    var validationErrors = validateBinaryTree(tree);
    if (validationErrors.length) return { order: [], events: [], error: validationErrors.join(' ') };
    var order = [];
    var events = [];
    if (tree.root === null || tree.root === undefined) return { order: order, events: events, error: null };
    var queue = [tree.root];
    events.push({ type: 'enqueue', node: tree.root, stack: [], pseudocodeLine: 1 });
    while (queue.length) {
      var node = queue.shift();
      order.push(node);
      events.push({ type: 'visit', node: node, index: order.length, stack: [], pseudocodeLine: 1 });
      ['left', 'right'].forEach(function (side) {
        var child = tree.nodes[node][side];
        if (child === null || child === undefined) return;
        queue.push(child);
        events.push({
          type: 'enqueue',
          node: node,
          child: child,
          branch: side,
          stack: [],
          pseudocodeLine: 2
        });
      });
    }
    return { order: order, events: events, error: null };
  }

  function tokenizeSequence(input) {
    if (Array.isArray(input)) return input.map(function (value) { return String(value); });
    var text = String(input === undefined || input === null ? '' : input).trim();
    if (!text) return [];
    if (/[\s,]/.test(text)) return text.split(/[\s,]+/).filter(Boolean);
    return Array.from(text);
  }

  function compareValues(a, b, mode) {
    if (mode === 'numeric') return Number(a) - Number(b);
    var left = String(a).toUpperCase();
    var right = String(b).toUpperCase();
    return left < right ? -1 : (left > right ? 1 : 0);
  }

  function isBinarySearchTree(tree) {
    if (validateBinaryTree(tree).length || tree.root === null || tree.root === undefined) return false;
    var labels = Object.keys(tree.nodes);
    var numeric = labels.length > 0 && labels.every(function (label) {
      return label.trim() !== '' && Number.isFinite(Number(label));
    });
    var mode = numeric ? 'numeric' : 'alphabetical';
    function check(node, minimum, maximum) {
      if (node === null || node === undefined) return true;
      if (minimum !== null && compareValues(node, minimum, mode) <= 0) return false;
      if (maximum !== null && compareValues(node, maximum, mode) >= 0) return false;
      return check(tree.nodes[node].left, minimum, node) &&
        check(tree.nodes[node].right, node, maximum);
    }
    return check(tree.root, null, null);
  }

  function buildBst(input) {
    var values = tokenizeSequence(input);
    var errors = [];
    values.forEach(function (value) {
      var issue = labelError(value);
      if (issue) errors.push({ code: 'invalid-label', value: value, message: issue });
    });
    var numeric = values.length > 0 && values.every(function (value) {
      return value.trim() !== '' && Number.isFinite(Number(value));
    });
    var mode = numeric ? 'numeric' : 'alphabetical';
    var tree = { root: null, nodes: makeObject() };
    var events = [];
    var warnings = [];
    if (errors.length) return { tree: tree, events: events, warnings: warnings, errors: errors, comparison: mode };

    values.forEach(function (value) {
      if (tree.root === null) {
        tree.root = value;
        tree.nodes[value] = { left: null, right: null };
        events.push({
          type: 'insert',
          value: value,
          parent: null,
          branch: null,
          path: [],
          explanation: value + ' menjadi akar.'
        });
        return;
      }

      var current = tree.root;
      var path = [];
      var inserted = false;
      while (!inserted) {
        var comparison = compareValues(value, current, mode);
        if (comparison === 0) {
          var warning = 'Nilai duplikat ' + value + ' diabaikan.';
          warnings.push(warning);
          events.push({ type: 'duplicate', value: value, parent: current, path: path.slice(), explanation: warning });
          inserted = true;
          continue;
        }
        var branch = comparison < 0 ? 'left' : 'right';
        var step = {
          node: current,
          branch: branch,
          comparison: comparison < 0 ? '<' : '>',
          explanation: value + ' ' + (comparison < 0 ? '<' : '>') + ' ' + current + ' → ke subtree ' + (branch === 'left' ? 'kiri' : 'kanan')
        };
        path.push(step);
        var child = tree.nodes[current][branch];
        if (child === null) {
          tree.nodes[value] = { left: null, right: null };
          tree.nodes[current][branch] = value;
          var explanation = path.map(function (item) { return item.explanation; }).join('; ') +
            '; ' + branch + ' ' + current + ' kosong → ' + value + ' menjadi anak ' + (branch === 'left' ? 'kiri' : 'kanan') + ' ' + current + '.';
          events.push({
            type: 'insert',
            value: value,
            parent: current,
            branch: branch,
            path: path.slice(),
            explanation: explanation
          });
          inserted = true;
        } else {
          current = child;
        }
      }
    });
    if (Object.keys(tree.nodes).length > MAX_NODES) {
      errors.push({ code: 'too-many-nodes', message: 'Binary tree dibatasi maksimal ' + MAX_NODES + ' simpul.' });
    }
    return {
      tree: tree,
      events: events,
      warnings: warnings,
      errors: errors,
      comparison: mode,
      comparisonLabel: mode === 'numeric' ? 'numerik' : 'abjad (tanpa membedakan huruf besar/kecil)'
    };
  }

  function completeBinaryTree(count) {
    if (!Number.isInteger(count) || count < 0 || count > MAX_NODES) {
      return { tree: { root: null, nodes: makeObject() }, error: 'Jumlah simpul harus bilangan bulat 0–' + MAX_NODES + '.' };
    }
    var tree = { root: count ? '1' : null, nodes: makeObject() };
    for (var index = 1; index <= count; index++) {
      var label = String(index);
      tree.nodes[label] = {
        left: index * 2 <= count ? String(index * 2) : null,
        right: index * 2 + 1 <= count ? String(index * 2 + 1) : null
      };
    }
    return { tree: tree, error: null };
  }

  function collectBinaryNodes(tree, start) {
    var result = [];
    function visit(node) {
      if (node === null || node === undefined) return;
      result.push(node);
      visit(tree.nodes[node].left);
      visit(tree.nodes[node].right);
    }
    visit(start);
    return result;
  }

  function getBinaryProperties(tree) {
    var errors = validateBinaryTree(tree);
    if (errors.length) return { error: errors.join(' ') };
    if (tree.root === null || tree.root === undefined) {
      return {
        root: null, nodeCount: 0, leaves: [], leafCount: 0, height: 0, maxLevel: 0,
        levels: [], isComplete: true, isExtended: true, isPerfect: true, isSkewed: true,
        leftSubtree: [], rightSubtree: [], error: null
      };
    }

    var counts = [];
    var queue = [{ node: tree.root, level: 1 }];
    var hasGap = false;
    var complete = true;
    var leaves = [];
    var maxDegree = 0;
    var maximumLevel = 0;
    while (queue.length) {
      var current = queue.shift();
      var node = current.node;
      var level = current.level;
      maximumLevel = Math.max(maximumLevel, level);
      counts[level - 1] = (counts[level - 1] || 0) + 1;
      var left = tree.nodes[node].left || null;
      var right = tree.nodes[node].right || null;
      var degree = (left ? 1 : 0) + (right ? 1 : 0);
      maxDegree = Math.max(maxDegree, degree);
      if (degree === 0) leaves.push(node);
      [left, right].forEach(function (child) {
        if (!child) {
          hasGap = true;
          return;
        }
        if (hasGap) complete = false;
        queue.push({ node: child, level: level + 1 });
      });
    }

    var levelRows = counts.map(function (actual, index) {
      var maximum = Math.pow(2, index);
      return { level: index + 1, actual: actual, maximum: maximum, fullness: actual / maximum };
    });
    var allInternalHaveTwo = Object.keys(tree.nodes).every(function (node) {
      var left = tree.nodes[node].left;
      var right = tree.nodes[node].right;
      return (left === null || left === undefined) === (right === null || right === undefined);
    });
    var allNodesHaveAtMostOneChild = Object.keys(tree.nodes).every(function (node) {
      return !(tree.nodes[node].left && tree.nodes[node].right);
    });
    var perfect = complete && levelRows.every(function (row) { return row.actual === row.maximum; });

    return {
      root: tree.root,
      nodeCount: Object.keys(tree.nodes).length,
      leaves: leaves,
      leafCount: leaves.length,
      height: maximumLevel - 1,
      maxLevel: maximumLevel,
      maxDegree: maxDegree,
      levels: levelRows,
      isComplete: complete,
      isExtended: allInternalHaveTwo,
      isPerfect: perfect,
      isSkewed: allNodesHaveAtMostOneChild,
      leftSubtree: tree.nodes[tree.root].left ? collectBinaryNodes(tree, tree.nodes[tree.root].left) : [],
      rightSubtree: tree.nodes[tree.root].right ? collectBinaryNodes(tree, tree.nodes[tree.root].right) : [],
      error: null
    };
  }

  function extendBinaryTree(tree) {
    var errors = validateBinaryTree(tree);
    if (errors.length) return { tree: null, internalCount: 0, externalCount: 0, error: errors.join(' ') };
    var extended = { root: tree.root, nodes: makeObject() };
    Object.keys(tree.nodes).forEach(function (node) {
      extended.nodes[node] = {
        left: tree.nodes[node].left || null,
        right: tree.nodes[node].right || null,
        external: false
      };
    });
    var externalCount = 0;
    Object.keys(tree.nodes).forEach(function (node) {
      ['left', 'right'].forEach(function (side) {
        if (extended.nodes[node][side] !== null) return;
        var label;
        do {
          externalCount += 1;
          label = '□' + externalCount;
        } while (own(extended.nodes, label));
        extended.nodes[label] = { left: null, right: null, external: true };
        extended.nodes[node][side] = label;
      });
    });
    return {
      tree: extended,
      internalCount: Object.keys(tree.nodes).length,
      externalCount: externalCount,
      invariantHolds: externalCount === Object.keys(tree.nodes).length + 1,
      error: null
    };
  }

  function areSimilar(first, second) {
    var firstErrors = validateBinaryTree(first);
    var secondErrors = validateBinaryTree(second);
    if (firstErrors.length || secondErrors.length) {
      return { similar: false, firstDifferencePath: null, error: firstErrors.concat(secondErrors).join(' ') };
    }
    function compare(a, b, path) {
      if (a === null || a === undefined || b === null || b === undefined) {
        return a === b ? null : path;
      }
      return compare(first.nodes[a].left || null, second.nodes[b].left || null, path + '.left') ||
        compare(first.nodes[a].right || null, second.nodes[b].right || null, path + '.right');
    }
    if (first.root === null || first.root === undefined || second.root === null || second.root === undefined) {
      var sameEmpty = first.root === second.root;
      return { similar: sameEmpty, firstDifferencePath: sameEmpty ? null : 'root', error: null };
    }
    var difference = compare(first.root, second.root, 'root');
    return { similar: difference === null, firstDifferencePath: difference, error: null };
  }

  function traversalTokens(input) {
    return tokenizeSequence(input);
  }

  function reconstructFromTraversals(kind, firstInput, inorderInput) {
    kind = String(kind || '').toLowerCase();
    if (kind !== 'preorder' && kind !== 'postorder') {
      return { tree: null, events: [], traversals: null, error: 'Rekonstruksi harus memakai preorder+inorder atau postorder+inorder.' };
    }
    var first = traversalTokens(firstInput);
    var inorder = traversalTokens(inorderInput);
    var firstName = kind;
    var otherName = kind === 'preorder' ? 'postorder' : 'preorder';
    var invalidLabel = first.concat(inorder).map(function (label) {
      return { label: label, error: labelError(label) };
    }).find(function (entry) { return entry.error; });
    if (invalidLabel) {
      return { tree: null, events: [], traversals: null, error: 'Label "' + invalidLabel.label + '": ' + invalidLabel.error };
    }
    if (first.length !== inorder.length) {
      return { tree: null, events: [], traversals: null, error: 'Panjang ' + firstName + ' dan inorder harus sama.' };
    }
    var seenFirst = makeObject();
    var seenInorder = makeObject();
    for (var i = 0; i < first.length; i++) {
      if (own(seenFirst, first[i])) {
        return { tree: null, events: [], traversals: null, error: 'Label duplikat "' + first[i] + '" tidak dapat direkonstruksi secara unik.' };
      }
      seenFirst[first[i]] = true;
    }
    for (var j = 0; j < inorder.length; j++) {
      if (own(seenInorder, inorder[j])) {
        return { tree: null, events: [], traversals: null, error: 'Label duplikat "' + inorder[j] + '" tidak dapat direkonstruksi secara unik.' };
      }
      seenInorder[inorder[j]] = true;
    }
    if (first.some(function (label) { return !own(seenInorder, label); }) ||
        inorder.some(function (label) { return !own(seenFirst, label); })) {
      return { tree: null, events: [], traversals: null, error: 'Himpunan label pada kedua traversal harus sama.' };
    }
    if (first.length > MAX_NODES) {
      return { tree: null, events: [], traversals: null, error: 'Rekonstruksi dibatasi maksimal ' + MAX_NODES + ' simpul.' };
    }

    var index = makeObject();
    inorder.forEach(function (label, position) { index[label] = position; });
    var nodes = makeObject();
    var events = [];
    var cursor = kind === 'preorder' ? 0 : first.length - 1;
    var failure = null;
    function build(low, high) {
      if (low > high) return null;
      if ((kind === 'preorder' && cursor >= first.length) || (kind === 'postorder' && cursor < 0)) {
        failure = 'Urutan traversal tidak konsisten dengan inorder pada rentang ' + (low + 1) + '–' + (high + 1) + '.';
        return null;
      }
      var label = first[cursor];
      cursor += kind === 'preorder' ? 1 : -1;
      var split = index[label];
      if (split < low || split > high) {
        failure = 'Urutan tidak konsisten: simpul ' + label + ' berada di luar bagian inorder yang seharusnya.';
        return null;
      }
      nodes[label] = { left: null, right: null };
      events.push({
        type: 'choose-root',
        node: label,
        source: firstName,
        inorderRange: inorder.slice(low, high + 1),
        left: inorder.slice(low, split),
        right: inorder.slice(split + 1, high + 1),
        explanation: 'Ambil ' + label + ' dari ' + firstName + '; di inorder, pisahkan bagian kiri dan kanan.'
      });
      if (kind === 'preorder') {
        var left = build(low, split - 1);
        var right = build(split + 1, high);
      } else {
        right = build(split + 1, high);
        left = build(low, split - 1);
      }
      if (failure) return null;
      nodes[label].left = left;
      nodes[label].right = right;
      return label;
    }
    var rootNode = build(0, inorder.length - 1);
    if (!failure && cursor !== (kind === 'preorder' ? first.length : -1)) {
      failure = 'Tidak semua simpul pada traversal dapat digunakan.';
    }
    if (failure) return { tree: null, events: events, traversals: null, error: failure };

    var tree = { root: rootNode, nodes: nodes };
    var other = traverseBinary(tree, otherName);
    var traversal = traverseBinary(tree, kind);
    return {
      tree: tree,
      events: events,
      traversals: {
        preorder: kind === 'preorder' ? first.slice() : other.order,
        inorder: inorder.slice(),
        postorder: kind === 'postorder' ? first.slice() : other.order
      },
      verified: traversal.order.join('') === first.join('') &&
        traverseBinary(tree, 'inorder').order.join('') === inorder.join(''),
      error: null
    };
  }

  function reconstructWithoutInorder() {
    return {
      tree: null,
      events: [],
      traversals: null,
      error: 'Tidak cukup/tidak unik; salah satu penelusuran harus inorder. Contoh preorder AB dan postorder BA dapat membentuk A(B,–) maupun A(–,B).'
    };
  }

  return {
    MAX_LABEL_LENGTH: MAX_LABEL_LENGTH,
    MAX_NODES: MAX_NODES,
    parseGeneralTree: parseGeneralTree,
    getGeneralProperties: getGeneralProperties,
    validateBinaryTree: validateBinaryTree,
    parseBinaryTree: parseBinaryTree,
    traverseBinary: traverseBinary,
    traverseLevelOrder: traverseLevelOrder,
    tokenizeSequence: tokenizeSequence,
    buildBst: buildBst,
    isBinarySearchTree: isBinarySearchTree,
    completeBinaryTree: completeBinaryTree,
    getBinaryProperties: getBinaryProperties,
    extendBinaryTree: extendBinaryTree,
    areSimilar: areSimilar,
    reconstructFromTraversals: reconstructFromTraversals,
    reconstructWithoutInorder: reconstructWithoutInorder
  };
});

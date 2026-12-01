(function () {
  'use strict';

  var $ = function (id) { return document.getElementById(id); };
  var Tree = window.TreeLearning;
  var state = {
    general: null,
    generalProperties: null,
    generalSelected: null,
    generalSort: 'node',
    binary: null,
    binaryEvents: [],
    binaryEventIndex: -1,
    binaryWarnings: [],
    binarySelectedNode: null,
    binaryFormulaHighlight: Object.create(null),
    binaryTimer: null,
    traversal: null,
    traversalTree: null,
    traversalEvents: [],
    traversalIndex: -1,
    traversalTimer: null,
    reconstruction: null,
    reconstructionEvents: [],
    reconstructionIndex: -1,
    reconstructionTimer: null,
    practice: null
  };

  function esc(value) {
    return String(value === null || value === undefined ? '' : value)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  function showError(id, messages) {
    var box = $(id);
    if (!box) return;
    var list = Array.isArray(messages) ? messages : [messages];
    list = list.filter(Boolean);
    box.textContent = list.join(' ');
    box.classList.toggle('visible', list.length > 0);
  }

  function setText(id, value) {
    var element = $(id);
    if (element) element.textContent = String(value);
  }

  function stat(label, value) {
    return '<div class="tl-stat"><small>' + esc(label) + '</small><strong>' + esc(value) + '</strong></div>';
  }

  function childrenFor(model, node) {
    if (model.kind === 'general') return (model.children[node] || []).slice();
    var entry = model.nodes[node] || {};
    return [entry.left, entry.right].filter(function (child) { return child !== null && child !== undefined; });
  }

  function renderTree(svg, model, options) {
    options = options || {};
    if (!svg || !model) return;
    var roots = model.kind === 'general' ? (model.roots || []) : (model.root ? [model.root] : []);
    var coords = Object.create(null);
    var cursor = 0;
    var maxLevel = 1;
    var seen = Object.create(null);
    var spacingX = options.compact ? 54 : 86;
    var spacingY = options.compact ? 54 : 88;
    var radius = options.compact ? 13 : 21;

    function assign(node, depth) {
      if (seen[node]) return coords[node] ? coords[node].x : 0;
      seen[node] = true;
      maxLevel = Math.max(maxLevel, depth);
      var children = childrenFor(model, node);
      var xs = children.map(function (child) { return assign(child, depth + 1); });
      var x = xs.length ? xs.reduce(function (sum, item) { return sum + item; }, 0) / xs.length : cursor++;
      coords[node] = { x: x, depth: depth };
      return x;
    }

    roots.forEach(function (root) { assign(root, 1); cursor += 0.65; });
    var width = Math.max(options.compact ? 280 : 520, cursor * spacingX + 80);
    var height = Math.max(options.compact ? 190 : 300, maxLevel * spacingY + 65);
    var nodeX = Object.create(null);
    Object.keys(coords).forEach(function (node) {
      nodeX[node] = {
        x: 42 + coords[node].x * spacingX,
        y: 34 + (coords[node].depth - 1) * spacingY
      };
    });
    $('manual-editor').classList.toggle('tl-hidden', $('binary-mode').value !== 'manual' || !state.binary);

    var edgeMarkup = '';
    Object.keys(nodeX).forEach(function (node) {
      childrenFor(model, node).forEach(function (child) {
        if (!nodeX[child]) return;
        edgeMarkup += '<line x1="' + nodeX[node].x + '" y1="' + (nodeX[node].y + radius) +
          '" x2="' + nodeX[child].x + '" y2="' + (nodeX[child].y - radius) +
          '" stroke="var(--glass-border)" stroke-width="' + (options.activePath && options.activePath.indexOf(child) >= 0 ? 4 : 2) + '"/>';
      });
    });

    var nodesMarkup = '';
    Object.keys(nodeX).forEach(function (node) {
      var status = options.status || {};
      var fill = 'var(--accent)';
      if (status.visited && status.visited[node]) fill = '#22a06b';
      if (status.ancestors && status.ancestors[node]) fill = '#d99b18';
      if (status.descendants && status.descendants[node]) fill = '#22a06b';
      if (status.siblings && status.siblings[node]) fill = '#a855f7';
      if (status.highlight && status.highlight[node]) fill = status.highlight[node];
      if (status.active === node) fill = '#e49b17';
      if (status.selected === node) fill = '#567bf3';
      var isExternal = model.nodes[node] && model.nodes[node].external;
      var shape = isExternal
        ? '<rect x="' + (nodeX[node].x - radius) + '" y="' + (nodeX[node].y - radius) + '" width="' + (radius * 2) + '" height="' + (radius * 2) + '" rx="3" fill="var(--bg-elevated)" stroke="var(--text-muted)" stroke-width="2"/>'
        : '<circle cx="' + nodeX[node].x + '" cy="' + nodeX[node].y + '" r="' + radius + '" fill="' + fill + '" data-base-fill="' + fill + '" stroke="var(--bg-base)" stroke-width="2"/>';
      var numbering = status.numbering && status.numbering[node] ? '<text x="' + (nodeX[node].x + radius - 1) + '" y="' + (nodeX[node].y - radius + 3) + '" text-anchor="middle" font-size="' + (options.compact ? 8 : 10) + '" fill="var(--text-primary)">' + status.numbering[node] + '</text>' : '';
      nodesMarkup += '<g data-node="' + esc(node) + '" tabindex="0" role="button" aria-label="Simpul ' + esc(node) + '">' +
        shape + '<text x="' + nodeX[node].x + '" y="' + (nodeX[node].y + (options.compact ? 4 : 5)) +
        '" text-anchor="middle" font-size="' + (options.compact ? 10 : 14) + '" font-weight="700">' + esc(node) + '</text>' +
        numbering + '</g>';
    });

    var levels = '';
    if (options.showLevels) {
      for (var level = 1; level <= maxLevel; level++) {
        var y = 34 + (level - 1) * spacingY + 4;
        levels += '<text x="' + (width - 72) + '" y="' + y + '" font-size="10" text-anchor="end" fill="var(--text-muted)">Level ' + level + '</text>';
      }
    }
    svg.setAttribute('viewBox', '0 0 ' + width + ' ' + height);
    svg.innerHTML = '<title>' + esc(options.title || 'Visualisasi tree') + '</title>' + edgeMarkup + levels + nodesMarkup;
    if (options.onSelect) {
      svg.querySelectorAll('[data-node]').forEach(function (element) {
        var select = function () { options.onSelect(element.getAttribute('data-node')); };
        element.addEventListener('click', select);
        element.addEventListener('keydown', function (event) {
          if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            select();
          }
        });
      });
    }
  }

  function generalModel(parsed) {
    return { kind: 'general', roots: parsed.roots, children: parsed.children, nodes: {} };
  }

  function binaryModel(tree) {
    return { kind: 'binary', root: tree.root, nodes: tree.nodes };
  }

  function listText(values) {
    return values && values.length ? values.join(', ') : '—';
  }

  function nodeStatus(selected, properties) {
    var status = { selected: selected, ancestors: Object.create(null), descendants: Object.create(null), siblings: Object.create(null) };
    var row = properties && properties.rows.find(function (item) { return item.node === selected; });
    if (!row) return status;
    row.ancestors.forEach(function (node) { status.ancestors[node] = true; });
    row.descendants.forEach(function (node) { status.descendants[node] = true; });
    row.siblings.forEach(function (node) { status.siblings[node] = true; });
    return status;
  }

  function renderGeneralDetail() {
    var tree = state.general;
    var properties = state.generalProperties;
    var selected = state.generalSelected;
    if (tree && tree.nodes.length && tree.roots.length &&
        !tree.errors.some(function (error) { return error.code === 'cycle'; })) {
      renderTree($('general-svg'), generalModel(tree), {
        showLevels: true,
        status: properties ? nodeStatus(selected, properties) : {},
        title: 'Tree umum dengan lajur level',
        onSelect: function (node) {
          state.generalSelected = node;
          renderGeneralDetail();
        }
      });
    } else {
      $('general-svg').innerHTML = '';
    }

    if (!properties || !selected) {
      setText('general-detail', 'Pilih simpul pada gambar atau tabel untuk melihat properti.');
      return;
    }
    var row = properties.rows.find(function (item) { return item.node === selected; });
    if (!row) return;
    $('general-detail').innerHTML =
      '<strong>Simpul ' + esc(row.node) + '</strong> · level ' + row.level + ' · derajat ' + row.degree +
      ' · ' + (row.isLeaf ? 'daun' : 'bukan daun') + '<br>' +
      'Parent / predecessor: ' + esc(row.parent || '—') + '<br>' +
      'Anak / successor: ' + esc(listText(row.children)) + '<br>' +
      'Sibling: ' + esc(listText(row.siblings)) + '<br>' +
      'Ancestor (akar → parent): ' + esc(listText(row.ancestors)) + '<br>' +
      'Descendant: ' + esc(listText(row.descendants));
  }

  function renderGeneralTable() {
    var container = $('general-table');
    var properties = state.generalProperties;
    if (!properties) {
      container.innerHTML = '';
      return;
    }
    var rows = properties.rows.slice().sort(function (a, b) {
      var left = a[state.generalSort];
      var right = b[state.generalSort];
      if (Array.isArray(left)) left = left.join(',');
      if (Array.isArray(right)) right = right.join(',');
      if (typeof left === 'number' && typeof right === 'number') return left - right;
      return String(left || '').localeCompare(String(right || ''), 'id');
    });
    var columns = [
      ['node', 'Simpul'], ['level', 'Level'], ['degree', 'Derajat'], ['parent', 'Parent'],
      ['predecessor', 'Predecessor'], ['children', 'Anak'], ['successor', 'Successor'],
      ['siblings', 'Sibling'], ['ancestors', 'Ancestor'], ['descendants', 'Descendant']
    ];
    var html = '<table class="tl-table"><caption class="tl-muted">Pilih judul kolom untuk mengurutkan; pilih simpul untuk detail.</caption><thead><tr>';
    columns.forEach(function (column) {
      html += '<th><button class="tl-node-button" type="button" data-sort="' + column[0] + '">' + column[1] + '</button></th>';
    });
    html += '<th>Daun</th></tr></thead><tbody>';
    rows.forEach(function (row) {
      html += '<tr><td><button class="tl-node-button" type="button" data-select="' + esc(row.node) + '">' + esc(row.node) + '</button></td>' +
        '<td>' + row.level + '</td><td>' + row.degree + '</td><td>' + esc(row.parent || '—') + '</td>' +
        '<td>' + esc(row.predecessor || '—') + '</td><td>' + esc(listText(row.children)) + '</td>' +
        '<td>' + esc(listText(row.successor)) + '</td><td>' + esc(listText(row.siblings)) + '</td>' +
        '<td>' + esc(listText(row.ancestors)) + '</td><td>' + esc(listText(row.descendants)) + '</td>' +
        '<td>' + (row.isLeaf ? 'Ya' : 'Tidak') + '</td></tr>';
    });
    html += '</tbody></table>';
    container.innerHTML = html;
    container.querySelectorAll('[data-sort]').forEach(function (button) {
      button.addEventListener('click', function () {
        state.generalSort = button.getAttribute('data-sort');
        renderGeneralTable();
      });
    });
    container.querySelectorAll('[data-select]').forEach(function (button) {
      button.addEventListener('click', function () {
        state.generalSelected = button.getAttribute('data-select');
        renderGeneralDetail();
      });
    });
  }

  function buildGeneral() {
    var parsed = Tree.parseGeneralTree($('general-input').value);
    state.general = parsed;
    state.generalProperties = parsed.isTree ? Tree.getGeneralProperties(parsed) : null;
    state.generalSelected = parsed.isTree ? parsed.roots[0] : null;
    showError('general-error', parsed.errors.map(function (error) { return error.message; }));
    $('general-summary').innerHTML = state.generalProperties
      ? stat('Jumlah simpul', state.generalProperties.nodeCount) +
        stat('Jumlah daun', state.generalProperties.leafCount) +
        stat('Derajat maksimum', state.generalProperties.maxDegree) +
        stat('Level maksimum', state.generalProperties.maxLevel) +
        stat('Tinggi / depth', state.generalProperties.height)
      : (parsed.nodes.length ? stat('Simpul ditemukan', parsed.nodes.length) + stat('Akar', listText(parsed.roots)) : '');
    if (parsed.errors.some(function (error) { return error.code === 'forest'; })) {
      $('general-forest').textContent = parsed.components.map(function (items, index) {
        return 'Komponen ' + (index + 1) + ': ' + items.join(', ');
      }).join(' · ');
    } else {
      $('general-forest').textContent = parsed.nodes.length ? '' : 'Input kosong. Masukkan satu simpul atau lebih.';
    }
    renderGeneralTable();
    renderGeneralDetail();
  }

  var generalExamples = {
    dict: 'A: B C\nB: D E\nC: F G H\nD: I\nE: J K\nG: L M\nM: N O',
    single: 'A:',
    skew: 'A: B\nB: C\nC: D\nD: E',
    wide: 'A: B C D E F G\nB:\nC:\nD:\nE:\nF:\nG:'
  };

  function stopTimer(name) {
    if (state[name]) {
      clearInterval(state[name]);
      state[name] = null;
    }
  }

  function partialBst(events, endIndex) {
    var tree = { root: null, nodes: Object.create(null) };
    events.slice(0, endIndex + 1).forEach(function (event) {
      if (event.type !== 'insert') return;
      tree.nodes[event.value] = { left: null, right: null };
      if (event.parent === null) tree.root = event.value;
      else tree.nodes[event.parent][event.branch] = event.value;
    });
    return tree;
  }

  function renderBinary() {
    if (!state.binary) return;
    var displayTree = state.binaryEvents.length
      ? partialBst(state.binaryEvents, state.binaryEventIndex)
      : state.binary;
    renderTree($('binary-svg'), binaryModel(displayTree), {
      title: 'Binary tree',
      status: { selected: state.binarySelectedNode, highlight: state.binaryFormulaHighlight },
      onSelect: function (node) {
        state.binarySelectedNode = node;
        $('manual-selected').value = node;
        renderBinary();
      }
    });
    var properties = Tree.getBinaryProperties(state.binary);
    if (properties.error) {
      showError('binary-error', properties.error);
      return;
    }
    $('binary-summary').innerHTML =
      stat('Akar', properties.root || '—') + stat('Jumlah simpul', properties.nodeCount) +
      stat('Tinggi', properties.height) + stat('Jumlah daun', properties.leafCount) +
      stat('Complete', properties.isComplete ? 'Ya' : 'Tidak') +
      stat('Extended 2-tree', properties.isExtended ? 'Ya' : 'Tidak') +
      stat('Penuh / sempurna', properties.isPerfect ? 'Ya' : 'Tidak') +
      stat('Miring', properties.isSkewed ? 'Ya' : 'Tidak') +
      stat('Subtree kiri akar', listText(properties.leftSubtree)) +
      stat('Subtree kanan akar', listText(properties.rightSubtree));
    var html = '<table class="tl-table"><thead><tr><th>Level</th><th>Simpul aktual</th><th>Maksimum 2^(N−1)</th><th>Keterisian</th></tr></thead><tbody>';
    properties.levels.forEach(function (level) {
      html += '<tr><td>' + level.level + '</td><td>' + level.actual + '</td><td>' + level.maximum + '</td><td>' + Math.round(level.fullness * 100) + '%</td></tr>';
    });
    html += '<tr><th>Total</th><th>' + properties.nodeCount + '</th><th>2^' + properties.maxLevel + ' − 1 = ' +
      (Math.pow(2, properties.maxLevel) - 1) + '</th><th>' +
      Math.round(properties.nodeCount / (Math.pow(2, properties.maxLevel) - 1) * 100) + '%</th></tr></tbody></table>';
    $('binary-levels').innerHTML = html;
    $('binary-nodes').innerHTML = '<table class="tl-table"><thead><tr><th>Simpul</th><th>Anak kiri</th><th>Anak kanan</th></tr></thead><tbody>' +
      Object.keys(state.binary.nodes).map(function (node) {
        return '<tr><th>' + esc(node) + '</th><td>' + esc(state.binary.nodes[node].left || '—') +
          '</td><td>' + esc(state.binary.nodes[node].right || '—') + '</td></tr>';
      }).join('') + '</tbody></table>';
    if (state.binaryEvents.length) {
      var event = state.binaryEvents[state.binaryEventIndex];
      setText('binary-step', (event ? event.explanation : 'Mundur ke keadaan sebelum penyisipan pertama.') +
        (state.binaryWarnings.length ? ' Peringatan: ' + state.binaryWarnings.join(' ') : ''));
    } else {
      setText('binary-step', 'Tree dibangun dari input; tidak ada urutan sisip untuk diputar.' +
        (state.binaryWarnings.length ? ' Peringatan: ' + state.binaryWarnings.join(' ') : ''));
    }
    updateCurrentTree();
  }

  function updateCurrentTree() {
    state.traversalTree = state.binary;
  }

  function buildBinary() {
    stopTimer('binaryTimer');
    state.binaryEvents = [];
    state.binaryEventIndex = -1;
    state.binaryWarnings = [];
    state.binarySelectedNode = null;
    state.binaryFormulaHighlight = Object.create(null);
    var mode = $('binary-mode').value;
    var result;
    if (mode === 'bst') {
      result = Tree.buildBst($('bst-input').value);
      if (result.errors.length) {
        showError('binary-error', result.errors.map(function (error) { return error.message; }));
        return;
      }
      if (!result.tree.root) {
        showError('binary-error', 'Masukkan setidaknya satu nilai untuk membangun BST.');
        return;
      }
      state.binary = result.tree;
      state.binaryEvents = result.events;
      state.binaryEventIndex = result.events.length - 1;
      state.binaryWarnings = result.warnings;
      state.binarySelectedNode = result.tree.root;
      showError('binary-error', []);
      setText('binary-formula', 'Urutan dibandingkan secara ' + result.comparisonLabel + '. Duplikat diabaikan.');
    } else if (mode === 'manual') {
      result = Tree.parseBinaryTree($('manual-input').value);
      if (!result.isTree) {
        showError('binary-error', result.errors.map(function (error) { return error.message; }));
        if (result.roots.length > 1) setText('binary-step', 'Akar ditemukan: ' + result.roots.join(', ') + '. Input membentuk forest.');
        return;
      }
      state.binary = result.tree;
      state.binarySelectedNode = result.tree.root;
      showError('binary-error', []);
    } else {
      var count = Number($('complete-count').value);
      if (!Number.isInteger(count) || count < 1 || count > Tree.MAX_NODES) {
        showError('binary-error', 'Jumlah simpul complete tree harus bilangan bulat 1–' + Tree.MAX_NODES + '.');
        return;
      }
      result = Tree.completeBinaryTree(count);
      if (result.error) {
        showError('binary-error', result.error);
        return;
      }
      state.binary = result.tree;
      state.binarySelectedNode = result.tree.root;
      showError('binary-error', []);
    }
    $('binary-extended').innerHTML = '';
    renderBinary();
    updateAllTraversal();
  }

  function setBinaryMode() {
    var mode = $('binary-mode').value;
    $('bst-field').classList.toggle('tl-hidden', mode !== 'bst');
    $('manual-field').classList.toggle('tl-hidden', mode !== 'manual');
    $('complete-field').classList.toggle('tl-hidden', mode !== 'complete');
    $('manual-editor').classList.toggle('tl-hidden', mode !== 'manual' || !state.binary);
  }

  var binaryExamples = {
    bst: function () { $('binary-mode').value = 'bst'; $('bst-input').value = 'H A K C B L J'; },
    g2: function () {
      $('binary-mode').value = 'manual';
      var result = Tree.reconstructFromTraversals('preorder', 'ABDEHCFGIKJ', 'DBHEAFCKIGJ');
      $('manual-input').value = binaryToText(result.tree);
    },
    complete: function () { $('binary-mode').value = 'complete'; $('complete-count').value = '12'; },
    extended: function () {
      $('binary-mode').value = 'manual';
      $('manual-input').value = 'A: B C\nB: D E\nC: F -';
    }
  };

  function binaryToText(tree) {
    if (!tree || !tree.root) return '';
    return Object.keys(tree.nodes).map(function (node) {
      var entry = tree.nodes[node];
      return node + ': ' + (entry.left || '-') + ' ' + (entry.right || '-');
    }).join('\n');
  }

  function addManualChild() {
    if (!state.binary || !state.binarySelectedNode) {
      showError('binary-error', 'Pilih simpul induk pada gambar terlebih dahulu.');
      return;
    }
    var parent = state.binarySelectedNode;
    var side = $('manual-side').value;
    var label = $('manual-new-node').value.trim();
    if (!label || label.length > 3 || /\s|:/.test(label) || label === '-' || label === '–') {
      showError('binary-error', 'Label simpul wajib diisi, maksimal 3 karakter, tanpa spasi atau titik dua.');
      return;
    }
    if (Object.prototype.hasOwnProperty.call(state.binary.nodes, label)) {
      showError('binary-error', 'Label ' + label + ' sudah digunakan.');
      return;
    }
    if (state.binary.nodes[parent][side]) {
      showError('binary-error', 'Anak ' + (side === 'left' ? 'kiri' : 'kanan') + ' simpul ' + parent + ' sudah terisi.');
      return;
    }
    if (Object.keys(state.binary.nodes).length >= Tree.MAX_NODES) {
      showError('binary-error', 'Tree dibatasi maksimal ' + Tree.MAX_NODES + ' simpul.');
      return;
    }
    state.binary.nodes[parent][side] = label;
    state.binary.nodes[label] = { left: null, right: null };
    state.binarySelectedNode = label;
    state.binaryEvents = [];
    state.binaryEventIndex = -1;
    state.binaryWarnings = [];
    state.binaryFormulaHighlight = Object.create(null);
    $('manual-new-node').value = '';
    $('manual-selected').value = label;
    $('manual-input').value = binaryToText(state.binary);
    showError('binary-error', []);
    renderBinary();
    updateAllTraversal();
  }

  function deleteManualNode() {
    var selected = state.binarySelectedNode;
    if (!state.binary || !selected) {
      showError('binary-error', 'Pilih simpul yang akan dihapus pada gambar.');
      return;
    }
    var parent = null;
    var parentSide = null;
    Object.keys(state.binary.nodes).some(function (node) {
      return ['left', 'right'].some(function (side) {
        if (state.binary.nodes[node][side] === selected) {
          parent = node;
          parentSide = side;
          return true;
        }
        return false;
      });
    });
    var removed = [];
    function removeSubtree(node) {
      if (!node || !state.binary.nodes[node]) return;
      removeSubtree(state.binary.nodes[node].left);
      removeSubtree(state.binary.nodes[node].right);
      removed.push(node);
      delete state.binary.nodes[node];
    }
    removeSubtree(selected);
    if (parent) state.binary.nodes[parent][parentSide] = null;
    else state.binary.root = null;
    state.binarySelectedNode = parent;
    state.binaryEvents = [];
    state.binaryEventIndex = -1;
    state.binaryFormulaHighlight = Object.create(null);
    $('manual-input').value = binaryToText(state.binary);
    $('manual-selected').value = parent || '';
    showError('binary-error', []);
    setText('binary-step', 'Simpul dihapus: ' + removed.join(', ') + '.');
    renderBinary();
    updateAllTraversal();
  }

  function selectedTraversalTree() {
    if ($('traversal-source').value === 'current') return state.binary;
    var parsed = Tree.parseBinaryTree($('traversal-manual').value);
    if (!parsed.isTree) {
      showError('traversal-error', parsed.errors.map(function (error) { return error.message; }));
      return null;
    }
    return parsed.tree;
  }

  function makeTraversal(order, tree) {
    return order === 'level' ? Tree.traverseLevelOrder(tree) : Tree.traverseBinary(tree, order);
  }

  function currentTraversalStatus() {
    var visited = Object.create(null);
    var numbering = Object.create(null);
    var active = null;
    var stack = [];
    var current = state.traversalEvents[state.traversalIndex];
    state.traversalEvents.slice(0, state.traversalIndex + 1).forEach(function (event) {
      if (event.type === 'visit') {
        visited[event.node] = true;
        numbering[event.node] = event.index;
      }
    });
    if (current) {
      active = current.node || current.child || null;
      stack = current.stack || [];
    }
    return { visited: visited, numbering: numbering, active: active, path: stack };
  }

  function renderTraversalFrame() {
    if (!state.traversalTree) return;
    var status = currentTraversalStatus();
    renderTree($('traversal-svg'), binaryModel(state.traversalTree), {
      status: status,
      activePath: status.path,
      title: 'Langkah traversal'
    });
    var event = state.traversalEvents[state.traversalIndex];
    if (!event) {
      setText('traversal-explanation', 'Belum ada langkah yang dijalankan.');
      setText('traversal-stack', 'Belum dimulai.');
      return;
    }
    var description = '';
    if (event.type === 'visit') description = 'Proses simpul ' + event.node + ' pada urutan ke-' + event.index + '.';
    else if (event.type === 'enter') description = 'Masuk ke pemanggilan rekursif simpul ' + event.node + '.';
    else if (event.type === 'descend') description = event.child ? 'Telusuri subtree ' + (event.branch === 'left' ? 'kiri' : 'kanan') + ' dari ' + event.node + ' menuju ' + event.child + '.' : 'Subtree ' + (event.branch === 'left' ? 'kiri' : 'kanan') + ' dari ' + event.node + ' kosong.';
    else if (event.type === 'return') description = 'Kembali ke simpul ' + event.node + ' setelah memeriksa subtree ' + (event.branch === 'left' ? 'kiri' : 'kanan') + '.';
    else if (event.type === 'enqueue') description = 'Masukkan ' + event.child + ' ke antrean dari anak ' + (event.branch === 'left' ? 'kiri' : 'kanan') + ' simpul ' + event.node + '.';
    setText('traversal-explanation', description);
    var order = $('traversal-order').value;
    setText('traversal-stack', status.path.length ? status.path.join(' → ') :
      (order === 'level' ? 'Sudah keluar dari antrean: ' + Object.keys(status.visited).join(', ') : 'Stack kosong.'));
    var output = state.traversalEvents.slice(0, state.traversalIndex + 1)
      .filter(function (item) { return item.type === 'visit'; })
      .map(function (item) { return item.node; }).join(' ');
    $('traversal-stats').innerHTML = stat('Langkah', (state.traversalIndex + 1) + ' / ' + state.traversalEvents.length) +
      stat('Hasil sementara', output || '—') +
      stat('Kedalaman rekursi maksimum', state.traversalEvents.reduce(function (max, item) { return Math.max(max, (item.stack || []).length); }, 0)) +
      (Tree.isBinarySearchTree(state.traversalTree) ? stat('Inorder BST', 'Terurut ✓') : '');
    var pseudocode = order === 'level'
      ? ['1. Kunjungi simpul dari depan antrean.', '2. Masukkan anak kiri lalu anak kanan ke antrean.']
      : [
        (order === 'preorder' ? '1. Proses simpul (N).' : '1. Telusuri subtree kiri (L).'),
        (order === 'inorder' ? '2. Proses simpul (N).' : order === 'postorder' ? '2. Telusuri subtree kanan (R).' : '2. Telusuri subtree kiri (L).'),
        (order === 'postorder' ? '3. Proses simpul (N).' : order === 'inorder' ? '3. Telusuri subtree kanan (R).' : '3. Telusuri subtree kanan (R).')
      ];
    $('traversal-code').innerHTML = pseudocode.map(function (line, index) {
      return '<span class="' + (event.pseudocodeLine === index + 1 ? 'active' : '') + '">' + esc(line) + '</span>';
    }).join('');
  }

  function updateAllTraversal() {
    var tree = state.binary;
    var container = $('traversal-all');
    if (!tree || !tree.root) {
      container.innerHTML = '';
      return;
    }
    var outputs = ['preorder', 'inorder', 'postorder'].map(function (order) {
      return { order: order, result: Tree.traverseBinary(tree, order) };
    });
    container.innerHTML = outputs.map(function (item) {
      return '<div class="tl-mini"><h4>' + item.order.toUpperCase() + '</h4><div data-traversal-result="' + item.order + '">' +
        esc(item.result.order.join(' ')) + '</div><svg data-traversal-svg="' + item.order + '" role="img" aria-label="Urutan ' + item.order + '"></svg></div>';
    }).join('');
    outputs.forEach(function (item) {
      var numbering = Object.create(null);
      item.result.order.forEach(function (node, index) { numbering[node] = index + 1; });
      renderTree(container.querySelector('[data-traversal-svg="' + item.order + '"]'), binaryModel(tree), {
        compact: true, status: { numbering: numbering }, title: item.order
      });
    });
    container.querySelectorAll('g[data-node]').forEach(function (element) {
      element.addEventListener('mouseenter', function () { highlightTraversalNode(element.getAttribute('data-node'), true); });
      element.addEventListener('mouseleave', function () { highlightTraversalNode(element.getAttribute('data-node'), false); });
      element.addEventListener('focus', function () { highlightTraversalNode(element.getAttribute('data-node'), true); });
      element.addEventListener('blur', function () { highlightTraversalNode(element.getAttribute('data-node'), false); });
    });
  }

  function highlightTraversalNode(label, active) {
    $('traversal-all').querySelectorAll('g[data-node]').forEach(function (element) {
      var shape = element.querySelector('circle');
      if (!shape) return;
      if (active && element.getAttribute('data-node') === label) shape.setAttribute('fill', '#e49b17');
      else shape.setAttribute('fill', shape.getAttribute('data-base-fill') || 'var(--accent)');
    });
  }

  function startTraversal() {
    stopTimer('traversalTimer');
    var tree = selectedTraversalTree();
    if (!tree) return;
    if (!tree.root) {
      showError('traversal-error', 'Bangun atau masukkan tree terlebih dahulu.');
      return;
    }
    state.traversalTree = tree;
    if ($('traversal-order').value === 'all') {
      state.traversalEvents = [];
      state.traversalIndex = -1;
      showError('traversal-error', []);
      renderTree($('traversal-svg'), binaryModel(tree), { title: 'Tree untuk semua traversal' });
      $('traversal-stats').innerHTML = ['preorder', 'inorder', 'postorder'].map(function (order) {
        return stat(order, Tree.traverseBinary(tree, order).order.join(' '));
      }).join('');
      setText('traversal-explanation', 'Ketiga urutan di bawah dihitung dari tree yang sama.');
      updateAllTraversal();
      return;
    }
    var result = makeTraversal($('traversal-order').value, tree);
    if (result.error) {
      showError('traversal-error', result.error);
      return;
    }
    showError('traversal-error', []);
    state.traversal = result;
    state.traversalEvents = result.events;
    state.traversalIndex = -1;
    $('traversal-stats').innerHTML = stat('Urutan akhir', result.order.join(' ')) + stat('Jumlah event', result.events.length);
    renderTraversalFrame();
    updateAllTraversal();
  }

  function stepTraversal(delta) {
    if (!state.traversalEvents.length) startTraversal();
    if (!state.traversalEvents.length) return;
    state.traversalIndex = Math.max(-1, Math.min(state.traversalEvents.length - 1, state.traversalIndex + delta));
    renderTraversalFrame();
  }

  function updateReconstructLabel() {
    var kind = $('reconstruct-kind').value;
    var isPost = kind === 'postorder';
    $('reconstruct-first-label').textContent = isPost ? 'Postorder' : 'Preorder';
    $('reconstruct-inorder').disabled = kind === 'preorder-postorder';
  }

  function renderReconstructionStep() {
    if (!state.reconstruction) return;
    var event = state.reconstructionEvents[state.reconstructionIndex];
    var active = event && event.node;
    var status = { active: active };
    var included = Object.create(null);
    state.reconstructionEvents.slice(0, state.reconstructionIndex + 1).forEach(function (item) { included[item.node] = true; });
    var partial = { root: state.reconstructionIndex >= 0 ? state.reconstructionEvents[0].node : null, nodes: Object.create(null) };
    Object.keys(included).forEach(function (node) {
      var fullNode = state.reconstruction.tree.nodes[node];
      partial.nodes[node] = {
        left: fullNode.left && included[fullNode.left] ? fullNode.left : null,
        right: fullNode.right && included[fullNode.right] ? fullNode.right : null
      };
    });
    renderTree($('reconstruct-svg'), binaryModel(partial), { status: status, title: 'Tree pada langkah rekonstruksi' });
    var list = $('reconstruct-events');
    list.innerHTML = state.reconstructionEvents.map(function (item, index) {
      var explanation = $('reconstruct-style').value === 'recursive'
        ? 'Rentang inorder [' + item.left.join(' ') + ' | ' + item.node + ' | ' + item.right.join(' ') + ']'
        : 'Ambil ' + item.node + ' dari ' + item.source + '; tempatkan di antara subtree kiri dan kanan menurut inorder.';
      return '<li class="' + (index === state.reconstructionIndex ? 'active' : '') + '">' + esc(explanation) + '</li>';
    }).join('');
    setText('reconstruct-progress', event
      ? 'Langkah ' + (state.reconstructionIndex + 1) + ' dari ' + state.reconstructionEvents.length + ': ' + event.explanation
      : 'Gunakan Step Maju untuk melihat proses memilih root dan membagi inorder.');
  }

  function buildReconstruction() {
    stopTimer('reconstructionTimer');
    var kind = $('reconstruct-kind').value;
    var result = kind === 'preorder-postorder'
      ? Tree.reconstructWithoutInorder()
      : Tree.reconstructFromTraversals(kind, $('reconstruct-first').value, $('reconstruct-inorder').value);
    if (result.error) {
      state.reconstruction = null;
      showError('reconstruct-error', result.error);
      $('reconstruct-svg').innerHTML = '';
      $('reconstruct-events').innerHTML = '';
      $('reconstruct-verification').innerHTML = '';
      return;
    }
    state.reconstruction = result;
    state.reconstructionEvents = result.events;
    state.reconstructionIndex = -1;
    showError('reconstruct-error', []);
    renderReconstructionStep();
    var other = kind === 'preorder' ? 'postorder' : 'preorder';
    var values = result.traversals;
    $('reconstruct-verification').innerHTML =
      stat('Verifikasi input', result.verified ? '✓ cocok' : '✗ tidak cocok') +
      stat('Preorder', values.preorder.join(' ')) + stat('Inorder', values.inorder.join(' ')) +
      stat('Postorder', values.postorder.join(' ')) +
      stat('Traversal ketiga', other.toUpperCase() + ': ' + values[other].join(' '));
  }

  function stepReconstruction(delta) {
    if (!state.reconstruction) buildReconstruction();
    if (!state.reconstruction) return;
    state.reconstructionIndex = Math.max(-1, Math.min(state.reconstructionEvents.length - 1, state.reconstructionIndex + delta));
    renderReconstructionStep();
  }

  function serializeTree(tree, node) {
    if (!node) return '';
    var item = tree.nodes[node];
    var left = serializeTree(tree, item.left);
    var right = serializeTree(tree, item.right);
    if (!left && !right) return String(node);
    return String(node) + '(' + (left || '–') + ',' + (right || '–') + ')';
  }

  function seededRandom(seed) {
    var value = (Number(seed) >>> 0) || 1;
    return function () {
      value = (value * 1664525 + 1013904223) >>> 0;
      return value / 0x100000000;
    };
  }

  function randomBinaryTree(count, seed) {
    var random = seededRandom(seed);
    var labels = Array.from({ length: count }, function (_, index) { return String.fromCharCode(65 + index); });
    var tree = { root: labels[0], nodes: Object.create(null) };
    labels.forEach(function (node) { tree.nodes[node] = { left: null, right: null }; });
    var slots = [{ node: labels[0], side: 'left' }, { node: labels[0], side: 'right' }];
    for (var index = 1; index < labels.length; index++) {
      var slot = slots.splice(Math.floor(random() * slots.length), 1)[0];
      tree.nodes[slot.node][slot.side] = labels[index];
      slots.push({ node: labels[index], side: 'left' }, { node: labels[index], side: 'right' });
    }
    return tree;
  }

  function configurePractice(question, prompt, tree, requested) {
    state.practice = { question: question, prompt: prompt, tree: tree, requested: requested };
    $('practice-prompt').textContent = prompt;
    $('practice-all-answers').classList.toggle('tl-hidden', question === 'two' || question === 'random-reconstruct');
    $('practice-post-answer').classList.toggle('tl-hidden', question !== 'two' && question !== 'random-reconstruct');
    $('practice-single-answer-label').textContent = question === 'random-reconstruct' && requested[0] === 'preorder'
      ? 'Preorder'
      : 'Postorder';
    ['answer-pre', 'answer-in', 'answer-post', 'answer-post-only'].forEach(function (id) { $(id).value = ''; });
    setText('practice-feedback', '');
    $('practice-solutions').innerHTML = '';
    $('practice-svg').innerHTML = '';
  }

  function generatePractice() {
    var kind = $('practice-question').value;
    if (kind === 'one') {
      var values = 'J R D G T E M H P A F Q';
      configurePractice('one', 'Sisipkan berurutan ke BST kosong: ' + values + '. Tentukan preorder, inorder, dan postorder.', Tree.buildBst(values).tree, ['preorder', 'inorder', 'postorder']);
    } else if (kind === 'two') {
      var reconstruction = Tree.reconstructFromTraversals('preorder', 'FAEKCDHGB', 'EACKFHDBG');
      configurePractice('two', 'Inorder: EACKFHDBG · Preorder: FAEKCDHGB. Bentuk tree dan tentukan postorder.', reconstruction.tree, ['postorder']);
    } else {
      var count = Math.max(3, Math.min(12, Number($('practice-size').value) || 7));
      $('practice-size').value = count;
      var seed = Number($('practice-seed').value) || 1;
      var random = seededRandom(seed);
      if (kind === 'random-insert') {
        var valuesArray = Array.from({ length: count }, function (_, index) { return String(index + 1); });
        for (var i = valuesArray.length - 1; i > 0; i--) {
          var j = Math.floor(random() * (i + 1));
          var temp = valuesArray[i]; valuesArray[i] = valuesArray[j]; valuesArray[j] = temp;
        }
        var sequence = valuesArray.join(' ');
        configurePractice(kind, 'Seed ' + seed + ' · Sisipkan berurutan ke BST kosong: ' + sequence + '. Tentukan ketiga traversal.', Tree.buildBst(sequence).tree, ['preorder', 'inorder', 'postorder']);
      } else {
        var randomTree = randomBinaryTree(count, seed);
        var pre = Tree.traverseBinary(randomTree, 'preorder').order;
        var post = Tree.traverseBinary(randomTree, 'postorder').order;
        var ino = Tree.traverseBinary(randomTree, 'inorder').order;
        var knownOrder = random() < 0.5 ? 'preorder' : 'postorder';
        var known = knownOrder === 'preorder' ? pre : post;
        var answerOrder = knownOrder === 'preorder' ? 'postorder' : 'preorder';
        configurePractice(kind, 'Seed ' + seed + ' · ' + knownOrder.toUpperCase() + ': ' +
          known.join('') + ' · Inorder: ' + ino.join('') + '. Tentukan ' + answerOrder + '.',
          randomTree, [answerOrder]);
      }
    }
  }

  function firstMismatch(actual, expected) {
    var length = Math.max(actual.length, expected.length);
    for (var index = 0; index < length; index++) {
      if (actual[index] !== expected[index]) {
        return 'Kesalahan pertama pada posisi ' + (index + 1) + ': diharapkan "' +
          (expected[index] || 'tidak ada') + '", jawaban "' + (actual[index] || 'tidak ada') + '".';
      }
    }
    return 'Semua simbol cocok.';
  }

  function checkPractice() {
    if (!state.practice) generatePractice();
    var exercise = state.practice;
    if (!exercise || !exercise.tree) {
      setText('practice-feedback', 'Soal gagal dibentuk; periksa input.');
      return;
    }
    var messages = [];
    exercise.requested.forEach(function (order) {
      var inputId = (exercise.question === 'two' || exercise.question === 'random-reconstruct')
        ? 'answer-post-only'
        : 'answer-' + (order === 'preorder' ? 'pre' : order === 'inorder' ? 'in' : 'post');
      var expected = Tree.traverseBinary(exercise.tree, order).order;
      var actual = Tree.tokenizeSequence($(inputId).value);
      var correct = expected.join('|') === actual.join('|');
      messages.push(order.toUpperCase() + ': ' + (correct ? '✓ benar.' : '✗ belum tepat. ' + firstMismatch(actual, expected)));
    });
    $('practice-feedback').innerHTML = messages.map(function (message) {
      return '<div class="' + (message.indexOf('✓') >= 0 ? 'tl-ok' : 'tl-bad') + '">' + esc(message) + '</div>';
    }).join('');
  }

  function revealPractice() {
    if (!state.practice) generatePractice();
    var exercise = state.practice;
    if (!exercise || !exercise.tree) return;
    renderTree($('practice-svg'), binaryModel(exercise.tree), { title: 'Tree latihan' });
    var orders = ['preorder', 'inorder', 'postorder'];
    $('practice-solutions').innerHTML = orders.map(function (order) {
      return stat(order.toUpperCase(), Tree.traverseBinary(exercise.tree, order).order.join(' '));
    }).join('') + stat('Notasi tree', serializeTree(exercise.tree, exercise.tree.root));
  }

  function copyPractice() {
    if (!state.practice) generatePractice();
    var tree = state.practice.tree;
    var lines = ['Tree: ' + serializeTree(tree, tree.root)];
    ['preorder', 'inorder', 'postorder'].forEach(function (order) {
      lines.push(order.toUpperCase() + ': ' + Tree.traverseBinary(tree, order).order.join(' '));
    });
    var preorder = Tree.traverseBinary(tree, 'preorder').order;
    var inorder = Tree.traverseBinary(tree, 'inorder').order;
    var reconstruction = Tree.reconstructFromTraversals('preorder', preorder, inorder);
    if (!reconstruction.error) {
      lines.push('Langkah pembentukan: ' + reconstruction.events.map(function (event) {
        return event.node + ' memisahkan inorder menjadi [' + event.left.join(' ') + ' | ' +
          event.node + ' | ' + event.right.join(' ') + '].';
      }).join(' '));
    }
    if (!navigator.clipboard || !navigator.clipboard.writeText) {
      setText('practice-feedback', 'Clipboard tidak tersedia pada koneksi ini. Salin jawaban dari panel pembahasan.');
      return;
    }
    navigator.clipboard.writeText(lines.join('\n')).then(function () {
      setText('practice-feedback', 'Jawaban berhasil disalin.');
    }, function () {
      setText('practice-feedback', 'Gagal menyalin jawaban. Izin clipboard mungkin ditolak.');
    });
  }

  function installTabs() {
    document.querySelectorAll('.tl-tab').forEach(function (tab) {
      tab.addEventListener('click', function () {
        document.querySelectorAll('.tl-tab').forEach(function (item) {
          var active = item === tab;
          item.classList.toggle('active', active);
          item.setAttribute('aria-selected', active ? 'true' : 'false');
        });
        document.querySelectorAll('.tl-panel').forEach(function (panel) {
          panel.classList.toggle('active', panel.id === tab.getAttribute('data-panel'));
        });
      });
    });
  }

  function installPlayback() {
    $('binary-next').addEventListener('click', function () {
      if (!state.binaryEvents.length) return;
      state.binaryEventIndex = Math.min(state.binaryEvents.length - 1, state.binaryEventIndex + 1);
      renderBinary();
    });
    $('binary-prev').addEventListener('click', function () {
      if (!state.binaryEvents.length) return;
      state.binaryEventIndex = Math.max(-1, state.binaryEventIndex - 1);
      renderBinary();
    });
    $('binary-play').addEventListener('click', function () {
      stopTimer('binaryTimer');
      if (!state.binaryEvents.length) return;
      if (state.binaryEventIndex >= state.binaryEvents.length - 1) {
        state.binaryEventIndex = -1;
        renderBinary();
      }
      state.binaryTimer = setInterval(function () {
        if (state.binaryEventIndex >= state.binaryEvents.length - 1) return stopTimer('binaryTimer');
        state.binaryEventIndex += 1;
        renderBinary();
      }, Number($('binary-speed').value));
    });
    $('binary-pause').addEventListener('click', function () { stopTimer('binaryTimer'); });

    $('traversal-next').addEventListener('click', function () { stepTraversal(1); });
    $('traversal-prev').addEventListener('click', function () { stepTraversal(-1); });
    $('traversal-play').addEventListener('click', function () {
      stopTimer('traversalTimer');
      if (!state.traversalEvents.length) startTraversal();
      if (state.traversalEvents.length && state.traversalIndex >= state.traversalEvents.length - 1) {
        state.traversalIndex = -1;
        renderTraversalFrame();
      }
      state.traversalTimer = setInterval(function () {
        if (state.traversalIndex >= state.traversalEvents.length - 1) return stopTimer('traversalTimer');
        stepTraversal(1);
      }, Number($('traversal-speed').value));
    });
    $('traversal-pause').addEventListener('click', function () { stopTimer('traversalTimer'); });

    $('reconstruct-next').addEventListener('click', function () { stepReconstruction(1); });
    $('reconstruct-prev').addEventListener('click', function () { stepReconstruction(-1); });
    $('reconstruct-play').addEventListener('click', function () {
      stopTimer('reconstructionTimer');
      if (!state.reconstruction) buildReconstruction();
      if (!state.reconstruction) return;
      if (state.reconstructionIndex >= state.reconstructionEvents.length - 1) {
        state.reconstructionIndex = -1;
        renderReconstructionStep();
      }
      state.reconstructionTimer = setInterval(function () {
        if (state.reconstructionIndex >= state.reconstructionEvents.length - 1) return stopTimer('reconstructionTimer');
        stepReconstruction(1);
      }, 900);
    });
    $('reconstruct-pause').addEventListener('click', function () { stopTimer('reconstructionTimer'); });
  }

  function installEvents() {
    installTabs();
    installPlayback();
    $('general-build').addEventListener('click', buildGeneral);
    $('general-use-example').addEventListener('click', function () {
      $('general-input').value = generalExamples[$('general-example').value];
      buildGeneral();
    });
    $('general-reset').addEventListener('click', function () {
      $('general-input').value = '';
      buildGeneral();
    });

    $('binary-mode').addEventListener('change', function () {
      if ($('binary-mode').value === 'manual' && state.binary) $('manual-input').value = binaryToText(state.binary);
      setBinaryMode();
    });
    $('binary-build').addEventListener('click', buildBinary);
    $('binary-use-example').addEventListener('click', function () {
      binaryExamples[$('binary-example').value]();
      setBinaryMode();
      buildBinary();
    });
    $('binary-reset').addEventListener('click', function () {
      $('binary-mode').value = 'bst';
      $('bst-input').value = '';
      $('manual-input').value = '';
      $('complete-count').value = '1';
      state.binary = null;
      state.binaryEvents = [];
      state.binaryWarnings = [];
      state.binarySelectedNode = null;
      state.binaryFormulaHighlight = Object.create(null);
      $('binary-svg').innerHTML = '';
      $('binary-summary').innerHTML = '';
      $('binary-nodes').innerHTML = '';
      $('binary-levels').innerHTML = '';
      showError('binary-error', []);
      setBinaryMode();
    });
    $('manual-add-child').addEventListener('click', addManualChild);
    $('manual-delete-node').addEventListener('click', deleteManualNode);
    $('complete-formulas').addEventListener('click', function () {
      var k = Number($('complete-k').value);
      var n = state.binary ? Object.keys(state.binary.nodes).length : 0;
      if (!Number.isInteger(k) || k < 1) {
        setText('binary-formula', 'K harus berupa bilangan bulat positif.');
        return;
      }
      var parent = Math.floor(k / 2);
      var left = k * 2;
      var right = left + 1;
      state.binaryFormulaHighlight = Object.create(null);
      [[k, '#a855f7'], [left, '#22a06b'], [right, '#0ea5e9'], [parent, '#d99b18']].forEach(function (item) {
        var label = String(item[0]);
        if (item[0] >= 1 && state.binary && Object.prototype.hasOwnProperty.call(state.binary.nodes, label)) {
          state.binaryFormulaHighlight[label] = item[1];
        }
      });
      setText('binary-formula',
        'Untuk K = ' + k + ': anak kiri 2K = ' + (left <= n ? left : 'tidak ada') +
        ', anak kanan 2K+1 = ' + (right <= n ? right : 'tidak ada') +
        ', parent ⌊K/2⌋ = ' + (parent >= 1 ? parent : 'tidak ada') + '. (n = ' + n + ')');
      renderBinary();
    });
    $('binary-extend').addEventListener('click', function () {
      if (!state.binary) return setText('binary-formula', 'Bangun tree terlebih dahulu.');
      var result = Tree.extendBinaryTree(state.binary);
      if (result.error) return setText('binary-formula', result.error);
      $('binary-extended').innerHTML = '<div class="tl-detail">Internal: ' + result.internalCount +
        ' · external: ' + result.externalCount + ' · external = internal + 1: ' +
        (result.invariantHolds ? '✓' : '✗') + '</div>';
      renderTree($('binary-svg'), binaryModel(result.tree), { title: 'Extended 2-tree' });
    });
    $('similar-check').addEventListener('click', function () {
      var first = Tree.parseBinaryTree($('similar-one').value);
      var second = Tree.parseBinaryTree($('similar-two').value);
      if (!first.isTree || !second.isTree) {
        setText('similar-result', first.errors.concat(second.errors).map(function (error) { return error.message; }).join(' '));
        return;
      }
      var result = Tree.areSimilar(first.tree, second.tree);
      setText('similar-result', result.similar ? '✓ Kedua tree similar: bentuknya sama, label boleh berbeda.' :
        '✗ Bentuk berbeda pertama ditemukan pada ' + result.firstDifferencePath + '.');
    });

    $('traversal-source').addEventListener('change', function () {
      $('traversal-manual-field').classList.toggle('tl-hidden', $('traversal-source').value !== 'manual');
    });
    $('traversal-start').addEventListener('click', startTraversal);
    $('traversal-order').addEventListener('change', function () {
      if ($('traversal-order').value === 'all') startTraversal();
    });

    $('reconstruct-kind').addEventListener('change', updateReconstructLabel);
    $('reconstruct-build').addEventListener('click', buildReconstruction);
    $('reconstruct-use-example').addEventListener('click', function () {
      var example = $('reconstruct-example').value;
      if (example === 'pre') {
        $('reconstruct-kind').value = 'preorder';
        $('reconstruct-first').value = 'ABDGCEHIF';
        $('reconstruct-inorder').value = 'DGBAHEICF';
      } else if (example === 'post') {
        $('reconstruct-kind').value = 'postorder';
        $('reconstruct-first').value = 'GDBHIEFCA';
        $('reconstruct-inorder').value = 'DGBAHEICF';
      } else {
        $('reconstruct-kind').value = 'preorder';
        $('reconstruct-first').value = 'FAEKCDHGB';
        $('reconstruct-inorder').value = 'EACKFHDBG';
      }
      updateReconstructLabel();
      buildReconstruction();
    });
    $('reconstruct-reset').addEventListener('click', function () {
      stopTimer('reconstructionTimer');
      $('reconstruct-kind').value = 'preorder';
      $('reconstruct-first').value = '';
      $('reconstruct-inorder').value = '';
      $('reconstruct-inorder').disabled = false;
      state.reconstruction = null;
      state.reconstructionEvents = [];
      state.reconstructionIndex = -1;
      $('reconstruct-svg').innerHTML = '';
      $('reconstruct-events').innerHTML = '';
      $('reconstruct-verification').innerHTML = '';
      setText('reconstruct-progress', '');
      showError('reconstruct-error', []);
      updateReconstructLabel();
    });
    $('reconstruct-style').addEventListener('change', renderReconstructionStep);
    $('reconstruct-to-traversal').addEventListener('click', function () {
      if (!state.reconstruction) return;
      state.binary = state.reconstruction.tree;
      state.binaryEvents = [];
      state.binaryEventIndex = -1;
      updateCurrentTree();
      document.querySelector('[data-panel="panel-traversal"]').click();
      startTraversal();
    });

    $('practice-question').addEventListener('change', generatePractice);
    $('practice-generate').addEventListener('click', generatePractice);
    $('practice-check').addEventListener('click', checkPractice);
    $('practice-reveal').addEventListener('click', revealPractice);
    $('practice-copy').addEventListener('click', copyPractice);
  }

  function init() {
    installEvents();
    setBinaryMode();
    $('traversal-manual-field').classList.add('tl-hidden');
    buildGeneral();
    buildBinary();
    generatePractice();
    buildReconstruction();
    updateAllTraversal();
  }

  init();
})();

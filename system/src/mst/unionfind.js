'use strict';

function makeUnionFind(nodes) {
  const parent = {};
  const rank = {};
  for (const n of nodes) { parent[n] = n; rank[n] = 0; }
  function find(x) {
    if (parent[x] !== x) parent[x] = find(parent[x]);
    return parent[x];
  }
  function union(a, b) {
    const ra = find(a), rb = find(b);
    if (ra === rb) return false;
    if (rank[ra] < rank[rb]) parent[ra] = rb;
    else if (rank[ra] > rank[rb]) parent[rb] = ra;
    else { parent[rb] = ra; rank[ra] += 1; }
    return true;
  }
  function connected(a, b) { return find(a) === find(b); }
  function components() {
    const map = {};
    for (const n of nodes) {
      const r = find(n);
      if (!map[r]) map[r] = [];
      map[r].push(n);
    }
    return Object.values(map);
  }
  function snapshot() {
    const p = {}, r = {};
    for (const n of nodes) { p[n] = parent[n]; r[n] = rank[n]; }
    return { parent: p, rank: r };
  }
  function restore(snap) {
    for (const n of nodes) { parent[n] = snap.parent[n]; rank[n] = snap.rank[n]; }
  }
  return { find, union, connected, components, snapshot, restore, parent, rank };
}

module.exports = { makeUnionFind };

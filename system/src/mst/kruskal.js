'use strict';
const { makeUnionFind } = require('./unionfind');

function kruskal(edges, nodes) {
  // edges: array {u,v,w,index}
  const sorted = edges.map((e, i) => ({ ...e, _idx: i })).sort((a, b) => {
    if (a.w !== b.w) return a.w - b.w;
    return a._idx - b._idx;
  });
  const uf = makeUnionFind(nodes);
  const mst = [];
  const events = [];
  const target = nodes.length - 1;
  for (const e of sorted) {
    if (mst.length >= target) {
      events.push({ type: 'skip', edge: e, reason: 'sudah n-1 sisi', line: 8 });
      continue;
    }
    if (uf.connected(e.u, e.v)) {
      events.push({ type: 'reject', edge: e, reason: `${e.u} dan ${e.v} sudah terhubung`, line: 6 });
    } else {
      uf.union(e.u, e.v);
      mst.push(e);
      events.push({ type: 'accept', edge: e, reason: `${e.u} dan ${e.v} belum terhubung`, line: 5 });
    }
  }
  const total = mst.reduce((s, e) => s + e.w, 0);
  return { mst, total, events, uf };
}

module.exports = { kruskal };

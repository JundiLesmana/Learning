'use strict';
const { makeUnionFind } = require('./unionfind');

function kruskalTableAt(events, allEdges, nodes, index) {
  const sorted = allEdges.slice().sort((a,b)=>a.w-b.w||(a.index-b.index));
  const uf = makeUnionFind(nodes);
  const status = {};
  for (const e of allEdges) status[e.index] = 'menunggu';
  let acceptedCount = 0;
  const target = nodes.length - 1;
  for (let k = 0; k <= index && k < events.length; k++) {
    const ev = events[k];
    if (ev.type === 'accept') { status[ev.edge.index] = 'diterima'; uf.union(ev.edge.u, ev.edge.v); acceptedCount++; }
    else if (ev.type === 'reject') { status[ev.edge.index] = 'ditolak'; }
    else if (ev.type === 'skip') { status[ev.edge.index] = 'tidak diproses'; }
  }
  // remaining after index that never processed but skipped? mark menunggu stays
  // any edge after n-1 accepted already marked skip in events; if index < that, status menunggu
  const rows = sorted.map(e => ({ edge: e, status: status[e.index] }));
  const components = uf.components();
  return { rows, components, acceptedCount };
}

module.exports = { kruskalTableAt };

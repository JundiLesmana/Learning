'use strict';

function prim(edges, nodes, start) {
  const adj = {};
  for (const n of nodes) adj[n] = [];
  for (const e of edges) { adj[e.u].push(e); adj[e.v].push({ u: e.v, v: e.u, w: e.w, index: e.index }); }
  const inT = new Set([start]);
  const mst = [];
  const events = [];
  const candidates = [];
  for (const e of adj[start]) candidates.push({ edge: e, from: start });
  const target = nodes.length - 1;
  while (mst.length < target && candidates.length > 0) {
    let minI = 0;
    for (let i = 1; i < candidates.length; i++) {
      if (candidates[i].edge.w < candidates[minI].edge.w) minI = i;
      else if (candidates[i].edge.w === candidates[minI].edge.w && candidates[i].edge.index < candidates[minI].edge.index) minI = i;
    }
    const cand = candidates.splice(minI, 1)[0];
    const e = cand.edge;
    const other = inT.has(e.u) ? e.v : e.u;
    const candsBefore = [cand, ...candidates].map(c=>c.edge);
    if (inT.has(other)) {
      events.push({ type: 'reject', edge: e, reason: `${e.u} dan ${e.v} sudah terhubung`, T: [...inT], candidates: candsBefore });
      continue;
    }
    mst.push(e);
    inT.add(other);
    events.push({ type: 'accept', edge: e, reason: `${other} belum di T`, T: [...inT].filter(x=>x!==other), candidates: candsBefore, selected: e });
    for (const ne of adj[other]) {
      if (!inT.has(ne.v)) candidates.push({ edge: ne, from: other });
    }
  }
  const total = mst.reduce((s, e) => s + e.w, 0);
  return { mst, total, events, inT };
}

module.exports = { prim };

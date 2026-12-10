'use strict';

function buildMstAdj(mst) {
  const adj = {};
  for (const e of mst) {
    if (!adj[e.u]) adj[e.u] = [];
    if (!adj[e.v]) adj[e.v] = [];
    adj[e.u].push({ to: e.v, w: e.w, edge: e });
    adj[e.v].push({ to: e.u, w: e.w, edge: e });
  }
  return adj;
}

function mstPath(mst, u, v) {
  const adj = buildMstAdj(mst);
  const visited = new Set([u]);
  const queue = [[u, []]];
  while (queue.length) {
    const [cur, path] = queue.shift();
    if (cur === v) return path;
    for (const nb of (adj[cur] || [])) {
      if (!visited.has(nb.to)) {
        visited.add(nb.to);
        queue.push([nb.to, path.concat(nb)]);
      }
    }
  }
  return null;
}

function uniquenessCheck(edges, mst) {
  const mstSet = new Set(mst.map(e => e.index));
  const results = [];
  let unique = true;
  for (const e of edges) {
    if (mstSet.has(e.index)) continue;
    const path = mstPath(mst, e.u, e.v);
    if (!path || path.length === 0) { results.push({ edge: e, path: [], maxW: null, unique: false }); unique = false; continue; }
    let max = path[0];
    for (const p of path) if (p.w > max.w) max = p;
    const isStrict = e.w > max.w;
    if (!isStrict) unique = false;
    results.push({ edge: e, path: path.map(p=>p.to), maxEdge: max.edge, maxW: max.w, unique: isStrict });
  }
  return { results, unique };
}

module.exports = { uniquenessCheck, mstPath };

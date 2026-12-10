'use strict';

function buildAdj(accepted) {
  const adj = {};
  for (const e of accepted) {
    if (!adj[e.u]) adj[e.u] = [];
    if (!adj[e.v]) adj[e.v] = [];
    adj[e.u].push(e.v);
    adj[e.v].push(e.u);
  }
  return adj;
}

function findPath(accepted, start, end) {
  const adj = buildAdj(accepted);
  const visited = new Set([start]);
  const queue = [[start]];
  while (queue.length) {
    const path = queue.shift();
    const last = path[path.length - 1];
    if (last === end) return path;
    for (const nb of (adj[last] || [])) {
      if (!visited.has(nb)) { visited.add(nb); queue.push(path.concat(nb)); }
    }
  }
  return null;
}

function describeEvent(event, acceptedBefore) {
  const e = event.edge;
  if (event.type === 'accept') {
    return 'Edge ' + e.u + '-' + e.v + ' (' + e.w + '): ' + e.u + ' dan ' + e.v + ' belum terhubung → diterima.';
  }
  if (event.type === 'reject') {
    const path = findPath(acceptedBefore, e.u, e.v);
    const via = path ? path.join('-') : '';
    return 'Edge ' + e.u + '-' + e.v + ' (' + e.w + '): ' + e.u + ' dan ' + e.v + ' sudah terhubung lewat ' + via + ' → membentuk sirkuit → ditolak.';
  }
  return 'Edge ' + e.u + '-' + e.v + ' (' + e.w + '): tidak diproses (sudah n-1 sisi).';
}

module.exports = { describeEvent, findPath };

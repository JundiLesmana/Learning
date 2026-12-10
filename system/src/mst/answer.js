'use strict';
const K = require('./kruskal');
const D = require('./describe');

function buildAnswerSoal1(graphEdges, kruskalEvents, mst, total) {
  const lines = [];
  lines.push('# Jawaban Soal 1 — Minimum Spanning Tree');
  lines.push('');
  lines.push('## Graf');
  lines.push(graphEdges.map(e=>e.u+'-'+e.v+':'+e.w).join(', '));
  lines.push('');
  lines.push('## MST');
  lines.push(mst.map(e=>e.u+'-'+e.v+' '+e.w).join(', '));
  lines.push('');
  lines.push('## Total bobot');
  lines.push(mst.map(e=>e.w).join(' + ') + ' = ' + total);
  lines.push('');
  lines.push('## Langkah pemilihan edge');
  let acc = [];
  for (const ev of kruskalEvents) {
    lines.push(D.describeEvent(ev, acc));
    if (ev.type === 'accept') acc.push(ev.edge);
  }
  return lines.join('\n');
}

const P = require('./prim');
const U = require('./uniqueness');
const W = require('./whatif');

function buildAnswerSoal2(graphEdges, nodes) {
  const k = K.kruskal(graphEdges, nodes);
  const p = P.prim(graphEdges, nodes, nodes[0]);
  const u = U.uniquenessCheck(graphEdges, k.mst);
  // default edge weight 3
  const edge3 = graphEdges.find(e => e.w === 3) || graphEdges[0];
  const rem = W.removeEdge(graphEdges, nodes, edge3);
  const lines = [];
  lines.push('# Jawaban Soal 2 — Minimum Spanning Tree');
  lines.push('');
  lines.push('## MST Kruskal');
  lines.push(k.mst.map(e=>e.u+'-'+e.v+' '+e.w).join(', '));
  lines.push('Total: ' + k.total);
  lines.push('');
  lines.push('## Perbandingan Prim');
  lines.push('Prim total: ' + p.total + ' ; Kruskal total: ' + k.total);
  lines.push('Total sama: ' + (p.total === k.total));
  lines.push('MST unik: ' + u.unique);
  lines.push('');
  lines.push('## Dampak hapus edge ' + edge3.u + '-' + edge3.v + ' (' + edge3.w + ')');
  lines.push(W.explainRemoval(rem));
  lines.push('Total sebelum: ' + rem.totalSebelum + ', sesudah: ' + rem.totalSesudah);
  return lines.join('\n');
}

module.exports = { buildAnswerSoal1, buildAnswerSoal2 };

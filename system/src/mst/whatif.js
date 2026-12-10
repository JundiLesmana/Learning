'use strict';
const K = require('./kruskal');

function componentsOfEdges(nodes, edges) {
  const parent = {}; nodes.forEach(n=>parent[n]=n);
  function find(x){if(parent[x]!==x)parent[x]=find(parent[x]);return parent[x];}
  function union(a,b){const ra=find(a),rb=find(b);if(ra!==rb)parent[ra]=rb;}
  for (const e of edges) union(e.u,e.v);
  const map={}; nodes.forEach(n=>{const r=find(n);if(!map[r])map[r]=[];map[r].push(n);});
  return Object.values(map);
}

function removeEdge(graphEdges, nodes, edgeToRemove) {
  const before = K.kruskal(graphEdges, nodes);
  const mstBefore = before.mst;
  const totalBefore = before.total;
  const inBefore = mstBefore.some(e => e.index === edgeToRemove.index);
  const afterEdges = graphEdges.filter(e => e.index !== edgeToRemove.index);
  const after = K.kruskal(afterEdges, nodes);
  const mstAfter = after.mst;
  const totalAfter = after.total;
  // components after removing edge from original graph
  const comps = componentsOfEdges(nodes, afterEdges);
  const isBridge = comps.length > 1;
  let edgeKeluar = inBefore ? edgeToRemove : null;
  // edge masuk: in after but not before
  let edgeMasuk = null;
  const beforeSet = new Set(mstBefore.map(e=>e.index));
  for (const e of mstAfter) if (!beforeSet.has(e.index)) { edgeMasuk = e; break; }
  // potongan + edge pelintas if inBefore and connected after (replacement)
  let potongan = null;
  let edgePelintas = [];
  let tie = false;
  if (inBefore && !isBridge) {
    // partition by removing edge from mstBefore
    const remaining = mstBefore.filter(e=>e.index!==edgeToRemove.index);
    const comps2 = componentsOfEdges(nodes, remaining);
    potongan = comps2;
    // edges crossing
    const compIndex = {};
    comps2.forEach((c,i)=>c.forEach(n=>compIndex[n]=i));
    for (const e of afterEdges) {
      if (compIndex[e.u] !== compIndex[e.v]) edgePelintas.push(e);
    }
    // replacement chosen = edgeMasuk; check tie among min
    if (edgePelintas.length) {
      const minW = Math.min(...edgePelintas.map(e=>e.w));
      const ties = edgePelintas.filter(e=>e.w===minW);
      tie = ties.length > 1;
    }
  }
  const selisihTotal = totalAfter - totalBefore;
  return {
    mstSebelum: mstBefore, mstSesudah: mstAfter,
    edgeKeluar, edgeMasuk, selisihTotal, totalSebelum: totalBefore, totalSesudah: totalAfter,
    potongan, edgePelintas, jembatan: isBridge, components: comps, tie
  };
}

function explainRemoval(result) {
  if (result.jembatan && result.edgeKeluar) {
    return 'Graf terputus; yang ada spanning forest: ' + result.components.map(c=>'{' + c.join(',') + '}').join(', ') + '.';
  }
  if (!result.edgeKeluar) {
    // need edge info; result doesn't store removed edge. Infer from? We'll handle generally: caller passes? 
    return 'Edge tidak ada di MST, sehingga MST tidak berubah.';
  }
  const comps = result.potongan.map(c=>'{' + c.join(',') + '}').join(' dan ');
  const pelintas = result.edgePelintas.map(e=>e.u+'-'+e.v+' ('+e.w+')').join(', ');
  const pengganti = result.edgeMasuk ? result.edgeMasuk.u+'-'+result.edgeMasuk.v : '-';
  let s = 'Potongan ' + comps + '; pelintas ' + pelintas + '; pengganti ' + pengganti + '.';
  if (result.tie) s += ' (ada tie bobot sama)';
  return s;
}

function tryAllRemovals(graphEdges, nodes) {
  return graphEdges.map(e => {
    const r = removeEdge(graphEdges, nodes, e);
    let dampak;
    if (r.jembatan) dampak = 'graf terputus';
    else if (r.edgeKeluar) dampak = 'diganti oleh ' + (r.edgeMasuk ? r.edgeMasuk.u + '-' + r.edgeMasuk.v : '-');
    else dampak = 'tidak berubah';
    return { edge: e, bobot: e.w, dampak, totalBaru: r.totalSesudah, result: r };
  });
}

module.exports = { removeEdge, explainRemoval, tryAllRemovals };

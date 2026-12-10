'use strict';

function recommend(n, density) {
  // density: 'jarang' | 'sedang' | 'rapat'
  const Emax = n * (n - 1) / 2;
  let E;
  if (density === 'jarang') E = 5 * n;
  else if (density === 'sedang') E = Math.round(0.1 * Emax);
  else E = Math.round(0.5 * Emax);
  if (E > Emax) E = Emax;
  const kepadatan = E / Emax;
  const lines = [];
  lines.push('n=' + n + ', E=' + E + ', kepadatan=' + kepadatan.toFixed(4));
  lines.push('Kruskal O(E log E) ~ ' + Math.round(E * Math.log2(E)));
  lines.push('Prim heap O(E log V) ~ ' + Math.round(E * Math.log2(n)));
  lines.push('Prim array O(V^2) ~ ' + (n * n));
  if (kepadatan < 0.05) {
    lines.push('Rekomendasi: graf jarang -> Kruskal + union-find atau Prim + heap.');
  } else {
    lines.push('Rekomendasi: graf rapat -> Prim array O(V^2).');
  }
  lines.push('Union-find wajib; tanpa itu cek sirkuit menjadi bottleneck.');
  lines.push('Label: estimasi teoretis, bukan hasil benchmark.');
  return { n, E, kepadatan, lines };
}

module.exports = { recommend };

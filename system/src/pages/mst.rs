use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let body = r##"
<style>
  .mst-page { max-width: 760px; margin: 0 auto; padding: 32px 24px 64px; }
  .mst-page h1 { margin-bottom: 12px; }
  .mst-page p { color: var(--text-secondary); margin-bottom: 16px; }
  .mst-card { padding: 24px; }
  .mst-graph { display: block; width: 100%; max-width: 480px; height: auto; margin: 0 auto 16px; }
  .mst-edge { stroke: var(--text-muted); stroke-width: 2; }
  .mst-edge.accept { stroke: var(--success); stroke-width: 4; }
  .mst-edge.reject { stroke: #ef4444; stroke-dasharray: 6 4; }
  .mst-node { fill: var(--bg-elevated); stroke: var(--accent); stroke-width: 2; }
  .mst-label { fill: var(--text-primary); font-size: 13px; font-weight: 700; text-anchor: middle; }
  .mst-weight { paint-order: stroke; stroke: var(--bg-base); stroke-width: 5px; stroke-linejoin: round; }
  .mst-controls { display: flex; flex-wrap: wrap; gap: 10px; margin: 16px 0; }
  .mst-controls button { border: 1px solid var(--accent-border); border-radius: var(--radius-sm); padding: 9px 16px; background: var(--accent-soft); color: var(--text-primary); cursor: pointer; font: inherit; }
  .mst-controls button:disabled { opacity: .45; cursor: not-allowed; }
  .mst-page #mst-status { color: var(--text-primary); margin-bottom: 8px; }
  .mst-page #mst-result { margin-bottom: 0; }
</style>
<main class="mst-page">
  <h1>Studi Kasus: Minimum Spanning Tree</h1>
  <p>Hubungkan semua titik dengan total bobot minimum. Kruskal memeriksa sisi dari bobot terkecil dan menolak sisi yang membentuk siklus.</p>
  <section class="mst-card glass" aria-label="Simulasi Kruskal">
    <svg id="mst-graph" class="mst-graph" viewBox="0 0 320 240" role="img" aria-label="Graf berbobot dengan simpul A hingga E"></svg>
    <p>Hijau: dipilih &middot; Merah putus-putus: ditolak &middot; Abu-abu: belum dipilih atau tidak diperiksa</p>
    <div class="mst-controls">
      <button id="mst-prev" type="button">Mundur</button>
      <button id="mst-next" type="button">Maju</button>
      <button id="mst-reset" type="button">Ulangi</button>
    </div>
    <div aria-live="polite">
      <p id="mst-status"></p>
      <p id="mst-result"></p>
    </div>
  </section>
</main>
<script>
const mstKruskal = (() => {
  const module = { exports: {} };
  {
    /* UNION_FIND_SOURCE */
  }
  const unionFind = module.exports;
  module.exports = {};
  const require = () => unionFind;
  {
    /* KRUSKAL_SOURCE */
  }
  return module.exports.kruskal;
})();
(() => {
  const edges = [
    {u:'A',v:'B',w:4,index:0}, {u:'A',v:'C',w:3,index:1},
    {u:'B',v:'C',w:1,index:2}, {u:'B',v:'D',w:2,index:3},
    {u:'C',v:'D',w:4,index:4}, {u:'C',v:'E',w:5,index:5},
    {u:'D',v:'E',w:7,index:6}
  ];
  const nodes = ['A','B','C','D','E'];
  const pos = {A:[60,40],B:[200,40],C:[110,125],D:[250,125],E:[180,210]};
  const {events} = mstKruskal(edges, nodes);
  const svg = document.getElementById('mst-graph');
  const status = document.getElementById('mst-status');
  const result = document.getElementById('mst-result');
  const prev = document.getElementById('mst-prev');
  const next = document.getElementById('mst-next');
  const reset = document.getElementById('mst-reset');
  let step = 0;

  function element(name, attributes, text) {
    const el = document.createElementNS('http://www.w3.org/2000/svg', name);
    for (const [key, value] of Object.entries(attributes)) el.setAttribute(key, value);
    if (text !== undefined) el.textContent = text;
    svg.appendChild(el);
  }

  function render() {
    const processed = events.slice(0, step);
    const selected = processed.filter(event => event.type === 'accept').map(event => event.edge);
    svg.replaceChildren();
    edges.forEach(edge => {
      const [x1,y1] = pos[edge.u], [x2,y2] = pos[edge.v];
      const event = processed.find(item => item.edge.index === edge.index);
      element('line', {x1,y1,x2,y2,class:'mst-edge ' + (event ? event.type : '')});
      element('text', {x:(x1+x2)/2, y:(y1+y2)/2-5, class:'mst-label mst-weight'}, edge.w);
    });
    nodes.forEach(node => {
      const [x,y] = pos[node];
      element('circle', {cx:x,cy:y,r:15,class:'mst-node'});
      element('text', {x,y:y+5,class:'mst-label'}, node);
    });
    const event = processed[processed.length - 1];
    status.textContent = 'Langkah ' + step + '/' + events.length + ': ' + (event
      ? event.edge.u + '–' + event.edge.v + ' (bobot ' + event.edge.w + ') ' +
        (event.type === 'accept' ? 'dipilih' : event.type === 'reject' ? 'ditolak: membentuk siklus' : 'tidak diperiksa: pohon sudah lengkap')
      : 'Belum ada sisi yang diperiksa.');
    result.textContent = 'Sisi dipilih: ' + (selected.map(edge => edge.u + '–' + edge.v).join(', ') || 'belum ada') +
      '. Total bobot: ' + selected.reduce((sum, edge) => sum + edge.w, 0) + '.';
    prev.disabled = step === 0;
    next.disabled = step === events.length;
    reset.disabled = step === 0;
  }
  prev.addEventListener('click', () => { if (step > 0) { step--; render(); } });
  next.addEventListener('click', () => { if (step < events.length) { step++; render(); } });
  reset.addEventListener('click', () => { step = 0; render(); });
  render();
})();
</script>
"##.replace("/* UNION_FIND_SOURCE */", include_str!("../mst/unionfind.js"))
    .replace("/* KRUSKAL_SOURCE */", include_str!("../mst/kruskal.js"));
    Html(layout("Studi Kasus: Minimum Spanning Tree", "mst", "/Learning/", &body))
}

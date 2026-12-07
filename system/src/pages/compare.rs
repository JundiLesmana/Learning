use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let body = r##"
<style>
  .sort-layout { display: flex; min-height: calc(100vh - 96px); max-width: 980px; margin: 0 auto; padding: 32px 24px 64px; gap: 24px; }
  .sidebar { width: 240px; flex-shrink: 0; }
  .sidebar-inner { position: sticky; top: 88px; padding: 20px 16px; border-radius: var(--radius-lg); }
  .sidebar-title { font-size: 10.5px; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; color: var(--text-muted); margin-bottom: 12px; padding: 0 8px; }
  .sidebar-nav { list-style: none; }
  .sidebar-nav li + li { margin-top: 2px; }
  .sidebar-section-label { font-size: 10px; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; color: var(--text-muted); padding: 12px 8px 4px; display: block; }
  .sidebar-nav a { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border-radius: var(--radius-sm); text-decoration: none; color: var(--text-secondary); font-size: 13px; font-weight: 500; transition: color var(--transition), background var(--transition); }
  .sidebar-nav a:hover { color: var(--text-primary); background: var(--glass-hover); }
  .sidebar-nav a.active { color: var(--accent); background: var(--accent-soft); }
  .sidebar-nav a .dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; flex-shrink: 0; opacity: 0.6; }

  .sort-content { flex: 1; min-width: 0; }
  .sort-header { margin-bottom: 28px; }
  .sort-header .label { margin-bottom: 14px; }
  .sort-header h1 { margin-bottom: 8px; }
  .sort-header p { font-size: 14px; line-height: 1.75; max-width: 620px; }

  .concept-card { padding: 24px; margin-bottom: 24px; border-radius: var(--radius-lg); }
  .concept-card h3 { margin-bottom: 10px; }
  .concept-card p { font-size: 13.5px; line-height: 1.75; }

  .sim-card { padding: 28px; border-radius: var(--radius-lg); margin-bottom: 24px; }
  .sim-title { font-size: 13px; font-weight: 700; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.06em; margin-bottom: 20px; }
  .sim-controls { display: flex; gap: 10px; flex-wrap: wrap; align-items: flex-end; margin-bottom: 16px; }
  .input-group { display: flex; flex-direction: column; gap: 5px; flex: 1; min-width: 220px; }
  .input-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .input-field { padding: 9px 14px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: 'Inter', monospace; transition: border-color var(--transition), background var(--transition); outline: none; width: 100%; }
  .input-field:focus { border-color: var(--accent-border); background: var(--glass-hover); }
  .mini-group { display: flex; flex-direction: column; gap: 5px; }
  .mini-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .mini-field { width: 90px; padding: 9px 12px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: 'Inter', monospace; outline: none; }
  .mini-field:focus { border-color: var(--accent-border); }
  .speed-group { display: flex; flex-direction: column; gap: 5px; }
  .speed-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .speed-slider { width: 150px; accent-color: var(--accent); cursor: pointer; }
  .select-field { padding: 9px 14px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: inherit; cursor: pointer; outline: none; }
  .select-field:focus { border-color: var(--accent-border); }
  .btn-row { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 8px; }
  .btn-run { padding: 9px 20px; border-radius: var(--radius-sm); background: var(--accent); color: #fff; font-size: 13px; font-weight: 600; border: none; cursor: pointer; font-family: inherit; transition: opacity var(--transition); }
  .btn-run:hover { opacity: 0.85; }
  .btn-ghost { padding: 9px 20px; border-radius: var(--radius-sm); background: var(--glass-bg); border: 1px solid var(--glass-border); color: var(--text-secondary); font-size: 13px; font-weight: 600; cursor: pointer; font-family: inherit; transition: background var(--transition), color var(--transition); }
  .btn-ghost:hover { background: var(--glass-hover); color: var(--text-primary); }
  .btn-ghost:disabled { opacity: 0.4; cursor: not-allowed; }
  .error-box { margin-top: 10px; padding: 10px 14px; border-radius: var(--radius-sm); background: rgba(248,113,113,0.12); border: 1px solid rgba(248,113,113,0.4); color: #f87171; font-size: 13px; display: none; }
  .error-box.show { display: block; }

  .race-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin-top: 8px; }
  .race-col { padding: 14px; border-radius: var(--radius-lg); min-width: 0; }
  .race-name { font-size: 12px; font-weight: 700; margin-bottom: 10px; }
  .race-stats { font-size: 11px; color: var(--text-muted); font-variant-numeric: tabular-nums; margin-top: 8px; line-height: 1.6; }
  .race-stats .done { color: var(--success); font-weight: 700; }
  .mini-viz { min-height: 130px; display: flex; align-items: flex-end; gap: 3px; padding-top: 12px; }
  .mini-wrap { display: flex; flex-direction: column; align-items: center; flex: 1; gap: 3px; min-width: 0; }
  .mini-bar { width: 100%; border-radius: 3px 3px 0 0; background: var(--glass-border); min-height: 3px; transition: height 0.25s cubic-bezier(0.4,0,0.2,1), background 0.2s; }
  .mini-bar.sorted { background: var(--success); }
  .mini-bar.swapping { background: #f87171; }
  .mini-bar.comparing { background: #60a5fa; }
  .mini-bar.active { background: var(--warning); }
  .mini-lbl { font-size: 8.5px; color: var(--text-muted); font-variant-numeric: tabular-nums; }

  .data-table { width: 100%; border-collapse: collapse; font-size: 13px; margin-top: 8px; }
  .data-table th { text-align: left; padding: 10px 12px; border-bottom: 1px solid var(--glass-border); font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .data-table td { padding: 10px 12px; border-bottom: 1px solid var(--glass-border); color: var(--text-secondary); font-variant-numeric: tabular-nums; }
  .data-table td:first-child { color: var(--text-primary); font-weight: 600; }
  .data-table tr:last-child td { border-bottom: none; }
  .yes { color: var(--success); font-weight: 700; }
  .no { color: #f87171; font-weight: 700; }

  .chart-wrap { overflow-x: auto; border: 1px solid var(--glass-border); border-radius: var(--radius-sm); background: var(--bg-base); margin-top: 8px; }
  .chart-wrap svg { display: block; }
  .chart-legend { display: flex; gap: 14px; flex-wrap: wrap; margin-top: 12px; font-size: 11.5px; color: var(--text-secondary); }
  .chart-legend .chip { display: inline-flex; align-items: center; gap: 6px; }
  .chart-legend .sw { width: 14px; height: 3px; border-radius: 2px; }

  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-top: 24px; }
  .panel { padding: 18px; border-radius: var(--radius-lg); min-width: 0; }
  .panel h4 { margin-bottom: 12px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-secondary); }
  .note { font-size: 12px; color: var(--text-muted); line-height: 1.6; margin-top: 10px; }

  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }
  @media (max-width: 860px) { .race-grid { grid-template-columns: repeat(2, 1fr); } .two-col { grid-template-columns: 1fr; } }
  @media (max-width: 680px) { .sort-layout { flex-direction: column; } .sidebar { width: 100%; } .sidebar-inner { position: static; } .race-grid { grid-template-columns: 1fr; } }
  @media (prefers-reduced-motion: reduce) { .mini-bar { transition: none; } }
</style>

<div class="sort-layout">
  <aside class="sidebar">
    <div class="sidebar-inner glass">
      <div class="sidebar-title">Pembelajaran</div>
      <ul class="sidebar-nav">
        <span class="sidebar-section-label">Algoritma Sorting</span>
        <li><a href="/Learning/Insert-Sorting/"><span class="dot"></span>Insertion Sort</a></li>
        <li><a href="/Learning/Bubble-Sorting/"><span class="dot"></span>Bubble Sort</a></li>
        <li><a href="/Learning/Selection-Sorting/"><span class="dot"></span>Selection Sort</a></li>
        <li><a href="/Learning/Quick-Sorting/"><span class="dot"></span>Quick Sort</a></li>
        <li><a href="/Learning/Merge-Sorting/"><span class="dot"></span>Merge Sort</a></li>
        <li><a href="/Learning/Benchmark/" class="active"><span class="dot"></span>Benchmark</a></li>
        <span class="sidebar-section-label">Pointer &amp; Memori</span>
        <li><a href="/Learning/Pointer/"><span class="dot"></span>Pointer Simulation</a></li>
        <span class="sidebar-section-label">Statistika &amp; Probabilitas</span>
        <li><a href="/Learning/Distribusi-Normal/"><span class="dot"></span>Distribusi Normal</a></li>
        <span class="sidebar-section-label">Graf Terapan</span>
        <li><a href="/Learning/Pohon/"><span class="dot"></span>Pohon (Tree)</a></li>
        <li><a href="/Learning/Tree-Struktur-Data/"><span class="dot"></span>Tree &amp; Penelusuran Tree</a></li>
        <span class="sidebar-section-label">Jaringan Komputer</span>
        <li><a href="/Learning/Jaringan-Komputer/"><span class="dot"></span>Jaringan Komputer</a></li>
        <span class="sidebar-section-label">Aljabar Linear</span>
        <li><a href="/Learning/Nilai-Eigen/"><span class="dot"></span>Nilai &amp; Vektor Eigen</a></li>
      </ul>
    </div>
  </aside>

  <main class="sort-content">
    <div class="sort-header">
      <div class="label">Algoritma / Sorting</div>
      <h1 style="margin-top:16px;">Bandingkan Algoritma Sorting</h1>
      <p style="margin-top:10px;">
        Jalankan Bubble, Selection, Quick, dan Insertion pada array yang sama secara
        berbarengan. Bandingkan jumlah perbandingan, pertukaran, stabilitas, dan
        perilaku pertumbuhannya pada data berukuran berbeda.
      </p>
    </div>

    <div class="concept-card glass">
      <h3>Cara Membaca</h3>
      <p>
        Keempat algoritma memproses array yang identik langkah demi langkah. Warna batang:
        <strong style="color:var(--text-primary)">hijau</strong> = sudah terurut,
        <strong style="color:#60a5fa">biru</strong> = sedang dibandingkan,
        <strong style="color:#f87171">merah</strong> = sedang ditukar,
        <strong style="color:var(--warning)">kuning</strong> = elemen aktif.
        Grafik pertumbuhan dihitung dengan menjalankan algoritma pada data acak seeded.
      </p>
    </div>

    <div class="sim-card glass">
      <div class="sim-title">Balapan Langkah</div>

      <div class="sim-controls">
        <div class="input-group">
          <label for="arrInput">Input Array (2&ndash;30 elemen)</label>
          <input class="input-field" id="arrInput" type="text" value="5, 2, 8, 1, 9, 3, 7, 4, 6, 0" />
        </div>
        <div class="mini-group">
          <label for="dirSel">Arah</label>
          <select class="select-field" id="dirSel">
            <option value="asc">Menaik</option>
            <option value="desc">Menurun</option>
          </select>
        </div>
        <div class="mini-group">
          <label for="randSize">Acak ukuran</label>
          <input class="mini-field" id="randSize" type="number" value="10" min="2" max="30" />
        </div>
        <div class="mini-group">
          <label for="randSeed">Acak seed</label>
          <input class="mini-field" id="randSeed" type="number" value="1" />
        </div>
        <button class="btn-ghost" onclick="randomize()">Acak Data</button>
        <div class="speed-group" style="margin-left:auto;">
          <label for="speedRange">Kecepatan</label>
          <input class="speed-slider" id="speedRange" type="range" min="60" max="900" step="10" value="220" />
        </div>
      </div>

      <div class="btn-row">
        <button class="btn-run" id="btnRun" onclick="playPause()">Jalankan</button>
        <button class="btn-ghost" id="btnStep" onclick="stepAll()">Step</button>
        <button class="btn-ghost" onclick="resetRace()">Reset</button>
        <button class="btn-ghost" onclick="copySteps()">Salin langkah</button>
      </div>
      <div class="error-box" id="errBox"></div>

      <div class="race-grid" id="raceGrid"></div>
    </div>

    <div class="sim-card glass">
      <div class="sim-title">Tabel Perbandingan (array saat ini)</div>
      <table class="data-table"><thead><tr>
        <th>Algoritma</th><th>Perbandingan</th><th>Pertukaran/Penulisan</th><th>Stabil</th><th>In-place</th><th>Ruang tambahan</th><th>Hasil</th>
      </tr></thead><tbody id="cmpBody"></tbody></table>
      <div class="note">"Pertukaran/Penulisan" = jumlah operasi tukar/geser/salin. Insertion &amp; Merge stabil &amp; O(1)/O(n) ruang; Selection &amp; Quick tidak stabil; Bubble stabil.</div>
    </div>

    <div class="sim-card glass">
      <div class="sim-title">Grafik Pertumbuhan Operasi (perbandingan)</div>
      <div class="chart-wrap" id="chartWrap"></div>
      <div class="chart-legend" id="chartLegend"></div>
      <table class="data-table" style="margin-top:16px;"><thead><tr>
        <th>n</th><th>Bubble</th><th>Selection</th><th>Insertion</th><th>Quick (tengah)</th><th>Merge</th>
      </tr></thead><tbody id="growthBody"></tbody></table>
      <div class="note">Setiap titik dihitung dengan menjalankan algoritma pada array acak seeded (seed = 1000+n), bukan angka tetap. Quick memakai pivot tengah (Lomuto). Merge konsisten O(n log n).</div>
    </div>
  </main>
</div>

<script>__RNG__</script>
<script>__BUBBLE__</script>
<script>__SELECTION__</script>
<script>__QUICK__</script>
<script>__INSERTION__</script>
<script>__MERGE__</script>
<script>
'use strict';
var Rng = window.SortRng;
var Engines = [
  { key: 'bubble', name: 'Bubble', E: window.BubbleEngine, color: '#60a5fa', opts: {} },
  { key: 'selection', name: 'Selection', E: window.SelectionEngine, color: '#fbbf24', opts: {} },
  { key: 'quick', name: 'Quick', E: window.QuickEngine, color: '#a855f7', opts: { scheme: 'lomuto', pivot: 'middle' } },
  { key: 'insertion', name: 'Insertion', E: window.InsertionEngine, color: '#4ade80', opts: {} },
  { key: 'merge', name: 'Merge', E: window.MergeEngine, color: '#15803d', opts: { variant: 'topdown' } }
];
var race = [];
var playing = false;
var timer = null;
var maxAbs = 1;
var prepared = false;

function $(id) { return document.getElementById(id); }
function dir() { return $('dirSel').value; }
function speed() { return parseInt($('speedRange').value, 10); }

function parseInput() {
  var raw = $('arrInput').value.trim();
  if (raw === '') return { ok: false, error: 'Input kosong.' };
  var parts = raw.split(','), nums = [];
  for (var k = 0; k < parts.length; k++) {
    var s = parts[k].trim();
    if (s === '') return { ok: false, error: 'Ada elemen kosong.' };
    var v = Number(s);
    if (isNaN(v)) return { ok: false, error: 'Bukan angka: "' + s + '".' };
    nums.push(v);
  }
  if (nums.length > 30) return { ok: false, error: 'Maksimal 30 elemen.' };
  return { ok: true, arr: nums };
}
function showError(m) { $('errBox').innerHTML = m; $('errBox').classList.add('show'); }
function clearError() { $('errBox').classList.remove('show'); }
function computeMaxAbs(a) { var m = 1; for (var i = 0; i < a.length; i++) m = Math.max(m, Math.abs(a[i])); return m; }

function prepare() {
  var p = parseInput();
  if (!p.ok) { showError(p.error); return false; }
  clearError();
  maxAbs = computeMaxAbs(p.arr);
  race = Engines.map(function (eng) {
    var opts = {}; for (var kk in eng.opts) opts[kk] = eng.opts[kk];
    opts.direction = dir();
    if (eng.key === 'quick') opts.seed = 1;
    var res = eng.E.buildSteps(p.arr, opts);
    return { eng: eng, steps: res.steps, pos: 0, done: res.steps.length <= 1, res: res };
  });
  prepared = true;
  renderRace();
  renderTable(p.arr);
  return true;
}

function miniClass(s, i) {
  if (s.type === 'done') return 'mini-bar sorted';
  var sc = (s.sortedCount != null) ? s.sortedCount : 0;
  if (i < sc) return 'mini-bar sorted';
  if (s.type === 'swap' && s.swapPair && (s.swapPair[0] === i || s.swapPair[1] === i)) return 'mini-bar swapping';
  if ((s.type === 'compare' || s.type === 'scan') && s.comparePair && (s.comparePair[0] === i || s.comparePair[1] === i)) return 'mini-bar comparing';
  if (s.i === i || s.j === i || s.key === i || s.min === i) return 'mini-bar active';
  if (s.final && s.final[i]) return 'mini-bar sorted';
  return 'mini-bar';
}

function renderRace() {
  var grid = $('raceGrid');
  grid.innerHTML = '';
  race.forEach(function (r) {
    var col = document.createElement('div');
    col.className = 'race-col glass';
    var s = r.steps[Math.min(r.pos, r.steps.length - 1)];
    var name = document.createElement('div');
    name.className = 'race-name';
    name.style.color = r.eng.color;
    name.textContent = r.eng.name;
    col.appendChild(name);

    var viz = document.createElement('div');
    viz.className = 'mini-viz';
    viz.setAttribute('role', 'img');
    viz.setAttribute('aria-label', r.eng.name + ': ' + s.msg);
    var maxH = 110;
    for (var i = 0; i < s.arr.length; i++) {
      var wrap = document.createElement('div'); wrap.className = 'mini-wrap';
      var bar = document.createElement('div');
      bar.className = miniClass(s, i);
      bar.style.height = Math.max(3, Math.round((Math.abs(s.arr[i]) / maxAbs) * maxH)) + 'px';
      var lbl = document.createElement('div'); lbl.className = 'mini-lbl'; lbl.textContent = s.arr[i];
      wrap.appendChild(bar); wrap.appendChild(lbl);
      viz.appendChild(wrap);
    }
    col.appendChild(viz);

    var stats = document.createElement('div');
    stats.className = 'race-stats';
    var doneTag = r.done ? ' <span class="done">SELESAI</span>' : '';
    stats.innerHTML = 'cmp ' + s.comparisons + ' | swap ' + s.swaps + doneTag;
    col.appendChild(stats);
    grid.appendChild(col);
  });
}

function renderTable(arr) {
  var body = $('cmpBody');
  body.innerHTML = '';
  race.forEach(function (r) {
    var res = r.res;
    var stable = (res.stable != null) ? res.stable : !res.unstable;
    var inPlace = r.eng.key === 'merge' ? 'Tidak' : 'Ya';
    var space = r.eng.key === 'merge' ? 'O(n)' : 'O(1)';
    var tr = document.createElement('tr');
    tr.innerHTML = '<td>' + r.eng.name + '</td>' +
      '<td>' + res.comparisons + '</td>' +
      '<td>' + (res.swaps != null ? res.swaps : res.writes) + '</td>' +
      '<td class="' + (stable ? 'yes' : 'no') + '">' + (stable ? 'Ya' : 'Tidak') + '</td>' +
      '<td class="' + (inPlace === 'Ya' ? 'yes' : 'no') + '">' + inPlace + '</td>' +
      '<td>' + space + '</td>' +
      '<td>[' + res.result.join(', ') + ']</td>';
    body.appendChild(tr);
  });
}

function allDone() { return race.every(function (r) { return r.done; }); }

function tick() {
  if (!playing) return;
  race.forEach(function (r) { if (!r.done) { r.pos++; if (r.pos >= r.steps.length - 1) { r.pos = r.steps.length - 1; r.done = true; } } });
  renderRace();
  if (allDone()) { stopTimer(); return; }
  timer = setTimeout(tick, speed());
}

function stopTimer() { if (timer) { clearTimeout(timer); timer = null; } playing = false; updatePlayLabel(); }
function updatePlayLabel() { $('btnRun').textContent = playing ? 'Pause' : 'Jalankan'; }

function playPause() {
  if (!prepared || !prepare()) return;
  if (playing) { stopTimer(); return; }
  if (allDone()) { race.forEach(function (r) { r.pos = 0; r.done = r.steps.length <= 1; }); }
  playing = true; updatePlayLabel(); tick();
}

function stepAll() {
  stopTimer();
  if (!prepared) prepare();
  race.forEach(function (r) { if (!r.done) { r.pos++; if (r.pos >= r.steps.length - 1) { r.pos = r.steps.length - 1; r.done = true; } } });
  renderRace();
}

function resetRace() { stopTimer(); if (!prepare()) return; race.forEach(function (r) { r.pos = 0; r.done = r.steps.length <= 1; }); renderRace(); }

function randomize() {
  var size = parseInt($('randSize').value, 10);
  var seed = parseInt($('randSeed').value, 10);
  if (isNaN(size) || size < 2) size = 10;
  if (size > 30) size = 30;
  if (isNaN(seed)) { showError('Seed harus bilangan bulat.'); return; }
  clearError();
  $('arrInput').value = Rng.randomArray(size, seed, { min: -9, max: 99 }).join(', ');
  resetRace();
  renderGrowth();
}

function copySteps() {
  if (!prepared) prepare();
  var lines = [];
  race.forEach(function (r) {
    lines.push('=== ' + r.eng.name + ' ===');
    for (var k = 0; k < r.steps.length; k++) lines.push('[' + r.steps[k].type + '] ' + r.steps[k].msg);
    lines.push('Hasil: [' + r.res.result.join(', ') + '] cmp=' + r.res.comparisons + ' swap=' + r.res.swaps);
  });
  var text = lines.join('\n');
  if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(text).then(function () { $('errBox').classList.remove('show'); }, fallbackCopy.bind(null, text));
  else fallbackCopy(text);
}
function fallbackCopy(text) {
  var ta = document.createElement('textarea'); ta.value = text; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); } catch (e) {}
  document.body.removeChild(ta);
}

function renderGrowth() {
  var baseSize = 0;
  try { baseSize = parseInput($('arrInput').value).length; } catch (e) { baseSize = 0; }
  var seed = parseInt($('randSeed').value, 10) || 1;
  var ns = [5, 10, 20, 50, 100];
  if (baseSize > 0 && ns.indexOf(baseSize) === -1) ns = ns.concat([baseSize]).sort(function (a, b) { return a - b; });
  var series = { bubble: [], selection: [], insertion: [], quick: [], merge: [] };
  ns.forEach(function (n) {
    var arr = Rng.randomArray(n, seed + n, { min: -9, max: 99 });
    series.bubble.push(window.BubbleEngine.buildSteps(arr, { direction: 'asc' }).comparisons);
    series.selection.push(window.SelectionEngine.buildSteps(arr, { direction: 'asc' }).comparisons);
    series.insertion.push(window.InsertionEngine.buildSteps(arr, { direction: 'asc' }).comparisons);
    series.quick.push(window.QuickEngine.buildSteps(arr, { scheme: 'lomuto', pivot: 'middle', direction: 'asc' }).comparisons);
    series.merge.push(window.MergeEngine.buildSteps(arr, { variant: 'topdown', direction: 'asc' }).comparisons);
  });

  var W = 680, H = 300, padL = 46, padR = 16, padT = 16, padB = 34;
  var maxY = 0;
  Object.keys(series).forEach(function (k) { series[k].forEach(function (v) { maxY = Math.max(maxY, v); }); });
  maxY = Math.max(1, maxY);
  var xs = function (i) { return padL + (W - padL - padR) * (i / (ns.length - 1)); };
  var ys = function (v) { return H - padB - (H - padT - padB) * (v / maxY); };

  var svg = '<svg width="' + W + '" height="' + H + '" viewBox="0 0 ' + W + ' ' + H + '" role="img" aria-label="Grafik pertumbuhan perbandingan">';
  // gridlines + y labels
  for (var g = 0; g <= 4; g++) {
    var yy = padT + (H - padT - padB) * (g / 4);
    var val = Math.round(maxY * (1 - g / 4));
    svg += '<line x1="' + padL + '" y1="' + yy + '" x2="' + (W - padR) + '" y2="' + yy + '" stroke="rgba(128,128,160,0.25)" stroke-width="1"/>';
    svg += '<text x="' + (padL - 6) + '" y="' + (yy + 4) + '" text-anchor="end" fill="#9898b0" font-size="10">' + val + '</text>';
  }
  // x labels
  ns.forEach(function (n, i) {
    svg += '<text x="' + xs(i) + '" y="' + (H - padB + 18) + '" text-anchor="middle" fill="#9898b0" font-size="10">' + n + '</text>';
  });
  svg += '<text x="' + ((padL + W - padR) / 2) + '" y="' + (H - 6) + '" text-anchor="middle" fill="#9898b0" font-size="10">n (ukuran array)</text>';

  var map = { bubble: '#60a5fa', selection: '#fbbf24', insertion: '#4ade80', quick: '#a855f7', merge: '#15803d' };
  Object.keys(series).forEach(function (k) {
    var pts = series[k].map(function (v, i) { return xs(i) + ',' + ys(v); }).join(' ');
    svg += '<polyline fill="none" stroke="' + map[k] + '" stroke-width="2" points="' + pts + '"/>';
    series[k].forEach(function (v, i) { svg += '<circle cx="' + xs(i) + '" cy="' + ys(v) + '" r="3" fill="' + map[k] + '"/>'; });
  });
  svg += '</svg>';
  $('chartWrap').innerHTML = svg;

  var names = { bubble: 'Bubble', selection: 'Selection', insertion: 'Insertion', quick: 'Quick (tengah)', merge: 'Merge' };
  $('chartLegend').innerHTML = Object.keys(series).map(function (k) {
    return '<span class="chip"><span class="sw" style="background:' + map[k] + '"></span>' + names[k] + '</span>';
  }).join('');

  var body = $('growthBody'); body.innerHTML = '';
  ns.forEach(function (n, i) {
    var tr = document.createElement('tr');
    tr.innerHTML = '<td>' + n + '</td><td>' + series.bubble[i] + '</td><td>' + series.selection[i] +
      '</td><td>' + series.insertion[i] + '</td><td>' + series.quick[i] + '</td><td>' + series.merge[i] + '</td>';
    body.appendChild(tr);
  });
}

$('dirSel').addEventListener('change', function () { stopTimer(); resetRace(); });
window.addEventListener('DOMContentLoaded', function () { prepare(); renderGrowth(); });
</script>
"##;
    let body = body
        .replace("__RNG__", include_str!("sorting/rng.js"))
        .replace("__BUBBLE__", include_str!("sorting/bubble.js"))
        .replace("__SELECTION__", include_str!("sorting/selection.js"))
        .replace("__QUICK__", include_str!("sorting/quick.js"))
        .replace("__INSERTION__", include_str!("sorting/insertion.js"))
        .replace("__MERGE__", include_str!("sorting/merge.js"));
    Html(layout("Benchmark", "compare", "/Learning/", &body))
}
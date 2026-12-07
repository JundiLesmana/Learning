use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let body = r#"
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
  .term-row { display: flex; gap: 10px; flex-wrap: wrap; margin-top: 18px; }
  .term { position: relative; padding: 6px 14px; border-radius: 100px; border: 1px solid var(--accent-border); background: var(--accent-soft); color: var(--accent); font-size: 11.5px; font-weight: 700; letter-spacing: 0.05em; cursor: help; transition: background var(--transition); }
  .term:hover { background: var(--glass-active); }
  .term .term-def { position: absolute; bottom: calc(100% + 10px); left: 50%; transform: translateX(-50%) translateY(4px); width: 240px; padding: 10px 12px; border-radius: var(--radius-sm); background: var(--bg-elevated); border: 1px solid var(--glass-border); box-shadow: var(--shadow-md); color: var(--text-primary); font-size: 12px; font-weight: 400; letter-spacing: 0; line-height: 1.5; opacity: 0; visibility: hidden; transition: opacity var(--transition), transform var(--transition); z-index: 50; }
  .term:hover .term-def, .term:focus .term-def { opacity: 1; visibility: visible; transform: translateX(-50%) translateY(0); }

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
  .btn-run:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-ghost { padding: 9px 20px; border-radius: var(--radius-sm); background: var(--glass-bg); border: 1px solid var(--glass-border); color: var(--text-secondary); font-size: 13px; font-weight: 600; cursor: pointer; font-family: inherit; transition: background var(--transition), color var(--transition); }
  .btn-ghost:hover { background: var(--glass-hover); color: var(--text-primary); }
  .btn-ghost:disabled { opacity: 0.4; cursor: not-allowed; }
  .error-box { margin-top: 10px; padding: 10px 14px; border-radius: var(--radius-sm); background: rgba(248,113,113,0.12); border: 1px solid rgba(248,113,113,0.4); color: #f87171; font-size: 13px; display: none; }
  .error-box.show { display: block; }

  .legend { display: flex; gap: 12px; flex-wrap: wrap; margin: 18px 0 6px; font-size: 11px; color: var(--text-secondary); }
  .legend .chip { display: inline-flex; align-items: center; gap: 5px; }
  .legend .sw { width: 12px; height: 12px; border-radius: 3px; border: 1px solid var(--glass-border); }

  .viz-area { min-height: 240px; display: flex; align-items: flex-end; gap: 5px; padding: 22px 0 0; position: relative; }
  .bar-wrap { display: flex; flex-direction: column; align-items: center; flex: 1; gap: 4px; min-width: 0; }
  .bar { width: 100%; border-radius: 4px 4px 0 0; background: var(--glass-border); transition: height 0.3s cubic-bezier(0.4,0,0.2,1), background 0.2s, opacity 0.2s; min-height: 4px; }
  .bar.final     { background: #15803d; }
  .bar.sorted    { background: var(--success); }
  .bar.comparing { background: #60a5fa; }
  .bar.taken     { background: #86efac; }
  .bar.copied    { background: #a7f3d0; }
  .bar.dim       { opacity: 0.3; }
  .bar.active-range { box-shadow: inset 0 0 0 2px var(--accent); }
  .bar-label { font-size: 11px; font-weight: 700; color: var(--text-primary); font-variant-numeric: tabular-nums; }
  .bar-orig { font-size: 9px; color: var(--text-muted); font-variant-numeric: tabular-nums; }
  .bar-ptr { font-size: 9.5px; font-weight: 700; color: var(--accent); height: 12px; letter-spacing: 0.03em; }

  .counters { display: grid; grid-template-columns: repeat(5, 1fr); gap: 10px; margin-top: 20px; }
  .counter { padding: 12px 14px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); }
  .counter .c-label { font-size: 10px; font-weight: 700; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; }
  .counter .c-value { font-size: 18px; font-weight: 700; color: var(--text-primary); font-variant-numeric: tabular-nums; }

  .step-log { margin-top: 16px; padding: 16px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); min-height: 48px; font-size: 13px; color: var(--text-secondary); line-height: 1.6; }
  .step-log strong { color: var(--accent); }

  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-top: 24px; }
  .panel { padding: 18px; border-radius: var(--radius-lg); min-width: 0; }
  .panel h4 { margin-bottom: 12px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-secondary); }
  .pseudo { font-family: 'Inter', monospace; font-size: 12px; line-height: 1.8; color: var(--text-secondary); white-space: pre; overflow-x: auto; }
  .pseudo .line { display: block; padding: 0 8px; border-radius: 4px; }
  .pseudo .line.active { background: var(--accent-soft); color: var(--accent); font-weight: 600; }

  .tree-wrap { max-height: 340px; overflow: auto; border: 1px solid var(--glass-border); border-radius: var(--radius-sm); background: var(--bg-base); }
  .tree-wrap svg { display: block; }
  .tnode rect { fill: var(--bg-elevated); stroke: var(--glass-border); stroke-width: 1; }
  .tnode.active rect { fill: var(--accent-soft); stroke: var(--accent); stroke-width: 2; }
  .tnode text { fill: var(--text-secondary); font-size: 9.5px; font-family: 'Inter', monospace; }
  .tnode.active text { fill: var(--accent); font-weight: 700; }
  .tedge { stroke: var(--glass-border); stroke-width: 1.2; fill: none; }

  .stack-list { list-style: none; font-family: 'Inter', monospace; font-size: 12.5px; }
  .stack-list li { padding: 6px 10px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); margin-bottom: 6px; color: var(--text-secondary); }
  .stack-list li.top { border-color: var(--accent-border); color: var(--accent); font-weight: 600; }
  .stack-empty { font-size: 12.5px; color: var(--text-muted); }

  .summary-box { margin-top: 16px; padding: 16px 18px; border-radius: var(--radius-sm); background: var(--accent-soft); border: 1px solid var(--accent-border); font-size: 13px; color: var(--text-primary); line-height: 1.7; }
  .summary-box.hidden { display: none; }
  .summary-box .ok { color: var(--success); font-weight: 700; }
  .summary-box .warn { color: var(--warning); font-weight: 700; }

  .history-table { width: 100%; border-collapse: collapse; font-size: 12px; font-variant-numeric: tabular-nums; }
  .history-table th { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--glass-border); font-size: 10px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .history-table td { padding: 6px 8px; border-bottom: 1px solid var(--glass-border); color: var(--text-secondary); font-family: 'Inter', monospace; white-space: nowrap; }
  .history-table td.cell { display: inline-block; min-width: 22px; }
  .history-table .hl { color: #f87171; font-weight: 700; }

  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }

  @media (max-width: 760px) {
    .two-col { grid-template-columns: 1fr; }
    .counters { grid-template-columns: repeat(2, 1fr); }
  }
  @media (max-width: 680px) {
    .sort-layout { flex-direction: column; }
    .sidebar { width: 100%; }
    .sidebar-inner { position: static; }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar, .term .term-def { transition: none; }
  }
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
        <li><a href="/Learning/Merge-Sorting/" class="active"><span class="dot"></span>Merge Sort</a></li>
        <li><a href="/Learning/Sorting-Alasan/"><span class="dot"></span>Sorting: Alasan &amp; Contoh Program</a></li>
        <li><a href="/Learning/Benchmark/"><span class="dot"></span>Benchmark</a></li>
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
      <h1 style="margin-top:16px;">Merge Sort</h1>
      <p style="margin-top:10px;">
        Merge sort menerapkan divide and conquer: bagi array menjadi dua bagian di tengah
        secara rekursif hingga ukuran 1, lalu gabungkan (merge) dua bagian terurut dengan
        dua pointer. Stabil, O(n log n) di semua kasus, namun memerlukan O(n) memori tambahan.
      </p>
    </div>

    <div class="concept-card glass">
      <h3>Konsep Dasar</h3>
      <p>
        Setiap langkah membagi array di mid = ⌊(lo+hi)/2⌋ hingga sub-array berukuran 1
        (sudah terurut). Kemudian dua sub-array terurut digabungkan dengan membandingkan
        elemen terdepan keduanya (L[i] ≤ R[j] untuk stabilitas), menyalin yang lebih kecil
        ke buffer hasil. Proses berlanjut hingga seluruh array terurut.
      </p>
      <div class="term-row">
        <span class="term" tabindex="0">DIVIDE<span class="term-def">Bagi array menjadi dua bagian di tengah (mid = ⌊(lo+hi)/2⌋) secara rekursif hingga ukuran 1.</span></span>
        <span class="term" tabindex="0">MERGE<span class="term-def">Gabungkan dua sub-array terurut L dan R dengan dua pointer i, j; bandingkan L[i] ≤ R[j] untuk stabilitas.</span></span>
        <span class="term" tabindex="0">STABIL<span class="term-def">Bila nilai sama, elemen kiri (L) diambil lebih dulu. Urutan relatif elemen kembar terjaga.</span></span>
        <span class="term" tabindex="0">O(n log n)<span class="term-def">Kompleksitas waktu terbaik, rata-rata, dan terburuk. Tinggi pohon ⌈log₂n⌉, tiap level memproses n elemen.</span></span>
      </div>
    </div>

    <div class="sim-card glass">
      <div class="sim-title">Simulasi Interaktif</div>

      <div class="sim-controls">
        <div class="input-group">
          <label for="arrInput">Input Array (pisahkan dengan koma, 2&ndash;30 elemen)</label>
          <input class="input-field" id="arrInput" type="text" value="38, 27, 43, 3, 9, 82, 10" placeholder="Contoh: 5, 2, 8, 1, 9" />
        </div>
        <div class="mini-group">
          <label for="variantSel">Varian</label>
          <select class="select-field" id="variantSel">
            <option value="topdown">Top-Down (Rekursif)</option>
            <option value="bottomup">Bottom-Up (Iteratif)</option>
          </select>
        </div>
        <div class="mini-group">
          <label for="dirSel">Arah</label>
          <select class="select-field" id="dirSel">
            <option value="asc">Menaik</option>
            <option value="desc">Menurun</option>
          </select>
        </div>
      </div>

      <div class="sim-controls">
        <div class="mini-group">
          <label for="randSize">Acak ukuran</label>
          <input class="mini-field" id="randSize" type="number" value="8" min="2" max="30" />
        </div>
        <div class="mini-group">
          <label for="randSeed">Acak seed</label>
          <input class="mini-field" id="randSeed" type="number" value="1" />
        </div>
        <button class="btn-ghost" onclick="randomize()">Acak Data</button>
        <div class="mini-group">
          <label for="exSel">Contoh</label>
          <select class="select-field" id="exSel">
            <option value="">Pilih&hellip;</option>
            <option value="random">Acak</option>
            <option value="sorted">Sudah terurut</option>
            <option value="reverse">Terbalik</option>
            <option value="dups">Banyak duplikat</option>
            <option value="odd">Ukuran ganjil (7)</option>
            <option value="one">1 elemen</option>
          </select>
        </div>
        <div class="speed-group" style="margin-left:auto;">
          <label for="speedRange">Kecepatan</label>
          <input class="speed-slider" id="speedRange" type="range" min="60" max="900" step="10" value="300" />
        </div>
      </div>

      <div class="btn-row">
        <button class="btn-run" id="btnRun" onclick="playPause()">Urutkan</button>
        <button class="btn-ghost" id="btnPrev" onclick="stepBack()">Step Mundur</button>
        <button class="btn-ghost" id="btnNext" onclick="stepForward()">Step Maju</button>
        <button class="btn-ghost" onclick="resetSort()">Reset</button>
        <button class="btn-ghost" onclick="copySteps()">Salin langkah</button>
      </div>
      <div class="error-box" id="errBox"></div>

      <div class="legend" aria-hidden="false">
        <span class="chip"><span class="sw" style="background:#60a5fa"></span>Dibandingkan (i,j)</span>
        <span class="chip"><span class="sw" style="background:#86efac"></span>Diambil ke buffer</span>
        <span class="chip"><span class="sw" style="background:#a7f3d0"></span>Disalin tanpa banding</span>
        <span class="chip"><span class="sw" style="background:var(--success)"></span>Final (merge terakhir)</span>
        <span class="chip"><span class="sw" style="background:var(--glass-border);opacity:.4"></span>Di luar sub-array aktif</span>
      </div>

      <div class="viz-area" id="vizArea" role="img" aria-label="Visualisasi batang Merge Sort"></div>
      <table class="sr-only" id="vizTable"><caption>Alternatif tabel visualisasi</caption><tbody></tbody></table>

      <div class="counters">
        <div class="counter"><div class="c-label">Perbandingan</div><div class="c-value" id="cCmp">0</div></div>
        <div class="counter"><div class="c-label">Penulisan</div><div class="c-value" id="cWrite">0</div></div>
        <div class="counter"><div class="c-label">Merge selesai</div><div class="c-value" id="cMerges">0</div></div>
        <div class="counter"><div class="c-label">Panggilan rekursi</div><div class="c-value" id="cCalls">0</div></div>
        <div class="counter"><div class="c-label">Kedalaman</div><div class="c-value" id="cDepth">0</div></div>
      </div>

      <div class="step-log" id="stepLog">Masukkan angka lalu tekan <strong>Urutkan</strong>.</div>
      <div class="summary-box hidden" id="summaryBox"></div>

      <div class="two-col">
        <div class="panel glass">
          <h4>Pohon rekursi / Pass (klik simpul untuk detail)</h4>
          <div class="tree-wrap" id="treeWrap"></div>
        </div>
        <div class="panel glass">
          <h4>Call stack</h4>
          <ul class="stack-list" id="stackList"></ul>
        </div>
      </div>

      <div class="two-col">
        <div class="panel glass">
          <h4>Pseudocode</h4>
          <div class="pseudo" id="pseudo"></div>
        </div>
        <div class="panel glass">
          <h4>Riwayat merge</h4>
          <table class="history-table"><thead><tr><th>Merge ke-</th><th>Range</th><th>Hasil</th></tr></thead><tbody id="histBody"></tbody></table>
        </div>
      </div>

      <div class="two-col">
        <div class="panel glass">
          <h4>Analisis kasus</h4>
          <div id="analysis" class="stack-empty">Analisis muncul setelah selesai.</div>
        </div>
        <div class="panel glass">
          <h4>Bukti stabilitas</h4>
          <div id="stability" class="stack-empty">Demo stabilitas muncul setelah selesai.</div>
        </div>
      </div>
    </div>
  </main>
</div>

<script>__RNG__</script>
<script>__MERGE__</script>
<script>
'use strict';
var E = window.MergeEngine;
var steps = [];
var idx = 0;
var playing = false;
var timer = null;
var maxAbs = 1;
var prepared = false;
var treeData = [];
var variant = 'topdown';

function $(id) { return document.getElementById(id); }

function parseInput() {
  var raw = $('arrInput').value.trim();
  if (raw === '') return { ok: false, error: 'Input kosong. Masukkan 2&ndash;30 angka.' };
  var parts = raw.split(',');
  var nums = [];
  for (var k = 0; k < parts.length; k++) {
    var s = parts[k].trim();
    if (s === '') return { ok: false, error: 'Ada elemen kosong pada pemisahan koma.' };
    var v = Number(s);
    if (isNaN(v)) return { ok: false, error: 'Bukan angka: "' + s + '".' };
    nums.push(v);
  }
  if (nums.length > 30) return { ok: false, error: 'Maksimal 30 elemen (diisi ' + nums.length + ').' };
  return { ok: true, arr: nums };
}

function showError(msg) { $('errBox').innerHTML = msg; $('errBox').classList.add('show'); }
function clearError() { $('errBox').classList.remove('show'); }

function computeMaxAbs(arr) { var m = 1; for (var i = 0; i < arr.length; i++) m = Math.max(m, Math.abs(arr[i])); return m; }

function currentOpts() {
  variant = $('variantSel').value;
  return { direction: $('dirSel').value, variant: variant };
}

function buildPrepared() {
  var p = parseInput();
  if (!p.ok) { showError(p.error); return false; }
  clearError();
  var res = E.buildSteps(p.arr, currentOpts());
  steps = res.steps;
  treeData = res.tree;
  idx = 0;
  maxAbs = computeMaxAbs(p.arr);
  prepared = true;
  render();
  return true;
}

function classFor(s, i) {
  var inActive = (s.lo !== -1 && s.hi !== -1 && i >= s.lo && i <= s.hi);
  var cls = 'bar';
  if (s.type === 'done' || (s.phase === 'merge' && s.activeNode !== -1 && s.type === 'merge_done')) {
    if (i >= 0 && i < s.arr.length && (treeData.length === 0 || treeData[treeData.length - 1].hi >= i)) {
      cls += ' final';
    }
  }
  if (s.type === 'compare' && s.comparePair && (s.comparePair[0] === i || s.comparePair[1] === i)) cls += ' comparing';
  else if ((s.type === 'take_left' || s.type === 'take_right') && i === s.k - 1) cls += ' taken';
  else if ((s.type === 'copy_left' || s.type === 'copy_right') && i === s.k - 1) cls += ' copied';
  else if (s.type === 'merge_done' && inActive) cls += ' final';
  else if (s.phase === 'merge' && inActive && s.type !== 'merge_start') cls += ' active-range';
  if (!inActive && s.type !== 'done' && s.type !== 'init' && s.type !== 'call' && s.type !== 'return') cls += ' dim';
  return cls;
}

function renderBars(s) {
  var area = $('vizArea');
  area.innerHTML = '';
  var maxH = 180;
  for (var i = 0; i < s.arr.length; i++) {
    var v = s.arr[i];
    var wrap = document.createElement('div');
    wrap.className = 'bar-wrap';

    var bar = document.createElement('div');
    bar.className = classFor(s, i);
    bar.style.height = Math.max(10, Math.round((Math.abs(v) / maxAbs) * maxH)) + 'px';

    var lbl = document.createElement('div'); lbl.className = 'bar-label'; lbl.textContent = v;
    var orig = document.createElement('div'); orig.className = 'bar-orig'; orig.textContent = '#' + s.ids[i];
    var ptr = document.createElement('div'); ptr.className = 'bar-ptr';
    var names = [];
    if (s.i === i) names.push('i=' + (s.i >= 0 && s.L ? s.L[s.i] : ''));
    if (s.j === i) names.push('j=' + (s.j >= 0 && s.R ? s.R[s.j] : ''));
    if (s.k === i) names.push('k');
    ptr.textContent = names.join(' ');

    wrap.appendChild(bar); wrap.appendChild(lbl); wrap.appendChild(orig); wrap.appendChild(ptr);
    area.appendChild(wrap);
  }
  area.setAttribute('aria-label', 'Visualisasi batang Merge Sort. ' + s.msg);
  var tb = $('vizTable').querySelector('tbody');
  tb.innerHTML = '';
  var tr = document.createElement('tr');
  s.arr.forEach(function (v, i) { var td = document.createElement('td'); td.textContent = v + ' (asal #' + s.ids[i] + ')'; tr.appendChild(td); });
  tb.appendChild(tr);
}

function renderPseudo(active) {
  var box = $('pseudo'); box.innerHTML = '';
  var pseudo = E.PSEUDOCODE;
  if (variant === 'bottomup') pseudo = E.PSEUDOCODE_BOTTOM;
  pseudo.forEach(function (line, i) {
    var span = document.createElement('span');
    span.className = 'line' + (i === active ? ' active' : '');
    span.textContent = line;
    box.appendChild(span);
  });
}

function renderTree(s) {
  var wrap = $('treeWrap');
  var visible = treeData.slice(0, s.nodeCount || treeData.length);
  if (visible.length === 0) { wrap.innerHTML = '<div class="stack-empty" style="padding:12px;">Belum ada panggilan.</div>'; return; }
  var byId = {}; visible.forEach(function (n) { byId[n.id] = n; });
  var orderMap = {}; var order = 0;
  function childrenOf(id) { return visible.filter(function (n) { return n.parent === id; }); }
  function assign(id) {
    var ch = childrenOf(id);
    if (ch.length === 0) { orderMap[id] = order++; }
    else { ch.forEach(function (c) { assign(c.id); }); orderMap[id] = (orderMap[ch[0].id] + orderMap[ch[ch.length - 1].id]) / 2; }
  }
  visible.filter(function (n) { return n.parent === null; }).forEach(function (n) { assign(n.id); });

  var nodeW = 120, nodeH = 42, gapX = 18, gapY = 34, pad = 16;
  var maxOrder = 0, maxDepth = 0;
  for (var id in orderMap) { if (orderMap.hasOwnProperty(id)) maxOrder = Math.max(maxOrder, orderMap[id]); }
  visible.forEach(function (n) { maxDepth = Math.max(maxDepth, n.depth); });
  var width = pad * 2 + (maxOrder + 1) * (nodeW + gapX);
  var height = pad * 2 + Math.max(1, maxDepth) * (nodeH + gapY);

  function cx(id) { return pad + orderMap[id] * (nodeW + gapX) + nodeW / 2; }
  function topY(depth) { return pad + (depth - 1) * (nodeH + gapY); }

  var svg = '<svg width="' + width + '" height="' + height + '" viewBox="0 0 ' + width + ' ' + height + '" role="img" aria-label="Pohon rekursi mergeSort">';
  visible.forEach(function (n) {
    if (n.parent !== null && byId[n.parent]) {
      svg += '<line class="tedge" x1="' + cx(n.parent) + '" y1="' + (topY(byId[n.parent].depth) + nodeH) + '" x2="' + cx(n.id) + '" y2="' + topY(n.depth) + '"/>';
    }
  });
  visible.forEach(function (n) {
    var x = pad + orderMap[n.id] * (nodeW + gapX);
    var y = topY(n.depth);
    var active = (n.id === s.activeNode) ? ' active' : '';
    var sub = n.sub.join(',');
    if (sub.length > 15) sub = sub.slice(0, 14) + '…';
    var piv = (n.pivot != null) ? ' p=' + n.pivot : '';
    var res = n.result ? ' \u2192 ' + n.result.join(',') : '';
    if (res.length > 18) res = res.slice(0, 17) + '…';
    svg += '<g class="tnode' + active + '"><rect x="' + x + '" y="' + y + '" width="' + nodeW + '" height="' + nodeH + '" rx="6"/>';
    svg += '<text x="' + (x + nodeW / 2) + '" y="' + (y + 15) + '" text-anchor="middle">[' + sub + ']' + res + '</text>';
    svg += '<text x="' + (x + nodeW / 2) + '" y="' + (y + 30) + '" text-anchor="middle">lo=' + n.lo + ',hi=' + n.hi + piv + '</text>';
    svg += '</g>';
  });
  svg += '</svg>';
  wrap.innerHTML = svg;
}

function renderStack(s) {
  var ul = $('stackList');
  ul.innerHTML = '';
  if (!s.callStack || s.callStack.length === 0) { ul.innerHTML = '<li class="stack-empty" style="background:none;border:none;">Kosong.</li>'; return; }
  for (var k = s.callStack.length - 1; k >= 0; k--) {
    var c = s.callStack[k];
    var li = document.createElement('li');
    if (k === s.callStack.length - 1) li.className = 'top';
    li.textContent = 'mergeSort(' + c.lo + ', ' + c.hi + ')';
    ul.appendChild(li);
  }
}

function analyze(res) {
  var n = res.n;
  var nlogn = n * Math.log2(n);
  var best = (n / 2) * Math.log2(n);
  var worst = n * Math.ceil(Math.log2(n)) - Math.pow(2, Math.ceil(Math.log2(n))) + 1;
  var n2 = n * (n - 1) / 2;
  var a = res.comparisons;
  var concl;
  if (n <= 1) concl = 'Array terlalu kecil untuk analisis bermakna.';
  else if (a <= best * 1.1) concl = 'Perbandingan mendekati batas terbaik (n/2)·log₂n ≈ ' + best.toFixed(1) + ' → partisi seimbang.';
  else if (a >= worst * 0.9) concl = 'Perbandingan mendekati batas terburuk ' + worst + ' → kasus langka pada merge sort.';
  else concl = 'Perbandingan ' + a + ' berada di antara batas terbaik ' + best.toFixed(1) + ' dan terburuk ' + worst + '.';
  return { n: n, nlogn: nlogn, best: best, worst: worst, n2: n2, a: a, concl: concl };
}

function renderAnalysis(res) {
  var box = $('analysis');
  if (!res) { box.textContent = 'Analisis muncul setelah selesai.'; return; }
  var an = analyze(res);
  box.innerHTML = 'Perbandingan aktual: <strong>' + an.a + '</strong><br>' +
    '(n/2)·log₂n (terbaik) &asymp; ' + an.best.toFixed(1) + '<br>' +
    'n⌈log₂n⌉ - 2^⌈log₂n⌉ + 1 (terburuk) = ' + an.worst + '<br>' +
    'n·log₂n (rata-rata) &asymp; ' + an.nlogn.toFixed(1) + '<br>' +
    'n(n-1)/2 (kuadratik) = ' + an.n2 + '<br><br>' +
    '<strong>Kesimpulan:</strong> ' + an.concl;
}

function renderStability(res) {
  var box = $('stability');
  if (!res || res.n <= 1) { box.textContent = 'Demo stabilitas muncul setelah selesai.'; return; }
  var groups = {};
  for (var k = 0; k < res.n; k++) {
    var key = String(res.result[k]);
    (groups[key] = groups[key] || []).push(res.resultIds[k]);
  }
  var hasDups = false;
  var html = '';
  for (var g in groups) {
    if (!groups.hasOwnProperty(g)) continue;
    var arr = groups[g];
    if (arr.length > 1) {
      hasDups = true;
      var ordered = true;
      for (var m = 1; m < arr.length; m++) if (arr[m] < arr[m - 1]) { ordered = false; break; }
      html += '<div style="margin-bottom:8px;">Nilai <strong>' + g + '</strong>: indeks asal [' + arr.join(', ') + '] ' +
        (ordered ? '<span class="ok">✓ Terjaga (stabil)</span>' : '<span class="warn">✗ Berubah (tidak stabil)</span>') + '</div>';
    }
  }
  if (!hasDups) html = 'Tidak ada nilai kembar pada data ini untuk mendemonstrasikan stabilitas.';
  box.innerHTML = html;
}

function renderHistory() {
  var body = $('histBody');
  body.innerHTML = '';
  var mergeCount = 0;
  for (var k = 0; k <= idx && k < steps.length; k++) {
    var s = steps[k];
    if (s.type === 'merge_done') {
      mergeCount++;
      var tr = document.createElement('tr');
      var td0 = document.createElement('td'); td0.textContent = mergeCount; tr.appendChild(td0);
      var td1 = document.createElement('td'); td1.textContent = '[' + s.lo + '..' + s.hi + ']'; tr.appendChild(td1);
      var td2 = document.createElement('td');
      var arr = s.arr.slice(s.lo, s.hi + 1);
      td2.textContent = '[' + arr.join(', ') + ']'; tr.appendChild(td2);
      body.appendChild(tr);
    }
  }
}

function renderSummary(res) {
  var box = $('summaryBox');
  if (!res) { box.classList.add('hidden'); return; }
  var html = '<strong>Ringkasan akhir</strong><br>';
  html += 'Hasil terurut: <span class="ok">[' + res.result.join(', ') + ']</span><br>';
  html += 'Total perbandingan: <strong>' + res.comparisons + '</strong> | total penulisan: <strong>' + res.writes + '</strong><br>';
  html += 'Merge selesai: <strong>' + res.merges + '</strong> (n-1 = ' + (res.n - 1) + ') | panggilan rekursi: <strong>' + res.calls + '</strong> (2n-1 = ' + (2 * res.n - 1) + ')<br>';
  html += 'Kedalaman maksimum: <strong>' + res.maxDepth + '</strong> | tinggi pohon: ' + (res.maxDepth - 1);
  if (res.stable) html += '<br><span class="ok">Stabil:</span> urutan indeks asal elemen kembar terjaga.';
  else html += '<br><span class="warn">Tidak stabil:</span> urutan indeks asal elemen kembar berubah.';
  box.innerHTML = html;
  box.classList.remove('hidden');
  renderAnalysis(res);
  renderStability(res);
}

function render() {
  if (!prepared || steps.length === 0) return;
  if (idx < 0) idx = 0;
  if (idx >= steps.length) idx = steps.length - 1;
  var s = steps[idx];
  renderBars(s);
  renderPseudo(s.activeLine);
  renderTree(s);
  renderStack(s);
  renderHistory();
  $('stepLog').innerHTML = s.msg;
  $('cCmp').textContent = s.comparisons;
  $('cWrite').textContent = s.writes;
  $('cMerges').textContent = s.merges;
  $('cCalls').textContent = s.calls;
  $('cDepth').textContent = s.maxDepth;

  var atEnd = idx >= steps.length - 1;
  $('btnPrev').disabled = idx <= 0;
  $('btnNext').disabled = atEnd;
  if (atEnd) {
    var res = E.buildSteps(steps[0].arr, currentOpts());
    renderSummary(res);
  } else {
    $('summaryBox').classList.add('hidden');
    renderAnalysis(null);
    renderStability(null);
  }
}

function stopTimer() { if (timer) { clearTimeout(timer); timer = null; } playing = false; updatePlayLabel(); }
function updatePlayLabel() { $('btnRun').textContent = playing ? 'Pause' : 'Urutkan'; }
function speed() { return parseInt($('speedRange').value, 10); }

function tick() {
  if (!playing) return;
  if (idx >= steps.length - 1) { stopTimer(); return; }
  idx++; render();
  if (idx >= steps.length - 1) { stopTimer(); return; }
  timer = setTimeout(tick, speed());
}

function playPause() {
  if (!prepared || !buildPrepared()) return;
  if (playing) { stopTimer(); return; }
  if (idx >= steps.length - 1) idx = 0;
  playing = true; updatePlayLabel(); tick();
}

function stepForward() { stopTimer(); if (!prepared) buildPrepared(); if (idx < steps.length - 1) { idx++; render(); } }
function stepBack() { stopTimer(); if (!prepared) return; if (idx > 0) { idx--; render(); } }

function resetSort() { stopTimer(); if (!buildPrepared()) return; idx = 0; render(); }

function randomize() {
  var size = parseInt($('randSize').value, 10);
  var seed = parseInt($('randSeed').value, 10);
  if (isNaN(size) || size < 2) size = 8;
  if (size > 30) size = 30;
  if (isNaN(seed)) { showError('Seed harus berupa bilangan bulat.'); return; }
  clearError();
  var arr = window.SortRng.randomArray(size, seed, { min: -9, max: 99 });
  $('arrInput').value = arr.join(', ');
  resetSort();
}

function applyExample(kind) {
  var arr;
  if (kind === 'random') { randomize(); return; }
  if (kind === 'sorted') arr = [1, 2, 3, 4, 5, 6, 7, 8];
  else if (kind === 'reverse') arr = [8, 7, 6, 5, 4, 3, 2, 1];
  else if (kind === 'dups') arr = [5, 3, 5, 1, 3, 5, 1, 3];
  else if (kind === 'odd') arr = [38, 27, 43, 3, 9, 82, 10];
  else if (kind === 'one') arr = [42];
  else return;
  $('arrInput').value = arr.join(', ');
  resetSort();
}

function copySteps() {
  if (!prepared) buildPrepared();
  var lines = [];
  for (var k = 0; k < steps.length; k++) lines.push('[' + steps[k].type + '] ' + steps[k].msg);
  var res = E.buildSteps(steps[0].arr, currentOpts());
  lines.push('Hasil akhir: [' + res.result.join(', ') + '] | perbandingan=' + res.comparisons + ' | penulisan=' + res.writes + ' | merge=' + res.merges + ' | kedalaman=' + res.maxDepth);
  var text = lines.join('\n');
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(function () { $('stepLog').innerHTML = '<strong>Langkah disalin.</strong>'; }, function () { fallbackCopy(text); });
  } else fallbackCopy(text);
}
function fallbackCopy(text) {
  var ta = document.createElement('textarea'); ta.value = text; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); $('stepLog').innerHTML = '<strong>Langkah disalin.</strong>'; }
  catch (e) { $('stepLog').innerHTML = 'Gagal menyalin otomatis.'; }
  document.body.removeChild(ta);
}

$('exSel').addEventListener('change', function () { if (this.value) applyExample(this.value); });
$('dirSel').addEventListener('change', function () { stopTimer(); resetSort(); });
$('variantSel').addEventListener('change', function () { stopTimer(); resetSort(); });

window.addEventListener('DOMContentLoaded', function () { renderPseudo(-1); resetSort(); });
</script>
"#;
    let body = body
        .replace("__RNG__", include_str!("sorting/rng.js"))
        .replace("__MERGE__", include_str!("sorting/merge.js"));
    Html(layout("Merge Sort", "merge", "/Learning/", &body))
}
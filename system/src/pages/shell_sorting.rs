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
  .sort-header p { font-size: 14px; line-height: 1.75; max-width: 640px; }

  .concept-card { padding: 24px; margin-bottom: 24px; border-radius: var(--radius-lg); }
  .concept-card h3 { margin-bottom: 10px; }
  .concept-card p { font-size: 13.5px; line-height: 1.75; }
  .term-row { display: flex; gap: 10px; flex-wrap: wrap; margin-top: 18px; }
  .term { position: relative; padding: 6px 14px; border-radius: 100px; border: 1px solid var(--accent-border); background: var(--accent-soft); color: var(--accent); font-size: 11.5px; font-weight: 700; letter-spacing: 0.05em; cursor: help; transition: background var(--transition); }
  .term:hover { background: var(--glass-active); }
  .term .term-def { position: absolute; bottom: calc(100% + 10px); left: 50%; transform: translateX(-50%) translateY(4px); width: 260px; padding: 10px 12px; border-radius: var(--radius-sm); background: var(--bg-elevated); border: 1px solid var(--glass-border); box-shadow: var(--shadow-md); color: var(--text-primary); font-size: 12px; font-weight: 400; letter-spacing: 0; line-height: 1.5; opacity: 0; visibility: hidden; transition: opacity var(--transition), transform var(--transition); z-index: 50; }
  .term:hover .term-def, .term:focus .term-def { opacity: 1; visibility: visible; transform: translateX(-50%) translateY(0); }

  .tabs { display: flex; gap: 4px; margin-bottom: 6px; border-bottom: 1px solid var(--glass-border); }
  .tab { padding: 8px 16px; font-size: 13px; font-weight: 600; color: var(--text-secondary); text-decoration: none; border-radius: var(--radius-sm) var(--radius-sm) 0 0; background: transparent; cursor: pointer; border: 1px solid transparent; border-bottom: none; transition: background var(--transition), color var(--transition); }
  .tab:hover { background: var(--glass-hover); color: var(--text-primary); }
  .tab.active { color: var(--accent); background: var(--glass-bg); border-color: var(--glass-border); border-bottom-color: var(--glass-bg); }
  .tab-panel { display: none; }
  .tab-panel.active { display: block; }

  .sim-card { padding: 28px; border-radius: var(--radius-lg); margin-bottom: 24px; }
  .sim-title { font-size: 13px; font-weight: 700; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.06em; margin-bottom: 20px; }
  .sim-controls { display: flex; gap: 10px; flex-wrap: wrap; align-items: flex-end; margin-bottom: 12px; }
  .sim-controls.row2 { margin-top: 8px; }
  .input-group { display: flex; flex-direction: column; gap: 5px; flex: 1; min-width: 220px; }
  .input-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .input-field { padding: 9px 14px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: 'Inter', monospace; transition: border-color var(--transition), background var(--transition); outline: none; width: 100%; }
  .input-field:focus { border-color: var(--accent-border); background: var(--glass-hover); }
  .mini-group { display: flex; flex-direction: column; gap: 5px; min-width: 150px; }
  .mini-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .mini-field { width: 110px; padding: 9px 12px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: 'Inter', monospace; outline: none; }
  .mini-field:focus { border-color: var(--accent-border); }
  .select-field { padding: 9px 14px; border-radius: var(--radius-sm); border: 1px solid var(--glass-border); background: var(--bg-base); color: var(--text-primary); font-size: 13.5px; font-family: inherit; cursor: pointer; outline: none; }
  .select-field:focus { border-color: var(--accent-border); }
  .speed-group { display: flex; flex-direction: column; gap: 5px; }
  .speed-group label { font-size: 11.5px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; }
  .speed-slider { width: 160px; accent-color: var(--accent); cursor: pointer; }
  .hidden { display: none !important; }

  .btn-row { display: flex; gap: 8px; flex-wrap: wrap; margin-bottom: 12px; }
  .btn-row.sm { margin-top: 6px; }
  .btn-run { padding: 9px 20px; border-radius: var(--radius-sm); background: var(--accent); color: #fff; font-size: 13px; font-weight: 600; border: none; cursor: pointer; font-family: inherit; transition: opacity var(--transition); }
  .btn-run:hover { opacity: 0.85; }
  .btn-run:disabled { opacity: 0.4; cursor: not-allowed; }
  .btn-ghost { padding: 9px 20px; border-radius: var(--radius-sm); background: var(--glass-bg); border: 1px solid var(--glass-border); color: var(--text-secondary); font-size: 13px; font-weight: 600; cursor: pointer; font-family: inherit; transition: background var(--transition), color var(--transition); }
  .btn-ghost:hover { background: var(--glass-hover); color: var(--text-primary); }
  .btn-ghost:disabled { opacity: 0.4; cursor: not-allowed; }
  .error-box { margin-top: 10px; padding: 10px 14px; border-radius: var(--radius-sm); background: rgba(248,113,113,0.12); border: 1px solid rgba(248,113,113,0.4); color: #f87171; font-size: 13px; display: none; }
  .error-box.show { display: block; }
  .warning-box { margin-top: 10px; padding: 10px 14px; border-radius: var(--radius-sm); background: rgba(251,146,60,0.12); border: 1px solid rgba(251,146,60,0.4); color: #fb923c; font-size: 13px; display: none; }
  .warning-box.show { display: block; }

  .legend { display: flex; gap: 12px; flex-wrap: wrap; margin: 16px 0 10px; font-size: 11px; color: var(--text-secondary); }
  .legend .chip { display: inline-flex; align-items: center; gap: 5px; }
  .legend .sw { width: 12px; height: 12px; border-radius: 3px; border: 1px solid var(--glass-border); }

  .viz-area { min-height: 220px; display: flex; align-items: flex-end; gap: 5px; padding: 22px 0 0; position: relative; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); }
  .viz-svg { position: absolute; top: 0; left: 0; width: 100%; height: 100%; pointer-events: none; }
  .curve { fill: none; stroke-width: 2.2; stroke-linecap: round; opacity: 0.9; }
  .bar-wrap { display: flex; flex-direction: column; align-items: center; flex: 1; gap: 4px; min-width: 0; position: relative; }
  .bar { width: 100%; border-radius: 4px 4px 0 0; background: var(--glass-border); transition: height 0.3s cubic-bezier(0.4,0,0.2,1), background 0.2s, opacity 0.2s; min-height: 4px; }
  @media (prefers-reduced-motion: reduce) { .bar { transition: none; } }
  .bar.temp   { background: #fb923c; }
  .bar.comparing { background: #60a5fa; }
  .bar.shifting { background: #f87171; }
  .bar.placed   { background: #4ade80; }
  .bar.sorted   { background: var(--success); }
  .bar.dim      { opacity: 0.35; filter: grayscale(0.6); }
  .bar.res0 { background: #6c8eff; }
  .bar.res1 { background: #4ade80; }
  .bar.res2 { background: #fbbf24; }
  .bar.res3 { background: #a855f7; }
  .bar.res4 { background: #22d3ee; }
  .bar.res5 { background: #f472b6; }
  .bar-label { font-size: 11px; font-weight: 700; color: var(--text-primary); font-variant-numeric: tabular-nums; }
  .bar-orig { font-size: 9px; color: var(--text-muted); font-variant-numeric: tabular-nums; }
  .bar-ptr { font-size: 9.5px; font-weight: 700; color: var(--accent); height: 12px; letter-spacing: 0.03em; }

  .counters { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin-top: 20px; }
  .counter { padding: 12px 14px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); }
  .counter .c-label { font-size: 10px; font-weight: 700; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.06em; }
  .counter .c-value { font-size: 18px; font-weight: 700; color: var(--text-primary); font-variant-numeric: tabular-nums; }
  .counter .c-sub { font-size: 11.5px; color: var(--text-secondary); margin-top: 3px; }

  .step-log { margin-top: 16px; padding: 16px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); min-height: 48px; font-size: 13px; color: var(--text-secondary); line-height: 1.6; }
  .step-log strong { color: var(--accent); }

  .gap-panel { padding: 16px 18px; border-radius: var(--radius-sm); background: var(--bg-base); border: 1px solid var(--glass-border); margin-bottom: 16px; }
  .gap-panel .gap-title { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); margin-bottom: 8px; }
  .gap-chips { display: flex; gap: 6px; flex-wrap: wrap; margin-bottom: 8px; }
  .gap-chip { padding: 4px 10px; border-radius: 100px; font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums; border: 1px solid var(--glass-border); background: var(--bg-elevated); color: var(--text-secondary); }
  .gap-chip.active { background: var(--accent-soft); color: var(--accent); border-color: var(--accent-border); }
  .gap-chip.done { background: rgba(74,222,128,0.15); color: var(--success); border-color: rgba(74,222,128,0.35); }
  .gap-sep { color: var(--text-muted); font-weight: 700; padding: 0 2px; }
  .gap-status { font-size: 13px; color: var(--text-secondary); }

  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; margin-top: 24px; }
  .panel { padding: 18px; border-radius: var(--radius-lg); min-width: 0; }
  .panel h4 { margin-bottom: 12px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-secondary); }
  .pseudo { font-family: 'Inter', monospace; font-size: 12px; line-height: 1.8; color: var(--text-secondary); white-space: pre; overflow-x: auto; }
  .pseudo .line { display: block; padding: 0 8px; border-radius: 4px; }
  .pseudo .line.active { background: var(--accent-soft); color: var(--accent); font-weight: 600; }

  .history-table { width: 100%; border-collapse: collapse; font-size: 12px; font-variant-numeric: tabular-nums; }
  .history-table th { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--glass-border); font-size: 10px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .history-table td { padding: 6px 8px; border-bottom: 1px solid var(--glass-border); color: var(--text-secondary); font-family: 'Inter', monospace; white-space: nowrap; }
  .history-table td.cell { display: inline-block; min-width: 22px; text-align: center; }
  .history-table td.changed { color: #fb923c; font-weight: 700; }
  .cell-wrap { display: flex; gap: 4px; flex-wrap: wrap; align-items: center; }
  .cell-wrap .cell { display: inline-block; min-width: 22px; text-align: center; padding: 1px 4px; border-radius: 3px; border: 1px solid var(--glass-border); font-size: 11px; }
  .cell-wrap .cell.changed { background: rgba(251,146,60,0.2); color: #fb923c; font-weight: 700; }
  .history-table tr:last-child td { border-bottom: none; }

  .summary-box { margin-top: 16px; padding: 16px 18px; border-radius: var(--radius-sm); background: var(--accent-soft); border: 1px solid var(--accent-border); font-size: 13px; color: var(--text-primary); line-height: 1.7; }
  .summary-box.hidden { display: none; }
  .summary-box .ok { color: var(--success); font-weight: 700; }
  .summary-box .warn { color: #fb923c; font-weight: 700; }

  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }

  .note { font-size: 12px; color: var(--text-muted); line-height: 1.6; margin-top: 10px; }

  /* Panel bandingkan */
  .tab-panel { display: none; }
  .tab-panel.active { display: block; }
  .race-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; margin-top: 8px; }
  .race-col { padding: 14px; border-radius: var(--radius-lg); min-width: 0; }
  .race-name { font-size: 12px; font-weight: 700; margin-bottom: 10px; }
  .race-stats { font-size: 11px; color: var(--text-muted); font-variant-numeric: tabular-nums; margin-top: 8px; line-height: 1.6; }
  .mini-viz { min-height: 120px; display: flex; align-items: flex-end; gap: 3px; padding-top: 12px; }
  .mini-wrap { display: flex; flex-direction: column; align-items: center; flex: 1; gap: 3px; min-width: 0; }
  .mini-bar { width: 100%; border-radius: 3px 3px 0 0; background: var(--glass-border); min-height: 3px; transition: height 0.25s cubic-bezier(0.4,0,0.2,1), background 0.2s; }
  .mini-bar.sorted { background: var(--success); }
  .mini-lbl { font-size: 8.5px; color: var(--text-muted); font-variant-numeric: tabular-nums; }
  .chart-wrap { overflow-x: auto; border: 1px solid var(--glass-border); border-radius: var(--radius-sm); background: var(--bg-base); margin-top: 8px; }
  .chart-wrap svg { display: block; }
  .chart-legend { display: flex; gap: 14px; flex-wrap: wrap; margin-top: 10px; font-size: 11.5px; color: var(--text-secondary); }
  .chart-legend .chip { display: inline-flex; align-items: center; gap: 6px; }
  .chart-legend .sw { width: 14px; height: 3px; border-radius: 2px; }

  @media (max-width: 860px) { .race-grid { grid-template-columns: repeat(2, 1fr); } }
  @media (max-width: 680px) { .race-grid { grid-template-columns: 1fr; } }

  @media (max-width: 760px) { .two-col { grid-template-columns: 1fr; } .counters { grid-template-columns: repeat(2, 1fr); } .sim-controls { flex-direction: column; align-items: stretch; } .mini-field { width: 100%; } .speed-slider { width: 100%; } }
  @media (max-width: 680px) { .sort-layout { flex-direction: column; } .sidebar { width: 100%; } .sidebar-inner { position: static; } }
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
        <li><a href="/Learning/Shell-Sorting/" class="active"><span class="dot"></span>Shell Sort</a></li>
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
      <h1 style="margin-top:16px;">Shell Sort</h1>
      <p style="margin-top:10px;">
        Shell Sort adalah perbaikan Insertion Sort: elemen yang berjarak jauh
        (<em>gap</em>) dibandingkan dan dipindah dulu, sehingga nilai besar/kecil
        mendekati posisi akhirnya dengan lebih cepat. Tiap <em>gap</em> menjalankan
        insertion sort pada sub-daerah bertindih, dan gap terakhir 1 adalah
        insertion sort pada data yang sudah hampir terurut.
      </p>
    </div>

    <div class="concept-card glass">
      <h3>Konsep Dasar</h3>
      <p>
        Pilih urutan gap menurun yang berakhir di 1 (contoh 4, 2, 1). Untuk tiap
        gap, urutkan setiap sub-daerah yang elemennya berjarak gap (indeks
        r, r+gap, r+2·gap, …) dengan insertion sort berjarak. Setelah gap selesai
        array disebut <em>h-sorted</em>; gap 1 menyelesaikan pengurutan secara
        efisien karena data sudah hampir terurut. Shell Sort tidak stabil dan
        butuh O(1) memori tambahan.
      </p>
      <div class="term-row">
        <span class="term" tabindex="0">GAP (h)<span class="term-def">Jarak antar elemen yang dibandingkan dalam satu pass. Urutan gap menurun dan diakhiri dengan 1.</span></span>
        <span class="term" tabindex="0">H-SORTED<span class="term-def">Array setelah suatu gap selesai: setiap sub-daerah dengan jarak h sudah terurut secara relatif.</span></span>
        <span class="term" tabindex="0">INSERTION SORT BERJARAK<span class="term-def">Insertion sort yang membandingkan A[j-gap] dengan temp, lalu menggeser elemen dengan langkah gap.</span></span>
        <span class="term" tabindex="0">TIDAK STABIL<span class="term-def">Elemen dengan nilai sama dapat tukar urutan relatif (contoh kunci [2,1a,1b,0] dengan gap [2,1]).</span></span>
      </div>
    </div>

    <div class="tabs">
      <button class="tab active" id="tabSimBtn" onclick="tabSim()">Simulasi Tunggal</button>
      <button class="tab" id="tabCmpBtn" onclick="tabCmp()">Bandingkan Urutan Gap</button>
    </div>

    <div class="tab-panel active" id="panelSim">
    <div class="sim-card glass">
      <div class="sim-title">Simulasi Interaktif</div>

      <div class="sim-controls">
        <div class="input-group">
          <label for="arrInput">Input Array (pisahkan dengan koma, 2&ndash;30 elemen)</label>
          <input class="input-field" id="arrInput" type="text" value="35, 33, 42, 10, 14, 19, 27, 44" placeholder="Contoh: 5, 2, 8, 1, 9" />
        </div>
        <div class="mini-group">
          <label for="gapSeqSel">Urutan gap</label>
          <select class="select-field" id="gapSeqSel">
            <option value="shell">Shell (⌊n/2⌋, …, 1)</option>
            <option value="knuth">Knuth (1, 4, 13, 40, …)</option>
            <option value="hibbard">Hibbard (1, 3, 7, 15, …)</option>
            <option value="sedgewick">Sedgewick (1, 5, 19, 41, …)</option>
            <option value="ciura">Ciura (1, 4, 10, 23, …)</option>
            <option value="custom">Kustom (saya tulis sendiri)</option>
          </select>
        </div>
        <div class="mini-group hidden" id="customGapGroup">
          <label for="customGaps">Gap kustom (pisahkan koma)</label>
          <input class="input-field" id="customGaps" type="text" value="4, 2, 1" placeholder="Contoh: 5, 3, 1" />
        </div>
        <div class="mini-group">
          <label for="dirSel">Arah</label>
          <select class="select-field" id="dirSel">
            <option value="asc">Menaik</option>
            <option value="desc">Menurun</option>
          </select>
        </div>
      </div>

      <div class="sim-controls row2">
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
            <option value="contoh">Contoh [35,33,42,10,14,19,27,44]</option>
            <option value="sorted">Sudah terurut</option>
            <option value="nearly">Hampir terurut</option>
            <option value="reverse">Terbalik</option>
            <option value="dups">Banyak duplikat</option>
            <option value="odd">Ukuran ganjil (7)</option>
            <option value="neg">Negatif &amp; desimal</option>
            <option value="one">1 elemen</option>
          </select>
        </div>
        <div class="speed-group" style="margin-left:auto;">
          <label for="speedRange">Kecepatan</label>
          <input class="speed-slider" id="speedRange" type="range" min="60" max="900" step="10" value="250" />
        </div>
      </div>

      <div class="btn-row">
        <button class="btn-run" id="btnRun" onclick="playPause()">Urutkan</button>
        <button class="btn-ghost" id="btnPrev" onclick="stepBack()">Step Mundur</button>
        <button class="btn-ghost" id="btnNext" onclick="stepForward()">Step Maju</button>
        <button class="btn-ghost" onclick="resetSort()">Reset</button>
        <button class="btn-ghost" onclick="jumpEndGap()">Lompat ke akhir gap</button>
        <button class="btn-ghost" onclick="jumpNextGap()">Lompat ke gap berikutnya</button>
        <button class="btn-ghost" onclick="copySteps()">Salin langkah</button>
      </div>
      <div class="btn-row sm">
        <button class="btn-ghost" onclick="jumpEnd()">Lompat ke akhir (seluruhnya)</button>
      </div>
      <div class="error-box" id="errBox"></div>
      <div class="warning-box" id="warnBox"></div>

      <div class="legend">
        <span class="chip"><span class="sw" style="background:#fb923c"></span>temp (diangkat)</span>
        <span class="chip"><span class="sw" style="background:#60a5fa"></span>dibandingkan (A[j-gap])</span>
        <span class="chip"><span class="sw" style="background:#f87171"></span>digeser</span>
        <span class="chip"><span class="sw" style="background:#4ade80"></span>penempatan temp</span>
        <span class="chip"><span class="sw" style="background:var(--glass-border);opacity:.35"></span>di luar sub-daerah aktif</span>
      </div>

      <div class="viz-area" id="vizArea" role="img" aria-label="Visualisasi batang Shell Sort"></div>
      <svg class="viz-svg" id="vizCurve" aria-hidden="true"></svg>
      <table class="sr-only" id="vizTable"><caption>Alternatif tabel visualisasi</caption><thead><tr><th>Indeks</th><th>Nilai</th><th>Indeks asal</th></tr></thead><tbody></tbody></table>

      <div class="counters">
        <div class="counter"><div class="c-label">Gap aktif</div><div class="c-value" id="cGap">-</div><div class="c-sub" id="cGapSub">-</div></div>
        <div class="counter"><div class="c-label">Perbandingan</div><div class="c-value" id="cCmp">0</div><div class="c-sub" id="cCmpSub">total</div></div>
        <div class="counter"><div class="c-label">Pergeseran</div><div class="c-value" id="cShift">0</div><div class="c-sub" id="cShiftSub">total</div></div>
        <div class="counter"><div class="c-label">Penempatan</div><div class="c-value" id="cPlace">0</div><div class="c-sub" id="cPlaceSub">total</div></div>
      </div>

      <div class="step-log" id="stepLog">Masukkan angka lalu tekan <strong>Urutkan</strong>.</div>

      <div class="gap-panel">
        <div class="gap-title">Urutan gap</div>
        <div class="gap-chips" id="gapChips"></div>
        <div class="gap-status" id="gapStatus">-</div>
      </div>
    </div>

    <div class="two-col">
      <div class="panel glass">
        <h4>Pseudocode (baris aktif disorot)</h4>
        <div class="pseudo" id="pseudo"></div>
      </div>
      <div class="panel glass">
        <h4>Riwayat per gap</h4>
        <table class="history-table"><thead><tr><th>Gap ke-</th><th>h</th><th>Array akhir gap</th><th>Cmp</th><th>Geser</th><th>Tempat</th></tr></thead><tbody id="histBody"></tbody></table>
        <div class="note">Snapshot array di akhir tiap gap; sel yang berubah soal nilai disorot.</div>
      </div>
    </div>

    <div class="two-col">
      <div class="panel glass">
        <h4>Ringkasan &amp; Analisis</h4>
        <div class="summary-box hidden" id="summaryBox"></div>
      </div>
      <div class="panel glass">
        <h4>Stabilitas</h4>
        <div id="stabilityBox" class="stack-empty">Analisis stabilitas muncul setelah selesai.</div>
      </div>
    </div>
    </div>

    <div class="tab-panel" id="panelCmp">
      <div class="sim-card glass">
        <div class="sim-title">Bandingkan Urutan Gap</div>
        <p style="font-size:13px;color:var(--text-secondary);margin-bottom:14px;">
          Jalankan Shell Sort dengan semua urutan gap pada array yang sama. Tabel di bawah
          menunjukkan jumlah gap, perbandingan, dan pergeseran tiap urutan, serta pembanding
          Insertion Sort, Merge Sort, dan Quick Sort.
        </p>
        <div class="error-box" id="cmpErrBox"></div>

        <div class="btn-row" style="margin-bottom:12px;">
          <button class="btn-run" id="btnCmpRun" onclick="runCompare()">Bandingkan Sekarang</button>
          <button class="btn-ghost" onclick="cmpRandomize()">Acak Data</button>
        </div>

        <div class="race-grid" id="cmpRaceGrid"></div>

        <table class="data-table" style="margin-top:14px;"><thead><tr>
          <th>Urutan gap</th><th>Jumlah gap</th><th>Perbandingan</th><th>Pergeseran</th><th>Hasil</th>
        </tr></thead><tbody id="cmpTableBody"></tbody></table>
        <div class="note" id="cmpNote"></div>

        <div class="chart-wrap" id="cmpChartWrap" style="margin-top:24px;"></div>
        <div class="chart-legend" id="cmpChartLegend" style="margin-top:10px;"></div>
        <table class="data-table" style="margin-top:14px;"><thead><tr>
          <th>Skenario / n</th><th>Shell</th><th>Knuth</th><th>Hibbard</th><th>Sedgewick</th><th>Ciura</th><th>Insertion</th><th>Merge</th><th>Quick</th>
        </tr></thead><tbody id="cmpGrowthBody"></tbody></table>
        <div class="note">Grafik dan tabel pertumbuhan dihitung dengan menjalankan algoritma pada data acak seeded (seed = 1000 + n), bukan angka tetap. Skenario: acak, sudah terurut, terbalik, hampir terurut.</div>

        <div style="margin-top:18px;padding-top:14px;border-top:1px solid var(--glass-border);">
          <h4 style="margin-bottom:8px;font-size:12px;text-transform:uppercase;letter-spacing:0.06em;color:var(--text-secondary);">Tambahan &mdash; Urutan gap buruk (pangkat 2)</h4>
          <p style="font-size:13px;color:var(--text-secondary);margin-bottom:10px;">
            Contoh: array berukuran 8 dengan elemen indeks genap kecil (1,2,3,4) dan indeks ganjil besar (100,101,102,103).
            Gap pangkat 2 (…,8,4,2,1) memisahkan genap/ganjil hingga gap terakhir 1, sehingga gap 1 harus melakukan banyak pergeseran.
          </p>
          <div id="cmpP2Box" class="stack-empty">Klik "Bandingkan Sekarang" untuk melihat demo tambahan.</div>
        </div>
      </div>
    </div>
  </main>
</div>

<script>__RNG__</script>
<script>__SHELL__</script>
<script>__INSERTION__</script>
<script>__MERGE__</script>
<script>__QUICK__</script>
<script>
'use strict';
var S = window.ShellEngine;
var I = window.InsertionEngine;
var Rng = window.SortRng;
var steps = [];
var idx = 0;
var playing = false;
var timer = null;
var maxAbs = 1;
var prepared = false;
var curRes = null;
var palettes = ['#6c8eff', '#4ade80', '#fbbf24', '#a855f7', '#22d3ee', '#f472b6'];

function $(id) { return document.getElementById(id); }

function parseInput() {
  var raw = $('arrInput').value.trim();
  if (raw === '') return { ok: false, error: 'Input kosong. Masukkan 2&ndash;30 angka.' };
  var parts = raw.split(','), nums = [];
  for (var k = 0; k < parts.length; k++) {
    var s = parts[k].trim();
    if (s === '') return { ok: false, error: 'Ada elemen kosong pada pemisahan koma.' };
    var v = Number(s);
    if (!isFinite(v)) return { ok: false, error: 'Bukan angka: "' + s + '".' };
    nums.push(v);
  }
  if (nums.length < 2) return { ok: false, error: 'Masukkan minimal 2 angka (diisi ' + nums.length + ').' };
  if (nums.length > 30) return { ok: false, error: 'Maksimal 30 elemen (diisi ' + nums.length + ').' };
  return { ok: true, arr: nums };
}

function computeMaxAbs(arr) { var m = 1; for (var i = 0; i < arr.length; i++) m = Math.max(m, Math.abs(arr[i])); return m; }

function showError(m) { $('errBox').textContent = m; $('errBox').classList.add('show'); }
function clearError() { $('errBox').classList.remove('show'); }
function showWarning(m) { $('warnBox').textContent = m; $('warnBox').classList.add('show'); }
function hideWarning() { $('warnBox').classList.remove('show'); }

function currentOpts() {
  var opts = { direction: $('dirSel').value, gapSeq: $('gapSeqSel').value };
  if (opts.gapSeq === 'custom') opts.customGaps = $('customGaps').value;
  return opts;
}

function buildPrepared() {
  var p = parseInput();
  if (!p.ok) { showError(p.error); hideWarning(); return false; }
  clearError();
  var res = S.buildSteps(p.arr, currentOpts());
  if (res.error) { showError(res.error); hideWarning(); return false; }
  if (res.customWarning) { showWarning(res.customWarning); } else hideWarning();
  steps = res.steps;
  idx = 0;
  maxAbs = computeMaxAbs(p.arr);
  prepared = true;
  curRes = res;
  renderGapChips(res);
  render();
  return true;
}

function clampIdx() {
  if (steps.length === 0) { idx = 0; return; }
  if (idx < 0) idx = 0;
  if (idx > steps.length - 1) idx = steps.length - 1;
}

function barClass(s, i) {
  var cls = 'bar';
  var g = s.g, r = s.r;
  var inActive = g > 0 && r >= 0 && (i % g === r);

  if (s.type === 'done') cls += ' sorted';
  else if (s.type === 'gap_start' || s.type === 'gap_done' || g <= 0 || r < 0) {
    if (g > 0) cls += ' res' + (i % g);
  } else {
    if (inActive) cls += ' res' + (i % g);
    else cls += ' dim';
  }

  if ((s.type === 'key' || s.type === 'compare' || s.type === 'shift') && i === s.tempIdx) cls += ' temp';
  if (s.type === 'compare' && i === s.cmpIdx) cls += ' comparing';
  if (s.type === 'shift') {
    if (i === s.cmpIdx) cls += ' comparing';
    if (i === s.j) cls += ' shifting';
  }
  if (s.type === 'insert' && i === s.j) cls += ' placed';
  return cls;
}

function pointerLabels(s, i) {
  var names = [];
  if (s.type === 'key' && i === s.i) names.push('i');
  if (s.type === 'compare') {
    if (i === s.tempIdx) names.push('i');
    if (i === s.j) names.push('j');
    if (i === s.cmpIdx) names.push('j-g');
  }
  if (s.type === 'shift') {
    if (i === s.j) names.push('j');
    if (i === s.cmpIdx) names.push('j-g');
  }
  if (s.type === 'insert' && i === s.j) names.push('j');
  return names.join(', ');
}

function renderBars(s) {
  var area = $('vizArea');
  area.innerHTML = '';
  var n = s.arr.length;
  var g = s.g, r = s.r;
  for (var i = 0; i < n; i++) {
    var wrap = document.createElement('div');
    wrap.className = 'bar-wrap';

    var bar = document.createElement('div');
    bar.className = barClass(s, i);
    var h = Math.max(8, Math.round((Math.abs(s.arr[i]) / maxAbs) * 170));
    bar.style.height = h + 'px';

    var lbl = document.createElement('div'); lbl.className = 'bar-label'; lbl.textContent = s.arr[i];
    var orig = document.createElement('div'); orig.className = 'bar-orig'; orig.textContent = '#' + s.ids[i];
    var ptr = document.createElement('div'); ptr.className = 'bar-ptr';
    var pl = pointerLabels(s, i);
    ptr.textContent = pl;
    if (pl === '') ptr.style.display = 'none';

    wrap.appendChild(bar); wrap.appendChild(lbl); wrap.appendChild(orig); wrap.appendChild(ptr);
    area.appendChild(wrap);
  }
  area.setAttribute('aria-label', 'Visualisasi batang Shell Sort. ' + s.msg);

  // Tabel alternatif (screen reader)
  var tb = $('vizTable').querySelector('tbody');
  tb.innerHTML = '';
  var tr = document.createElement('tr');
  for (var i = 0; i < n; i++) {
    var td1 = document.createElement('td'); td1.textContent = i;
    var td2 = document.createElement('td'); td2.textContent = s.arr[i];
    var td3 = document.createElement('td'); td3.textContent = s.ids[i];
    tr.appendChild(td1); tr.appendChild(td2); tr.appendChild(td3);
  }
  tb.appendChild(tr);

  // Kurva di antara elemen yang dibandingkan (cmpIdx &harr; j)
  var svg = $('vizCurve');
  var wraps = area.querySelectorAll('.bar-wrap');
  var rects = [];
  var ar = area.getBoundingClientRect();
  for (var i = 0; i < wraps.length; i++) {
    var b = wraps[i].querySelector('.bar');
    var rc = b.getBoundingClientRect();
    rects.push({ x: rc.left - ar.left + rc.width / 2, y: rc.top - ar.top });
  }
  svg.innerHTML = '';
  if (g > 0 && s.cmpIdx >= 0 && s.j >= 0 && s.cmpIdx < rects.length && s.j < rects.length &&
      (s.type === 'compare' || s.type === 'shift')) {
    var p1 = rects[s.cmpIdx], p2 = rects[s.j];
    var stroke = s.type === 'shift' ? '#f87171' : '#60a5fa';
    var cy = Math.min(p1.y, p2.y) - 52;
    var path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('class', 'curve');
    path.setAttribute('stroke', stroke);
    path.setAttribute('d', 'M ' + p1.x + ' ' + p1.y + ' Q ' + ((p1.x + p2.x) / 2) + ' ' + cy + ' ' + p2.x + ' ' + p2.y);
    svg.appendChild(path);
  }
}

function renderGapChips(res) {
  var chips = $('gapChips');
  chips.innerHTML = '';
  var activeGap = curRes && steps.length > 0 ? steps[Math.min(idx, steps.length - 1)].gapIndex : -1;
  res.gapList.forEach(function (g, k) {
    var span = document.createElement('span');
    span.className = 'gap-chip';
    span.textContent = g;
    var isDone = activeGap >= 0 && k < activeGap;
    var isActive = activeGap >= 0 && k === activeGap;
    if (isDone) span.className += ' done';
    else if (isActive) span.className += ' active';
    chips.appendChild(span);
    if (k < res.gapList.length - 1) {
      var sep = document.createElement('span');
      sep.className = 'gap-sep';
      sep.textContent = '\u2192';
      chips.appendChild(sep);
    }
  });
  var box = $('gapStatus');
  if (res.gapList.length === 0) box.textContent = 'Tanpa gap (1 elemen atau kurang).';
  else box.textContent = res.gapList.length + ' gap siap. Mulai simulasi untuk melihat status tiap gap.';
  if (res.customWarning) { showWarning(res.customWarning); } else { hideWarning(); }
}

function renderHistory(curArr) {
  var body = $('histBody');
  body.innerHTML = '';
  if (!curRes) return;
  var prevArr = null;
  curRes.perGap.forEach(function (pg, k) {
    var tr = document.createElement('tr');
    var td0 = document.createElement('td'); td0.textContent = k + 1; tr.appendChild(td0);
    var td1 = document.createElement('td'); td1.textContent = pg.g; tr.appendChild(td1);
    // find the gap_done snapshot for this gap
    var snap = null;
    for (var i = 0; i < steps.length; i++) {
      if (steps[i].type === 'gap_done' && steps[i].gapIndex === pg.g) { snap = steps[i]; break; }
    }
    var arr = snap ? snap.arr : curRes.result;
    var td2 = document.createElement('td');
    td2.className = 'cell-wrap';
    for (var m = 0; m < arr.length; m++) {
      var cell = document.createElement('span');
      cell.className = 'cell';
      cell.textContent = arr[m];
      if (prevArr !== null && prevArr[m] !== arr[m]) cell.className += ' changed';
      td2.appendChild(cell);
    }
    tr.appendChild(td2);
    var td3 = document.createElement('td'); td3.textContent = pg.comparisons; tr.appendChild(td3);
    var td4 = document.createElement('td'); td4.textContent = pg.shifts; tr.appendChild(td4);
    var td5 = document.createElement('td'); td5.textContent = pg.placements; tr.appendChild(td5);
    body.appendChild(tr);
    prevArr = arr;
  });
}

function renderCounters(s) {
  var curGap = s.gapIndex >= 0 ? s.gapIndex : -1;
  var totalG = s.gapTotal;
  var gapEl = $('cGap');
  var gapSub = $('cGapSub');
  if (s.type === 'init') {
    gapEl.textContent = '-';
    gapSub.textContent = totalG > 0 ? totalG + ' gap siap' : 'tanpa gap';
  } else if (s.type === 'done') {
    gapEl.textContent = 'selesai';
    gapSub.textContent = 'Semua gap telah diproses';
  } else {
    gapEl.textContent = 'ke-' + (curGap + 1);
    gapSub.textContent = 'h = ' + s.g + ' (dari ' + totalG + ')';
  }
  $('cCmp').textContent = s.comparisons;
  $('cShift').textContent = s.shifts;
  $('cPlace').textContent = s.placements;

  // per-gap saat ini (delta sejak gap_start terdekat sebelumnya)
  var baseCmp = 0, baseShift = 0, basePlace = 0;
  for (var k = 0; k <= idx; k++) {
    if (steps[k].type === 'gap_start') { baseCmp = steps[k].comparisons; baseShift = steps[k].shifts; basePlace = steps[k].placements; }
  }
  $('cCmpSub').textContent = 'total (' + (s.comparisons - baseCmp) + ' di gap ini)';
  $('cShiftSub').textContent = 'total (' + (s.shifts - baseShift) + ' di gap ini)';
  $('cPlaceSub').textContent = 'total (' + (s.placements - basePlace) + ' di gap ini)';
}

function renderPseudo(activeLine) {
  var box = $('pseudo');
  box.innerHTML = '';
  S.PSEUDOCODE.forEach(function (line, i) {
    var span = document.createElement('span');
    span.className = 'line' + (i === activeLine ? ' active' : '');
    span.textContent = line;
    box.appendChild(span);
  });
}

function renderGapStatus(s) {
  var box = $('gapStatus');
  if (s.type === 'init') { box.textContent = 'Mulai simulasi untuk melihat status gap.'; return; }
  if (s.type === 'done') { box.innerHTML = '<span class="ok">Selesai.</span> Semua gap telah diproses.'; return; }
  if (s.type === 'gap_start') { box.innerHTML = 'Gap <strong>' + s.g + '</strong> aktif &mdash; insertion sort berjarak dimulai.'; return; }
  if (s.type === 'gap_done') { box.innerHTML = 'Gap <strong>' + s.g + '</strong> selesai &mdash; array sekarang ' + s.g + '-sorted.'; return; }
  if (s.g > 0) box.innerHTML = 'Gap aktif <strong>' + s.g + '</strong> (sub-daerah r = ' + s.r + ').';
  else box.textContent = '-';
}

function renderSummary(res) {
  var box = $('summaryBox');
  if (!res) { box.classList.add('hidden'); return; }
  var ins = I.buildSteps(res.result.slice(0), { direction: $('dirSel').value });
  // insertion sort on the ORIGINAL input: use steps[0].arr
  var orig = steps[0] ? steps[0].arr : res.result;
  var insOrig = I.buildSteps(orig.slice(0), { direction: $('dirSel').value });
  var shellShifts = res.shifts;
  var insShifts = insOrig.swaps;
  var saved = insShifts - shellShifts;
  var ratio = insShifts > 0 ? ((saved / insShifts) * 100).toFixed(1) : '0.0';
  var perGapHtml = '';
  res.perGap.forEach(function (pg) {
    perGapHtml += '<div style="margin-bottom:4px; font-size:12.5px;">Gap <strong>' + pg.g + '</strong>: cmp=' + pg.comparisons + ', geser=' + pg.shifts + ', tempat=' + pg.placements + '</div>';
  });
  var sortedOk = res.sorted;
  var lastGapOne = res.gapList.length > 0 && res.gapList[res.gapList.length - 1] === 1;
  var note = lastGapOne ? '<span class="ok">Gap terakhir = 1 &rarr; hasil terjamin terurut.</span>' :
    '<span class="warn">Gap terakhir &lt;> 1 &rarr; hasil mungkin belum terurut.</span>';
  box.innerHTML = '<strong>Ringkasan akhir</strong><br>' +
    'Hasil terurut: <span class="' + (sortedOk ? 'ok' : 'warn') + '">[' + res.result.join(', ') + ']</span> ' + note + '<br>' +
    'Total perbandingan: <strong>' + res.comparisons + '</strong> | total pergeseran: <strong>' + res.shifts + '</strong> | total penempatan: <strong>' + res.placements + '</strong><br>' +
    'Rincian per gap:<br>' + perGapHtml +
    '<br>Bandingkan dengan Insertion Sort biasa pada array yang sama:<br>' +
    'Insertion geser = ' + insShifts + ' (jumlah inversi) | Shell geser = ' + shellShifts + '<br>' +
    'Penghematan pergeseran: <strong>' + saved + '</strong> (' + ratio + '% lebih sedikit)<br>' +
    '<strong>Kesimpulan:</strong> Shell Sort ' + (saved > 0 ? 'hemat ' + saved + ' operasi geser dibanding Insertion Sort pada data ini.' : 'tidak menghemat operasi geser pada data ini.') +
    ' Shell Sort in-place O(1) memori dan tidak stabil.';
  box.classList.remove('hidden');
}

function renderStability(res) {
  var box = $('stabilityBox');
  if (!res || res.n <= 1) { box.textContent = 'Demo stabilitas muncul setelah selesai.'; return; }
  var groups = {};
  for (var k = 0; k < res.n; k++) {
    var key = String(res.result[k]);
    (groups[key] = groups[key] || []).push(res.resultIds[k]);
  }
  var hasDups = false;
  var html = '<strong>Urutan indeks asal elemen setelah pengurutan:</strong><br>';
  for (var g in groups) {
    if (!groups.hasOwnProperty(g)) continue;
    var arr = groups[g];
    if (arr.length > 1) {
      hasDups = true;
      var ordered = true;
      for (var m = 1; m < arr.length; m++) if (arr[m] < arr[m - 1]) { ordered = false; break; }
      html += '<div style="margin-bottom:6px;">Nilai <strong>' + g + '</strong>: indeks asal [' + arr.join(', ') + '] ' +
        (ordered ? '<span class="ok">&#10003; Terjaga (stabil)</span>' : '<span class="warn">&#10007; Berubah (tidak stabil)</span>') + '</div>';
    }
  }
  if (!hasDups) html = 'Tidak ada nilai kembar pada data ini untuk mendemonstasikan stabilitas.';
  box.innerHTML = html;
}

function render() {
  if (!prepared || steps.length === 0) return;
  clampIdx();
  var s = steps[idx];
  renderBars(s);
  renderPseudo(s.activeLine);
  renderCounters(s);
  renderGapStatus(s);
  renderHistory(s.arr);
  $('stepLog').innerHTML = s.msg;

  var atEnd = idx >= steps.length - 1;
  $('btnPrev').disabled = idx <= 0;
  $('btnNext').disabled = atEnd;
  $('btnRun').textContent = playing ? 'Pause' : 'Urutkan';

  if (atEnd) {
    renderSummary(curRes);
    renderStability(curRes);
  } else {
    $('summaryBox').classList.add('hidden');
    $('stabilityBox').textContent = 'Analisis stabilitas muncul setelah selesai.';
  }
}

function stopTimer() { if (timer) { clearTimeout(timer); timer = null; } playing = false; }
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
  playing = true; render(); tick();
}

function stepForward() { stopTimer(); if (!prepared) buildPrepared(); if (idx < steps.length - 1) { idx++; render(); } }
function stepBack() { stopTimer(); if (!prepared) return; if (idx > 0) { idx--; render(); } }

function resetSort() { stopTimer(); if (!buildPrepared()) return; idx = 0; render(); }

function randomize() {
  var size = parseInt($('randSize').value, 10);
  var seed = parseInt($('randSeed').value, 10);
  if (isNaN(size) || size < 2) size = 8;
  if (size > 30) size = 30;
  if (isNaN(seed)) { showError('Seed harus berupa bilangan bulat.'); hideWarning(); return; }
  clearError();
  var arr = Rng.randomArray(size, seed, { min: -9, max: 99 });
  $('arrInput').value = arr.join(', ');
  resetSort();
}

function applyExample(kind) {
  var arr;
  if (kind === 'contoh') arr = [35, 33, 42, 10, 14, 19, 27, 44];
  else if (kind === 'sorted') arr = [1, 2, 3, 4, 5, 6, 7, 8];
  else if (kind === 'nearly') arr = [1, 2, 3, 5, 4, 6, 7, 8];
  else if (kind === 'reverse') arr = [8, 7, 6, 5, 4, 3, 2, 1];
  else if (kind === 'dups') arr = [5, 3, 5, 1, 3, 5, 1, 3];
  else if (kind === 'odd') arr = [38, 27, 43, 3, 9, 82, 10];
  else if (kind === 'neg') arr = [-5, 3.14, 0, -2.5, 7];
  else if (kind === 'one') arr = [42];
  else return;
  $('arrInput').value = arr.join(', ');
  resetSort();
}

function jumpEndGap() {
  stopTimer();
  if (!prepared) return;
  var cur = steps[idx].gapIndex;
  var target = -1;
  for (var k = idx; k < steps.length; k++) {
    if (steps[k].type === 'gap_done' && steps[k].gapIndex === cur) { target = k; break; }
  }
  if (target < 0) {
    for (var k = idx; k < steps.length; k++) {
      if (steps[k].type === 'gap_start' && steps[k].gapIndex === cur + 1) { target = k; break; }
    }
  }
  if (target >= 0) { idx = target; render(); }
}

function jumpNextGap() {
  stopTimer();
  if (!prepared) return;
  var cur = steps[idx].gapIndex;
  var maxG = steps.reduce(function (m, s) { return Math.max(m, s.gapIndex); }, -1);
  if (cur >= maxG) return;
  for (var k = idx + 1; k < steps.length; k++) {
    if (steps[k].type === 'gap_start' && steps[k].gapIndex === cur + 1) { idx = k; render(); return; }
  }
}

function jumpEnd() {
  stopTimer();
  if (!prepared) return;
  idx = steps.length - 1; render();
}

function copySteps() {
  if (!prepared) buildPrepared();
  var lines = [];
  for (var k = 0; k < steps.length; k++) lines.push('[' + steps[k].type + '] ' + steps[k].msg);
  var last = steps[steps.length - 1];
  lines.push('Hasil akhir: [' + last.arr.join(', ') + '] | perbandingan=' + last.comparisons + ' | pergeseran=' + last.shifts + ' | penempatan=' + last.placements);
  var text = lines.join('\n');
  if (navigator.clipboard && navigator.clipboard.writeText) {
    navigator.clipboard.writeText(text).then(function () { $('stepLog').innerHTML = '<strong>Langkah disalin ke clipboard.</strong>'; }, function () { fallbackCopy(text); });
  } else fallbackCopy(text);
}
function fallbackCopy(text) {
  var ta = document.createElement('textarea'); ta.value = text; document.body.appendChild(ta); ta.select();
  try { document.execCommand('copy'); $('stepLog').innerHTML = '<strong>Langkah disalin ke clipboard.</strong>'; }
  catch (e) { $('stepLog').innerHTML = 'Gagal menyalin otomatis.'; }
  document.body.removeChild(ta);
}

$('gapSeqSel').addEventListener('change', function () {
  var grp = $('customGapGroup');
  if (this.value === 'custom') grp.classList.remove('hidden'); else grp.classList.add('hidden');
  stopTimer(); resetSort();
});
$('dirSel').addEventListener('change', function () { stopTimer(); resetSort(); });
$('exSel').addEventListener('change', function () { if (this.value) applyExample(this.value); });

function tabSim() { $('panelSim').classList.add('active'); $('panelCmp').classList.remove('active'); $('tabSimBtn').classList.add('active'); $('tabCmpBtn').classList.remove('active'); }
function tabCmp() { $('panelCmp').classList.add('active'); $('panelSim').classList.remove('active'); $('tabCmpBtn').classList.add('active'); $('tabSimBtn').classList.remove('active'); }

function cmpShiftOf(res) {
  if (res.shifts != null) return res.shifts;
  if (res.swaps != null) return res.swaps;
  if (res.writes != null) return res.writes;
  return 0;
}

function runCompare() {
  var p = parseInput();
  if (!p.ok) { showError(p.error); return; }
  clearError();
  var arr = p.arr;
  var dir = $('dirSel').value;
  var maxAbs = computeMaxAbs(arr);

  var seqs = [
    { key: 'shell', label: 'Shell' },
    { key: 'knuth', label: 'Knuth' },
    { key: 'hibbard', label: 'Hibbard' },
    { key: 'sedgewick', label: 'Sedgewick' },
    { key: 'ciura', label: 'Ciura' }
  ];
  var custom = $('gapSeqSel').value === 'custom' ? $('customGaps').value : null;
  if (custom) seqs.push({ key: 'custom', label: 'Kustom', customGaps: custom });

  var results = [];
  seqs.forEach(function (sq) {
    var opts = { gapSeq: sq.key, direction: dir };
    if (sq.customGaps != null) opts.customGaps = sq.customGaps;
    var res = S.buildSteps(arr, opts);
    if (res.error) return;
    results.push({ key: sq.key, label: sq.label, res: res });
  });

  // pembanding: Insertion, Merge, Quick pada array yang sama
  var ins = I.buildSteps(arr.slice(), { direction: dir });
  var mer = M.buildSteps(arr.slice(), { variant: 'topdown', direction: dir });
  var qui = Q.buildSteps(arr.slice(), { direction: dir });
  results.push({ key: 'insertion', label: 'Insertion', res: ins });
  results.push({ key: 'merge', label: 'Merge', res: mer });
  results.push({ key: 'quick', label: 'Quick', res: qui });

  var grid = $('cmpRaceGrid');
  grid.innerHTML = '';
  results.forEach(function (r) {
    var col = document.createElement('div');
    col.className = 'race-col glass';
    var name = document.createElement('div');
    name.className = 'race-name';
    name.textContent = r.label + (r.key === 'custom' ? ' (kustom)' : '');
    col.appendChild(name);
    var viz = document.createElement('div');
    viz.className = 'mini-viz';
    viz.setAttribute('role', 'img');
    viz.setAttribute('aria-label', r.label + ' hasil [' + r.res.result.join(', ') + ']');
    var maxH = 100;
    r.res.result.forEach(function (v, i) {
      var wrap = document.createElement('div'); wrap.className = 'mini-wrap';
      var bar = document.createElement('div');
      bar.className = 'mini-bar' + (i % 2 === 0 ? ' sorted' : '');
      bar.style.height = Math.max(3, Math.round((Math.abs(v) / maxAbs) * maxH)) + 'px';
      var lbl = document.createElement('div'); lbl.className = 'mini-lbl'; lbl.textContent = v;
      wrap.appendChild(bar); wrap.appendChild(lbl);
      viz.appendChild(wrap);
    });
    col.appendChild(viz);
    var stats = document.createElement('div');
    stats.className = 'race-stats';
    stats.innerHTML = 'gap: ' + (r.res.gapList ? r.res.gapList.length : '-') +
      ' | cmp: <strong>' + r.res.comparisons + '</strong> | geser: <strong>' + cmpShiftOf(r.res) + '</strong>';
    col.appendChild(stats);
    grid.appendChild(col);
  });

  var body = $('cmpTableBody');
  body.innerHTML = '';
  results.forEach(function (r) {
    var tr = document.createElement('tr');
    tr.innerHTML = '<td>' + r.label + (r.key === 'custom' ? ' (kustom)' : '') + '</td>' +
      '<td>' + (r.res.gapList ? r.res.gapList.length : '-') + '</td>' +
      '<td>' + r.res.comparisons + '</td>' +
      '<td>' + cmpShiftOf(r.res) + '</td>' +
      '<td>[' + r.res.result.join(', ') + ']</td>';
    body.appendChild(tr);
  });

  var notes = [];
  results.forEach(function (r) { if (r.res.customWarning) notes.push(r.label + ': ' + r.res.customWarning); });
  $('cmpNote').innerHTML = notes.length ? '<span class="warn">' + notes.join(' ') + '</span>' : '';

  renderGrowthCompare(arr);
  renderP2(arr);
}

function cmpRandomize() {
  var size = parseInt($('randSize').value, 10);
  var seed = parseInt($('randSeed').value, 10);
  if (isNaN(size) || size < 2) size = 8;
  if (size > 30) size = 30;
  if (isNaN(seed)) { showError('Seed harus bilangan bulat.'); return; }
  clearError();
  var arr = Rng.randomArray(size, seed, { min: -9, max: 99 });
  $('arrInput').value = arr.join(', ');
  runCompare();
}

function scenarioArray(kind, n) {
  if (kind === 'sorted') return Array.from({ length: n }, function (_, i) { return i + 1; });
  if (kind === 'reverse') return Array.from({ length: n }, function (_, i) { return n - i; });
  if (kind === 'nearly') {
    var a = Array.from({ length: n }, function (_, i) { return i + 1; });
    if (n >= 2) { var t = a[1]; a[1] = a[2]; a[2] = t; }
    return a;
  }
  // acak seeded
  return Rng.randomArray(n, 1000 + n, { min: -9, max: 99 });
}

function renderGrowthCompare(curArr) {
  var ns = [10, 20, 50, 100, 200];
  var seqs = ['shell', 'knuth', 'hibbard', 'sedgewick', 'ciura'];
  var scenarios = [
    { key: 'acak', label: 'Acak (seeded)' },
    { key: 'sorted', label: 'Sudah terurut' },
    { key: 'reverse', label: 'Terbalik' },
    { key: 'nearly', label: 'Hampir terurut' }
  ];
  var wrap = $('cmpChartWrap');
  wrap.innerHTML = '';

  scenarios.forEach(function (sc) {
    var series = {};
    seqs.forEach(function (s) { series[s] = []; });
    series.insertion = []; series.merge = []; series.quick = [];
    ns.forEach(function (n) {
      var a = scenarioArray(sc.key, n);
      seqs.forEach(function (s) {
        var r = S.buildSteps(a, { gapSeq: s, direction: 'asc' });
        series[s].push(r.comparisons);
      });
      series.insertion.push(I.buildSteps(a.slice(), { direction: 'asc' }).comparisons);
      series.merge.push(M.buildSteps(a.slice(), { variant: 'topdown', direction: 'asc' }).comparisons);
      series.quick.push(Q.buildSteps(a.slice(), { direction: 'asc' }).comparisons);
    });

    var W = 640, H = 150, padL = 42, padR = 14, padT = 14, padB = 30;
    var maxY = 1;
    Object.keys(series).forEach(function (k) { series[k].forEach(function (v) { maxY = Math.max(maxY, v); }); });
    var xs = function (i) { return padL + (W - padL - padR) * (i / (ns.length - 1)); };
    var ys = function (v) { return H - padB - (H - padT - padB) * (v / maxY); };

    var svg = '<svg width="' + W + '" height="' + H + '" viewBox="0 0 ' + W + ' ' + H + '" role="img" aria-label="Perbandingan ' + sc.label + '">';
    for (var g = 0; g <= 4; g++) {
      var yy = padT + (H - padT - padB) * (g / 4);
      var val = Math.round(maxY * (1 - g / 4));
      svg += '<line x1="' + padL + '" y1="' + yy + '" x2="' + (W - padR) + '" y2="' + yy + '" stroke="rgba(128,128,160,0.2)" stroke-width="1"/>';
      svg += '<text x="' + (padL - 5) + '" y="' + (yy + 4) + '" text-anchor="end" fill="#9898b0" font-size="9">' + val + '</text>';
    }
    ns.forEach(function (n, i) {
      svg += '<text x="' + xs(i) + '" y="' + (H - padB + 14) + '" text-anchor="middle" fill="#9898b0" font-size="9">' + n + '</text>';
    });
    svg += '<text x="' + padL + '" y="' + (padT - 4) + '" fill="#9898b0" font-size="10" font-weight="700">' + sc.label + '</text>';

    var map = { shell: '#6c8eff', knuth: '#4ade80', hibbard: '#fbbf24', sedgewick: '#a855f7', ciura: '#22d3ee', insertion: '#f472b6', merge: '#15803d', quick: '#a855f7' };
    seqs.concat(['insertion', 'merge', 'quick']).forEach(function (k) {
      var pts = series[k].map(function (v, i) { return xs(i) + ',' + ys(v); }).join(' ');
      svg += '<polyline fill="none" stroke="' + map[k] + '" stroke-width="1.6" points="' + pts + '"/>';
      series[k].forEach(function (v, i) { svg += '<circle cx="' + xs(i) + '" cy="' + ys(v) + '" r="2.5" fill="' + map[k] + '"/>'; });
    });
    svg += '</svg>';
    wrap.innerHTML += svg;
  });

  $('cmpChartLegend').innerHTML = {
    shell: 'Shell', knuth: 'Knuth', hibbard: 'Hibbard', sedgewick: 'Sedgewick', ciura: 'Ciura',
    insertion: 'Insertion', merge: 'Merge', quick: 'Quick'
  };
  var map = { shell: '#6c8eff', knuth: '#4ade80', hibbard: '#fbbf24', sedgewick: '#a855f7', ciura: '#22d3ee', insertion: '#f472b6', merge: '#15803d', quick: '#a855f7' };
  var html = '';
  Object.keys(map).forEach(function (k) {
    html += '<span class="chip"><span class="sw" style="background:' + map[k] + '"></span>' + ( {shell:'Shell',knuth:'Knuth',hibbard:'Hibbard',sedgewick:'Sedgewick',ciura:'Ciura',insertion:'Insertion',merge:'Merge',quick:'Quick'}[k] ) + '</span>';
  });
  $('cmpChartLegend').innerHTML = html;

  var gbody = $('cmpGrowthBody');
  gbody.innerHTML = '';
  scenarios.forEach(function (sc) {
    ns.forEach(function (n, ni) {
      var a = scenarioArray(sc.key, n);
      var row = ['<td>' + (ni === 0 ? sc.label : '') + (ni === 0 ? '' : '') + ' n=' + n + '</td>'];
      seqs.forEach(function (s) {
        var r = S.buildSteps(a, { gapSeq: s, direction: 'asc' });
        row.push('<td>' + r.comparisons + '</td>');
      });
      row.push('<td>' + I.buildSteps(a.slice(), { direction: 'asc' }).comparisons + '</td>');
      row.push('<td>' + M.buildSteps(a.slice(), { variant: 'topdown', direction: 'asc' }).comparisons + '</td>');
      row.push('<td>' + Q.buildSteps(a.slice(), { direction: 'asc' }).comparisons + '</td>');
      var tr = document.createElement('tr');
      tr.innerHTML = row.join('');
      gbody.appendChild(tr);
    });
  });
}

function renderP2(arr) {
  var box = $('cmpP2Box');
  var n = arr.length;
  // demo pakai array bawaan contoh-genap/ganjil untuk konsistensi
  var demo = [1, 100, 2, 101, 3, 102, 4, 103];
  var p2 = S.buildSteps(demo.slice(), { gapSeq: 'custom', customGaps: '4, 2, 1', direction: 'asc' });
  var ci = S.buildSteps(demo.slice(), { gapSeq: 'ciura', direction: 'asc' }); // [4,1] untuk n=8
  box.innerHTML = '<strong>Data:</strong> [' + demo.join(', ') + '] (genap kecil di indeks genap, ganjil besar di indeks ganjil)<br>' +
    'Gap pangkat 2 [4,2,1]: gap-1 geser = <strong>' + p2.perGap[p2.perGap.length - 1].shifts + '</strong>, total geser = ' + p2.shifts + '<br>' +
    'Ciura [4,1]: gap-1 geser = <strong>' + ci.perGap[ci.perGap.length - 1].shifts + '</strong>, total geser = ' + ci.shifts + '<br>' +
    '<span class="warn">Gap pangkat 2 memisahkan genap/ganjil hingga gap akhir, sehingga gap 1 (insertion biasa) harus melakukan lebih banyak pergeseran.</span>';
}

$('btnCmpRun').addEventListener('click', runCompare);
window.addEventListener('DOMContentLoaded', function () { renderPseudo(-1); resetSort(); });
</script>
"##;
    let body = body
        .replace("__RNG__", include_str!("sorting/rng.js"))
        .replace("__SHELL__", include_str!("sorting/shell.js"))
        .replace("__INSERTION__", include_str!("sorting/insertion.js"));
    Html(layout("Shell Sort", "shell", "/Learning/", &body))
}

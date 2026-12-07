use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let mut body = String::from(r#"
<style>
  .tl-layout { display:flex; min-height:calc(100vh - 96px); max-width:1100px; margin:0 auto; padding:32px 24px 64px; gap:24px; }
  .tl-sidebar { width:240px; flex-shrink:0; }
  .tl-sidebar-inner { position:sticky; top:88px; padding:20px 16px; border-radius:var(--radius-lg); }
  .tl-sidebar-title { font-size:10.5px; font-weight:700; letter-spacing:.1em; text-transform:uppercase; color:var(--text-muted); margin-bottom:12px; padding:0 8px; }
  .tl-sidebar-nav { list-style:none; }
  .tl-sidebar-nav li + li { margin-top:2px; }
  .tl-sidebar-label { display:block; padding:12px 8px 4px; color:var(--text-muted); font-size:10px; font-weight:700; letter-spacing:.08em; text-transform:uppercase; }
  .tl-sidebar-nav a { display:flex; align-items:center; gap:8px; padding:8px 10px; border-radius:var(--radius-sm); color:var(--text-secondary); font-size:13px; font-weight:500; text-decoration:none; transition:color var(--transition),background var(--transition); }
  .tl-sidebar-nav a:hover { color:var(--text-primary); background:var(--glass-hover); }
  .tl-sidebar-nav a.active { color:var(--accent); background:var(--accent-soft); }
  .tl-sidebar-dot { width:6px; height:6px; border-radius:50%; background:currentColor; opacity:.6; }
  .tl-content { flex:1; min-width:0; }
  .tl-header { margin-bottom:24px; }
  .tl-header .label { margin-bottom:14px; }
  .tl-header h1 { margin-bottom:8px; }
  .tl-header p { max-width:720px; font-size:14px; line-height:1.75; }
  .tl-card { padding:24px; margin-bottom:20px; border-radius:var(--radius-lg); }
  .tl-card h2,.tl-card h3 { margin-bottom:10px; }
  .tl-card p { line-height:1.7; }
  .tl-terms { display:flex; gap:9px; flex-wrap:wrap; margin-top:16px; }
  .tl-term { position:relative; border:1px solid var(--accent-border); background:var(--accent-soft); color:var(--accent); padding:8px 12px; border-radius:99px; font-family:inherit; font-size:10.5px; font-weight:700; letter-spacing:.05em; cursor:help; }
  .tl-term span { position:absolute; z-index:20; left:0; top:calc(100% + 8px); width:260px; padding:12px; border:1px solid var(--glass-border); border-radius:10px; background:var(--bg-elevated); color:var(--text-secondary); font-size:12px; font-weight:400; line-height:1.5; letter-spacing:0; opacity:0; pointer-events:none; box-shadow:var(--shadow-md); }
  .tl-term:hover span,.tl-term:focus span { opacity:1; }
  .tl-tabs { display:flex; gap:7px; flex-wrap:wrap; margin:22px 0 16px; }
  .tl-tab,.tl-btn { padding:9px 13px; border:1px solid var(--glass-border); border-radius:10px; background:var(--glass-bg); color:var(--text-secondary); font-family:inherit; font-size:12px; font-weight:600; cursor:pointer; transition:all var(--transition); }
  .tl-tab:hover,.tl-btn:hover { background:var(--glass-hover); color:var(--text-primary); }
  .tl-tab.active,.tl-btn-primary { background:var(--accent); border-color:var(--accent); color:#fff; }
  .tl-btn-danger { color:#ef4444; }
  .tl-panel { display:none; }
  .tl-panel.active { display:block; }
  .tl-panel-title { margin-bottom:6px; color:var(--text-primary); font-size:13px; font-weight:700; letter-spacing:.04em; text-transform:uppercase; }
  .tl-muted { margin:0 0 16px; color:var(--text-muted); font-size:12.5px; }
  .tl-row { display:flex; gap:10px; flex-wrap:wrap; align-items:flex-end; margin-bottom:14px; }
  .tl-field { display:flex; flex:1 1 190px; flex-direction:column; gap:5px; min-width:0; }
  .tl-field.compact { flex:0 1 150px; }
  .tl-field label { color:var(--text-muted); font-size:10.5px; font-weight:700; letter-spacing:.05em; text-transform:uppercase; }
  .tl-input,.tl-select,.tl-textarea { width:100%; padding:10px 12px; border:1px solid var(--glass-border); border-radius:9px; background:var(--bg-base); color:var(--text-primary); font:13px/1.5 'Inter',system-ui,sans-serif; }
  .tl-textarea { min-height:135px; resize:vertical; font-family:ui-monospace,SFMono-Regular,monospace; }
  .tl-input:focus,.tl-select:focus,.tl-textarea:focus { outline:2px solid var(--accent-border); border-color:var(--accent); }
  .tl-actions { display:flex; gap:8px; flex-wrap:wrap; margin:10px 0 16px; }
  .tl-error { display:none; margin:10px 0; padding:11px 13px; border:1px solid rgba(239,68,68,.4); border-radius:9px; background:rgba(239,68,68,.08); color:#ef7777; font-size:12.5px; line-height:1.6; }
  .tl-error.visible { display:block; }
  .tl-output { margin-top:14px; }
  .tl-svg-wrap { overflow:auto; border:1px solid var(--glass-border); border-radius:12px; background:var(--glass-bg); }
  .tl-svg { display:block; width:100%; min-width:480px; max-height:650px; }
  .tl-svg text { font-family:'Inter',system-ui,sans-serif; fill:var(--text-primary); }
  .tl-node-button { border:0; background:none; color:var(--accent); font-family:inherit; font-size:12px; font-weight:700; cursor:pointer; }
  .tl-legend { display:flex; gap:12px; flex-wrap:wrap; margin:9px 0; color:var(--text-secondary); font-size:11px; }
  .tl-legend i { display:inline-block; width:10px; height:10px; margin-right:4px; border-radius:50%; vertical-align:-1px; }
  .tl-table-wrap { max-width:100%; overflow:auto; margin-top:12px; }
  .tl-table { width:100%; border-collapse:collapse; font-size:12px; }
  .tl-table th,.tl-table td { padding:8px 9px; border-bottom:1px solid var(--glass-border); text-align:left; vertical-align:top; }
  .tl-table th { color:var(--text-muted); font-size:10px; letter-spacing:.04em; text-transform:uppercase; }
  .tl-table td { color:var(--text-secondary); }
  .tl-stat-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(125px,1fr)); gap:9px; margin:12px 0; }
  .tl-stat { padding:11px; border:1px solid var(--glass-border); border-radius:10px; background:var(--glass-bg); }
  .tl-stat small { display:block; color:var(--text-muted); font-size:10px; text-transform:uppercase; }
  .tl-stat strong { display:block; margin-top:4px; color:var(--text-primary); font-size:15px; }
  .tl-detail { margin-top:12px; padding:13px; border:1px solid var(--accent-border); border-radius:10px; background:var(--accent-soft); color:var(--text-secondary); font-size:12px; line-height:1.65; }
  .tl-timeline { max-height:260px; overflow:auto; padding:0; list-style:none; }
  .tl-timeline li { padding:8px 10px; border-bottom:1px solid var(--glass-border); color:var(--text-secondary); font-size:12px; line-height:1.55; }
  .tl-timeline li.active { background:var(--accent-soft); color:var(--text-primary); }
  .tl-code { padding:12px; border-radius:9px; background:var(--bg-base); color:var(--text-secondary); font:12px/1.8 ui-monospace,monospace; }
  .tl-code span { display:block; }
  .tl-code .active { display:block; color:var(--accent); font-weight:700; }
  .tl-split { display:grid; grid-template-columns:repeat(auto-fit,minmax(230px,1fr)); gap:12px; }
  .tl-mini { min-width:0; padding:11px; border:1px solid var(--glass-border); border-radius:10px; }
  .tl-mini h4 { margin:0 0 6px; color:var(--text-primary); font-size:12px; }
  .tl-mini svg { width:100%; min-height:170px; }
  .tl-feedback { margin:10px 0; color:var(--text-secondary); font-size:13px; line-height:1.6; }
  .tl-ok { color:#4ade80!important; }
  .tl-bad { color:#f87171!important; }
  .tl-hidden { display:none!important; }
  @media (max-width:760px) { .tl-layout { flex-direction:column; } .tl-sidebar { width:100%; } .tl-sidebar-inner { position:static; } }
  @media (max-width:540px) { .tl-layout { padding:22px 14px 44px; } .tl-card { padding:17px; } .tl-tab { flex:1; } .tl-svg { min-width:420px; } }
  @media (prefers-reduced-motion:reduce) { .tl-layout * { scroll-behavior:auto!important; transition:none!important; animation:none!important; } }
</style>

<div class="tl-layout">
  <aside class="tl-sidebar" aria-label="Navigasi pembelajaran">
    <div class="tl-sidebar-inner glass">
      <div class="tl-sidebar-title">Pembelajaran</div>
      <ul class="tl-sidebar-nav">
        <span class="tl-sidebar-label">Algoritma Sorting</span>
        <li><a href="/Learning/Insert-Sorting/"><i class="tl-sidebar-dot"></i>Insertion Sort</a></li>
        <li><a href="/Learning/Bubble-Sorting/"><i class="tl-sidebar-dot"></i>Bubble Sort</a></li>
        <li><a href="/Learning/Selection-Sorting/"><i class="tl-sidebar-dot"></i>Selection Sort</a></li>
        <li><a href="/Learning/Quick-Sorting/"><i class="tl-sidebar-dot"></i>Quick Sort</a></li>
        <li><a href="/Learning/Merge-Sorting/"><i class="tl-sidebar-dot"></i>Merge Sort</a></li>
        <li><a href="/Learning/Benchmark/"><i class="tl-sidebar-dot"></i>Benchmark</a></li>
        <span class="tl-sidebar-label">Pointer &amp; Memori</span>
        <li><a href="/Learning/Pointer/"><i class="tl-sidebar-dot"></i>Pointer Simulation</a></li>
        <span class="tl-sidebar-label">Statistika &amp; Probabilitas</span>
        <li><a href="/Learning/Distribusi-Normal/"><i class="tl-sidebar-dot"></i>Distribusi Normal</a></li>
        <span class="tl-sidebar-label">Graf Terapan</span>
        <li><a href="/Learning/Pohon/"><i class="tl-sidebar-dot"></i>Pohon (Graf Terapan)</a></li>
        <li><a href="/Learning/Tree-Struktur-Data/" class="active" aria-current="page"><i class="tl-sidebar-dot"></i>Tree &amp; Penelusuran Tree</a></li>
        <span class="tl-sidebar-label">Jaringan Komputer</span>
        <li><a href="/Learning/Jaringan-Komputer/"><i class="tl-sidebar-dot"></i>Jaringan Komputer</a></li>
        <span class="tl-sidebar-label">Aljabar Linear</span>
        <li><a href="/Learning/Nilai-Eigen/"><i class="tl-sidebar-dot"></i>Nilai &amp; Vektor Eigen</a></li>
      </ul>
    </div>
  </aside>

  <main class="tl-content">
    <header class="tl-header">
      <div class="label">Graf Terapan</div>
      <h1>Tree &amp; Penelusuran Tree</h1>
      <p>Pelajari tree sebagai struktur data hierarkis: bangun tree dari input sendiri, periksa propertinya, telusuri simpul, dan rekonstruksi tree dari urutan traversal.</p>
    </header>

    <section class="tl-card glass" aria-labelledby="tl-concept-title">
      <h2 id="tl-concept-title">Konsep Dasar</h2>
      <p>Tree adalah struktur data non-linear yang mengatur data secara hierarkis. Satu simpul menjadi root dan simpul lain tersusun sebagai anak serta subtree, tanpa siklus.</p>
      <div class="tl-terms">
        <button class="tl-term" type="button">ROOT &amp; SIMPUL<span>Root adalah simpul paling atas. Simpul berisi data dan hubungan ke cabang anaknya.</span></button>
        <button class="tl-term" type="button">LEVEL &amp; DERAJAT<span>Root berada di level 1; derajat simpul adalah jumlah anak langsungnya. Simpul berderajat 0 adalah daun.</span></button>
        <button class="tl-term" type="button">BINARY TREE<span>Setiap simpul memiliki paling banyak dua anak: anak kiri dan anak kanan.</span></button>
        <button class="tl-term" type="button">TRAVERSAL<span>Preorder NLR, inorder LNR, dan postorder LRN menentukan urutan kunjungan simpul.</span></button>
      </div>
    </section>

    <nav class="tl-tabs" role="tablist" aria-label="Modul pembelajaran Tree">
      <button class="tl-tab active" role="tab" id="tab-general" aria-controls="panel-general" aria-selected="true" data-panel="panel-general">A · Terminologi</button>
      <button class="tl-tab" role="tab" id="tab-binary" aria-controls="panel-binary" aria-selected="false" data-panel="panel-binary">B · Binary Tree</button>
      <button class="tl-tab" role="tab" id="tab-traversal" aria-controls="panel-traversal" aria-selected="false" data-panel="panel-traversal">C · Traversal</button>
      <button class="tl-tab" role="tab" id="tab-reconstruct" aria-controls="panel-reconstruct" aria-selected="false" data-panel="panel-reconstruct">D · Rekonstruksi</button>
      <button class="tl-tab" role="tab" id="tab-practice" aria-controls="panel-practice" aria-selected="false" data-panel="panel-practice">E · Latihan</button>
    </nav>

    <section class="tl-panel active" id="panel-general" role="tabpanel" aria-labelledby="tab-general">
      <div class="tl-card glass">
        <div class="tl-panel-title">Modul A · Terminologi Tree</div>
        <p class="tl-muted">Satu baris untuk setiap simpul induk, misalnya <code>A: B C</code>. Simpul daun boleh ditulis sebagai <code>B:</code>.</p>
        <label class="tl-field" for="general-input"><span>Daftar simpul dan anak</span>
          <textarea class="tl-textarea" id="general-input" spellcheck="false">A: B C
B: D E
C: F G H
D: I
E: J K
G: L M
M: N O</textarea>
        </label>
        <div class="tl-actions">
          <button class="tl-btn tl-btn-primary" id="general-build" type="button">Gambar Tree</button>
          <select class="tl-select" id="general-example" aria-label="Pilih contoh tree">
            <option value="dict">Contoh Gambar 1 diktat</option><option value="single">Tree satu simpul</option><option value="skew">Tree miring</option><option value="wide">Tree lebar</option>
          </select>
          <button class="tl-btn" id="general-use-example" type="button">Contoh</button>
          <button class="tl-btn tl-btn-danger" id="general-reset" type="button">Reset</button>
        </div>
        <div class="tl-error" id="general-error" role="alert"></div>
        <div class="tl-stat-grid" id="general-summary" aria-live="polite"></div>
        <div class="tl-svg-wrap"><svg class="tl-svg" id="general-svg" role="img" aria-label="Visualisasi tree umum"></svg></div>
        <div class="tl-legend"><span><i style="background:var(--accent)"></i>Simpul</span><span><i style="background:#fbbf24"></i>Ancestor</span><span><i style="background:#4ade80"></i>Descendant</span><span><i style="background:#c084fc"></i>Sibling</span></div>
        <div class="tl-detail" id="general-detail" aria-live="polite">Pilih simpul pada gambar atau tabel untuk melihat properti.</div>
        <div class="tl-table-wrap" id="general-table"></div>
        <div class="tl-feedback" id="general-forest"></div>
      </div>
    </section>

    <section class="tl-panel" id="panel-binary" role="tabpanel" aria-labelledby="tab-binary">
      <div class="tl-card glass">
        <div class="tl-panel-title">Modul B · Binary Tree</div>
        <p class="tl-muted">Bangun BST dari urutan sisip, edit binary tree dengan format kiri-kanan, atau buat complete tree. Huruf dibandingkan abjad; jika semua nilai angka, dibandingkan numerik.</p>
        <div class="tl-row">
          <label class="tl-field compact" for="binary-mode"><span>Mode bangun</span>
            <select class="tl-select" id="binary-mode"><option value="bst">Urutan sisip (BST)</option><option value="manual">Bangun manual</option><option value="complete">Complete tree</option></select>
          </label>
          <label class="tl-field" id="bst-field" for="bst-input"><span>Urutan nilai (pisahkan spasi)</span><input class="tl-input" id="bst-input" value="H A K C B L J"></label>
          <label class="tl-field tl-hidden" id="manual-field" for="manual-input"><span>Baris: induk: kiri kanan (gunakan - untuk kosong)</span><textarea class="tl-textarea" id="manual-input">A: B C
B: D -
C: - E</textarea></label>
          <label class="tl-field compact tl-hidden" id="complete-field" for="complete-count"><span>Jumlah simpul (1–31)</span><input class="tl-input" id="complete-count" type="number" min="1" max="31" value="12"></label>
        </div>
        <div class="tl-actions">
          <button class="tl-btn tl-btn-primary" id="binary-build" type="button">Bangun</button>
          <select class="tl-select" id="binary-example" aria-label="Pilih preset binary tree"><option value="bst">HAKCBLJ</option><option value="g2">Gambar 2 · traversal</option><option value="complete">Gambar 4 · n = 12</option><option value="extended">Gambar 5 · 6 simpul</option></select>
          <button class="tl-btn" id="binary-use-example" type="button">Contoh</button>
          <button class="tl-btn tl-btn-danger" id="binary-reset" type="button">Reset</button>
        </div>
        <div class="tl-error" id="binary-error" role="alert"></div>
        <div class="tl-svg-wrap"><svg class="tl-svg" id="binary-svg" role="img" aria-label="Visualisasi binary tree"></svg></div>
        <div class="tl-row tl-hidden" id="manual-editor">
          <label class="tl-field compact" for="manual-selected"><span>Simpul induk (pilih di gambar)</span><input class="tl-input" id="manual-selected" readonly></label>
          <label class="tl-field compact" for="manual-side"><span>Posisi anak</span><select class="tl-select" id="manual-side"><option value="left">Kiri</option><option value="right">Kanan</option></select></label>
          <label class="tl-field compact" for="manual-new-node"><span>Label anak baru</span><input class="tl-input" id="manual-new-node" maxlength="3"></label>
          <button class="tl-btn" id="manual-add-child" type="button">Tambah anak</button>
          <button class="tl-btn tl-btn-danger" id="manual-delete-node" type="button">Hapus simpul terpilih</button>
        </div>
        <div class="tl-actions" aria-label="Kontrol animasi sisip BST">
          <button class="tl-btn" id="binary-play" type="button">Play</button><button class="tl-btn" id="binary-pause" type="button">Pause</button>
          <button class="tl-btn" id="binary-prev" type="button">Step Mundur</button><button class="tl-btn" id="binary-next" type="button">Step Maju</button>
          <label class="tl-field compact" for="binary-speed"><span>Kecepatan</span><input class="tl-input" id="binary-speed" type="range" min="250" max="1800" step="50" value="900"></label>
        </div>
        <div class="tl-feedback" id="binary-step" aria-live="polite"></div>
        <div class="tl-stat-grid" id="binary-summary"></div>
        <div class="tl-table-wrap" id="binary-nodes"></div>
        <div class="tl-table-wrap" id="binary-levels"></div>
        <div class="tl-actions">
          <label class="tl-field compact" for="complete-k"><span>Indeks K (complete tree)</span><input class="tl-input" type="number" min="1" id="complete-k" value="5"></label>
          <button class="tl-btn" id="complete-formulas" type="button">Periksa 2K, 2K+1, ⌊K/2⌋</button>
          <button class="tl-btn" id="binary-extend" type="button">Konversi Extended 2-tree</button>
        </div>
        <div class="tl-detail" id="binary-formula" aria-live="polite"></div>
        <div class="tl-table-wrap" id="binary-extended"></div>
        <hr class="divider" style="margin:22px 0">
        <h3>Cek similar / identik bentuk</h3>
        <div class="tl-row">
          <label class="tl-field" for="similar-one"><span>Tree pertama (format binary)</span><textarea class="tl-textarea" id="similar-one">A: B C</textarea></label>
          <label class="tl-field" for="similar-two"><span>Tree kedua</span><textarea class="tl-textarea" id="similar-two">E: F G</textarea></label>
        </div>
        <div class="tl-actions"><button class="tl-btn" id="similar-check" type="button">Bandingkan bentuk</button></div>
        <div class="tl-feedback" id="similar-result" aria-live="polite"></div>
      </div>
    </section>

    <section class="tl-panel" id="panel-traversal" role="tabpanel" aria-labelledby="tab-traversal">
      <div class="tl-card glass">
        <div class="tl-panel-title">Modul C · Penelusuran Tree</div>
        <p class="tl-muted">Gunakan tree binary dari Modul B atau masukkan format manual. Langkah, call stack, dan hasil mengikuti event traversal yang dihitung dari tree.</p>
        <div class="tl-row">
          <label class="tl-field compact" for="traversal-source"><span>Sumber tree</span><select class="tl-select" id="traversal-source"><option value="current">Tree dari Modul B</option><option value="manual">Tree manual</option></select></label>
          <label class="tl-field compact" for="traversal-order"><span>Penelusuran</span><select class="tl-select" id="traversal-order"><option value="preorder">Preorder (NLR)</option><option value="inorder">Inorder (LNR)</option><option value="postorder">Postorder (LRN)</option><option value="all">Ketiganya berdampingan</option><option value="level">Level-order (BFS) · Tambahan</option></select></label>
          <label class="tl-field" id="traversal-manual-field" for="traversal-manual"><span>Tree manual</span><textarea class="tl-textarea" id="traversal-manual">A: B C
B: D -
C: - E</textarea></label>
        </div>
        <div class="tl-actions">
          <button class="tl-btn tl-btn-primary" id="traversal-start" type="button">Mulai Penelusuran</button><button class="tl-btn" id="traversal-play" type="button">Play</button><button class="tl-btn" id="traversal-pause" type="button">Pause</button><button class="tl-btn" id="traversal-prev" type="button">Step Mundur</button><button class="tl-btn" id="traversal-next" type="button">Step Maju</button>
          <label class="tl-field compact" for="traversal-speed"><span>Kecepatan</span><input class="tl-input" id="traversal-speed" type="range" min="250" max="1800" step="50" value="900"></label>
        </div>
        <div class="tl-error" id="traversal-error" role="alert"></div>
        <div class="tl-svg-wrap"><svg class="tl-svg" id="traversal-svg" role="img" aria-label="Animasi traversal binary tree"></svg></div>
        <div class="tl-legend"><span><i style="background:#fbbf24"></i>Sedang dikunjungi</span><span><i style="background:#4ade80"></i>Sudah diproses</span><span><i style="background:var(--text-muted)"></i>Belum diproses</span></div>
        <div class="tl-stat-grid" id="traversal-stats"></div>
        <div class="tl-split">
          <div class="tl-detail"><strong>Call stack</strong><div id="traversal-stack">Belum dimulai.</div></div>
          <div class="tl-detail"><strong>Pseudocode</strong><div class="tl-code" id="traversal-code"></div></div>
        </div>
        <div class="tl-feedback" id="traversal-explanation" aria-live="polite"></div>
        <h3>Ketiga urutan traversal</h3><div class="tl-split" id="traversal-all"></div>
      </div>
    </section>

    <section class="tl-panel" id="panel-reconstruct" role="tabpanel" aria-labelledby="tab-reconstruct">
      <div class="tl-card glass">
        <div class="tl-panel-title">Modul D · Membentuk Tree dari Traversal</div>
        <p class="tl-muted">Dua traversal cukup membentuk tree secara unik bila salah satunya inorder dan semua label simpul unik.</p>
        <div class="tl-row">
          <label class="tl-field compact" for="reconstruct-kind"><span>Kombinasi</span><select class="tl-select" id="reconstruct-kind"><option value="preorder">Preorder + Inorder</option><option value="postorder">Postorder + Inorder</option><option value="preorder-postorder">Preorder + Postorder (tidak unik)</option></select></label>
          <label class="tl-field" for="reconstruct-first"><span id="reconstruct-first-label">Preorder</span><input class="tl-input" id="reconstruct-first" value="ABDGCEHIF"></label>
          <label class="tl-field" for="reconstruct-inorder"><span>Inorder</span><input class="tl-input" id="reconstruct-inorder" value="DGBAHEICF"></label>
          <label class="tl-field compact" for="reconstruct-style"><span>Gaya penjelasan</span><select class="tl-select" id="reconstruct-style"><option value="recursive">Gaya rekursif</option><option value="handout">Gaya diktat</option></select></label>
        </div>
        <div class="tl-actions"><button class="tl-btn tl-btn-primary" id="reconstruct-build" type="button">Bentuk Tree</button><select class="tl-select" id="reconstruct-example" aria-label="Pilih contoh rekonstruksi"><option value="pre">Contoh preorder + inorder diktat</option><option value="post">Contoh postorder + inorder diktat</option><option value="exercise">Contoh latihan 2</option></select><button class="tl-btn" id="reconstruct-use-example" type="button">Contoh</button><button class="tl-btn tl-btn-danger" id="reconstruct-reset" type="button">Reset</button><button class="tl-btn" id="reconstruct-play" type="button">Play</button><button class="tl-btn" id="reconstruct-pause" type="button">Pause</button><button class="tl-btn" id="reconstruct-prev" type="button">Step Mundur</button><button class="tl-btn" id="reconstruct-next" type="button">Step Maju</button><button class="tl-btn" id="reconstruct-to-traversal" type="button">Gunakan di Modul C</button></div>
        <div class="tl-error" id="reconstruct-error" role="alert"></div>
        <div class="tl-svg-wrap"><svg class="tl-svg" id="reconstruct-svg" role="img" aria-label="Tree hasil rekonstruksi"></svg></div>
        <div class="tl-feedback" id="reconstruct-progress" aria-live="polite"></div>
        <ol class="tl-timeline" id="reconstruct-events"></ol>
        <div class="tl-stat-grid" id="reconstruct-verification"></div>
      </div>
    </section>

    <section class="tl-panel" id="panel-practice" role="tabpanel" aria-labelledby="tab-practice">
      <div class="tl-card glass">
        <div class="tl-panel-title">Modul E · Latihan</div>
        <p class="tl-muted">Kerjakan dengan mengetik hasil traversal. Mesin memeriksa tiap bagian dan memberi petunjuk posisi kesalahan pertama.</p>
        <div class="tl-row">
          <label class="tl-field" for="practice-question"><span>Soal</span><select class="tl-select" id="practice-question"><option value="one">Latihan 1 · Urutan sisip BST</option><option value="two">Latihan 2 · Preorder + Inorder</option><option value="random-insert">Soal acak · Urutan sisip</option><option value="random-reconstruct">Soal acak · Rekonstruksi</option></select></label>
          <label class="tl-field compact" for="practice-size"><span>Ukuran soal acak</span><input class="tl-input" id="practice-size" type="number" min="3" max="12" value="7"></label>
          <label class="tl-field compact" for="practice-seed"><span>Seed</span><input class="tl-input" id="practice-seed" type="number" value="2026"></label>
        </div>
        <div class="tl-actions"><button class="tl-btn" id="practice-generate" type="button">Buat / Acak Soal</button></div>
        <div class="tl-detail" id="practice-prompt" aria-live="polite"></div>
        <div id="practice-answer-fields">
          <div class="tl-row" id="practice-all-answers">
            <label class="tl-field" for="answer-pre"><span>Preorder</span><input class="tl-input" id="answer-pre"></label>
            <label class="tl-field" for="answer-in"><span>Inorder</span><input class="tl-input" id="answer-in"></label>
            <label class="tl-field" for="answer-post"><span>Postorder</span><input class="tl-input" id="answer-post"></label>
          </div>
          <div class="tl-row tl-hidden" id="practice-post-answer"><label class="tl-field" for="answer-post-only"><span id="practice-single-answer-label">Postorder</span><input class="tl-input" id="answer-post-only"></label></div>
        </div>
        <div class="tl-actions"><button class="tl-btn tl-btn-primary" id="practice-check" type="button">Periksa</button><button class="tl-btn" id="practice-reveal" type="button">Tampilkan pembahasan</button><button class="tl-btn" id="practice-copy" type="button">Salin jawaban</button></div>
        <div class="tl-feedback" id="practice-feedback" aria-live="polite"></div>
        <div class="tl-svg-wrap"><svg class="tl-svg" id="practice-svg" role="img" aria-label="Tree untuk latihan"></svg></div>
        <div class="tl-stat-grid" id="practice-solutions"></div>
      </div>
    </section>
  </main>
</div>
"#);

    body.push_str("\n<script>\n");
    body.push_str(include_str!("../tree_learning.js"));
    body.push_str("\n</script>\n<script>\n");
    body.push_str(include_str!("../tree_learning_page.js"));
    body.push_str("\n</script>\n");
    Html(layout("Tree & Penelusuran Tree", "tree_data", "/Learning/", &body))
}

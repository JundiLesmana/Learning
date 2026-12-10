use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let body = r#"
<style>
  .hero {
    min-height: auto;
    display: flex;
    flex-direction: column;
    justify-content: flex-start;
    padding: 16px 24px 0 24px;
    max-width: 980px;
    margin: 0 auto;
  }

  .hero-label {
    margin-bottom: 24px;
  }

  .hero-title {
    margin-bottom: 20px;
  }

  .hero-title span {
    color: var(--accent);
  }

  .hero-desc {
    font-size: 1.05rem;
    max-width: 540px;
    line-height: 1.75;
    margin-bottom: 24px;
  }

  .topic-search {
    display: flex;
    gap: 8px;
    max-width: 640px;
    margin: 0 0 24px;
  }

  .search-field {
    position: relative;
    flex: 1;
    min-width: 0;
    border: 1px solid var(--glass-border);
    border-radius: var(--radius-md);
    background: var(--glass-bg);
    backdrop-filter: var(--glass-blur);
    -webkit-backdrop-filter: var(--glass-blur);
  }

  .search-field:focus-within {
    border-color: var(--accent-border);
  }

  .search-field > svg {
    position: absolute;
    left: 14px;
    top: 50%;
    width: 16px;
    height: 16px;
    transform: translateY(-50%);
    color: var(--text-muted);
    pointer-events: none;
  }

  .topic-search input {
    width: 100%;
    min-height: 44px;
    padding: 10px 56px 10px 40px;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: 14px;
    outline: none;
  }

  .topic-search input::placeholder {
    color: var(--text-muted);
  }

  .search-submit:focus-visible,
  .search-clear:focus-visible,
  .learn-card:focus-visible,
  .empty-reset:focus-visible {
    outline: 3px solid var(--accent-border);
    outline-offset: 3px;
  }

  .search-submit,
  .search-clear {
    min-height: 44px;
    font-family: inherit;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .search-submit {
    position: absolute;
    right: 0;
    top: 0;
    width: 44px;
    height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    border: 0;
    border-left: 1px solid var(--glass-border);
    border-radius: 0 var(--radius-md) var(--radius-md) 0;
    background: var(--accent-soft);
    color: var(--accent);
  }

  .search-submit:hover {
    background: var(--accent);
    color: #fff;
  }

  .search-submit svg {
    width: 18px;
    height: 18px;
  }

  .search-clear {
    display: none;
    padding: 10px 14px;
    border: 1px solid var(--glass-border);
    border-radius: var(--radius-md);
    background: var(--glass-bg);
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .search-clear.is-visible {
    display: inline-block;
  }

  .hero-actions {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
  }

  .btn-primary {
    padding: 11px 24px;
    border-radius: var(--radius-md);
    background: var(--accent);
    color: #fff;
    font-size: 13.5px;
    font-weight: 600;
    text-decoration: none;
    border: none;
    cursor: pointer;
    transition: opacity var(--transition), transform var(--transition);
    display: inline-block;
    font-family: inherit;
  }

  .btn-primary:hover {
    opacity: 0.88;
    transform: translateY(-1px);
  }

  .btn-secondary {
    padding: 11px 24px;
    border-radius: var(--radius-md);
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
    color: var(--text-primary);
    font-size: 13.5px;
    font-weight: 600;
    text-decoration: none;
    cursor: pointer;
    transition: background var(--transition), transform var(--transition);
    display: inline-block;
    font-family: inherit;
    backdrop-filter: var(--glass-blur);
    -webkit-backdrop-filter: var(--glass-blur);
  }

  .btn-secondary:hover {
    background: var(--glass-hover);
    transform: translateY(-1px);
  }

  .stats-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 16px;
    margin-top: 72px;
    padding: 0 24px;
    max-width: 980px;
    margin-left: auto;
    margin-right: auto;
  }

  .stat-card {
    padding: 28px 24px;
    text-align: center;
  }

  .stat-num {
    font-size: 2.2rem;
    font-weight: 700;
    color: var(--text-primary);
    letter-spacing: -0.03em;
    margin-bottom: 4px;
  }

  .stat-num span {
    color: var(--accent);
  }

  .stat-label {
    font-size: 12.5px;
    color: var(--text-muted);
    font-weight: 500;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .section-title-row {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    margin-bottom: 28px;
  }

  .cards-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 16px;
  }

  .learn-card {
    padding: 28px 24px;
    text-decoration: none;
    display: block;
    transition: transform var(--transition), background var(--transition);
  }

  .learn-card:hover {
    transform: translateY(-3px);
    background: var(--glass-hover);
  }

  .learn-card-tag {
    font-size: 11px;
    font-weight: 600;
    color: var(--accent);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    margin-bottom: 10px;
  }

  .learn-card h3 {
    font-size: 1rem;
    margin-bottom: 8px;
  }

  .learn-card p {
    font-size: 13.5px;
    line-height: 1.65;
  }

  .learn-card-footer {
    margin-top: 20px;
    padding-top: 16px;
    border-top: 1px solid var(--glass-border);
    font-size: 12px;
    color: var(--text-muted);
    font-weight: 500;
  }

  .search-status {
    min-height: 20px;
    margin: -12px 0 16px;
    font-size: 12.5px;
    color: var(--text-muted);
  }

  .search-status strong {
    color: var(--text-primary);
  }

  .empty-search {
    grid-column: 1 / -1;
    padding: 36px 24px;
    text-align: center;
  }

  .empty-search h3 {
    margin-bottom: 6px;
  }

  .empty-search p {
    margin: 0 auto 18px;
    max-width: 480px;
  }

  .empty-reset {
    display: inline-block;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  @media (max-width: 600px) {
    .stats-row { grid-template-columns: 1fr; }
    .hero { padding-inline: 18px; }
    .topic-search {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
      width: 100%;
    }
    .search-clear {
      justify-self: start;
      width: 100%;
    }
    .cards-grid { grid-template-columns: 1fr; }
    .section-title-row {
      align-items: center;
      gap: 12px;
    }
    .section-title-row h2 {
      font-size: 1.25rem;
    }
  }
</style>

<section class="hero">
  <h1 class="hero-title">Dokumentasi Proses<br><span>Pembelajaran</span> Saya</h1>
  <p class="hero-desc">
    Ruang dokumentasi perjalanan belajar — algoritma, struktur data, dan konsep
    pemrograman yang saya pelajari, lengkap dengan simulasi interaktif.
  </p>
  <form class="topic-search" id="topicSearch" role="search" aria-label="Cari topik pembelajaran">
    <div class="search-field">
      <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
        <circle cx="11" cy="11" r="7"></circle>
        <path d="m20 20-4-4"></path>
      </svg>
      <label for="topicQuery" class="sr-only">Cari topik pembelajaran</label>
      <input id="topicQuery" name="q" type="search" autocomplete="off" placeholder="Cari topik, mis. pohon atau sorting">
      <button class="search-submit" type="submit" aria-label="Cari topik pembelajaran">
        <svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
          <circle cx="11" cy="11" r="7"></circle>
          <path d="m20 20-4-4"></path>
        </svg>
      </button>
    </div>
    <button class="search-clear" id="searchClear" type="button">Reset</button>
  </form>
  <div class="hero-actions">
    <a href="/Learning/mylearn/" class="btn-primary">Lihat Pembelajaran</a>
  </div>
</section>

<section>
  <div class="container">
    <div class="section-title-row">
      <div>
        <h2 id="topicSectionTitle" style="margin-top:12px;">Topik Pembelajaran</h2>
      </div>
      <a href="/Learning/mylearn/" class="btn-secondary" style="font-size:12.5px;padding:8px 18px;">Lihat Semua</a>
    </div>
    <p class="search-status" id="searchStatus" aria-live="polite"></p>
    <div class="cards-grid" id="topicCards">
      <a href="/Learning/Insert-Sorting/" class="learn-card glass">
        <div class="learn-card-tag">Algoritma / Sorting</div>
        <h3>Insertion Sort</h3>
        <p>Visualisasi animasi proses pengurutan data dengan prinsip insertion sort, dilengkapi simulasi input kustom.</p>
        <div class="learn-card-footer">Interaktif &mdash; Input bebas</div>
      </a>
      <a href="/Learning/Bubble-Sorting/" class="learn-card glass">
        <div class="learn-card-tag">Algoritma / Sorting</div>
        <h3>Bubble Sort</h3>
        <p>Visualisasi animasi proses pengurutan data dengan prinsip bubble sort, dilengkapi simulasi input kustom.</p>
        <div class="learn-card-footer">Interaktif &mdash; Input bebas</div>
      </a>
      <a href="/Learning/Merge-Sorting/" class="learn-card glass">
        <div class="learn-card-tag">Algoritma / Sorting</div>
        <h3>Merge Sort</h3>
        <p>Divide &amp; conquer stabil dengan pembagian di mid dan penggabungan dua pointer. Pohon rekursi, call stack, analisis perbandingan, bukti stabilitas.</p>
        <div class="learn-card-footer">Interaktif &mdash; Input bebas</div>
      </a>
    </div>
  </div>
</section>

<script>
  (function () {
    var catalog = [
      { url: "/Learning/Insert-Sorting/", name: "Insertion Sort", category: "Algoritma / Sorting", description: "Algoritma pengurutan yang membangun array terurut satu elemen per iterasi dengan cara menyisipkan elemen pada posisi yang tepat.", footer: "Interaktif — Input bebas" },
      { url: "/Learning/Bubble-Sorting/", name: "Bubble Sort", category: "Algoritma / Sorting", description: "Algoritma pengurutan yang membandingkan dan menukar elemen yang berdekatan secara berulang hingga seluruh array terurut.", footer: "Interaktif — Input bebas" },
      { url: "/Learning/Selection-Sorting/", name: "Selection Sort", category: "Algoritma / Sorting", description: "Pengurutan dengan memilih elemen ekstrem tiap putaran lalu menukarnya ke posisi final. Lengkap dengan animasi langkah, pointer, dan analisis stabilitas.", footer: "Interaktif — Animasi langkah" },
      { url: "/Learning/Quick-Sorting/", name: "Quick Sort", category: "Algoritma / Sorting", description: "Divide and conquer dengan partisi Lomuto dan Hoare serta pilihan pivot. Visualisasi pohon rekursi, call stack, dan analisis kasus.", footer: "Interaktif — Pivot bebas" },
      { url: "/Learning/Merge-Sorting/", name: "Merge Sort", category: "Algoritma / Sorting", description: "Divide and conquer stabil dengan pembagian di mid dan penggabungan dua pointer. Pohon rekursi, call stack, analisis perbandingan, dan bukti stabilitas.", footer: "Interaktif — Input bebas" },
      { url: "/Learning/Shell-Sorting/", name: "Shell Sort", category: "Algoritma / Sorting", description: "Perbaikan Insertion Sort dengan insertion sort berjarak gap. Simulasi langkah, urutan gap, dan analisis pergeseran.", footer: "Interaktif — Gap tersedia" },
      { url: "/Learning/Benchmark/", name: "Benchmark Sorting", category: "Algoritma / Sorting", description: "Balapan Bubble, Selection, Quick, Insertion, dan Merge pada array yang sama, tabel perbandingan, dan grafik pertumbuhan operasi.", footer: "Grafik — Perbandingan" },
      { url: "/Learning/Pointer/", name: "Pointer Simulation", category: "Pointer & Memori", description: "Simulasi visualisasi pointer dan alamat memori, lengkap dengan string character counter.", footer: "Interaktif — Memori" },
      { url: "/Learning/Distribusi-Normal/", name: "Distribusi Normal", category: "Statistika & Probabilitas", description: "Statistika dan probabilitas dengan simulasi distribusi normal pada data IoT.", footer: "Grafik — Data IoT" },
      { url: "/Learning/Pohon/", name: "Pohon (Tree)", category: "Graf Terapan", description: "Pohon, hutan, spanning tree, algoritma Prim dan Kruskal, serta pohon berakar dengan visualisasi interaktif.", footer: "Interaktif — 3 modul" },
      { url: "/Learning/Tree-Struktur-Data/", name: "Tree & Penelusuran Tree", category: "Graf Terapan", description: "Pelajari tree sebagai struktur hierarkis, BST, traversal, rekonstruksi dari urutan kunjungan, dan latihan interaktif.", footer: "Interaktif — 5 modul" },
      { url: "/Learning/Jaringan-Komputer/", name: "Jaringan Komputer", category: "Jaringan Komputer", description: "Susun topologi, pantau kinerja, terapkan defense in depth, dan troubleshooting jaringan lewat diorama 3D interaktif.", footer: "Interaktif — 3D" },
      { url: "/Learning/Nilai-Eigen/", name: "Nilai & Vektor Eigen", category: "Aljabar Linear", description: "Mencari nilai eigen dan vektor eigen dari matriks dengan kalkulator langkah demi langkah, ruang eigen, dan visualisasi geometri 2D.", footer: "Kalkulator — Geometri 2D" }
    ];

    var featuredMarkup = document.getElementById("topicCards").innerHTML;
    var form = document.getElementById("topicSearch");
    var input = document.getElementById("topicQuery");
    var clearButton = document.getElementById("searchClear");
    var cards = document.getElementById("topicCards");
    var status = document.getElementById("searchStatus");
    var title = document.getElementById("topicSectionTitle");

    function normalize(value) {
      return String(value || "")
        .normalize("NFD")
        .replace(/[\u0300-\u036f]/g, "")
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, " ")
        .trim();
    }

    function termsFor(value) {
      var normalized = normalize(value);
      return normalized ? normalized.split(/\s+/).filter(Boolean) : [];
    }

    function searchableText(topic) {
      return normalize([topic.name, topic.category, topic.description, topic.url].join(" "));
    }

    function makeCard(topic) {
      var card = document.createElement("a");
      card.className = "learn-card glass";
      card.href = topic.url;

      var tag = document.createElement("div");
      tag.className = "learn-card-tag";
      tag.textContent = topic.category;
      var heading = document.createElement("h3");
      heading.textContent = topic.name;
      var description = document.createElement("p");
      description.textContent = topic.description;
      var footer = document.createElement("div");
      footer.className = "learn-card-footer";
      footer.textContent = topic.footer;

      card.appendChild(tag);
      card.appendChild(heading);
      card.appendChild(description);
      card.appendChild(footer);
      return card;
    }

    function updateUrl(query) {
      var url = new URL(window.location.href);
      if (query) url.searchParams.set("q", query);
      else url.searchParams.delete("q");
      window.history.replaceState({}, "", url.pathname + url.search + url.hash);
    }

    function resetSearch(focusInput) {
      input.value = "";
      cards.innerHTML = featuredMarkup;
      title.textContent = "Topik Pembelajaran";
      status.textContent = "";
      clearButton.classList.remove("is-visible");
      clearButton.setAttribute("aria-hidden", "true");
      updateUrl("");
      if (focusInput !== false) input.focus();
    }

    function runSearch(rawQuery) {
      var query = String(rawQuery || "").trim();
      input.value = query;

      if (!query) {
        resetSearch();
        return;
      }

      var terms = termsFor(query);
      var matches = terms.length ? catalog.filter(function (topic) {
        var haystack = searchableText(topic);
        return terms.every(function (term) { return haystack.indexOf(term) !== -1; });
      }) : [];

      cards.innerHTML = "";
      title.textContent = "Hasil Pencarian";
      clearButton.classList.add("is-visible");
      clearButton.setAttribute("aria-hidden", "false");

      if (matches.length) {
        status.innerHTML = "<strong>" + matches.length + "</strong> topik ditemukan untuk <strong>" + escapeHtml(query) + "</strong>";
        matches.forEach(function (topic) { cards.appendChild(makeCard(topic)); });
      } else {
        status.innerHTML = "Tidak ada topik untuk <strong>" + escapeHtml(query) + "</strong>";
        var empty = document.createElement("div");
        empty.className = "empty-search glass";
        var heading = document.createElement("h3");
        heading.textContent = "Topik tidak ditemukan";
        var description = document.createElement("p");
        description.textContent = "Coba kata yang lebih pendek atau berbeda, misalnya tree, sorting, jaringan, atau eigen.";
        var reset = document.createElement("button");
        reset.type = "button";
        reset.className = "btn-secondary empty-reset";
        reset.textContent = "Tampilkan topik unggulan";
        reset.addEventListener("click", resetSearch);
        empty.appendChild(heading);
        empty.appendChild(description);
        empty.appendChild(reset);
        cards.appendChild(empty);
      }

      updateUrl(query);
    }

    function escapeHtml(value) {
      var span = document.createElement("span");
      span.textContent = value;
      return span.innerHTML;
    }

    form.addEventListener("submit", function (event) {
      event.preventDefault();
      runSearch(input.value);
    });

    clearButton.addEventListener("click", resetSearch);

    window.addEventListener("popstate", function () {
      var params = new URLSearchParams(window.location.search);
      var query = params.get("q") || "";
      if (query) runSearch(query);
      else resetSearch(false);
    });

    clearButton.setAttribute("aria-hidden", "true");
    var initialQuery = new URLSearchParams(window.location.search).get("q");
    if (initialQuery) runSearch(initialQuery);
  })();
</script>
"#;
    Html(layout("home", "home", "/Learning/", body))
}

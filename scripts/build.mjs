/* Sembery static site generator (single source for all 18 pages).
   Run: node scripts/build.mjs
   Page <main> content, titles and meta descriptions live below;
   shared chrome (head/header/footer) is the Crisp Botanical Lab
   system from assets/tokens.css + assets/site.css. Visitor numbers
   still come only from assets/config.js via assets/site.js. */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");

const HEADER = `
<header class="top">
  <div class="wrap top-in">
    <a class="brand" href="index.html" aria-label="Sembery home">
      <svg class="brand-mark" viewBox="0 0 28 28" fill="none" aria-hidden="true">
        <path d="M7 21C11 16 15 12 21 7" stroke="#F4F7F5" stroke-width="1.75" stroke-linecap="round"/>
        <circle cx="8" cy="20" r="3.5" fill="#0D121C" stroke="#F4F7F5" stroke-width="1.75"/>
        <circle cx="14" cy="14" r="3.5" fill="#0D121C" stroke="#F4F7F5" stroke-width="1.75"/>
        <circle cx="20" cy="8" r="4.2" fill="#B8FF3B" stroke="#F4F7F5" stroke-width="1.75"/>
      </svg>
      <span>Sembery</span><span class="brand-tag">PLS-SEM</span>
    </a>
    <button class="menu-btn" id="menu-btn" type="button" aria-expanded="false" aria-controls="main-nav">
      <span data-id="Menu">Menu</span>
    </button>
    <nav class="main-nav" id="main-nav" aria-label="Main">
      <a data-nav="layanan.html" href="layanan.html"><span data-id="Layanan">Services</span></a>
      <a data-nav="cara-kerja.html" href="cara-kerja.html"><span data-id="Cara kerja">How it works</span></a>
      <a data-nav="tentang.html" href="tentang.html"><span data-id="Tentang">About</span></a>
      <a data-nav="faq.html" href="faq.html"><span data-id="FAQ">FAQ</span></a>
      <a data-nav="komunitas.html" href="komunitas.html"><span data-id="Komunitas">Community</span></a>
    </nav>
    <div class="top-utils">
      <span class="chip" data-capacity role="status">Slots: check at ordering</span>
      <span class="lang-toggle" role="group" aria-label="Language / Bahasa">
        <button type="button" data-lang-btn="en" aria-pressed="true">EN</button>
        <button type="button" data-lang-btn="id" aria-pressed="false">ID</button>
      </span>
      <a class="btn btn-primary btn-sm" href="pesan.html"><span data-id="Pesan">Order</span></a>
    </div>
  </div>
</header>
`;

function header(current) {
  return HEADER.replace('data-nav="' + current + '"', 'data-nav="' + current + '" aria-current="page"');
}

const FOOTER = `\n<footer class="footer">
  <div class="wrap">
    <div class="footer-grid">
      <div>
        <a class="brand" href="index.html" style="margin-bottom:12px">
          <svg class="brand-mark" viewBox="0 0 28 28" fill="none" aria-hidden="true">
            <path d="M7 21C11 16 15 12 21 7" stroke="#F4F7F5" stroke-width="1.75" stroke-linecap="round"/>
            <circle cx="8" cy="20" r="3.5" fill="#0D121C" stroke="#F4F7F5" stroke-width="1.75"/>
            <circle cx="14" cy="14" r="3.5" fill="#0D121C" stroke="#F4F7F5" stroke-width="1.75"/>
            <circle cx="20" cy="8" r="4.2" fill="#B8FF3B" stroke="#F4F7F5" stroke-width="1.75"/>
          </svg>
          <span>Sembery</span><span class="brand-tag">PLS-SEM</span>
        </a>
        <p><span data-id="Pengolahan SmartPLS (PLS-SEM) untuk mahasiswa: data kamu, hasil yang direview, dilaporkan apa adanya.">SmartPLS (PLS-SEM) processing for students: your data, reviewed results, reported exactly as they are.</span></p>
        <p><em><span data-id="Sembari kamu fokus nulis, datanya kami olah.">While you focus on writing, we process your data.</span></em></p>
      </div>
      <div>
        <h2><span data-id="Jelajahi">Explore</span></h2>
        <ul>
          <li><a href="layanan.html"><span data-id="Layanan">Services</span></a></li>
          <li><a href="cara-kerja.html"><span data-id="Cara kerja">How it works</span></a></li>
          <li><a href="tentang.html"><span data-id="Tentang">About</span></a></li>
          <li><a href="faq.html"><span data-id="FAQ">FAQ</span></a></li>
          <li><a href="komunitas.html"><span data-id="Komunitas">Community</span></a></li>
          <li><a href="resources.html"><span data-id="Template data">Data template</span></a></li>
          <li><a href="status.html"><span data-id="Cek status pesanan">Check order status</span></a></li>
        </ul>
      </div>
      <div>
        <h2><span data-id="Legal">Legal</span></h2>
        <ul>
          <li><a href="syarat.html"><span data-id="Syarat dan ketentuan">Terms and conditions</span></a></li>
          <li><a href="privasi.html"><span data-id="Kebijakan privasi">Privacy policy</span></a></li>
          <li><a href="kebijakan.html"><span data-id="Keterlambatan dan refund">Lateness and refunds</span></a></li>
        </ul>
      </div>
      <div>
        <h2><span data-id="Kontak">Contact</span></h2>
        <ul>
          <li><a data-cfg-link="email" data-cfg="email" href="#">halo@sembery.id</a></li>
          <li><a href="kontak.html"><span data-id="WhatsApp: ">WhatsApp: </span><span data-cfg="whatsapp">Opens at public launch</span></a></li>
          <li><a href="komunitas.html">Discord</a></li>
          <li><a href="kontak.html"><span data-id="Semua kontak">All contact options</span></a></li>
        </ul>
      </div>
    </div>
    <div class="footer-bottom">
      <span><span data-id="Hak cipta">Copyright</span> <span data-cfg="year">2026</span> Sembery. <span data-id="Angka yang ditampilkan adalah contoh pratinjau sampai harga final dikonfirmasi.">Figures shown are preview examples until final pricing is confirmed.</span></span>
      <span class="lang-toggle" role="group" aria-label="Language / Bahasa">
        <button type="button" id="lang-en" aria-pressed="true">EN</button>
        <button type="button" id="lang-id" aria-pressed="false">ID</button>
      </span>
    </div>
  </div>
</footer>\n`;

const PAGES = [
  {
    file: "index.html",
    titleEn: "Sembery &mdash; SmartPLS results, reviewed and honest",
    titleId: "Sembery &mdash; Hasil SmartPLS, diperiksa dan jujur",
    titleText: "Sembery &mdash; SmartPLS results, reviewed and honest",
    desc: "SmartPLS (PLS-SEM) data processing for students: reviewer-checked results, reported exactly as they are.",
    main: `
<section class="wrap hero">
    <div>
      <h1><span data-id="Data skripsimu, dimodelkan dengan SmartPLS 4 dan">Your thesis data, modeled with SmartPLS 4 and</span> <span class="serif-accent" data-id="siap dipertahankan dengan jernih.">defended with clarity.</span></h1>
      <p class="lede"><span data-id="Kirim dataset dan model strukturalmu. Terima output SmartPLS 4 lengkap, uji diagnostik, dan panduan tertulis agar kamu siap mempertahankan setiap angka saat sidang.">Send your dataset and structural model. Receive complete SmartPLS 4 output, diagnostic checks, and a plain-language walkthrough written so you can defend every number in your defense.</span></p>
      <div class="hero-actions">
        <a class="btn btn-primary" href="pesan.html"><span data-id="Mulai pesan">Start your order</span> <i data-lucide="arrow-right" class="ic" aria-hidden="true"></i></a>
        <a href="#how"><span data-id="Lihat cara kerja">See how it works</span></a>
      </div>
      <ul class="trust-row">
        <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Hasil dilaporkan apa adanya &mdash; tidak pernah diubah untuk mengubah hasil.">Results reported exactly as they are &mdash; never altered to change an outcome.</span></li>
        <li><i data-lucide="shield-check" class="ic" aria-hidden="true"></i><span data-id="Data kamu tetap privat dan hanya dipakai untuk pesananmu.">Your data stays private and is only used for your order.</span></li>
        <li><i data-lucide="clock" class="ic" aria-hidden="true"></i><span data-id="Estimasi standar sekitar {days} hari dari pembayaran terkonfirmasi dan form lengkap (contoh).">About <span data-cfg-days>5</span>-day standard turnaround from confirmed payment and a complete form (example).</span></li>
      </ul>
    </div>

    <div class="sem-plate" role="region" aria-label="Illustrative PLS-SEM path model preview">
      <div class="sem-head">
        <span class="sem-badge"><i data-lucide="git-branch" class="ic" aria-hidden="true"></i> PLS-SEM PATH MODEL</span>
        <span>ILLUSTRATIVE &middot; EXAMPLE</span>
      </div>
      <div class="sem-canvas">
        <div class="sem-col">
          <div class="sem-node">
            <div class="sem-node-top">
              <span class="sem-node-title" data-id="Kualitas">Quality</span>
              <span class="sem-node-stat">AVE .64</span>
            </div>
            <div class="sem-leaves">
              <span class="sem-leaf">KL1</span>
              <span class="sem-leaf">KL2</span>
              <span class="sem-leaf">KL3</span>
            </div>
          </div>
          <div class="sem-node">
            <div class="sem-node-top">
              <span class="sem-node-title" data-id="Harga">Price</span>
              <span class="sem-node-stat">AVE .59</span>
            </div>
            <div class="sem-leaves">
              <span class="sem-leaf">KH1</span>
              <span class="sem-leaf">KH2</span>
              <span class="sem-leaf">KH3</span>
            </div>
          </div>
        </div>
        <div class="sem-paths" aria-hidden="true">
          <span class="sem-path-pill sig">&beta;=.44 &middot; p&lt;.001 &rarr;</span>
          <span class="sem-path-pill ns">&beta;=.09 &middot; p=.38 ns &rarr;</span>
        </div>
        <div class="sem-col">
          <div class="sem-node outcome">
            <div class="sem-node-top">
              <span class="sem-node-title" data-id="Loyalitas">Loyalty</span>
              <span class="sem-node-stat">R&sup2; = .51</span>
            </div>
            <div class="sem-leaves">
              <span class="sem-leaf">LO1</span>
              <span class="sem-leaf">LO2</span>
            </div>
          </div>
        </div>
      </div>
      <div class="sem-foot">
        <span><i data-lucide="shield-check" class="ic" aria-hidden="true"></i> <span data-id="HASIL TERVERIFIKASI">REVIEWED OUTPUT</span></span>
        <span data-id="SEMUA JALUR DILAPORKAN LENGKAP">UNSUPPORTED PATHS REPORTED HONESTLY</span>
      </div>
          <div class="telemetry-strip">
        <div class="telemetry-metrics"><span><span data-id="Contoh ilustrasi">ILLUSTRATIVE EXAMPLE</span></span><span>&beta; = .44</span><span>t = 5.31</span><span>p &lt; .001</span><span>f&sup2; = .241</span></div>
        <p class="telemetry-note"><strong><span data-id="H1: Kualitas yang Dirasakan &rarr; Loyalitas">H1: Perceived Quality &rarr; Loyalty</span></strong> <span data-id="Jalur ini melampaui nilai kritis t 1,96 dengan effect size sedang (f&sup2; = .241), dilaporkan bersama loadings dan R&sup2; Loyalty = .512 &mdash; contoh ilustrasi, bukan hasil mahasiswa asli.">This path exceeds the 1.96 critical t-value with a medium effect size (f&sup2; = .241), reported alongside outer loadings and Loyalty R&sup2; = .512 &mdash; an illustrative example, not a real student result.</span></p>
      </div>
    </div>
  </section>

  <section class="band-subtle section-tight">
    <div class="wrap split">
      <div>
        <h2><span data-id="Mengolah SmartPLS di tengah deadline itu berat.">Running SmartPLS on a deadline is a lot.</span></h2>
        <p><span data-id="Kebanyakan mahasiswa sudah melewati bagian tersulit &mdash; mengumpulkan responden dan menyusun model. Yang kurang adalah waktu, lisensi software, dan kepastian soal output apa yang diharapkan pembimbing. Meminta bantuan analisis bukan hal memalukan, dan tidak boleh terasa seperti berjudi.">Most students have already done the hard part &mdash; collecting responses and building a model. What is missing is time, a software licence, and confidence about which output their supervisor expects. Asking for analysis help should not feel embarrassing, and it should never feel like a gamble.</span></p>
      </div>
      <div>
        <ul class="pain-list">
          <li><i data-lucide="x" class="ic" aria-hidden="true"></i><span><strong><span data-id="Model membingungkan.">Model confusion.</span></strong> <span data-id="Konstruk, indikator, dan jalur mudah tertukar saat pertama kali belajar PLS-SEM.">Constructs, indicators, and paths are easy to mix up when you are learning PLS-SEM for the first time.</span></span></li>
          <li><i data-lucide="x" class="ic" aria-hidden="true"></i><span><strong><span data-id="Biaya dan kurva belajar tool.">Tool cost and learning curve.</span></strong> <span data-id="SmartPLS powerful, tapi tidak gratis &mdash; dan mempelajarinya di bawah tekanan deadline adalah proyek tersendiri.">SmartPLS is powerful, but not free &mdash; and learning it under deadline pressure is its own project.</span></span></li>
          <li><i data-lucide="x" class="ic" aria-hidden="true"></i><span><strong><span data-id="Deadline revisi.">Revision deadlines.</span></strong> <span data-id="Hasil sering datang setelah slot konsultasi terakhirmu terlewat.">Results often arrive after the last consultation slot you can still book.</span></span></li>
        </ul>
      </div>
    </div>
  </section>

  <section class="wrap section-tight" id="deliverables">
    <h2><span data-id="Yang kamu terima">What you get</span></h2>
    <p class="measure"><span data-id="Daftar deliverable dalam bahasa sehari-hari, diperiksa sebelum dikirim. Item di bawah ini adalah set standar yang kami rencanakan.">Plain-language deliverables, checked before delivery. The items below are the standard set we plan to deliver.</span></p>
    <div class="bento" style="margin-top:22px">
      <div class="card">
        <h3><span data-id="Set output standar">Standard output set</span> <span class="tag"><span data-id="Contoh">Example</span></span></h3>
        <ul class="check-list">
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Tabel reliabilitas dan validitas (loading, AVE, composite reliability).">Reliability and validity tables (loadings, AVE, composite reliability).</span></li>
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Validitas diskriminan (Fornell-Larcker dan HTMT).">Discriminant validity (Fornell-Larcker and HTMT).</span></li>
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Koefisien jalur dengan signifikansi bootstrapping (nilai t dan p-value).">Path coefficients with bootstrapping significance (t-values and p-values).</span></li>
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="R-squared, effect size f-squared, dan predictive relevance bila relevan.">R-squared, effect sizes f-squared, and predictive relevance where applicable.</span></li>
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Analisis mediasi atau moderasi, jika modelmu memintanya.">Mediation or moderation analysis, if your model requests it.</span></li>
          <li><i data-lucide="check" class="ic" aria-hidden="true"></i><span data-id="Interpretasi tertulis opsional tentang arti angka-angka itu bagi hipotesismu.">Optional written interpretation of what the numbers mean for your hypotheses.</span></li>
        </ul>
      </div>
      <div class="wb-stack">
        <div>
          <h3><span data-id="Bentuk hasilnya">How a result looks</span></h3>
          <p><span data-id="Tabel yang ringkas dan terbaca &mdash; bukan dump mentah dari software. Cuplikan ini ilustrasi, bukan hasil mahasiswa asli.">A clean, readable summary table &mdash; not a raw software dump. This excerpt is illustrative, not a real student result.</span></p>
        </div>
        <div class="tblwrap">
          <table>
            <caption><span data-id="Contoh ilustrasi saja">Illustrative example only</span> &mdash; <span data-id="model pengukuran">measurement model</span></caption>
            <thead><tr><th><span data-id="Konstruk">Construct</span></th><th>AVE</th><th>CR</th><th>HTMT &lt; .85</th></tr></thead>
            <tbody>
              <tr><th><span data-id="Kualitas">Quality</span></th><td>.64</td><td>.86</td><td class="sig">.71</td></tr>
              <tr><th><span data-id="Harga">Price</span></th><td>.59</td><td>.82</td><td class="sig">.68</td></tr>
              <tr><th><span data-id="Loyalitas">Loyalty</span></th><td>.58</td><td>.87</td><td class="sig">.74</td></tr>
            </tbody>
          </table>
        </div>
        <div class="tblwrap">
          <table>
            <caption><span data-id="Contoh ilustrasi saja">Illustrative example only</span></caption>
            <thead>
              <tr><th><span data-id="Jalur">Path</span></th><th>&beta;</th><th>t</th><th>p</th></tr>
            </thead>
            <tbody>
              <tr><th><span data-id="Kualitas &rarr; Loyalitas">Quality &rarr; Loyalty</span></th><td class="sig">0.44</td><td>5.31</td><td>&lt; .001</td></tr>
              <tr><th><span data-id="Harga &rarr; Loyalitas">Price &rarr; Loyalty</span></th><td class="ns">0.09</td><td>0.88</td><td>.380</td></tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </section>

  <section class="wrap section-tight" id="how">
    <h2><span data-id="Cara kerja">How it works</span></h2>
    <ul class="steps">
      <li class="step-card lime"><span class="step-num">1</span><h3><span data-id="Pilih paket">Choose a package</span></h3><p><span data-id="Basic atau Advanced, plus interpretasi dan express hanya bila kapasitas memungkinkan. Tidak ada pembayaran saat slot penuh.">Basic or Advanced, plus interpretation and express only when capacity allows. No payment while slots are full.</span></p></li>
      <li class="step-card"><span class="step-num">2</span><h3><span data-id="Kirim data dan model">Send data and model</span></h3><p><span data-id="Dataset yang sudah terkumpul, konstruk, indikator, dan jalur yang ingin diuji &mdash; lewat form pemesanan terpandu.">Your collected dataset, constructs, indicators, and the paths you want tested &mdash; through the guided order form.</span></p></li>
      <li class="step-card"><span class="step-num">3</span><h3><span data-id="Kami olah dan review">We process and review</span></h3><p><span data-id="Pengolahan di SmartPLS, lalu review independen atas output sebelum sampai ke kamu.">Processing in SmartPLS, then an independent review of the output before anything reaches you.</span></p></li>
      <li class="step-card"><span class="step-num">4</span><h3><span data-id="Terima hasil">Receive results</span></h3><p><span data-id="Output hasil olahan &mdash; dan interpretasi tertulis bila kamu memesannya &mdash; dengan jendela revisi sesuai syarat.">The processed output &mdash; and written interpretation if ordered &mdash; with a revision window as defined in the terms.</span></p></li>
    </ul>
    <p style="margin-top:20px"><a href="cara-kerja.html"><span data-id="Baca alur lengkapnya">Read the full journey</span> <i data-lucide="arrow-right" class="ic" aria-hidden="true"></i></a></p>
  </section>

  <section class="wrap section-tight">
    <h2><span data-id="Contoh harga">Example pricing</span> <span class="tag"><span data-id="Contoh, bukan final">Examples, not final</span></span></h2>
    <p class="measure"><span data-id="Angka draf, ditampilkan terbuka sebagai contoh sampai harga final ditetapkan. ">Draft numbers, shown openly as examples until final prices are set. </span></p>
    <div class="pkg-grid" style="margin-top:20px">
      <div class="card">
        <h3>Basic</h3>
        <p class="price"><span data-cfg-price="basic">Rp1.000.000</span> <small><span data-id="contoh">example</span></small></p>
        <p><span data-id="Untuk model standar dengan set output inti.">For a standard model with the core output set.</span></p>
        <p style="margin-bottom:0"><a class="btn btn-secondary btn-sm" href="layanan.html"><span data-id="Bandingkan paket">Compare packages</span></a></p>
      </div>
      <div class="card featured">
        <h3>Advanced</h3>
        <p class="price"><span data-cfg-price="advanced">Rp1.500.000</span> <small><span data-id="contoh">example</span></small></p>
        <p><span data-id="Untuk model yang lebih kompleks &mdash; misalnya mediasi, moderasi, atau multi-group.">For more complex models &mdash; for example mediation, moderation, or multi-group analysis.</span></p>
        <p style="margin-bottom:0"><a class="btn btn-secondary btn-sm" href="layanan.html"><span data-id="Bandingkan paket">Compare packages</span></a></p>
      </div>
    </div>
    <p style="margin-top:16px">
      <span class="chip" data-capacity role="status">Slots: check at ordering</span>
      <span data-id="Add-on: Interpretasi ({addonInterp} contoh) dan Express ({addonExpress}, hanya bila kapasitas memungkinkan).">Add-ons: Interpretation (<span data-cfg-addon="interpretation">Rp500.000</span> example) and Express (<span data-cfg-addon="expressPercent">+25%</span>, only when capacity allows).</span>
    </p>
  </section>

  <section class="wrap section-tight">
    <div class="circuit-box">
      <h2><span data-id="Pelaporan statistik menyeluruh">Complete statistical reporting</span></h2><p><span data-id="Kami melaporkan hasil bootstrapping dan kriteria kelayakan model untuk setiap jalur, baik signifikan maupun tidak. Nilai p yang tidak signifikan adalah temuan riset yang wajar dan tetap dihitung sebagai pengiriman selesai.">We report full bootstrapping and quality criteria for every path&mdash;significant or not. Non-significant p-values are normal empirical findings and count as a completed delivery.</span></p>
    </div>
  </section>

  <!-- SHOW-WHEN-REAL (keep hidden until verified data exists; config flags are false):
       publisher / supervisor-referral strip the publisher name; sample-result teaser;
       testimonials (only with >= 3 real, consented testimonials); free-resources teaser (phase 2). -->

  <section class="wrap section-tight">
    <h2><span data-id="Pertanyaan yang paling sering diajukan">Questions students ask first</span></h2>
    <div class="faq">
      <details><summary><span data-id="Apakah ini joki &mdash; mengerjakan skripsiku?">Is this joki &mdash; doing my thesis for me?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Bukan. Ini layanan pengolahan data: kamu yang mengumpulkan data dan menyusun model, kami yang mengolahnya di SmartPLS dan mereview outputnya. Skripsimu, argumenmu, dan tulisanmu tetap milikmu.">No. This is a data-processing service: you collected the data and built the model, we process it in SmartPLS and review the output. Your thesis, arguments, and writing remain yours.</span></p></div></details>
      <details><summary><span data-id="Apakah hipotesis saya akan didukung?">Will my hypotheses be supported?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Kami tidak bisa menjanjikan itu, dan layanan jujur mana pun tidak bisa. Hasil dilaporkan apa adanya; hasil tidak didukung adalah hasil yang sah dan selesai. Kami tidak pernah mengubah data untuk mengubah hasil.">We cannot promise that, and no honest service can. Results are reported as they are; a not-supported result is a valid, delivered result. We never alter data to change an outcome.</span></p></div></details>
      <details><summary><span data-id="Apakah saya perlu lisensi SmartPLS sendiri?">Do I need my own SmartPLS licence?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Tidak perlu. Software tidak pernah diberikan ke pelanggan; kamu menerima hasil olahan (dan interpretasi bila memesannya).">No. The software never goes to customers; you receive processed results (and an interpretation if you order one).</span></p></div></details>
      <details><summary><span data-id="Apa yang terjadi pada data saya?">What happens to my data?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Data hanya dipakai untuk pesananmu, dilihat hanya oleh yang mengolah dan mereview, dan dihapus sesuai aturan retensi di kebijakan privasi. Dataset tidak pernah lewat Discord.">It is used only for your order, seen only by the people processing and reviewing it, and deleted under the retention rule in the privacy policy. Datasets never go through Discord.</span></p></div></details>
    </div>
    <p style="margin-top:18px"><a href="faq.html"><span data-id="Semua pertanyaan">All questions</span> <i data-lucide="arrow-right" class="ic" aria-hidden="true"></i></a></p>
  </section>

  <section class="wrap section-tight final-cta">
    <h2><span data-id="Siap mengolah datamu?">Ready to process your data?</span></h2>
    <p><span data-id="Mulai dari paket dan pengecekan slot asli. Tidak ada pembayaran saat slot penuh &mdash; kamu masuk waiting list sebagai gantinya.">Start with a package and a real slot check. No payment is taken while slots are full &mdash; you join the waiting list instead.</span></p>
    <div class="hero-actions">
      <a class="btn btn-primary" href="pesan.html"><span data-id="Mulai pesan">Start your order</span></a>
      
    </div>
  </section>
`,
  },
  {
    file: "layanan.html",
    titleEn: "Services and pricing - Sembery",
    titleId: "Layanan dan harga - Sembery",
    titleText: "Services and pricing - Sembery",
    desc: "SmartPLS (PLS-SEM) packages and example pricing, with deliverables and turnaround stated up front.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Layanan dan harga">Services and pricing</span></h1>
<p class="lede"><span data-id="Hasil olahan SmartPLS yang bisa kamu masukkan ke skripsimu - dengan semua harga, deliverable, dan aturan terlihat sebelum membayar.">Processed SmartPLS results you can put in your thesis - with every price, deliverable and rule visible before you pay.</span></p>
<p><span data-id="Tarif di bawah ini adalah simulasi pratinjau; harga final akan dikonfirmasi sebelum pemesanan dibuka.">Draft pricing shown below for preview purposes; final rates will be confirmed before orders open.</span></p>
<h2><span data-id="Paket">Packages</span></h2>
<div class="pkg-grid" style="margin-top:24px">
<div class="card"><h3>Basic</h3><p class="price"><span data-cfg-price="basic">Rp1.000.000</span> <small><span data-id="contoh">example</span></small></p><p><span data-id="Evaluasi outer model (outer loading, AVE, CR, HTMT) dan bootstrapping inner model (5.000 subsampel) beserta file ekspor tabel SmartPLS.">Measurement model (outer loading, AVE, CR, HTMT) and structural path bootstrapping (5,000 subsamples) with raw SmartPLS export tables.</span></p></div>
<div class="card featured"><h3>Advanced</h3><p class="price"><span data-cfg-price="advanced">Rp1.500.000</span> <small><span data-id="contoh">example</span></small></p><p><span data-id="Semua fitur Basic, ditambah uji mediasi/moderasi, effect size (f&sup2;), predictive relevance (Q&sup2;), serta panduan interpretasi tertulis.">Everything in Basic, plus mediation/moderation testing, effect size (f&sup2;), predictive relevance (Q&sup2;), and a written interpretation guide.</span></p></div>
</div>
</section>
<section class="wrap section-tight"><div class="split">
<div><h2><span data-id="Add-on">Add-ons</span></h2>
<div class="choice-stack">
<div class="card"><h3><span data-id="Interpretasi tertulis">Written interpretation</span> <span class="amt">+<span data-cfg-addon="interpretation">Rp500.000</span></span></h3><p><span data-id="Penjelasan bahasa sehari-hari atas tabel dan jalurmu: mana yang signifikan, mana yang tidak, dan cara melaporkannya dengan jujur di bab hasil. Contoh cuplikan akan diterbitkan di sini hanya bila ada yang asli dan dianonimkan.">A plain-language explanation of your tables and paths: what is significant, what is not, and how to report it honestly in your results chapter. An example excerpt will be published here only when a real, anonymised one exists.</span></p></div>
<div class="card"><h3><span data-id="Turnaround express">Express turnaround</span> <span class="amt"><span data-cfg-addon="expressPercent">+25%</span></span></h3><p><span data-id="Waktu tunggu lebih singkat, hanya ditawarkan bila kapasitas memungkinkan dan tidak pernah mengorbankan review yang jujur.">A shorter wait, offered only when capacity allows and never at the cost of honest review.</span></p></div>
</div></div>
<div><h2><span data-id="Waktu pengerjaan">Turnaround</span></h2>
<ul class="check-list">
<li><i data-lucide="clock" class="ic " aria-hidden="true"></i><span><span data-id="Standar: sekitar {days} hari (contoh).">Standard: about <span data-cfg-days>5</span> days (example).</span></span></li>
<li><i data-lucide="calendar" class="ic " aria-hidden="true"></i><span data-id="Hari kerja versus hari kalender akan dinyatakan terbuka di sini sebelum pemesanan dibuka.">Working days versus calendar days will be stated openly here before orders open.</span></li>
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Jam mulai hanya saat pembayaran terkonfirmasi DAN form pesananmu lengkap.">The clock starts only when payment is confirmed AND your order form is complete.</span></li>
</ul>
<div class="circuit-box" style="margin-top:22px"><h3><span data-id="Yang tidak termasuk">What is not included</span></h3>
<ul class="pain-list">
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak mengumpulkan data untukmu.">We do not collect your data for you.</span></li>
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak menulis skripsimu.">We do not write your thesis.</span></li>
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak mengubah data, dan tidak menjamin hipotesis signifikan atau didukung.">We do not alter data, and we do not guarantee significant or supported hypotheses.</span></li>
</ul></div>
</div>
</div></section>
<section class="wrap section-tight">
<h2><span data-id="Coba kalkulator harga">Try the price calculator</span></h2>
<div class="split" data-calculator>
<div class="choice-stack">
<h3><span data-id="Paket">Package</span></h3>
<label class="choice-row"><input type="radio" name="pkg" value="basic" data-pkg="basic" data-pkg-en="Basic" data-pkg-id="Basic" checked><span class="grow"><strong>Basic</strong><br><span data-id="Model standar, set output inti.">Standard model, core output set.</span></span><span class="amt" data-cfg-price="basic">Rp1.000.000</span></label>
<label class="choice-row"><input type="radio" name="pkg" value="advanced" data-pkg="advanced" data-pkg-en="Advanced" data-pkg-id="Advanced"><span class="grow"><strong>Advanced</strong><br><span data-id="Model kompleks, mis. mediasi atau moderasi.">Complex model, e.g. mediation or moderation.</span></span><span class="amt" data-cfg-price="advanced">Rp1.500.000</span></label>
<h3><span data-id="Add-on">Add-ons</span></h3>
<label class="choice-row"><input type="checkbox" data-addon="interpretation"><span class="grow"><strong><span data-id="Interpretasi tertulis">Written interpretation</span></strong></span><span class="amt">+<span data-cfg-addon="interpretation">Rp500.000</span></span></label>
<label class="choice-row"><input type="checkbox" data-addon="express"><span class="grow"><strong><span data-id="Express">Express turnaround</span></strong><br><span data-id="Hanya bila kapasitas memungkinkan.">Only when capacity allows.</span></span><span class="amt"><span data-cfg-addon="expressPercent">+25%</span></span></label>
</div>
<div><div class="summary-box"><span data-total-label><span data-id="Total contoh">Example total</span></span>
<div class="total" data-total>Rp1.000.000</div>
<ul class="summary-lines">
<li><span><span data-id="Paket">Package</span></span><span data-line-package>Rp1.000.000</span></li>
<li><span><span data-id="Interpretasi">Interpretation</span></span><span data-line-interpretation>Rp0</span></li>
<li><span><span data-id="Express">Express</span></span><span data-line-express>+0%</span></li>
</ul></div>
<p><span data-id="Logika yang sama dengan Langkah 1 form pemesanan. Hanya angka contoh draf.">Same logic as Step 1 of the order form. Draft example figures only.</span></p>
<p><a class="btn btn-primary" href="pesan.html"><span data-id="Mulai pesan">Start your order</span></a></p>
</div>
</div>
</section>
<section class="wrap section-tight">
<h2><span data-id="Kapasitas saat ini">Current capacity</span></h2>
<p><span class="chip" data-capacity role="status">Slots: check at ordering</span></p>
<p class="measure"><span data-id="Status yang kami tampilkan, selalu dari data asli setelah live: slot terbuka; slot terakhir hampir penuh; penuh dengan waiting list terbuka, menampilkan estimasi mulai paling awal yang asli; waiting list penuh, menampilkan tanggal buka kembali. Angka di prototipe ini adalah contoh berlabel, bukan kapasitas live.">States we show, always from real data once live: slots open; last slots nearing full; full with the waiting list open, showing the real earliest start estimate; waiting list full, showing the reopening date. The numbers in this prototype are labelled examples, not live capacity.</span></p>
</section>
<section class="wrap section-tight">
<h2><span data-id="Pertanyaan harga">Pricing questions</span></h2>
<div class="faq">
<details><summary><span data-id="Apakah ini harga final?">Are these final prices?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Belum - semua angka adalah contoh draf berlabel sampai harga final ditetapkan terbuka sebelum pemesanan dibuka.">No - every figure is a labelled draft example until final prices are set openly before orders open.</span></p></div></details>
<details><summary><span data-id="Kapan saya membayar?">When do I pay?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Hanya setelah slot direservasi untukmu. Bila slot penuh, kamu masuk waiting list gratis - tidak ada pembayaran di waiting list.">Only after a slot is reserved for you. If slots are full, you join the waiting list free - no payment is taken on the waiting list.</span></p></div></details>
<details><summary><span data-id="Bagaimana bila slot penuh saat saya memesan?">What if slots fill while I order?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Kapasitas diperiksa ulang di langkah terakhir. Bila slot terisi di antaranya, kamu pindah ke waiting list dengan penjelasan jelas dan tanpa biaya.">Capacity is re-checked at the final step. If slots filled in the meantime, you move to the waiting list with a clear explanation and no charge.</span></p></div></details>
</div>
<p style="margin-top:20px"><a class="btn btn-primary" href="pesan.html"><span data-id="Mulai pesan">Start your order</span></a></p>
</section>
`,
  },
  {
    file: "cara-kerja.html",
    titleEn: "How it works - Sembery",
    titleId: "Cara kerja - Sembery",
    titleText: "How it works - Sembery",
    desc: "The full Sembery journey: order, payment, data check, processing, review, delivery and revisions.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Cara kerja">How it works</span></h1>
<p class="lede measure"><span data-id="Dari pemesanan sampai hasil: siapa mengerjakan apa, berapa waktumu, dan di mana batas cakupannya.">From order to results: who does what, what it costs you in time, and where the honest boundaries are.</span></p>
<h2><span data-id="Perjalananmu, langkah demi langkah">Your journey, step by step</span></h2>
<ol class="timeline">
<li class="done"><span class="dot">1</span><div><h3><span data-id="Pesan dan pilih paket">Order and choose a package</span></h3><p><span data-id="Pilih Basic atau Advanced, tambah interpretasi atau express bila ditawarkan, dan cek kapasitas live. Draf tersimpan otomatis di browser saat mengisi form terpandu.">Pick Basic or Advanced, add interpretation or express if offered, and check live capacity. Draft autosaves in your browser while you fill the guided form.</span></p></div></li>
<li class="done"><span class="dot">2</span><div><h3><span data-id="Pembayaran mengkonfirmasi slotmu">Payment confirms your slot</span></h3><p><span data-id="Slot direservasi hanya setelah pembayaran terkonfirmasi. Jam pengerjaan mulai saat pembayaran terkonfirmasi DAN formmu lengkap. Tidak ada pembayaran saat kamu baru di waiting list.">A slot is reserved only after payment is confirmed. The turnaround clock starts when payment is confirmed AND your form is complete. No payment is taken while you are only on the waiting list.</span></p></div></li>
<li class=""><span class="dot">3</span><div><h3><span data-id="Pengecekan data">Data check</span></h3><p><span data-id="Kami memastikan filemu sesuai template, struktur model lengkap, dan tidak ada identifier pribadi yang jelas. Masalah dikembalikan dengan jelas, sebelum pengolahan dimulai.">We verify your file matches the template, your model structure is complete, and there are no obvious personal identifiers. Problems come back to you clearly, before processing starts.</span></p></div></li>
<li class="current"><span class="dot">4</span><div><h3><span data-id="Pengolahan di SmartPLS">Processing in SmartPLS</span></h3><p><span data-id="Dataset dan modelmu diolah - reliabilitas, validitas, koefisien jalur dengan bootstrapping, R-squared dan effect size, plus mediasi atau moderasi bila diminta.">Your dataset and model are processed - reliability, validity, path coefficients with bootstrapping, R-squared and effect sizes, plus mediation or moderation if requested.</span></p></div></li>
<li class=""><span class="dot">5</span><div><h3><span data-id="Review independen">Independent review</span></h3><p><span data-id="Reviewer memeriksa output sebelum dikirim. Hasil dilaporkan apa adanya - kami tidak pernah mengubah data untuk mengubah hasil.">A reviewer checks the output before delivery. Results are reported as they are - we never alter data to change an outcome.</span></p></div></li>
<li class=""><span class="dot">6</span><div><h3><span data-id="Pengiriman dan revisi">Delivery and revisions</span></h3><p><span data-id="Kamu menerima output hasil olahan (dan interpretasi bila dipesan) lewat halaman pesananmu. Revisi yang termasuk mengikuti syarat; model atau data baru dihitung pesanan baru.">You receive the processed output (and interpretation if ordered) through your order page. Included revisions follow the terms; a new model or new data counts as a new order.</span></p></div></li>
</ol>
</section>
<section class="wrap section-tight"><div class="split">
<div><h2><span data-id="Yang perlu kamu siapkan sebelum memesan">What you need before ordering</span></h2>
<ul class="check-list">
<li><i data-lucide="file-text" class="ic " aria-hidden="true"></i><span data-id="Data survei yang sudah terkumpul dalam Excel atau CSV, mengikuti template kami.">Collected survey data in Excel or CSV, following our template.</span></li>
<li><i data-lucide="package" class="ic " aria-hidden="true"></i><span data-id="Model penelitianmu: konstruk, indikator per konstruk, dan jalur (hipotesis) yang diuji - termasuk mediator dan moderator bila ada.">Your research model: constructs, indicators per construct, and the paths (hypotheses) to test - mediators and moderators included if any.</span></li>
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Output yang kamu harapkan - form menyediakan checklist.">Your expected output - the form offers a checklist.</span></li>
</ul>
<p><a class="btn btn-secondary" href="resources.html"><i data-lucide="download" class="ic " aria-hidden="true"></i> <span data-id="Unduh template data">Get the data template</span></a></p></div>
<div><h2><span data-id="Apa yang terjadi pada datamu">What happens to your data</span></h2>
<p><span data-id="Datasetmu adalah data penelitian yang memuat informasi pribadi responden: hanya dipakai untuk mengolah pesananmu, hanya dilihat oleh yang mengolah dan mereview, dan dihapus sesuai aturan retensi yang diterbitkan. Versi ringkasnya ada di kebijakan privasi.">Your dataset is research data containing respondents' personal information: it is used only to process your order, seen only by the people processing and reviewing it, and deleted under the published retention rule. Our short version lives in the privacy policy.</span></p>
<div class="artifact-card" style="margin:14px 0">
     <div class="artifact-head"><span data-id="Siklus hidup file (UU 27/2022)">File lifecycle (UU 27/2022)</span></div>
     <div class="artifact-row"><span><strong>1.</strong> <span data-id="Unggah terenkripsi">Encrypted upload</span></span><span class="artifact-mono">.xlsx / .csv</span></div>
     <div class="artifact-row"><span><strong>2.</strong> <span data-id="Akses terbatas">Restricted access</span></span><span class="artifact-mono"><span data-id="Pengolah &amp; reviewer">Processor &amp; reviewer</span></span></div>
     <div class="artifact-row"><span><strong>3.</strong> <span data-id="Hapus terjadwal">Scheduled deletion</span></span><span class="artifact-mono"><span data-cfg="retention">Deleted 30 days after final delivery, or immediately upon request</span></span></div>
   </div>
<p><a href="privasi.html"><span data-id="Baca kebijakan privasi">Read the privacy policy</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></a></p></div>
</div></section>
<section class="wrap section-tight"><div class="split">
<div><h2><span data-id="Revisi">Revisions</span></h2>
<p><span data-id="Revisi yang termasuk: 1 revisi yang selaras dengan cakupan awal, dalam 7 hari setelah pengiriman. Revisi artinya memperbaiki pengolahan kami terhadap brief awal &mdash; misalnya indikator yang salah spesifikasi dari yang sudah kamu daftarkan. Data baru, model berubah, atau hipotesis baru dihitung pesanan baru.">Included revisions: 1 scope-aligned revision within 7 days of delivery. A revision means correcting our processing against the original brief &mdash; for example an indicator misspecified relative to what you registered. New data, a changed model, or a new hypothesis counts as a new order.</span></p></div>
<div><h2><span data-id="Keterlambatan, slot, dan waiting list">Lateness, slots and the waiting list</span></h2>
<p><span data-id="Kuota yang dibuka menyesuaikan kapasitas reviewer aktif agar setiap pesanan selesai tepat waktu. Saat slot penuh kamu bisa masuk waiting list gratis; kami kabari saat slot terbuka, dengan jendela klaim ({claim} jam) untuk konfirmasi sebelum orang berikutnya dikabari. Bila kami terlambat setelah jam mulai, kebijakan keterlambatan menentukan kompensasimu.">Open slots reflect active reviewer bandwidth so every order ships on schedule. When slots are full you can join the waiting list free; we notify you when a slot opens, with a claim window (<span data-cfg-claim>48</span> hours) to confirm before the next person is notified. If we are late after the clock starts, the lateness policy defines your compensation.</span></p>
<p><a href="kebijakan.html"><span data-id="Kebijakan keterlambatan dan refund">Lateness and refund policy</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></a></p></div>
</div>
<p style="margin-top:26px"><a class="btn btn-primary" href="pesan.html"><span data-id="Mulai pesan">Start your order</span></a></p>
</section>
`,
  },
  {
    file: "tentang.html",
    titleEn: "About Sembery - the people and the promise",
    titleId: "Tentang Sembery - orangnya dan janjinya",
    titleText: "About Sembery - the people and the promise",
    desc: "Who builds Sembery, who reviews the results, and what we promise never to do.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Tentang Sembery">About Sembery</span></h1>
<div class="split">
<div>
<p class="measure"><span data-id="Sembery adalah proyek sampingan dua sahabat - dan namanya memang begitu. SEM (Structural Equation Modeling) + Ber (Berliandro) + Ry (dari Jery, Jeremy Situmeang); bunyinya seperti sembari, artinya sambil atau di sela waktu. Buah beri di ranting juga mirip diagram SEM: beri sebagai variabel laten, kuncup kecil sebagai indikator, ranting sebagai jalur.">Sembery is a side project by two friends - and the name says so. SEM (Structural Equation Modeling) plus Ber (Berliandro) plus Ry (from Jery, Jeremy Situmeang); it sounds like sembari, Indonesian for while or on the side. A berry on its branch also looks like an SEM diagram: berries as latent variables, small buds as indicators, branches as paths.</span></p>
<p class="measure"><span data-id="Kami memulainya karena mahasiswa terus menanyakan pertanyaan yang sama dengan malu - bisakah dibantu mengolah ini dengan benar? Jawaban kami: bisa, sebagai layanan analisis yang jujur. Kamu yang mengumpulkan data dan memiliki skripsinya; kami yang mengolah dan mereview angkanya, dan melaporkannya persis apa adanya.">We started it because students kept asking the same embarrassed question - can someone just help me process this correctly? Our answer: yes, as an honest analysis service. You collected the data and own the thesis; we process and review the numbers, and report them exactly as they come out.</span></p>
</div>
<div><div class="artifact-card">
     <div class="artifact-head"><span data-id="Asal nama &amp; analogi model">Name origin &amp; model analogy</span></div>
     <div class="artifact-row"><span><strong>SEM</strong> + <strong>Ber</strong> + <strong>Ry</strong></span><span class="artifact-mono">Sembari</span></div>
     <div class="artifact-row"><span><span data-id="Buah beri (node)">Berry (node)</span></span><span class="artifact-mono"><span data-id="Konstruk laten">Latent construct</span></span></div>
     <div class="artifact-row"><span><span data-id="Kuncup daun">Small buds</span></span><span class="artifact-mono"><span data-id="Indikator (KL1..KL3)">Indicators (KL1..KL3)</span></span></div>
     <div class="artifact-row"><span><span data-id="Ranting penghubung">Connecting branch</span></span><span class="artifact-mono"><span data-id="Koefisien jalur (&beta;)">Path coefficient (&beta;)</span></span></div>
   </div></div>
</div>
</section>
<section class="wrap section-tight">
<h2><span data-id="Orangnya">The people</span></h2>
<div class="grid-3">
<div class="card"><h3>Berliandro</h3><p><span data-id="Membangun website, alur pemesanan, dan desain. Si Ber dari Sembery.">Builds the website, order flow and design. The Berry in Sembery.</span></p></div>
<div class="card"><h3>Jeremy Situmeang</h3><p><span data-id="Menangani pembayaran (Midtrans), menyusun syarat dan ketentuan, dan menghubungkan kami dengan reviewer akademik kami. Si Ry dari Sembery.">Handles payments (Midtrans), drafts the terms and conditions, and connects us with our academic reviewer. The Ry in Sembery.</span></p></div>
<div class="card"><h3><span data-id="Reviewer akademik kami">Our academic reviewer</span></h3><p><span data-id="Setiap hasil melewati dua tahap pemeriksaan: eksekusi statistik di SmartPLS 4 dan tinjauan metodologi oleh pembimbing akademik yang berpengalaman dalam riset SEM-PLS.">Every deliverable undergoes a two-step review: statistical execution in SmartPLS 4 followed by a methodological check by an academic supervisor experienced in SEM-PLS.</span></p></div>
</div>
<!-- SHOW-WHEN-VERIFIED: publisher partnership strip. Use the publisher name only once Ber confirms the exact relationship and what may be said publicly; keep hidden until then. -->
</section>
<section class="wrap section-tight"><div class="split">
<div><h2><span data-id="Yang kami pegang">What we stand for</span></h2>
<ul class="check-list">
<li><i data-lucide="shield-check" class="ic " aria-hidden="true"></i><span data-id="Pelaporan lengkap: setiap jalur dilaporkan, termasuk hipotesis yang tidak didukung.">Full reporting: every path is reported, including unsupported hypotheses.</span></li>
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Ketentuan jelas: harga, waktu, deliverable, dan aturan tercantum di depan.">Clear terms: price, turnaround, deliverables and rules stated up front.</span></li>
<li><i data-lucide="lock" class="ic " aria-hidden="true"></i><span data-id="Privasi secara default: kumpulkan hanya yang dibutuhkan pesanan, jelaskan kelanjutannya.">Privacy by default: collect only what an order needs, say what happens to it.</span></li>
</ul></div>
<div><h2><span data-id="Yang tidak kami lakukan">What we do not do</span></h2>
<ul class="pain-list">
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak menulis skripsi, tidak mengumpulkan responden, dan tidak menjual karya sebagai milikmu.">We do not write theses, collect respondents, or pass work off as yours.</span></li>
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak mengubah data dan tidak menjamin hasil signifikan.">We do not alter data or guarantee significant results.</span></li>
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Kami tidak pernah menawarkan apa pun soal mengakali cek plagiarisme.">We never offer anything about evading plagiarism checks.</span></li>
</ul>
<p><a class="btn btn-secondary" href="kontak.html"><span data-id="Hubungi kami">Talk to us</span></a></p></div>
</div></section>
`,
  },
  {
    file: "faq.html",
    titleEn: "FAQ - Sembery",
    titleId: "FAQ - Sembery",
    titleText: "FAQ - Sembery",
    desc: "Basics, ordering, results, time and money, privacy and community questions - answered in plain language.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Pertanyaan yang sering diajukan">Frequently asked questions</span></h1>
<h2><span data-id="Dasar-dasar">Basics</span></h2><div class="faq"><details><summary><span data-id="Apa itu PLS-SEM dan SmartPLS?">What is PLS-SEM and SmartPLS?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="PLS-SEM (partial least squares structural equation modelling) adalah metode statistik yang sering dipakai untuk model skripsi berisi konstruk laten. SmartPLS adalah software yang biasa menjalankannya. Kamu membawa data dan model; kami menjalankan pengolahannya.">PLS-SEM (partial least squares structural equation modelling) is a statistical method often used for thesis models with latent constructs. SmartPLS is the software usually used to run it. You bring the data and model; we run the processing.</span></p></div></details>
<details><summary><span data-id="Apakah saya perlu punya SmartPLS?">Do I need to own SmartPLS?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Tidak perlu. Software tidak pernah dijual atau diberikan ke pelanggan - kamu menerima hasil olahan, dan interpretasi bila memesannya.">No. The software is never sold or given to customers - you receive processed results, and an interpretation if you ordered one.</span></p></div></details>
<details><summary><span data-id="Apakah ini joki?">Is this joki?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Bukan. Joki artinya orang lain mengerjakan skripsimu untukmu. Ini layanan analisis: pengumpulan data, model, dan tulisanmu tetap milikmu; kami mengolah angka dan mereview outputnya. Apa pun di luar batas itu - menulis bab, mengarang data - tidak kami lakukan.">No. Joki means someone else doing your thesis for you. This is an analysis service: your data collection, model and writing stay yours; we process the numbers and review the output. Anything beyond that boundary - writing chapters, inventing data - we do not do.</span></p></div></details>
<details><summary><span data-id="Format data apa yang diterima?">Which data formats do you accept?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Excel (.xlsx) dan CSV mengikuti template data gratis kami adalah format yang didukung. Unduh template dari halaman resources.">Excel (.xlsx) and CSV following our free data template are the supported formats. Download the template from the resources page.</span></p></div></details></div>
<h2><span data-id="Pemesanan">Ordering</span></h2><div class="faq"><details><summary><span data-id="Apa yang perlu saya siapkan?">What do I need to prepare?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Data survei yang sudah terkumpul (Excel atau CSV), modelmu - konstruk, indikator, dan jalur hipotesis - serta output yang kamu harapkan. Hipotesis wajib dalam alur yang direncanakan karena SmartPLS butuh struktur model.">Collected survey data (Excel or CSV), your model - constructs, indicators and hypothesised paths - and the output you expect. Hypotheses are required in the planned flow because SmartPLS needs the model structure.</span></p></div></details>
<details><summary><span data-id="Bisakah memesan sebelum mengumpulkan data?">Can I order before collecting data?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Belum bisa - alur pemesanan mensyaratkan data yang sudah terkumpul, karena tidak ada yang bisa diolah secara jujur. Siapkan responden dulu; template dan resources akan membantu menstrukturkan data instrumen.">Not yet - the order flow requires collected data, because there would be nothing honest to process. Prepare respondents first; the template and resources will help you structure the instrument data.</span></p></div></details>
<details><summary><span data-id="Bagaimana bila model saya salah?">What if my model is wrong?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Ceritakan di brief apa yang kamu yakini saat ini dan alasannya (referensi teori membantu). Kami mengolah model yang kamu berikan dan melaporkan hasilnya apa adanya - termasuk masalah validitas, dijelaskan dengan bahasa sehari-hari bila kamu memesan interpretasi.">Tell us in the brief what you currently believe and why (theory references help). We process the model you give us and report the results as they are - including validity problems, explained plainly if you ordered interpretation.</span></p></div></details></div>
<h2><span data-id="Hasil">Results</span></h2><div class="faq"><details><summary><span data-id="Apakah hipotesis saya akan didukung?">Will my hypotheses be supported?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Signifikansi statistik bergantung pada data sampelmu, bukan pada perangkat lunak maupun analis. Kami melaporkan metrik bootstrapping yang tepat untuk setiap jalur, baik didukung maupun tidak.">Statistical significance depends on your empirical sample data, not the software or analyst. We report exact bootstrapping metrics for every path whether supported or not.</span></span></p></div></details>
<details><summary><span data-id="Bisakah menjelaskan hasilnya?">Can you explain the results?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Bisa - itu add-on interpretasi tertulis opsional: arti setiap angka, mana yang signifikan, dan cara melaporkannya. Tanpa add-on itu kamu menerima tabel dan output model saja.">Yes - that is the optional written interpretation add-on: what each number means, what is significant, and how to report it. Without it you receive the tables and model output only.</span></p></div></details>
<details><summary><span data-id="Bisakah meminta revisi?">Can I get revisions?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Revisi terhadap brief awal adalah bagian dari alur; yang termasuk mencakup 1 revisi yang selaras dengan cakupan awal, dalam 7 hari setelah pengiriman. Model berubah atau data baru dihitung pesanan baru.">Revisions against the original brief are part of the flow; included revisions cover 1 scope-aligned revision within 7 days of delivery. A changed model or new data counts as a new order.</span></p></div></details></div>
<h2><span data-id="Waktu dan uang">Time and money</span></h2><div class="faq"><details><summary><span data-id="Berapa lama prosesnya?">How long does it take?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Contoh standar sekitar {days} hari dari pembayaran terkonfirmasi dan form lengkap. Express lebih singkat dan hanya bila kapasitas memungkinkan.">The standard example is about <span data-cfg-days>5</span> days from confirmed payment and a complete order form. Express is shorter and only offered when capacity allows.</span></p></div></details>
<details><summary><span data-id="Metode pembayaran apa yang bisa dipakai?">What payment methods work?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Kanal pembayaran (Virtual Account / QRIS) akan aktif saat peluncuran. Slotmu ditahan sementara selama proses pembayaran berlangsung. Kamu hanya akan melihat metode yang benar-benar aktif, dengan instruksi jelas per metode.">Supported payment channels (Virtual Account / QRIS) will be active at launch. Your slot is reserved temporarily while payment clears. You will only ever see methods that are actually enabled, with clear instructions per method.</span></p></div></details>
<details><summary><span data-id="Refund dan keterlambatan?">Refunds and lateness?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Syarat refund (sebelum pengolahan, setelah dimulai, data tidak bisa dipakai) dan tingkat kompensasi keterlambatan ditentukan di kebijakan keterlambatan dan refund; pengembalian dana penuh bila terlambat lebih dari 48 jam, dan kredit 50% bila terlambat 24-48 jam.">Refund conditions (before processing, after processing starts, unusable data) and lateness compensation tiers are defined in the lateness and refund policy; a full refund if missed by more than 48 hours, and 50% credit if missed by 24-48 hours.</span></p></div></details></div>
<h2><span data-id="Privasi">Privacy</span></h2><div class="faq"><details><summary><span data-id="Apa yang terjadi pada data saya?">What happens to my data?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Data hanya dipakai untuk mengolah pesananmu, hanya dilihat oleh yang mengolah dan mereview, disimpan seperti dijelaskan di kebijakan privasi, dan dihapus sesuai aturan retensi yang diterbitkan (dihapus 30 hari setelah pengiriman final, atau segera atas permintaan). Dataset tidak pernah lewat Discord.">It is used only to process your order, seen only by those processing and reviewing it, stored as described in the privacy policy, and deleted under the published retention rule (deleted 30 days after final delivery, or immediately upon request). Datasets never go through Discord.</span></p></div></details>
<details><summary><span data-id="Siapa yang melihat hasil saya?">Who sees my results?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Kamu, pengolah dan reviewer kami, dan tidak ada yang lain. Contoh hasil dan testimoni hanya diterbitkan dengan izin jelas dan anonimisasi.">You, our processor and reviewer, and nobody else. Sample results and testimonials are published only with explicit permission and anonymisation.</span></p></div></details></div>
<h2><span data-id="Komunitas">Community</span></h2><div class="faq"><details><summary><span data-id="Discord itu untuk apa?">What is the Discord for?</span><i data-lucide="chevron-down" class="ic chev" aria-hidden="true"></i></summary><div class="faq-a"><p><span data-id="Pengumuman dan tanya-jawab antar-mahasiswa - metode, tool, dan topik serupa. Tanpa dataset, tanpa data pribadi, dan tanpa permintaan mengerjakan skripsi orang. Bot sekretaris membantu menjaganya tetap rapi.">Announcements and peer Q and A between students - methods, tools, and similar topics. No datasets, no personal data, and no doing-somebody's-thesis requests. A secretary bot helps keep it tidy.</span></p></div></details></div>
<div class="notice notice-accent" style="margin-top:30px"><h3><span data-id="Masih ada pertanyaan?">Still have a question?</span></h3><p><span data-id="Chat kami di WhatsApp di ">Message us on WhatsApp at </span><span data-cfg="whatsapp">Opens at public launch</span><span data-id=", atau pakai halaman kontak - sertakan ID pesanan bila pertanyaanmu soal pesanan.">, or use the contact page - include your order ID if your question is about an order.</span></p><p><a class="btn btn-secondary" href="kontak.html"><span data-id="Hubungi kami">Contact us</span></a></p></div>
</section>
`,
  },
  {
    file: "komunitas.html",
    titleEn: "Community (Discord) - Sembery",
    titleId: "Komunitas (Discord) - Sembery",
    titleText: "Community (Discord) - Sembery",
    desc: "What the Sembery Discord is for, its house rules, and why datasets never belong there.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Komunitas di Discord">Community on Discord</span></h1>
<div class="split">
<div><p class="measure"><span data-id="Ruang belajar sebaya untuk berdiskusi tentang desain kuesioner, diagnostik SmartPLS, dan metodologi skripsi. Bot sekretaris menangani moderasi dasar dan pengumuman.">A peer study space to discuss questionnaire design, SmartPLS diagnostics, and thesis methodology. The secretary bot handles routine moderation and announcements.</span></p>
<h2><span data-id="Aturan rumah">House rules</span></h2>
<ul class="check-list">
<li><i data-lucide="shield-check" class="ic " aria-hidden="true"></i><span data-id="Tidak ada dataset dan tidak ada data pribadi - sama sekali. Pertanyaan pesanan lewat halaman pesanan atau WhatsApp.">No datasets and no personal data - ever. Take order questions to your order page or WhatsApp.</span></li>
<li><i data-lucide="x" class="ic " aria-hidden="true"></i><span data-id="Tidak ada permintaan mengerjakan seluruh skripsimu.">No requests for someone to do your whole thesis.</span></li>
<li><i data-lucide="message-circle" class="ic " aria-hidden="true"></i><span data-id="Diskusi metode dipersilakan: konstruk, indikator, membaca tabel bersama.">Methods talk is welcome: constructs, indicators, reading tables together.</span></li>
</ul>
<p><span data-id="Bot sekretaris menangani moderasi rutin dan pengumuman. Untuk bergabung, minta undangan lewat halaman kontak.">The secretary bot handles routine moderation and announcements. To join, ask us for the invite via the contact page.</span></p>
<p><a class="btn btn-primary" href="kontak.html"><span data-id="Minta undangan">Ask for the invite</span></a></p></div>
<div><div class="artifact-card">
     <div class="artifact-head"><span data-id="Struktur kanal Discord">Discord channel structure</span></div>
     <div class="artifact-row"><span>#announcements</span><span class="artifact-mono"><span data-id="Info slot &amp; rilis">Slots &amp; updates</span></span></div>
     <div class="artifact-row"><span>#pls-sem-methods</span><span class="artifact-mono"><span data-id="Diskusi konstruk">Construct Q&amp;A</span></span></div>
     <div class="artifact-row"><span>#secretary-bot</span><span class="artifact-mono"><span data-id="Aturan otomatis">Automated rules</span></span></div>
     <div class="artifact-row blocked"><span>#no-datasets-here</span><span class="artifact-mono"><span data-id="Dilarang unggah data">Uploads blocked</span></span></div>
   </div></div>
</div>
</section>
`,
  },
  {
    file: "kontak.html",
    titleEn: "Contact - Sembery",
    titleId: "Kontak - Sembery",
    titleText: "Contact - Sembery",
    desc: "WhatsApp, email and response hours, plus a simple contact form.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Hubungi kami">Contact us</span></h1>
<h2><span data-id="Saluran langsung">Direct channels</span></h2>
<div class="grid-3">
<div class="card"><h3>WhatsApp</h3><p><span data-cfg="whatsapp">Opens at public launch</span></p><p><span data-id="Tercepat untuk pertanyaan pesanan - sertakan ID pesananmu.">Fastest for order questions - include your order ID.</span></p></div>
<div class="card"><h3>Email</h3><p><a data-cfg-link="email" data-cfg="email" href="#">halo@sembery.id</a></p><p><span data-id="Untuk dokumen dan hal-hal formal.">For documents and anything formal.</span></p></div>
<div class="card"><h3><span data-id="Jam respon">Response hours</span></h3><p><span data-cfg="responseHours">Within 1 business day (Mon-Sat, 09:00-18:00 WIB)</span></p></div>
</div>
<form id="contact-form" style="margin-top:34px;max-width:640px" novalidate>
<h2><span data-id="Kirim pesan">Send a message</span></h2><p><span data-id="Pertanyaan tentang kompatibilitas model, format file, atau pesanan aktif &mdash; hubungi kami di bawah ini.">Questions about model compatibility, file formatting, or active orders &mdash; reach out below.</span></p>
<div class="field"><label for="ct-name"><span data-id="Namamu">Your name</span></label><input type="text" id="ct-name" name="name" required autocomplete="name"></div>
<div class="field"><label for="ct-contact"><span data-id="Email atau WhatsApp">Email or WhatsApp</span></label><input type="text" id="ct-contact" name="contact" required></div>
<div class="field"><label for="ct-topic"><span data-id="Topik">Topic</span></label><select id="ct-topic" name="topic">
  <option data-id="Pertanyaan pesanan (sertakan ID pesanan)">Order question (include your order ID)</option>
  <option data-id="Waiting list">Waiting list</option>
  <option data-id="Kemitraan atau pilot">Partnership or pilot</option>
  <option data-id="Lainnya">Something else</option>
</select></div>
<div class="field"><label for="ct-msg"><span data-id="Pesan">Message</span></label><textarea id="ct-msg" name="message" required></textarea></div>
<button class="btn btn-primary" type="submit"><span data-id="Kirim pesan">Send message</span></button>
<div class="notice notice-accent" id="contact-done" hidden style="margin-top:18px"><p><span data-id="Demo prototipe: form ini belum mengirim (belum ada backend). Di produksi konfirmasi ini berarti pesanmu diterima; nomor dan kanal dari satu config sampai saat itu.">Prototype demo: this form does not send yet (no backend configured). In production this confirmation means your message was received; numbers and channels come from the single config until then.</span></p></div>
</form>
</section>
`,
  },
  {
    file: "pesan.html",
    titleEn: "Start your order - Sembery",
    titleId: "Mulai pesan - Sembery",
    titleText: "Start your order - Sembery",
    desc: "Five-step SmartPLS order form: package, details, research brief, data upload and review.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Mulai pesan">Start your order</span></h1>
<p class="lede measure"><span data-id="Lima langkah singkat. Drafmu tersimpan otomatis di browser ini (prototipe - belum ada backend). Kapasitas diperiksa di Langkah 1 dan lagi sebelum pembayaran; bila slot terisi di antaranya, kamu pindah ke waiting list tanpa biaya.">Five short steps. Your draft autosaves in this browser (prototype - no backend yet). Capacity is checked at Step 1 and again before payment; if slots fill meanwhile, you move to the waiting list with no charge.</span></p>
<div data-calculator><div class="order-layout">
<div>
<ol class="stepper" aria-label="Order steps">
<li><button type="button" class="step-dot" data-step-to="1"><span class="n">1</span><span data-id="Paket">Package</span></button></li>
<li><button type="button" class="step-dot" data-step-to="2"><span class="n">2</span><span data-id="Data dirimu">Your details</span></button></li>
<li><button type="button" class="step-dot" data-step-to="3"><span class="n">3</span><span data-id="Brief penelitian">Research brief</span></button></li>
<li><button type="button" class="step-dot" data-step-to="4"><span class="n">4</span><span data-id="Unggah data">Data upload</span></button></li>
<li><button type="button" class="step-dot" data-step-to="5"><span class="n">5</span><span data-id="Tinjau">Review</span></button></li>
</ol>
<div class="notice notice-error" id="step-error" role="alert" hidden></div>
<form id="order-form" novalidate>
<div class="step-panel" data-step="1">
<h2><span data-id="Langkah 1 - Paket dan kapasitas">Step 1 - Package and capacity</span></h2>
<p><span class="chip" data-capacity role="status">Slots: check at ordering</span></p>
<p><span data-id="Bila slot penuh sebelum pembayaran, kamu bisa masuk waiting list gratis &mdash; tidak ada pembayaran yang diambil.">If slots fill before payment, you can join the waiting list free instead &mdash; no payment is taken.</span></p>
<div class="choice-stack">
<label class="choice-row"><input type="radio" name="pkg" value="basic" data-pkg="basic" data-pkg-en="Basic" data-pkg-id="Basic" checked><span class="grow"><strong>Basic</strong><br><span data-id="Model standar, set output inti.">Standard model, core output set.</span></span><span class="amt" data-cfg-price="basic">Rp1.000.000</span></label>
<label class="choice-row"><input type="radio" name="pkg" value="advanced" data-pkg="advanced" data-pkg-en="Advanced" data-pkg-id="Advanced"><span class="grow"><strong>Advanced</strong><br><span data-id="Model kompleks - mediasi, moderasi, multi-group.">Complex model - mediation, moderation, multi-group.</span></span><span class="amt" data-cfg-price="advanced">Rp1.500.000</span></label>
<label class="choice-row"><input type="checkbox" data-addon="interpretation"><span class="grow"><strong><span data-id="Interpretasi tertulis">Written interpretation</span></strong><br><span data-id="Penjelasan hasilmu dengan bahasa sehari-hari.">Plain-language explanation of your results.</span></span><span class="amt">+<span data-cfg-addon="interpretation">Rp500.000</span></span></label>
<label class="choice-row"><input type="checkbox" data-addon="express"><span class="grow"><strong><span data-id="Express">Express turnaround</span></strong><br><span data-id="Hanya bila kapasitas memungkinkan.">Only when capacity allows.</span></span><span class="amt"><span data-cfg-addon="expressPercent">+25%</span></span></label>
</div>
<div class="step-actions"><span></span><button type="button" class="btn btn-primary" data-go="next"><span data-id="Berikutnya">Next</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></button></div>
</div>
<div class="step-panel" data-step="2" hidden>
<h2><span data-id="Langkah 2 - Data dirimu">Step 2 - Your details</span></h2>
<div class="form-grid">
<div class="field"><label for="fullname"><span data-id="Nama lengkap">Full name</span></label><input type="text" id="fullname" name="fullname" required autocomplete="name"></div>
<div class="field"><label for="email"><span data-id="Email">Email</span></label><input type="email" id="email" name="email" required autocomplete="email"></div>
<div class="field"><label for="whatsapp"><span data-id="Nomor WhatsApp (aktif)">WhatsApp number (active)</span></label><input type="tel" id="whatsapp" name="whatsapp" required autocomplete="tel"><span class="hint"><span data-id="Semua update pesanan dikirim ke nomor dan email ini - kami akan mengkonfirmasinya kepadamu.">All order updates go to this number and email - we will confirm both with you.</span></span></div>
<div class="field"><label for="university"><span data-id="Universitas">University</span></label><select id="university" name="university"><option value="UPH" selected>UPH</option><option value="other" data-id="Universitas lain">Another university</option></select></div>
<div class="field"><label for="study"><span data-id="Program studi">Study programme</span></label><input type="text" id="study" name="study"></div>
<div class="field"><label for="heard"><span data-id="Dari mana kamu tahu kami?">How did you hear about us?</span></label><select id="heard" name="heard"><option data-id="Direkomendasikan pembimbing">Referred by my supervisor</option><option data-id="Teman atau teman sekelas">Friend or classmate</option><option data-id="Media sosial">Social media</option><option data-id="Pencarian">Search</option><option data-id="Lainnya">Other</option></select></div>
</div>
<div class="step-actions"><button type="button" class="btn btn-secondary" data-go="back"><span data-id="Kembali">Back</span></button><button type="button" class="btn btn-primary" data-go="next"><span data-id="Berikutnya">Next</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></button></div>
</div>
<div class="step-panel" data-step="3" hidden>
<h2><span data-id="Langkah 3 - Brief penelitian dan model">Step 3 - Research brief and model</span></h2>
<div class="field"><label for="title"><span data-id="Judul penelitian">Research title</span></label><input type="text" id="title" name="title" required></div>
<div class="field"><label for="objective"><span data-id="Tujuan (satu paragraf)">Objective (one paragraph)</span></label><textarea id="objective" name="objective" required></textarea></div>
<h3><span data-id="Hipotesis (wajib)">Hypotheses (required)</span></h3>
<div id="hypothesis-list">
     <div class="hyp-row">
       <div class="field"><label for="hyp-from-1"><span data-id="Dari konstruk">From construct</span></label><input type="text" id="hyp-from-1" name="hyp-from"></div>
       <div class="field"><label for="hyp-to-1"><span data-id="Ke konstruk">To construct</span></label><input type="text" id="hyp-to-1" name="hyp-to"></div>
       <div class="field"><label for="hyp-dir-1"><span data-id="Arah">Direction</span></label><select id="hyp-dir-1" name="hyp-dir"><option value="Positive" data-id="Positif">Positive</option><option value="Negative" data-id="Negatif">Negative</option><option value="Two-tailed" data-id="Dua arah">Two-tailed</option></select></div>
       <span></span>
     </div>
   </div>
   <p><button type="button" class="btn btn-secondary btn-sm" id="add-hypothesis">+ <span data-id="Tambah hipotesis">Add hypothesis</span></button></p>
   <template id="hypothesis-template">
     <div class="hyp-row">
       <div class="field"><label><span data-id="Dari konstruk">From construct</span></label><input type="text" name="hyp-from"></div>
       <div class="field"><label><span data-id="Ke konstruk">To construct</span></label><input type="text" name="hyp-to"></div>
       <div class="field"><label><span data-id="Arah">Direction</span></label><select name="hyp-dir"><option value="Positive" data-id="Positif">Positive</option><option value="Negative" data-id="Negatif">Negative</option><option value="Two-tailed" data-id="Dua arah">Two-tailed</option></select></div>
       <button type="button" class="btn btn-secondary btn-sm hyp-remove" hidden><span data-id="Hapus">Remove</span></button>
     </div>
   </template>
<div class="field"><label for="model"><span data-id="Struktur model: konstruk dan indikator per konstruk">Model structure: constructs and indicators per construct</span></label><textarea id="model" name="model" required></textarea><span class="hint"><span data-id="Sertakan mediator dan moderator bila modelmu punya.">Include mediators and moderators if your model has them.</span></span></div>
<div class="field"><label for="model-diagram"><span data-id="Diagram model (gambar opsional)">Model diagram (optional image)</span></label><input type="file" id="model-diagram" name="model-diagram" accept="image/*"></div>
<div class="field"><label for="theory"><span data-id="Referensi teori (opsional)">Theory references (optional)</span></label><textarea id="theory" name="theory"></textarea></div>
<fieldset style="border:0;padding:0;margin:0 0 18px" data-require-one="outputs"><legend style="color:var(--ink);font-weight:600;margin-bottom:10px"><span data-id="Output yang diharapkan (pilih minimal satu)">Expected output (choose at least one)</span></legend><label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Reliabilitas dan validitas (loading, AVE, composite reliability)">Reliability and validity (loadings, AVE, composite reliability)</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Validitas diskriminan (Fornell-Larcker, HTMT)">Discriminant validity (Fornell-Larcker, HTMT)</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Koefisien jalur">Path coefficients</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Signifikansi bootstrapping (t, p)">Bootstrapping significance (t, p)</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="R-squared dan effect size (f-squared)">R-squared and effect sizes (f-squared)</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Predictive relevance (Q-squared)">Predictive relevance (Q-squared)</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Analisis mediasi">Mediation analysis</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Analisis moderasi">Moderation analysis</span></span></label>
<label class="check-line"><input type="checkbox" name="outputs" value="1"><span><span data-id="Analisis multi-group">Multi-group analysis</span></span></label></fieldset>
<div class="form-grid">
     <div class="field"><label for="data-status"><span data-id="Status data">Data status</span></label><select id="data-status" name="data-status" required><option value="" data-id="Pilih...">Choose...</option><option value="collected" data-id="Data sudah terkumpul">Data already collected</option><option value="not-collected" data-id="Belum terkumpul">Not yet collected</option></select></div>
     <div class="field"><label for="sample-size"><span data-id="Ukuran sampel (responden terkumpul)">Sample size (respondents collected)</span></label><input type="number" id="sample-size" name="sample-size" min="1"></div>
   </div>
<div class="notice notice-accent" id="not-collected-note" hidden><p><span data-id="Belum terkumpul? Pesanan butuh data yang sudah terkumpul - tidak ada yang bisa diolah secara jujur sebelum itu. Siapkan data instrumenmu dulu, lalu kembali lagi; template data di halaman resources membantu.">Not collected yet? Orders need collected data - there is nothing honest to process before that. Prepare your instrument data first, then come back; the data template on the resources page helps.</span></p><p><a href="resources.html"><span data-id="Unduh template data">Get the data template</span></a></p></div>
<div class="step-actions"><button type="button" class="btn btn-secondary" data-go="back"><span data-id="Kembali">Back</span></button><button type="button" class="btn btn-primary" data-go="next"><span data-id="Berikutnya">Next</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></button></div>
</div>
<div class="step-panel" data-step="4" hidden>
<h2><span data-id="Langkah 4 - Unggah datamu">Step 4 - Upload your data</span></h2>
<p><a class="btn btn-secondary btn-sm" href="resources.html#template"><i data-lucide="download" class="ic " aria-hidden="true"></i> <span data-id="Unduh template data Sembery">Download the Sembery data template</span></a></p>
<div class="dropzone">
<p><strong><span data-id="Unggah file .csv atau .xlsx (maks. 10 MB). Hapus kolom nama, NIM, atau nomor telepon responden sebelum mengunggah.">Upload .csv or .xlsx (max 10 MB). Remove respondent names, NIM, or phone numbers before uploading.</span></strong></p>
<input type="file" id="data-file" name="data-file" accept=".xlsx,.csv" required>
<p id="file-info" aria-live="polite"></p>

</div>
<h3><span data-id="Pemeriksaan saat diterima">Checks that run on receipt</span></h3>
<ul class="check-list">
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Baris header ada; tidak ada kolom kosong; jumlah baris tercatat.">Header row present; no empty columns; row count recorded.</span></li>
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Tidak ada identifier pribadi yang jelas di sheet.">No obvious personal identifiers in the sheet.</span></li>
<li><i data-lucide="shield-check" class="ic " aria-hidden="true"></i><span data-id="Sebelum analisis dimulai, kami memeriksa baris header, kolom kosong, dan penanda identitas responden agar data sensitif tidak ikut diproses.">Before analysis begins, we check your file for a clean header row, missing values, and respondent identifiers so sensitive columns stay out of the model.</span></li>
</ul>
<label class="check-line"><input type="checkbox" id="anon-confirm" required><span><span data-id="Data ini tidak berisi nama atau identitas responden.">This data contains no respondent names or identities.</span></span></label>
<div class="notice"><p><span data-id="Privasi: filemu hanya dipakai untuk pesanan ini dan dihapus setelah ">Privacy: your file is used only for this order and deleted after </span><span data-cfg="retention">Deleted 30 days after final delivery, or immediately upon request</span><span data-id=" (lihat kebijakan privasi)."> (see the privacy policy).</span></p></div>
<div class="step-actions"><button type="button" class="btn btn-secondary" data-go="back"><span data-id="Kembali">Back</span></button><button type="button" class="btn btn-primary" data-go="next"><span data-id="Berikutnya">Next</span> <i data-lucide="arrow-right" class="ic " aria-hidden="true"></i></button></div>
</div>
<div class="step-panel" data-step="5" hidden>
<h2><span data-id="Langkah 5 - Tinjau dan setujui">Step 5 - Review and agree</span></h2>
<dl class="review-dl">
<dt><strong><span data-id="Paket">Package</span></strong></dt><dd><span id="summary-package">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="1"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Nama">Name</span></strong></dt><dd><span id="summary-name">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong>Email</strong></dt><dd><span id="summary-email">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="WhatsApp">WhatsApp</span></strong></dt><dd><span id="summary-whatsapp">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Universitas dan program studi">University and programme</span></strong></dt><dd><span id="summary-uni">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Judul penelitian">Research title</span></strong></dt><dd><span id="summary-title">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Hipotesis">Hypotheses</span></strong></dt><dd><span id="summary-hyp">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Model">Model</span></strong></dt><dd><span id="summary-model">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Output yang diharapkan">Expected outputs</span></strong></dt><dd><span id="summary-outputs">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="File data yang diunggah">Uploaded data file</span></strong></dt><dd><span id="summary-file">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="4"><span data-id="Ubah">Edit</span></button></dd>
<dt><strong><span data-id="Estimasi mulai">Estimated start</span></strong></dt><dd><span id="est-start">-</span></dd>
<dt><strong><span data-id="Estimasi selesai">Estimated delivery</span></strong></dt><dd><span id="est-due">-</span> (<span data-id="sekitar ">about </span><span data-cfg-days>5</span> <span data-id="hari dari mulai (contoh)">days from start (example)</span>)</dd>
<dt><strong><span data-id="Total (contoh)">Total (example)</span></strong></dt><dd><span data-summary-total>Rp1.000.000</span></dd>
<dt><strong><span data-id="Kapasitas">Capacity</span></strong></dt><dd><span class="chip" data-capacity role="status">Slots: check at ordering</span></dd>
</dl>
<label class="check-line"><input type="checkbox" required><span><span data-id="Saya menyetujui syarat dan kebijakan privasi (draf, ditandai demikian di halamannya).">I agree to the terms and privacy policy (drafts, marked as such on their pages).</span></span></label>
<label class="check-line"><input type="checkbox" required><span><span data-id="Saya memahami hasil dilaporkan apa adanya dan hipotesis tidak dijamin didukung.">I understand results are reported as they are and hypotheses are not guaranteed to be supported.</span></span></label>
<label class="check-line"><input type="checkbox" required><span><span data-id="Saya berhak memakai data ini dan responden memberi persetujuan bila diperlukan.">I have the right to use this data and respondents gave consent where required.</span></span></label>
<div class="step-actions"><span></span><button type="submit" class="btn btn-primary"><span data-id="Buat pesanan dan lanjut bayar">Create order and continue to payment</span></button></div>
<p style="margin-top:10px"><span data-id="Slotmu baru terkunci setelah pembayaran terkonfirmasi. Bila slot penuh lebih dulu, kamu ditawari waiting list &mdash; tanpa biaya.">Your slot is reserved only after payment is confirmed. If slots fill first, you are offered the waiting list instead &mdash; no charge.</span></p>
</div>
</form>
</div>
<aside class="order-side">
<div class="summary-box"><span data-total-label><span data-id="Total contoh">Example total</span></span><div class="total" data-total>Rp1.000.000</div>
<ul class="summary-lines">
<li><span><span data-id="Paket">Package</span></span><span data-line-package>Rp1.000.000</span></li>
<li><span><span data-id="Interpretasi">Interpretation</span></span><span data-line-interpretation>Rp0</span></li>
<li><span><span data-id="Express">Express</span></span><span data-line-express>+0%</span></li>
</ul></div>
<div class="card"><h3><span data-id="Butuh bantuan?">Need help?</span></h3><p><span data-id="WhatsApp kami di ">WhatsApp us at </span><span data-cfg="whatsapp">Opens at public launch</span><span data-id=" - pertanyaan pesanan tercepat dengan ID pesananmu, yang muncul setelah Langkah 5."> - order questions are fastest with your order ID, which appears after Step 5.</span></p><p><a href="kontak.html"><span data-id="Semua kontak">All contact options</span></a></p></div>
<div class="notice"><p><span data-id="Demo prototipe: mengirim membuat ID pesanan demo di browser ini dan lanjut ke halaman pembayaran demo. Tidak ada pembayaran yang diproses dan tidak ada data yang meninggalkan perangkatmu.">Prototype demo: submitting creates a demo order ID in this browser and continues to a demo payment page. No payment is processed and no data leaves your device.</span></p></div>
</aside>
</div></div>
</section>
`,
  },
  {
    file: "waiting-list.html",
    titleEn: "Waiting list - Sembery",
    titleId: "Waiting list - Sembery",
    titleText: "Waiting list - Sembery",
    desc: "Join the waiting list free when slots are full. No payment until a slot opens for you.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Waiting list">Waiting list</span></h1>
<div class="split">
<div>
<p class="measure"><span data-id="Slot sedang penuh, jadi kami tidak mengambil pembayaran - siapa pun bisa masuk daftar secara gratis. Saat slot terbuka kami kabari lewat WhatsApp dan email; jendela klaimmu {claim} jam sebelum slot ditawarkan ke orang berikutnya.">Slots are full right now, so we are not taking payment - anyone can join the list free. When a slot opens we message you on WhatsApp and email; your claim window is <span data-cfg-claim>48</span> hours before we offer the slot to the next person.</span></p>
<form id="waiting-form">
<div class="form-grid">
<div class="field"><label for="wl-name"><span data-id="Nama lengkap">Full name</span></label><input type="text" id="wl-name" name="wl-name" required autocomplete="name"></div>
<div class="field"><label for="wl-email"><span data-id="Email">Email</span></label><input type="email" id="wl-email" name="wl-email" required autocomplete="email"></div>
<div class="field"><label for="wl-wa"><span data-id="WhatsApp (aktif)">WhatsApp (active)</span></label><input type="tel" id="wl-wa" name="wl-wa" required autocomplete="tel"></div>
<div class="field"><label for="wl-package"><span data-id="Paket yang kamu tunggu">Package you are waiting for</span></label><select id="wl-package" name="wl-package"><option>Basic</option><option>Advanced</option></select></div>
</div>
<button class="btn btn-primary" type="submit"><span data-id="Masuk waiting list">Join the waiting list</span></button>
</form>
<div class="notice notice-accent" id="waiting-done" hidden style="margin-top:18px"><p><span data-id="Kamu sudah masuk daftar (demo prototipe - tidak ada nomor antrean live karena demo ini tidak punya antrean asli). Di produksi konfirmasimu menyatakan posisi asli dan estimasi mulai paling awal yang asli. Tidak ada pembayaran yang diambil. Untuk keluar daftar, balas pesan konfirmasimu.">You are on the list (prototype demo - no live queue number is shown because this demo has no real queue). In production your confirmation states your real position and the real earliest start estimate. No payment was taken. To leave the list, reply to your confirmation message.</span></p></div>
</div>
<div><div class="artifact-card">
     <div class="artifact-head"><span data-id="Alur antrean adil">Fair queue mechanics</span></div>
     <div class="artifact-row"><span><strong>1.</strong> <span data-id="Masuk daftar gratis">Join list free</span></span><span class="artifact-mono">Rp 0</span></div>
     <div class="artifact-row"><span><strong>2.</strong> <span data-id="Slot terbuka &rarr; notifikasi">Slot opens &rarr; alert</span></span><span class="artifact-mono">WA + Email</span></div>
     <div class="artifact-row"><span><strong>3.</strong> <span data-id="Jendela klaim">Claim window</span></span><span class="artifact-mono"><span data-cfg-claim>48</span>h</span></div>
   </div></div>
</div>
<div class="card" style="margin-top:30px;max-width:680px"><h2><span data-id="Saat daftarnya sendiri penuh">When the list itself is full</span></h2>
<p><span data-id="Tinggalkan emailmu untuk mendapat notifikasi begitu slot reviewer terbuka. Tanpa spam dan tanpa pembayaran di muka.">Leave your email to get notified as soon as a reviewer slot opens. No spam and no upfront payment.</span></p>
<form id="kabari-form"><div class="field"><label for="kabari-email">Email</label><input type="email" id="kabari-email" required placeholder="you@example.com"></div>
<button class="btn btn-secondary" type="submit"><span data-id="Kabari saya">Notify me</span></button>
<p id="kabari-done" hidden style="margin-top:12px"></p></form></div>
</section>
`,
  },
  {
    file: "klaim.html",
    titleEn: "Claim your slot - Sembery",
    titleId: "Klaim slotmu - Sembery",
    titleText: "Claim your slot - Sembery",
    desc: "Confirm a waiting-list slot offer before your claim window expires.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Klaim slotmu">Claim your slot</span></h1>
<div data-state-panel="waiting">
<div class="notice notice-accent"><p><span data-id="Slot sedang ditahan untukmu lewat link ini. Konfirmasi dalam jendela klaimmu untuk mempertahankannya - kami kabari orang berikutnya setelah berakhir.">A slot is being held for you under this link. Confirm within your claim window to keep it - we notify the next person after it expires.</span></p></div>
<div class="card" style="max-width:640px"><h2><span data-id="Penawaran yang direservasi untukmu">Your reserved offer</span></h2>
<p><span data-id="Paket: ">Package: </span><strong>Basic</strong> (<span data-id="contoh">example</span>) · <span data-cfg-price="basic">Rp1.000.000</span></p>
<p><span data-id="Sisa waktu klaim:">Time left to claim:</span></p><p class="countdown" id="claim-countdown" aria-live="polite">--:--</p>
<p><a class="btn btn-primary" href="pesan.html"><span data-id="Lanjut: unggah data dan tinjau">Continue: upload data and review</span></a></p>
<p><span data-id="Melanjutkan membawamu ke unggah data dan tinjau, lalu pembayaran. Slotmu baru terkonfirmasi setelah pembayaran - membagikan link ini berarti membagikan klaimmu.">Continuing takes you through data upload and review, then payment. Your slot is only confirmed after payment - sharing this link shares your claim.</span></p></div>
</div>
<div class="notice" data-state-panel="expired" hidden><h2><span data-id="Waktu klaim habis">Claim time expired</span></h2><p><span data-id="Penahanan link ini sudah berakhir dan slot ditawarkan ke orang berikutnya - tidak ada biaya apa pun. Kamu bisa masuk lagi di urutan belakang waiting list.">The hold on this link has ended and the slot was offered to the next person - nothing was charged. You can rejoin the waiting list at the back of the queue.</span></p><p><a class="btn btn-secondary" href="waiting-list.html"><span data-id="Masuk lagi waiting list">Rejoin the waiting list</span></a></p></div>
<div class="notice" data-state-panel="invalid" hidden><h2><span data-id="Link ini tidak valid">This link is not valid</span></h2><p><span data-id="Link klaim mungkin tersalin salah atau sudah dipakai. Periksa pesan asli dari kami, atau hubungi kami dengan email dan nomor WhatsApp-mu.">The claim link may have been copied incorrectly or already used. Check the original message from us, or contact us with your email and WhatsApp number.</span></p><p><a class="btn btn-secondary" href="kontak.html"><span data-id="Hubungi kami">Contact us</span></a></p></div>
</section>
<aside class="proto-bar">State previews: <a href="klaim.html?state=expired">expired</a> · <a href="klaim.html?state=invalid">invalid</a></aside>
`,
  },
  {
    file: "bayar.html",
    titleEn: "Payment - Sembery",
    titleId: "Pembayaran - Sembery",
    titleText: "Payment - Sembery",
    desc: "Pay for a reserved Sembery slot with live status and clear method instructions.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Pembayaran">Payment</span></h1>
<div data-state-panel="waiting"><div class="split">
<div><div class="card"><h2><span data-id="Ringkasan pesanan">Order summary</span></h2>
<p><span data-id="ID pesanan: ">Order ID: </span><strong data-order-id>SMB-DEMO</strong></p>
<p><span data-id="Paket: ">Package: </span><strong>Basic</strong> · <span data-cfg-price="basic">Rp1.000.000</span> (<span data-id="contoh">example</span>)</p>
<p><span data-id="Demo prototipe: tidak ada pembayaran nyata yang diproses di halaman ini. Selesaikan pembayaran melalui Virtual Account atau QRIS sebelum batas waktu habis untuk mengunci slotmu.">Prototype demo: no real payment is processed on this page. Complete payment via Virtual Account or QRIS before the timer expires to lock in your reviewer slot.</span></p></div>
<div class="circuit-box" style="margin-top:18px"><h3><span data-id="Cara pembayaran nanti">How payment will work</span></h3>
<ul class="check-list">
<li><i data-lucide="check" class="ic " aria-hidden="true"></i><span data-id="Pilih metode aktif dan ikuti instruksinya; untuk transfer manual kamu mendapat nominal unik atau kode referensi dan mengunggah bukti.">Choose an enabled method and follow its instructions; for manual transfer you get a unique amount or reference code and upload proof.</span></li>
<li><i data-lucide="lock" class="ic " aria-hidden="true"></i><span data-id="Pembayaran ditangani penyedia - kami tidak pernah melihat detail kartumu.">Payment is handled by the provider - we never see your card details.</span></li>
<li><i data-lucide="clock" class="ic " aria-hidden="true"></i><span data-id="Slotmu terkonfirmasi hanya setelah pembayaran terkonfirmasi; penahanan singkat mencegah penjualan ganda sementara pembayaran berlangsung.">Your slot is confirmed only after payment is confirmed; a short soft hold prevents double-selling while payment clears.</span></li>
</ul></div></div>
<div><p><span data-id="Timer penahanan (demo):">Soft-hold timer (demo):</span></p><p class="countdown" id="hold-countdown" aria-live="polite">--:--</p>
<p><span data-id="Status diperbarui otomatis di produksi. Waktu konfirmasi transfer manual akan ditampilkan sebelum kamu membayar.">Status refreshes automatically in production. Manual transfer confirmation times will be shown before you pay.</span></p>
</div></div></div>
<div data-state-panel="paid" hidden><div class="notice notice-accent"><h2><span data-id="Pembayaran diterima">Payment received</span></h2><p><span data-id="Status demo prototipe - di produksi halaman ini beralih otomatis ke sini setelah pembayaran terkonfirmasi. ID pesanan: ">Prototype demo state - in production this page redirects here automatically once payment confirms. Order ID: </span><strong data-order-id>SMB-DEMO</strong></p><p><a class="btn btn-primary" href="pesanan.html"><span data-id="Lihat konfirmasimu">See your confirmation</span></a></p></div></div>
<div data-state-panel="expired" hidden><div class="notice"><h2><span data-id="Waktu pembayaran habis">Payment time expired</span></h2><p><span data-id="Penahanan pesanan ini berakhir sebelum pembayaran selesai, jadi tidak ada slot yang direservasi dan tidak ada biaya. Kamu bisa mulai lagi dari waiting list - di depan bila slot tidak terjual, tanpa biaya dalam hal apa pun.">The hold on this order ended before payment completed, so no slot is reserved and nothing was charged. You can start again from the waiting list - at the front if the slot could not be sold, with no charge either way.</span></p><p><a class="btn btn-secondary" href="waiting-list.html"><span data-id="Masuk waiting list">Join the waiting list</span></a></p></div></div>
<div data-state-panel="failed" hidden><div class="notice notice-error"><h2><span data-id="Pembayaran gagal">Payment did not go through</span></h2><p><span data-id="Penyedia melaporkan kegagalan dan tidak ada slot yang direservasi. Coba lagi, atau chat kami di WhatsApp dan kita selesaikan bersama - siapkan ID pesananmu.">The provider reported a failure and no slot is reserved. Try again, or message us on WhatsApp and we will sort it out together - keep your order ID handy.</span></p><p><a class="btn btn-secondary" href="bayar.html"><span data-id="Coba lagi">Try again</span></a> · <a href="kontak.html"><span data-id="Hubungi kami">Contact us</span></a></p></div></div>
<p style="margin-top:20px"><span data-id="Pertanyaan soal pembayaran ini? WhatsApp ">Questions about this payment? WhatsApp </span><span data-cfg="whatsapp">Opens at public launch</span><span data-id=" dengan ID pesananmu, atau pakai "> with your order ID, or use </span><a href="kontak.html"><span data-id="halaman kontak">the contact page</span></a>.</p>
</section>
<aside class="proto-bar">State previews: <a href="bayar.html?state=paid">paid</a> · <a href="bayar.html?state=expired">expired</a> · <a href="bayar.html?state=failed">failed</a></aside>
`,
  },
  {
    file: "pesanan.html",
    titleEn: "Order confirmation - Sembery",
    titleId: "Konfirmasi pesanan - Sembery",
    titleText: "Order confirmation - Sembery",
    desc: "Payment received: your order ID, estimated dates and what happens next.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Pembayaran diterima - terima kasih">Payment received - thank you</span></h1>
<div class="notice notice-accent"><p><span data-id="Konfirmasi demo prototipe (tidak ada pembayaran asli yang diproses). Di produksi halaman ini mengkonfirmasi pesanan berbayarmu dengan tanggal yang dihitung.">Prototype demo confirmation (no real payment was processed). In production this page confirms your paid order with its calculated dates.</span></p></div>
<div class="card" style="max-width:680px"><p><span data-id="ID pesanan: ">Order ID: </span><strong data-order-id>SMB-DEMO</strong> <button type="button" class="btn btn-secondary btn-sm" id="copy-order"><span data-id="Salin">Copy</span></button></p>
<p><span data-id="Estimasi mulai: ">Estimated start: </span><strong id="est-start">-</strong></p>
<p><span data-id="Estimasi selesai: ">Estimated delivery: </span><strong id="est-due">-</strong> <span data-id="(sekitar {days} hari setelah mulai, contoh)">(about <span data-cfg-days>5</span> days after start, example)</span></p></div>
<h2><span data-id="Selanjutnya">What happens next</span></h2>
<ol class="timeline">
<li class="done"><span class="dot">1</span><div><h3><span data-id="Kami memeriksa data dan modelmu">We check your data and model</span></h3><p><span data-id="Template, kelengkapan, dan identifier - masalah dikembalikan dengan jelas sebelum pengolahan.">Template, completeness and identifiers - problems come back to you clearly before processing.</span></p></div></li>
<li class="current"><span class="dot">2</span><div><h3><span data-id="Pengolahan dan review">Processing and review</span></h3><p><span data-id="Pengolahan SmartPLS, lalu review independen. Kamu bisa mengikuti setiap tahap di halaman status.">SmartPLS processing, then independent review. You can follow each stage on the status page.</span></p></div></li>
<li class=""><span class="dot">3</span><div><h3><span data-id="Pengiriman">Delivery</span></h3><p><span data-id="Link unduhan aman yang kedaluwarsa di halaman pesananmu, plus interpretasimu bila dipesan.">Secure expiring download links on your order page, plus your interpretation if ordered.</span></p></div></li>
</ol>
<p><span data-id="Apa pun yang masih kami butuhkan darimu (misalnya perbaikan data) selalu ditampilkan di sini dan dikirim ke WhatsApp dan emailmu dengan ID pesanan.">Anything we still need from you (for example a data fix) will always be shown here and sent to your WhatsApp and email with your order ID.</span></p>
<p><a class="btn btn-primary" href="status.html"><span data-id="Lacak pesananmu">Track your order</span></a> <a class="btn btn-secondary" href="komunitas.html">Discord</a> <a class="btn btn-secondary" href="kontak.html">WhatsApp</a></p>
</section>
`,
  },
  {
    file: "status.html",
    titleEn: "Order status - Sembery",
    titleId: "Status pesanan - Sembery",
    titleText: "Order status - Sembery",
    desc: "Look up your Sembery order by ID and email - no account needed.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Cek status pesananmu">Check your order status</span></h1>
<p class="measure"><span data-id="Tidak perlu akun: ID pesananmu yang sulit ditebak plus email saat memesan. Pencarian dibatasi dan kombinasi salah mendapat error generik.">No account needed: your non-guessable order ID plus the email you ordered with. Lookups are rate-limited and wrong combinations get a generic error.</span></p>
<form id="status-form" style="max-width:560px">
<div class="field"><label for="status-id"><span data-id="ID pesanan">Order ID</span></label><input type="text" id="status-id" name="status-id" required placeholder="SMB-XXXXXX"></div>
<div class="field"><label for="status-email"><span data-id="Email saat memesan">Email used at checkout</span></label><input type="email" id="status-email" name="status-email" required autocomplete="email"></div>
<button class="btn btn-primary" type="submit"><span data-id="Lihat status">Look up status</span></button>
<div class="notice notice-error" id="status-error" hidden style="margin-top:16px"><p><span data-id="Kami tidak bisa mencocokkan kombinasi ID pesanan dan email itu. Periksa keduanya dan coba lagi - ID pesanan diawali SMB-.">We could not match that order ID and email combination. Check both and try again - order IDs start with SMB-.</span></p></div>
</form>
<div id="status-result" hidden style="margin-top:30px">
<h2><span data-id="Pesanan ">Order </span><span data-order-id>SMB-DEMO</span></h2>
<div data-status-panel="progress"><ol class="timeline"><li class="done"><span class="dot">1</span><div><h3><span data-id="Terbayar">Paid</span></h3></div></li>
<li class="current"><span class="dot">2</span><div><h3><span data-id="Diproses">In progress</span></h3></div></li>
<li class=""><span class="dot">3</span><div><h3><span data-id="Direview">In review</span></h3></div></li>
<li class=""><span class="dot">4</span><div><h3><span data-id="Revisi">Revise</span></h3></div></li>
<li class=""><span class="dot">5</span><div><h3><span data-id="Terkirim">Delivered</span></h3></div></li></ol><p><span data-id="Estimasi selesai: ">Estimated delivery: </span><strong id="est-due">-</strong> (<span data-id="sekitar {days} hari dari mulai, contoh">about <span data-cfg-days>5</span> days from start, example</span>)</p></div>
<div data-status-panel="delivered" hidden><ol class="timeline"><li class="done"><span class="dot">1</span><div><h3><span data-id="Terbayar">Paid</span></h3></div></li>
<li class="done"><span class="dot">2</span><div><h3><span data-id="Diproses">In progress</span></h3></div></li>
<li class="done"><span class="dot">3</span><div><h3><span data-id="Direview">In review</span></h3></div></li>
<li class="done"><span class="dot">4</span><div><h3><span data-id="Revisi">Revise</span></h3></div></li>
<li class="current"><span class="dot">5</span><div><h3><span data-id="Terkirim">Delivered</span></h3></div></li></ol><div class="notice notice-accent"><p><span data-id="Terkirim. Link unduhanmu aman dan kedaluwarsa (demo prototipe - link aktif di produksi).">Delivered. Your download links are secure and expire (prototype demo - links activate in production).</span></p><p><a class="btn btn-secondary" href="#" aria-disabled="true"><span data-id="Unduh hasil (demo)">Download results (demo)</span></a></p></div><form id="revision-form"><div class="field"><label for="rev-text"><span data-id="Minta revisi (dalam batas yang termasuk)">Request a revision (within the included limit)</span></label><textarea id="rev-text" name="rev-text" required></textarea></div><button class="btn btn-secondary" type="submit"><span data-id="Kirim permintaan revisi">Send revision request</span></button><p class="notice notice-accent" id="revision-done" hidden style="margin-top:14px"><span data-id="Permintaan revisi diterima. Kami akan meninjau catatanmu sesuai cakupan awal dan memperbarui halaman ini setelah file revisi siap.">Revision request received. We will review your notes against your original scope and update this tracker once revised files are ready.</span></p></form></div>
<div data-status-panel="late" hidden><ol class="timeline"><li class="done"><span class="dot">1</span><div><h3><span data-id="Terbayar">Paid</span></h3></div></li>
<li class="current"><span class="dot">2</span><div><h3><span data-id="Diproses">In progress</span></h3></div></li>
<li class=""><span class="dot">3</span><div><h3><span data-id="Direview">In review</span></h3></div></li>
<li class=""><span class="dot">4</span><div><h3><span data-id="Revisi">Revise</span></h3></div></li>
<li class=""><span class="dot">5</span><div><h3><span data-id="Terkirim">Delivered</span></h3></div></li></ol><div class="notice notice-error"><p><strong><span data-id="Pesanan ini terlambat.">This order is running late.</span></strong> <span data-id="Menurut kebijakan keterlambatan kamu berhak atas kompensasi terbit untuk keterlambatan ini - lihat halaman kebijakan untuk tingkatannya (pengembalian dana penuh bila terlambat lebih dari 48 jam; kredit 50% bila terlambat 24-48 jam) dan cara klaim.">Under the lateness policy you are entitled to the published compensation for this delay - see the policy page for tiers (full refund if missed by more than 48 hours; 50% credit if missed by 24-48 hours) and how to claim.</span> <a href="kebijakan.html"><span data-id="Kebijakan keterlambatan dan refund">Lateness and refund policy</span></a></p></div></div>
<div data-status-panel="revision" hidden><ol class="timeline"><li class="done"><span class="dot">1</span><div><h3><span data-id="Terbayar">Paid</span></h3></div></li>
<li class="done"><span class="dot">2</span><div><h3><span data-id="Diproses">In progress</span></h3></div></li>
<li class="done"><span class="dot">3</span><div><h3><span data-id="Direview">In review</span></h3></div></li>
<li class="current"><span class="dot">4</span><div><h3><span data-id="Revisi">Revise</span></h3></div></li>
<li class=""><span class="dot">5</span><div><h3><span data-id="Terkirim">Delivered</span></h3></div></li></ol><p><span data-id="Revisi berjalan: kami memeriksa ulang pengolahan terhadap brief awalmu. Estimasi baru: sekitar {days} hari (contoh).">Revision in progress: we are re-checking the processing against your original brief. New estimate: about <span data-cfg-days>5</span> days (example).</span></p></div>
</div>
</section>
<aside class="proto-bar">State previews: <a href="status.html?state=delivered">delivered</a> · <a href="status.html?state=late">late</a> · <a href="status.html?state=revision">revision</a></aside>
`,
  },
  {
    file: "resources.html",
    titleEn: "Free resources and data template - Sembery",
    titleId: "Sumber daya gratis dan template data - Sembery",
    titleText: "Free resources and data template - Sembery",
    desc: "The Sembery data template for orders, plus phase-2 learning resources when they are ready.",
    main: `
<section class="wrap section-tight">
<h1><span data-id="Sumber daya gratis">Free resources</span></h1>
<p class="lede measure"><span data-id="Fase 1 adalah satu hal yang benar-benar dibutuhkan pesananmu: template data Sembery. Perpustakaan yang lebih luas - panduan membaca PLS-SEM, kalkulator ukuran sampel, dan dataset latihan - adalah fase 2 dan sengaja tidak didaftarkan sampai benar-benar ada.">Phase 1 is the one thing your order actually needs: the Sembery data template. The wider library - a PLS-SEM reading guide, a sample-size calculator and a practice dataset - is phase 2 and is intentionally not listed until it exists.</span></p>
<div class="card" id="template" style="max-width:720px">
<h2><span data-id="Template data Sembery (struktur Excel/CSV)">Sembery data template (Excel/CSV structure)</span></h2>
<p><span data-id="Satu baris per responden, satu kolom per indikator, baris header di atas, dan tanpa nama atau identitas di mana pun di sheet. Ganti nama kolom sesuai konstrukmu: KL = kualitas layanan, KP = kepuasan, LO = loyalitas pada contoh awal ini - hapus baris EXAMPLE sebelum kamu mengumpulkan data.">One row per respondent, one column per indicator, a header row on top, and no names or identities anywhere in the sheet. Rename the columns to your own constructs: KL = service quality, KP = satisfaction, LO = loyalty in this starter example - delete the EXAMPLE rows before you collect.</span></p>
<p><a class="btn btn-primary" href="assets/data-template.csv" download><i data-lucide="download" class="ic " aria-hidden="true"></i> <span data-id="Unduh template (.csv)">Download template (.csv)</span></a></p>
<p><span data-id="Format pesanan yang diterima adalah .xlsx dan .csv. Langkah unggah menampilkan batas ukuran file saat ini.">Accepted order formats are .xlsx and .csv. The upload step shows the current file size limit.</span></p>
</div>
<div class="empty" style="margin-top:26px;max-width:720px"><h2><span data-id="Segera di fase 2">Coming in phase 2</span></h2>
<p><span data-id="Panduan membaca, kalkulator ukuran sampel, dan dataset latihan - materi asli Sembery, diterbitkan hanya bila selesai. Tidak akan pernah ada konten soal mengakali cek plagiarisme di sini.">Reading guide, sample-size calculator and practice dataset - original Sembery materials, published only when finished. Nothing about evading plagiarism checks will ever appear here.</span></p></div>
<!-- SHOW-WHEN-READY: resource grid (title, description, format, size, download) with clear hierarchy, one entry per finished original resource. -->
</section>
`,
  },
  {
    file: "syarat.html",
    titleEn: "Terms and conditions (draft) - Sembery",
    titleId: "Syarat dan ketentuan (draf) - Sembery",
    titleText: "Terms and conditions (draft) - Sembery",
    desc: "Draft terms: scope of service, the results-reporting clause, responsibilities, payment, revisions and liability.",
    main: `
<section class="wrap section-tight"><div class="prose">
<h1><span data-id="Syarat dan ketentuan">Terms and conditions</span></h1>
<p><span class="draft-banner"><i data-lucide="file-text" class="ic " aria-hidden="true"></i> <span data-id="DRAF - sedang disiapkan dan ditinjau; bukan teks hukum final.">DRAFT - being prepared and reviewed; not final legal text.</span></span></p>
<h2><span data-id="Lingkup layanan">Scope of service</span></h2><p><span data-id="Sembery mengolah dataset dan model penelitian yang kamu kirim di SmartPLS (PLS-SEM), mereview outputnya, dan mengirimkan hasil olahan - opsional dengan interpretasi tertulis. Software SmartPLS sendiri tidak pernah dijual atau dialihkan. Ini layanan analisis, bukan layanan penulisan: skripsimu tetap milikmu.">Sembery processes a dataset and research model you submit in SmartPLS (PLS-SEM), reviews the output, and delivers processed results - optionally with a written interpretation. The SmartPLS software itself is never sold or transferred. This is an analysis service, not a writing service: your thesis remains yours.</span></p>
<h2><span data-id="Yang kami lakukan dan tidak lakukan">What we do and do not do</span></h2>
<ul><li><span data-id="Kami tidak mengumpulkan responden atau data untukmu.">We do not collect your respondents or data for you.</span></li><li><span data-id="Kami tidak menulis, menulis ulang, atau mengargumenkan bab skripsimu.">We do not write, rewrite or argue your thesis chapters.</span></li><li><span data-id="Kami tidak mengubah data, membuang responden yang merepotkan, atau menyetel model demi menghasilkan signifikansi.">We do not alter data, drop inconvenient respondents, or tune a model to manufacture significance.</span></li><li><span data-id="Kami tidak menjamin hipotesis apa pun akan didukung.">We do not guarantee that any hypothesis will be supported.</span></li></ul>
<h2><span data-id="Klausul pelaporan hasil">Results reporting</span></h2><p><span data-id="Hasil dilaporkan apa adanya. Hipotesis yang dilaporkan tidak didukung tetap dihitung sebagai selesai. Bila model atau data bermasalah validitasnya, kami melaporkannya dengan jelas dalam deliverable.">Results are reported as they are. A hypothesis reported as not supported still counts as delivered. If the model or data have validity problems, we report that plainly in the deliverables.</span></p>
<h2><span data-id="Tanggung jawabmu">Your responsibilities</span></h2><p><span data-id="Kamu mengkonfirmasi berhak memakai data itu, responden memberi persetujuan bila diperlukan, dan file tidak berisi nama atau identitas responden. Kamu bertanggung jawab atas keakuratan struktur model dan hipotesis yang kamu kirim.">You confirm you have the right to use the data, that respondents consented where required, and that the file contains no respondent names or identities. You are responsible for the accuracy of the model structure and hypotheses you submit.</span></p>
<h2><span data-id="Pesanan, pembayaran, dan slot">Orders, payment and slots</span></h2><p><span data-id="Slot direservasi hanya setelah pembayaran terkonfirmasi; tidak ada pembayaran saat kamu baru di waiting list. Kapasitas diperiksa ulang sebelum pembayaran selesai, dan bila slot terisi di antaranya pesananmu pindah ke waiting list tanpa biaya.">A slot is reserved only after payment is confirmed; no payment is taken while you are only on the waiting list. Capacity is re-checked before payment completes, and if slots filled in the meantime your order moves to the waiting list with no charge.</span></p>
<h2><span data-id="Waktu pengerjaan dan revisi">Turnaround and revisions</span></h2><p><span data-id="Waktu pengerjaan standar sekitar 5 hari (contoh). Jam mulai hanya saat pembayaran terkonfirmasi DAN form pesanan lengkap. Revisi yang termasuk: 1 revisi yang selaras dengan cakupan awal, dalam 7 hari setelah pengiriman. Data baru atau model berubah adalah pesanan baru.">Standard turnaround is about 5 days (example). The clock starts only when payment is confirmed AND the order form is complete. Included revisions: 1 scope-aligned revision within 7 days of delivery. New data or a changed model is a new order.</span></p>
<h2><span data-id="Kekayaan intelektual dan tanggung jawab">Intellectual property and liability</span></h2><p><span data-id="Bergantung deliverable, output olahan dan interpretasi apa pun disediakan untuk dipakai dalam pelaporan skripsi/penelitianmu sendiri. Tanggung jawab kami terbatas pada nilai pesanan; kami tidak bertanggung jawab atas hasil akademik, keputusan pembimbing, atau konsekuensi hasil di luar layanan yang dijelaskan di sini.">Depending on the deliverables, the processed output and any interpretation are provided for use in your own thesis/research reporting. Our liability is limited to the order value; we are not liable for academic outcomes, supervisor decisions, or results consequences beyond the service described here.</span></p>
<h2><span data-id="Perubahan dan kontak">Changes and contact</span></h2><p><span data-id="Syarat diperbarui secara terbuka di halaman ini dengan status draf/final baru; pesanan yang sudah dibayar mengikuti syarat saat pembayaran. Pertanyaan: lihat halaman kontak dengan ID pesananmu.">Terms are updated openly on this page with a new draft/final status; orders already paid follow the terms at payment. Questions: see the contact page with your order ID.</span></p>
</div></section>
`,
  },
  {
    file: "privasi.html",
    titleEn: "Privacy policy (draft) - Sembery",
    titleId: "Kebijakan privasi (draf) - Sembery",
    titleText: "Privacy policy (draft) - Sembery",
    desc: "Draft privacy policy under UU 27/2022: collection, storage, access, retention, deletion and your rights.",
    main: `
<section class="wrap section-tight"><div class="prose">
<h1><span data-id="Kebijakan privasi">Privacy policy</span></h1>
<p><span class="draft-banner"><i data-lucide="file-text" class="ic " aria-hidden="true"></i> <span data-id="DRAF - sedang disiapkan dan ditinjau; bukan teks hukum final.">DRAFT - being prepared and reviewed; not final legal text.</span></span></p>
<h2><span data-id="Apa yang kami kumpulkan dan kenapa">What we collect and why</span></h2><p><span data-id="Hanya yang dibutuhkan pesanan: nama, email, dan nomor WhatsApp aktifmu; universitas dan program studi; brief penelitian dan dataset yang diunggah; serta catatan pesanan/pembayaran. Kami tidak meminta identitas responden - filemu tidak boleh berisi satu pun.">Only what an order needs: your name, email and active WhatsApp number; university and study programme; your research brief and uploaded dataset; and order/payment records. We do not ask for respondent identities - your file must contain none.</span></p>
<h2><span data-id="Dasar hukum">Legal basis</span></h2><p><span data-id="Kami memproses data pribadi dengan persetujuanmu, sesuai Undang-Undang Pelindungan Data Pribadi Indonesia UU 27/2022, dan hanya untuk tujuan yang dinyatakan di sini. Bila ada dasar yang kurang untuk sesuatu, kami bertanya dulu.">We process personal data with your consent, in line with Indonesia Personal Data Protection Law UU 27/2022, and only for the purposes stated here. If a basis is missing for anything, we ask first.</span></p>
<h2><span data-id="Di mana disimpan dan siapa yang melihat">Where it is stored and who sees it</span></h2><p><span data-id="Data pesanan disimpan di sistem operasional kami (termasuk workspace Notion Orders untuk menjalankan pesanan) dan hanya dilihat oleh yang mengolah dan mereview pesananmu. Dataset tidak pernah lewat Discord. Detail kartu pembayaran, bila pembayaran lewat penyedia, ditangani penyedia itu - kami tidak pernah melihatnya.">Order data is held in our operational systems (including the Notion Orders workspace used to run orders) and seen only by the people processing and reviewing your order. Datasets never go through Discord. Payment card details, when payments run through a provider, are handled by that provider - we never see them.</span></p>
<h2><span data-id="Retensi dan penghapusan">Retention and deletion</span></h2>
<p><span data-id="Periode retensi: ">Retention period: </span><span data-cfg="retention">Deleted 30 days after final delivery, or immediately upon request</span><span data-id=" (lihat kebijakan privasi). Setelah periode itu, file pesanan dihapus; penghapusan lebih awal tersedia atas permintaan (lihat hakmu di bawah). Data draf pesanan yang tertinggal di browsermu (prototipe) tidak pernah sampai ke kami."> (see the privacy policy). After that period, order files are deleted; deleting sooner is available on request (see your rights below). Draft order data left in your browser (prototype) never reaches us.</span></p>
<ul><li><span data-id="Langkah 1 - Chat kami dengan ID pesananmu.">Step 1 - Message us with your order ID.</span></li><li><span data-id="Langkah 2 - Kami mengkonfirmasi identitas terhadap email/WhatsApp pesanan.">Step 2 - We confirm identity against the order email/WhatsApp.</span></li><li><span data-id="Langkah 3 - File dihapus dan penghapusan dikonfirmasi kepadamu.">Step 3 - Files are deleted and the deletion is confirmed to you.</span></li></ul>
<h2><span data-id="Hakmu">Your rights</span></h2><p><span data-id="Kamu bisa menanyakan apa yang kami simpan tentangmu, memperbaikinya, atau meminta penghapusan, dan menarik persetujuan untuk pengolahan berikutnya. Hubungi kami dengan ID pesananmu dan kami akan menangani permintaan sesuai tenggat UU 27/2022 setelah diterbitkan.">You may ask what we hold about you, correct it, or request deletion, and withdraw consent for future processing. Contact us with your order ID and we will handle the request under UU 27/2022 timelines once published.</span></p>
<h2><span data-id="Cookie dan analitik">Cookies and analytics</span></h2><p><span data-id="Kami hanya memakai analitik yang menghormati privasi dan tanpa tracker iklan; pemberitahuan cookie akan ditambahkan sebelum peluncuran bila ada penyimpanan di luar preferensi esensial (seperti pilihan bahasamu).">We use only privacy-respecting analytics and no advertising trackers; a cookie notice will be added before launch if any storage beyond essential preferences (like your language choice) is used.</span></p>
<h2><span data-id="Kontak">Contact</span></h2><p><span data-id="Pertanyaan privasi ke email halaman kontak (diterbitkan dari satu config). Sertakan ID pesanan bila relevan.">Privacy questions go to the contact page email (published from the single config). Include your order ID where relevant.</span></p>
</div></section>
`,
  },
  {
    file: "kebijakan.html",
    titleEn: "Lateness and refund policy (draft) - Sembery",
    titleId: "Kebijakan keterlambatan dan refund (draf) - Sembery",
    titleText: "Lateness and refund policy (draft) - Sembery",
    desc: "Draft policy: how lateness is measured, compensation tiers, refund conditions and how to claim.",
    main: `
<section class="wrap section-tight"><div class="prose">
<h1><span data-id="Kebijakan keterlambatan dan refund">Lateness and refund policy</span></h1>
<p><span class="draft-banner"><i data-lucide="file-text" class="ic " aria-hidden="true"></i> <span data-id="DRAF - sedang disiapkan dan ditinjau; bukan teks hukum final.">DRAFT - being prepared and reviewed; not final legal text.</span></span></p>
<h2><span data-id="Cara keterlambatan diukur">How lateness is measured</span></h2><p><span data-id="Jam mulai hanya saat pembayaran terkonfirmasi DAN form pesananmu lengkap. Pengiriman terlambat bila tanggal terkirim melewati estimasi selesai di konfirmasimu. Waktu waiting list sebelum pembayaran tidak pernah dihitung keterlambatan.">The clock starts only when payment is confirmed AND your order form is complete. Delivery is late when the delivered date passes the estimated delivery date shown on your confirmation. Waiting-list time before payment never counts as lateness.</span></p>
<h2><span data-id="Tingkat kompensasi">Compensation tiers</span></h2>
<p><span data-id="Tingkatan kompensasi: pengembalian dana penuh jika terlambat &gt;48 jam; kredit 50% jika terlambat 24&ndash;48 jam. Prinsipnya tetap: Jika pengiriman melewati tenggat yang dijanjikan, kamu berhak atas kompensasi yang jelas sesuai ketentuan berikut.">Compensation tiers: full refund if missed by &gt;48h; 50% credit if missed by 24&ndash;48h. If we miss the date your confirmation promised, you are entitled to clear compensation under the terms below.</span></p>
<h2><span data-id="Refund">Refunds</span></h2>
<ul><li><span data-id="Sebelum pengolahan dimulai: refund penuh atas yang dibayar, dikurangi hanya biaya penyedia yang tidak kembali dan diungkapkan saat pembayaran.">Before processing starts: full refund of the amount paid, minus only any non-recoverable provider fee disclosed at payment.</span></li><li><span data-id="Setelah pengolahan dimulai: refund mengikuti berapa banyak layanan yang sudah selesai, sesuai tingkat terbit setelah ditetapkan.">After processing starts: refund follows how much of the service was completed, under the published tiers once set.</span></li><li><span data-id="Bila datamu tidak bisa dipakai untuk pengolahan yang diminta (misalnya file tidak terbaca setelah diberi kesempatan perbaikan): refund sesuai tingkat yang sama, dengan alasan yang dijelaskan.">If your data is unusable for the requested processing (for example a file that cannot be read after a fix chance): refund under the same tiers, with the reason explained.</span></li><li><span data-id="Hipotesis tidak didukung bukan alasan refund - hasil yang dilaporkan jujur adalah layanan yang terkirim.">Not-supported hypotheses are not a refund ground - honestly reported results are the service delivered.</span></li></ul>
<h2><span data-id="Cara klaim">How to claim</span></h2><p><span data-id="Chat kami di WhatsApp atau email dengan ID pesananmu dan kejadiannya. Kami mengkonfirmasi terhadap timeline pesanan dan menerapkan kebijakan secara terbuka dalam balasan. Pembayaran untuk masuk waiting list tidak pernah diambil, jadi tidak ada yang direfund pada tahap itu.">Message us on WhatsApp or email with your order ID and what happened. We confirm against the order timeline and apply the policy openly in reply. Payment for waiting-list joins is never taken, so there is nothing to refund at that stage.</span></p>
</div></section>
`,
  },
  {
    file: "404.html",
    titleEn: "Page not found - Sembery",
    titleId: "Halaman tidak ditemukan - Sembery",
    titleText: "Page not found - Sembery",
    desc: "That page does not exist. Head home, check your order status, or contact us on WhatsApp.",
    main: `
<section class="wrap section-tight"><div style="max-width:640px">

<div data-state-panel="waiting"><h1><span data-id="Halaman ini tersesat">This page wandered off</span></h1><p class="measure"><span data-id="Alamatnya tidak cocok dengan apa pun yang kami terbitkan. Periksa linknya, atau pulang ke beranda - status pesanan dan halaman kontak satu klik saja.">The address does not match anything we publish. Check the link, or head home - your order status and the contact page are one click away.</span></p></div>
<div data-state-panel="order" hidden><h2 class="h1"><span data-id="Pesanan tidak ditemukan">Order not found</span></h2><p class="measure"><span data-id="Kami tidak menemukan pesanan untuk ID itu. Periksa ID di pesan konfirmasimu (diawali SMB-), atau hubungi kami dengan email saat memesan.">We could not find an order for that ID. Check the ID in your confirmation message (it starts with SMB-), or contact us with your checkout email.</span></p></div>
<div data-state-panel="expired" hidden><h2 class="h1"><span data-id="Link ini sudah kedaluwarsa">This link has expired</span></h2><p class="measure"><span data-id="Link aman (unduhan, klaim) memang kedaluwarsa. Minta yang baru dari halaman status pesananmu atau chat kami dengan ID pesananmu.">Secure links (downloads, claims) expire by design. Request a fresh one from your order status page or message us with your order ID.</span></p></div>
<div data-state-panel="invalid" hidden><h2 class="h1"><span data-id="Link ini tidak valid">This link is not valid</span></h2><p class="measure"><span data-id="Link mungkin tersalin salah atau sudah dipakai. Buka pesan asli dari kami, atau hubungi kami dan kami kirim ulang yang benar.">The link may have been copied incorrectly or already used. Open the original message from us, or contact us and we will re-send the right one.</span></p></div>
<div data-state-panel="maintenance" hidden><h2 class="h1"><span data-id="Pemeliharaan terjadwal">Scheduled maintenance</span></h2><p class="measure"><span data-id="Sembery sedang offline sebentar untuk pemeliharaan. Pesanan dan slot tidak terpengaruh - tidak ada biaya atau kehilangan. Silakan coba lagi sebentar lagi.">Sembery is briefly offline for maintenance. Orders and slots are unaffected - nothing is charged or lost. Please try again shortly.</span></p></div>
<div data-state-panel="error" hidden><h2 class="h1"><span data-id="Ada kesalahan di sisi kami">Something went wrong on our side</span></h2><p class="measure"><span data-id="Maaf - itu kesalahan kami. Coba lagi sebentar, atau chat kami tentang yang sedang kamu lakukan dan ID pesananmu bila ada.">Sorry - that one is on us. Try again in a moment, or message us with what you were doing and your order ID if you have one.</span></p></div>
<p style="margin-top:20px"><a class="btn btn-primary" href="index.html"><span data-id="Ke beranda">Go home</span></a> <a class="btn btn-secondary" href="status.html"><span data-id="Cek status pesanan">Check order status</span></a> <a class="btn btn-secondary" href="kontak.html">WhatsApp</a></p>

</div></section>
<aside class="proto-bar"><p><span data-id="Pratinjau prototipe: ">Prototype previews: </span><a href="404.html">404</a> · <a href="404.html?state=order">order</a> · <a href="404.html?state=expired">expired</a> · <a href="404.html?state=invalid">invalid</a> · <a href="404.html?state=maintenance">maintenance</a> · <a href="404.html?state=error">error</a></p></aside>
`,
  },
];

function renderPage(p) {
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title data-title-en="${p.titleEn}" data-title-id="${p.titleId}">${p.titleText}</title>
<meta name="description" content="${p.desc}">
<meta name="theme-color" content="#06080C">
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns=%27http://www.w3.org/2000/svg%27 viewBox=%270 0 32 32%3E%3Ccircle cx=%2716%27 cy=%2716%27 r=%2711%27 fill=%27%23B8FF3B%27 stroke=%27%2306080C%27 stroke-width=%272.5%27/%3E%3C/svg%3E">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:wght@600;700&family=IBM+Plex+Mono:wght@400;500;600&family=IBM+Plex+Sans:wght@400;500;600&family=Instrument+Serif:ital@0;1&display=swap" rel="stylesheet">
<link rel="stylesheet" href="assets/tokens.css">
<link rel="stylesheet" href="assets/site.css">
</head>
<body>
<a class="skip" href="#main"><span data-id="Lewati ke konten">Skip to content</span></a>

${header(p.file)}
<main id="main">
${p.main}
</main>

${FOOTER}

${p.main.includes("data-lucide") ? '<script src="https://unpkg.com/lucide@latest"></script>\n' : ""}
<script src="assets/config.js"></script>
<script src="assets/site.js" defer></script>
</body>
</html>
`;
}

for (const p of PAGES) {
  writeFileSync(join(ROOT, p.file), renderPage(p), "utf8");
}
console.log("Built " + PAGES.length + " pages: " + PAGES.map((p) => p.file).join(", "));

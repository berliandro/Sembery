import { T, ic, page, doodleArt, circuitArt } from "./site-lib.mjs";
import { writeFileSync } from "node:fs";
const NL = String.fromCharCode(10);
const J = function (a) { return a.join(NL); };
function w(name, html) { writeFileSync(name, html); console.log("wrote " + name); }
function draftBanner() {
  return '<p><span class="draft-banner">' + ic("file") + " " + T("DRAFT - being prepared and reviewed; not final legal text.", "DRAF - sedang disiapkan dan ditinjau; bukan teks hukum final.") + "</span></p>";
}
function sec(enH, idH, enB, idB) {
  return "<h2 data-reveal>" + T(enH, idH) + "</h2><p>" + T(enB, idB) + "</p>";
}
function bullets(items) {
  return "<ul>" + items.map(function (it) { return "<li>" + T(it[0], it[1]) + "</li>"; }).join("") + "</ul>";
}

// ---------- RESOURCES ----------
writeFileSync("assets/data-template.csv",
  "respondent_id,KL1,KL2,KL3,KL4,KP1,KP2,KP3,KP4,LO1,LO2,LO3,LO4" + NL +
  "EXAMPLE-1,0,0,0,0,0,0,0,0,0,0,0,0" + NL +
  "EXAMPLE-2,0,0,0,0,0,0,0,0,0,0,0,0" + NL);
const resourcesBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Free resources", "Sumber daya gratis") + "</h1>",
'<p class="lede measure">' + T("Phase 1 is the one thing your order actually needs: the Sembery data template. The wider library - a PLS-SEM reading guide, a sample-size calculator and a practice dataset - is phase 2 and is intentionally not listed until it exists.", "Fase 1 adalah satu hal yang benar-benar dibutuhkan pesananmu: template data Sembery. Perpustakaan yang lebih luas - panduan membaca PLS-SEM, kalkulator ukuran sampel, dan dataset latihan - adalah fase 2 dan sengaja tidak didaftarkan sampai benar-benar ada.") + "</p>",
'<div class="card" data-reveal id="template" style="max-width:720px">',
"<h2 data-reveal>" + T("Sembery data template (Excel/CSV structure)", "Template data Sembery (struktur Excel/CSV)") + "</h2>",
"<p>" + T("One row per respondent, one column per indicator, a header row on top, and no names or identities anywhere in the sheet. Rename the columns to your own constructs: KL = service quality, KP = satisfaction, LO = loyalty in this starter example - delete the EXAMPLE rows before you collect.", "Satu baris per responden, satu kolom per indikator, baris header di atas, dan tanpa nama atau identitas di mana pun di sheet. Ganti nama kolom sesuai konstrukmu: KL = kualitas layanan, KP = kepuasan, LO = loyalitas pada contoh awal ini - hapus baris EXAMPLE sebelum kamu mengumpulkan data.") + "</p>",
'<p><a class="btn btn-primary" href="assets/data-template.csv" download>' + ic("download") + " " + T("Download template (.csv)", "Unduh template (.csv)") + "</a></p>",
"<p>" + T("Accepted order formats are .xlsx and .csv (other formats OPEN). The upload step shows the current size limit from config.", "Format pesanan yang diterima adalah .xlsx dan .csv (format lain OPEN). Langkah unggah menampilkan batas ukuran saat ini dari config.") + "</p>",
"</div>",
'<div class="empty" data-reveal style="margin-top:26px;max-width:720px">' + doodleArt() +
"<h2 data-reveal>" + T("Coming in phase 2", "Segera di fase 2") + "</h2>",
"<p>" + T("Reading guide, sample-size calculator and practice dataset - original Sembery materials, published only when finished. Nothing about evading plagiarism checks will ever appear here.", "Panduan membaca, kalkulator ukuran sampel, dan dataset latihan - materi asli Sembery, diterbitkan hanya bila selesai. Tidak akan pernah ada konten soal mengakali cek plagiarisme di sini.") + "</p></div>",
"<!-- SHOW-WHEN-READY: resource grid (title, description, format, size, download) with clear hierarchy, one entry per finished original resource. -->",
"</section>"
]);
w("resources.html", page({ active: "resources.html", titleEn: "Free resources and data template - Sembery", titleId: "Sumber daya gratis dan template data - Sembery", descEn: "The Sembery data template for orders, plus phase-2 learning resources when they are ready.", body: resourcesBody }));

// ---------- SYARAT ----------
const syaratBody = J([
'<section class="wrap section-tight"><div class="prose">',
"<h1 data-reveal>" + T("Terms and conditions", "Syarat dan ketentuan") + "</h1>",
draftBanner(),
sec("Scope of service", "Lingkup layanan", "Sembery processes a dataset and research model you submit in SmartPLS (PLS-SEM), reviews the output, and delivers processed results - optionally with a written interpretation. The SmartPLS software itself is never sold or transferred. This is an analysis service, not a writing service: your thesis remains yours.", "Sembery mengolah dataset dan model penelitian yang kamu kirim di SmartPLS (PLS-SEM), mereview outputnya, dan mengirimkan hasil olahan - opsional dengan interpretasi tertulis. Software SmartPLS sendiri tidak pernah dijual atau dialihkan. Ini layanan analisis, bukan layanan penulisan: skripsimu tetap milikmu."),
"<h2 data-reveal>" + T("What we do and do not do", "Yang kami lakukan dan tidak lakukan") + "</h2>",
bullets([
["We do not collect your respondents or data for you.", "Kami tidak mengumpulkan responden atau data untukmu."],
["We do not write, rewrite or argue your thesis chapters.", "Kami tidak menulis, menulis ulang, atau mengargumenkan bab skripsimu."],
["We do not alter data, drop inconvenient respondents, or tune a model to manufacture significance.", "Kami tidak mengubah data, membuang responden yang merepotkan, atau menyetel model demi menghasilkan signifikansi."],
["We do not guarantee that any hypothesis will be supported.", "Kami tidak menjamin hipotesis apa pun akan didukung."],
]),
sec("Honest-results clause", "Klausul hasil jujur", "Results are reported as they are. A hypothesis reported as not supported still counts as delivered. If the model or data have validity problems, we report that plainly - that honesty is the service you are buying.", "Hasil dilaporkan apa adanya. Hipotesis yang dilaporkan tidak didukung tetap dihitung sebagai selesai. Bila model atau data bermasalah validitasnya, kami melaporkannya dengan jelas - kejujuran itulah layanan yang kamu beli."),
sec("Your responsibilities", "Tanggung jawabmu", "You confirm you have the right to use the data, that respondents consented where required, and that the file contains no respondent names or identities. You are responsible for the accuracy of the model structure and hypotheses you submit.", "Kamu mengkonfirmasi berhak memakai data itu, responden memberi persetujuan bila diperlukan, dan file tidak berisi nama atau identitas responden. Kamu bertanggung jawab atas keakuratan struktur model dan hipotesis yang kamu kirim."),
sec("Orders, payment and slots", "Pesanan, pembayaran, dan slot", "A slot is reserved only after payment is confirmed; no payment is taken while you are only on the waiting list. Capacity is re-checked before payment completes, and if slots filled in the meantime your order moves to the waiting list with no charge.", "Slot direservasi hanya setelah pembayaran terkonfirmasi; tidak ada pembayaran saat kamu baru di waiting list. Kapasitas diperiksa ulang sebelum pembayaran selesai, dan bila slot terisi di antaranya pesananmu pindah ke waiting list tanpa biaya."),
sec("Turnaround and revisions", "Waktu pengerjaan dan revisi", "Standard turnaround is about 5 days in the current example config (working-versus-calendar basis OPEN). The clock starts only when payment is confirmed AND the order form is complete. Included revisions: {{REVISION_LIMIT}} (OPEN). New data or a changed model is a new order.", "Waktu pengerjaan standar sekitar 5 hari pada config contoh saat ini (dasar hari kerja vs kalender OPEN). Jam mulai hanya saat pembayaran terkonfirmasi DAN form pesanan lengkap. Revisi yang termasuk: {{REVISION_LIMIT}} (OPEN). Data baru atau model berubah adalah pesanan baru."),
sec("Intellectual property and liability", "Kekayaan intelektual dan tanggung jawab", "Depending on the deliverables, the processed output and any interpretation are provided for use in your own thesis/research reporting. Our liability is limited to the order value; we are not liable for academic outcomes, supervisor decisions, or results consequences beyond the service described here.", "Bergantung deliverable, output olahan dan interpretasi apa pun disediakan untuk dipakai dalam pelaporan skripsi/penelitianmu sendiri. Tanggung jawab kami terbatas pada nilai pesanan; kami tidak bertanggung jawab atas hasil akademik, keputusan pembimbing, atau konsekuensi hasil di luar layanan yang dijelaskan di sini."),
sec("Changes and contact", "Perubahan dan kontak", "Terms are updated openly on this page with a new draft/final status; orders already paid follow the terms at payment. Questions: see the contact page with your order ID.", "Syarat diperbarui secara terbuka di halaman ini dengan status draf/final baru; pesanan yang sudah dibayar mengikuti syarat saat pembayaran. Pertanyaan: lihat halaman kontak dengan ID pesananmu."),
"</div></section>"
]);
w("syarat.html", page({ active: "syarat.html", titleEn: "Terms and conditions (draft) - Sembery", titleId: "Syarat dan ketentuan (draf) - Sembery", descEn: "Draft terms: scope of service, the honest-results clause, responsibilities, payment, revisions and liability.", body: syaratBody }));

// ---------- PRIVASI ----------
const privasiBody = J([
'<section class="wrap section-tight"><div class="prose">',
"<h1 data-reveal>" + T("Privacy policy", "Kebijakan privasi") + "</h1>",
draftBanner(),
sec("What we collect and why", "Apa yang kami kumpulkan dan kenapa", "Only what an order needs: your name, email and active WhatsApp number; university and study programme; your research brief and uploaded dataset; and order/payment records. We do not ask for respondent identities - your file must contain none.", "Hanya yang dibutuhkan pesanan: nama, email, dan nomor WhatsApp aktifmu; universitas dan program studi; brief penelitian dan dataset yang diunggah; serta catatan pesanan/pembayaran. Kami tidak meminta identitas responden - filemu tidak boleh berisi satu pun."),
sec("Legal basis", "Dasar hukum", "We process personal data with your consent, in line with Indonesia Personal Data Protection Law UU 27/2022, and only for the purposes stated here. If a basis is missing for anything, we ask first.", "Kami memproses data pribadi dengan persetujuanmu, sesuai Undang-Undang Pelindungan Data Pribadi Indonesia UU 27/2022, dan hanya untuk tujuan yang dinyatakan di sini. Bila ada dasar yang kurang untuk sesuatu, kami bertanya dulu."),
sec("Where it is stored and who sees it", "Di mana disimpan dan siapa yang melihat", "Order data is held in our operational systems (including the Notion Orders workspace used to run orders) and seen only by the people processing and reviewing your order. Datasets never go through Discord. Payment card details, when payments run through a provider, are handled by that provider - we never see them.", "Data pesanan disimpan di sistem operasional kami (termasuk workspace Notion Orders untuk menjalankan pesanan) dan hanya dilihat oleh yang mengolah dan mereview pesananmu. Dataset tidak pernah lewat Discord. Detail kartu pembayaran, bila pembayaran lewat penyedia, ditangani penyedia itu - kami tidak pernah melihatnya."),
"<h2 data-reveal>" + T("Retention and deletion", "Retensi dan penghapusan") + "</h2>",
"<p>" + T("Retention period: ", "Periode retensi: ") + '<span data-cfg="retention">{{RETENTION_PERIOD}}</span>' + T(" (OPEN until published). After that period, order files are deleted; deleting sooner is available on request (see your rights below). Draft order data left in your browser (prototype) never reaches us.", " (OPEN sampai diterbitkan). Setelah periode itu, file pesanan dihapus; penghapusan lebih awal tersedia atas permintaan (lihat hakmu di bawah). Data draf pesanan yang tertinggal di browsermu (prototipe) tidak pernah sampai ke kami.") + "</p>",
bullets([
["Step 1 - Message us with your order ID.", "Langkah 1 - Chat kami dengan ID pesananmu."],
["Step 2 - We confirm identity against the order email/WhatsApp.", "Langkah 2 - Kami mengkonfirmasi identitas terhadap email/WhatsApp pesanan."],
["Step 3 - Files are deleted and the deletion is confirmed to you.", "Langkah 3 - File dihapus dan penghapusan dikonfirmasi kepadamu."],
]),
sec("Your rights", "Hakmu", "You may ask what we hold about you, correct it, or request deletion, and withdraw consent for future processing. Contact us with your order ID and we will handle the request under UU 27/2022 timelines once published.", "Kamu bisa menanyakan apa yang kami simpan tentangmu, memperbaikinya, atau meminta penghapusan, dan menarik persetujuan untuk pengolahan berikutnya. Hubungi kami dengan ID pesananmu dan kami akan menangani permintaan sesuai tenggat UU 27/2022 setelah diterbitkan."),
sec("Cookies and analytics", "Cookie dan analitik", "We use only privacy-respecting analytics and no advertising trackers; a cookie notice will be added before launch if any storage beyond essential preferences (like your language choice) is used.", "Kami hanya memakai analitik yang menghormati privasi dan tanpa tracker iklan; pemberitahuan cookie akan ditambahkan sebelum peluncuran bila ada penyimpanan di luar preferensi esensial (seperti pilihan bahasamu)."),
sec("Contact", "Kontak", "Privacy questions go to the contact page email (published from the single config). Include your order ID where relevant.", "Pertanyaan privasi ke email halaman kontak (diterbitkan dari satu config). Sertakan ID pesanan bila relevan."),
"</div></section>"
]);
w("privasi.html", page({ active: "privasi.html", titleEn: "Privacy policy (draft) - Sembery", titleId: "Kebijakan privasi (draf) - Sembery", descEn: "Draft privacy policy under UU 27/2022: collection, storage, access, retention, deletion and your rights.", body: privasiBody }));

// ---------- KEBIJAKAN ----------
const kebijakanBody = J([
'<section class="wrap section-tight"><div class="prose">',
"<h1 data-reveal>" + T("Lateness and refund policy", "Kebijakan keterlambatan dan refund") + "</h1>",
draftBanner(),
sec("How lateness is measured", "Cara keterlambatan diukur", "The clock starts only when payment is confirmed AND your order form is complete. Delivery is late when the delivered date passes the estimated delivery date shown on your confirmation. Waiting-list time before payment never counts as lateness.", "Jam mulai hanya saat pembayaran terkonfirmasi DAN form pesananmu lengkap. Pengiriman terlambat bila tanggal terkirim melewati estimasi selesai di konfirmasimu. Waktu waiting list sebelum pembayaran tidak pernah dihitung keterlambatan."),
"<h2 data-reveal>" + T("Compensation tiers", "Tingkat kompensasi") + "</h2>",
"<p>" + T("Compensation tiers: {{COMPENSATION_TIERS}} (OPEN - amounts and percentages will be published here before orders open). The principle is fixed even while numbers are OPEN: if we miss the date your confirmation promised, you are owed something real, explained openly - not a vague apology.", "Tingkat kompensasi: {{COMPENSATION_TIERS}} (OPEN - nominal dan persentase akan diterbitkan di sini sebelum pemesanan dibuka). Prinsipnya tetap bahkan saat angka OPEN: bila kami melewatkan tanggal yang dijanjikan konfirmasimu, kamu berhak sesuatu yang nyata, dijelaskan terbuka - bukan permintaan maaf samar.") + "</p>",
"<h2 data-reveal>" + T("Refunds", "Refund") + "</h2>",
bullets([
["Before processing starts: full refund of the amount paid, minus only any non-recoverable provider fee disclosed at payment.", "Sebelum pengolahan dimulai: refund penuh atas yang dibayar, dikurangi hanya biaya penyedia yang tidak kembali dan diungkapkan saat pembayaran."],
["After processing starts: refund follows how much of the service was completed, under the published tiers once set.", "Setelah pengolahan dimulai: refund mengikuti berapa banyak layanan yang sudah selesai, sesuai tingkat terbit setelah ditetapkan."],
["If your data is unusable for the requested processing (for example a file that cannot be read after a fix chance): refund under the same tiers, with the reason explained.", "Bila datamu tidak bisa dipakai untuk pengolahan yang diminta (misalnya file tidak terbaca setelah diberi kesempatan perbaikan): refund sesuai tingkat yang sama, dengan alasan yang dijelaskan."],
["Not-supported hypotheses are not a refund ground - honestly reported results are the service delivered.", "Hipotesis tidak didukung bukan alasan refund - hasil yang dilaporkan jujur adalah layanan yang terkirim."],
]),
sec("How to claim", "Cara klaim", "Message us on WhatsApp or email with your order ID and what happened. We confirm against the order timeline and apply the policy openly in reply. Payment for waiting-list joins is never taken, so there is nothing to refund at that stage.", "Chat kami di WhatsApp atau email dengan ID pesananmu dan kejadiannya. Kami mengkonfirmasi terhadap timeline pesanan dan menerapkan kebijakan secara terbuka dalam balasan. Pembayaran untuk masuk waiting list tidak pernah diambil, jadi tidak ada yang direfund pada tahap itu."),
"</div></section>"
]);
w("kebijakan.html", page({ active: "kebijakan.html", titleEn: "Lateness and refund policy (draft) - Sembery", titleId: "Kebijakan keterlambatan dan refund (draf) - Sembery", descEn: "Draft policy: how lateness is measured, compensation tiers (OPEN), refund conditions and how to claim.", body: kebijakanBody }));

// ---------- 404 / SYSTEM ----------
function sysPanel(state, enH, idH, enP, idP) {
  return '<div data-state-panel="' + state + '"' + (state === "waiting" ? "" : " hidden") + "><h1 data-reveal>" + T(enH, idH) + "</h1><p class=\"measure\">" + T(enP, idP) + "</p></div>";
}
const sysBody = J([
'<section class="wrap section-tight"><div style="max-width:640px">',
'<div style="max-width:260px;margin-bottom:18px">' + doodleArt() + "</div>",
sysPanel("waiting", "This page wandered off", "Halaman ini tersesat", "The address does not match anything we publish. Check the link, or head home - your order status and the contact page are one click away.", "Alamatnya tidak cocok dengan apa pun yang kami terbitkan. Periksa linknya, atau pulang ke beranda - status pesanan dan halaman kontak satu klik saja."),
sysPanel("order", "Order not found", "Pesanan tidak ditemukan", "We could not find an order for that ID. Check the ID in your confirmation message (it starts with SMB-), or contact us with your checkout email.", "Kami tidak menemukan pesanan untuk ID itu. Periksa ID di pesan konfirmasimu (diawali SMB-), atau hubungi kami dengan email saat memesan."),
sysPanel("expired", "This link has expired", "Link ini sudah kedaluwarsa", "Secure links (downloads, claims) expire by design. Request a fresh one from your order status page or message us with your order ID.", "Link aman (unduhan, klaim) memang kedaluwarsa. Minta yang baru dari halaman status pesananmu atau chat kami dengan ID pesananmu."),
sysPanel("invalid", "This link is not valid", "Link ini tidak valid", "The link may have been copied incorrectly or already used. Open the original message from us, or contact us and we will re-send the right one.", "Link mungkin tersalin salah atau sudah dipakai. Buka pesan asli dari kami, atau hubungi kami dan kami kirim ulang yang benar."),
sysPanel("maintenance", "Scheduled maintenance", "Pemeliharaan terjadwal", "Sembery is briefly offline for maintenance. Orders and slots are unaffected - nothing is charged or lost. Please try again shortly.", "Sembery sedang offline sebentar untuk pemeliharaan. Pesanan dan slot tidak terpengaruh - tidak ada biaya atau kehilangan. Silakan coba lagi sebentar lagi."),
sysPanel("error", "Something went wrong on our side", "Ada kesalahan di sisi kami", "Sorry - that one is on us. Try again in a moment, or message us with what you were doing and your order ID if you have one.", "Maaf - itu kesalahan kami. Coba lagi sebentar, atau chat kami tentang yang sedang kamu lakukan dan ID pesananmu bila ada."),
'<p style="margin-top:20px"><a class="btn btn-primary" href="index.html">' + T("Go home", "Ke beranda") + '</a> <a class="btn btn-secondary" href="status.html">' + T("Check order status", "Cek status pesanan") + '</a> <a class="btn btn-secondary" href="kontak.html">WhatsApp</a></p>',
'<p>' + T("Prototype previews: ", "Pratinjau prototipe: ") + '<a href="404.html">404</a> \u00B7 <a href="404.html?state=order">order</a> \u00B7 <a href="404.html?state=expired">expired</a> \u00B7 <a href="404.html?state=invalid">invalid</a> \u00B7 <a href="404.html?state=maintenance">maintenance</a> \u00B7 <a href="404.html?state=error">error</a></p>',
"</div></section>"
]);
w("404.html", page({ active: "404.html", titleEn: "Page not found - Sembery", titleId: "Halaman tidak ditemukan - Sembery", descEn: "That page does not exist. Head home, check your order status, or contact us on WhatsApp.", body: sysBody }));

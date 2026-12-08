import { T, ic, page, circuitArt, chatArt, doodleArt } from "./site-lib.mjs";
import { writeFileSync } from "node:fs";
const NL = String.fromCharCode(10);
const J = function (a) { return a.join(NL); };
function w(name, html) { writeFileSync(name, html); console.log("wrote " + name); }
function daysSpan() { return '<span data-cfg-days>5</span>'; }
function summaryItem(btn, enQ, idQ, enA, idA) {
  return "<details><summary>" + T(enQ, idQ) + ic("chev", "chev") + '</summary><div class="faq-a"><p>' + T(enA, idA) + "</p></div></details>";
}

// ---------- CARA KERJA ----------
function tli(n, cls, enT, idT, enX, idX) {
  return '<li class="' + cls + '"><span class="dot">' + n + '</span><div><h3>' + T(enT, idT) + "</h3><p>" + T(enX, idX) + "</p></div></li>";
}
const caraBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("How it works", "Cara kerja") + "</h1>",
'<p class="lede measure">' + T("From order to results: who does what, what it costs you in time, and where the honest boundaries are.", "Dari pemesanan sampai hasil: siapa mengerjakan apa, berapa waktumu, dan di mana batas jujurnya.") + "</p>",
"<h2 data-reveal>" + T("Your journey, step by step", "Perjalananmu, langkah demi langkah") + "</h2>",
'<ol class="timeline" data-reveal>',
tli(1, "done", "Order and choose a package", "Pesan dan pilih paket", "Pick Basic or Advanced, add interpretation or express if offered, and check live capacity. Draft autosaves in your browser while you fill the guided form.", "Pilih Basic atau Advanced, tambah interpretasi atau express bila ditawarkan, dan cek kapasitas live. Draf tersimpan otomatis di browser saat mengisi form terpandu."),
tli(2, "done", "Payment confirms your slot", "Pembayaran mengkonfirmasi slotmu", "A slot is reserved only after payment is confirmed. The turnaround clock starts when payment is confirmed AND your form is complete. No payment is taken while you are only on the waiting list.", "Slot direservasi hanya setelah pembayaran terkonfirmasi. Jam pengerjaan mulai saat pembayaran terkonfirmasi DAN formmu lengkap. Tidak ada pembayaran saat kamu baru di waiting list."),
tli(3, "", "Data check", "Pengecekan data", "We verify your file matches the template, your model structure is complete, and there are no obvious personal identifiers. Problems come back to you clearly, before processing starts.", "Kami memastikan filemu sesuai template, struktur model lengkap, dan tidak ada identifier pribadi yang jelas. Masalah dikembalikan dengan jelas, sebelum pengolahan dimulai."),
tli(4, "current", "Processing in SmartPLS", "Pengolahan di SmartPLS", "Your dataset and model are processed - reliability, validity, path coefficients with bootstrapping, R-squared and effect sizes, plus mediation or moderation if requested.", "Dataset dan modelmu diolah - reliabilitas, validitas, koefisien jalur dengan bootstrapping, R-squared dan effect size, plus mediasi atau moderasi bila diminta."),
tli(5, "", "Independent review", "Review independen", "A reviewer checks the output before delivery. Results are reported as they are - we never alter data to change an outcome.", "Reviewer memeriksa output sebelum dikirim. Hasil dilaporkan apa adanya - kami tidak pernah mengubah data untuk mengubah hasil."),
tli(6, "", "Delivery and revisions", "Pengiriman dan revisi", "You receive the processed output (and interpretation if ordered) through your order page. Included revisions follow the terms; a new model or new data counts as a new order.", "Kamu menerima output hasil olahan (dan interpretasi bila dipesan) lewat halaman pesananmu. Revisi yang termasuk mengikuti syarat; model atau data baru dihitung pesanan baru."),
"</ol>",
"</section>",

'<section class="wrap section-tight"><div class="split">',
"<div><h2 data-reveal>" + T("What you need before ordering", "Yang perlu kamu siapkan sebelum memesan") + "</h2>",
'<ul class="check-list">',
"<li>" + ic("file") + T("Collected survey data in Excel or CSV, following our template.", "Data survei yang sudah terkumpul dalam Excel atau CSV, mengikuti template kami.") + "</li>",
"<li>" + ic("box") + T("Your research model: constructs, indicators per construct, and the paths (hypotheses) to test - mediators and moderators included if any.", "Model penelitianmu: konstruk, indikator per konstruk, dan jalur (hipotesis) yang diuji - termasuk mediator dan moderator bila ada.") + "</li>",
"<li>" + ic("check") + T("Your expected output - the form offers a checklist.", "Output yang kamu harapkan - form menyediakan checklist.") + "</li>",
"</ul>",
'<p><a class="btn btn-secondary" href="resources.html">' + ic("download") + " " + T("Get the data template", "Unduh template data") + "</a></p></div>",
"<div><h2 data-reveal>" + T("What happens to your data", "Apa yang terjadi pada datamu") + "</h2>",
"<p>" + T("Your dataset is personal-data-adjacent research material: it is used only to process your order, seen only by the people processing and reviewing it, and deleted under the published retention rule. Our short version lives in the privacy policy.", "Datasetmu adalah material penelitian yang berdekatan dengan data pribadi: hanya dipakai untuk mengolah pesananmu, hanya dilihat oleh yang mengolah dan mereview, dan dihapus sesuai aturan retensi yang diterbitkan. Versi ringkasnya ada di kebijakan privasi.") + "</p>",
'<div class="circuit-box" data-reveal>' + circuitArt("lock") + "</div>",
'<p><a href="privasi.html">' + T("Read the privacy policy", "Baca kebijakan privasi") + " " + ic("arrow") + "</a></p></div>",
"</div></section>",

'<section class="wrap section-tight"><div class="split">',
"<div><h2 data-reveal>" + T("Revisions", "Revisi") + "</h2>",
"<p>" + T("Included revisions: {{REVISION_LIMIT}} (OPEN until set openly before orders open). A revision means correcting our processing against the original brief - for example a mis-specified indicator you already listed. New data, a changed model, or new hypotheses count as a new order.", "Revisi yang termasuk: {{REVISION_LIMIT}} (OPEN sampai ditetapkan terbuka sebelum pemesanan dibuka). Revisi artinya memperbaiki pengolahan kami terhadap brief awal - misalnya indikator yang salah spesifikasi dari yang sudah kamu daftarkan. Data baru, model berubah, atau hipotesis baru dihitung pesanan baru.") + "</p></div>",
"<div><h2 data-reveal>" + T("Lateness, slots and the waiting list", "Keterlambatan, slot, dan waiting list") + "</h2>",
"<p>" + T("We cap orders because every result is reviewed by a person - fake availability would break that promise. When slots are full you can join the waiting list free; we notify you when a slot opens, with a claim window (proposed " + '<span data-cfg-claim>48</span>' + " hours, OPEN) to confirm before the next person is notified. If we are late after the clock starts, the lateness policy defines your compensation.", "Kami membatasi pesanan karena setiap hasil direview manusia - ketersediaan palsu akan merusak janji itu. Saat slot penuh kamu bisa masuk waiting list gratis; kami kabari saat slot terbuka, dengan jendela klaim (usulan " + '<span data-cfg-claim>48</span>' + " jam, OPEN) untuk konfirmasi sebelum orang berikutnya dikabari. Bila kami terlambat setelah jam mulai, kebijakan keterlambatan menentukan kompensasimu.") + "</p>",
'<p><a href="kebijakan.html">' + T("Lateness and refund policy", "Kebijakan keterlambatan dan refund") + " " + ic("arrow") + "</a></p></div>",
"</div>",
'<p style="margin-top:26px"><a class="btn btn-primary" href="pesan.html">' + T("Start your order", "Mulai pesan") + "</a></p>",
"</section>"
]);
w("cara-kerja.html", page({ active: "cara-kerja.html", titleEn: "How it works - Sembery", titleId: "Cara kerja - Sembery", descEn: "The full Sembery journey: order, payment, data check, processing, review, delivery and revisions.", body: caraBody }));

// ---------- TENTANG ----------
const tentangBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("About Sembery", "Tentang Sembery") + "</h1>",
'<div class="split">',
"<div>",
'<p class=\"measure\">' + T("Sembery is a side project by two friends - and the name says so. SEM (Structural Equation Modeling) plus Ber (Berliandro) plus Ry (from Jery, Jeremy Situmeang); it sounds like sembari, Indonesian for while or on the side. A berry on its branch also looks like an SEM diagram: berries as latent variables, small buds as indicators, branches as paths.", "Sembery adalah proyek sampingan dua sahabat - dan namanya memang begitu. SEM (Structural Equation Modeling) + Ber (Berliandro) + Ry (dari Jery, Jeremy Situmeang); bunyinya seperti sembari, artinya sambil atau di sela waktu. Buah beri di ranting juga mirip diagram SEM: beri sebagai variabel laten, kuncup kecil sebagai indikator, ranting sebagai jalur.") + "</p>",
'<p class=\"measure\">' + T("We started it because students kept asking the same embarrassed question - can someone just help me process this correctly? Our answer: yes, as an honest analysis service. You collected the data and own the thesis; we process and review the numbers, and report them exactly as they come out.", "Kami memulainya karena mahasiswa terus menanyakan pertanyaan yang sama dengan malu - bisakah dibantu mengolah ini dengan benar? Jawaban kami: bisa, sebagai layanan analisis yang jujur. Kamu yang mengumpulkan data dan memiliki skripsinya; kami yang mengolah dan mereview angkanya, dan melaporkannya persis apa adanya.") + "</p>",
"</div>",
"<div>" + doodleArt() + "</div>",
"</div>",
"</section>",

'<section class="wrap section-tight">',
"<h2 data-reveal>" + T("The people", "Orangnya") + "</h2>",
'<div class="grid-3">',
'<div class="card" data-reveal><h3>Berliandro</h3><p>' + T("Builds the website, order flow and design. The Berry in Sembery.", "Membangun website, alur pemesanan, dan desain. Si Ber dari Sembery.") + "</p></div>",
'<div class="card" data-reveal><h3>Jeremy Situmeang</h3><p>' + T("Handles payments (Midtrans), drafts the terms and conditions, and connects us with our academic reviewer. The Ry in Sembery.", "Menangani pembayaran (Midtrans), menyusun syarat dan ketentuan, dan menghubungkan kami dengan reviewer akademik kami. Si Ry dari Sembery.") + "</p></div>",
'<div class="card" data-reveal><h3>' + T("Our academic reviewer", "Reviewer akademik kami") + "</h3><p>" + T("An academic supervisor and SmartPLS expert who reviews every result before delivery. The exact public description of this role is still being confirmed, so we keep it anonymous here rather than guessing.", "Supervisor akademik dan ahli SmartPLS yang mereview setiap hasil sebelum dikirim. Deskripsi publik persisnya soal peran ini masih dikonfirmasi, jadi kami menjaga anonimitas di sini daripada menebak.") + "</p></div>",
"</div>",
"<!-- SHOW-WHEN-VERIFIED: publisher partnership strip. Use {{PUBLISHER_NAME}} only once Ber confirms the exact relationship and what may be said publicly; keep hidden until then. -->",
"</section>",

'<section class="wrap section-tight"><div class="split">',
"<div><h2 data-reveal>" + T("What we stand for", "Yang kami pegang") + "</h2>",
'<ul class="check-list">',
"<li>" + ic("shield") + T("Honest results: reported as they are, including when a hypothesis is not supported.", "Hasil jujur: dilaporkan apa adanya, termasuk saat hipotesis tidak didukung.") + "</li>",
"<li>" + ic("check") + T("Radical clarity: price, turnaround, deliverables and rules up front.", "Kejelasan radikal: harga, waktu, deliverable, dan aturan di depan.") + "</li>",
"<li>" + ic("lock") + T("Privacy by default: collect only what an order needs, say what happens to it.", "Privasi secara default: kumpulkan hanya yang dibutuhkan pesanan, jelaskan kelanjutannya.") + "</li>",
"</ul></div>",
"<div><h2 data-reveal>" + T("What we do not do", "Yang tidak kami lakukan") + "</h2>",
'<ul class="pain-list" data-reveal>',
"<li>" + ic("x") + T("We do not write theses, collect respondents, or pass work off as yours.", "Kami tidak menulis skripsi, tidak mengumpulkan responden, dan tidak menjual karya sebagai milikmu.") + "</li>",
"<li>" + ic("x") + T("We do not alter data or guarantee significant results.", "Kami tidak mengubah data dan tidak menjamin hasil signifikan.") + "</li>",
"<li>" + ic("x") + T("We never offer anything about evading plagiarism checks.", "Kami tidak pernah menawarkan apa pun soal mengakali cek plagiarisme.") + "</li>",
"</ul>",
'<p><a class="btn btn-secondary" href="kontak.html">' + T("Talk to us", "Hubungi kami") + "</a></p></div>",
"</div></section>"
]);
w("tentang.html", page({ active: "tentang.html", titleEn: "About Sembery - the people and the promise", titleId: "Tentang Sembery - orangnya dan janjinya", descEn: "Who builds Sembery, who reviews the results, and what we promise never to do.", body: tentangBody }));

// ---------- FAQ ----------
function group(enH, idH, items) {
  return "<h2 data-reveal>" + T(enH, idH) + '</h2><div class="faq" data-reveal>' + items.map(function (it) { return summaryItem(0, it[0], it[1], it[2], it[3]); }).join(NL) + "</div>";
}
const faqBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Frequently asked questions", "Pertanyaan yang sering diajukan") + "</h1>",
group("Basics", "Dasar-dasar", [
["What is PLS-SEM and SmartPLS?", "Apa itu PLS-SEM dan SmartPLS?", "PLS-SEM (partial least squares structural equation modelling) is astatistical method often used for thesis models with latent constructs. SmartPLS is the software usually used to run it. You bring the data and model; we run the processing.", "PLS-SEM (partial least squares structural equation modelling) adalah metode statistik yang sering dipakai untuk model skripsi berisi konstruk laten. SmartPLS adalah software yang biasa menjalankannya. Kamu membawa data dan model; kami menjalankan pengolahannya."],
["Do I need to own SmartPLS?", "Apakah saya perlu punya SmartPLS?", "No. The software is never sold or given to customers - you receive processed results, and an interpretation if you ordered one.", "Tidak perlu. Software tidak pernah dijual atau diberikan ke pelanggan - kamu menerima hasil olahan, dan interpretasi bila memesannya."],
["Is this joki?", "Apakah ini joki?", "No. Joki means someone else doing your thesis for you. This is an analysis service: your data collection, model and writing stay yours; we process the numbers and review the output. Anything beyond that boundary - writing chapters, inventing data - we do not do.", "Bukan. Joki artinya orang lain mengerjakan skripsimu untukmu. Ini layanan analisis: pengumpulan data, model, dan tulisanmu tetap milikmu; kami mengolah angka dan mereview outputnya. Apa pun di luar batas itu - menulis bab, mengarang data - tidak kami lakukan."],
["Which data formats do you accept?", "Format data apa yang diterima?", "Excel (.xlsx) and CSV following our free data template are the planned formats; anything else is OPEN until donors-confirmed. Download the template from the resources page.", "Excel (.xlsx) dan CSV mengikuti template data gratis kami adalah format yang direncanakan; format lain masih OPEN sampai dipastikan. Unduh template dari halaman resources."],
]),
group("Ordering", "Pemesanan", [
["What do I need to prepare?", "Apa yang perlu saya siapkan?", "Collected survey data (Excel or CSV), your model - constructs, indicators and hypothesised paths - and the output you expect. Hypotheses are required in the planned flow because SmartPLS needs the model structure.", "Data survei yang sudah terkumpul (Excel atau CSV), modelmu - konstruk, indikator, dan jalur hipotesis - serta output yang kamu harapkan. Hipotesis wajib dalam alur yang direncanakan karena SmartPLS butuh struktur model."],
["Can I order before collecting data?", "Bisakah memesan sebelum mengumpulkan data?", "Not yet - the order flow requires collected data, because there would be nothing honest to process. Prepare respondents first; the template and resources will help you structure the instrument data.", "Belum bisa - alur pemesanan mensyaratkan data yang sudah terkumpul, karena tidak ada yang bisa diolah secara jujur. Siapkan responden dulu; template dan resources akan membantu menstrukturkan data instrumen."],
["What if my model is wrong?", "Bagaimana bila model saya salah?", "Tell us in the brief what you currently believe and why (theory references help). We process the model you give us and report the results as they are - including validity problems, explained plainly if you ordered interpretation.", "Ceritakan di brief apa yang kamu yakini saat ini dan alasannya (referensi teori membantu). Kami mengolah model yang kamu berikan dan melaporkan hasilnya apa adanya - termasuk masalah validitas, dijelaskan dengan bahasa sehari-hari bila kamu memesan interpretasi."],
]),
group("Results", "Hasil", [
["Will my hypotheses be supported?", "Apakah hipotesis saya akan didukung?", "Nobody honest can promise that. Results are reported as they are; a not-supported hypothesis still counts as delivered, and that is often the most useful finding for your discussion chapter.", "Tidak ada pihak jujur yang bisa menjanjikan itu. Hasil dilaporkan apa adanya; hipotesis yang tidak didukung tetap dihitung sebagai selesai, dan itu sering menjadi temuan paling berguna untuk bab pembahasanmu."],
["Can you explain the results?", "Bisakah menjelaskan hasilnya?", "Yes - that is the optional written interpretation add-on: what each number means, what is significant, and how to report it. Without it you receive the tables and model output only.", "Bisa - itu add-on interpretasi tertulis opsional: arti setiap angka, mana yang signifikan, dan cara melaporkannya. Tanpa add-on itu kamu menerima tabel dan output model saja."],
["Can I get revisions?", "Bisakah meminta revisi?", "Revisions against the original brief are part of the flow; the exact included limit is OPEN and will be published before orders open. A changed model or new data counts as a new order.", "Revisi terhadap brief awal adalah bagian dari alur; batas pastinya masih OPEN dan akan diterbitkan sebelum pemesanan dibuka. Model berubah atau data baru dihitung pesanan baru."],
]),
group("Time and money", "Waktu dan uang", [
["How long does it take?", "Berapa lama prosesnya?", "The standard example is about " + daysSpan() + " days from confirmed payment and a complete order form; working versus calendar days is OPEN. Express is shorter and only offered when capacity allows.", "Contoh standar sekitar " + daysSpan() + " hari dari pembayaran terkonfirmasi dan form lengkap; hari kerja versus kalender masih OPEN. Express lebih singkat dan hanya bila kapasitas memungkinkan."],
["What payment methods work?", "Metode pembayaran apa yang bisa dipakai?", "The final provider is OPEN (Midtrans is the leading candidate, with manual transfer or virtual account as fallbacks). You will only ever see methods that are actually enabled, with clear instructions per method.", "Penyedia final masih OPEN (Midtrans kandidat utama, dengan transfer manual atau virtual account sebagai cadangan). Kamu hanya akan melihat metode yang benar-benar aktif, dengan instruksi jelas per metode."],
["Refunds and lateness?", "Refund dan keterlambatan?", "Refund conditions (before processing, after processing starts, unusable data) and lateness compensation tiers are defined in the lateness and refund policy; amounts are still OPEN and will be published before orders open.", "Syarat refund (sebelum pengolahan, setelah dimulai, data tidak bisa dipakai) dan tingkat kompensasi keterlambatan ditentukan di kebijakan keterlambatan dan refund; jumlahnya masih OPEN dan akan diterbitkan sebelum pemesanan dibuka."],
]),
group("Privacy", "Privasi", [
["What happens to my data?", "Apa yang terjadi pada data saya?", "It is used only to process your order, seen only by those processing and reviewing it, stored as described in the privacy policy, and deleted under the published retention rule (period OPEN until published). Datasets never go through Discord.", "Data hanya dipakai untuk mengolah pesananmu, hanya dilihat oleh yang mengolah dan mereview, disimpan seperti dijelaskan di kebijakan privasi, dan dihapus sesuai aturan retensi yang diterbitkan (periode OPEN sampai diterbitkan). Dataset tidak pernah lewat Discord."],
["Who sees my results?", "Siapa yang melihat hasil saya?", "You, our processor and reviewer, and nobody else. Sample results and testimonials are published only with explicit permission and anonymisation.", "Kamu, pengolah dan reviewer kami, dan tidak ada yang lain. Contoh hasil dan testimoni hanya diterbitkan dengan izin jelas dan anonimisasi."],
]),
group("Community", "Komunitas", [
["What is the Discord for?", "Discord itu untuk apa?", "Announcements and peer Q and A between students - methods, tools, and similar topics. No datasets, no personal data, and no doing-somebodys-thesis requests. A secretary bot helps keep it tidy.", "Pengumuman dan tanya-jawab antar-mahasiswa - metode, tool, dan topik serupa. Tanpa dataset, tanpa data pribadi, dan tanpa permintaan mengerjakan skripsi orang. Bot sekretaris membantu menjaganya tetap rapi."],
]),
'<div class="notice notice-accent" data-reveal style="margin-top:30px"><h3>' + T("Still have a question?", "Masih ada pertanyaan?") + "</h3><p>" + T("Message us on WhatsApp at ", "Chat kami di WhatsApp di ") + '<span data-cfg="whatsapp">{{WHATSAPP_NUMBER}}</span>' + T(", or use the contact page - include your order ID if your question is about an order.", ", atau pakai halaman kontak - sertakan ID pesanan bila pertanyaanmu soal pesanan.") + '</p><p><a class="btn btn-secondary" href="kontak.html">' + T("Contact us", "Hubungi kami") + "</a></p></div>",
"</section>"
]);
w("faq.html", page({ active: "faq.html", titleEn: "FAQ - Sembery", titleId: "FAQ - Sembery", descEn: "Basics, ordering, results, time and money, privacy and community questions - answered honestly.", body: faqBody }));

// ---------- KOMUNITAS ----------
const komunitasBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Community on Discord", "Komunitas di Discord") + "</h1>",
'<div class="split">',
"<div><p class=\"measure\">" + T("Our Discord is a small, calm room for students modelling similar things: announcements from Sembery, questions about methods and SmartPLS, and finding peers with related topics. A secretary bot already helps with housekeeping, so humans are not sitting there as full-time admins.", "Discord kami adalah ruang kecil yang tenang untuk mahasiswa dengan topik serupa: pengumuman dari Sembery, pertanyaan soal metode dan SmartPLS, dan mencari teman dengan topik terkait. Bot sekretaris sudah membantu urusan rumah tangga, jadi tidak ada manusia yang berjaga penuh waktu di sana.") + "</p>",
"<h2 data-reveal>" + T("House rules", "Aturan rumah") + "</h2>",
'<ul class="check-list">',
"<li>" + ic("shield") + T("No datasets and no personal data - ever. Take order questions to your order page or WhatsApp.", "Tidak ada dataset dan tidak ada data pribadi - sama sekali. Pertanyaan pesanan lewat halaman pesanan atau WhatsApp.") + "</li>",
"<li>" + ic("x") + T("No requests for someone to do your whole thesis.", "Tidak ada permintaan mengerjakan seluruh skripsimu.") + "</li>",
"<li>" + ic("chat") + T("Methods talk is welcome: constructs, indicators, reading tables together.", "Diskusi metode dipersilakan: konstruk, indikator, membaca tabel bersama.") + "</li>",
"</ul>",
"<p>" + T("What the secretary bot does in detail is OPEN and will be documented when the server opens. To join, ask us for the invite - the public invite link is not published yet.", "Detail tugas bot sekretaris masih OPEN dan akan didokumentasikan saat server dibuka. Untuk bergabung, minta undangan ke kami - link undangan publik belum diterbitkan.") + "</p>",
'<p><a class="btn btn-primary" href="kontak.html">' + T("Ask for the invite", "Minta undangan") + "</a></p></div>",
"<div>" + chatArt() + "</div>",
"</div>",
"</section>"
]);
w("komunitas.html", page({ active: "komunitas.html", titleEn: "Community (Discord) - Sembery", titleId: "Komunitas (Discord) - Sembery", descEn: "What the Sembery Discord is for, its house rules, and why datasets never belong there.", body: komunitasBody }));

// ---------- KONTAK ----------
const kontakBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Contact us", "Hubungi kami") + "</h1>",
"<h2 data-reveal>" + T("Direct channels", "Saluran langsung") + "</h2>",
'<div class="grid-3">',
'<div class="card" data-reveal><h3>WhatsApp</h3><p><span data-cfg="whatsapp">{{WHATSAPP_NUMBER}}</span></p><p>' + T("Fastest for order questions - include your order ID.", "Tercepat untuk pertanyaan pesanan - sertakan ID pesananmu.") + "</p></div>",
'<div class="card" data-reveal><h3>Email</h3><p><a data-cfg-link="email" data-cfg="email" href="#">halo@sembery.example</a></p><p>' + T("For documents and anything formal.", "Untuk dokumen dan hal-hal formal.") + "</p></div>",
'<div class="card" data-reveal><h3>' + T("Response hours", "Jam respon") + '</h3><p><span data-cfg="responseHours">{{RESPONSE_HOURS}}</span></p><p>' + T("Published openly before orders open.", "Diterbitkan terbuka sebelum pemesanan dibuka.") + "</p></div>",
"</div>",
'<form id="contact-form" style="margin-top:34px;max-width:640px" novalidate>',
"<h2 data-reveal>" + T("Send a message", "Kirim pesan") + "</h2>",
'<div class="field"><label for="ct-name">' + T("Your name", "Namamu") + '</label><input type="text" id="ct-name" name="name" required autocomplete="name"></div>',
'<div class="field"><label for="ct-contact">' + T("Email or WhatsApp", "Email atau WhatsApp") + '</label><input type="text" id="ct-contact" name="contact" required></div>',
'<div class="field"><label for="ct-topic">' + T("Topic", "Topik") + '</label><select id="ct-topic" name="topic"><option>' + T("Order question (include your order ID)", "Pertanyaan pesanan (sertakan ID pesanan)") + '</option><option>' + T("Waiting list", "Waiting list") + '</option><option>' + T("Partnership or pilot", "Kemitraan atau pilot") + '</option><option>' + T("Something else", "Lainnya") + "</option></select></div>",
'<div class="field"><label for="ct-msg">' + T("Message", "Pesan") + '</label><textarea id="ct-msg" name="message" required></textarea></div>',
'<button class="btn btn-primary" type="submit">' + T("Send message", "Kirim pesan") + "</button>",
'<div class="notice notice-accent" data-reveal id="contact-done" hidden style="margin-top:18px"><p>' + T("Prototype demo: this form does not send yet (no backend configured). In production this confirmation means your message was received; numbers and channels come from the single config until then.", "Demo prototipe: form ini belum mengirim (belum ada backend). Di produksi konfirmasi ini berarti pesanmu diterima; nomor dan kanal dari satu config sampai saat itu.") + "</p></div>",
"</form>",
"</section>"
]);
w("kontak.html", page({ active: "kontak.html", titleEn: "Contact - Sembery", titleId: "Kontak - Sembery", descEn: "WhatsApp, email and response hours, plus a simple contact form.", body: kontakBody }));

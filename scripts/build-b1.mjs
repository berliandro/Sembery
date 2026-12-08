import { T, ic, page, clockArt, circuitArt } from "./site-lib.mjs";
import { writeFileSync } from "node:fs";
const NL = String.fromCharCode(10);
const J = function (a) { return a.join(NL); };
function w(name, html) { writeFileSync(name, html); console.log("wrote " + name); }
function daysSpan() { return '<span data-cfg-days>5</span>'; }
function claimSpan() { return '<span data-cfg-claim>48</span>'; }
function nextBtn(en, id) { return '<button type="button" class="btn btn-primary" data-go="next">' + T(en || "Next", id || "Berikutnya") + " " + ic("arrow") + "</button>"; }
function backBtn() { return '<button type="button" class="btn btn-secondary" data-go="back">' + T("Back", "Kembali") + "</button>"; }
function actions(back, next) {
  return '<div class="step-actions">' + (back ? backBtn() : "<span></span>") + (next ? nextBtn() : "") + "</div>";
}
function field(id, enLabel, idLabel, inner, hintEn, hintId) {
  return '<div class="field"><label for="' + id + '">' + T(enLabel, idLabel) + "</label>" + inner + (hintEn ? '<span class="hint">' + T(hintEn, hintId) + "</span>" : "") + "</div>";
}
const inp = function (id, type, extra) { return '<input type="' + type + '" id="' + id + '" name="' + id + '" ' + (extra || "") + ">"; };

// ---------- PESAN ----------
const hypRow = '<div class="hyp-row">' +
  field("hyp-from", "From construct", "Dari konstruk", '<input type="text" name="hyp-from">' ) +
  field("hyp-to", "To construct", "Ke konstruk", '<input type="text" name="hyp-to">') +
  '<div class="field"><label>Direction</label><select name="hyp-dir"><option>Positive</option><option>Negative</option><option>Two-tailed</option></select></div></div>';
function outCheck(en, id) {
  return '<label class="check-line"><input type="checkbox" name="outputs" value="1"><span>' + T(en, id) + "</span></label>";
}
const outputs = [
  outCheck("Reliability and validity (loadings, AVE, composite reliability)", "Reliabilitas dan validitas (loading, AVE, composite reliability)"),
  outCheck("Discriminant validity (Fornell-Larcker, HTMT)", "Validitas diskriminan (Fornell-Larcker, HTMT)"),
  outCheck("Path coefficients", "Koefisien jalur"),
  outCheck("Bootstrapping significance (t, p)", "Signifikansi bootstrapping (t, p)"),
  outCheck("R-squared and effect sizes (f-squared)", "R-squared dan effect size (f-squared)"),
  outCheck("Predictive relevance (Q-squared)", "Predictive relevance (Q-squared)"),
  outCheck("Mediation analysis", "Analisis mediasi"),
  outCheck("Moderation analysis", "Analisis moderasi"),
  outCheck("Multi-group analysis", "Analisis multi-group")
].join(NL);

const pesanBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Start your order", "Mulai pesan") + "</h1>",
'<p class="lede measure">' + T("Five short steps. Your draft autosaves in this browser (prototype - no backend yet). Capacity is checked at Step 1 and again before payment; if slots fill meanwhile, you move to the waiting list with no charge.", "Lima langkah singkat. Drafmu tersimpan otomatis di browser ini (prototipe - belum ada backend). Kapasitas diperiksa di Langkah 1 dan lagi sebelum pembayaran; bila slot terisi di antaranya, kamu pindah ke waiting list tanpa biaya.") + "</p>",
'<div data-calculator><div class="order-layout">',
"<div>",
'<ol class="stepper" aria-label="' + "Order steps" + '">',
[1,2,3,4,5].map(function (n) {
  const labels = [["Package", "Paket"], ["Your details", "Data dirimu"], ["Research brief", "Brief penelitian"], ["Data upload", "Unggah data"], ["Review", "Tinjau"]];
  return '<li><button type="button" class="step-dot" data-step-to="' + n + '"><span class="n">' + n + "</span>" + T(labels[n-1][0], labels[n-1][1]) + "</button></li>";
}).join(NL),
"</ol>",
'<div class="notice notice-error" data-reveal id="step-error-KEEP" role="alert" hidden></div>',
'<form id="order-form" novalidate>',

'<div class="step-panel" data-step="1">',
"<h2 data-reveal>" + T("Step 1 - Package and capacity", "Langkah 1 - Paket dan kapasitas") + "</h2>",
'<p><span class="chip" data-capacity role="status">Slots: check at ordering</span></p>',
"<p>" + T("If slots are full when you reach the final step, the primary action becomes joining the waiting list instead - contact details and package interest only, no data and no payment. The figures below are labelled examples in this prototype.", "Bila slot penuh saat kamu mencapai langkah terakhir, aksi utama berubah menjadi masuk waiting list - hanya kontak dan minat paket, tanpa data dan tanpa pembayaran. Angka di bawah adalah contoh berlabel pada prototipe ini.") + "</p>",
'<div class="choice-stack">',
'<label class="choice-row"><input type="radio" name="pkg" value="basic" data-pkg="basic" data-pkg-en="Basic" data-pkg-id="Basic" checked><span class="grow"><strong>Basic</strong><br>' + T("Standard model, core output set.", "Model standar, set output inti.") + '</span><span class="amt" data-cfg-price="basic">Rp -</span></label>',
'<label class="choice-row"><input type="radio" name="pkg" value="advanced" data-pkg="advanced" data-pkg-en="Advanced" data-pkg-id="Advanced"><span class="grow"><strong>Advanced</strong><br>' + T("Complex model - mediation, moderation, multi-group.", "Model kompleks - mediasi, moderasi, multi-group.") + '</span><span class="amt" data-cfg-price="advanced">Rp -</span></label>',
'<label class="choice-row"><input type="checkbox" data-addon="interpretation"><span class="grow"><strong>' + T("Written interpretation", "Interpretasi tertulis") + "</strong><br>" + T("Plain-language explanation of your results.", "Penjelasan hasilmu dengan bahasa sehari-hari.") + '</span><span class="amt">+<span data-cfg-addon="interpretation">Rp -</span></span></label>',
'<label class="choice-row"><input type="checkbox" data-addon="express"><span class="grow"><strong>' + T("Express turnaround", "Express") + "</strong><br>" + T("Only when capacity allows.", "Hanya bila kapasitas memungkinkan.") + '</span><span class="amt"><span data-cfg-addon="expressPercent">+25%</span></span></label>',
"</div>",
actions(false, true),
"</div>",

// STEP 2
'<div class="step-panel" data-step="2" hidden>',
"<h2 data-reveal>" + T("Step 2 - Your details", "Langkah 2 - Data dirimu") + "</h2>",
'<div class="form-grid">',
field("fullname", "Full name", "Nama lengkap", inp("fullname", "text", 'required autocomplete="name"')),
field("email", "Email", "Email", inp("email", "email", 'required autocomplete="email"')),
field("whatsapp", "WhatsApp number (active)", "Nomor WhatsApp (aktif)", inp("whatsapp", "tel", 'required autocomplete="tel"'), "All order updates go to this number and email - we will confirm both with you.", "Semua update pesanan dikirim ke nomor dan email ini - kami akan mengkonfirmasinya kepadamu."),
'<div class="field"><label for="university">' + T("University", "Universitas") + '</label><select id="university" name="university"><option value="UPH" selected>UPH</option><option value="other">' + T("Another university", "Universitas lain") + "</option></select></div>",
field("study", "Study programme", "Program studi", inp("study", "text", "")),
'<div class="field"><label for="heard">' + T("How did you hear about us?", "Dari mana kamu tahu kami?") + '</label><select id="heard" name="heard"><option>' + T("Referred by my supervisor", "Direkomendasikan pembimbing") + "</option><option>" + T("Friend or classmate", "Teman atau teman sekelas") + "</option><option>Social media</option><option>" + T("Search", "Pencarian") + "</option><option>" + T("Other", "Lainnya") + "</option></select></div>",
"</div>",
actions(true, true),
"</div>",

// STEP 3
'<div class="step-panel" data-step="3" hidden>',
"<h2 data-reveal>" + T("Step 3 - Research brief and model", "Langkah 3 - Brief penelitian dan model") + "</h2>",
field("title", "Research title", "Judul penelitian", inp("title", "text", "required")),
field("objective", "Objective (one paragraph)", "Tujuan (satu paragraf)", '<textarea id="objective" name="objective" required></textarea>'),
"<h3>" + T("Hypotheses (required)", "Hipotesis (wajib)") + "</h3>",
'<div id="hypothesis-list">' + hypRow + "</div>",
'<p><button type="button" class="btn btn-secondary btn-sm" id="add-hypothesis">+ ' + T("Add hypothesis", "Tambah hipotesis") + "</button></p>",
'<template id="hypothesis-template">' + hypRow + "</template>",
field("model", "Model structure: constructs and indicators per construct", "Struktur model: konstruk dan indikator per konstruk", '<textarea id="model" name="model" required></textarea>', "Include mediators and moderators if your model has them.", "Sertakan mediator dan moderator bila modelmu punya."),
'<div class="field"><label for="model-diagram">' + T("Model diagram (optional image)", "Diagram model (gambar opsional)") + '</label><input type="file" id="model-diagram" name="model-diagram" accept="image/*"></div>',
field("theory", "Theory references (optional)", "Referensi teori (opsional)", '<textarea id="theory" name="theory"></textarea>'),
'<fieldset style="border:0;padding:0;margin:0 0 18px" data-require-one="outputs"><legend style="color:var(--ink);font-weight:600;margin-bottom:10px">' + T("Expected output (choose at least one)", "Output yang diharapkan (pilih minimal satu)") + "</legend>" + outputs + "</fieldset>",
'<div class="field"><label for="data-status">' + T("Data status and sample size", "Status data dan ukuran sampel") + '</label><select id="data-status" name="data-status" required><option value="">' + T("Choose...", "Pilih...") + '</option><option value="collected">' + T("Data already collected", "Data sudah terkumpul") + '</option><option value="not-collected">' + T("Not yet collected", "Belum terkumpul") + "</option></select>" +
field2Size() + "</div>",
'<div class="notice notice-accent" data-reveal id="not-collected-note" hidden><p>' + T("Not collected yet? Orders need collected data - there is nothing honest to process before that. Prepare your instrument data first, then come back; the data template on the resources page helps.", "Belum terkumpul? Pesanan butuh data yang sudah terkumpul - tidak ada yang bisa diolah secara jujur sebelum itu. Siapkan data instrumenmu dulu, lalu kembali lagi; template data di halaman resources membantu.") + '</p><p><a href="resources.html">' + T("Get the data template", "Unduh template data") + "</a></p></div>",
actions(true, true),
"</div>",

// STEP 4
'<div class="step-panel" data-step="4" hidden>',
"<h2 data-reveal>" + T("Step 4 - Upload your data", "Langkah 4 - Unggah datamu") + "</h2>",
'<p><a class="btn btn-secondary btn-sm" href="resources.html#template">' + ic("download") + " " + T("Download the Sembery data template", "Unduh template data Sembery") + "</a></p>",
'<div class="dropzone">',
"<p><strong>" + T("Drop your .xlsx or .csv here, or choose a file", "Jatuhkan file .xlsx atau .csv di sini, atau pilih file") + "</strong></p>",
'<input type="file" id="data-file" name="data-file" required>',
'<p id="file-info" aria-live="polite"></p>',
"<p>" + T("Max <span data-cfg-filemb>10</span> MB (example, from config).", "Maks <span data-cfg-filemb>10</span> MB (contoh, dari config).") + "</p>",
"</div>",
"<h3>" + T("Checks that run on receipt", "Pemeriksaan saat diterima") + "</h3>",
'<ul class="check-list">',
"<li>" + ic("check") + T("Header row present; no empty columns; row count recorded.", "Baris header ada; tidak ada kolom kosong; jumlah baris tercatat.") + "</li>",
"<li>" + ic("check") + T("No obvious personal identifiers in the sheet.", "Tidak ada identifier pribadi yang jelas di sheet.") + "</li>",
"<li>" + ic("shield") + T("Prototype honesty note: in this browser demo your file never leaves your device. Receipt checks (header row, empty columns, identifiers) are pending until a backend exists; here only format and size are enforced, in your browser.", "Catatan jujur prototipe: pada demo browser ini filemu tidak pernah meninggalkan perangkatmu. Pemeriksaan penerimaan (baris header, kolom kosong, identifier) menunggu backend tersedia; di sini hanya format dan ukuran yang ditegakkan, di browsermu.") + "</li>",
"</ul>",
'<label class="check-line"><input type="checkbox" id="anon-confirm" required><span>' + T("This data contains no respondent names or identities.", "Data ini tidak berisi nama atau identitas responden.") + "</span></label>",
'<div class="notice" data-reveal><p>' + T("Privacy: your file is used only for this order and deleted after ", "Privasi: filemu hanya dipakai untuk pesanan ini dan dihapus setelah ") + '<span data-cfg="retention">{{RETENTION_PERIOD}}</span>' + T(" (period OPEN until published in the privacy policy).", " (periode OPEN sampai diterbitkan di kebijakan privasi).") + "</p></div>",
actions(true, true),
"</div>",

// STEP 5
'<div class="step-panel" data-step="5" hidden>',
"<h2 data-reveal>" + T("Step 5 - Review and agree", "Langkah 5 - Tinjau dan setujui") + "</h2>",
'<dl class="review-dl">',
"<dt><strong>" + T("Package", "Paket") + '</strong></dt><dd><span id="summary-package">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="1">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Name", "Nama") + '</strong></dt><dd><span id="summary-name">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>Email</strong></dt><dd><span id=\"summary-email\">-</span> <button type=\"button\" class=\"btn btn-secondary btn-sm\" data-jump=\"2\">" + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("WhatsApp", "WhatsApp") + '</strong></dt><dd><span id="summary-whatsapp">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("University and programme", "Universitas dan program studi") + '</strong></dt><dd><span id="summary-uni">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="2">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Research title", "Judul penelitian") + '</strong></dt><dd><span id="summary-title">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Hypotheses", "Hipotesis") + '</strong></dt><dd><span id="summary-hyp">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Model", "Model") + '</strong></dt><dd><span id="summary-model">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Expected outputs", "Output yang diharapkan") + '</strong></dt><dd><span id="summary-outputs">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="3">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Uploaded data file", "File data yang diunggah") + '</strong></dt><dd><span id="summary-file">-</span> <button type="button" class="btn btn-secondary btn-sm" data-jump="4">' + T("Edit", "Ubah") + "</button></dd>",
"<dt><strong>" + T("Estimated start", "Estimasi mulai") + '</strong></dt><dd><span id="est-start">-</span></dd>',
"<dt><strong>" + T("Estimated delivery", "Estimasi selesai") + '</strong></dt><dd><span id="est-due">-</span> (' + T("about ", "sekitar ") + daysSpan() + ' ' + T("days from start (example; basis OPEN)", "hari dari mulai (contoh; dasar OPEN)") + ")</dd>",
"<dt><strong>" + T("Total (example)", "Total (contoh)") + '</strong></dt><dd><span data-summary-total>Rp -</span></dd>',
"<dt><strong>" + T("Capacity", "Kapasitas") + '</strong></dt><dd><span class="chip" data-capacity role="status">Slots: check at ordering</span></dd>',
"</dl>",
'<label class="check-line"><input type="checkbox" required><span>' + T("I agree to the terms and privacy policy (drafts, marked as such on their pages).", "Saya menyetujui syarat dan kebijakan privasi (draf, ditandai demikian di halamannya).") + '</span></label>',
'<label class="check-line"><input type="checkbox" required><span>' + T("I understand results are reported as they are and hypotheses are not guaranteed to be supported.", "Saya memahami hasil dilaporkan apa adanya dan hipotesis tidak dijamin didukung.") + "</span></label>",
'<label class="check-line"><input type="checkbox" required><span>' + T("I have the right to use this data and respondents gave consent where required.", "Saya berhak memakai data ini dan responden memberi persetujuan bila diperlukan.") + "</span></label>",
'<div class="step-actions"><span></span><button type="submit" class="btn btn-primary">' + T("Create order and continue to payment", "Buat pesanan dan lanjut bayar") + "</button></div>",
"</div>",

"</form>",
"</div>",

// ASIDE
'<aside class="order-side">',
'<div class="summary-box" data-reveal><span data-total-label>' + T("Example total", "Total contoh") + '</span><div class="total" data-total>Rp -</div>',
'<ul class="summary-lines">',
"<li><span>" + T("Package", "Paket") + '</span><span data-line-package>Rp -</span></li>',
"<li><span>" + T("Interpretation", "Interpretasi") + '</span><span data-line-interpretation>Rp -</span></li>',
"<li><span>" + T("Express", "Express") + '</span><span data-line-express>+0%</span></li>',
"</ul></div>",
'<div class="card" data-reveal><h3>' + T("Need help?", "Butuh bantuan?") + "</h3><p>" + T("WhatsApp us at ", "WhatsApp kami di ") + '<span data-cfg="whatsapp">{{WHATSAPP_NUMBER}}</span>' + T(" - order questions are fastest with your order ID, which appears after Step 5.", " - pertanyaan pesanan tercepat dengan ID pesananmu, yang muncul setelah Langkah 5.") + '</p><p><a href="kontak.html">' + T("All contact options", "Semua kontak") + "</a></p></div>",
'<div class="notice" data-reveal><p>' + T("Prototype demo: submitting creates a demo order ID in this browser and continues to a demo payment page. No payment is processed and no data leaves your device.", "Demo prototipe: mengirim membuat ID pesanan demo di browser ini dan lanjut ke halaman pembayaran demo. Tidak ada pembayaran yang diproses dan tidak ada data yang meninggalkan perangkatmu.") + "</p></div>",
"</aside>",
"</div></div>",
"</section>"
]);
function field2Size() {
  return '<label for="sample-size" style="margin-top:12px">' + T("Sample size (respondents collected)", "Ukuran sampel (responden terkumpul)") + '</label><input type="number" id="sample-size" name="sample-size" min="0">';
}
w("pesan.html", page({ active: "pesan.html", titleEn: "Start your order - Sembery", titleId: "Mulai pesan - Sembery", descEn: "Five-step SmartPLS order form: package, details, research brief, data upload and review.", body: pesanBody, helpFloat: true }));

// ---------- WAITING LIST ----------
const waitingBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Waiting list", "Waiting list") + "</h1>",
'<div class="split">',
"<div>",
'<p class="measure">' + T("Slots are full right now, so we are not taking payment - anyone can join the list free. When a slot opens we message you on WhatsApp and email; your claim window is " + claimSpan() + " hours (proposed, OPEN) before we offer the slot to the next person.", "Slot sedang penuh, jadi kami tidak mengambil pembayaran - siapa pun bisa masuk daftar secara gratis. Saat slot terbuka kami kabari lewat WhatsApp dan email; jendela klaimmu " + claimSpan() + " jam (usulan, OPEN) sebelum slot ditawarkan ke orang berikutnya.") + "</p>",
'<form id="waiting-form">',
'<div class="form-grid">',
field("wl-name", "Full name", "Nama lengkap", '<input type="text" id="wl-name" name="wl-name" required autocomplete="name">'),
field("wl-email", "Email", "Email", '<input type="email" id="wl-email" name="wl-email" required autocomplete="email">'),
field("wl-wa", "WhatsApp (active)", "WhatsApp (aktif)", '<input type="tel" id="wl-wa" name="wl-wa" required autocomplete="tel">'),
'<div class="field"><label for="wl-package">' + T("Package you are waiting for", "Paket yang kamu tunggu") + '</label><select id="wl-package" name="wl-package"><option>Basic</option><option>Advanced</option></select></div>',
"</div>",
'<button class="btn btn-primary" type="submit">' + T("Join the waiting list", "Masuk waiting list") + "</button>",
"</form>",
'<div class="notice notice-accent" data-reveal id="waiting-done" hidden style="margin-top:18px"><p>' + T("You are on the list (prototype demo - no live queue number is shown because this demo has no real queue). In production your confirmation states your real position and the real earliest start estimate. No payment was taken. To leave the list, reply to your confirmation message.", "Kamu sudah masuk daftar (demo prototipe - tidak ada nomor antrean live karena demo ini tidak punya antrean asli). Di produksi konfirmasimu menyatakan posisi asli dan estimasi mulai paling awal yang asli. Tidak ada pembayaran yang diambil. Untuk keluar daftar, balas pesan konfirmasimu.") + "</p></div>",
"</div>",
"<div>" + clockArt() + "</div>",
"</div>",
'<div class="card" data-reveal style="margin-top:30px;max-width:680px"><h2 data-reveal>' + T("When the list itself is full", "Saat daftarnya sendiri penuh") + "</h2>",
"<p>" + T("The list reopens on a published date, and an email capture reopens with it. Leave your email and we will tell you the moment it does.", "Daftar dibuka lagi pada tanggal yang diterbitkan, dan penangkapan email dibuka bersamanya. Tinggalkan emailmu dan kami kabari saat itu tiba.") + "</p>",
'<form id="kabari-form"><div class="field"><label for="kabari-email">Email</label><input type="email" id="kabari-email" required placeholder="you@example.com"></div>',
'<button class="btn btn-secondary" type="submit">' + T("Notify me", "Kabari saya") + "</button>",
'<p id="kabari-done" hidden style="margin-top:12px"></p></form></div>',
"</section>"
]);
w("waiting-list.html", page({ active: "waiting-list.html", titleEn: "Waiting list - Sembery", titleId: "Waiting list - Sembery", descEn: "Join the waiting list free when slots are full. No payment until a slot opens for you.", body: waitingBody }));

// ---------- KLAIM ----------
const klaimBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Claim your slot", "Klaim slotmu") + "</h1>",
'<div data-state-panel="waiting">',
'<div class="notice notice-accent" data-reveal><p>' + T("A slot is being held for you under this link. Confirm within your claim window to keep it - we notify the next person after it expires. Prototype demo: state previews use ?state=expired or ?state=invalid.", "Slot sedang ditahan untukmu lewat link ini. Konfirmasi dalam jendela klaimmu untuk mempertahankannya - kami kabari orang berikutnya setelah berakhir. Demo prototipe: pratinjau status memakai ?state=expired atau ?state=invalid.") + "</p></div>",
'<div class="card" data-reveal style="max-width:640px"><h2 data-reveal>' + T("Your reserved offer", "Penawaran yang direservasi untukmu") + "</h2>",
'<p>' + T("Package: ", "Paket: ") + "<strong>Basic</strong> (" + T("example", "contoh") + ') \u00B7 <span data-cfg-price="basic">Rp -</span></p>',
"<p>" + T("Time left to claim:", "Sisa waktu klaim:") + '</p><p class="countdown" id="claim-countdown" aria-live="polite">--:--</p>',
'<p><a class="btn btn-primary" href="pesan.html">' + T("Continue: upload data and review", "Lanjut: unggah data dan tinjau") + "</a></p>",
"<p>" + T("Continuing takes you through data upload and review, then payment. Your slot is only confirmed after payment - sharing this link shares your claim.", "Melanjutkan membawamu ke unggah data dan tinjau, lalu pembayaran. Slotmu baru terkonfirmasi setelah pembayaran - membagikan link ini berarti membagikan klaimmu.") + "</p></div>",
"</div>",
'<div class="notice" data-reveal data-state-panel="expired" hidden><h2 data-reveal>' + T("Claim time expired", "Waktu klaim habis") + "</h2><p>" + T("The hold on this link has ended and the slot was offered to the next person - nothing was charged. You can rejoin the waiting list at the back of the queue.", "Penahanan link ini sudah berakhir dan slot ditawarkan ke orang berikutnya - tidak ada biaya apa pun. Kamu bisa masuk lagi di urutan belakang waiting list.") + '</p><p><a class="btn btn-secondary" href="waiting-list.html">' + T("Rejoin the waiting list", "Masuk lagi waiting list") + "</a></p></div>",
'<div class="notice" data-reveal data-state-panel="invalid" hidden><h2 data-reveal>' + T("This link is not valid", "Link ini tidak valid") + "</h2><p>" + T("The claim link may have been copied incorrectly or already used. Check the original message from us, or contact us with your email and WhatsApp number.", "Link klaim mungkin tersalin salah atau sudah dipakai. Periksa pesan asli dari kami, atau hubungi kami dengan email dan nomor WhatsApp-mu.") + '</p><p><a class="btn btn-secondary" href="kontak.html">' + T("Contact us", "Hubungi kami") + "</a></p></div>",
"</section>"
]);
w("klaim.html", page({ active: "klaim.html", titleEn: "Claim your slot - Sembery", titleId: "Klaim slotmu - Sembery", descEn: "Confirm a waiting-list slot offer before your claim window expires.", body: klaimBody }));

// ---------- BAYAR ----------
function payPanel(state, inner) {
  return '<div data-state-panel="' + state + '"' + (state === "waiting" ? "" : " hidden") + ">" + inner + "</div>";
}
const bayarBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Payment", "Pembayaran") + "</h1>",
payPanel("waiting", J([
'<div class="split">',
'<div><div class="card" data-reveal><h2 data-reveal>' + T("Order summary", "Ringkasan pesanan") + "</h2>",
"<p>" + T("Order ID: ", "ID pesanan: ") + '<strong data-order-id>SMB-DEMO</strong></p>',
"<p>" + T("Package: ", "Paket: ") + '<strong>Basic</strong> \u00B7 <span data-cfg-price="basic">Rp -</span> (' + T("example", "contoh") + ")</p>",
"<p>" + T("Prototype demo: no real payment is processed on this page. In production only actually-enabled methods appear here (the provider decision is OPEN - Midtrans is the leading candidate, manual transfer or virtual account as fallbacks).", "Demo prototipe: tidak ada pembayaran asli yang diproses di halaman ini. Di produksi hanya metode yang benar-benar aktif yang muncul di sini (keputusan penyedia masih OPEN - Midtrans kandidat utama, transfer manual atau virtual account sebagai cadangan).") + "</p></div>",
'<div class="circuit-box" data-reveal style="margin-top:18px"><h3>' + T("How payment will work", "Cara pembayaran nanti") + "</h3>",
'<ul class="check-list">',
"<li>" + ic("check") + T("Choose an enabled method and follow its instructions; for manual transfer you get a unique amount or reference code and upload proof.", "Pilih metode aktif dan ikuti instruksinya; untuk transfer manual kamu mendapat nominal unik atau kode referensi dan mengunggah bukti.") + "</li>",
"<li>" + ic("lock") + T("Payment is handled by the provider - we never see your card details.", "Pembayaran ditangani penyedia - kami tidak pernah melihat detail kartumu.") + "</li>",
"<li>" + ic("clock") + T("Your slot is confirmed only after payment is confirmed; a short soft hold prevents double-selling (hold timing OPEN, to confirm with Jeremy).", "Slotmu terkonfirmasi hanya setelah pembayaran terkonfirmasi; penahanan singkat mencegah penjualan ganda (waktu tahan OPEN, dikonfirmasi dengan Jeremy).") + "</li>",
"</ul></div></div>",
'<div><p>' + T("Soft-hold timer (demo):", "Timer penahanan (demo):") + '</p><p class="countdown" id="hold-countdown" aria-live="polite">--:--</p>',
"<p>" + T("Status refreshes automatically in production. Manual transfer confirmation time is OPEN.", "Status diperbarui otomatis di produksi. Waktu konfirmasi transfer manual masih OPEN.") + "</p>",
'<div class="notice" data-reveal><p><strong>' + T("Prototype state previews:", "Pratinjau status prototipe:") + "</strong> " + T("paid, expired, failed (links below).", "paid, expired, failed (link di bawah).") + '<br><a href="bayar.html?state=paid">paid</a> \u00B7 <a href="bayar.html?state=expired">expired</a> \u00B7 <a href="bayar.html?state=failed">failed</a></p></div>',
"</div></div>"
])),
payPanel("paid", '<div class="notice notice-accent" data-reveal><h2 data-reveal>' + T("Payment received", "Pembayaran diterima") + '</h2><p>' + T("Prototype demo state - in production this page redirects here automatically once payment confirms. Order ID: ", "Status demo prototipe - di produksi halaman ini beralih otomatis ke sini setelah pembayaran terkonfirmasi. ID pesanan: ") + '<strong data-order-id>SMB-DEMO</strong></p><p><a class="btn btn-primary" href="pesanan.html">' + T("See your confirmation", "Lihat konfirmasimu") + "</a></p></div>"),
payPanel("expired", '<div class="notice" data-reveal><h2 data-reveal>' + T("Payment time expired", "Waktu pembayaran habis") + "</h2><p>" + T("The hold on this order ended before payment completed, so no slot is reserved and nothing was charged. You can start again from the waiting list - at the front if the slot could not be sold, with no charge either way.", "Penahanan pesanan ini berakhir sebelum pembayaran selesai, jadi tidak ada slot yang direservasi dan tidak ada biaya. Kamu bisa mulai lagi dari waiting list - di depan bila slot tidak terjual, tanpa biaya dalam hal apa pun.") + '</p><p><a class="btn btn-secondary" href="waiting-list.html">' + T("Join the waiting list", "Masuk waiting list") + "</a></p></div>"),
payPanel("failed", '<div class="notice notice-error" data-reveal><h2 data-reveal>' + T("Payment did not go through", "Pembayaran gagal") + "</h2><p>" + T("The provider reported a failure and no slot is reserved. Try again, or message us on WhatsApp and we will sort it out together - keep your order ID handy.", "Penyedia melaporkan kegagalan dan tidak ada slot yang direservasi. Coba lagi, atau chat kami di WhatsApp dan kita selesaikan bersama - siapkan ID pesananmu.") + '</p><p><a class="btn btn-secondary" href="bayar.html">' + T("Try again", "Coba lagi") + '</a> \u00B7 <a href="kontak.html">' + T("Contact us", "Hubungi kami") + "</a></p></div>"),
'<p style="margin-top:20px">' + T("Questions about this payment? WhatsApp ", "Pertanyaan soal pembayaran ini? WhatsApp ") + '<span data-cfg="whatsapp">{{WHATSAPP_NUMBER}}</span>' + T(" with your order ID, or use ", " dengan ID pesananmu, atau pakai ") + '<a href="kontak.html">' + T("the contact page", "halaman kontak") + "</a>.</p>",
"</section>"
]);
w("bayar.html", page({ active: "bayar.html", titleEn: "Payment - Sembery", titleId: "Pembayaran - Sembery", descEn: "Pay for a reserved Sembery slot with live status and clear method instructions.", body: bayarBody, helpFloat: true }));

function tli(n, cls, enT, idT, enX, idX) {
  return '<li class="' + cls + '"><span class="dot">' + n + '</span><div><h3>' + T(enT, idT) + "</h3><p>" + T(enX, idX) + "</p></div></li>";
}
// ---------- PESANAN (confirmation) ----------
const pesananBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Payment received - thank you", "Pembayaran diterima - terima kasih") + "</h1>",
'<div class="notice notice-accent" data-reveal><p>' + T("Prototype demo confirmation (no real payment was processed). In production this page confirms your paid order with its calculated dates.", "Konfirmasi demo prototipe (tidak ada pembayaran asli yang diproses). Di produksi halaman ini mengkonfirmasi pesanan berbayarmu dengan tanggal yang dihitung.") + "</p></div>",
'<div class="card" data-reveal style="max-width:680px"><p>' + T("Order ID: ", "ID pesanan: ") + '<strong data-order-id>SMB-DEMO</strong> <button type="button" class="btn btn-secondary btn-sm" id="copy-order">' + T("Copy", "Salin") + "</button></p>",
"<p>" + T("Estimated start: ", "Estimasi mulai: ") + '<strong id="est-start">-</strong></p>',
"<p>" + T("Estimated delivery: ", "Estimasi selesai: ") + '<strong id="est-due">-</strong> ' + T("(about " + daysSpan() + " days after start in the example config; working-vs-calendar basis OPEN)", "(sekitar " + daysSpan() + " hari setelah mulai pada config contoh; dasar hari kerja vs kalender OPEN)") + "</p></div>",
"<h2 data-reveal>" + T("What happens next", "Selanjutnya") + "</h2>",
'<ol class="timeline" data-reveal>',
tli(1, "done", "We check your data and model", "Kami memeriksa data dan modelmu", "Template, completeness and identifiers - problems come back to you clearly before processing.", "Template, kelengkapan, dan identifier - masalah dikembalikan dengan jelas sebelum pengolahan."),
tli(2, "current", "Processing and review", "Pengolahan dan review", "SmartPLS processing, then independent review. You can follow each stage on the status page.", "Pengolahan SmartPLS, lalu review independen. Kamu bisa mengikuti setiap tahap di halaman status."),
tli(3, "", "Delivery", "Pengiriman", "Secure expiring download links on your order page, plus your interpretation if ordered.", "Link unduhan aman yang kedaluwarsa di halaman pesananmu, plus interpretasimu bila dipesan."),
"</ol>",
"<p>" + T("Anything we still need from you (for example a data fix) will always be shown here and sent to your WhatsApp and email with your order ID.", "Apa pun yang masih kami butuhkan darimu (misalnya perbaikan data) selalu ditampilkan di sini dan dikirim ke WhatsApp dan emailmu dengan ID pesanan.") + "</p>",
'<p><a class="btn btn-primary" href="status.html">' + T("Track your order", "Lacak pesananmu") + '</a> <a class="btn btn-secondary" href="komunitas.html">Discord</a> <a class="btn btn-secondary" href="kontak.html">WhatsApp</a></p>',
"</section>"
]);
w("pesanan.html", page({ active: "pesanan.html", titleEn: "Order confirmation - Sembery", titleId: "Konfirmasi pesanan - Sembery", descEn: "Payment received: your order ID, estimated dates and what happens next.", body: pesananBody }));

// ---------- STATUS ----------
function statusTimeline(current) {
  const names = [["Paid", "Terbayar"], ["In progress", "Diproses"], ["In review", "Direview"], ["Revise", "Revisi"], ["Delivered", "Terkirim"]];
  return '<ol class="timeline" data-reveal>' + names.map(function (n, i) {
    const cls = i < current ? "done" : (i === current ? "current" : "");
    return '<li class="' + cls + '"><span class="dot">' + (i + 1) + "</span><div><h3>" + T(n[0], n[1]) + "</h3></div></li>";
  }).join(NL) + "</ol>";
}
const statusBody = J([
'<section class="wrap section-tight">',
"<h1 data-reveal>" + T("Check your order status", "Cek status pesananmu") + "</h1>",
'<p class="measure">' + T("No account needed: your non-guessable order ID plus the email you ordered with. Lookups are rate-limited and wrong combinations get a generic error. Prototype demo: any ID of 4+ characters with a valid-looking email shows the timeline; state previews use ?state=delivered, ?state=late or ?state=revision.", "Tidak perlu akun: ID pesananmu yang sulit ditebak plus email saat memesan. Pencarian dibatasi dan kombinasi salah mendapat error generik. Demo prototipe: ID apa pun 4+ karakter dengan email yang tampak valid menampilkan timeline; pratinjau status memakai ?state=delivered, ?state=late, atau ?state=revision.") + "</p>",
'<form id="status-form" style="max-width:560px">',
field("status-id", "Order ID", "ID pesanan", '<input type="text" id="status-id" name="status-id" required placeholder="SMB-XXXXXX">'),
field("status-email", "Email used at checkout", "Email saat memesan", '<input type="email" id="status-email" name="status-email" required autocomplete="email">'),
'<button class="btn btn-primary" type="submit">' + T("Look up status", "Lihat status") + "</button>",
'<div class="notice notice-error" data-reveal id="status-error" hidden style="margin-top:16px"><p>' + T("We could not match that order ID and email combination. Check both and try again - order IDs start with SMB-.", "Kami tidak bisa mencocokkan kombinasi ID pesanan dan email itu. Periksa keduanya dan coba lagi - ID pesanan diawali SMB-.") + "</p></div>",
"</form>",
'<div id="status-result" hidden style="margin-top:30px">',
"<h2 data-reveal>" + T("Order ", "Pesanan ") + '<span data-order-id>SMB-DEMO</span></h2>',
'<div data-status-panel="progress">' + statusTimeline(1) + "<p>" + T("Estimated delivery: ", "Estimasi selesai: ") + '<strong id="est-due">-</strong> (' + T("about " + daysSpan() + " days from start, example", "sekitar " + daysSpan() + " hari dari mulai, contoh") + ")</p></div>",
'<div data-status-panel="delivered" hidden>' + statusTimeline(4) +
'<div class="notice notice-accent" data-reveal><p>' + T("Delivered. Your download links are secure and expire (prototype demo - links activate in production).", "Terkirim. Link unduhanmu aman dan kedaluwarsa (demo prototipe - link aktif di produksi).") + '</p><p><a class="btn btn-secondary" href="#" aria-disabled="true">' + T("Download results (demo)", "Unduh hasil (demo)") + "</a></p></div>" +
'<form id="revision-form"><div class="field"><label for="rev-text">' + T("Request a revision (within the included limit)", "Minta revisi (dalam batas yang termasuk)") + '</label><textarea id="rev-text" name="rev-text" required></textarea></div><button class="btn btn-secondary" type="submit">' + T("Send revision request", "Kirim permintaan revisi") + "</button>" +
'<p class="notice notice-accent" data-reveal id="revision-done" hidden style="margin-top:14px">' + T("Revision request noted (prototype demo). Publishing a testimonial is always optional and only with your explicit consent checkbox at delivery.", "Permintaan revisi tercatat (demo prototipe). Menerbitkan testimoni selalu opsional dan hanya dengan checkbox persetujuan eksplisit darimu saat pengiriman.") + "</p></form></div>",
'<div data-status-panel="late" hidden>' + statusTimeline(1) +
'<div class="notice notice-error" data-reveal><p><strong>' + T("This order is running late.", "Pesanan ini terlambat.") + "</strong> " + T("Under the lateness policy you are entitled to the published compensation for this delay - see the policy page for tiers (amounts OPEN until published) and how to claim.", "Menurut kebijakan keterlambatan kamu berhak atas kompensasi terbit untuk keterlambatan ini - lihat halaman kebijakan untuk tingkatannya (nominal OPEN sampai diterbitkan) dan cara klaim.") + ' <a href="kebijakan.html">' + T("Lateness and refund policy", "Kebijakan keterlambatan dan refund") + "</a></p></div></div>",
'<div data-status-panel="revision" hidden>' + statusTimeline(3) +
"<p>" + T("Revision in progress: we are re-checking the processing against your original brief. New estimate: about " + daysSpan() + " days (example).", "Revisi berjalan: kami memeriksa ulang pengolahan terhadap brief awalmu. Estimasi baru: sekitar " + daysSpan() + " hari (contoh).") + "</p></div>",
"</div>",
"</section>"
]);
w("status.html", page({ active: "status.html", titleEn: "Order status - Sembery", titleId: "Status pesanan - Sembery", descEn: "Look up your Sembery order by ID and email - no account needed.", body: statusBody }));

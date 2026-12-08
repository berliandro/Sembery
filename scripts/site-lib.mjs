// Shared static-site library: shell, icons and WORLD illustrations.
// Generated into every page by scripts/build-*.mjs. Value-free: all
// numbers come from assets/config.js at runtime (single source).
export function escAttr(s) {
  return String(s).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
export function T(en, id) {
  return '<span data-id="' + escAttr(id) + '">' + en + "</span>";
}
const ICONS = {
  arrow: "arrow-right",
  check: "check",
  clock: "clock",
  shield: "shield-check",
  upload: "upload",
  download: "download",
  chat: "message-circle",
  gear: "settings",
  search: "search",
  file: "file-text",
  lock: "lock",
  cal: "calendar",
  users: "users",
  chev: "chevron-down",
  x: "x",
  alert: "circle-alert",
  box: "package",
  send: "send",
  sparkle: "sparkles"
};
export function ic(name, cls) {
  const icon = ICONS[name] || "check";
  return '<i data-lucide="' + icon + '" class="ic ' + (cls || "") + '" aria-hidden="true"></i>';
}
export function berryMark() {
  return '<i data-lucide="grape" class="brand-ic" aria-hidden="true"></i>';
}
export function heroArt() {
  return [
    '<div class="hero-artifact">',
    '<span class="ambient-orb orb-a" aria-hidden="true"></span><span class="ambient-orb orb-b" aria-hidden="true"></span>',
    '<div class="artifact artifact-back artifact-a" aria-hidden="true"><div class="artifact-surface">',
    '<p class="artifact-head"><i data-lucide="git-branch" class="ic"></i>PATHS</p>',
    '<p class="artifact-row"><span>Trust</span><i data-lucide="arrow-right" class="ic"></i><span>Satisfaction</span><b>β .42</b></p>',
    '<p class="artifact-row"><span>Satisfaction</span><i data-lucide="arrow-right" class="ic"></i><span>Loyalty</span><b>β .57</b></p>',
    "</div></div>",
    '<div class="artifact artifact-back artifact-b" aria-hidden="true"><div class="artifact-surface">',
    '<p class="artifact-head"><i data-lucide="shield-check" class="ic"></i>RELIABILITY</p>',
    '<div class="tele-row"><span>AVE</span><span class="tele-bar"><span style="width:58%"></span></span><b>.58</b></div>',
    '<div class="tele-row"><span>CR</span><span class="tele-bar"><span style="width:87%"></span></span><b>.87</b></div>',
    "</div></div>",
    '<div class="artifact artifact-main"><div class="artifact-surface">',
    '<div class="artifact-top"><span class="artifact-badge"><i data-lucide="activity" class="ic"></i>MODEL OUTPUT</span><span class="artifact-status"><span class="status-dot"></span>IN REVIEW</span></div>',
    '<p class="artifact-title">Satisfaction <span>4 indicators · example</span></p>',
    '<div class="tele-row"><span>Loading</span><span class="tele-bar"><span style="width:81%"></span></span><b>.81</b></div>',
    '<div class="tele-row"><span>AVE</span><span class="tele-bar"><span style="width:58%"></span></span><b>.58</b></div>',
    '<div class="tele-row"><span>R²</span><span class="tele-bar"><span style="width:47%"></span></span><b>.47</b></div>',
    '<div class="artifact-foot"><span class="artifact-badge"><i data-lucide="shield-check" class="ic"></i>REVIEWER CHECKED</span><span class="artifact-note">EXAMPLE DATA</span></div>',
    "</div></div>",
    "</div>"
  ].join("");
}
export function semDiagram() {
  function node(label, cls) {
    return '<div class="sem-node ' + (cls || "") + '"><p>' + label + '</p><div class="sem-inds"><span></span><span></span><span></span></div></div>';
  }
  function arrow(beta) {
    return '<div class="sem-arrow"><i data-lucide="arrow-right" class="ic"></i><small>β ' + beta + "</small></div>";
  }
  return '<div class="sem-flow" role="img" aria-label="Illustrative SEM path diagram: Service quality to Satisfaction to Loyalty, Trust below Satisfaction">' +
    '<div class="sem-row">' + node("Service quality") + arrow(".42") + node("Satisfaction", "accent") + arrow(".57") + node("Loyalty") + "</div>" +
    '<div class="sem-trust"><span class="sem-link"></span>' + node("Trust", "dashed") + "</div></div>";
}
export function circuitArt(center) {
  const icon = center === "lock" ? "lock" : center === "shield" ? "shield-check" : "sparkles";
  return '<div class="circuit-art" role="img" aria-label="Secure data flow illustration">' +
    '<span class="circuit-node node-l"></span><span class="circuit-node node-r"></span>' +
    '<span class="circuit-medallion"><i data-lucide="' + icon + '" class="ic"></i></span></div>';
}
export function clockArt() {
  return '<div class="clock-art" role="img" aria-label="Waiting list clock above a small queue">' +
    '<span class="circuit-medallion clock-medallion"><i data-lucide="clock" class="ic"></i></span>' +
    '<div class="queue-row" aria-hidden="true">' +
    '<i data-lucide="user" class="ic ic-lg queue-first"></i><i data-lucide="user" class="ic ic-lg"></i><i data-lucide="user" class="ic ic-lg"></i><i data-lucide="user" class="ic ic-lg"></i>' +
    "</div></div>";
}
export function chatArt() {
  return '<div class="chat-art" role="img" aria-label="Community chat illustration">' +
    '<div class="chat-bubble"><span class="chat-dot hot"></span><span class="chat-dot"></span><span class="chat-dot"></span></div>' +
    '<div class="chat-bubble alt"><span class="chat-dot hot"></span><span class="chat-dot"></span><span class="chat-dot"></span></div>' +
    '<i data-lucide="settings" class="chat-gear" aria-hidden="true"></i></div>';
}
export function doodleArt() {
  return '<div class="doodle-art" role="img" aria-label=""><i data-lucide="grape" class="ic" aria-hidden="true"></i></div>';
}
const NAV = [
  ["layanan.html", "Services", "Layanan"],
  ["cara-kerja.html", "How it works", "Cara kerja"],
  ["tentang.html", "About", "Tentang"],
  ["faq.html", "FAQ", "FAQ"],
  ["komunitas.html", "Community", "Komunitas"]
];
export function header(active) {
  const links = NAV.map(function (n) {
    const cur = n[0] === active ? ' aria-current="page"' : "";
    return '<a href="' + n[0] + '"' + cur + ">" + T(n[1], n[2]) + "</a>";
  }).join("");
  return [
    '<a class="skip" href="#main">' + T("Skip to content", "Lewati ke konten") + "</a>",
    '<header class="top"><div class="wrap top-in">',
    '<a class="brand" href="index.html" aria-label="Sembery home">' + berryMark() + "<span>Sembery</span></a>",
    '<button class="menu-btn" id="menu-btn" type="button" aria-expanded="false" aria-controls="main-nav">' + T("Menu", "Menu") + "</button>",
    '<nav class="main-nav" id="main-nav" aria-label="Main">' + links + "</nav>",
    '<span class="chip" data-capacity role="status">Slots: check at ordering</span>',
    '<a class="btn btn-primary btn-sm" href="pesan.html">' + T("Order now", "Pesan sekarang") + "</a>",
    "</div></header>"
  ].join("");
}
export function footer() {
  const explore = NAV.map(function (n) {
    return '<li><a href="' + n[0] + '">' + T(n[1], n[2]) + "</a></li>";
  }).join("");
  return [
    '<footer class="footer"><div class="wrap">',
    '<div class="footer-grid">',
    "<div>",
    '<a class="brand" href="index.html" style="margin-bottom:12px">' + berryMark() + "<span>Sembery</span></a>",
    "<p>" + T("SmartPLS (PLS-SEM) processing for students: your data, reviewed results, reported exactly as they are.", "Pengolahan SmartPLS (PLS-SEM) untuk mahasiswa: data kamu, hasil yang direview, dilaporkan apa adanya.") + "</p>",
    "<p><em>" + T("Sembari kamu fokus nulis, datanya kami olah.", "Sembari kamu fokus nulis, datanya kami olah.") + "</em></p>",
    "</div>",
    "<div><h3>" + T("Explore", "Jelajahi") + "</h3><ul>" + explore +
      '<li><a href="resources.html">' + T("Data template", "Template data") + "</a></li>" +
      '<li><a href="status.html">' + T("Check order status", "Cek status pesanan") + "</a></li></ul></div>",
    "<div><h3>" + T("Legal", "Legal") + "</h3><ul>" +
      '<li><a href="syarat.html">' + T("Terms and conditions", "Syarat dan ketentuan") + "</a></li>" +
      '<li><a href="privasi.html">' + T("Privacy policy", "Kebijakan privasi") + "</a></li>" +
      '<li><a href="kebijakan.html">' + T("Lateness and refunds", "Keterlambatan dan refund") + "</a></li></ul></div>",
    "<div><h3>" + T("Contact", "Kontak") + "</h3><ul>" +
      '<li><a data-cfg-link="email" data-cfg="email" href="#">halo@sembery.example</a></li>' +
      '<li><a href="kontak.html">' + T("WhatsApp: ", "WhatsApp: ") + '<span data-cfg="whatsapp">{{WHATSAPP_NUMBER}}</span></a></li>' +
      '<li><a href="komunitas.html">Discord</a></li>' +
      '<li><a href="kontak.html">' + T("All contact options", "Semua kontak") + "</a></li></ul>",
    "<p>" + T("We only collect what an order needs. See the privacy policy for retention and deletion.", "Kami hanya mengumpulkan yang dibutuhkan pesanan. Lihat kebijakan privasi untuk retensi dan penghapusan.") + "</p>",
    "</div>",
    "</div>",
    '<div class="footer-bottom">',
    "<span>" + T("Copyright", "Hak cipta") + ' <span data-cfg="year">2026</span> Sembery. ' + T("Prototype figures are labelled example until real data goes live.", "Angka prototipe berlabel contoh sampai data asli live.") + "</span>",
    '<span class="lang-toggle" role="group" aria-label="Language / Bahasa">',
    '<button type="button" id="lang-en" aria-pressed="true">EN</button>',
    '<button type="button" id="lang-id" aria-pressed="false">ID</button>',
    "</span>",
    "</div>",
    "</div></footer>"
  ].join("");
}
export function page(opts) {
  const help = opts.helpFloat
    ? '<a class="help-float" href="kontak.html">' + ic("chat") + T("Help on WhatsApp", "Bantuan WhatsApp") + "</a>"
    : "";
  const lines = [
    "<!doctype html>",
    '<html lang="en">',
    "<head>",
    '<meta charset="utf-8">',
    '<meta name="viewport" content="width=device-width, initial-scale=1">',
    '<script>document.documentElement.classList.add("js");</script>',
    '<title data-title-en="' + escAttr(opts.titleEn) + '" data-title-id="' + escAttr(opts.titleId) + '">' + escAttr(opts.titleEn) + "</title>",
    '<meta name="description" content="' + escAttr(opts.descEn) + '">',
    '<meta name="theme-color" content="#090a0f">',
    '<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns=%27http://www.w3.org/2000/svg%27 viewBox=%270 0 32 32%3E%3Ccircle cx=%2716%27 cy=%2716%27 r=%2711%27 fill=%27%23E2FF54%27/%3E%3C/svg%3E">',
    '<link rel="preconnect" href="https://fonts.googleapis.com">',
    '<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>',
    '<link href="https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@400;500;600;700&family=Space+Mono:wght@400;700&family=Syne:wght@700&display=swap" rel="stylesheet">',
    '<link rel="stylesheet" href="assets/tokens.css">',
    '<link rel="stylesheet" href="assets/site.css">',
    "</head>",
    "<body>",
    header(opts.active || ""),
    '<main id="main">',
    opts.body,
    "</main>",
    footer(),
    help,
    '<script src="https://unpkg.com/lucide@latest"></script>',
    '<script src="assets/config.js"></script>',
    '<script src="assets/site.js" defer></script>',
    "<script>",
    "if (!('IntersectionObserver' in window)) {",
    "  document.querySelectorAll('[data-reveal]').forEach(function (el) { el.classList.add('is-visible'); });",
    "} else {",
    "  const observer = new IntersectionObserver((entries) => {",
    "    entries.forEach(entry => {",
    "      if (entry.isIntersecting) {",
    "        entry.target.classList.add('is-visible');",
    "        observer.unobserve(entry.target);",
    "      }",
    "    });",
    "  }, { threshold: 0.12, rootMargin: '0px 0px -40px 0px' });",
    "  document.querySelectorAll('[data-reveal]').forEach(el => observer.observe(el));",
    "}",
    "</script>",
    "</body>",
    "</html>"
  ];
  return lines.join(String.fromCharCode(10)) + String.fromCharCode(10);
}

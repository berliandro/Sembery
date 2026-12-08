/* Sembery shared behaviour: config rendering, EN/ID toggle, menu,
   price calculator, order stepper, countdowns, demo state panels.
   All visitor numbers come from assets/config.js (single source). */
(function () {
  "use strict";
  var CFG = window.SEMBERY_CONFIG || {};
  var lang = "en";
  try { lang = window.localStorage.getItem("sembery-lang") || "en"; } catch (e) {}
  if (lang !== "id" && lang !== "en") lang = "en";

  function t(en, id) { return lang === "id" ? id : en; }
  function money(n) {
    var s = String(Math.round(n));
    var out = "";
    while (s.length > 3) { out = "." + s.slice(-3) + out; s = s.slice(0, -3); }
    return (CFG.currency || "Rp") + s + out;
  }
  function ex() { return (CFG.exampleLabel || {})[lang] || "example"; }

  function capacityText() {
    var c = CFG.capacity || {};
    if (c.state === "example-open") {
      return t(c.slotsOpenExample + " slots open", c.slotsOpenExample + " slot terbuka") + " \u00B7 " + ex();
    }
    if (c.state === "full") {
      return t("Slots full - waiting list open", "Slot penuh - waiting list dibuka");
    }
    return t("Slot check at ordering", "Pengecekan slot saat pesan");
  }

  function renderConfigTexts() {
    document.querySelectorAll("[data-capacity]").forEach(function (el) {
      el.textContent = capacityText();
    });
    document.querySelectorAll("[data-cfg]").forEach(function (el) {
      var k = el.getAttribute("data-cfg");
      if (k === "email") { el.textContent = (CFG.contacts || {}).email || ""; }
      if (k === "whatsapp") { el.textContent = (CFG.contacts || {}).whatsappDisplay || ""; }
      if (k === "responseHours") { el.textContent = (CFG.contacts || {}).responseHours || ""; }
      if (k === "retention") { el.textContent = CFG.retentionPeriod || ""; }
      if (k === "year") { el.textContent = String(new Date().getFullYear()); }
    });
    document.querySelectorAll("[data-cfg-link]").forEach(function (el) {
      var k = el.getAttribute("data-cfg-link");
      if (k === "email") el.setAttribute("href", "mailto:" + ((CFG.contacts || {}).email || ""));
    });
    document.querySelectorAll("[data-cfg-price]").forEach(function (el) {
      var k = el.getAttribute("data-cfg-price");
      if (CFG.packages && CFG.packages[k]) el.textContent = money(CFG.packages[k].priceIdr);
    });
    document.querySelectorAll("[data-cfg-addon]").forEach(function (el) {
      var k = el.getAttribute("data-cfg-addon");
      if (k === "interpretation") el.textContent = money((CFG.addons || {}).interpretationIdr || 0);
      if (k === "expressPercent") el.textContent = "+" + ((CFG.addons || {}).expressPercent || 0) + "% \u00B7 " + ex();
    });
    document.querySelectorAll("[data-cfg-days]").forEach(function (el) {
      el.textContent = String(((CFG.turnaround || {}).standardDays) || "{{turnaround}}");
    });
    document.querySelectorAll("[data-cfg-claim]").forEach(function (el) {
      el.textContent = String(((CFG.capacity || {}).claimWindowHours) || "{{claim_window}}");
    });
    document.querySelectorAll("[data-cfg-filemb]").forEach(function (el) {
      el.textContent = String(CFG.fileSizeLimitMb || "{{file_limit}}");
    });
    document.querySelectorAll("[data-flag]").forEach(function (el) {
      var k = el.getAttribute("data-flag");
      if (CFG.flags && CFG.flags[k] === false) el.remove();
    });
    updateTotals();
  }

  function updateTotals() {
    var wrap = document.querySelector("[data-calculator]");
    if (!wrap) return;
    var pkgInput = wrap.querySelector('input[name="pkg"]:checked');
    var base = 1000000;
    var pkgName = "Basic";
    if (pkgInput) {
      var key = pkgInput.getAttribute("data-pkg");
      if (CFG.packages && CFG.packages[key]) {
        base = CFG.packages[key].priceIdr;
        pkgName = lang === "id" ? CFG.packages[key].nameId : CFG.packages[key].nameEn;
      }
    }
    var total = base;
    var interp = wrap.querySelector('[data-addon="interpretation"]');
    if (interp && interp.checked) total += (CFG.addons || {}).interpretationIdr || 0;
    var express = wrap.querySelector('[data-addon="express"]');
    if (express && express.checked) {
      total = Math.round(total * (1 + ((CFG.addons || {}).expressPercent || 0) / 100));
    }
    wrap.querySelectorAll("[data-total]").forEach(function (el) { el.textContent = money(total); });
    wrap.querySelectorAll("[data-total-label]").forEach(function (el) {
      el.textContent = t("Example total", "Total contoh") + " (" + pkgName + ") \u00B7 " + ex();
    });
    var lineBasic = wrap.querySelector("[data-line-package]");
    if (lineBasic) lineBasic.textContent = money(base);
    var lineInterp = wrap.querySelector("[data-line-interpretation]");
    if (lineInterp) lineInterp.textContent = interp && interp.checked ? money((CFG.addons || {}).interpretationIdr || 0) : money(0);
    var pct = express && express.checked ? ((CFG.addons || {}).expressPercent || 0) : 0;
    var lineExpress = wrap.querySelector("[data-line-express]");
    if (lineExpress) lineExpress.textContent = "+" + pct + "% \u00B7 " + ex();
    wrap.querySelectorAll("[data-summary-total]").forEach(function (el) { el.textContent = money(total); });
  }

  function applyLang(next) {
    lang = next;
    document.documentElement.lang = next === "id" ? "id" : "en";
    var titleEl = document.querySelector("title[data-title-id]");
    if (titleEl) document.title = next === "id" ? titleEl.getAttribute("data-title-id") : titleEl.getAttribute("data-title-en");
    document.querySelectorAll("[data-id]").forEach(function (el) {
      if (el.dataset.orig === undefined) el.dataset.orig = el.innerHTML;
      el.innerHTML = next === "id" ? el.getAttribute("data-id") : el.dataset.orig;
    });
    document.querySelectorAll("[data-id-aria]").forEach(function (el) {
      if (el.dataset.origAria === undefined) el.dataset.origAria = el.getAttribute("aria-label") || "";
      var v = next === "id" ? el.getAttribute("data-id-aria") : el.dataset.origAria;
      if (v) el.setAttribute("aria-label", v);
    });
    var ben = document.getElementById("lang-en");
    var bid = document.getElementById("lang-id");
    if (ben) ben.setAttribute("aria-pressed", next === "en" ? "true" : "false");
    if (bid) bid.setAttribute("aria-pressed", next === "id" ? "true" : "false");
    try { window.localStorage.setItem("sembery-lang", next); } catch (e) {}
    renderConfigTexts();
  }

  function initMenu() {
    var btn = document.getElementById("menu-btn");
    var nav = document.getElementById("main-nav");
    if (!btn || !nav) return;
    btn.addEventListener("click", function () {
      var open = btn.getAttribute("aria-expanded") === "true";
      btn.setAttribute("aria-expanded", open ? "false" : "true");
      nav.classList.toggle("open", !open);
    });
  }

  function initLangButtons() {
    var ben = document.getElementById("lang-en");
    var bid = document.getElementById("lang-id");
    if (ben) ben.addEventListener("click", function () { applyLang("en"); });
    if (bid) bid.addEventListener("click", function () { applyLang("id"); });
  }

  function initCalculator() {
    var wrap = document.querySelector("[data-calculator]");
    if (!wrap) return;
    wrap.addEventListener("change", updateTotals);
  }

  function fillSummary() {
    var form = document.getElementById("order-form");
    if (!form) return;
    function val(name) { var f = form.querySelector('[name="' + name + '"]'); return f ? String(f.value || "").trim() : ""; }
    function set(id, text) { var el = document.getElementById(id); if (el) el.textContent = text || "-"; }
    var p = form.querySelector('input[name="pkg"]:checked');
    set("summary-package", p ? (lang === "id" ? p.getAttribute("data-pkg-id") : p.getAttribute("data-pkg-en")) : "");
    set("summary-name", val("fullname"));
    set("summary-email", val("email"));
    set("summary-whatsapp", val("whatsapp"));
    set("summary-uni", val("university") + (val("study") ? " - " + val("study") : ""));
    set("summary-title", val("title"));
    var hyps = [];
    form.querySelectorAll(".hyp-row").forEach(function (row) {
      var fromF = row.querySelector('input[name^="hyp-from"]');
      var toF = row.querySelector('input[name^="hyp-to"]');
      var dirF = row.querySelector('select[name^="hyp-dir"]');
      var ha = fromF ? fromF.value.trim() : "";
      var hb = toF ? toF.value.trim() : "";
      if (ha || hb) hyps.push(ha + " -> " + hb + (dirF ? " (" + dirF.value + ")" : ""));
    });
    set("summary-hyp", hyps.join("; "));
    var model = val("model");
    set("summary-model", model.length > 140 ? model.slice(0, 140) + "..." : model);
    var labels = [];
    form.querySelectorAll('input[name="outputs"]:checked').forEach(function (o) {
      var lb = o.closest("label");
      if (lb) labels.push(lb.textContent.trim());
    });
    set("summary-outputs", labels.join("; "));
    var fi = document.getElementById("data-file");
    var fileTxt = "";
    if (fi && fi.files && fi.files[0]) fileTxt = fi.files[0].name + " (" + (fi.files[0].size / 1048576).toFixed(2) + " MB)";
    set("summary-file", fileTxt);
    updateTotals();
  }

  function initStepper() {
    var form = document.getElementById("order-form");
    if (!form) return;
    var panels = Array.prototype.slice.call(form.querySelectorAll(".step-panel"));
    var current = 1;
    var errBox = document.getElementById("step-error");
    function showError(msg) {
      if (!errBox) return;
      errBox.hidden = false;
      errBox.textContent = msg;
    }
    function hideError() { if (errBox) errBox.hidden = true; }
    function validate(panel) {
      var fields = panel.querySelectorAll("input[required], textarea[required], select[required]");
      for (var i = 0; i < fields.length; i++) {
        var f = fields[i];
        if (f.type === "checkbox") { if (!f.checked) { f.focus(); return false; } continue; }
        if (!f.checkValidity() || !String(f.value || "").trim()) { f.focus(); return false; }
      }
            var groups = panel.querySelectorAll('[data-require-one]');
      for (var g = 0; g < groups.length; g++) {
        var gn = groups[g].getAttribute('data-require-one');
        if (!panel.querySelector('input[name="' + gn + '"]:checked')) { var gf = panel.querySelector('input[name="' + gn + '"]'); if (gf) gf.focus(); return false; }
      }
            var hypRows = panel.querySelectorAll(".hyp-row");
      if (hypRows.length) {
        var complete = 0;
        for (var r = 0; r < hypRows.length; r++) {
          var fromF = hypRows[r].querySelector('input[name^="hyp-from"]');
          var toF = hypRows[r].querySelector('input[name^="hyp-to"]');
          var hasFrom = fromF && String(fromF.value || "").trim();
          var hasTo = toF && String(toF.value || "").trim();
          if (hasFrom && hasTo) { complete++; }
          else if (hasFrom || hasTo) {
            var bad = hasFrom ? toF : fromF;
            if (bad) { bad.setAttribute("aria-invalid", "true"); bad.focus(); }
            showError(t("One hypothesis row is incomplete - fill in both the from and to constructs, or remove the extra row.", "Satu baris hipotesis belum lengkap - isi konstruk asal dan tujuan keduanya, atau hapus baris tambahannya."));
            return false;
          }
        }
        if (!complete) {
          var firstFrom = panel.querySelector('input[name^="hyp-from"]');
          if (firstFrom) { firstFrom.setAttribute("aria-invalid", "true"); firstFrom.focus(); }
          showError(t("Add at least one complete hypothesis (from construct, to construct, direction).", "Tambahkan minimal satu hipotesis lengkap (konstruk asal, konstruk tujuan, arah)."));
          return false;
        }
      }
      var fileInputV = panel.querySelector("#data-file");
      if (fileInputV && fileInputV.files && fileInputV.files.length && fileInputV.dataset.ok !== "true") {
        fileInputV.setAttribute("aria-invalid", "true");
        fileInputV.focus();
        showError(t("Please choose a valid data file: accepted formats and size limit are shown above.", "Mohon pilih file data yang valid: format dan batas ukuran ada di atas."));
        return false;
      }
      return true;
    }
    function show(n) {
      current = n;
      panels.forEach(function (p) {
        var on = Number(p.getAttribute("data-step")) === n;
        p.hidden = !on;
      });
      document.querySelectorAll(".step-dot").forEach(function (d) {
        var dn = Number(d.getAttribute("data-step-to"));
        d.classList.toggle("current", dn === n);
        if (dn === n) d.setAttribute("aria-current", "step"); else d.removeAttribute("aria-current");
      });
      hideError();
      if (n === 5) fillSummary();
      var first = form.querySelector('.step-panel[data-step="' + n + '"] input:not([type=hidden]), .step-panel[data-step="' + n + '"] textarea, .step-panel[data-step="' + n + '"] select');
      if (first) first.focus({ preventScroll: true });
    }
    form.addEventListener("click", function (ev) {
      var btn = ev.target.closest ? ev.target.closest("[data-go]") : null;
      if (!btn) return;
      var go = btn.getAttribute("data-go");
      if (go === "next") {
        var panel = form.querySelector('.step-panel[data-step="' + current + '"]');
        if (panel && !validate(panel)) {
          showError(t("Please complete the highlighted field and try again.", "Mohon lengkapi kolom yang ditandai, lalu coba lagi."));
          return;
        }
        if (current < 5) show(current + 1);
      }
      if (go === "back" && current > 1) show(current - 1);
    });
    document.querySelectorAll(".step-dot").forEach(function (d) {
      d.addEventListener("click", function () {
        var n = Number(d.getAttribute("data-step-to"));
        if (n < current) show(n);
      });
    });
    document.querySelectorAll('[data-jump]').forEach(function (b) { b.addEventListener('click', function () { show(Number(b.getAttribute('data-jump'))); }); });
    // hypothesis repeater
    var addBtn = document.getElementById("add-hypothesis");
    var list = document.getElementById("hypothesis-list");
    if (addBtn && list) {
      var hypCount = 1;
      addBtn.addEventListener("click", function () {
        var tpl = document.getElementById("hypothesis-template");
        if (!tpl || !tpl.content) return;
        hypCount++;
        list.appendChild(tpl.content.cloneNode(true));
        var row = list.lastElementChild;
        if (!row) return;
        row.querySelectorAll("input, select, textarea").forEach(function (f) {
          var base = (f.getAttribute("name") || f.id || "hyp").replace(/-\d+$/, "");
          f.name = base + "-" + hypCount;
          f.id = base + "-" + hypCount;
          f.removeAttribute("aria-invalid");
        });
        row.querySelectorAll("label[for]").forEach(function (lb) {
          var base2 = (lb.getAttribute("for") || "").replace(/-\d+$/, "");
          lb.setAttribute("for", base2 + "-" + hypCount);
        });
        var firstNew = row.querySelector("input");
        if (firstNew) firstNew.focus();
      });
    }
    // file info
    var fileInput = document.getElementById("data-file");
    var fileInfo = document.getElementById("file-info");
    if (fileInput) {
      fileInput.setAttribute("accept", (CFG.acceptedFormats || []).join(","));
      fileInput.addEventListener("change", function () {
        if (!fileInfo) return;
        var f = fileInput.files && fileInput.files[0];
        if (!f) { fileInfo.textContent = ""; fileInput.dataset.ok = ""; return; }
        var mb = f.size / 1048576;
        var ext = (f.name.split(".").pop() || "").toLowerCase();
        var fmts = (CFG.acceptedFormats || []);
        var extOk = fmts.some(function (x) { return String(x).replace(".", "").toLowerCase() === ext; });
        var sizeOk = mb <= (CFG.fileSizeLimitMb || 10);
        if (!extOk || !sizeOk) {
          fileInput.dataset.ok = "false";
          fileInput.setAttribute("aria-invalid", "true");
          fileInfo.textContent = !extOk
            ? t("Format not accepted: please use " + fmts.join(" or ") + " (example config).", "Format tidak diterima: pakai " + fmts.join(" atau ") + " (config contoh).")
            : t("File too large: maximum " + (CFG.fileSizeLimitMb || 10) + " MB (example config).", "File terlalu besar: maksimal " + (CFG.fileSizeLimitMb || 10) + " MB (config contoh).");
          return;
        }
        fileInput.dataset.ok = "true";
        fileInput.removeAttribute("aria-invalid");
        fileInfo.textContent = f.name + " \u00B7 " + mb.toFixed(2) + " MB \u00B7 " + t("format and size OK (checked in your browser)", "format dan ukuran OK (dicek di browsermu)");
      });
    }
    // draft autosave (browser only; prototype has no backend)
    function saveDraft() {
      try {
        var data = {};
        form.querySelectorAll("input, textarea, select").forEach(function (f) {
          if (!f.name) return;
          if (f.type === "checkbox" || f.type === "radio") { if (f.checked) data[f.name] = f.value; }
          else if (f.type !== "file") data[f.name] = f.value;
        });
        window.localStorage.setItem("sembery-draft", JSON.stringify(data));
      } catch (e) {}
    }
    function loadDraft() {
      try {
        var raw = window.localStorage.getItem("sembery-draft");
        if (!raw) return;
        var data = JSON.parse(raw);
        form.querySelectorAll("input, textarea, select").forEach(function (f) {
          if (!f.name || !(f.name in data)) return;
          if (f.type === "checkbox" || f.type === "radio") { f.checked = f.value === data[f.name]; }
          else if (f.type !== "file") f.value = data[f.name];
        });
      } catch (e) {}
    }
    form.addEventListener("input", saveDraft);
    form.addEventListener("change", saveDraft);
    loadDraft();
    form.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var last = form.querySelector('.step-panel[data-step="5"]');
      if (last && !validate(last)) {
        showError(t("Please tick the required confirmations in Step 5.", "Mohon centang konfirmasi wajib di Langkah 5."));
        return;
      }
      var id = "SMB-" + Math.random().toString(36).slice(2, 8).toUpperCase();
      try {
        window.localStorage.setItem("sembery-last-order", id);
        window.localStorage.removeItem("sembery-draft");
      } catch (e) {}
      window.location.href = "bayar.html?id=" + encodeURIComponent(id);
    });
    show(1);
  }

  function countdown(el, key, minutes) {
    if (!el) return;
    var target = 0;
    try {
      target = Number(window.localStorage.getItem(key) || 0);
      if (!target || target < Date.now()) {
        target = Date.now() + minutes * 60000;
        window.localStorage.setItem(key, String(target));
      }
    } catch (e) { target = Date.now() + minutes * 60000; }
    function tick() {
      var left = Math.max(0, target - Date.now());
      var h = Math.floor(left / 3600000);
      var m = Math.floor((left % 3600000) / 60000);
      var s = Math.floor((left % 60000) / 1000);
      function pad(x) { return (x < 10 ? "0" : "") + x; }
      el.textContent = (h > 0 ? h + ":" : "") + pad(m) + ":" + pad(s);
    }
    tick();
    window.setInterval(tick, 1000);
  }

  function initStatePanels() {
    var params = new URLSearchParams(window.location.search);
    var state = params.get("state") || "waiting";
    document.querySelectorAll("[data-state-panel]").forEach(function (p) {
      p.hidden = p.getAttribute("data-state-panel") !== state;
    });
    var id = params.get("id") || "";
    if (id) {
      document.querySelectorAll("[data-order-id]").forEach(function (el) { el.textContent = id; });
    }
    var hold = document.getElementById("hold-countdown");
    if (hold) countdown(hold, "sembery-hold-" + (id || "demo"), (CFG.softHoldMinutes || 15) * 1);
    var claim = document.getElementById("claim-countdown");
    if (claim) countdown(claim, "sembery-claim", ((CFG.capacity || {}).claimWindowHours || 48) * 60);
    var last = null;
    try { last = window.localStorage.getItem("sembery-last-order"); } catch (e) {}
    if (last && !id) {
      document.querySelectorAll("[data-order-id]").forEach(function (el) { el.textContent = last; });
    }
    var startEl = document.getElementById("est-start");
    var dueEl = document.getElementById("est-due");
    if (startEl && dueEl) {
      var now = new Date();
      var due = new Date(now.getTime() + (((CFG.turnaround || {}).standardDays) || 5) * 86400000);
      var fmtD = function (d) { return d.toISOString().slice(0, 10); };
      startEl.textContent = fmtD(now);
      dueEl.textContent = fmtD(due);
    }
  }

  function initDemoForms() {
    var wl = document.getElementById("waiting-form");
    if (wl) wl.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var box = document.getElementById("waiting-done");
      if (box) box.hidden = false;
      wl.querySelectorAll("input,button").forEach(function (f) { f.disabled = true; });
    });
    var st = document.getElementById("status-form");
    if (st) st.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var box = document.getElementById("status-result");
      var err = document.getElementById("status-error");
      var idF = document.getElementById("status-id");
      var emF = document.getElementById("status-email");
      var ok = idF && emF && /^\S+@\S+\.\S+$/.test(emF.value) && idF.value.trim().length >= 4;
      if (err) err.hidden = ok;
      if (box) box.hidden = !ok;
      if (ok) {
        document.querySelectorAll("[data-order-id]").forEach(function (el) { el.textContent = idF.value.trim().toUpperCase(); });
        var params = new URLSearchParams(window.location.search);
        var state = params.get("state") || "progress";
        document.querySelectorAll("[data-status-panel]").forEach(function (p) {
          p.hidden = p.getAttribute("data-status-panel") !== state;
        });
      }
    });
    var ct = document.getElementById("contact-form");
    if (ct) ct.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var box = document.getElementById("contact-done");
      if (box) box.hidden = false;
    });
    var kb = document.getElementById("kabari-form");
    if (kb) kb.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var box = document.getElementById("kabari-done");
      if (box) { box.hidden = false; box.textContent = t("Noted. We will email you when the list reopens.", "Tercatat. Kami akan email saat daftar dibuka lagi."); }
    });
  }

  function initExtras() {
    var ds = document.getElementById("data-status");
    var note = document.getElementById("not-collected-note");
    if (ds && note) ds.addEventListener("change", function () { note.hidden = ds.value !== "not-collected"; });
    var copyBtn = document.getElementById("copy-order");
    if (copyBtn) copyBtn.addEventListener("click", function () {
      var target = document.querySelector("[data-order-id]");
      var text = target ? target.textContent : "";
      if (navigator.clipboard) navigator.clipboard.writeText(text);
      copyBtn.textContent = t("Copied", "Tersalin");
    });
    var rev = document.getElementById("revision-form");
    if (rev) rev.addEventListener("submit", function (ev) {
      ev.preventDefault();
      var box = document.getElementById("revision-done");
      if (box) box.hidden = false;
    });
  }

  document.addEventListener("DOMContentLoaded", function () {
    initMenu();
    initLangButtons();
    if (window.lucide) window.lucide.createIcons();
    initCalculator();
    initStepper();
    initStatePanels();
    initDemoForms();
    initExtras();
    applyLang(lang);
  });
})();
/* Ambient hero field: deterministic constellation, accent at 15%. */
(function () {
  var canvas = document.getElementById("ambient-field");
  if (!canvas || !canvas.getContext) return;
  var ctx = canvas.getContext("2d");
  var accent = (getComputedStyle(document.documentElement).getPropertyValue("--accent-primary") || "#e2ff54").trim();
  var reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var pts = [], w = 0, h = 0, seed = 42;
  function rnd() { seed = (seed * 16807) % 2147483647; return seed / 2147483647; }
  function reset() {
    w = canvas.clientWidth; h = canvas.clientHeight;
    if (!w || !h) return;
    canvas.width = w; canvas.height = h;
    var n = Math.max(14, Math.min(42, Math.floor(w * h / 26000)));
    pts = [];
    for (var i = 0; i < n; i++) pts.push({
      x: rnd() * w, y: rnd() * h,
      vx: (rnd() - 0.5) * 0.22, vy: (rnd() - 0.5) * 0.22,
      r: rnd() * 1.5 + 0.7
    });
  }
  function draw() {
    ctx.clearRect(0, 0, w, h);
    ctx.globalAlpha = 0.15;
    ctx.fillStyle = accent; ctx.strokeStyle = accent; ctx.lineWidth = 1;
    pts.forEach(function (p) {
      p.x += p.vx; p.y += p.vy;
      if (p.x < 0 || p.x > w) p.vx *= -1;
      if (p.y < 0 || p.y > h) p.vy *= -1;
      ctx.beginPath(); ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2); ctx.fill();
    });
    for (var i = 0; i < pts.length; i++) for (var j = i + 1; j < pts.length; j++) {
      var dx = pts[i].x - pts[j].x, dy = pts[i].y - pts[j].y;
      if (dx * dx + dy * dy < 11000) {
        ctx.beginPath(); ctx.moveTo(pts[i].x, pts[i].y); ctx.lineTo(pts[j].x, pts[j].y); ctx.stroke();
      }
    }
    ctx.globalAlpha = 1;
  }
  function loop() { draw(); requestAnimationFrame(loop); }
  reset();
  if (reduced) draw(); else loop();
  window.addEventListener("resize", function () { reset(); if (reduced) draw(); });
})();

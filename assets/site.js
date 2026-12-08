/* Sembery shared behaviour: config rendering, EN/ID toggle, menu,
   price calculator, 5-step order wizard, countdowns, demo state panels.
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
      el.textContent = String(((CFG.turnaround || {}).standardDays) || "5");
    });
    document.querySelectorAll("[data-cfg-claim]").forEach(function (el) {
      el.textContent = String(((CFG.capacity || {}).claimWindowHours) || "48");
    });
    document.querySelectorAll("[data-cfg-filemb]").forEach(function (el) {
      el.textContent = String(CFG.fileSizeLimitMb || "10");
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
      var html = next === "id" ? el.getAttribute("data-id") : el.dataset.orig;
      html = html
        .replace(/\{days\}/g, '<span data-cfg-days>5</span>')
        .replace(/\{claim\}/g, '<span data-cfg-claim>48</span>')
        .replace(/\{filemb\}/g, '<span data-cfg-filemb>10</span>')
        .replace(/\{addonInterp\}/g, '<span data-cfg-addon="interpretation">Rp -</span>')
        .replace(/\{addonExpress\}/g, '<span data-cfg-addon="expressPercent">+25%</span>');
      el.innerHTML = html;
    });
    document.querySelectorAll("[data-id-aria]").forEach(function (el) {
      if (el.dataset.origAria === undefined) el.dataset.origAria = el.getAttribute("aria-label") || "";
      var v = next === "id" ? el.getAttribute("data-id-aria") : el.dataset.origAria;
      if (v) el.setAttribute("aria-label", v);
    });
    document.querySelectorAll('[data-lang-btn="en"], #lang-en').forEach(function (b) {
      b.setAttribute("aria-pressed", next === "en" ? "true" : "false");
    });
    document.querySelectorAll('[data-lang-btn="id"], #lang-id').forEach(function (b) {
      b.setAttribute("aria-pressed", next === "id" ? "true" : "false");
    });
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
    document.querySelectorAll('[data-lang-btn="en"], #lang-en').forEach(function (b) {
      b.addEventListener("click", function () { applyLang("en"); });
    });
    document.querySelectorAll('[data-lang-btn="id"], #lang-id').forEach(function (b) {
      b.addEventListener("click", function () { applyLang("id"); });
    });
  }

  function initCalculator() {
    var wrap = document.querySelector("[data-calculator]");
    if (!wrap) return;
    wrap.addEventListener("change", updateTotals);
  }

  function formatDateOffset(days) {
    var d = new Date();
    d.setDate(d.getDate() + days);
    return d.toLocaleDateString(lang === "id" ? "id-ID" : "en-GB", { day: "numeric", month: "short", year: "numeric" });
  }

  function populateEstimateDates() {
    var days = Number((CFG.turnaround || {}).standardDays || 5);
    var sEl = document.getElementById("est-start");
    var dEl = document.getElementById("est-due");
    if (sEl) sEl.textContent = formatDateOffset(0) + " (" + t("upon confirmed payment", "setelah bayar terkonfirmasi") + ")";
    if (dEl) dEl.textContent = formatDateOffset(days);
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
    populateEstimateDates();
    updateTotals();
  }

  function initHypotheses() {
    var list = document.getElementById("hypothesis-list");
    var addBtn = document.getElementById("add-hypothesis");
    var tpl = document.getElementById("hypothesis-template");
    if (!list || !addBtn || !tpl) return;
    var counter = 1;
    addBtn.addEventListener("click", function () {
      counter++;
      var frag = tpl.content.cloneNode(true);
      var row = frag.querySelector(".hyp-row");
      var fIn = row.querySelector('input[name="hyp-from"]');
      var tIn = row.querySelector('input[name="hyp-to"]');
      var dSel = row.querySelector('select[name="hyp-dir"]');
      var labels = row.querySelectorAll("label");
      if (fIn && labels[0]) { fIn.id = "hyp-from-" + counter; labels[0].setAttribute("for", fIn.id); }
      if (tIn && labels[1]) { tIn.id = "hyp-to-" + counter; labels[1].setAttribute("for", tIn.id); }
      if (dSel && labels[2]) { dSel.id = "hyp-dir-" + counter; labels[2].setAttribute("for", dSel.id); }
      var rm = row.querySelector(".hyp-remove");
      if (rm) {
        rm.hidden = false;
        rm.addEventListener("click", function () { row.remove(); });
      }
      list.appendChild(frag);
      if (lang === "id") applyLang("id");
    });
  }

  function initFileUpload() {
    var fi = document.getElementById("data-file");
    var info = document.getElementById("file-info");
    if (!fi || !info) return;
    fi.addEventListener("change", function () {
      fi.removeAttribute("aria-invalid");
      if (!fi.files || !fi.files[0]) { info.textContent = ""; return; }
      var f = fi.files[0];
      var mb = f.size / 1048576;
      var maxMb = Number(CFG.fileSizeLimitMb || 10);
      var extOk = /\.(xlsx|csv)$/i.test(f.name);
      if (!extOk) {
        fi.value = "";
        fi.setAttribute("aria-invalid", "true");
        info.textContent = t("Unsupported file type. Please choose .xlsx or .csv.", "Format tidak didukung. Pilih file .xlsx atau .csv.");
        return;
      }
      if (mb > maxMb) {
        fi.value = "";
        fi.setAttribute("aria-invalid", "true");
        info.textContent = t("File exceeds " + maxMb + " MB limit.", "Ukuran file melebihi batas " + maxMb + " MB.");
        return;
      }
      info.textContent = f.name + " (" + mb.toFixed(2) + " MB)";
    });
  }

  function initStepper() {
    var form = document.getElementById("order-form");
    if (!form) return;
    var panels = Array.prototype.slice.call(form.querySelectorAll(".step-panel"));
    var dots = Array.prototype.slice.call(document.querySelectorAll(".step-dot"));
    var current = 1;
    var errBox = document.getElementById("step-error");

    function showError(msg) {
      if (!errBox) return;
      errBox.hidden = false;
      errBox.textContent = msg;
      errBox.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }
    function hideError() { if (errBox) errBox.hidden = true; }

    function clearInvalid(panel) {
      panel.querySelectorAll('[aria-invalid="true"]').forEach(function (el) { el.removeAttribute("aria-invalid"); });
    }

    function validate(panel) {
      clearInvalid(panel);
      var fields = panel.querySelectorAll("input[required], textarea[required], select[required]");
      for (var i = 0; i < fields.length; i++) {
        var f = fields[i];
        if (f.type === "checkbox") {
          if (!f.checked) {
            f.setAttribute("aria-invalid", "true");
            f.focus();
            showError(t("Please tick all required confirmations before continuing.", "Centang semua konfirmasi wajib sebelum melanjutkan."));
            return false;
          }
          continue;
        }
        if (f.type === "file") {
          if (!f.files || !f.files.length) {
            f.setAttribute("aria-invalid", "true");
            f.focus();
            showError(t("Please select your .xlsx or .csv dataset file.", "Pilih file dataset .xlsx atau .csv terlebih dahulu."));
            return false;
          }
          continue;
        }
        if (!f.checkValidity() || !String(f.value || "").trim()) {
          f.setAttribute("aria-invalid", "true");
          f.focus();
          showError(t("Please complete all required fields highlighted below.", "Lengkapi semua kolom wajib yang ditandai di bawah."));
          return false;
        }
      }
      var dataStatus = panel.querySelector("#data-status");
      if (dataStatus && dataStatus.value === "not-collected") {
        dataStatus.setAttribute("aria-invalid", "true");
        dataStatus.focus();
        showError(t("Orders require already-collected survey data.", "Pesanan membutuhkan data survei yang sudah terkumpul."));
        return false;
      }
      var groups = panel.querySelectorAll("[data-require-one]");
      for (var g = 0; g < groups.length; g++) {
        var gn = groups[g].getAttribute("data-require-one");
        if (!panel.querySelector('input[name="' + gn + '"]:checked')) {
          var gf = panel.querySelector('input[name="' + gn + '"]');
          if (gf) gf.focus();
          showError(t("Select at least one expected output.", "Pilih minimal satu output yang diharapkan."));
          return false;
        }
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
            showError(t("Complete both From and To constructs for each hypothesis.", "Lengkapi konstruk Dari dan Ke untuk setiap hipotesis."));
            return false;
          }
        }
        if (complete === 0) {
          var firstHyp = hypRows[0].querySelector('input[name^="hyp-from"]');
          if (firstHyp) { firstHyp.setAttribute("aria-invalid", "true"); firstHyp.focus(); }
          showError(t("Enter at least one hypothesis path (From -> To).", "Masukkan minimal satu jalur hipotesis (Dari -> Ke)."));
          return false;
        }
      }
      return true;
    }

    function goTo(step) {
      hideError();
      current = Math.max(1, Math.min(panels.length, step));
      panels.forEach(function (p) {
        p.hidden = Number(p.getAttribute("data-step")) !== current;
      });
      dots.forEach(function (d) {
        var n = Number(d.getAttribute("data-step-to"));
        d.classList.toggle("current", n === current);
        d.setAttribute("aria-current", n === current ? "step" : "false");
      });
      if (current === 5) fillSummary();
    }

    form.addEventListener("click", function (e) {
      var nextBtn = e.target.closest('[data-go="next"]');
      if (nextBtn) {
        var activePanel = panels[current - 1];
        if (validate(activePanel)) goTo(current + 1);
        return;
      }
      var backBtn = e.target.closest('[data-go="back"]');
      if (backBtn) { goTo(current - 1); return; }
      var jumpBtn = e.target.closest("[data-jump]");
      if (jumpBtn) { goTo(Number(jumpBtn.getAttribute("data-jump"))); }
    });

    dots.forEach(function (d) {
      d.addEventListener("click", function () {
        var target = Number(d.getAttribute("data-step-to"));
        if (target <= current) goTo(target);
      });
    });

    var ds = document.getElementById("data-status");
    var note = document.getElementById("not-collected-note");
    if (ds && note) {
      ds.addEventListener("change", function () {
        note.hidden = ds.value !== "not-collected";
      });
    }

    form.addEventListener("submit", function (e) {
      e.preventDefault();
      if (!validate(panels[current - 1])) return;
      var demoId = "SMB-" + Math.random().toString(36).slice(2, 8).toUpperCase();
      try { window.localStorage.setItem("sembery-demo-order", demoId); } catch (err) {}
      window.location.href = "bayar.html?order=" + encodeURIComponent(demoId);
    });

    goTo(1);
  }

  function initStatePanels() {
    var params = new URLSearchParams(window.location.search);
    var state = params.get("state");
    var orderId = params.get("order");
    if (!orderId) {
      try { orderId = window.localStorage.getItem("sembery-demo-order") || "SMB-DEMO"; } catch (e) { orderId = "SMB-DEMO"; }
    }
    document.querySelectorAll("[data-order-id]").forEach(function (el) { el.textContent = orderId; });

    var statePanels = document.querySelectorAll("[data-state-panel]");
    if (statePanels.length) {
      var target = state || "waiting";
      var found = false;
      statePanels.forEach(function (p) {
        var match = p.getAttribute("data-state-panel") === target;
        p.hidden = !match;
        if (match) found = true;
      });
      if (!found) statePanels[0].hidden = false;
    }

    var statusPanels = document.querySelectorAll("[data-status-panel]");
    if (statusPanels.length && state) {
      var res = document.getElementById("status-result");
      if (res) res.hidden = false;
      statusPanels.forEach(function (p) {
        p.hidden = p.getAttribute("data-status-panel") !== state;
      });
    }
  }

  function startCountdown(el, totalSeconds) {
    if (!el) return;
    var rem = totalSeconds;
    function tick() {
      var h = Math.floor(rem / 3600);
      var m = Math.floor((rem % 3600) / 60);
      var s = rem % 60;
      var pad = function (n) { return n < 10 ? "0" + n : String(n); };
      el.textContent = h > 0 ? pad(h) + ":" + pad(m) + ":" + pad(s) : pad(m) + ":" + pad(s);
      if (rem > 0) rem--;
    }
    tick();
    window.setInterval(tick, 1000);
  }

  function initSimpleForms() {
    var holdEl = document.getElementById("hold-countdown");
    if (holdEl) startCountdown(holdEl, Number(CFG.softHoldMinutes || 15) * 60);

    var claimEl = document.getElementById("claim-countdown");
    if (claimEl) startCountdown(claimEl, Number((CFG.capacity || {}).claimWindowHours || 48) * 3600);

    var copyBtn = document.getElementById("copy-order");
    if (copyBtn) {
      copyBtn.addEventListener("click", function () {
        var idEl = document.querySelector("[data-order-id]");
        if (idEl && navigator.clipboard) navigator.clipboard.writeText(idEl.textContent.trim());
        copyBtn.textContent = t("Copied", "Tersalin");
      });
    }

    var statusForm = document.getElementById("status-form");
    if (statusForm) {
      statusForm.addEventListener("submit", function (e) {
        e.preventDefault();
        var idVal = (document.getElementById("status-id").value || "").trim().toUpperCase();
        var emVal = (document.getElementById("status-email").value || "").trim();
        var err = document.getElementById("status-error");
        var res = document.getElementById("status-result");
        if (idVal.length < 4 || emVal.indexOf("@") < 1) {
          if (err) err.hidden = false;
          if (res) res.hidden = true;
          return;
        }
        if (err) err.hidden = true;
        if (res) res.hidden = false;
        document.querySelectorAll("[data-order-id]").forEach(function (el) { el.textContent = idVal; });
      });
    }

    var revForm = document.getElementById("revision-form");
    if (revForm) {
      revForm.addEventListener("submit", function (e) {
        e.preventDefault();
        var done = document.getElementById("revision-done");
        if (done) done.hidden = false;
      });
    }

    var waitForm = document.getElementById("waiting-form");
    if (waitForm) {
      waitForm.addEventListener("submit", function (e) {
        e.preventDefault();
        var done = document.getElementById("waiting-done");
        if (done) done.hidden = false;
      });
    }

    var kabariForm = document.getElementById("kabari-form");
    if (kabariForm) {
      kabariForm.addEventListener("submit", function (e) {
        e.preventDefault();
        var done = document.getElementById("kabari-done");
        if (done) {
          done.hidden = false;
          done.textContent = t("Saved (prototype demo). You will be notified when the list reopens.", "Tersimpan (demo prototipe). Kamu akan dikabari saat daftar dibuka kembali.");
        }
      });
    }

    var contactForm = document.getElementById("contact-form");
    if (contactForm) {
      contactForm.addEventListener("submit", function (e) {
        e.preventDefault();
        var done = document.getElementById("contact-done");
        if (done) done.hidden = false;
      });
    }
  }

  initMenu();
  initLangButtons();
  initCalculator();
  initHypotheses();
  initFileUpload();
  initStepper();
  initStatePanels();
  populateEstimateDates();
  initSimpleForms();
  applyLang(lang);
  if (window.lucide && typeof window.lucide.createIcons === "function") {
    window.lucide.createIcons();
  }
})();

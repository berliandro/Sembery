//! Lightweight localization (English + Bahasa Indonesia).
//!
//! UI source strings are written in English and passed through `tr("...")`;
//! when Indonesian is active the dictionary below returns the translation and
//! falls back to English for any untranslated technical string.

use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Id,
}

impl Lang {
    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Id => "Bahasa Indonesia",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "en" | "english" => Some(Lang::En),
            "id" | "indonesian" | "bahasa" | "bahasa indonesia" => Some(Lang::Id),
            _ => None,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set_language(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::En => 0,
            Lang::Id => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn current() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 {
        Lang::Id
    } else {
        Lang::En
    }
}

/// Translates an English UI source string into the active language.
pub fn tr(en: &'static str) -> &'static str {
    if current() == Lang::En {
        return en;
    }
    match en {
        "Workspace" => "Ruang kerja",
        "Overview" => "Ikhtisar",
        "Data" => "Data",
        "Model" => "Model",
        "Results" => "Hasil",
        "Analysis" => "Analisis",
        "Report" => "Laporan",
        "Open" => "Buka",
        "Save" => "Simpan",
        "Run PLS" => "Jalankan PLS",
        "Calculate" => "Hitung",
        "Open project" => "Buka proyek",
        "Import data file" => "Impor berkas data",
        "Export CSV" => "Ekspor CSV",
        "Open project folder" => "Buka folder proyek",
        "Report & export" => "Laporan & ekspor",
        "Open analysis launcher" => "Buka peluncur analisis",
        "Recent projects" => "Proyek terbaru",
        "No project open" => "Belum ada proyek terbuka",
        "No project loaded" => "Belum ada proyek dimuat",
        "No dataset loaded" => "Belum ada data dimuat",
        "Structural equation modeling, without the clutter" => {
            "Pemodelan persamaan struktural, tanpa kerumitan"
        }
        "Open a Sembery project to inspect your data, draw a path model, run PLS-SEM analyses and export a report. Everything stays in plain JSON next to your data." => {
            "Buka proyek Sembery untuk memeriksa data, menggambar model jalur, menjalankan analisis PLS-SEM, dan mengekspor laporan. Semuanya tersimpan sebagai JSON biasa di samping data Anda."
        }
        "Observations" => "Observasi",
        "Columns" => "Kolom",
        "Constructs" => "Konstruk",
        "Paths" => "Jalur",
        "Saved analyses" => "Analisis tersimpan",
        "Model structure" => "Struktur model",
        "PLS algorithm settings" => "Pengaturan algoritma PLS",
        "Weighting scheme" => "Skema pembobotan",
        "Convergence tolerance" => "Toleransi konvergensi",
        "Max iterations" => "Iterasi maksimum",
        "Indicators" => "Indikator",
        "Standardise data" => "Standarkan data",
        "Ready · Open a project or drop a file" => "Siap · Buka proyek atau jatuhkan berkas",
        "All changes saved" => "Semua perubahan tersimpan",
        "Saved" => "Tersimpan",
        "Unsaved changes" => "Perubahan belum tersimpan",
        "Unsaved changes · autosaving" => "Perubahan belum tersimpan · menyimpan otomatis",
        "F1 shortcuts" => "F1 pintasan",
        "Rows per page" => "Baris per halaman",
        "Previous" => "Sebelumnya",
        "Next" => "Berikutnya",
        "Column summary: none" => "Ringkasan kolom: tidak ada",
        "Sort: dataset order" => "Urutkan: urutan data",
        "Dataset order" => "Urutan data",
        "Ascending" => "Naik",
        "Filter rows..." => "Saring baris...",
        "Show all columns" => "Tampilkan semua kolom",
        "Data groups" => "Grup data",
        "Generate groups" => "Buat grup",
        "Clear groups" => "Hapus grup",
        "Use as group column" => "Jadikan kolom grup",
        "Add path" => "Tambah jalur",
        "Cancel connect" => "Batalkan koneksi",
        "New construct" => "Konstruk baru",
        "Auto layout" => "Tata letak otomatis",
        "Paste construct (Ctrl+V)" => "Tempel konstruk (Ctrl+V)",
        "Auto recalc" => "Hitung ulang otomatis",
        "Export SVG" => "Ekspor SVG",
        "Export graph" => "Ekspor grafik",
        "Construct" => "Konstruk",
        "Structural path" => "Jalur struktural",
        "Model builder" => "Pembangun model",
        "Name" => "Nama",
        "Measurement mode" => "Mode pengukuran",
        "Reflective (Mode A)" => "Reflektif (Mode A)",
        "Formative (Mode B)" => "Formatif (Mode B)",
        "Add indicator..." => "Tambah indikator...",
        "Estimated quality" => "Kualitas estimasi",
        "Delete construct" => "Hapus konstruk",
        "Delete path" => "Hapus jalur",
        "Swap direction" => "Tukar arah",
        "Problems" => "Masalah",
        "No problems detected" => "Tidak ada masalah terdeteksi",
        "Analysis launcher" => "Peluncur analisis",
        "Run analysis" => "Jalankan analisis",
        "Report export" => "Ekspor laporan",
        "Included results" => "Hasil yang disertakan",
        "Export report" => "Ekspor laporan",
        "HTML report" => "Laporan HTML",
        "Markdown" => "Markdown",
        "CSV tables" => "Tabel CSV",
        "Excel workbook" => "Buku kerja Excel",
        "Word document" => "Dokumen Word",
        "Export all formats" => "Ekspor semua format",
        "Keyboard shortcuts" => "Pintasan papan tombol",
        "Close" => "Tutup",
        "Preferences" => "Preferensi",
        "Theme" => "Tema",
        "Language" => "Bahasa",
        "Interface scale" => "Skala antarmuka",
        "Font scale" => "Skala huruf",
        "High contrast" => "Kontras tinggi",
        "Animations" => "Animasi",
        "Sound notifications" => "Notifikasi suara",
        "Snap to grid" => "Magnet ke kisi",
        "Snap" => "Magnet",
        "Show grid" => "Tampilkan kisi",
        "Reset defaults" => "Kembalikan bawaan",
        "Done" => "Selesai",
        "Import data" => "Impor data",
        "Export data as CSV" => "Ekspor data sebagai CSV",
        "Copy PNG to clipboard" => "Salin PNG ke papan klip",
        "Save PNG..." => "Simpan PNG...",
        "Save SVG..." => "Simpan SVG...",
        "Override background" => "Ganti latar belakang",
        "Hide indicators in export" => "Sembunyikan indikator saat ekspor",
        "Graph export" => "Ekspor grafik",
        "Open a project to begin" => "Buka proyek untuk memulai",
        "Draw constructs and structural paths" => "Gambar konstruk dan jalur struktural",
        "Estimates saved for this project" => "Estimasi tersimpan untuk proyek ini",
        "Run any SmartPLS analysis" => "Jalankan analisis SmartPLS apa pun",
        "Export HTML, Markdown, CSV, Excel or Word" => {
            "Ekspor HTML, Markdown, CSV, Excel, atau Word"
        }
        "Open a project to inspect your data, draw a path model, run PLS-SEM analyses and export a report. Everything stays in plain JSON next to your data." => {
            "Buka proyek untuk memeriksa data, menggambar model jalur, menjalankan analisis PLS-SEM, dan mengekspor laporan. Semuanya tersimpan sebagai JSON biasa di samping data Anda."
        }
        "Tip: drop a project.json or data file (CSV, Excel, SPSS) anywhere on this window. Ctrl+O opens a project." => {
            "Tips: jatuhkan project.json atau berkas data (CSV, Excel, SPSS) di jendela ini. Ctrl+O membuka proyek."
        }
        "Applied the next time the model is estimated." => {
            "Diterapkan saat model diestimasi berikutnya."
        }
        "Composite reliability" => "Reliabilitas komposit",
        "Open an analysis, fill in its parameters and run it. Results are saved beside the project and open in Results." => {
            "Pilih analisis, isi parameternya, lalu jalankan. Hasil disimpan di samping proyek dan dibuka di Hasil."
        }
        "Select a construct or a path on the canvas to edit it. New constructs start empty; add indicators afterwards." => {
            "Pilih konstruk atau jalur di kanvas untuk menyuntingnya. Konstruk baru dimulai kosong; tambahkan indikator setelahnya."
        }
        "The report collects the core PLS tables and every saved analysis file in the project folder. Exports are written next to the project as report.*" => {
            "Laporan mengumpulkan tabel PLS inti dan setiap berkas analisis tersimpan di folder proyek. Ekspor ditulis di samping proyek sebagai report.*"
        }
        "No results yet" => "Belum ada hasil",
        "Messages" => "Pesan",
        "Show indicators" => "Tampilkan indikator",
        "Hide indicators" => "Sembunyikan indikator",
        "A construct needs at least one indicator." => {
            "Konstruk memerlukan setidaknya satu indikator."
        }
        "Add construct" => "Tambah konstruk",
        "Align selected elements" => "Sejajarkan elemen terpilih",
        "All columns are already used." => "Semua kolom sudah digunakan.",
        "Alpha" => "Alfa",
        "Also run CB-SEM bootstrap" => "Jalankan juga bootstrap CB-SEM",
        "Also run PLSc bootstrap" => "Jalankan juga bootstrap PLSc",
        "Also run bootstrap" => "Jalankan juga bootstrap",
        "Also run bootstrap MGA" => "Jalankan juga bootstrap MGA",
        "Also run regression bootstrap" => "Jalankan juga bootstrap regresi",
        "Binary logistic regression with Wald tests and AUC." => {
            "Regresi logistik biner dengan uji Wald dan AUC."
        }
        "Binary outcome" => "Luaran biner",
        "Blindfolding Q²" => "Blindfolding Q²",
        "Bootstrap multigroup comparison of CB-SEM path coefficients." => {
            "Perbandingan multigrup bootstrap koefisien jalur CB-SEM."
        }
        "Bootstrap samples" => "Sampel bootstrap",
        "Bootstrapping" => "Bootstrap",
        "Bottom" => "Bawah",
        "CB-SEM" => "CB-SEM",
        "CB-SEM MGA" => "MGA CB-SEM",
        "CB-SEM invariance" => "Invarian CB-SEM",
        "CB-SEM model comparison" => "Perbandingan model CB-SEM",
        "CFA" => "CFA",
        "CTA-PLS" => "CTA-PLS",
        "CVPAT" => "CVPAT",
        "CVPAT loss comparison, AIC/BIC and Akaike weights with a second project." => {
            "Perbandingan kerugian CVPAT, AIC/BIC, dan bobot Akaike dengan proyek kedua."
        }
        "CVPAT model comparison" => "Perbandingan model CVPAT",
        "Cause column" => "Kolom sebab",
        "Ceiling line" => "Garis batas atas",
        "Choose a group column" => "Pilih kolom grup",
        "Choose a weight column" => "Pilih kolom bobot",
        "Choose an outcome column" => "Pilih kolom luaran",
        "Choose an outcome construct" => "Pilih konstruk luaran",
        "Choose file..." => "Pilih berkas...",
        "Choose the second project file (project.json)" => {
            "Pilih berkas proyek kedua (project.json)"
        }
        "Choose the second-stage ModelSpec JSON file" => "Pilih berkas ModelSpec JSON tahap kedua",
        "Click the source construct (Esc cancels)" => "Klik konstruk sumber (Esc membatalkan)",
        "Click to select the affected element" => "Klik untuk memilih elemen yang terdampak",
        "Comma-separated pairs. Leave empty for a standard CFA/CB-SEM measurement model." => {
            "Pasangan dipisahkan koma. Kosongkan untuk model pengukuran CFA/CB-SEM standar."
        }
        "Compare PLS prediction loss with the linear-model benchmark." => {
            "Bandingkan kerugian prediksi PLS dengan pembanding model linear."
        }
        "Component-based SEM with alternating least squares and model fit." => {
            "SEM berbasis komponen dengan kuadrat terkecil bergantian dan kecocokan model."
        }
        "Components (0 = all)" => "Komponen (0 = semua)",
        "Configural, compositional and scalar measurement invariance between two groups." => {
            "Invarian pengukuran konfigural, komposisional, dan skalar antara dua grup."
        }
        "Configural, metric, scalar and strict measurement invariance tests." => {
            "Uji invarian pengukuran konfigural, metrik, skalar, dan ketat."
        }
        "Confirmatory factor analysis with freely correlated factors." => {
            "Analisis faktor konfirmatori dengan faktor bebas berkorelasi."
        }
        "Construct name" => "Nama konstruk",
        "Construct name cannot be empty." => "Nama konstruk tidak boleh kosong.",
        "Controls" => "Kontrol",
        "Copy" => "Salin",
        "Core PLS & validity" => "PLS inti & validitas",
        "Correct reflective construct correlations for measurement error." => {
            "Koreksi korelasi konstruk reflektif terhadap galat pengukuran."
        }
        "Correlated residuals (a=b)" => "Residual berkorelasi (a=b)",
        "Cronbach alpha" => "Alpha Cronbach",
        "Cross-loadings (indicator=construct)" => "Muatan silang (indikator=konstruk)",
        "Delete selected" => "Hapus terpilih",
        "Direct, total and specific indirect effects with bootstrap intervals." => {
            "Efek langsung, total, dan tidak langsung spesifik dengan interval bootstrap."
        }
        "Drag any selected construct to move the group, or use the actions below." => {
            "Seret salah satu konstruk terpilih untuk memindahkan grup, atau gunakan aksi di bawah."
        }
        "Drag constructs to rearrange them; positions are saved with the project." => {
            "Seret konstruk untuk mengatur ulang tata letaknya; posisi tersimpan bersama proyek."
        }
        "Endogenous predictor" => "Prediktor endogen",
        "Endogenous predictors (copula terms)" => "Prediktor endogen (suku kopula)",
        "Estimate 1..segments and select by BIC/AIC" => {
            "Estimasi 1..segmen dan pilih berdasarkan BIC/AIC"
        }
        "Estimate construct scores, weights, loadings, reliability and path coefficients." => {
            "Estimasi skor konstruk, bobot, muatan, reliabilitas, dan koefisien jalur."
        }
        "Estimators & CB-SEM" => "Estimator & CB-SEM",
        "Expected path coefficient" => "Koefisien jalur yang diharapkan",
        "FIMIX-PLS" => "FIMIX-PLS",
        "Fit canvas (F)" => "Sesuaikan kanvas (F)",
        "Folds" => "Lipatan",
        "From construct" => "Dari konstruk",
        "GSCA" => "GSCA",
        "Gaussian copula PLS" => "PLS kopula Gaussian",
        "Gaussian copula control-function correction for regression." => {
            "Koreksi fungsi kontrol kopula Gaussian untuk regresi."
        }
        "Gaussian copula regression" => "Regresi kopula Gaussian",
        "Gaussian copula term on a structural path of the PLS model." => {
            "Suku kopula Gaussian pada jalur struktural model PLS."
        }
        "Group A value" => "Nilai Grup A",
        "Group B value" => "Nilai Grup B",
        "Group column" => "Kolom grup",
        "Groups" => "Grup",
        "Heterogeneity" => "Heterogenitas",
        "Higher-order (two-stage)" => "Orde tinggi (dua tahap)",
        "Higher-order construct name" => "Nama konstruk orde tinggi",
        "IPMA" => "IPMA",
        "Ignore control variables" => "Abaikan variabel kontrol",
        "Include strict invariance (equal error variances)" => {
            "Sertakan invarian ketat (varian galat sama)"
        }
        "Indicators form the construct; weights come from a multiple regression on the inner proxy." => {
            "Indikator membentuk konstruk; bobot berasal dari regresi berganda pada proksi dalam."
        }
        "Indicators of the higher-order construct (first-stage constructs)" => {
            "Indikator konstruk orde tinggi (konstruk tahap pertama)"
        }
        "Indicators reflect the construct; weights come from their covariances with the inner proxy." => {
            "Indikator merefleksikan konstruk; bobot berasal dari kovariansnya dengan proksi dalam."
        }
        "Inverse-square-root minimum sample size." => {
            "Ukuran sampel minimum akar kuadrat terbalik."
        }
        "Latent-class segmentation of the structural model with information criteria." => {
            "Segmentasi kelas laten model struktural dengan kriteria informasi."
        }
        "Left" => "Kiri",
        "Likelihood-ratio, AIC and BIC comparison with a second project." => {
            "Perbandingan rasio kemungkinan, AIC, dan BIC dengan proyek kedua."
        }
        "Linear regression" => "Regresi linear",
        "Load second-stage ModelSpec from a JSON file" => {
            "Muat ModelSpec tahap kedua dari berkas JSON"
        }
        "Logistic regression" => "Regresi logistik",
        "MGA" => "MGA",
        "MICOM" => "MICOM",
        "Map total effects (importance) against rescaled indicator performance." => {
            "Petakan efek total (kepentingan) terhadap kinerja indikator yang diskalakan ulang."
        }
        "Max segments" => "Segmen maksimum",
        "Maximum-likelihood covariance-based SEM." => {
            "SEM berbasis kovarians dengan kemungkinan maksimum."
        }
        "Mediation (PLS)" => "Mediasi (PLS)",
        "Mediator constructs" => "Konstruk mediator",
        "Mediators" => "Mediator",
        "Model at a glance" => "Ringkasan model",
        "Moderation" => "Moderasi",
        "Moderator" => "Moderator",
        "NCA" => "NCA",
        "Necessary condition analysis with CE-FDH, CR-FDH or CR-LP ceiling lines." => {
            "Analisis kondisi perlu dengan garis batas atas CE-FDH, CR-FDH, atau CR-LP."
        }
        "No indicators yet. Add at least one column below." => {
            "Belum ada indikator. Tambahkan setidaknya satu kolom di bawah."
        }
        "No model loaded" => "Model belum dimuat",
        "OLS regression with optional bootstrap inference." => {
            "Regresi OLS dengan inferensi bootstrap opsional."
        }
        "Omission distance" => "Jarak penghilangan",
        "Omission-based cross-validation giving communality and redundancy Q²." => {
            "Validasi silang berbasis penghilangan yang menghasilkan Q² komunalitas dan redundansi."
        }
        "One-step regression path analysis with bootstrap indirect effects." => {
            "Analisis jalur regresi satu langkah dengan efek tidak langsung bootstrap."
        }
        "Open a project to draw its constructs, indicators and structural paths." => {
            "Buka proyek untuk menggambar konstruk, indikator, dan jalur strukturalnya."
        }
        "Open a project to run PLS-SEM analyses." => {
            "Buka proyek untuk menjalankan analisis PLS-SEM."
        }
        "Open a project to view its saved results, or run an analysis to create them." => {
            "Buka proyek untuk melihat hasil tersimpannya, atau jalankan analisis untuk membuatnya."
        }
        "Ordinal PLS" => "PLS ordinal",
        "Out-of-sample indicator prediction with PLS and linear-model benchmarks." => {
            "Prediksi indikator di luar sampel dengan pembanding PLS dan model linear."
        }
        "Outcome" => "Luaran",
        "Outcome column" => "Kolom luaran",
        "Outcome construct" => "Konstruk luaran",
        "PCA" => "PCA",
        "PLS on polychoric and polyserial correlations." => {
            "PLS pada korelasi polikorik dan poliserial."
        }
        "PLS with sampling weights (WPLS)." => "PLS dengan bobot sampling (WPLS).",
        "PLS-POS" => "PLS-POS",
        "PLS-SEM algorithm" => "Algoritma PLS-SEM",
        "PLS-SEM results" => "Hasil PLS-SEM",
        "PLSc" => "PLSc",
        "PLSpredict" => "PLSpredict",
        "PROCESS path analysis" => "Analisis jalur PROCESS",
        "Path coefficients are estimated by the PLS algorithm. Select a construct on the canvas to edit its indicators or measurement mode." => {
            "Koefisien jalur diestimasi oleh algoritma PLS. Pilih konstruk di kanvas untuk menyunting indikator atau mode pengukurannya."
        }
        "Performance scale" => "Skala kinerja",
        "Permutations" => "Permutasi",
        "Pick an analysis, fill in its parameters and run it. Results are saved beside the project and open in Results." => {
            "Pilih analisis, isi parameternya, lalu jalankan. Hasil disimpan di samping proyek dan dibuka di Hasil."
        }
        "Power" => "Daya uji",
        "Prediction-oriented deterministic segmentation of observations." => {
            "Segmentasi deterministik observasi yang berorientasi prediksi."
        }
        "Predictor" => "Prediktor",
        "Predictors" => "Prediktor",
        "Principal component analysis of the observed variables." => {
            "Analisis komponen utama variabel observasi."
        }
        "Recalculate the PLS model automatically after model edits" => {
            "Hitung ulang model PLS secara otomatis setelah penyuntingan model"
        }
        "Redo (Ctrl+Y)" => "Ulangi (Ctrl+Y)",
        "Regression, PROCESS & NCA" => "Regresi, PROCESS & NCA",
        "Remove indicator" => "Hapus indikator",
        "Repetitions" => "Pengulangan",
        "Resample observations for standard errors, confidence intervals and p-values of paths, weights, loadings, reliability, HTMT and R²." => {
            "Resampel observasi untuk galat standar, interval kepercayaan, dan nilai p pada jalur, bobot, muatan, reliabilitas, HTMT, dan R²."
        }
        "Right" => "Kanan",
        "Run the PLS algorithm to estimate the model, or open the analysis launcher for the full SmartPLS family." => {
            "Jalankan algoritma PLS untuk mengestimasi model, atau buka peluncur analisis untuk seluruh keluarga SmartPLS."
        }
        "Sample size / power" => "Ukuran sampel / daya uji",
        "Scale maximum" => "Maksimum skala",
        "Scale minimum" => "Minimum skala",
        "Second project" => "Proyek kedua",
        "Second stage: one higher-order construct (reflective) predicting a single-indicator outcome construct." => {
            "Tahap kedua: satu konstruk orde tinggi (reflektif) yang memprediksi konstruk luaran berindikator tunggal."
        }
        "Second-stage ModelSpec JSON" => "ModelSpec JSON tahap kedua",
        "Seed" => "Benih acak",
        "Segments" => "Segmen",
        "Selected FIMIX model is missing" => "Model FIMIX terpilih tidak ditemukan",
        "Sembery project" => "Proyek Sembery",
        "Show or hide indicator labels on the canvas" => {
            "Tampilkan atau sembunyikan label indikator di kanvas"
        }
        "Significance level" => "Tingkat signifikansi",
        "Snap dragged constructs to the 30px grid (toggle in Preferences)" => {
            "Magnetkan konstruk yang digeser ke kisi 30px (aktifkan di Preferensi)"
        }
        "Standardise variables" => "Standarkan variabel",
        "Target construct" => "Konstruk target",
        "Test group differences in path coefficients (parametric, permutation and optional bootstrap)." => {
            "Uji perbedaan grup pada koefisien jalur (parametrik, permutasi, dan bootstrap opsional)."
        }
        "Tetrad test for reflective versus formative measurement." => {
            "Uji tetrad untuk pengukuran reflektif versus formatif."
        }
        "The file lists constructs and paths; first-stage construct names are used as indicators." => {
            "Berkas ini mencantumkan konstruk dan jalur; nama konstruk tahap pertama digunakan sebagai indikator."
        }
        "The higher-order construct name must differ from its indicators" => {
            "Nama konstruk orde tinggi harus berbeda dari indikatornya"
        }
        "The higher-order construct name must differ from the outcome construct" => {
            "Nama konstruk orde tinggi harus berbeda dari konstruk luaran"
        }
        "The outcome construct cannot also be an indicator of the higher-order construct" => {
            "Konstruk luaran tidak boleh sekaligus menjadi indikator konstruk orde tinggi"
        }
        "To construct" => "Ke konstruk",
        "Top" => "Atas",
        "Two-stage higher-order model: first-stage construct scores become indicators of a second-stage model built from the form or loaded from a ModelSpec JSON file." => {
            "Model orde tinggi dua tahap: skor konstruk tahap pertama menjadi indikator model tahap kedua yang dibangun dari formulir atau dimuat dari berkas ModelSpec JSON."
        }
        "Two-stage interaction term with simple slopes." => {
            "Suku interaksi dua tahap dengan kemiringan sederhana."
        }
        "Two-tailed test" => "Uji dua sisi",
        "Type a name for the higher-order construct" => "Ketik nama untuk konstruk orde tinggi",
        "Type a name for the new construct first." => {
            "Ketik nama untuk konstruk baru terlebih dahulu."
        }
        "Undo (Ctrl+Z)" => "Urungkan (Ctrl+Z)",
        "Use raw covariance matrix (unstandardised)" => {
            "Gunakan matriks kovarians mentah (tidak terstandardisasi)"
        }
        "Use theoretical min and max" => "Gunakan min dan maks teoretis",
        "Uses the project weighting scheme and convergence settings." => {
            "Menggunakan skema pembobotan dan pengaturan konvergensi proyek."
        }
        "Utilities & comparison" => "Utilitas & perbandingan",
        "Weight R² by group size" => "Bobot R² berdasarkan ukuran grup",
        "Weight column" => "Kolom bobot",
        "Weighted PLS" => "PLS berbobot",
        "Writes" => "Menulis",
        "Zoom in (+)" => "Perbesar (+)",
        "Zoom out (-)" => "Perkecil (-)",
        "path to second_stage_model.json" => "jalur ke second_stage_model.json",
        "path to the other project.json" => "jalur ke project.json lainnya",
        "Settings" => "Pengaturan",
        "Appearance" => "Tampilan",
        "Motion" => "Gerakan",
        "Sound" => "Suara",
        "Editor & data" => "Editor & data",
        "Shortcuts" => "Pintasan",
        "About" => "Tentang",
        "About & updates" => "Tentang & pembaruan",
        "Theme, zoom, text size and contrast. Everything applies instantly." => {
            "Tema, zoom, ukuran teks, dan kontras. Semuanya langsung diterapkan."
        }
        "Animation level, intensity and speed. Keep motion light or turn it off." => {
            "Tingkat animasi, intensitas, dan kecepatan. Jaga gerakan tetap ringan atau matikan."
        }
        "Optional UI clips for taps, success, notifications and errors." => {
            "Klip UI opsional untuk ketukan, sukses, notifikasi, dan galat."
        }
        "Interface language and how untranslated text falls back." => {
            "Bahasa antarmuka dan cara teks yang belum diterjemahkan kembali ke bawaan."
        }
        "Canvas guides and data table defaults." => "Panduan kanvas dan bawaan tabel data.",
        "Window memory, autosave, startup and recent projects." => {
            "Ingatan jendela, simpan otomatis, awal mulai, dan proyek terbaru."
        }
        "Every shortcut in one place." => "Semua pintasan di satu tempat.",
        "Version, updates, links and local-only diagnostics." => {
            "Versi, pembaruan, tautan, dan diagnostik lokal saja."
        }
        "Changes save automatically" => "Perubahan tersimpan otomatis",
        "Close settings" => "Tutup pengaturan",
        "Choose a colour palette with its sample swatches. Applies instantly." => {
            "Pilih palet warna dengan contoh warnanya. Langsung diterapkan."
        }
        "Matte theme with a procedural grain painted in code." => {
            "Tema matte dengan tekstur butir prosedural yang digambar lewat kode."
        }
        "Dark palette tuned for long analysis sessions." => {
            "Palet gelap yang nyaman untuk sesi analisis panjang."
        }
        "Light palette with clear contrast for long sessions." => {
            "Palet terang dengan kontras jelas untuk sesi panjang."
        }
        "Zoom & text" => "Zoom & teks",
        "Follows the Windows display scale on each monitor automatically. Interface zoom multiplies it." => {
            "Mengikuti skala tampilan Windows di setiap monitor secara otomatis. Zoom antarmuka mengalikannya."
        }
        "Display scale" => "Skala tampilan",
        "Effective scale" => "Skala efektif",
        "Interface zoom" => "Zoom antarmuka",
        "Text size" => "Ukuran teks",
        "Reset zoom" => "Atur ulang zoom",
        "Reset text size" => "Atur ulang ukuran teks",
        "Contrast" => "Kontras",
        "Strengthens borders, text and shadows for every theme." => {
            "Memperkuat batas, teks, dan bayangan pada setiap tema."
        }
        "Animation level" => "Tingkat animasi",
        "Controls motion across the app. Dialogs animate both opening and closing at every level except Off." => {
            "Mengatur gerakan di seluruh aplikasi. Dialog beranimasi saat terbuka dan tertutup pada semua tingkat kecuali Mati."
        }
        "Off" => "Mati",
        "Minimal" => "Minimal",
        "Balanced" => "Seimbang",
        "Dynamic" => "Dinamis",
        "Exaggerated" => "Maksimal",
        "No motion at all. Also honours reduce-motion preferences." => {
            "Tanpa gerakan sama sekali. Menghormati preferensi kurangi gerakan."
        }
        "Quick crossfades only; no sliding, scaling or tile flips." => {
            "Hanya crossfade cepat; tanpa geser, skala, atau balik ubin."
        }
        "The default: short fades and slides for buttons, views and dialogs, opening and closing, plus a quick theme crossfade." => {
            "Bawaan: pudar dan geser singkat untuk tombol, tampilan, dan dialog, saat terbuka maupun tertutup, ditambah crossfade tema singkat."
        }
        "Springier feedback, slightly longer transitions and a coarse triangle tile-flip theme change." => {
            "Umpan balik lebih pegas, transisi sedikit lebih lama, dan perubahan tema ubin segitiga kasar."
        }
        "Everything in Dynamic plus the full individual-triangle UI flip theme transition." => {
            "Semua di Dinamis ditambah transisi tema balik segitiga UI penuh satu per satu."
        }
        "Intensity & speed" => "Intensitas & kecepatan",
        "Fine-tune how far things move and how fast transitions play." => {
            "Atur seberapa jauh elemen bergerak dan seberapa cepat transisi berjalan."
        }
        "Intensity" => "Intensitas",
        "Speed" => "Kecepatan",
        "Reset motion" => "Atur ulang gerakan",
        "UI flip theme transition is active." => "Transisi tema balik UI aktif.",
        "Decrease interface zoom" => "Perkecil zoom antarmuka",
        "Increase interface zoom" => "Perbesar zoom antarmuka",
        "Decrease value" => "Kurangi nilai",
        "Increase value" => "Tambah nilai",
        "Animation level details" => "Rincian tingkat animasi",
        "Off by default. Plays short bundled UI clips for taps, success, notifications and errors." => {
            "Mati secara bawaan. Memutar klip UI singkat bawaan untuk ketukan, sukses, notifikasi, dan galat."
        }
        "Enable sound notifications" => "Aktifkan notifikasi suara",
        "Preview sounds" => "Pratinjau suara",
        "Plays even while notifications are off so you can audition each clip." => {
            "Tetap berbunyi meski notifikasi mati agar Anda dapat mencoba setiap klip."
        }
        "Play" => "Putar",
        "Tap" => "Ketuk",
        "Success" => "Sukses",
        "Notify" => "Notifikasi",
        "Error" => "Galat",
        "Button, chip and navigation clicks" => "Klik tombol, chip, dan navigasi",
        "Saved, copied or completed action" => "Aksi tersimpan, tersalin, atau selesai",
        "Neutral information and hints" => "Informasi netral dan petunjuk",
        "Validation or action failed" => "Validasi atau aksi gagal",
        "Clips: Kenney Interface Sounds (CC0 1.0), bundled in the app. No attribution required." => {
            "Klip: Kenney Interface Sounds (CC0 1.0), disertakan di aplikasi. Tanpa atribusi."
        }
        "Interface language" => "Bahasa antarmuka",
        "Applies immediately. Technical terms and some long descriptions fall back to English." => {
            "Langsung diterapkan. Istilah teknis dan sebagian deskripsi panjang kembali ke bahasa Inggris."
        }
        "Statistical notation (PLS-SEM, AVE, HTMT, R², p) stays in standard form in every language." => {
            "Notasi statistik (PLS-SEM, AVE, HTMT, R², p) tetap dalam bentuk standar di semua bahasa."
        }
        "Model canvas" => "Kanvas model",
        "Layout aids for the free-form path model editor." => {
            "Alat bantu tata letak untuk editor model jalur bebas."
        }
        "Snap constructs to the 30 px grid" => "Tempelkan konstruk ke kisi 30 px",
        "Show the canvas dot grid" => "Tampilkan kisi titik kanvas",
        "Data table" => "Tabel data",
        "Rows shown per page in the Data view. Filtering, sorting and summaries follow this setting." => {
            "Baris per halaman di tampilan Data. Penyaringan, pengurutan, dan ringkasan mengikuti pengaturan ini."
        }
        "rows per page" => "baris per halaman",
        "Window" => "Jendela",
        "Remembers size, position and maximized state. Restored positions are checked against connected monitors." => {
            "Mengingat ukuran, posisi, dan status maksimalkan. Posisi yang dipulihkan diperiksa terhadap monitor yang terhubung."
        }
        "Restore window size and position on launch" => {
            "Pulihkan ukuran dan posisi jendela saat diluncurkan"
        }
        "Startup & saving" => "Mulai & menyimpan",
        "Autosave writes model changes to an already-saved project after a short pause." => {
            "Simpan otomatis menulis perubahan model ke proyek yang sudah tersimpan setelah jeda singkat."
        }
        "Autosave changes to saved projects" => "Simpan otomatis perubahan pada proyek tersimpan",
        "Reopen the most recent project on launch" => {
            "Buka kembali proyek terbaru saat diluncurkan"
        }
        "Shown on the Overview screen and used by the reopen option." => {
            "Ditampilkan di layar Ikhtisar dan dipakai opsi buka kembali."
        }
        "recent projects saved" => "proyek terbaru tersimpan",
        "Clear recent projects" => "Hapus proyek terbaru",
        "Press F1 anywhere to open this reference as a dialog." => {
            "Tekan F1 di mana saja untuk membuka referensi ini sebagai dialog."
        }
        "Work faster on the canvas and across the workspace." => {
            "Bekerja lebih cepat di kanvas dan seluruh ruang kerja."
        }
        "General" => "Umum",
        "Open Settings" => "Buka Pengaturan",
        "Switch views" => "Ganti tampilan",
        "Interface zoom in / out / reset" => "Zoom antarmuka perbesar / perkecil / atur ulang",
        "Toggle fullscreen" => "Alihkan layar penuh",
        "Show or hide keyboard shortcuts" => "Tampilkan atau sembunyikan pintasan papan ketik",
        "Cancel action or close dialog" => "Batalkan aksi atau tutup dialog",
        "Run PLS algorithm" => "Jalankan algoritma PLS",
        "Undo" => "Urungkan",
        "Redo" => "Ulangi",
        "Copy / paste selected constructs" => "Salin / tempel konstruk terpilih",
        "Select all constructs" => "Pilih semua konstruk",
        "Delete selected construct(s) or path" => "Hapus konstruk atau jalur terpilih",
        "Rename selected construct" => "Ubah nama konstruk terpilih",
        "Canvas zoom in / out / fit" => "Zoom kanvas perbesar / perkecil / pas",
        "Fit canvas" => "Paskan kanvas",
        "Zoom canvas at pointer" => "Zoom kanvas di posisi penunjuk",
        "Pan canvas" => "Geser kanvas",
        "Box select constructs" => "Pilih konstruk dengan kotak",
        "Add construct at pointer" => "Tambah konstruk di posisi penunjuk",
        "Nudge selected constructs" => "Geser konstruk terpilih sedikit",
        "Save project" => "Simpan proyek",
        "Save project as" => "Simpan proyek sebagai",
        "Clean-room PLS-SEM desktop workspace · MIT OR Apache-2.0" => {
            "Ruang kerja PLS-SEM clean-room · MIT OR Apache-2.0"
        }
        "Updates" => "Pembaruan",
        "Checks the public GitHub Releases page. No account, identifiers or telemetry are sent." => {
            "Memeriksa halaman GitHub Releases publik. Tidak ada akun, pengenal, atau telemetri yang dikirim."
        }
        "Check for updates automatically" => "Periksa pembaruan secara otomatis",
        "Not checked yet." => "Belum diperiksa.",
        "Checking GitHub Releases…" => "Memeriksa GitHub Releases…",
        "You are up to date on" => "Anda menggunakan versi terbaru",
        "Update available:" => "Pembaruan tersedia:",
        "— you have" => "— Anda memiliki",
        "Open release page" => "Buka halaman rilis",
        "Update check failed:" => "Pemeriksaan pembaruan gagal:",
        "Check now" => "Periksa sekarang",
        "Last checked:" => "Terakhir diperiksa:",
        "GitHub repository" => "Repositori GitHub",
        "Report an issue" => "Laporkan masalah",
        "Diagnostics" => "Diagnostik",
        "Local log and environment summary for troubleshooting. Nothing leaves this PC unless you copy it." => {
            "Log lokal dan ringkasan lingkungan untuk pemecahan masalah. Tidak ada yang keluar dari PC ini kecuali Anda menyalinnya."
        }
        "Environment" => "Lingkungan",
        "OS" => "OS",
        "Zoom" => "Zoom",
        "Config file" => "Berkas konfigurasi",
        "Log file" => "Berkas log",
        "Copy diagnostics" => "Salin diagnostik",
        "Open log file" => "Buka berkas log",
        "Open config folder" => "Buka folder konfigurasi",
        "Recent log" => "Log terbaru",
        "UI sounds: Kenney Interface Sounds, CC0 1.0. License: MIT OR Apache-2.0." => {
            "Suara UI: Kenney Interface Sounds, CC0 1.0. Lisensi: MIT OR Apache-2.0."
        }
        "Confirm reset" => "Konfirmasi atur ulang",
        "Reset all settings" => "Atur ulang semua pengaturan",
        "Click again within 4 s to confirm." => "Klik lagi dalam 4 dtk untuk konfirmasi.",
        "Settings reset to defaults." => "Pengaturan dikembalikan ke bawaan.",
        "Recent projects cleared." => "Proyek terbaru dihapus.",
        "Diagnostics copied to the clipboard." => "Diagnostik disalin ke papan klip.",
        "Capture the current Model canvas as a clean image." => {
            "Ambil kanvas Model saat ini sebagai gambar bersih."
        }
        "Plain white background without the canvas dot grid." => {
            "Latar belakang putih polos tanpa kisi titik kanvas."
        }
        "File changed on disk" => "Berkas berubah di disk",
        "was changed by another program since it was opened." => {
            "diubah oleh program lain sejak dibuka."
        }
        "Choose whether to overwrite the external changes, reload the file from disk, or cancel saving." => {
            "Pilih apakah akan menimpa perubahan eksternal, memuat ulang berkas dari disk, atau membatalkan penyimpanan."
        }
        "Overwrite disk" => "Timpa di disk",
        "Reload from disk" => "Muat ulang dari disk",
        "Cancel" => "Batal",
        "Reloaded project from disk." => "Proyek dimuat ulang dari disk.",
        "Save cancelled. The file on disk was not changed." => {
            "Penyimpanan dibatalkan. Berkas di disk tidak berubah."
        }
        "This project" => "Proyek ini",
        "has unsaved changes. Save before closing?" => {
            "memiliki perubahan yang belum tersimpan. Simpan sebelum menutup?"
        }
        "If you discard, the last saved version on disk is kept." => {
            "Jika dibuang, versi terakhir yang tersimpan di disk dipertahankan."
        }
        "Save & close" => "Simpan & tutup",
        "Discard & close" => "Buang & tutup",
        "Drop to open" => "Jatuhkan untuk membuka",
        "project.json, CSV, TXT, Excel or SPSS data file" => {
            "berkas project.json, CSV, TXT, Excel, atau SPSS"
        }
        "Dismiss message" => "Tutup pesan",
        "Run the PLS-SEM algorithm (Ctrl+Enter)" => "Jalankan algoritma PLS-SEM (Ctrl+Enter)",
        "Save project (Ctrl+S)" => "Simpan proyek (Ctrl+S)",
        "Open project (Ctrl+O)" => "Buka proyek (Ctrl+O)",
        "Open Settings (Ctrl+,)" => "Buka Pengaturan (Ctrl+,)",
        "Keyboard shortcuts (F1)" => "Pintasan papan ketik (F1)",
        "Open Settings → About & updates" => "Buka Pengaturan → Tentang & pembaruan",
        "Open a project.json to load data, model and saved results." => {
            "Buka project.json untuk memuat data, model, dan hasil tersimpan."
        }
        "Dark" => "Gelap",
        "Light" => "Terang",
        "None" => "Tidak ada",
        "No rows match the current filter." => "Tidak ada baris yang cocok dengan filter saat ini.",
        "No saved analyses yet. Run Calculate or any analysis first." => {
            "Belum ada analisis tersimpan. Jalankan Calculate atau analisis lain terlebih dahulu."
        }
        "Constructs on the canvas and their structural relationships." => {
            "Konstruk di kanvas dan hubungan strukturalnya."
        }
        "No structural paths yet. Open Model to connect constructs." => {
            "Belum ada jalur struktural. Buka Model untuk menghubungkan konstruk."
        }
        "FROM" => "DARI",
        "TO" => "KE",
        "PATH" => "JALUR",
        "Jump back into any result that was saved for this project." => {
            "Kembali ke hasil apa pun yang tersimpan untuk proyek ini."
        }
        "Nothing saved yet. Run Calculate or open the analysis launcher." => {
            "Belum ada yang tersimpan. Jalankan Calculate atau buka peluncur analisis."
        }
        "Interface zoom (Ctrl+= / Ctrl+- / Ctrl+0)" => "Zoom antarmuka (Ctrl+= / Ctrl+- / Ctrl+0)",
        "Sounds per event" => "Suara per peristiwa",
        "Choose a clip for each event, or None to silence it. Play previews work even while notifications are off." => {
            "Pilih klip untuk setiap peristiwa, atau Tidak ada untuk membisukannya. Pratinjau Putar tetap berbunyi meski notifikasi mati."
        }
        "Click 1" => "Klik 1",
        "Click 2" => "Klik 2",
        "Click 3" => "Klik 3",
        "Click 4" => "Klik 4",
        "Click 5" => "Klik 5",
        "Tick 1" => "Tik 1",
        "Tick 2" => "Tik 2",
        "Tick 3" => "Tik 3",
        "Confirm 1" => "Konfirmasi 1",
        "Confirm 2" => "Konfirmasi 2",
        "Confirm 3" => "Konfirmasi 3",
        "Confirm 4" => "Konfirmasi 4",
        "Glass 1" => "Kaca 1",
        "Glass 2" => "Kaca 2",
        "Glass 3" => "Kaca 3",
        "Bong" => "Bong",
        "Pluck 1" => "Petik 1",
        "Pluck 2" => "Petik 2",
        "Select 1" => "Pilih 1",
        "Select 3" => "Pilih 3",
        "Select 4" => "Pilih 4",
        "Drop" => "Jatuh",
        "Toggle 1" => "Alih 1",
        "Toggle 4" => "Alih 4",
        "Error 1" => "Galat 1",
        "Error 2" => "Galat 2",
        "Error 4" => "Galat 4",
        "Error 5" => "Galat 5",
        "Error 6" => "Galat 6",
        "Error 7" => "Galat 7",
        "Question 1" => "Tanya 1",
        "Question 2" => "Tanya 2",
        "Auto-update" => "Pembaruan otomatis",
        "Checks the public GitHub Releases page. Updates download, are verified with SHA-256 and install into your per-user app folder without admin rights or UAC." => {
            "Memeriksa halaman GitHub Releases publik. Pembaruan diunduh, diverifikasi dengan SHA-256, dan dipasang ke folder aplikasi per pengguna tanpa hak admin atau UAC."
        }
        "Automatically checks in the background, downloads and verifies new versions, and prepares them for a one-click restart. On by default." => {
            "Memeriksa di latar belakang secara otomatis, mengunduh dan memverifikasi versi baru, lalu menyiapkannya untuk mulai ulang dengan satu klik. Aktif secara bawaan."
        }
        "Check for updates" => "Periksa pembaruan",
        "Every hour" => "Setiap jam",
        "Every 6 hours" => "Setiap 6 jam",
        "Every 12 hours" => "Setiap 12 jam",
        "Every 24 hours" => "Setiap 24 jam",
        "Every 3 days" => "Setiap 3 hari",
        "Every 7 days" => "Setiap 7 hari",
        "Downloading" => "Mengunduh",
        "Verifying SHA-256 checksum for" => "Memverifikasi checksum SHA-256 untuk",
        "Update" => "Pembaruan",
        "is verified and ready to install." => "sudah terverifikasi dan siap dipasang.",
        "Restart & update" => "Mulai ulang & perbarui",
        "Restarting to install" => "Memulai ulang untuk memasang",
        "Update failed:" => "Pembaruan gagal:",
        "Update & restart" => "Perbarui & mulai ulang",
        "Restart Sembery to finish updating" => "Mulai ulang Sembery untuk menyelesaikan pembaruan",
        "Save the project before restarting to update." => {
            "Simpan proyek sebelum memulai ulang untuk memperbarui."
        }
        "Download & install" => "Unduh & pasang",
        "Retry update" => "Coba perbarui lagi",
        "Project" => "Proyek",
        "Project actions" => "Tindakan proyek",
        "Open project…" => "Buka proyek…",
        "No recent projects" => "Belum ada proyek terbaru",
        "missing" => "hilang",
        "Close project" => "Tutup proyek",
        "Open another project…" => "Buka proyek lain…",
        "Recover unsaved work" => "Pulihkan pekerjaan belum tersimpan",
        "Unsaved project" => "Proyek belum tersimpan",
        "Draft saved" => "Draf disimpan",
        "Discard" => "Buang",
        "Recover" => "Pulihkan",
        "Later" => "Nanti",
        "Recovery draft discarded." => "Draf pemulihan dibuang.",
        "Autosave recovery drafts" => "Simpan otomatis draf pemulihan",
        "Autosave writes recovery drafts to a separate folder after a short pause. Your project file changes only when you press Save, and unfinished drafts are offered for recovery after a crash." => {
            "Simpan otomatis menulis draf pemulihan ke folder terpisah setelah jeda singkat. Berkas proyek hanya berubah saat Anda menekan Simpan, dan draf yang belum selesai ditawarkan untuk dipulihkan setelah aplikasi berhenti mendadak."
        }
        "Escape character" => "Karakter escape",
        "Locale" => "Lokal",
        "Encoding" => "Pengkodean",
        "Bulk change" => "Ubah sekaligus",
        "Apply to all" => "Terapkan ke semua",
        "Include" => "Sertakan",
        "Missing" => "Hilang",
        "Scale" => "Skala",
        "Min" => "Min",
        "Max" => "Maks",
        "Cases" => "Kasus",
        "Missing > 0 means blank rows/cells or missing codes not marked by the missing value marker." => {
            "Hilang > 0 berarti ada baris/sel kosong atau kode hilang yang belum ditandai penanda nilai hilang."
        }
        "Scale min/max come from data setup · Observed min/max and SD screen the data (SD below ~0.5 signals trouble on a 1–5 scale)." => {
            "Skala min/maks berasal dari pengaturan data · Min/maks teramati dan SD menyaring data (SD di bawah ~0,5 menandakan masalah pada skala 1–5)."
        }
        "Pearson correlations between indicators (pairwise-complete observations)." => {
            "Korelasi Pearson antarikator (observasi lengkap berpasangan)."
        }
        "Generated groups" => "Grup dibuat",
        "No group column selected yet. Choose a column above or generate groups." => {
            "Belum ada kolom grup dipilih. Pilih kolom di atas atau buat grup."
        }
        "Active group column" => "Kolom grup aktif",
        "Group" => "Grup",
        "Setup" => "Pengaturan",
        "Back" => "Kembali",
        "Correlations" => "Korelasi",
        "Raw data" => "Data mentah",
        "Use Calculate in the top bar to run the PLS-SEM algorithm, or open the analysis launcher for the full SmartPLS family." => {
            "Gunakan Calculate di bilah atas untuk menjalankan algoritma PLS-SEM, atau buka peluncur analisis untuk seluruh keluarga SmartPLS."
        }
        "Missing value treatment" => "Perlakuan nilai hilang",
        "Delimiter" => "Pemisah",
        "Decimal separator" => "Pemisah desimal",
        "Missing value marker" => "Penanda nilai hilang",
        "Data setup" => "Pengaturan data",
        "Apply settings" => "Terapkan pengaturan",
        "Import" => "Impor",
        "Indicators (rename or remove)" => "Indikator (ganti nama atau hapus)",
        "Cronbach's alpha" => "Alpha Cronbach",
        "1 Import data" => "1 Impor data",
        "2 Build model" => "2 Bangun model",
        "3 Calculate" => "3 Hitung",
        "4 Review results" => "4 Tinjau hasil",
        "Add to selected" => "Tambahkan ke pilihan",
        "Adjust scales in Data setup…" => "Sesuaikan skala di Data setup…",
        "Algorithm setup" => "Pengaturan algoritma",
        "All analyses..." => "Semua analisis...",
        "All categories" => "Semua kategori",
        "Analyses" => "Analisis",
        "Apply" => "Terapkan",
        "Auto layout · arrange constructs automatically" => {
            "Tata letak otomatis · susun konstruk secara otomatis"
        }
        "Canvas zoom · click to fit (F)" => "Zoom kanvas · klik untuk sesuaikan (F)",
        "Caption in model" => "Keterangan di model",
        "Caption in report" => "Keterangan di laporan",
        "Choose a clip for each event, or None to silence it. Preview works even while notifications are off." => {
            "Pilih klip untuk setiap peristiwa, atau None untuk membisukan. Pratinjau tetap berfungsi meski notifikasi mati."
        }
        "Choose saved result" => "Pilih hasil tersimpan",
        "Choose workspace folder..." => "Pilih folder ruang kerja...",
        "Clear column summary" => "Hapus ringkasan kolom",
        "Clear selection" => "Hapus pilihan",
        "Click a construct or path to open it in Model." => {
            "Klik konstruk atau jalur untuk membukanya di Model."
        }
        "Click: open project · Right-click: more actions" => {
            "Klik: buka proyek · Klik kanan: aksi lainnya"
        }
        "Comment" => "Komentar",
        "Comments" => "Komentar",
        "Compare" => "Bandingkan",
        "Complete results" => "Hasil lengkap",
        "Confidence interval method" => "Metode interval kepercayaan",
        "Connect" => "Hubungkan",
        "Connect tool: click the source construct (Esc cancels)" => {
            "Alat hubungkan: klik konstruk sumber (Esc membatalkan)"
        }
        "Convert" => "Konversi",
        "Copy selected" => "Salin pilihan",
        "Create" => "Buat",
        "Create construct" => "Buat konstruk",
        "Create data file" => "Buat berkas data",
        "Create model" => "Buat model",
        "Create or clear data groups" => "Buat atau hapus grup data",
        "Custom shortcuts" => "Pintasan khusus",
        "Data file" => "Berkas data",
        "Data setup..." => "Data setup...",
        "Default settings" => "Pengaturan bawaan",
        "Delete" => "Hapus",
        "Descending" => "Menurun",
        "Direct antecedents" => "Anteseden langsung",
        "Discard results" => "Buang hasil",
        "Documentation" => "Dokumentasi",
        "Earliest antecedents" => "Anteseden paling awal",
        "Edit" => "Ubah",
        "Edit settings…" => "Ubah pengaturan…",
        "Edit settings (Enter)" => "Ubah pengaturan (Enter)",
        "Export CSV…" => "Ekspor CSV…",
        "Export graph…" => "Ekspor grafik…",
        "FAQ" => "FAQ",
        "FIMIX segmentation" => "Segmentasi FIMIX",
        "Factor weighting" => "Pembobotan faktor",
        "File not found · Right-click to remove from recents" => {
            "Berkas tidak ditemukan · Klik kanan untuk menghapus dari recent"
        }
        "Filter analyses by category" => "Saring analisis berdasarkan kategori",
        "Filter indicators..." => "Saring indikator...",
        "Folded" => "Terlipat",
        "Formative" => "Formatif",
        "Gaussian copula" => "Kopula Gaussian",
        "Go to Overview (home) · Ctrl+1" => "Ke Ikhtisar (beranda) · Ctrl+1",
        "Graphical output" => "Keluaran grafis",
        "Group set name" => "Nama himpunan grup",
        "IPMA overlay" => "Overlay IPMA",
        "IPMA overlay on" => "Overlay IPMA aktif",
        "Import data file…" => "Impor berkas data…",
        "Import data into workspace..." => "Impor data ke ruang kerja...",
        "Importance-performance map analysis (IPMA)" => "Analisis peta kepentingan-kinerja (IPMA)",
        "Include this indicator" => "Sertakan indikator ini",
        "Indicator alignment" => "Perataan indikator",
        "Indicator scales (editable)" => "Skala indikator (dapat diubah)",
        "Indicator sort order" => "Urutan indikator",
        "Initial separation" => "Pemisahan awal",
        "Initial weight" => "Bobot awal",
        "Install sample" => "Pasang contoh",
        "Inverted measurement model for selected construct(s)." => {
            "Model pengukuran dibalikkan untuk konstruk terpilih."
        }
        "Inverted selected connection." => "Koneksi terpilih dibalikkan.",
        "Latent variable" => "Variabel laten",
        "Margin" => "Batas tepi",
        "Measurement model" => "Model pengukuran",
        "Model name" => "Nama model",
        "Model type" => "Jenis model",
        "Models" => "Model",
        "Modify shortcuts" => "Ubah pintasan",
        "More data actions" => "Aksi data lainnya",
        "More info" => "Info lebih lanjut",
        "More model actions" => "Aksi model lainnya",
        "More project actions" => "Aksi proyek lainnya",
        "Named data group sets" => "Himpunan grup data bernama",
        "New construct name" => "Nama konstruk baru",
        "New model" => "Model baru",
        "New project" => "Proyek baru",
        "New workspace..." => "Ruang kerja baru...",
        "No indicators match the filter." => "Tidak ada indikator yang cocok dengan saringan.",
        "No matching analyses." => "Tidak ada analisis yang cocok.",
        "No saved results yet." => "Belum ada hasil tersimpan.",
        "No workspace folder selected" => "Belum ada folder ruang kerja dipilih",
        "Open Calculate to run the PLS-SEM algorithm or Bootstrapping" => {
            "Buka Calculate untuk menjalankan algoritma PLS-SEM atau Bootstrapping"
        }
        "Open Data" => "Buka Data",
        "Open Model" => "Buka Model",
        "Open Overview" => "Buka Ikhtisar",
        "Open Results" => "Buka Hasil",
        "Open Results to browse every saved result" => {
            "Buka Hasil untuk menelusuri semua hasil tersimpan"
        }
        "Open a project" => "Buka proyek",
        "Open data" => "Buka data",
        "Open full report" => "Buka laporan lengkap",
        "Open keyboard shortcuts (F1)" => "Buka pintasan papan ketik (F1)",
        "Open model" => "Buka model",
        "Open report" => "Buka laporan",
        "Open saved result in Results" => "Buka hasil tersimpan di Hasil",
        "Open the Model editor to create constructs and indicators" => {
            "Buka editor Model untuk membuat konstruk dan indikator"
        }
        "Other results" => "Hasil lainnya",
        "PLSpredict / CVPAT" => "PLSpredict / CVPAT",
        "Pairwise missing scores" => "Skor hilang berpasangan",
        "Paste data" => "Tempel data",
        "Paste data from clipboard..." => "Tempel data dari papan klip...",
        "Path weighting" => "Pembobotan jalur",
        "Prediction type" => "Jenis prediksi",
        "Preview sound" => "Pratinjau suara",
        "Progress" => "Kemajuan",
        "Project name" => "Nama proyek",
        "Quadratic effect" => "Efek kuadratik",
        "Random assignment" => "Penugasan acak",
        "Random number generator" => "Pembangkit angka acak",
        "Recent workspaces" => "Ruang kerja terbaru",
        "Reflective" => "Reflektif",
        "Reliability" => "Reliabilitas",
        "Report navigation" => "Navigasi laporan",
        "Reset" => "Atur ulang",
        "Reset table view" => "Atur ulang tampilan tabel",
        "Results summary" => "Ringkasan hasil",
        "Sample projects" => "Proyek contoh",
        "Save named group" => "Simpan grup bernama",
        "Save project (Ctrl+S) · Shift+click: Save as (Ctrl+Shift+S)" => {
            "Simpan proyek (Ctrl+S) · Shift+klik: Simpan sebagai (Ctrl+Shift+S)"
        }
        "Save project (open a project first)" => "Simpan proyek (buka proyek terlebih dahulu)",
        "Save as" => "Simpan sebagai",
        "Saved result files included in this report" => {
            "Berkas hasil tersimpan yang disertakan dalam laporan ini"
        }
        "Saved results" => "Hasil tersimpan",
        "Search analyses…" => "Cari analisis…",
        "Search rows…" => "Cari baris…",
        "Select" => "Pilih",
        "Select at least one indicator first." => {
            "Pilih setidaknya satu indikator terlebih dahulu."
        }
        "Select next construct" => "Pilih konstruk berikutnya",
        "Select next connection" => "Pilih koneksi berikutnya",
        "Select tool" => "Alat pilih",
        "Selected:" => "Dipilih:",
        "Settings (Ctrl+,)" => "Pengaturan (Ctrl+,)",
        "Show all" => "Tampilkan semua",
        "Show indicator labels on canvas" => "Tampilkan label indikator di kanvas",
        "Show or hide PLS algorithm settings" => {
            "Tampilkan atau sembunyikan pengaturan algoritma PLS"
        }
        "Sort" => "Urutkan",
        "Sort rows" => "Urutkan baris",
        "Sort rows by a column" => "Urutkan baris berdasarkan kolom",
        "Source column" => "Kolom sumber",
        "Start calculation" => "Mulai perhitungan",
        "Stop calculation" => "Hentikan perhitungan",
        "Stop criteria" => "Kriteria berhenti",
        "Switch to another saved result set" => "Beralih ke himpunan hasil tersimpan lain",
        "Test type" => "Jenis uji",
        "Tip: drop a project.json or data file (CSV, Excel, SPSS) anywhere in this window. Ctrl+O opens a project." => {
            "Tip: jatuhkan project.json atau berkas data (CSV, Excel, SPSS) di mana saja di jendela ini. Ctrl+O membuka proyek."
        }
        "Two-sided significance test" => "Uji signifikansi dua arah",
        "Type of results" => "Jenis hasil",
        "Use pre-segmentation in the first round" => "Gunakan pra-segmentasi pada putaran pertama",
        "Validation problems · click to review" => "Masalah validasi · klik untuk meninjau",
        "View all" => "Lihat semua",
        "Visible columns" => "Kolom terlihat",
        "Weighting mode" => "Mode pembobotan",
        "Workflow" => "Alur kerja",
        "Workspace folder..." => "Folder ruang kerja...",
        "Workspace..." => "Ruang kerja...",
        "active" => "aktif",
        "choose a group column above" => "pilih kolom grup di atas",
        "no data file" => "tidak ada berkas data",
        "raw" => "mentah",
        "report sections" => "bagian laporan",
        "standardised" => "terstandarisasi",
        "Duplicate" => "Duplikat",
        "Invert connection" => "Balikkan koneksi",
        "Align top" => "Ratakan ke atas",
        "Align bottom" => "Ratakan ke bawah",
        "Align left" => "Ratakan ke kiri",
        "Align right" => "Ratakan ke kanan",
        "Connect tool" => "Alat hubungkan",
        "Delete tool" => "Alat hapus",
        "Zoom in" => "Perbesar",
        "Zoom out" => "Perkecil",
        "Zoom reset" => "Atur ulang zoom",
        "Bottleneck table steps" => "Langkah tabel bottleneck",
        "Ceiling search steps" => "Langkah pencarian batas",
        "Search depth" => "Kedalaman pencarian",
        "Canvas comments" => "Komentar kanvas",
        "Add comment" => "Tambah komentar",
        "Edit settings" => "Ubah pengaturan",
        "Rescaled outer weight" => "Bobot luar diskalakan ulang",
        "Rescaled outer weights" => "Bobot luar diskalakan ulang",
        "Area chart" => "Grafik area",
        "Tone" => "Warna status",
        "Shortcut" => "Pintasan",
        "Default:" => "Bawaan:",
        "Confirm" => "Konfirmasi",
        "Cancel action, close dialog, or clear table selection" => {
            "Batalkan aksi, tutup dialog, atau bersihkan pilihan tabel"
        }
        "Optimization criterion" => "Kriteria optimasi",
        "Sum of all construct R²" => "Jumlah R² semua konstruk",
        "Sum of target construct R²" => "Jumlah R² konstruk target",
        "Sum of all weighted construct R²" => "Jumlah R² terboboti semua konstruk",
        "Sum of target construct weighted R²" => "Jumlah R² terboboti konstruk target",
        _ => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smartpls_terminology_has_indonesian_translations() {
        set_language(Lang::Id);
        assert_eq!(tr("Calculate"), "Hitung");
        assert_eq!(tr("Escape character"), "Karakter escape");
        assert_eq!(tr("Bulk change"), "Ubah sekaligus");
        assert_eq!(tr("Cronbach's alpha"), "Alpha Cronbach");
        assert_eq!(tr("Indicators"), "Indikator");
        assert_eq!(tr("Prediction type"), "Jenis prediksi");
        assert_eq!(tr("Earliest antecedents"), "Anteseden paling awal");
        assert_eq!(tr("Bottleneck table steps"), "Langkah tabel bottleneck");
        assert_eq!(tr("Named data group sets"), "Himpunan grup data bernama");
        assert_eq!(tr("Modify shortcuts"), "Ubah pintasan");
        assert!(
            tr("No saved analyses yet. Run Calculate or any analysis first.").contains("Calculate")
        );
        assert_eq!(
            tr(
                "Use Calculate in the top bar to run the PLS-SEM algorithm, or open the analysis launcher for the full SmartPLS family."
            ),
            "Gunakan Calculate di bilah atas untuk menjalankan algoritma PLS-SEM, atau buka peluncur analisis untuk seluruh keluarga SmartPLS."
        );
        set_language(Lang::En);
        assert_eq!(tr("Calculate"), "Calculate");
    }
}

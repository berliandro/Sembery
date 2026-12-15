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
        _ => en,
    }
}

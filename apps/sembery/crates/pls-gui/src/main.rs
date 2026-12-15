mod analysis;
mod canvas;
mod i18n;
mod prefs;
mod sounds;
mod theme;
mod validation;
mod views;
mod widgets;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use i18n::{Lang, tr};

use analysis::{
    AnalysisForm, AnalysisKind, collect_report_sections, export_report, humanize, load_pls_result,
    load_results, run_analysis, save_outputs,
};
use canvas::{CanvasAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use eframe::egui::{
    self, Align, Align2, CornerRadius, Frame, Id, LayerId, Layout, Margin, Order, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2,
};
use pls_core::Dataset;
use pls_core::algorithm::{PlsResult, WeightingScheme, estimate};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec};
use pls_io::Project;
use pls_io::formats::{MissingStrategy, read_data};
use prefs::Preferences;
use serde_json::Value;
use theme::{Palette, ThemeSet};
use widgets::{
    Icon, Tone, badge, banner, empty_state, field_label, icon_button, nav_item, outlined_button,
    paint_icon, primary_button_icon, render_table, soft_card, stat_tile, tonal_button,
    tonal_button_icon,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Overview,
    Data,
    Model,
    Results,
    Analysis,
    Report,
}

impl View {
    fn parse(text: &str) -> Option<View> {
        match text.to_lowercase().as_str() {
            "overview" | "home" => Some(View::Overview),
            "data" => Some(View::Data),
            "model" | "canvas" => Some(View::Model),
            "results" => Some(View::Results),
            "analysis" | "analyses" | "launcher" => Some(View::Analysis),
            "report" | "export" => Some(View::Report),
            _ => None,
        }
    }

    fn title(self) -> &'static str {
        tr(match self {
            View::Overview => "Overview",
            View::Data => "Data",
            View::Model => "Model",
            View::Results => "Results",
            View::Analysis => "Analysis",
            View::Report => "Report",
        })
    }
}

#[derive(Clone)]
enum CaptureMode {
    CopyClipboard,
    SavePng(PathBuf),
}

fn file_stamp(path: &Path) -> Option<(u64, u64)> {
    let metadata = std::fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    Some((modified.as_secs(), metadata.len()))
}

#[derive(Clone)]
struct Snapshot {
    project: Project,
    selected_construct: Option<String>,
    selected_set: Vec<String>,
    selected_path: Option<usize>,
}

pub(crate) struct SemberyApp {
    pub(crate) project_file: Option<PathBuf>,
    pub(crate) project_path_input: String,
    pub(crate) project: Option<Project>,
    pub(crate) dataset: Option<Dataset>,
    pub(crate) project_dir: Option<PathBuf>,
    pub(crate) results: BTreeMap<String, Value>,
    pub(crate) pls_result: Option<PlsResult>,
    pub(crate) view: View,
    pub(crate) prefs: Preferences,
    applied_prefs: Option<Preferences>,
    pub(crate) prefs_open: bool,
    pub(crate) status: Option<(Tone, String)>,
    pub(crate) data_page: usize,
    pub(crate) data_rows_per_page: usize,
    pub(crate) data_filter: String,
    pub(crate) hidden_columns: Vec<String>,
    pub(crate) data_group_count: usize,
    pub(crate) data_group_source: String,
    pub(crate) generated_group_column: Option<String>,
    pub(crate) selected_construct: Option<String>,
    pub(crate) selected_set: Vec<String>,
    pub(crate) selected_path: Option<usize>,
    pub(crate) add_path_mode: bool,
    pub(crate) connect_from: Option<String>,
    pub(crate) rename_buffer: String,
    pub(crate) rename_focus: bool,
    pub(crate) new_construct_name: String,
    pub(crate) canvas_view: canvas::CanvasView,
    pub(crate) show_indicators: bool,
    pub(crate) clipboard: Vec<ConstructSpec>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    recent: Vec<String>,
    pub(crate) shortcuts_open: bool,
    pub(crate) autosave_enabled: bool,
    pub(crate) auto_recalculate: bool,
    model_dirty: bool,
    dirty: bool,
    dirty_since: Option<Instant>,
    last_autosave: Option<Instant>,
    last_status_snapshot: Option<String>,
    status_since: Option<f64>,
    pub(crate) data_summary_column: String,
    pub(crate) data_sort_column: String,
    pub(crate) data_sort_asc: bool,
    pub(crate) results_file: String,
    pub(crate) form: AnalysisForm,
    pub(crate) form_error: Option<String>,
    pub(crate) report_message: Option<(Tone, String)>,
    pub(crate) graph_dialog_open: bool,
    pub(crate) graph_override_background: bool,
    pub(crate) save_conflict: Option<PathBuf>,
    loaded_stamp: Option<(u64, u64)>,
    capture_outcome: Arc<Mutex<Option<Result<String, String>>>>,
    last_view_for_fade: Option<View>,
    view_changed_at: f64,
    // Screenshot automation
    screenshot_path: Option<PathBuf>,
    screenshot_requested: bool,
    screenshot_request_frame: u32,
    screenshot_done: Arc<AtomicBool>,
    frame_count: u32,
    exit_after_screenshot: bool,
}

fn parse_arg(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|argument| argument == flag)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

impl SemberyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let args: Vec<String> = std::env::args().collect();
        let mut prefs = Preferences::load();
        if let Some(theme) = parse_arg(&args, "--theme")
            .as_deref()
            .and_then(ThemeSet::parse)
        {
            prefs.theme = theme;
        }
        if let Some(language) = parse_arg(&args, "--lang").as_deref().and_then(Lang::parse) {
            prefs.language = language;
        }
        let mut app = Self {
            project_file: None,
            project_path_input: String::new(),
            project: None,
            dataset: None,
            project_dir: None,
            results: BTreeMap::new(),
            pls_result: None,
            view: View::Overview,
            prefs,
            applied_prefs: None,
            prefs_open: false,
            status: None,
            data_page: 0,
            data_rows_per_page: 50,
            data_filter: String::new(),
            hidden_columns: Vec::new(),
            data_group_count: 2,
            data_group_source: String::new(),
            generated_group_column: None,
            selected_construct: None,
            selected_set: Vec::new(),
            selected_path: None,
            add_path_mode: false,
            connect_from: None,
            rename_buffer: String::new(),
            rename_focus: false,
            new_construct_name: String::new(),
            canvas_view: canvas::CanvasView::default(),
            show_indicators: true,
            clipboard: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            recent: Self::load_recent(),
            shortcuts_open: false,
            autosave_enabled: true,
            auto_recalculate: false,
            model_dirty: false,
            dirty: false,
            dirty_since: None,
            last_autosave: None,
            last_status_snapshot: None,
            status_since: None,
            data_summary_column: String::new(),
            data_sort_column: String::new(),
            data_sort_asc: true,
            results_file: String::new(),
            form: AnalysisForm::default(),
            form_error: None,
            report_message: None,
            graph_dialog_open: false,
            graph_override_background: false,
            save_conflict: None,
            loaded_stamp: None,
            capture_outcome: Arc::new(Mutex::new(None)),
            last_view_for_fade: None,
            view_changed_at: 0.0,
            screenshot_path: parse_arg(&args, "--screenshot").map(PathBuf::from),
            screenshot_requested: false,
            screenshot_request_frame: 0,
            screenshot_done: Arc::new(AtomicBool::new(false)),
            frame_count: 0,
            exit_after_screenshot: parse_arg(&args, "--screenshot").is_some(),
        };
        app.apply_preferences_to(&cc.egui_ctx);
        if let Some(project) = parse_arg(&args, "--project") {
            app.load_project(PathBuf::from(project));
        }
        if let Some(view) = parse_arg(&args, "--view").as_deref().and_then(View::parse) {
            app.view = view;
        }
        if let Some(kind) = parse_arg(&args, "--analysis-kind")
            .as_deref()
            .and_then(AnalysisKind::from_slug)
        {
            app.form.kind = kind;
            app.form_error = None;
        }
        if args.iter().any(|argument| argument == "--shortcuts") {
            app.shortcuts_open = true;
        }
        if args.iter().any(|argument| argument == "--preferences") {
            app.prefs_open = true;
        }
        if args.iter().any(|argument| argument == "--graph-export") {
            app.graph_dialog_open = true;
        }
        if let Some(selected) = parse_arg(&args, "--select") {
            if app
                .project
                .as_ref()
                .is_some_and(|project| project.model.constructs.iter().any(|c| c.name == selected))
            {
                app.selected_construct = Some(selected.clone());
                app.rename_buffer = selected;
                app.selected_path = None;
            }
        }
        app
    }

    fn apply_preferences_to(&mut self, ctx: &egui::Context) {
        i18n::set_language(self.prefs.language);
        sounds::set_enabled(self.prefs.sounds);
        theme::apply(
            ctx,
            self.prefs.theme,
            self.prefs.high_contrast,
            self.prefs.font_scale,
        );
        ctx.set_pixels_per_point(self.prefs.ui_scale);
        let animation_time = if self.prefs.animations { 0.11 } else { 0.0 };
        ctx.all_styles_mut(|style| {
            style.animation_time = animation_time;
        });
        self.applied_prefs = Some(self.prefs.clone());
    }

    pub(crate) fn is_ready(&self) -> bool {
        self.project.is_some() && self.dataset.is_some()
    }

    fn load_project(&mut self, path: PathBuf) {
        match Project::load(&path) {
            Ok((project, dataset)) => {
                let stamp = file_stamp(&path);
                let dir = path
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf();
                self.results = load_results(&dir);
                self.pls_result = load_pls_result(&dir);
                self.results_file = if self.results.contains_key("results.json") {
                    "results.json".to_string()
                } else {
                    self.results.keys().next().cloned().unwrap_or_default()
                };
                self.project_path_input = path.display().to_string();
                self.project_file = Some(path);
                self.project_dir = Some(dir);
                self.status = Some((
                    Tone::Success,
                    format!(
                        "Loaded {} ({} observations, {} columns).",
                        project.name,
                        dataset.n_obs(),
                        dataset.n_vars()
                    ),
                ));
                self.project = Some(project);
                self.dataset = Some(dataset);
                self.data_page = 0;
                self.selected_construct = None;
                self.selected_set.clear();
                self.selected_path = None;
                self.add_path_mode = false;
                self.connect_from = None;
                self.rename_focus = false;
                self.new_construct_name.clear();
                self.canvas_view.fit();
                self.show_indicators = true;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.dirty = false;
                self.model_dirty = false;
                self.dirty_since = None;
                self.last_autosave = None;
                self.auto_recalculate = false;
                self.data_summary_column.clear();
                self.data_sort_column.clear();
                self.data_filter.clear();
                self.hidden_columns.clear();
                self.generated_group_column = None;
                self.graph_dialog_open = false;
                self.graph_override_background = false;
                self.save_conflict = None;
                self.form = AnalysisForm::default();
                self.form_error = None;
                self.report_message = None;
                self.init_form_defaults();
                self.loaded_stamp = stamp;
                if let Some(path) = self.project_file.clone() {
                    self.remember_recent(&path);
                }
            }
            Err(error) => {
                self.status = Some((
                    Tone::Error,
                    format!("Could not load project: {error}. Check the path and its data file."),
                ));
            }
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Sembery project", &["json"])
            .pick_file()
        {
            self.load_project(path);
        }
    }

    fn save_project(&mut self, save_as: bool) {
        if self.project.is_none() {
            self.status = Some((Tone::Error, "Open a project before saving.".into()));
            return;
        }
        let existing = if save_as {
            None
        } else {
            self.project_file.clone()
        };
        let path = if let Some(path) = existing {
            path
        } else if let Some(path) = rfd::FileDialog::new()
            .add_filter("Sembery project", &["json"])
            .set_file_name("project.json")
            .save_file()
        {
            path
        } else {
            return;
        };
        if !save_as {
            if let (Some(loaded), Some(now)) = (self.loaded_stamp, file_stamp(&path)) {
                if loaded != now {
                    self.save_conflict = Some(path);
                    return;
                }
            }
        }
        let result = match self.project.as_ref() {
            Some(project) => project.save(&path),
            None => return,
        };
        match result {
            Ok(()) => {
                self.project_file = Some(path.clone());
                self.project_path_input = path.display().to_string();
                self.dirty = false;
                self.dirty_since = None;
                self.last_autosave = Some(Instant::now());
                self.loaded_stamp = file_stamp(&path);
                self.remember_recent(&path);
                self.status = Some((Tone::Success, format!("Saved {}.", path.display())));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not save project: {error}")));
            }
        }
    }

    fn recent_config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join("Sembery").join("recent.json")
        } else {
            std::env::temp_dir().join("sembery_recent.json")
        }
    }

    fn load_recent() -> Vec<String> {
        std::fs::read_to_string(Self::recent_config_path())
            .ok()
            .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
            .unwrap_or_default()
    }

    fn persist_recent(&self) {
        let path = Self::recent_config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(&self.recent) {
            let _ = std::fs::write(path, text);
        }
    }

    fn remember_recent(&mut self, path: &Path) {
        let entry = path.display().to_string();
        self.recent.retain(|item| item != &entry);
        self.recent.insert(0, entry);
        self.recent.truncate(8);
        self.persist_recent();
    }

    pub(crate) fn import_data_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Data files",
                &[
                    "csv", "txt", "tsv", "xlsx", "xls", "xlsm", "xlsb", "ods", "sav", "zsav",
                ],
            )
            .pick_file()
        {
            self.import_data_file(path);
        }
    }

    pub(crate) fn import_data_file(&mut self, path: PathBuf) {
        match read_data(&path, None, MissingStrategy::MeanReplacement) {
            Ok(dataset) => {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("Imported dataset")
                    .to_string();
                let absolute = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                let spec = ModelSpec {
                    name: format!("{stem} model"),
                    constructs: Vec::new(),
                    paths: Vec::new(),
                };
                let mut project = Project::new(stem.clone(), absolute.display().to_string(), spec);
                project.data = absolute.display().to_string();
                self.project_dir = Some(
                    path.parent()
                        .unwrap_or_else(|| Path::new("."))
                        .to_path_buf(),
                );
                self.project_file = None;
                self.project_path_input.clear();
                self.results.clear();
                self.pls_result = None;
                self.results_file.clear();
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.data_page = 0;
                self.selected_construct = None;
                self.selected_set.clear();
                self.selected_path = None;
                self.rename_buffer.clear();
                self.rename_focus = false;
                self.new_construct_name.clear();
                self.add_path_mode = false;
                self.connect_from = None;
                self.canvas_view.fit();
                self.data_summary_column.clear();
                self.data_sort_column.clear();
                self.form = AnalysisForm::default();
                self.form_error = None;
                self.report_message = None;
                let observations = dataset.n_obs();
                let columns = dataset.n_vars();
                self.dataset = Some(dataset);
                self.project = Some(project);
                self.init_form_defaults();
                self.dirty = true;
                self.dirty_since = Some(Instant::now());
                self.status = Some((
                    Tone::Success,
                    format!(
                        "Imported {stem}: {observations} observations, {columns} columns. Add constructs in Model, then Save."
                    ),
                ));
                self.view = View::Data;
            }
            Err(error) => {
                self.status = Some((
                    Tone::Error,
                    format!("Could not import {}: {error}", path.display()),
                ));
            }
        }
    }

    fn handle_dropped_file(&mut self, path: PathBuf) {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_lowercase();
        match extension.as_str() {
            "json" => self.load_project(path),
            "csv" | "txt" | "tsv" | "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" | "sav" | "zsav" => {
                self.import_data_file(path)
            }
            _ => {
                self.status = Some((
                    Tone::Error,
                    format!(
                        "Unsupported dropped file {}. Drop a project.json or a data file (CSV, Excel, SPSS).",
                        path.display()
                    ),
                ));
            }
        }
    }

    pub(crate) fn export_data_csv(&mut self) {
        let Some(dataset) = self.dataset.as_ref() else {
            self.status = Some((Tone::Error, "No dataset to export.".into()));
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("data.csv")
            .save_file()
        else {
            return;
        };
        let write_result = (|| -> std::result::Result<(), String> {
            let mut writer = csv::Writer::from_path(&path).map_err(|error| error.to_string())?;
            writer
                .write_record(&dataset.columns)
                .map_err(|error| error.to_string())?;
            for row in &dataset.rows {
                let record: Vec<String> = row.iter().map(|value| value.to_string()).collect();
                writer
                    .write_record(&record)
                    .map_err(|error| error.to_string())?;
            }
            writer.flush().map_err(|error| error.to_string())?;
            Ok(())
        })();
        match write_result {
            Ok(()) => {
                self.status = Some((
                    Tone::Success,
                    format!("Exported data to {}.", path.display()),
                ));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not export data: {error}")));
            }
        }
    }

    pub(crate) fn push_undo(&mut self) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        self.undo_stack.push(Snapshot {
            project: project.clone(),
            selected_construct: self.selected_construct.clone(),
            selected_set: self.selected_set.clone(),
            selected_path: self.selected_path,
        });
        if self.undo_stack.len() > 100 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
        self.model_dirty = true;
        self.dirty_since = Some(Instant::now());
    }

    pub(crate) fn undo(&mut self) {
        let Some(previous) = self.undo_stack.pop() else {
            self.status = Some((Tone::Info, "Nothing to undo.".into()));
            return;
        };
        if let Some(project) = &self.project {
            self.redo_stack.push(Snapshot {
                project: project.clone(),
                selected_construct: self.selected_construct.clone(),
                selected_set: self.selected_set.clone(),
                selected_path: self.selected_path,
            });
        }
        self.restore_snapshot(previous);
        self.mark_dirty();
        self.status = Some((Tone::Info, "Undid the last edit.".into()));
    }

    pub(crate) fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else {
            self.status = Some((Tone::Info, "Nothing to redo.".into()));
            return;
        };
        if let Some(project) = &self.project {
            self.undo_stack.push(Snapshot {
                project: project.clone(),
                selected_construct: self.selected_construct.clone(),
                selected_set: self.selected_set.clone(),
                selected_path: self.selected_path,
            });
        }
        self.restore_snapshot(next);
        self.mark_dirty();
        self.status = Some((Tone::Info, "Redid the edit.".into()));
    }

    fn restore_snapshot(&mut self, snapshot: Snapshot) {
        self.project = Some(snapshot.project);
        self.selected_construct = snapshot.selected_construct;
        self.selected_set = snapshot.selected_set;
        self.selected_path = snapshot.selected_path;
        self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
        self.rename_focus = false;
        if let Some(project) = &self.project {
            if let Some(index) = self.selected_path {
                if index >= project.model.paths.len() {
                    self.selected_path = None;
                }
            }
        }
        self.connect_from = None;
        self.add_path_mode = false;
        self.form_error = None;
    }

    pub(crate) fn copy_selected(&mut self) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        let mut names: Vec<String> = if !self.selected_set.is_empty() {
            self.selected_set.clone()
        } else if let Some(name) = &self.selected_construct {
            vec![name.clone()]
        } else {
            Vec::new()
        };
        names.sort();
        self.clipboard = project
            .model
            .constructs
            .iter()
            .filter(|construct| names.contains(&construct.name))
            .cloned()
            .collect();
        if !self.clipboard.is_empty() {
            self.status = Some((
                Tone::Info,
                format!(
                    "Copied {} construct{}.",
                    self.clipboard.len(),
                    if self.clipboard.len() == 1 { "" } else { "s" }
                ),
            ));
        }
    }

    pub(crate) fn paste_clipboard(&mut self, at: Option<[f32; 2]>) {
        if self.clipboard.is_empty() {
            self.status = Some((
                Tone::Info,
                "Clipboard is empty. Copy a construct first.".into(),
            ));
            return;
        }
        self.push_undo();
        let clipboard = self.clipboard.clone();
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let mut pasted = Vec::new();
        for (index, source) in clipboard.into_iter().enumerate() {
            let base = source.name.clone();
            let mut candidate = base.clone();
            let mut suffix = 2usize;
            while project
                .model
                .constructs
                .iter()
                .any(|construct| construct.name == candidate)
            {
                candidate = format!("{base}_{suffix}");
                suffix += 1;
            }
            let offset = index as f32 * 26.0;
            let position = if let Some([x, y]) = at {
                [x + offset, y + offset]
            } else if let Some(original) = project.layout.get(&base).copied() {
                [
                    (original[0] + 36.0 + offset).min(LOGICAL_WIDTH - 85.0),
                    (original[1] + 36.0 + offset).min(LOGICAL_HEIGHT - 55.0),
                ]
            } else {
                [LOGICAL_WIDTH / 2.0 + offset, LOGICAL_HEIGHT / 2.0 + offset]
            };
            let mut clone = source;
            clone.name = candidate.clone();
            project.model.constructs.push(clone);
            project.layout.insert(candidate.clone(), position);
            pasted.push(candidate);
        }
        if let Some(first) = pasted.first() {
            self.selected_construct = Some(first.clone());
            self.rename_buffer = first.clone();
        }
        self.selected_set = pasted.clone();
        self.selected_path = None;
        self.rename_focus = false;
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!(
                "Pasted {} construct{}.",
                pasted.len(),
                if pasted.len() == 1 { "" } else { "s" }
            ),
        ));
    }

    pub(crate) fn delete_selection(&mut self) {
        if self.view != View::Model {
            return;
        }
        let selected_path = self.selected_path;
        let selected_names: Vec<String> = if !self.selected_set.is_empty() {
            self.selected_set.clone()
        } else if let Some(name) = &self.selected_construct {
            vec![name.clone()]
        } else {
            Vec::new()
        };
        if let Some(index) = selected_path {
            if self
                .project
                .as_ref()
                .is_some_and(|project| index < project.model.paths.len())
            {
                self.push_undo();
                if let Some(project) = self.project.as_mut() {
                    let removed = project.model.paths.remove(index);
                    self.status = Some((
                        Tone::Success,
                        format!("Deleted path {} → {}.", removed.from, removed.to),
                    ));
                }
                self.selected_path = None;
                self.mark_dirty();
            }
            return;
        }
        if selected_names.is_empty() {
            return;
        }
        self.push_undo();
        if let Some(project) = self.project.as_mut() {
            project
                .model
                .constructs
                .retain(|construct| !selected_names.contains(&construct.name));
            project.model.paths.retain(|path| {
                !selected_names.contains(&path.from) && !selected_names.contains(&path.to)
            });
            for name in &selected_names {
                project.layout.remove(name);
            }
        }
        self.selected_construct = None;
        self.selected_set.clear();
        self.selected_path = None;
        self.rename_buffer.clear();
        self.rename_focus = false;
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!(
                "Deleted {} construct{} and their paths.",
                selected_names.len(),
                if selected_names.len() == 1 { "" } else { "s" }
            ),
        ));
    }

    pub(crate) fn add_construct_at(&mut self, position: [f32; 2], focus_rename: bool) {
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let base = "Construct";
        let mut name = base.to_string();
        let mut suffix = 2usize;
        while project.model.constructs.iter().any(|c| c.name == name) {
            name = format!("{base} {suffix}");
            suffix += 1;
        }
        project.model.constructs.push(ConstructSpec {
            name: name.clone(),
            indicators: Vec::new(),
            mode: Mode::A,
        });
        project.layout.insert(name.clone(), position);
        self.selected_construct = Some(name.clone());
        self.selected_set = vec![name.clone()];
        self.selected_path = None;
        self.rename_buffer = name.clone();
        self.rename_focus = focus_rename;
        self.mark_dirty();
        self.status = Some((
            Tone::Info,
            format!("Added {name}. Type its name and add indicators in the inspector."),
        ));
    }

    fn tick_status(&mut self, ctx: &egui::Context) {
        let current = self.status.as_ref().map(|(_, message)| message.clone());
        if current != self.last_status_snapshot {
            self.last_status_snapshot = current.clone();
            self.status_since = Some(ctx.input(|input| input.time));
            if current.is_some() && self.prefs.sounds {
                if let Some((tone, _)) = &self.status {
                    let sound = match tone {
                        Tone::Success => sounds::Sound::Success,
                        Tone::Info => sounds::Sound::Notify,
                        Tone::Error => sounds::Sound::Error,
                    };
                    sounds::play(sound, true);
                }
            }
        }
        if let Some((tone, _)) = &self.status {
            if !matches!(tone, Tone::Error) {
                if let Some(since) = self.status_since {
                    let now = ctx.input(|input| input.time);
                    if now - since > 5.0 {
                        self.status = None;
                        self.last_status_snapshot = None;
                    }
                }
            }
        }
    }

    fn tick_auto_recalculate(&mut self) {
        if !self.auto_recalculate || !self.model_dirty {
            return;
        }
        let computed = match (self.project.as_ref(), self.dataset.as_ref()) {
            (Some(project), Some(dataset)) => project
                .model
                .resolve(dataset)
                .ok()
                .and_then(|model| estimate(dataset, &model, &project.options).ok()),
            _ => None,
        };
        if let Some(result) = computed {
            if let Ok(value) = serde_json::to_value(&result) {
                self.results
                    .insert("results.json".to_string(), value.clone());
                if let Some(dir) = &self.project_dir {
                    if let Ok(text) = serde_json::to_string_pretty(&value) {
                        let _ = std::fs::write(dir.join("results.json"), text);
                    }
                }
            }
            self.pls_result = Some(result);
            self.model_dirty = false;
        }
    }

    fn tick_autosave(&mut self) {
        if !self.autosave_enabled || !self.dirty {
            return;
        }
        let Some(path) = self.project_file.clone() else {
            return;
        };
        let Some(since) = self.dirty_since else {
            return;
        };
        if since.elapsed().as_millis() < 1500 {
            return;
        }
        if let (Some(loaded), Some(now)) = (self.loaded_stamp, file_stamp(&path)) {
            if loaded != now {
                self.save_conflict = Some(path);
                self.dirty_since = Some(Instant::now());
                return;
            }
        }
        let result = match self.project.as_ref() {
            Some(project) => project.save(&path),
            None => return,
        };
        match result {
            Ok(()) => {
                self.dirty = false;
                self.dirty_since = None;
                self.last_autosave = Some(Instant::now());
                self.loaded_stamp = file_stamp(&path);
            }
            Err(_) => {
                self.dirty_since = Some(Instant::now());
            }
        }
    }

    pub(crate) fn default_group_settings(&self) -> (String, String, String) {
        let Some(dataset) = self.dataset.as_ref() else {
            return (String::new(), "1".into(), "2".into());
        };
        let mut best: Option<(usize, String, Vec<f64>)> = None;
        for (index, name) in dataset.columns.iter().enumerate() {
            let mut values: Vec<f64> = Vec::new();
            let mut ok = true;
            for row in &dataset.rows {
                let value = row[index];
                if (value - value.round()).abs() > 1e-9 {
                    ok = false;
                    break;
                }
                if !values.iter().any(|v: &f64| (v - value).abs() < 1e-9) {
                    values.push(value);
                }
            }
            if !ok || values.len() < 2 || values.len() > 8 {
                continue;
            }
            let lower = name.to_lowercase();
            let score = if lower.contains("group") {
                0
            } else if lower.contains("service")
                || lower.contains("type")
                || lower.contains("gender")
                || lower.contains("segment")
            {
                1
            } else {
                3
            };
            if best.as_ref().is_none_or(|(s, _, _)| score < *s) {
                values.sort_by(|a, b| a.total_cmp(b));
                best = Some((score, name.clone(), values));
            }
        }
        match best {
            Some((_, name, values)) => (name, trim_number(values[0]), trim_number(values[1])),
            None => (String::new(), "1".into(), "2".into()),
        }
    }

    fn init_form_defaults(&mut self) {
        let constructs: Vec<String> = self
            .project
            .as_ref()
            .map(|project| {
                project
                    .model
                    .constructs
                    .iter()
                    .map(|c| c.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let columns: Vec<String> = self
            .dataset
            .as_ref()
            .map(|dataset| dataset.columns.clone())
            .unwrap_or_default();
        let (group, a, b) = self.default_group_settings();
        self.form.group_column = group;
        self.form.group_a = a;
        self.form.group_b = b;
        if let Some(first) = constructs.first() {
            self.form.from = first.clone();
            self.form.cause = columns.first().cloned().unwrap_or_default();
        }
        if let Some(last) = constructs.last() {
            self.form.to = last.clone();
            self.form.target = last.clone();
        }
        if constructs.len() >= 2 {
            self.form.moderator = constructs[1].clone();
        } else {
            self.form.moderator = constructs.first().cloned().unwrap_or_default();
        }
        if columns.len() >= 2 {
            if self.form.cause.is_empty() {
                self.form.cause = columns[0].clone();
            }
            self.form.outcome = columns
                .iter()
                .find(|name| **name != self.form.cause)
                .cloned()
                .unwrap_or_default();
        } else if let Some(only) = columns.first() {
            self.form.outcome = only.clone();
        }
        self.form.weight_column = columns
            .iter()
            .find(|name| name.to_lowercase().contains("weight"))
            .cloned()
            .unwrap_or_default();
        // Higher-order builder defaults: first two constructs as indicators,
        // last remaining construct as the outcome.
        self.form.higher_order_indicators = constructs.iter().take(2).cloned().collect();
        self.form.higher_order_outcome = constructs
            .iter()
            .rev()
            .find(|name| !self.form.higher_order_indicators.contains(name))
            .cloned()
            .unwrap_or_default();
    }

    /// Executes an analysis form. Returns the primary output file name on
    /// success; sets the status banner either way.
    pub(crate) fn run_form(&mut self, form: &AnalysisForm) -> Option<String> {
        let result = {
            let Some(project) = self.project.as_ref() else {
                self.status = Some((
                    Tone::Error,
                    "Open a project before running an analysis.".into(),
                ));
                return None;
            };
            let Some(dataset) = self.dataset.as_ref() else {
                self.status = Some((Tone::Error, "The project has no dataset.".into()));
                return None;
            };
            run_analysis(project, dataset, form)
        };
        match result {
            Ok(outputs) => {
                if let Some(dir) = self.project_dir.clone() {
                    if let Err(error) = save_outputs(&dir, &outputs) {
                        self.status =
                            Some((Tone::Error, format!("Could not save results: {error}")));
                        return None;
                    }
                }
                for (file, value) in &outputs {
                    self.results.insert(file.clone(), value.clone());
                    if file == "results.json" && form.kind == AnalysisKind::Pls {
                        if let Ok(parsed) = serde_json::from_value::<PlsResult>(value.clone()) {
                            self.pls_result = Some(parsed);
                        }
                    }
                }
                if let Some(dir) = self.project_dir.clone() {
                    if let Some(updated) = load_pls_result(&dir) {
                        self.pls_result = Some(updated);
                    }
                }
                let primary = outputs
                    .first()
                    .map(|(file, _)| file.clone())
                    .unwrap_or_else(|| form.kind.output_file().to_string());
                let files: Vec<String> = outputs.iter().map(|(file, _)| file.clone()).collect();
                self.form_error = None;
                self.status = Some((
                    Tone::Success,
                    format!(
                        "{} finished. Saved {}.",
                        form.kind.label(),
                        files.join(", ")
                    ),
                ));
                Some(primary)
            }
            Err(error) => {
                self.form_error = Some(error.clone());
                self.status = Some((
                    Tone::Error,
                    format!("{} failed: {error}", form.kind.label()),
                ));
                None
            }
        }
    }

    fn run_pls(&mut self) {
        let mut form = self.form.clone();
        form.kind = AnalysisKind::Pls;
        if let Some(file) = self.run_form(&form) {
            self.results_file = file;
            self.view = View::Results;
        }
    }

    pub(crate) fn handle_canvas_actions(&mut self, actions: Vec<CanvasAction>, additive: bool) {
        for action in actions {
            match action {
                CanvasAction::ClearSelection => {
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.selected_path = None;
                    self.rename_focus = false;
                }
                CanvasAction::SelectConstruct(name) => {
                    if additive {
                        if let Some(position) =
                            self.selected_set.iter().position(|item| item == &name)
                        {
                            self.selected_set.remove(position);
                            self.selected_construct = self.selected_set.last().cloned();
                        } else {
                            self.selected_set.push(name.clone());
                            self.selected_construct = Some(name.clone());
                        }
                        self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    } else {
                        if self.selected_construct.as_deref() != Some(name.as_str()) {
                            self.rename_buffer = name.clone();
                        }
                        self.selected_set = vec![name.clone()];
                        self.selected_construct = Some(name);
                        self.rename_focus = false;
                    }
                    self.selected_path = None;
                    self.form_error = None;
                }
                CanvasAction::SelectPath(index) => {
                    self.selected_path = Some(index);
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.rename_focus = false;
                }
                CanvasAction::SelectAll => {
                    if let Some(project) = &self.project {
                        self.selected_set = project
                            .model
                            .constructs
                            .iter()
                            .map(|construct| construct.name.clone())
                            .collect();
                        self.selected_construct = self.selected_set.first().cloned();
                        self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    }
                    self.selected_path = None;
                }
                CanvasAction::Move(name, position) => {
                    if let Some(project) = self.project.as_mut() {
                        project.layout.insert(name, position);
                    }
                    self.mark_dirty();
                }
                CanvasAction::BeginDrag => {
                    self.push_undo();
                }
                CanvasAction::BoxSelect(names) => {
                    self.selected_set = names.clone();
                    self.selected_construct = names.first().cloned();
                    self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    self.selected_path = None;
                    self.rename_focus = false;
                    if names.len() > 1 {
                        self.status =
                            Some((Tone::Info, format!("Selected {} constructs.", names.len())));
                    }
                }
                CanvasAction::RenameRequest(name) => {
                    self.selected_construct = Some(name.clone());
                    if !self.selected_set.contains(&name) {
                        self.selected_set = vec![name.clone()];
                    }
                    self.selected_path = None;
                    self.rename_buffer = name;
                    self.rename_focus = true;
                }
                CanvasAction::ToggleMode(name) => {
                    let current = self.project.as_ref().and_then(|project| {
                        project
                            .model
                            .constructs
                            .iter()
                            .find(|construct| construct.name == name)
                            .map(|construct| construct.mode)
                    });
                    if let Some(current) = current {
                        self.push_undo();
                        let next = if current == Mode::A { Mode::B } else { Mode::A };
                        if let Some(project) = self.project.as_mut() {
                            if let Some(construct) = project
                                .model
                                .constructs
                                .iter_mut()
                                .find(|construct| construct.name == name)
                            {
                                construct.mode = next;
                            }
                        }
                        self.mark_dirty();
                        self.status = Some((
                            Tone::Success,
                            format!(
                                "{name} measurement mode set to {}.",
                                if next == Mode::A {
                                    "reflective (Mode A)"
                                } else {
                                    "formative (Mode B)"
                                }
                            ),
                        ));
                    }
                }
                CanvasAction::DeleteConstruct(name) => {
                    self.selected_construct = Some(name.clone());
                    self.selected_set = vec![name];
                    self.selected_path = None;
                    self.delete_selection();
                }
                CanvasAction::DeletePath(index) => {
                    if self
                        .project
                        .as_ref()
                        .is_some_and(|project| index < project.model.paths.len())
                    {
                        self.push_undo();
                        if let Some(project) = self.project.as_mut() {
                            let removed = project.model.paths.remove(index);
                            self.status = Some((
                                Tone::Success,
                                format!("Deleted path {} → {}.", removed.from, removed.to),
                            ));
                        }
                        self.selected_path = None;
                        self.mark_dirty();
                    }
                }
                CanvasAction::SwapPath(index) => {
                    if self
                        .project
                        .as_ref()
                        .is_some_and(|project| index < project.model.paths.len())
                    {
                        self.push_undo();
                        if let Some(project) = self.project.as_mut() {
                            if let Some(path) = project.model.paths.get_mut(index) {
                                std::mem::swap(&mut path.from, &mut path.to);
                            }
                        }
                        self.mark_dirty();
                        self.status = Some((Tone::Success, "Reversed the path direction.".into()));
                    }
                }
                CanvasAction::CopyConstruct(name) => {
                    self.selected_construct = Some(name.clone());
                    self.selected_set = vec![name];
                    self.copy_selected();
                }
                CanvasAction::AutoLayout => {
                    self.push_undo();
                    if let Some(project) = self.project.as_mut() {
                        project.layout =
                            canvas::default_layout(&project.model.constructs, &project.model.paths);
                    }
                    self.canvas_view.fit();
                    self.mark_dirty();
                    self.status = Some((Tone::Info, "Constructs arranged in layers.".into()));
                }
                CanvasAction::FitView => {
                    self.canvas_view.fit();
                }
                CanvasAction::AddConstructAt(position) => {
                    self.push_undo();
                    self.add_construct_at(position, true);
                }
                CanvasAction::PasteAt(position) => {
                    self.paste_clipboard(Some(position));
                }
                CanvasAction::ConnectPick(name) => {
                    if !self.add_path_mode {
                        continue;
                    }
                    match self.connect_from.clone() {
                        None => {
                            self.connect_from = Some(name);
                        }
                        Some(source) if source == name => {
                            self.connect_from = None;
                        }
                        Some(source) => {
                            let mut added = false;
                            let mut duplicate = false;
                            let mut creates_cycle = source == name;
                            let already = self.project.as_ref().is_some_and(|project| {
                                project
                                    .model
                                    .paths
                                    .iter()
                                    .any(|path| path.from == source && path.to == name)
                            });
                            if !already && !creates_cycle {
                                let mut stack = vec![name.clone()];
                                let mut seen: Vec<String> = Vec::new();
                                while let Some(current) = stack.pop() {
                                    if current == source {
                                        creates_cycle = true;
                                        break;
                                    }
                                    if seen.contains(&current) {
                                        continue;
                                    }
                                    seen.push(current.clone());
                                    if let Some(project) = self.project.as_ref() {
                                        for path in &project.model.paths {
                                            if path.from == current {
                                                stack.push(path.to.clone());
                                            }
                                        }
                                    }
                                }
                            }
                            if already {
                                duplicate = true;
                            } else if !creates_cycle {
                                self.push_undo();
                                if let Some(project) = self.project.as_mut() {
                                    project.model.paths.push(PathSpec {
                                        from: source.clone(),
                                        to: name.clone(),
                                    });
                                    added = true;
                                }
                            }
                            self.connect_from = None;
                            self.add_path_mode = false;
                            if added {
                                self.mark_dirty();
                                self.status =
                                    Some((Tone::Success, format!("Added path {source} → {name}.")));
                            } else if duplicate {
                                self.status = Some((
                                    Tone::Error,
                                    format!("The path {source} → {name} already exists."),
                                ));
                            } else if creates_cycle {
                                self.status = Some((
                                    Tone::Error,
                                    format!(
                                        "The connection {source} → {name} would create a cycle."
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    pub(crate) fn export_model_svg(&mut self) {
        let Some(project) = self.project.as_ref() else {
            self.status = Some((
                Tone::Error,
                "Open a project before exporting a graph.".into(),
            ));
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG image", &["svg"])
            .set_file_name("model.svg")
            .save_file()
        else {
            return;
        };
        let svg = canvas::export_svg(
            &project.model.constructs,
            &project.model.paths,
            &project.layout,
            self.pls_result.as_ref(),
            &project.name,
        );
        match std::fs::write(&path, svg) {
            Ok(()) => {
                self.status = Some((
                    Tone::Success,
                    format!("Exported model graph to {}.", path.display()),
                ));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not export graph: {error}")));
            }
        }
    }

    fn tick_capture(&mut self) {
        let outcome = self
            .capture_outcome
            .lock()
            .ok()
            .and_then(|mut guard| guard.take());
        if let Some(result) = outcome {
            match result {
                Ok(message) => self.status = Some((Tone::Success, message)),
                Err(message) => self.status = Some((Tone::Error, message)),
            }
        }
    }

    pub(crate) fn request_capture(&mut self, ctx: &egui::Context, mode: CaptureMode) {
        let Some(rect) = self.canvas_view.last_rect else {
            self.status = Some((
                Tone::Error,
                "Open Model view before capturing the graph.".into(),
            ));
            return;
        };
        let ppp = ctx.pixels_per_point().max(0.5);
        let x0 = (rect.min.x * ppp).floor().max(0.0) as u32;
        let y0 = (rect.min.y * ppp).floor().max(0.0) as u32;
        let x1 = (rect.max.x * ppp).ceil().max(0.0) as u32;
        let y1 = (rect.max.y * ppp).ceil().max(0.0) as u32;
        let ctx2 = ctx.clone();
        let outcome = Arc::clone(&self.capture_outcome);
        self.status = Some((Tone::Info, "Capturing model canvas...".into()));
        ctx.request_screenshot(move |image: Arc<egui::ColorImage>| {
            let [width, height] = image.resolution();
            let x0 = (x0 as usize).min(width);
            let y0 = (y0 as usize).min(height);
            let x1 = (x1 as usize).min(width);
            let y1 = (y1 as usize).min(height);
            if x1 <= x0 || y1 <= y0 {
                if let Ok(mut guard) = outcome.lock() {
                    *guard = Some(Err("Canvas capture is empty.".into()));
                }
                ctx2.request_repaint();
                return;
            }
            let raw = image.as_raw();
            let row_bytes = (x1 - x0) * 4;
            let mut pixels = Vec::with_capacity(row_bytes * (y1 - y0));
            for row in y0..y1 {
                let start = (row * width + x0) * 4;
                pixels.extend_from_slice(&raw[start..start + row_bytes]);
            }
            let cropped = egui::ColorImage::from_rgba_unmultiplied([x1 - x0, y1 - y0], &pixels);
            let result = match mode {
                CaptureMode::CopyClipboard => {
                    ctx2.copy_image(cropped);
                    Ok("Copied model graph to the clipboard.".to_string())
                }
                CaptureMode::SavePng(path) => {
                    let width_px = (x1 - x0) as u32;
                    let height_px = (y1 - y0) as u32;
                    image::save_buffer(
                        &path,
                        cropped.as_raw(),
                        width_px,
                        height_px,
                        image::ExtendedColorType::Rgba8,
                    )
                    .map(|_| format!("Saved graph image to {}.", path.display()))
                    .map_err(|error| format!("Could not save PNG: {error}"))
                }
            };
            if let Ok(mut guard) = outcome.lock() {
                *guard = Some(result);
            }
            ctx2.request_repaint();
        });
    }

    fn graph_dialog_window(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.graph_dialog_open {
            return;
        }
        let mut open = self.graph_dialog_open;
        let mut copy_png = false;
        let mut save_png = false;
        let mut save_svg = false;
        egui::Window::new(tr("Graph export"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    RichText::new("Capture the current Model canvas as a clean image.")
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
                ui.add_space(6.0);
                ui.checkbox(
                    &mut self.graph_override_background,
                    RichText::new(tr("Override background"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new("Plain white background without the canvas dot grid.")
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
                let mut hide = !self.show_indicators;
                if ui
                    .checkbox(
                        &mut hide,
                        RichText::new(tr("Hide indicators in export"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    self.show_indicators = !hide;
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button_icon(ui, p, Icon::Copy, tr("Copy PNG to clipboard")).clicked()
                    {
                        copy_png = true;
                    }
                    if outlined_button(ui, p, tr("Save PNG...")).clicked() {
                        save_png = true;
                    }
                    if outlined_button(ui, p, tr("Save SVG...")).clicked() {
                        save_svg = true;
                    }
                });
            });
        if !open {
            self.graph_dialog_open = false;
        }
        if copy_png {
            self.request_capture(ctx, CaptureMode::CopyClipboard);
        }
        if save_png {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("PNG image", &["png"])
                .set_file_name("model.png")
                .save_file()
            {
                self.request_capture(ctx, CaptureMode::SavePng(path));
            }
        }
        if save_svg {
            self.export_model_svg();
        }
    }

    fn save_conflict_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(path) = self.save_conflict.clone() else {
            return;
        };
        let mut overwrite = false;
        let mut reload = false;
        let mut cancel = false;
        egui::Window::new("File changed on disk")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new(format!(
                        "{} was changed by another program since it was opened.",
                        path.display()
                    ))
                    .size(13.5)
                    .color(p.on_surface),
                );
                ui.label(
                    RichText::new("Choose whether to overwrite the external changes, reload the file from disk, or cancel saving.")
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button_icon(ui, p, Icon::Check, "Overwrite disk").clicked() {
                        overwrite = true;
                    }
                    if outlined_button(ui, p, "Reload from disk").clicked() {
                        reload = true;
                    }
                    if outlined_button(ui, p, "Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
        if overwrite {
            self.save_conflict = None;
            self.loaded_stamp = None;
            self.save_project(false);
        } else if reload {
            self.save_conflict = None;
            self.load_project(path);
            self.status = Some((Tone::Info, "Reloaded project from disk.".into()));
        } else if cancel {
            self.save_conflict = None;
            self.status = Some((
                Tone::Info,
                "Save cancelled. The file on disk was not changed.".into(),
            ));
        }
    }

    fn preferences_window(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.prefs_open {
            return;
        }
        let mut open = self.prefs_open;
        let mut changed = false;
        let mut reset = false;
        egui::Window::new(tr("Preferences"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(500.0);
                ui.label(
                    RichText::new(tr("Theme"))
                        .size(12.5)
                        .strong()
                        .color(p.on_surface),
                );
                ui.horizontal_wrapped(|ui| {
                    for theme in ThemeSet::ALL {
                        if widgets::chip(ui, p, theme.label(), self.prefs.theme == theme).clicked()
                        {
                            self.prefs.theme = theme;
                            changed = true;
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr("Language"))
                        .size(12.5)
                        .strong()
                        .color(p.on_surface),
                );
                ui.horizontal_wrapped(|ui| {
                    for lang in [Lang::En, Lang::Id] {
                        if widgets::chip(ui, p, lang.label(), self.prefs.language == lang).clicked()
                        {
                            self.prefs.language = lang;
                            changed = true;
                        }
                    }
                });
                ui.add_space(8.0);
                ui.columns(2, |columns| {
                    columns[0].label(
                        RichText::new(tr("Interface scale"))
                            .size(12.5)
                            .strong()
                            .color(p.on_surface),
                    );
                    if columns[0]
                        .add(egui::Slider::new(&mut self.prefs.ui_scale, 0.75..=1.5).step_by(0.05))
                        .changed()
                    {
                        changed = true;
                    }
                    columns[1].label(
                        RichText::new(tr("Font scale"))
                            .size(12.5)
                            .strong()
                            .color(p.on_surface),
                    );
                    if columns[1]
                        .add(egui::Slider::new(&mut self.prefs.font_scale, 0.8..=1.4).step_by(0.05))
                        .changed()
                    {
                        changed = true;
                    }
                });
                ui.add_space(8.0);
                if ui
                    .checkbox(
                        &mut self.prefs.high_contrast,
                        RichText::new(tr("High contrast"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(
                        &mut self.prefs.animations,
                        RichText::new(tr("Animations"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(
                        &mut self.prefs.sounds,
                        RichText::new(tr("Sound notifications"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(
                        &mut self.prefs.snap_to_grid,
                        RichText::new(tr("Snap to grid"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    changed = true;
                }
                if ui
                    .checkbox(
                        &mut self.prefs.show_grid,
                        RichText::new(tr("Show grid"))
                            .size(13.0)
                            .color(p.on_surface),
                    )
                    .changed()
                {
                    changed = true;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if outlined_button(ui, p, tr("Reset defaults")).clicked() {
                        reset = true;
                    }
                    if tonal_button(ui, p, tr("Done")).clicked() {
                        self.prefs_open = false;
                    }
                });
            });
        if !open {
            self.prefs_open = false;
        }
        if reset {
            self.prefs = Preferences::default();
            changed = true;
        }
        if changed {
            self.prefs = self.prefs.clone().sanitized();
            self.prefs.save();
        }
    }

    pub(crate) fn generate_data_groups(&mut self) {
        let Some(dataset) = self.dataset.as_mut() else {
            return;
        };
        let count = self.data_group_count.clamp(2, 6);
        let n = dataset.n_obs();
        let column_name = "data_group";
        let mut labels: Vec<f64> = (0..n).map(|index| (index % count) as f64 + 1.0).collect();
        // Deterministic Fisher-Yates shuffle with a small LCG seed.
        let mut state = 0x9E37_79B9_7F4A_7C15u64 ^ (n as u64);
        for index in (1..n).rev() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let target = ((state >> 33) as usize) % (index + 1);
            labels.swap(index, target);
        }
        let existing = dataset.column_index(column_name);
        if let Some(column) = existing {
            for (row, label) in dataset.rows.iter_mut().zip(&labels) {
                row[column] = *label;
            }
        } else {
            dataset.columns.push(column_name.to_string());
            for (row, label) in dataset.rows.iter_mut().zip(&labels) {
                row.push(*label);
            }
        }
        self.generated_group_column = Some(column_name.to_string());
        self.form.group_column = column_name.to_string();
        self.form.group_a = "1".into();
        self.form.group_b = "2".into();
        self.status = Some((
            Tone::Success,
            format!(
                "Generated {count} balanced data groups in column {column_name}. Group column set for MGA/MICOM/CB-SEM MGA."
            ),
        ));
    }

    pub(crate) fn clear_data_groups(&mut self) {
        let Some(name) = self.generated_group_column.clone() else {
            self.status = Some((Tone::Info, "No generated data groups to clear.".into()));
            return;
        };
        if let Some(dataset) = self.dataset.as_mut() {
            if let Some(column) = dataset.column_index(&name) {
                dataset.columns.remove(column);
                for row in dataset.rows.iter_mut() {
                    row.remove(column);
                }
            }
        }
        if self.form.group_column == name {
            self.form.group_column.clear();
        }
        self.generated_group_column = None;
        self.status = Some((Tone::Info, "Cleared generated data groups.".into()));
    }

    pub(crate) fn use_group_source(&mut self) {
        let Some(dataset) = self.dataset.as_ref() else {
            return;
        };
        let Some(column) = dataset.column_index(&self.data_group_source) else {
            return;
        };
        let mut values: Vec<f64> = Vec::new();
        for row in &dataset.rows {
            let value = row[column];
            if !values.iter().any(|v| (v - value).abs() < 1e-9) {
                values.push(value);
            }
        }
        values.sort_by(|a, b| a.total_cmp(b));
        if values.len() < 2 {
            self.status = Some((
                Tone::Error,
                format!(
                    "{} needs at least two distinct values for grouping.",
                    self.data_group_source
                ),
            ));
            return;
        }
        self.form.group_column = self.data_group_source.clone();
        self.form.group_a = trim_number(values[0]);
        self.form.group_b = trim_number(values[1]);
        self.status = Some((
            Tone::Success,
            format!(
                "{} set as group column (A={}, B={}).",
                self.data_group_source, self.form.group_a, self.form.group_b
            ),
        ));
    }

    pub(crate) fn shortcuts_window(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.shortcuts_open {
            return;
        }
        let mut open = self.shortcuts_open;
        egui::Window::new("Keyboard shortcuts")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("Work faster on the canvas and across the workspace.")
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
                ui.add_space(6.0);
                let rows = [
                    ("Ctrl+O", "Open project"),
                    ("Ctrl+S", "Save project"),
                    ("Ctrl+Shift+S", "Save project as"),
                    ("Ctrl+Enter", "Run PLS algorithm"),
                    ("Ctrl+Z", "Undo"),
                    ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
                    ("Ctrl+C / Ctrl+V", "Copy / paste selected constructs"),
                    ("Ctrl+A", "Select all constructs (Model view)"),
                    ("Delete", "Delete selected construct(s) or path"),
                    ("F2 / double-click", "Rename selected construct"),
                    ("+ / - / 0", "Zoom in / out / reset (Model view)"),
                    ("F", "Fit canvas (Model view)"),
                    ("Wheel", "Zoom canvas at pointer"),
                    ("Space+drag / middle drag", "Pan canvas"),
                    ("Drag empty canvas", "Box select constructs"),
                    ("Double-click empty canvas", "Add construct at pointer"),
                    ("Arrow keys", "Nudge selected constructs (Model view)"),
                    ("Ctrl+,", "Open Preferences"),
                    ("Ctrl+1 … Ctrl+6", "Switch views"),
                    ("F1", "Show or hide this help"),
                    ("Esc", "Cancel connect / close dialogs"),
                ];
                egui::Grid::new("shortcuts_grid")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        for (shortcut, action) in rows {
                            ui.label(
                                RichText::new(shortcut)
                                    .monospace()
                                    .size(12.0)
                                    .color(p.primary),
                            );
                            ui.label(RichText::new(action).size(12.5).color(p.on_surface));
                            ui.end_row();
                        }
                    });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if outlined_button(ui, p, "Close").clicked() {
                        self.shortcuts_open = false;
                    }
                    ui.label(
                        RichText::new("Sembery · clean-room SmartPLS 4 reimplementation")
                            .size(11.5)
                            .color(p.on_surface_variant),
                    );
                });
            });
        if !open {
            self.shortcuts_open = false;
        }
    }

    fn view_subtitle(&self) -> String {
        match self.view {
            View::Overview => self
                .project
                .as_ref()
                .map(|project| project.name.clone())
                .unwrap_or_else(|| tr("Open a project to begin").into()),
            View::Data => self
                .dataset
                .as_ref()
                .map(|dataset| {
                    format!(
                        "{} observations · {} columns",
                        dataset.n_obs(),
                        dataset.n_vars()
                    )
                })
                .unwrap_or_else(|| "No dataset loaded".into()),
            View::Model => tr("Draw constructs and structural paths").into(),
            View::Results => tr("Estimates saved for this project").into(),
            View::Analysis => tr("Run any SmartPLS analysis").into(),
            View::Report => tr("Export HTML, Markdown, CSV, Excel or Word").into(),
        }
    }

    fn nav_rail(&mut self, ui: &mut Ui, p: &Palette) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(12), p.primary);
            let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(22.0));
            paint_icon(ui.painter(), icon_rect, Icon::Model, p.on_primary, 1.9);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.add_space(1.0);
                ui.label(
                    RichText::new("Sembery")
                        .size(19.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new("PLS-SEM workspace")
                        .size(11.0)
                        .color(p.on_surface_variant),
                );
            });
        });
        ui.add_space(18.0);
        ui.label(
            RichText::new("Workspace")
                .size(11.0)
                .strong()
                .color(p.on_surface_variant),
        );
        ui.add_space(4.0);
        let mut clicked: Option<View> = None;
        for (view, icon) in [
            (View::Overview, Icon::Overview),
            (View::Data, Icon::Data),
            (View::Model, Icon::Model),
            (View::Results, Icon::Results),
            (View::Analysis, Icon::Chart),
            (View::Report, Icon::Report),
        ] {
            let selected = self.view == view;
            let label = match view {
                View::Analysis => "Analysis".to_string(),
                _ => view.title().to_string(),
            };
            if nav_item(ui, p, icon, &label, selected).clicked() {
                clicked = Some(view);
            }
        }
        if let Some(view) = clicked {
            self.view = view;
        }
        ui.add_space(10.0);
        ui.separator();
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            soft_card(p).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    if let (Some(project), Some(dataset)) = (&self.project, &self.dataset) {
                        ui.label(
                            RichText::new(&project.name)
                                .size(13.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} observations · {} constructs",
                                dataset.n_obs(),
                                project.model.constructs.len()
                            ))
                            .size(11.5)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(2.0);
                        let saved = self.results.len();
                        ui.label(
                            RichText::new(format!(
                                "{saved} saved result file{}",
                                if saved == 1 { "" } else { "s" }
                            ))
                            .size(11.5)
                            .color(p.on_secondary_container),
                        );
                    } else {
                        ui.label(
                            RichText::new(tr("No project open"))
                                .size(13.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.label(
                            RichText::new(
                                "Open a project.json to load data, model and saved results.",
                            )
                            .size(11.5)
                            .color(p.on_surface_variant),
                        );
                    }
                });
            });
        });
    }

    fn top_bar(&mut self, ui: &mut Ui, p: &Palette) {
        let title = self.view.title().to_string();
        let subtitle = self.view_subtitle();
        let ready = self.is_ready();
        let mut run_clicked = false;
        let mut save_clicked = false;
        let mut open_clicked = false;
        let mut theme_clicked = false;
        let mut help_clicked = false;
        let mut prefs_clicked = false;
        let theme_label = self.prefs.theme.label();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(title).size(24.0).strong().color(p.on_surface));
                ui.label(
                    RichText::new(subtitle)
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ready {
                    if primary_button_icon(ui, p, Icon::Play, tr("Run PLS"))
                        .on_hover_text("Run the PLS-SEM algorithm (Ctrl+Enter)")
                        .clicked()
                    {
                        run_clicked = true;
                    }
                } else {
                    let _ = widgets::disabled_button(ui, p, tr("Run PLS"));
                }
                if ready
                    && outlined_button(ui, p, tr("Save"))
                        .on_hover_text("Save project (Ctrl+S)")
                        .clicked()
                {
                    save_clicked = true;
                }
                if outlined_button(ui, p, tr("Open"))
                    .on_hover_text("Open project (Ctrl+O)")
                    .clicked()
                {
                    open_clicked = true;
                }
                if icon_button(ui, p, Icon::Help, "Keyboard shortcuts (F1)").clicked() {
                    help_clicked = true;
                }
                if icon_button(ui, p, Icon::Sliders, "Preferences (Ctrl+,)").clicked() {
                    prefs_clicked = true;
                }
                if icon_button(
                    ui,
                    p,
                    Icon::Theme,
                    &format!("Theme: {theme_label} (click to cycle)"),
                )
                .clicked()
                {
                    theme_clicked = true;
                }
            });
        });
        if run_clicked {
            self.run_pls();
        }
        if save_clicked {
            self.save_project(false);
        }
        if open_clicked {
            self.open_dialog();
        }
        if help_clicked {
            self.shortcuts_open = !self.shortcuts_open;
        }
        if prefs_clicked {
            self.prefs_open = true;
        }
        if theme_clicked {
            self.prefs.theme = self.prefs.theme.next();
            self.prefs.save();
            self.status = Some((
                Tone::Info,
                format!("Theme set to {}.", self.prefs.theme.label()),
            ));
        }
    }

    fn overview_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(project) = self.project.as_ref() else {
            ui.add_space(20.0);
            let mut open_clicked = false;
            let mut import_clicked = false;
            let mut open_recent: Option<String> = None;
            let recent = self.recent.clone();
            ScrollArea::vertical().id_salt("welcome_scroll").show(ui, |ui| {
                widgets::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add_space(8.0);
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(16), p.primary_container);
                    paint_icon(
                        ui.painter(),
                        Rect::from_center_size(rect.center(), Vec2::splat(28.0)),
                        Icon::Sparkle,
                        p.primary,
                        2.0,
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(tr("Structural equation modeling, without the clutter"))
                            .size(24.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    ui.label(
                        RichText::new(
                            tr("Open a Sembery project to inspect your data, draw a path model, run PLS-SEM analyses and export a report. Everything stays in plain JSON next to your data."),
                        )
                        .size(14.0)
                        .color(p.on_surface_variant),
                    );
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        open_clicked = primary_button_icon(ui, p, Icon::Open, tr("Open project")).clicked();
                        import_clicked = outlined_button(ui, p, tr("Import data file")).clicked();
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(tr("Tip: drop a project.json or data file (CSV, Excel, SPSS) anywhere on this window. Ctrl+O opens a project."))
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                    if !recent.is_empty() {
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("Recent projects")
                                .size(13.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        for entry in recent.iter().take(6) {
                            let exists = Path::new(entry).exists();
                            let label = format!(
                                "{}  ·  {}",
                                Path::new(entry)
                                    .file_name()
                                    .map(|name| name.to_string_lossy().to_string())
                                    .unwrap_or_else(|| entry.clone()),
                                entry
                            );
                            ui.horizontal(|ui| {
                                let response = ui.add(
                                    egui::Button::new(
                                        RichText::new(if exists { label } else { format!("{entry} (missing)") })
                                            .size(12.5)
                                            .color(if exists { p.on_surface } else { p.on_surface_variant }),
                                    )
                                    .fill(if exists { p.surface_container } else { p.bg })
                                    .stroke(Stroke::new(1.0, p.outline_variant))
                                    .corner_radius(CornerRadius::same(10))
                                    .min_size(Vec2::new(0.0, 30.0)),
                                );
                                if response.clicked() && exists {
                                    open_recent = Some(entry.clone());
                                }
                            });
                        }
                    }
                    ui.add_space(6.0);
                });
            });
            if open_clicked {
                self.open_dialog();
            }
            if import_clicked {
                self.import_data_dialog();
            }
            if let Some(path) = open_recent {
                self.load_project(PathBuf::from(path));
            }
            return;
        };
        let project_name = project.name.clone();
        let constructs = project.model.constructs.len();
        let paths = project.model.paths.len();
        let n = self.dataset.as_ref().map_or(0, Dataset::n_obs);
        let columns = self.dataset.as_ref().map_or(0, Dataset::n_vars);
        let saved = self.results.len();
        let construct_names: Vec<String> = project
            .model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect();
        let path_rows: Vec<(String, String, Option<f64>)> = project
            .model
            .paths
            .iter()
            .map(|path| {
                let coefficient = self.pls_result.as_ref().and_then(|result| {
                    let from = result
                        .construct_names
                        .iter()
                        .position(|n| n == &path.from)?;
                    let to = result.construct_names.iter().position(|n| n == &path.to)?;
                    Some(result.path_matrix[from][to])
                });
                (path.from.clone(), path.to.clone(), coefficient)
            })
            .collect();
        let has_result = self.pls_result.is_some();
        let saved_files: Vec<(String, String)> = self
            .results
            .keys()
            .map(|file| (file.clone(), humanize(file)))
            .collect();
        let mut run_clicked = false;
        let mut launcher_clicked = false;
        let mut export_clicked = false;
        let mut open_result: Option<String> = None;
        let mut open_clicked = false;
        let mut import_clicked = false;
        ScrollArea::vertical().id_salt("overview_scroll").show(ui, |ui| {
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&project_name).size(20.0).strong().color(p.on_surface));
                        ui.label(
                            RichText::new(format!(
                                "{n} observations · {columns} columns · {constructs} constructs · {paths} paths"
                            ))
                            .size(13.0)
                            .color(p.on_surface_variant),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if has_result {
                            badge(ui, p, "PLS estimated", Tone::Success);
                        } else {
                            badge(ui, p, "Not estimated yet", Tone::Info);
                        }
                    });
                });
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button_icon(ui, p, Icon::Play, tr("Run PLS")).clicked() {
                        run_clicked = true;
                    }
                    if tonal_button_icon(ui, p, Icon::Chart, tr("Open analysis launcher")).clicked() {
                        launcher_clicked = true;
                    }
                    if outlined_button(ui, p, tr("Report & export")).clicked() {
                        export_clicked = true;
                    }
                    if outlined_button(ui, p, tr("Import data file")).clicked() {
                        import_clicked = true;
                    }
                    if outlined_button(ui, p, tr("Open project folder")).clicked() {
                        open_clicked = true;
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                stat_tile(ui, p, Icon::Data, tr("Observations"), &n.to_string(), "rows in the dataset");
                stat_tile(ui, p, Icon::Sliders, tr("Columns"), &columns.to_string(), "observed variables");
                stat_tile(ui, p, Icon::Model, tr("Constructs"), &constructs.to_string(), "composites in the model");
                stat_tile(ui, p, Icon::Connect, tr("Paths"), &paths.to_string(), "structural relationships");
                stat_tile(ui, p, Icon::Results, tr("Saved analyses"), &saved.to_string(), "result files on disk");
            });
            ui.add_space(20.0);
            if ui.available_width() > 980.0 {
                ui.columns(2, |columns| {
                    model_summary_card(&mut columns[0], p, &construct_names, &path_rows);
                    quick_actions_card(
                        &mut columns[1],
                        p,
                        &saved_files,
                        &mut run_clicked,
                        &mut launcher_clicked,
                        &mut open_result,
                    );
                });
            } else {
                model_summary_card(ui, p, &construct_names, &path_rows);
                ui.add_space(14.0);
                quick_actions_card(ui, p, &saved_files, &mut run_clicked, &mut launcher_clicked, &mut open_result);
            }
            ui.add_space(14.0);
            let mut settings_changed = false;
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(tr("PLS algorithm settings"))
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(tr("Applied the next time the model is estimated."))
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
                if let Some(project) = self.project.as_mut() {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            field_label(ui, p, tr("Weighting scheme"));
                            egui::ComboBox::from_id_salt("pls_weighting")
                                .selected_text(match project.options.weighting {
                                    WeightingScheme::Path => "Path",
                                    WeightingScheme::Factor => "Factor",
                                    WeightingScheme::Pca => "PCA",
                                })
                                .width(140.0)
                                .show_ui(ui, |ui| {
                                    for (label, scheme) in [
                                        ("Path", WeightingScheme::Path),
                                        ("Factor", WeightingScheme::Factor),
                                        ("PCA", WeightingScheme::Pca),
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut project.options.weighting,
                                                scheme,
                                                label,
                                            )
                                            .changed()
                                        {
                                            settings_changed = true;
                                        }
                                    }
                                });
                        });
                        ui.vertical(|ui| {
                            field_label(ui, p, tr("Convergence tolerance"));
                            if ui
                                .add(
                                    egui::DragValue::new(&mut project.options.tolerance)
                                        .range(1e-12..=1e-2)
                                        .speed(1e-8),
                                )
                                .changed()
                            {
                                settings_changed = true;
                            }
                        });
                        ui.vertical(|ui| {
                            field_label(ui, p, tr("Max iterations"));
                            if ui
                                .add(
                                    egui::DragValue::new(&mut project.options.max_iterations)
                                        .range(10..=100000)
                                        .speed(10.0),
                                )
                                .changed()
                            {
                                settings_changed = true;
                            }
                        });
                        ui.vertical(|ui| {
                            field_label(ui, p, tr("Indicators"));
                            if ui
                                .checkbox(
                                    &mut project.options.standardize,
                                    RichText::new(tr("Standardise data"))
                                        .size(12.5)
                                        .color(p.on_surface),
                                )
                                .changed()
                            {
                                settings_changed = true;
                            }
                        });
                    });
                }
            });
            if settings_changed {
                self.mark_dirty();
            }
        });
        if run_clicked {
            self.run_pls();
        }
        if launcher_clicked {
            self.view = View::Analysis;
        }
        if export_clicked {
            self.view = View::Report;
        }
        if open_clicked {
            if let Some(dir) = &self.project_dir {
                #[cfg(target_os = "windows")]
                {
                    let _ = std::process::Command::new("explorer").arg(dir).spawn();
                }
            }
        }
        if import_clicked {
            self.import_data_dialog();
        }
        if let Some(file) = open_result {
            self.results_file = file;
            self.view = View::Results;
        }
    }

    fn data_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(dataset) = self.dataset.clone() else {
            empty_state(
                ui,
                p,
                Icon::Data,
                tr("No dataset loaded"),
                "Open a project with a CSV, Excel or SPSS data file to inspect observations here.",
            );
            return;
        };
        let n = dataset.n_obs();
        let columns = dataset.columns.clone();
        if self.data_group_source.is_empty() {
            self.data_group_source = self.form.group_column.clone();
            if self.data_group_source.is_empty() || !columns.contains(&self.data_group_source) {
                self.data_group_source = columns.first().cloned().unwrap_or_default();
            }
        }
        let strategy = self.project.as_ref().map(|project| {
            match format!("{:?}", project.missing_strategy).as_str() {
                "MeanReplacement" => "Mean replacement".to_string(),
                "CasewiseDeletion" => "Casewise deletion".to_string(),
                other => other.to_string(),
            }
        });
        ui.horizontal_wrapped(|ui| {
            badge(ui, p, &format!("{n} rows"), Tone::Info);
            badge(ui, p, &format!("{} columns", columns.len()), Tone::Info);
            if let Some(strategy) = strategy {
                badge(ui, p, &format!("Missing values: {strategy}"), Tone::Info);
            }
        });
        ui.add_space(8.0);
        let mut import_clicked = false;
        let mut export_clicked = false;
        ui.horizontal_wrapped(|ui| {
            if outlined_button(ui, p, tr("Import data file")).clicked() {
                import_clicked = true;
            }
            if outlined_button(ui, p, tr("Export CSV")).clicked() {
                export_clicked = true;
            }
            ui.add_space(4.0);
            egui::ComboBox::from_id_salt("data_summary")
                .selected_text(if self.data_summary_column.is_empty() {
                    "Column summary: none".to_string()
                } else {
                    format!("Summary: {}", self.data_summary_column)
                })
                .width(190.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.data_summary_column, String::new(), "None");
                    for column in &columns {
                        ui.selectable_value(&mut self.data_summary_column, column.clone(), column);
                    }
                });
            egui::ComboBox::from_id_salt("data_sort")
                .selected_text(if self.data_sort_column.is_empty() {
                    "Sort: dataset order".to_string()
                } else {
                    format!("Sort: {}", self.data_sort_column)
                })
                .width(170.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.data_sort_column, String::new(), "Dataset order");
                    for column in &columns {
                        ui.selectable_value(&mut self.data_sort_column, column.clone(), column);
                    }
                });
            ui.checkbox(
                &mut self.data_sort_asc,
                RichText::new(tr("Ascending"))
                    .size(12.5)
                    .color(p.on_surface),
            );
        });
        ui.add_space(4.0);
        let mut clear_filter = false;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.data_filter)
                    .desired_width(220.0)
                    .hint_text(tr("Filter rows...")),
            );
            if !self.data_filter.is_empty() && outlined_button(ui, p, "Clear filter").clicked() {
                clear_filter = true;
            }
            ui.menu_button(tr("Columns"), |ui| {
                ui.set_min_width(210.0);
                for column in &columns {
                    let mut visible = !self.hidden_columns.contains(column);
                    if ui.checkbox(&mut visible, column).changed() {
                        if visible {
                            self.hidden_columns.retain(|item| item != column);
                        } else {
                            self.hidden_columns.push(column.clone());
                        }
                    }
                }
                ui.separator();
                if ui.button(tr("Show all columns")).clicked() {
                    self.hidden_columns.clear();
                    ui.close();
                }
            });
            if !self.hidden_columns.is_empty() {
                badge(
                    ui,
                    p,
                    &format!("{} hidden", self.hidden_columns.len()),
                    Tone::Info,
                );
            }
        });
        if clear_filter {
            self.data_filter.clear();
        }
        ui.add_space(4.0);
        let mut use_group = false;
        let mut generate_groups = false;
        let mut clear_groups = false;
        ui.horizontal_wrapped(|ui| {
            field_label(ui, p, tr("Data groups"));
            egui::ComboBox::from_id_salt("data_group_source")
                .selected_text(self.data_group_source.clone())
                .width(150.0)
                .show_ui(ui, |ui| {
                    for column in &columns {
                        ui.selectable_value(&mut self.data_group_source, column.clone(), column);
                    }
                });
            if outlined_button(ui, p, tr("Use as group column")).clicked() {
                use_group = true;
            }
            ui.label(
                RichText::new("Groups")
                    .size(12.0)
                    .color(p.on_surface_variant),
            );
            ui.add(egui::DragValue::new(&mut self.data_group_count).range(2..=6));
            if outlined_button(ui, p, tr("Generate groups")).clicked() {
                generate_groups = true;
            }
            if outlined_button(ui, p, tr("Clear groups")).clicked() {
                clear_groups = true;
            }
            if let Some(name) = &self.generated_group_column {
                badge(ui, p, &format!("{name} active"), Tone::Success);
            }
        });
        // Visible columns, row filter and sorting.
        let visible_columns: Vec<usize> = columns
            .iter()
            .enumerate()
            .filter(|(_, name)| !self.hidden_columns.contains(name))
            .map(|(index, _)| index)
            .collect();
        let filter_lower = self.data_filter.trim().to_lowercase();
        let mut rows_filtered: Vec<usize> = (0..n)
            .filter(|&row| {
                if filter_lower.is_empty() {
                    return true;
                }
                visible_columns.iter().any(|&column| {
                    format_cell(dataset.rows[row][column])
                        .to_lowercase()
                        .contains(&filter_lower)
                })
            })
            .collect();
        if let Some(column) = columns
            .iter()
            .position(|name| name == &self.data_sort_column)
        {
            let asc = self.data_sort_asc;
            rows_filtered.sort_by(|&left, &right| {
                let a = dataset.rows[left][column];
                let b = dataset.rows[right][column];
                let comparison = a.total_cmp(&b);
                if asc {
                    comparison.then(left.cmp(&right))
                } else {
                    comparison.reverse().then(left.cmp(&right))
                }
            });
        }
        let filtered_count = rows_filtered.len();
        if let Some(column) = columns
            .iter()
            .position(|name| name == &self.data_summary_column)
        {
            let values: Vec<f64> = rows_filtered
                .iter()
                .map(|&row| dataset.rows[row][column])
                .collect();
            if !values.is_empty() {
                let count = values.len();
                let sum: f64 = values.iter().sum();
                let mean = sum / count as f64;
                let min = values.iter().copied().fold(f64::INFINITY, f64::min);
                let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                ui.horizontal_wrapped(|ui| {
                    badge(
                        ui,
                        p,
                        &format!("{}: n={}", self.data_summary_column, count),
                        Tone::Info,
                    );
                    badge(ui, p, &format!("mean {:.3}", mean), Tone::Info);
                    badge(ui, p, &format!("min {:.3}", min), Tone::Info);
                    badge(ui, p, &format!("max {:.3}", max), Tone::Info);
                    badge(ui, p, &format!("sum {:.3}", sum), Tone::Info);
                });
            }
        }
        let per_page = self.data_rows_per_page.max(1);
        let pages = filtered_count.div_ceil(per_page).max(1);
        if self.data_page >= pages {
            self.data_page = pages - 1;
        }
        let start = (self.data_page * per_page).min(filtered_count);
        let end = (start + per_page).min(filtered_count);
        ui.add_space(6.0);
        let mut prev = false;
        let mut next = false;
        let mut new_per_page = self.data_rows_per_page;
        ui.horizontal_wrapped(|ui| {
            if outlined_button(ui, p, tr("Previous")).clicked() {
                prev = true;
            }
            if outlined_button(ui, p, tr("Next")).clicked() {
                next = true;
            }
            let range_text = if filtered_count == 0 {
                format!("No rows of {n}")
            } else if filtered_count == n {
                format!(
                    "Rows {}–{} of {n} · page {} of {pages}",
                    start + 1,
                    end,
                    self.data_page + 1
                )
            } else {
                format!(
                    "Rows {}–{} of {filtered_count} filtered ({n} total) · page {} of {pages}",
                    start + 1,
                    end,
                    self.data_page + 1
                )
            };
            ui.label(
                RichText::new(range_text)
                    .size(12.5)
                    .color(p.on_surface_variant),
            );
            egui::ComboBox::from_id_salt("rows_per_page")
                .selected_text(new_per_page.to_string())
                .width(72.0)
                .show_ui(ui, |ui| {
                    for option in [25usize, 50, 100] {
                        ui.selectable_value(&mut new_per_page, option, option.to_string());
                    }
                });
            ui.label(
                RichText::new("rows per page")
                    .size(12.5)
                    .color(p.on_surface_variant),
            );
        });
        if prev && self.data_page > 0 {
            self.data_page -= 1;
        }
        if next && self.data_page + 1 < pages {
            self.data_page += 1;
        }
        if new_per_page != self.data_rows_per_page {
            self.data_rows_per_page = new_per_page;
            self.data_page = 0;
        }
        ui.add_space(8.0);
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let max_height = (ui.available_height() - 20.0).max(220.0);
            if filtered_count == 0 {
                ui.label(
                    RichText::new("No rows match the current filter.")
                        .size(13.0)
                        .color(p.on_surface_variant),
                );
                return;
            }
            ScrollArea::both()
                .id_salt("data_scroll")
                .max_height(max_height)
                .show(ui, |ui| {
                    egui::Grid::new("data_grid")
                        .striped(true)
                        .spacing([18.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("#")
                                    .size(11.0)
                                    .strong()
                                    .color(p.on_surface_variant),
                            );
                            for &column in &visible_columns {
                                ui.label(
                                    RichText::new(&columns[column])
                                        .size(11.5)
                                        .strong()
                                        .color(p.on_surface_variant),
                                );
                            }
                            ui.end_row();
                            for &row_index in &rows_filtered[start..end] {
                                ui.label(
                                    RichText::new((row_index + 1).to_string())
                                        .monospace()
                                        .size(12.0)
                                        .color(p.on_surface_variant),
                                );
                                for &column in &visible_columns {
                                    ui.label(
                                        RichText::new(format_cell(dataset.rows[row_index][column]))
                                            .monospace()
                                            .size(12.5)
                                            .color(p.on_surface),
                                    );
                                }
                                ui.end_row();
                            }
                        });
                });
        });
        if use_group {
            self.use_group_source();
        }
        if generate_groups {
            self.generate_data_groups();
        }
        if clear_groups {
            self.clear_data_groups();
        }
        if import_clicked {
            self.import_data_dialog();
        }
        if export_clicked {
            self.export_data_csv();
        }
    }

    fn report_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(project) = self.project.as_ref() else {
            empty_state(
                ui,
                p,
                Icon::Report,
                "No project loaded",
                "Open a project to export a report from its saved analyses.",
            );
            return;
        };
        let title = format!("{} - Sembery report", project.name);
        let dir = self.project_dir.clone();
        let sections = dir
            .as_ref()
            .map(|dir| collect_report_sections(dir, &title))
            .unwrap_or_default();
        let result_files: Vec<String> = self.results.keys().cloned().collect();
        let mut export: Option<&str> = None;
        let mut open_folder = false;
        ScrollArea::vertical().id_salt("report_scroll").show(ui, |ui| {
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(tr("Report export"))
                        .size(17.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(
                        "The report collects the core PLS tables and every saved analysis file in the project folder. Exports are written next to the project as report.*",
                    )
                    .size(13.0)
                    .color(p.on_surface_variant),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if primary_button_icon(ui, p, Icon::Download, tr("HTML report")).clicked() {
                        export = Some("html");
                    }
                    if tonal_button(ui, p, tr("Markdown")).clicked() {
                        export = Some("md");
                    }
                    if tonal_button(ui, p, tr("CSV tables")).clicked() {
                        export = Some("csv");
                    }
                    if outlined_button(ui, p, tr("Excel workbook")).clicked() {
                        export = Some("xlsx");
                    }
                    if outlined_button(ui, p, tr("Word document")).clicked() {
                        export = Some("docx");
                    }
                    if outlined_button(ui, p, tr("Export all formats")).clicked() {
                        export = Some("all");
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    badge(ui, p, &format!("{} report sections", sections.len()), Tone::Info);
                    badge(
                        ui,
                        p,
                        &format!("{} saved result files", result_files.len()),
                        Tone::Info,
                    );
                    if outlined_button(ui, p, "Open project folder").clicked() {
                        open_folder = true;
                    }
                });
                if let Some((tone, message)) = &self.report_message {
                    ui.add_space(8.0);
                    match tone {
                        Tone::Error => banner(ui, p, Tone::Error, message),
                        Tone::Success => banner(ui, p, Tone::Success, message),
                        Tone::Info => banner(ui, p, Tone::Info, message),
                    }
                }
            });
            ui.add_space(14.0);
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(tr("Included results"))
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                );
                if result_files.is_empty() {
                    ui.label(
                        RichText::new("No saved analyses yet. Run PLS or any analysis first.")
                            .size(13.0)
                            .color(p.on_surface_variant),
                    );
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for file in &result_files {
                            badge(ui, p, &humanize(file), Tone::Info);
                        }
                    });
                }
            });
            if !sections.is_empty() {
                ui.add_space(14.0);
                widgets::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("Preview · {}", sections[0].title))
                            .size(15.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    if let Some(note) = &sections[0].note {
                        ui.label(RichText::new(note).size(12.5).color(p.on_surface_variant));
                    }
                    render_table(ui, p, "report_preview", &sections[0].headers, &sections[0].rows, 12);
                });
            }
        });
        if let (Some(format), Some(dir)) = (export, dir) {
            match export_report(&dir, &title, format, None) {
                Ok(paths) => {
                    let names: Vec<String> = paths
                        .iter()
                        .filter_map(|path| {
                            path.file_name()
                                .map(|name| name.to_string_lossy().to_string())
                        })
                        .collect();
                    self.report_message =
                        Some((Tone::Success, format!("Exported {}", names.join(", "))));
                    self.status = Some((
                        Tone::Success,
                        format!("Report exported: {}", names.join(", ")),
                    ));
                }
                Err(error) => {
                    self.report_message = Some((Tone::Error, format!("Export failed: {error}")));
                    self.status = Some((Tone::Error, format!("Export failed: {error}")));
                }
            }
        }
        if open_folder {
            if let Some(dir) = &self.project_dir {
                #[cfg(target_os = "windows")]
                {
                    let _ = std::process::Command::new("explorer").arg(dir).spawn();
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        struct Keys {
            open: bool,
            save: bool,
            save_as: bool,
            run: bool,
            help: bool,
            escape: bool,
            undo: bool,
            redo: bool,
            copy: bool,
            paste: bool,
            delete: bool,
            rename: bool,
            select_all: bool,
            zoom_in: bool,
            zoom_out: bool,
            zoom_reset: bool,
            fit: bool,
            view: Option<usize>,
            preferences: bool,
            arrow_left: bool,
            arrow_right: bool,
            arrow_up: bool,
            arrow_down: bool,
        }
        let keys = ctx.input(|input| {
            let modifiers = input.modifiers;
            let ctrl = modifiers.ctrl || modifiers.command;
            let shift = modifiers.shift;
            let pressed = |key: egui::Key| input.key_pressed(key);
            let view = if ctrl {
                [
                    egui::Key::Num1,
                    egui::Key::Num2,
                    egui::Key::Num3,
                    egui::Key::Num4,
                    egui::Key::Num5,
                    egui::Key::Num6,
                ]
                .iter()
                .position(|key| pressed(*key))
            } else {
                None
            };
            Keys {
                open: ctrl && pressed(egui::Key::O),
                save: ctrl && !shift && pressed(egui::Key::S),
                save_as: ctrl && shift && pressed(egui::Key::S),
                run: ctrl && pressed(egui::Key::Enter),
                help: pressed(egui::Key::F1),
                escape: pressed(egui::Key::Escape),
                undo: ctrl && !shift && pressed(egui::Key::Z),
                redo: (ctrl && shift && pressed(egui::Key::Z)) || (ctrl && pressed(egui::Key::Y)),
                copy: ctrl && pressed(egui::Key::C),
                paste: ctrl && pressed(egui::Key::V),
                delete: pressed(egui::Key::Delete) || pressed(egui::Key::Backspace),
                rename: pressed(egui::Key::F2),
                select_all: ctrl && pressed(egui::Key::A),
                zoom_in: !ctrl && (pressed(egui::Key::Plus) || pressed(egui::Key::Equals)),
                zoom_out: !ctrl && pressed(egui::Key::Minus),
                zoom_reset: !ctrl && pressed(egui::Key::Num0),
                fit: !ctrl && pressed(egui::Key::F),
                view,
                preferences: ctrl && pressed(egui::Key::Comma),
                arrow_left: !ctrl && pressed(egui::Key::ArrowLeft),
                arrow_right: !ctrl && pressed(egui::Key::ArrowRight),
                arrow_up: !ctrl && pressed(egui::Key::ArrowUp),
                arrow_down: !ctrl && pressed(egui::Key::ArrowDown),
            }
        });
        if keys.help {
            self.shortcuts_open = !self.shortcuts_open;
            return;
        }
        if keys.escape {
            if self.save_conflict.is_some() {
                self.save_conflict = None;
                self.status = Some((
                    Tone::Info,
                    "Save cancelled. The file on disk was not changed.".into(),
                ));
            } else if self.graph_dialog_open {
                self.graph_dialog_open = false;
            } else if self.prefs_open {
                self.prefs_open = false;
            } else if self.shortcuts_open {
                self.shortcuts_open = false;
            } else {
                if self.rename_focus {
                    self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                }
                self.rename_focus = false;
                self.add_path_mode = false;
                self.connect_from = None;
            }
            return;
        }
        if keys.preferences {
            self.prefs_open = true;
            return;
        }
        if self.shortcuts_open
            || self.prefs_open
            || self.graph_dialog_open
            || self.save_conflict.is_some()
        {
            return;
        }
        if keys.open {
            self.open_dialog();
        }
        if keys.save_as {
            self.save_project(true);
        } else if keys.save {
            self.save_project(false);
        }
        if keys.run {
            self.run_pls();
        }
        if let Some(index) = keys.view {
            self.view = [
                View::Overview,
                View::Data,
                View::Model,
                View::Results,
                View::Analysis,
                View::Report,
            ][index.min(5)];
        }
        if typing {
            return;
        }
        if keys.undo {
            self.undo();
        }
        if keys.redo {
            self.redo();
        }
        if keys.copy {
            self.copy_selected();
        }
        if keys.paste {
            self.paste_clipboard(None);
        }
        if self.view == View::Model {
            if keys.delete {
                self.delete_selection();
            }
            if keys.rename {
                if let Some(name) = self.selected_construct.clone() {
                    self.selected_set = vec![name.clone()];
                    self.rename_buffer = name;
                    self.rename_focus = true;
                }
            }
            if keys.select_all {
                if let Some(project) = &self.project {
                    self.selected_set = project
                        .model
                        .constructs
                        .iter()
                        .map(|construct| construct.name.clone())
                        .collect();
                    self.selected_construct = self.selected_set.first().cloned();
                    self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    self.selected_path = None;
                }
            }
            if keys.zoom_in {
                self.canvas_view.zoom_by(1.15);
            }
            if keys.zoom_out {
                self.canvas_view.zoom_by(1.0 / 1.15);
            }
            if keys.zoom_reset {
                self.canvas_view.fit();
            }
            if keys.fit {
                self.canvas_view.fit();
            }
            if keys.arrow_left || keys.arrow_right || keys.arrow_up || keys.arrow_down {
                let dx = if keys.arrow_right {
                    10.0
                } else if keys.arrow_left {
                    -10.0
                } else {
                    0.0
                };
                let dy = if keys.arrow_down {
                    10.0
                } else if keys.arrow_up {
                    -10.0
                } else {
                    0.0
                };
                let names: Vec<String> = if !self.selected_set.is_empty() {
                    self.selected_set.clone()
                } else {
                    self.selected_construct.clone().into_iter().collect()
                };
                if !names.is_empty() {
                    self.push_undo();
                    if let Some(project) = self.project.as_mut() {
                        for name in &names {
                            if let Some(position) = project.layout.get(name).copied() {
                                project.layout.insert(
                                    name.clone(),
                                    [
                                        (position[0] + dx).clamp(85.0, LOGICAL_WIDTH - 85.0),
                                        (position[1] + dy).clamp(55.0, LOGICAL_HEIGHT - 55.0),
                                    ],
                                );
                            } else if let Some(default_position) = canvas::default_layout(
                                &project.model.constructs,
                                &project.model.paths,
                            )
                            .get(name)
                            .copied()
                            {
                                project.layout.insert(
                                    name.clone(),
                                    [
                                        (default_position[0] + dx)
                                            .clamp(85.0, LOGICAL_WIDTH - 85.0),
                                        (default_position[1] + dy)
                                            .clamp(55.0, LOGICAL_HEIGHT - 55.0),
                                    ],
                                );
                            }
                        }
                    }
                    self.mark_dirty();
                }
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui, p: &Palette) {
        ui.horizontal(|ui| {
            let ready_text = if let (Some(project), Some(dataset)) = (&self.project, &self.dataset)
            {
                format!(
                    "{} · {} observations · {} constructs · {} paths",
                    project.name,
                    dataset.n_obs(),
                    project.model.constructs.len(),
                    project.model.paths.len()
                )
            } else {
                "Ready · Open a project or drop a file".to_string()
            };
            ui.label(
                RichText::new(ready_text)
                    .size(11.5)
                    .color(p.on_surface_variant),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.view == View::Model {
                    ui.label(
                        RichText::new(format!("Zoom {:.0}%", self.canvas_view.zoom * 100.0))
                            .size(11.5)
                            .color(p.on_surface_variant),
                    );
                }
                ui.label(
                    RichText::new("F1 shortcuts")
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
                let selection = if let Some(index) = self.selected_path {
                    self.project.as_ref().and_then(|project| {
                        project
                            .model
                            .paths
                            .get(index)
                            .map(|path| format!("Path {} → {} selected", path.from, path.to))
                    })
                } else if self.selected_set.len() > 1 {
                    Some(format!("{} constructs selected", self.selected_set.len()))
                } else {
                    self.selected_construct
                        .as_ref()
                        .map(|name| format!("{name} selected"))
                };
                if let Some(selection) = selection {
                    ui.label(
                        RichText::new(selection)
                            .size(11.5)
                            .color(p.on_surface_variant),
                    );
                }
                if self.project.is_some() {
                    if self.dirty {
                        let text = if self.autosave_enabled && self.project_file.is_some() {
                            "Unsaved changes · autosaving"
                        } else {
                            "Unsaved changes"
                        };
                        ui.label(RichText::new(text).size(11.5).color(p.chart_amber));
                    } else {
                        let text = if self.last_autosave.is_some() {
                            "All changes saved"
                        } else {
                            "Saved"
                        };
                        ui.label(RichText::new(text).size(11.5).color(p.success));
                    }
                }
            });
        });
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };
        if !self.screenshot_requested && self.frame_count >= 14 {
            self.screenshot_requested = true;
            self.screenshot_request_frame = self.frame_count;
            let done = Arc::clone(&self.screenshot_done);
            ctx.request_screenshot(move |image: Arc<egui::ColorImage>| {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let [width, height] = image.resolution();
                let result = image::save_buffer(
                    &path,
                    image.as_raw(),
                    width as u32,
                    height as u32,
                    image::ExtendedColorType::Rgba8,
                );
                if let Err(error) = result {
                    eprintln!("screenshot failed: {error}");
                }
                done.store(true, Ordering::SeqCst);
            });
            ctx.request_repaint();
        }
        if self.screenshot_requested
            && self.screenshot_done.load(Ordering::SeqCst)
            && self.frame_count >= self.screenshot_request_frame + 4
            && self.exit_after_screenshot
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if !self.screenshot_requested && self.screenshot_path.is_some() {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(180));
        }
    }
}

fn model_summary_card(
    ui: &mut Ui,
    p: &Palette,
    constructs: &[String],
    paths: &[(String, String, Option<f64>)],
) {
    widgets::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr("Model structure"))
                .size(15.0)
                .strong()
                .color(p.on_surface),
        );
        ui.label(
            RichText::new("Constructs on the canvas and their structural relationships.")
                .size(12.5)
                .color(p.on_surface_variant),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for construct in constructs {
                badge(ui, p, construct, Tone::Info);
            }
        });
        ui.add_space(8.0);
        if paths.is_empty() {
            ui.label(
                RichText::new("No structural paths yet. Open Model to connect constructs.")
                    .size(13.0)
                    .color(p.on_surface_variant),
            );
            return;
        }
        egui::Grid::new("overview_paths")
            .striped(true)
            .spacing([14.0, 6.0])
            .show(ui, |ui| {
                ui.label(
                    RichText::new("FROM")
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new("TO")
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new("PATH")
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.end_row();
                for (from, to, coefficient) in paths {
                    ui.label(RichText::new(from).size(13.0).color(p.on_surface));
                    ui.label(RichText::new(to).size(13.0).color(p.on_surface));
                    match coefficient {
                        Some(value) => ui.label(
                            RichText::new(format!("{value:.3}"))
                                .monospace()
                                .size(13.0)
                                .color(p.primary),
                        ),
                        None => ui.label(RichText::new("—").size(13.0).color(p.on_surface_variant)),
                    };
                    ui.end_row();
                }
            });
    });
}

fn quick_actions_card(
    ui: &mut Ui,
    p: &Palette,
    saved_files: &[(String, String)],
    run_clicked: &mut bool,
    launcher_clicked: &mut bool,
    open_result: &mut Option<String>,
) {
    widgets::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr("Saved analyses"))
                .size(15.0)
                .strong()
                .color(p.on_surface),
        );
        ui.label(
            RichText::new("Jump back into any result that was saved for this project.")
                .size(12.5)
                .color(p.on_surface_variant),
        );
        ui.add_space(4.0);
        if saved_files.is_empty() {
            ui.label(
                RichText::new("Nothing saved yet. Run PLS or open the analysis launcher.")
                    .size(13.0)
                    .color(p.on_surface_variant),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if tonal_button_icon(ui, p, Icon::Play, "Run PLS").clicked() {
                    *run_clicked = true;
                }
                if outlined_button(ui, p, "Open launcher").clicked() {
                    *launcher_clicked = true;
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                for (file, label) in saved_files.iter().take(12) {
                    if widgets::chip(ui, p, label, false).clicked() {
                        *open_result = Some(file.clone());
                    }
                }
            });
            if saved_files.len() > 12 {
                ui.label(
                    RichText::new(format!("… and {} more", saved_files.len() - 12))
                        .size(12.0)
                        .color(p.on_surface_variant),
                );
            }
        }
    });
}

pub(crate) fn trim_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        let text = format!("{value:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub(crate) fn format_cell(value: f64) -> String {
    if !value.is_finite() {
        return "n/a".into();
    }
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        let text = format!("{value:.3}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl eframe::App for SemberyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame_count += 1;
        let ctx = ui.ctx().clone();
        let root_rect = ui.max_rect();
        if self.applied_prefs.as_ref() != Some(&self.prefs) {
            self.apply_preferences_to(&ctx);
        }
        let now = ctx.input(|input| input.time);
        if self.last_view_for_fade != Some(self.view) {
            self.last_view_for_fade = Some(self.view);
            self.view_changed_at = now;
        }
        // Drag and drop import: project.json opens directly, data files are
        // imported into a fresh project.
        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect()
        });
        for path in dropped {
            self.handle_dropped_file(path);
        }
        let files_hovered = ctx.input(|input| !input.raw.hovered_files.is_empty());
        self.handle_shortcuts(&ctx);
        self.tick_status(&ctx);
        self.tick_auto_recalculate();
        self.tick_autosave();
        self.tick_capture();
        let p = self.prefs.theme.palette(self.prefs.high_contrast);

        // Root background; matte theme sets add a procedural grain here.
        let root_painter = ui.painter().clone();
        root_painter.rect_filled(root_rect, CornerRadius::same(0), p.bg);
        if p.texture {
            widgets::paint_matte_texture(&root_painter, root_rect, &p, 1.0);
        }
        let nav_fill = if p.texture {
            egui::Color32::TRANSPARENT
        } else {
            p.surface
        };
        let main_fill = if p.texture {
            egui::Color32::TRANSPARENT
        } else {
            p.bg
        };

        egui::Panel::left("nav_rail")
            .exact_size(236.0)
            .resizable(false)
            .frame(Frame::NONE.fill(nav_fill).inner_margin(Margin {
                left: 14,
                right: 14,
                top: 18,
                bottom: 14,
            }))
            .show(ui, |ui| self.nav_rail(ui, &p));

        egui::Panel::top("top_bar")
            .frame(Frame::NONE.fill(main_fill).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 18,
                bottom: 8,
            }))
            .show(ui, |ui| self.top_bar(ui, &p));

        egui::Panel::bottom("status_bar")
            .exact_size(30.0)
            .frame(Frame::NONE.fill(nav_fill).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 4,
                bottom: 4,
            }))
            .show(ui, |ui| self.status_bar(ui, &p));

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(main_fill).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 8,
                bottom: 16,
            }))
            .show(ui, |ui| {
                if let Some((tone, message)) = self.status.clone() {
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width() - 40.0, 20.0),
                            Layout::left_to_right(Align::Center),
                            |ui| match tone {
                                Tone::Error => banner(ui, &p, Tone::Error, &message),
                                Tone::Success => banner(ui, &p, Tone::Success, &message),
                                Tone::Info => banner(ui, &p, Tone::Info, &message),
                            },
                        );
                        if icon_button(ui, &p, Icon::Close, "Dismiss message").clicked() {
                            self.status = None;
                        }
                    });
                    ui.add_space(8.0);
                }
                let progress = if self.prefs.animations && self.screenshot_path.is_none() {
                    ((now - self.view_changed_at) / 0.16).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let eased = 1.0 - (1.0 - progress).powi(3);
                ui.scope(|ui| {
                    ui.set_opacity(eased as f32);
                    match self.view {
                        View::Overview => self.overview_view(ui, &p),
                        View::Data => self.data_view(ui, &p),
                        View::Model => self.model_view(ui, &p),
                        View::Results => self.results_view(ui, &p),
                        View::Analysis => self.analysis_view(ui, &p),
                        View::Report => self.report_view(ui, &p),
                    }
                });
                if progress < 1.0 {
                    ctx.request_repaint();
                }
            });

        self.shortcuts_window(&ctx, &p);
        self.preferences_window(&ctx, &p);
        self.graph_dialog_window(&ctx, &p);
        self.save_conflict_window(&ctx, &p);

        if files_hovered {
            let painter =
                ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("drop_overlay")));
            painter.rect_filled(
                root_rect,
                CornerRadius::same(0),
                egui::Color32::from_rgba_unmultiplied(p.bg.r(), p.bg.g(), p.bg.b(), 215),
            );
            let card = Rect::from_center_size(root_rect.center(), Vec2::new(540.0, 150.0));
            painter.rect_filled(card, CornerRadius::same(20), p.primary_container);
            painter.rect_stroke(
                card,
                CornerRadius::same(20),
                egui::Stroke::new(2.0, p.primary),
                egui::StrokeKind::Inside,
            );
            painter.text(
                card.center() - Vec2::new(0.0, 16.0),
                Align2::CENTER_CENTER,
                "Drop to open",
                egui::FontId::proportional(22.0),
                p.on_primary_container,
            );
            painter.text(
                card.center() + Vec2::new(0.0, 20.0),
                Align2::CENTER_CENTER,
                "project.json, CSV, TXT, Excel or SPSS data file",
                egui::FontId::proportional(13.5),
                p.on_primary_container,
            );
        }

        self.screenshot_tick(&ctx);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 920.0])
            .with_min_inner_size([1040.0, 680.0])
            .with_title("Sembery · PLS-SEM"),
        ..Default::default()
    };
    eframe::run_native(
        "Sembery",
        options,
        Box::new(|cc| Ok(Box::new(SemberyApp::new(cc)))),
    )
}

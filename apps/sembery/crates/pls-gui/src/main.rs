#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analysis;
mod canvas;
mod diagnostics;
mod i18n;
mod icon;
mod motion;
mod prefs;
mod recovery;
mod sounds;
mod theme;
mod update;
mod validation;
mod views;
mod widgets;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use i18n::{Lang, tr};

use analysis::{
    AnalysisForm, AnalysisKind, collect_report_sections, export_report, humanize, load_pls_result,
    load_pls_result_with_cancel, load_results, load_results_with_cancel, run_analysis,
    run_analysis_with_cancel, save_outputs,
};
use canvas::{CanvasAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use eframe::egui::{
    self, Align, Align2, CornerRadius, CursorIcon, FontId, Frame, Id, LayerId, Layout, Margin,
    Order, Pos2, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};
use motion::AnimationLevel;
use pls_core::Dataset;
use pls_core::algorithm::{PairwiseScoreHandling, PlsResult, WeightingScheme, estimate};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec};
use pls_core::resample::PredictionType;
use pls_io::Project;
use pls_io::formats::{
    DataPreview, ImportOptions, IndicatorSettings, MissingStrategy, ScaleType, TextEncoding,
    detect_delimiter, preview_data_with_options, read_data_with_options, read_delimited_text,
};
use prefs::{Preferences, SHORTCUT_ACTIONS, cycle_dialog_focus, shortcut_matches};
use serde_json::Value;
use sounds::SoundEvent;
use theme::{Palette, ThemeSet};
use update::UpdateState;
use widgets::{
    Icon, Tone, badge, banner, empty_state, field_label, icon_button, icon_button_enabled, mix,
    nav_item, outlined_button, paint_icon, primary_button_icon, soft_card, stat_tile, tonal_button,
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

/// Explicit dialog focus orders (Tab / Shift+Tab / Enter), mirroring the
/// calculation-dialog pattern via `cycle_dialog_focus`.
/// Workspace: Close, Choose workspace folder..., New project, Import data,
/// Documentation, FAQ.
const WORKSPACE_FOCUS_ITEMS: usize = 6;
/// Latent variable: Close, Reflective (Mode A), Formative (Mode B), Folded,
/// Cancel, Apply.
const LATENT_FOCUS_ITEMS: usize = 6;
/// Data setup: Close, delimiter Auto/Semicolon/Comma/Tab, Apply to all,
/// Cancel, Apply/Import.
const DATA_SETUP_FOCUS_ITEMS: usize = 8;
/// Settings: Close settings, 8 category entries, Reset all settings, Done.
const SETTINGS_FOCUS_ITEMS: usize = 11;
/// Shortcuts: Close header, 32 shortcut inputs, Close footer.
const SHORTCUTS_FOCUS_ITEMS: usize = 34;

fn modal_focus_nav(ctx: &egui::Context, current: usize, count: usize) -> (usize, bool) {
    let text_focused = ctx.text_edit_focused();
    let (forward, backward, enter) = ctx.input(|input| {
        (
            !text_focused && input.key_pressed(egui::Key::Tab) && !input.modifiers.shift,
            !text_focused && input.key_pressed(egui::Key::Tab) && input.modifiers.shift,
            !text_focused && input.key_pressed(egui::Key::Enter),
        )
    });
    let updated = if forward || backward {
        cycle_dialog_focus(current.min(count.saturating_sub(1)), forward, count)
    } else {
        current.min(count.saturating_sub(1))
    };
    (updated, enter)
}

fn draw_focus_ring(ui: &Ui, p: &Palette, response: &egui::Response, focused: bool) {
    if focused {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            CornerRadius::same(8),
            Stroke::new(1.5, p.primary),
            egui::StrokeKind::Outside,
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsCategory {
    Appearance,
    Motion,
    Sound,
    Language,
    Editor,
    Workspace,
    Keyboard,
    About,
}

impl SettingsCategory {
    const ALL: [SettingsCategory; 8] = [
        SettingsCategory::Appearance,
        SettingsCategory::Motion,
        SettingsCategory::Sound,
        SettingsCategory::Language,
        SettingsCategory::Editor,
        SettingsCategory::Workspace,
        SettingsCategory::Keyboard,
        SettingsCategory::About,
    ];

    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "appearance" | "theme" | "themes" => Some(SettingsCategory::Appearance),
            "motion" | "animations" | "animation" => Some(SettingsCategory::Motion),
            "sound" | "sounds" | "audio" => Some(SettingsCategory::Sound),
            "language" | "lang" => Some(SettingsCategory::Language),
            "editor" | "data" | "editor-data" => Some(SettingsCategory::Editor),
            "workspace" | "window" | "general" => Some(SettingsCategory::Workspace),
            "keyboard" | "shortcuts" => Some(SettingsCategory::Keyboard),
            "about" | "updates" | "about-updates" => Some(SettingsCategory::About),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        tr(match self {
            SettingsCategory::Appearance => "Appearance",
            SettingsCategory::Motion => "Motion",
            SettingsCategory::Sound => "Sound",
            SettingsCategory::Language => "Language",
            SettingsCategory::Editor => "Editor & data",
            SettingsCategory::Workspace => "Workspace",
            SettingsCategory::Keyboard => "Shortcuts",
            SettingsCategory::About => "About",
        })
    }

    fn heading(self) -> &'static str {
        match self {
            SettingsCategory::About => tr("About & updates"),
            _ => self.label(),
        }
    }

    fn icon(self) -> Icon {
        match self {
            SettingsCategory::Appearance => Icon::Palette,
            SettingsCategory::Motion => Icon::Sparkle,
            SettingsCategory::Sound => Icon::Speaker,
            SettingsCategory::Language => Icon::Globe,
            SettingsCategory::Editor => Icon::Sliders,
            SettingsCategory::Workspace => Icon::Monitor,
            SettingsCategory::Keyboard => Icon::Keyboard,
            SettingsCategory::About => Icon::Info,
        }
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

fn format_saved_time(unix_secs: u64) -> String {
    diagnostics::format_utc(unix_secs)
}

/// Old enough that no live save (including flush/rename and Windows scanner
/// retry backoff) can still be using its staging file.
const STAGING_SWEEP_AGE: std::time::Duration = std::time::Duration::from_secs(60 * 60);

fn sweep_staging_dir(dir: &Path) {
    if let Ok(removed) = pls_io::sweep_temp_files(dir, STAGING_SWEEP_AGE) {
        if removed > 0 {
            diagnostics::log(
                "file",
                &format!(
                    "removed {removed} stale staging file(s) from {}",
                    dir.display()
                ),
            );
        }
    }
}

#[derive(Clone)]
struct Snapshot {
    project: Project,
    selected_construct: Option<String>,
    selected_set: Vec<String>,
    selected_path: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ThemeTransitionStage {
    /// The outgoing theme is still live; a paint callback reads the old UI
    /// framebuffer at the end of the frame (no new theme is shown).
    CapturingOld,
    /// The target theme renders live so the incoming UI can be read back, but
    /// the frame is covered by the old-UI texture and a pre-cover readback
    /// callback captures the new UI. This makes it impossible for the new
    /// theme to reach the screen before the flip overlay starts.
    CapturingNew,
    Playing,
}

/// Adds a pre-cover framebuffer readback callback shape to `painter`. It runs
/// in paint order where it is added, allowing capture of the UI drawn so far
/// before any later cover shapes are painted.
fn push_screen_capture_callback(
    painter: &egui::Painter,
    rect: Rect,
    slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
) {
    let callback: Arc<dyn std::any::Any + Send + Sync> =
        Arc::new(eframe::egui_glow::CallbackFn::new(move |info, painter| {
            let image = painter.read_screen_rgba(info.screen_size_px);
            if let Ok(mut guard) = slot.lock() {
                *guard = Some(Arc::new(image));
            }
        }));
    painter.add(egui::Shape::Callback(egui::PaintCallback {
        rect,
        callback,
    }));
}

/// Theme-change transition state. The outgoing and incoming UI are captured
/// as full-window textures (two frames of the real live interface), then the
/// overlay slices those textures into flipping triangles (or crossfades them at
/// lower motion levels). Input stays live throughout.
struct ThemeTransition {
    from: ThemeSet,
    to: ThemeSet,
    plan: motion::ThemeTransitionPlan,
    stage: ThemeTransitionStage,
    settle_frames: u8,
    /// One covered frame lets egui adopt the incoming theme's style/visuals
    /// before the incoming UI texture is captured (otherwise native widgets
    /// such as striped grids could keep one frame of old-theme colors).
    new_settle_frames: u8,
    deadline: f64,
    started: f64,
    old_slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    new_slot: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
    old_texture: Option<egui::TextureHandle>,
    new_texture: Option<egui::TextureHandle>,
    preview_progress: Option<f32>,
}

impl ThemeTransition {
    fn new_capture(from: ThemeSet, to: ThemeSet, plan: motion::ThemeTransitionPlan) -> Self {
        Self {
            from,
            to,
            plan,
            stage: ThemeTransitionStage::CapturingOld,
            settle_frames: 0,
            new_settle_frames: 0,
            deadline: 0.0,
            started: 0.0,
            old_slot: Arc::new(Mutex::new(None)),
            new_slot: Arc::new(Mutex::new(None)),
            old_texture: None,
            new_texture: None,
            preview_progress: None,
        }
    }

    fn new_preview(from: ThemeSet, to: ThemeSet, progress: f32) -> Self {
        let mut transition = Self::new_capture(
            from,
            to,
            motion::ThemeTransitionPlan {
                kind: motion::ThemeTransitionKind::TriangleFlip {
                    cell_px: motion::FINE_FLIP_CELL_PX,
                },
                duration: 0.85,
            },
        );
        transition.settle_frames = 3;
        transition.preview_progress = Some(progress.clamp(0.0, 1.0));
        transition
    }

    fn progress(&self, now: f64) -> f32 {
        if let Some(preview) = self.preview_progress {
            preview
        } else {
            self.plan.progress(self.started, now)
        }
    }
}

#[derive(Clone, Debug)]
enum PendingCloseAction {
    Quit,
    CloseProject,
    OpenProject(PathBuf),
    ImportData(PathBuf),
}

#[derive(Clone, Debug)]
struct WorkspaceProject {
    path: PathBuf,
    name: String,
    modified: Option<std::time::SystemTime>,
    data: String,
    cases: Option<usize>,
    models: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct NameDialogDraft {
    pub(crate) name: String,
    pub(crate) error: Option<String>,
}

#[derive(Clone)]
pub(crate) struct ModelDialogDraft {
    pub(crate) name: String,
    pub(crate) model_type: String,
    pub(crate) error: Option<String>,
}

fn scan_workspace_projects(dir: &Path) -> Vec<WorkspaceProject> {
    scan_workspace_projects_with_cancel(dir, None).unwrap_or_default()
}

/// Cooperative-cancellable workspace preview scan: reads each candidate
/// project JSON through `pls_io::read_json_with_cancel` and loads its data via
/// `Project::load_with_cancel`, checking cancellation per directory entry.
/// Cancellation aborts with `Err(PlsError::Cancelled)`; non-project/invalid
/// files are skipped like the legacy wrapper. The workspace browser still
/// calls the synchronous legacy wrapper on the UI thread.
fn scan_workspace_projects_with_cancel(
    dir: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Vec<WorkspaceProject>> {
    let cancelled =
        |cancel: Option<&AtomicBool>| cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
    if cancelled(cancel) {
        return Err(pls_core::PlsError::Cancelled);
    }
    let mut projects = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    while let Some((current, depth)) = stack.pop() {
        if cancelled(cancel) {
            return Err(pls_core::PlsError::Cancelled);
        }
        if depth > 3 {
            continue;
        }
        let Ok(read_dir) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in read_dir.flatten() {
            if cancelled(cancel) {
                return Err(pls_core::PlsError::Cancelled);
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || name == "target" || name == "node_modules" {
                continue;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                stack.push((path, depth + 1));
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if extension != "json" {
                continue;
            }
            let is_project_file = name == "project.json";
            if !is_project_file && depth > 0 {
                continue;
            }
            let project = match pls_io::read_json_with_cancel::<Project>(&path, cancel) {
                Ok(project) => project,
                Err(pls_core::PlsError::Cancelled) => return Err(pls_core::PlsError::Cancelled),
                Err(_) => continue,
            };
            let modified = entry.metadata().ok().and_then(|meta| meta.modified().ok());
            let models = project.model_names();
            let data = project.data.clone();
            let cases = if data.trim().is_empty() {
                None
            } else {
                match Project::load_with_cancel(&path, cancel) {
                    Ok((_, dataset)) => Some(dataset.n_obs()),
                    Err(pls_core::PlsError::Cancelled) => {
                        return Err(pls_core::PlsError::Cancelled);
                    }
                    Err(_) => None,
                }
            };
            projects.push(WorkspaceProject {
                path,
                name: project.name,
                modified,
                data,
                cases,
                models,
            });
        }
    }
    projects.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(projects)
}

struct WorkspaceScanTask {
    folder: String,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<pls_core::Result<Vec<WorkspaceProject>>>,
}

fn spawn_workspace_scan(
    path: PathBuf,
    folder: String,
    cancel: Arc<AtomicBool>,
) -> WorkspaceScanTask {
    let worker_cancel = Arc::clone(&cancel);
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = scan_workspace_projects_with_cancel(&path, Some(&worker_cancel));
        let _ = sender.send(result);
    });
    WorkspaceScanTask {
        folder,
        cancel,
        receiver,
    }
}

#[derive(Clone)]
struct SetupIndicatorRow {
    /// Original column name in the data file.
    original: String,
    /// Current display name before this setup edit (revisit) or original.
    current_name: String,
    include: bool,
    name_draft: String,
    missing: usize,
    observed_min: Option<f64>,
    observed_max: Option<f64>,
    scale_type: ScaleType,
    scale_min: String,
    scale_max: String,
}

#[derive(Clone)]
struct DataSetupState {
    path: PathBuf,
    for_current: bool,
    delimiter_choice: String,
    escape_choice: String,
    encoding_choice: String,
    missing_strategy: MissingStrategy,
    missing_marker: String,
    decimal_choice: String,
    columns: Vec<SetupIndicatorRow>,
    cases: usize,
    missing_total: usize,
    bulk_scale_type: ScaleType,
    bulk_min: String,
    bulk_max: String,
    error: Option<String>,
    refresh: bool,
}

fn trim_bound(value: f64) -> String {
    if value.fract().abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.6}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn parse_bound(text: &str) -> std::result::Result<Option<f64>, ()> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(Some)
        .ok_or(())
}

impl DataSetupState {
    fn import_options(&self) -> ImportOptions {
        ImportOptions {
            delimiter: match self.delimiter_choice.as_str() {
                ";" => Some(b';'),
                "," => Some(b','),
                "tab" => Some(b'\t'),
                _ => None,
            },
            missing_strategy: self.missing_strategy,
            missing_marker: if self.missing_marker.trim().is_empty() {
                None
            } else {
                Some(self.missing_marker.clone())
            },
            decimal_separator: match self.decimal_choice.as_str() {
                "." => Some('.'),
                "," => Some(','),
                _ => None,
            },
            escape: match self.escape_choice.as_str() {
                "\\" => Some(b'\\'),
                "\"" => Some(b'"'),
                _ => None,
            },
            encoding: TextEncoding::parse(&self.encoding_choice).unwrap_or_default(),
        }
    }

    /// Re-reads the file preview with the current setup options and updates
    /// cases, total missing and per-indicator missing/observed bounds.
    fn sync_preview(&mut self) -> pls_core::Result<()> {
        let preview = preview_data_with_options(&self.path, &self.import_options())?;
        self.cases = preview.cases;
        self.missing_total = preview.missing_total();
        let same_shape = self.columns.len() == preview.columns.len()
            && self
                .columns
                .iter()
                .zip(&preview.columns)
                .all(|(row, column)| row.original == column.name);
        if same_shape {
            for (row, column) in self.columns.iter_mut().zip(&preview.columns) {
                let old_min_default = row.observed_min.map(trim_bound).unwrap_or_default();
                let old_max_default = row.observed_max.map(trim_bound).unwrap_or_default();
                if row.scale_min == old_min_default {
                    row.scale_min = column.observed_min.map(trim_bound).unwrap_or_default();
                }
                if row.scale_max == old_max_default {
                    row.scale_max = column.observed_max.map(trim_bound).unwrap_or_default();
                }
                row.missing = column.missing;
                row.observed_min = column.observed_min;
                row.observed_max = column.observed_max;
            }
        } else {
            let previous: Vec<(String, SetupIndicatorRow)> = self
                .columns
                .iter()
                .map(|row| (row.original.clone(), row.clone()))
                .collect();
            self.columns = preview
                .columns
                .iter()
                .map(|column| {
                    if let Some((_, old)) = previous
                        .iter()
                        .find(|(original, _)| original == &column.name)
                    {
                        let mut row = old.clone();
                        let old_min_default = row.observed_min.map(trim_bound).unwrap_or_default();
                        let old_max_default = row.observed_max.map(trim_bound).unwrap_or_default();
                        if row.scale_min == old_min_default {
                            row.scale_min = column.observed_min.map(trim_bound).unwrap_or_default();
                        }
                        if row.scale_max == old_max_default {
                            row.scale_max = column.observed_max.map(trim_bound).unwrap_or_default();
                        }
                        row.missing = column.missing;
                        row.observed_min = column.observed_min;
                        row.observed_max = column.observed_max;
                        return row;
                    }
                    SetupIndicatorRow {
                        original: column.name.clone(),
                        current_name: column.name.clone(),
                        include: true,
                        name_draft: column.name.clone(),
                        missing: column.missing,
                        observed_min: column.observed_min,
                        observed_max: column.observed_max,
                        scale_type: ScaleType::Metric,
                        scale_min: column.observed_min.map(trim_bound).unwrap_or_default(),
                        scale_max: column.observed_max.map(trim_bound).unwrap_or_default(),
                    }
                })
                .collect();
        }
        self.missing_total = self.columns.iter().map(|row| row.missing).sum();
        Ok(())
    }

    fn apply_bulk_change(&mut self) {
        for row in self.columns.iter_mut().filter(|row| row.include) {
            row.scale_type = self.bulk_scale_type;
            if !self.bulk_min.trim().is_empty() {
                row.scale_min = self.bulk_min.trim().to_string();
            }
            if !self.bulk_max.trim().is_empty() {
                row.scale_max = self.bulk_max.trim().to_string();
            }
        }
    }
}

/// Applies a revisit of data setup to the current project: clears the
/// exclusion edit, blocks removing used indicators, renames model references
/// and persists scale metadata. Returns the new dataset and removed columns.
fn apply_revisit_setup(
    project: &mut Project,
    raw_dataset: &Dataset,
    state: &DataSetupState,
    settings_by_final: &BTreeMap<String, IndicatorSettings>,
    delimiter: String,
    encoding: String,
) -> std::result::Result<(Dataset, Vec<String>), String> {
    let old_renames = project.column_renames.clone();
    let previously_removed = project.removed_columns.clone();
    let mut current_to_final: BTreeMap<String, String> = BTreeMap::new();
    let mut removed_current: Vec<String> = Vec::new();
    let mut persisted_renames = BTreeMap::new();
    let mut removed_originals: Vec<String> = Vec::new();
    let mut kept_columns = Vec::new();
    let mut kept_indices = Vec::new();
    let mut kept_settings = BTreeMap::new();
    for (index, original) in raw_dataset.columns.iter().enumerate() {
        let was_removed = previously_removed.contains(original);
        let current = old_renames
            .get(original)
            .cloned()
            .unwrap_or_else(|| original.clone());
        let Some(row) = state.columns.iter().find(|row| &row.original == original) else {
            if !was_removed {
                kept_indices.push(index);
                kept_columns.push(current);
            }
            continue;
        };
        if !row.include {
            if !was_removed {
                if let Some(owner) = project
                    .model
                    .constructs
                    .iter()
                    .find(|construct| construct.indicators.iter().any(|item| item == &current))
                {
                    return Err(format!(
                        "Indicator {current} is used by construct {}; remove it from the model first.",
                        owner.name
                    ));
                }
            }
            removed_originals.push(original.clone());
            removed_current.push(current);
            continue;
        }
        let final_name = row.name_draft.trim().to_string();
        if final_name != *original {
            persisted_renames.insert(original.clone(), final_name.clone());
        }
        if current != final_name {
            current_to_final.insert(current.clone(), final_name.clone());
        }
        if let Some(settings) = settings_by_final.get(&final_name) {
            kept_settings.insert(final_name.clone(), settings.clone());
        }
        kept_indices.push(index);
        kept_columns.push(final_name);
    }
    let mut rows = Vec::with_capacity(raw_dataset.rows.len());
    for row in &raw_dataset.rows {
        rows.push(kept_indices.iter().map(|&index| row[index]).collect());
    }
    let working = Dataset::new(kept_columns, rows).map_err(|error| error.to_string())?;
    for construct in project.model.constructs.iter_mut() {
        construct
            .indicators
            .retain(|indicator| !removed_current.contains(indicator));
        for indicator in construct.indicators.iter_mut() {
            if let Some(final_name) = current_to_final.get(indicator) {
                *indicator = final_name.clone();
            }
        }
    }
    project.delimiter = delimiter;
    project.missing_strategy = state.missing_strategy;
    project.missing_marker = state.missing_marker.clone();
    project.decimal_separator = state.decimal_choice.clone();
    project.escape_character = state.escape_choice.clone();
    project.encoding = encoding;
    project.column_renames = persisted_renames;
    project.removed_columns = removed_originals;
    project.indicator_settings = kept_settings;
    Ok((working, removed_current))
}

type CalcOutcome = std::result::Result<Vec<(String, Value)>, String>;

enum CalcMsg {
    Step(String, u8),
    Done(CalcOutcome),
}

struct CalculationDialog {
    form: AnalysisForm,
    pls_options: pls_core::PlsOptions,
    tab: u8,
    focus: usize,
    open_report: bool,
    more_info: bool,
    running: bool,
    started: Option<Instant>,
    progress: Vec<(String, u8)>,
    percent: u8,
    receiver: Option<Receiver<CalcMsg>>,
    cancel: Arc<AtomicBool>,
    error: Option<String>,
    done: bool,
    output_files: Vec<String>,
}

#[derive(Debug)]
struct LoadedProjectBundle {
    project: Project,
    dataset: Dataset,
    results: BTreeMap<String, Value>,
    pls_result: Option<PlsResult>,
}

type ProjectLoadOutcome = Result<LoadedProjectBundle, String>;

#[derive(Default)]
struct ProjectLoadRequest {
    view: Option<View>,
    model: Option<String>,
    from_workspace: bool,
    reload_status: bool,
}

struct ProjectLoadTask {
    path: PathBuf,
    request: ProjectLoadRequest,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<ProjectLoadOutcome>,
}

fn load_project_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<(Project, Dataset)> {
    Project::load_with_cancel(path, cancel)
}

/// Loads the project, its data file and saved result JSON files as one
/// cooperative-cancellable bundle for the background project-open worker.
/// Results use `analysis::load_results_with_cancel` /
/// `load_pls_result_with_cancel` so large result folders stop on Cancel too.
fn load_project_bundle_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<LoadedProjectBundle, String> {
    let (project, dataset) =
        load_project_with_cancel(path, cancel).map_err(|error| error.to_string())?;
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let results = load_results_with_cancel(dir, cancel).map_err(|error| error.to_string())?;
    let pls_result = load_pls_result_with_cancel(dir, cancel).map_err(|error| error.to_string())?;
    Ok(LoadedProjectBundle {
        project,
        dataset,
        results,
        pls_result,
    })
}

fn spawn_project_load(
    path: PathBuf,
    request: ProjectLoadRequest,
    cancel: Arc<AtomicBool>,
) -> ProjectLoadTask {
    let worker_path = path.clone();
    let worker_cancel = Arc::clone(&cancel);
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = load_project_bundle_with_cancel(&worker_path, Some(&worker_cancel));
        let _ = sender.send(result);
    });
    ProjectLoadTask {
        path,
        request,
        cancel,
        receiver,
    }
}

struct RecoveryScanTask {
    _cancel: Arc<AtomicBool>,
    receiver: Receiver<pls_core::Result<Vec<recovery::RecoveryEntry>>>,
}

fn spawn_recovery_scan(config_dir: PathBuf, cancel: Arc<AtomicBool>) -> RecoveryScanTask {
    let worker_cancel = Arc::clone(&cancel);
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = recovery::scan_with_cancel(&config_dir, Some(&worker_cancel));
        let _ = sender.send(result);
    });
    RecoveryScanTask {
        _cancel: cancel,
        receiver,
    }
}

#[derive(Debug)]
struct LoadedRecoveryBundle {
    entry: recovery::RecoveryEntry,
    project: Project,
    dataset: Dataset,
    results: BTreeMap<String, Value>,
    pls_result: Option<PlsResult>,
}

type RecoveryLoadOutcome = Result<LoadedRecoveryBundle, String>;

struct RecoveryLoadTask {
    entry_path: PathBuf,
    label: String,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<RecoveryLoadOutcome>,
}

fn recovery_snapshot_dir(snapshot: &recovery::RecoverySnapshot) -> Option<PathBuf> {
    let source_path = snapshot.source_path.as_deref().map(PathBuf::from);
    snapshot
        .project_dir
        .as_deref()
        .map(PathBuf::from)
        .or_else(|| {
            source_path
                .as_deref()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
        })
}

fn load_recovery_bundle_with_cancel(
    entry: recovery::RecoveryEntry,
    cancel: Option<&AtomicBool>,
) -> RecoveryLoadOutcome {
    let (project, dataset) = entry.snapshot.load_project_dataset_with_cancel(cancel)?;
    let dir = recovery_snapshot_dir(&entry.snapshot);
    let (results, pls_result) = match dir.as_ref() {
        Some(dir) => (
            load_results_with_cancel(dir, cancel).map_err(|error| error.to_string())?,
            load_pls_result_with_cancel(dir, cancel).map_err(|error| error.to_string())?,
        ),
        None => (BTreeMap::new(), None),
    };
    Ok(LoadedRecoveryBundle {
        entry,
        project,
        dataset,
        results,
        pls_result,
    })
}

fn spawn_recovery_load(
    entry: recovery::RecoveryEntry,
    cancel: Arc<AtomicBool>,
) -> RecoveryLoadTask {
    let entry_path = entry.path.clone();
    let label = entry.snapshot.project.name.clone();
    let worker_cancel = Arc::clone(&cancel);
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let result = load_recovery_bundle_with_cancel(entry, Some(&worker_cancel));
        let _ = sender.send(result);
    });
    RecoveryLoadTask {
        entry_path,
        label,
        cancel,
        receiver,
    }
}

#[derive(Clone)]
struct LatentVariableDraft {
    construct: String,
    caption_in_model: String,
    caption_in_report: String,
    mode: Mode,
    weighting_mode: String,
    reliability: String,
    indicator_alignment: String,
    indicator_sort_order: String,
    margin: String,
    folded: bool,
    error: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
struct DataRowsKey {
    revision: u64,
    filter: String,
    hidden_columns: Vec<String>,
    sort_column: String,
    sort_asc: bool,
}

struct DataRowsCache {
    key: DataRowsKey,
    rows: Rc<Vec<usize>>,
    row_set: Rc<HashSet<usize>>,
    generation: u64,
}

struct DataWidthCache {
    rows_generation: u64,
    revision: u64,
    visible_columns: Vec<usize>,
    start: usize,
    end: usize,
    widths: Vec<f32>,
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
    settings_category: SettingsCategory,
    theme_transition: Option<ThemeTransition>,
    theme_menu_force_open: bool,
    sound_menu_force_open: bool,
    zoom_slider_state: widgets::ZoomSliderState,
    zoom_save_pending: bool,
    update_state: Arc<Mutex<UpdateState>>,
    last_update_seen: UpdateState,
    pending_update_apply: Option<String>,
    auto_stage_started: Option<String>,
    close_confirm_open: bool,
    close_confirm_action: PendingCloseAction,
    recovery_entries: Vec<recovery::RecoveryEntry>,
    recovery_open: bool,
    recovery_file: Option<PathBuf>,
    recovery_scan: Option<RecoveryScanTask>,
    recovery_load: Option<RecoveryLoadTask>,
    allow_close: bool,
    geometry_dirty: bool,
    last_geometry_save: Option<Instant>,
    reset_confirm: bool,
    reset_confirm_at: Option<f64>,
    fullscreen: bool,
    native_scale: f32,
    last_window_title: String,
    pub(crate) status: Option<(Tone, String)>,
    pub(crate) data_page: usize,
    pub(crate) data_tab: DataTab,
    pub(crate) results_target: Option<pls_io::report::ReportTreeTarget>,
    pub(crate) data_rows_per_page: usize,
    pub(crate) data_filter: String,
    pub(crate) data_selected_rows: BTreeSet<usize>,
    pub(crate) data_row_anchor: Option<usize>,
    data_context_column: Option<usize>,
    data_revision: u64,
    data_rows_cache: Option<DataRowsCache>,
    data_rows_generation: u64,
    data_width_cache: Option<DataWidthCache>,
    pub(crate) hidden_columns: Vec<String>,
    pub(crate) data_group_count: usize,
    pub(crate) data_group_source: String,
    pub(crate) generated_group_column: Option<String>,
    pub(crate) named_group_name: String,
    pub(crate) ipma_overlay: bool,
    pub(crate) selected_comment: Option<usize>,
    pub(crate) selected_construct: Option<String>,
    pub(crate) selected_set: Vec<String>,
    pub(crate) selected_path: Option<usize>,
    pub(crate) add_path_mode: bool,
    pub(crate) connect_from: Option<String>,
    pub(crate) rename_buffer: String,
    pub(crate) rename_focus: bool,
    pub(crate) new_construct_name: String,
    pub(crate) indicator_filter: String,
    pub(crate) indicator_construct_name: String,
    pub(crate) selected_indicators: BTreeSet<String>,
    pub(crate) dragging_indicator: Option<String>,
    pub(crate) new_model_name: String,
    pub(crate) canvas_view: canvas::CanvasView,
    pub(crate) show_indicators: bool,
    pub(crate) clipboard: Vec<ConstructSpec>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    recent: Vec<String>,
    pub(crate) shortcuts_open: bool,
    workspace_focus: usize,
    latent_focus: usize,
    data_setup_focus: usize,
    settings_focus: usize,
    shortcuts_focus: usize,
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
    pub(crate) results_section: usize,
    pub(crate) form: AnalysisForm,
    pub(crate) form_error: Option<String>,
    pub(crate) analysis_filter: String,
    pub(crate) analysis_category: usize,
    pub(crate) overview_pls_settings_open: bool,
    data_setup: Option<DataSetupState>,
    calc_dialog: Option<CalculationDialog>,
    project_load: Option<ProjectLoadTask>,
    latent_dialog: Option<LatentVariableDraft>,
    pub(crate) selected_indicator: Option<(String, String)>,
    workspace_open: bool,
    workspace_projects: Vec<WorkspaceProject>,
    workspace_error: Option<String>,
    workspace_scan: Option<WorkspaceScanTask>,
    pub(crate) new_project_dialog: Option<NameDialogDraft>,
    pub(crate) model_dialog: Option<ModelDialogDraft>,
    pending_project_name: Option<String>,
    brand_icon: Option<egui::TextureHandle>,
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

fn unique_construct_name(constructs: &[ConstructSpec], base: &str) -> String {
    let mut candidate = base.to_string();
    let mut suffix = 2usize;
    while constructs
        .iter()
        .any(|construct| construct.name == candidate)
    {
        candidate = format!("{base}_{suffix}");
        suffix += 1;
    }
    candidate
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DataTab {
    #[default]
    Indicators,
    Correlations,
    DataGroups,
    RawData,
}

impl DataTab {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "indicators" | "stats" => Some(Self::Indicators),
            "correlations" | "corr" => Some(Self::Correlations),
            "groups" | "data-groups" | "data_groups" => Some(Self::DataGroups),
            "raw" | "raw-data" | "raw_data" => Some(Self::RawData),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct IndicatorStatRow {
    name: String,
    number: usize,
    type_code: String,
    missings: usize,
    mean: f64,
    median: f64,
    scale_min: Option<f64>,
    scale_max: Option<f64>,
    observed_min: Option<f64>,
    observed_max: Option<f64>,
    sd: f64,
}

fn finite_column_values(dataset: &Dataset, column: usize) -> Vec<f64> {
    dataset
        .rows
        .iter()
        .map(|row| row[column])
        .filter(|value| value.is_finite())
        .collect()
}

fn median_of(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let mid = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[mid - 1] + values[mid]) / 2.0
    } else {
        values[mid]
    }
}

/// Computes the SmartPLS-style Indicators statistics rows from a dataset and
/// project settings; `source_missing` overrides the missing count (raw file
/// missing before mean replacement / casewise deletion) when available.
fn indicator_statistics(
    dataset: &Dataset,
    project: &Project,
    source_missing: Option<&[usize]>,
) -> Vec<IndicatorStatRow> {
    let mut rows = Vec::with_capacity(dataset.n_vars());
    for (index, name) in dataset.columns.iter().enumerate() {
        let values = finite_column_values(dataset, index);
        let missing = source_missing
            .and_then(|counts| counts.get(index).copied())
            .unwrap_or_else(|| dataset.n_obs() - values.len());
        let observed_min = values.iter().copied().reduce(f64::min);
        let observed_max = values.iter().copied().reduce(f64::max);
        let mean = if values.is_empty() {
            f64::NAN
        } else {
            values.iter().sum::<f64>() / values.len() as f64
        };
        let sd = if values.len() < 2 {
            f64::NAN
        } else {
            let m = mean;
            (values.iter().map(|value| (value - m).powi(2)).sum::<f64>()
                / (values.len() - 1) as f64)
                .sqrt()
        };
        let settings = project.indicator_settings(name);
        let scale_type = settings
            .map(|settings| settings.scale_type)
            .unwrap_or_default();
        let scale_min = settings
            .and_then(|settings| settings.scale_min)
            .or(observed_min);
        let scale_max = settings
            .and_then(|settings| settings.scale_max)
            .or(observed_max);
        rows.push(IndicatorStatRow {
            name: name.clone(),
            number: index + 1,
            type_code: scale_type.code().to_string(),
            missings: missing,
            mean,
            median: median_of(values),
            scale_min,
            scale_max,
            observed_min,
            observed_max,
            sd,
        });
    }
    rows
}

fn indicator_statistics_table(
    dataset: &Dataset,
    project: &Project,
    source_missing: Option<&[usize]>,
) -> (Vec<String>, Vec<Vec<String>>) {
    let format_opt = |value: Option<f64>| value.map(format_cell).unwrap_or_else(|| "n/a".into());
    let rows = indicator_statistics(dataset, project, source_missing)
        .into_iter()
        .map(|row| {
            vec![
                row.name,
                row.number.to_string(),
                row.type_code,
                row.missings.to_string(),
                format_cell(row.mean),
                format_cell(row.median),
                format_opt(row.scale_min),
                format_opt(row.scale_max),
                format_opt(row.observed_min),
                format_opt(row.observed_max),
                format_cell(row.sd),
            ]
        })
        .collect();
    let headers = [
        "Name",
        "No.",
        "Type",
        "Missings",
        "Mean",
        "Median",
        "Scale min",
        "Scale max",
        "Observed min",
        "Observed max",
        "Standard deviation",
    ]
    .iter()
    .map(|value| value.to_string())
    .collect();
    (headers, rows)
}

fn correlation_table(dataset: &Dataset) -> (Vec<String>, Vec<Vec<String>>) {
    let mut headers = vec!["Indicator".to_string()];
    headers.extend(dataset.columns.iter().cloned());
    let matrix = dataset.correlation_matrix();
    let rows = dataset
        .columns
        .iter()
        .enumerate()
        .map(|(row, name)| {
            let mut cells = vec![name.clone()];
            for value in &matrix[row] {
                cells.push(format!("{value:.3}"));
            }
            cells
        })
        .collect();
    (headers, rows)
}

fn group_counts(dataset: &Dataset, column: &str) -> Vec<(String, usize)> {
    let Some(index) = dataset.column_index(column) else {
        return Vec::new();
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for row in &dataset.rows {
        *counts.entry(format_cell(row[index])).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

/// Resolves raw-file missing counts onto the displayed dataset columns using
/// the project renames, falling back to NaN counts for generated columns.
fn source_missing_counts(
    project: &Project,
    dataset: &Dataset,
    preview: Option<&DataPreview>,
) -> Vec<usize> {
    dataset
        .columns
        .iter()
        .enumerate()
        .map(|(index, name)| {
            if let Some(preview) = preview {
                if let Some(column) = preview.columns.iter().find(|column| {
                    let display = project
                        .column_renames
                        .get(&column.name)
                        .cloned()
                        .unwrap_or_else(|| column.name.clone());
                    display == *name
                }) {
                    return column.missing;
                }
            }
            dataset
                .rows
                .iter()
                .filter(|row| !row[index].is_finite())
                .count()
        })
        .collect()
}

fn column_summary_text(column: &str, values: &[f64]) -> String {
    let finite: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    let missing = values.len().saturating_sub(finite.len());
    if finite.is_empty() {
        return format!("Column summary · {column}: n=0 · missing {missing}");
    }
    let count = finite.len();
    let sum: f64 = finite.iter().sum();
    let mean = sum / count as f64;
    let min = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let max = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sd = if count < 2 {
        f64::NAN
    } else {
        (finite
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / (count - 1) as f64)
            .sqrt()
    };
    let median = median_of(finite);
    format!(
        "Column summary · {column}: n={count} · missing {missing} · mean {mean:.3} · median {median:.3} · sd {sd:.3} · min {min:.3} · max {max:.3} · sum {sum:.3}"
    )
}

#[derive(Clone, Debug)]
enum DataRowAction {
    Copied(String),
    FilterBy(String),
    SummarizeColumn(usize),
    HideColumn(usize),
    ClearSelection,
}

#[derive(Clone, Debug)]
enum DataHeaderAction {
    SortAsc(usize),
    SortDesc(usize),
    Summarize(usize),
    Hide(usize),
    CopyName(usize),
}

fn apply_row_selection(
    selection: &mut BTreeSet<usize>,
    anchor: &mut Option<usize>,
    displayed: &[usize],
    clicked: usize,
    shift: bool,
    ctrl: bool,
) {
    if shift {
        if let Some(anchor_row) = *anchor {
            if let (Some(anchor_pos), Some(clicked_pos)) = (
                displayed.iter().position(|row| *row == anchor_row),
                displayed.iter().position(|row| *row == clicked),
            ) {
                let (lo, hi) = if anchor_pos <= clicked_pos {
                    (anchor_pos, clicked_pos)
                } else {
                    (clicked_pos, anchor_pos)
                };
                if !ctrl {
                    selection.clear();
                }
                for &row in &displayed[lo..=hi] {
                    selection.insert(row);
                }
                return;
            }
        }
        selection.clear();
        selection.insert(clicked);
        *anchor = Some(clicked);
        return;
    }
    if ctrl {
        if !selection.remove(&clicked) {
            selection.insert(clicked);
        }
        *anchor = Some(clicked);
    } else {
        selection.clear();
        selection.insert(clicked);
        *anchor = Some(clicked);
    }
}

/// Column indices intersecting the horizontal scroll viewport. `offsets`
/// holds `n + 1` cumulative x positions starting at 0.
fn visible_column_range(
    offsets: &[f32],
    content_left: f32,
    clip_left: f32,
    clip_right: f32,
) -> std::ops::Range<usize> {
    let count = offsets.len().saturating_sub(1);
    let first = (0..count)
        .find(|&index| content_left + offsets[index + 1] >= clip_left - 4.0)
        .unwrap_or(count);
    let last_exclusive = (first..count)
        .find(|&index| content_left + offsets[index] > clip_right + 4.0)
        .unwrap_or(count);
    first..last_exclusive
}

/// Row indices intersecting the vertical scroll viewport, including one row
/// of buffer above/below so fast wheel/trackpad scrolling never shows a gap.
fn visible_row_range(
    body_top: f32,
    clip_top: f32,
    clip_bottom: f32,
    row_height: f32,
    total_rows: usize,
) -> std::ops::Range<usize> {
    if total_rows == 0 || row_height <= 0.5 {
        return 0..0;
    }
    let first = (((clip_top - body_top) / row_height).floor() as i64).clamp(0, total_rows as i64);
    let last = ((((clip_bottom - body_top) / row_height).ceil() as i64) + 1)
        .clamp(0, total_rows as i64) as usize;
    let first = (first as usize).min(total_rows);
    let last = last.max(first).min(total_rows);
    first..last
}

fn data_row_copy_text(dataset: &Dataset, visible_columns: &[usize], row: usize) -> String {
    visible_columns
        .iter()
        .map(|&column| format_cell(dataset.rows[row][column]))
        .collect::<Vec<_>>()
        .join("\t")
}

fn parse_arg(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|argument| argument == flag)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn parse_flag_f32(args: &[String], flag: &str) -> Option<f32> {
    parse_arg(args, flag).and_then(|value| value.trim().parse::<f32>().ok())
}

/// Returns the first positional argument that is not a value of a known flag.
fn positional_project_arg(args: &[String]) -> Option<String> {
    const VALUE_FLAGS: [&str; 21] = [
        "--project",
        "--view",
        "--results-section",
        "--results-file",
        "--workspace",
        "--theme",
        "--lang",
        "--select",
        "--analysis-kind",
        "--screenshot",
        "--ui-scale",
        "--animation-level",
        "--settings",
        "--flip-preview",
        "--data-tab",
        "--import-setup",
        "--setup-marker",
        "--setup-locale",
        "--data-group-column",
        "--latent-dialog",
        "--calculation-dialog",
    ];
    let mut index = 1;
    while index < args.len() {
        let argument = &args[index];
        if VALUE_FLAGS.contains(&argument.as_str()) {
            index += 2;
            continue;
        }
        if argument.starts_with('-') {
            index += 1;
            continue;
        }
        return Some(argument.clone());
    }
    None
}

#[cfg(target_os = "windows")]
fn saved_window_visible(position: [f32; 2], size: [f32; 2]) -> bool {
    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }
    type MonitorEnumProc = unsafe extern "system" fn(isize, isize, *mut Rect, isize) -> i32;
    unsafe extern "system" {
        fn EnumDisplayMonitors(
            hdc: isize,
            clip: *const Rect,
            proc: MonitorEnumProc,
            data: isize,
        ) -> i32;
        fn GetMonitorInfoW(monitor: isize, info: *mut MonitorInfo) -> i32;
        fn GetDpiForSystem() -> u32;
    }
    unsafe extern "system" fn collect(
        monitor: isize,
        _hdc: isize,
        _clip: *mut Rect,
        data: isize,
    ) -> i32 {
        let list = unsafe { &mut *(data as *mut Vec<Rect>) };
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            rc_monitor: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            rc_work: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            dw_flags: 0,
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
            list.push(info.rc_work);
        }
        1
    }
    let mut monitors: Vec<Rect> = Vec::new();
    let dpi = unsafe { GetDpiForSystem() } as f32;
    let scale = if dpi > 0.0 { dpi / 96.0 } else { 1.0 };
    unsafe {
        EnumDisplayMonitors(
            0,
            std::ptr::null(),
            collect,
            &mut monitors as *mut Vec<Rect> as isize,
        );
    }
    if monitors.is_empty() {
        return true;
    }
    let left = (position[0] * scale).round() as i32;
    let top = (position[1] * scale).round() as i32;
    let width = (size[0] * scale).round().max(320.0) as i32;
    let height = (size[1] * scale).round().max(240.0) as i32;
    let right = left.saturating_add(width);
    let bottom = top.saturating_add(height);
    let needed_w = (120.0 * scale).round() as i32;
    let needed_h = (72.0 * scale).round() as i32;
    monitors.iter().any(|monitor| {
        let overlap_w = right.min(monitor.right) - left.max(monitor.left);
        let overlap_h = bottom.min(monitor.bottom) - top.max(monitor.top);
        overlap_w >= needed_w && overlap_h >= needed_h
    })
}

#[cfg(not(target_os = "windows"))]
fn saved_window_visible(_position: [f32; 2], _size: [f32; 2]) -> bool {
    true
}

fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn copy_dir_all(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(destination)?;
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn bundled_example_dir() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("examples")
            .join("corporate_reputation"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("examples").join("corporate_reputation"));
            candidates.push(
                parent
                    .join("..")
                    .join("examples")
                    .join("corporate_reputation"),
            );
        }
    }
    candidates
        .into_iter()
        .find(|candidate| candidate.join("project.json").is_file())
}

/// Installs a bundled or synthetic sample project into the workspace sample
/// folder and returns the installed project.json path.
fn install_sample_project(kind: &str, workspace_dir: Option<&Path>) -> Result<PathBuf, String> {
    let base = workspace_dir
        .map(|dir| dir.join("Samples"))
        .unwrap_or_else(|| Preferences::config_dir().join("samples"));
    std::fs::create_dir_all(&base).map_err(|error| error.to_string())?;
    match kind {
        "corporate" => {
            let source = bundled_example_dir()
                .ok_or_else(|| "Bundled Corporate Reputation example was not found.".to_string())?;
            let destination = base.join("corporate_reputation");
            copy_dir_all(&source, &destination).map_err(|error| error.to_string())?;
            Ok(destination.join("project.json"))
        }
        "synthetic" => {
            let destination = base.join("synthetic_two_construct");
            std::fs::create_dir_all(&destination).map_err(|error| error.to_string())?;
            let mut rows = String::from("x1;x2;x3;y1;y2;y3\n");
            let mut noise = 98765_u64;
            let mut next_noise = || {
                noise = noise
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((noise >> 33) as f64 / (u32::MAX as f64)) - 0.5
            };
            for index in 0..40 {
                let a = (index as f64 / 39.0) * 4.0 + 1.0;
                let b = 6.0 - a * 0.5;
                let x1 = (a + next_noise() * 0.8).clamp(1.0, 7.0);
                let x2 = (a + next_noise() * 0.8).clamp(1.0, 7.0);
                let x3 = (a + next_noise() * 0.8).clamp(1.0, 7.0);
                let y1 = (b * 0.45 + a * 0.35 + next_noise() * 0.8).clamp(1.0, 7.0);
                let y2 = (b * 0.45 + a * 0.35 + next_noise() * 0.8).clamp(1.0, 7.0);
                let y3 = (b * 0.45 + a * 0.35 + next_noise() * 0.8).clamp(1.0, 7.0);
                rows.push_str(&format!(
                    "{x1:.4};{x2:.4};{x3:.4};{y1:.4};{y2:.4};{y3:.4}\n"
                ));
            }
            let data_path = destination.join("data.csv");
            std::fs::write(&data_path, rows).map_err(|error| error.to_string())?;
            let mut project = Project::new(
                "Synthetic two-construct demo",
                "data.csv",
                ModelSpec {
                    name: "Synthetic PLS-SEM model".into(),
                    constructs: vec![
                        ConstructSpec {
                            name: "A".into(),
                            indicators: vec!["x1".into(), "x2".into(), "x3".into()],
                            mode: Mode::A,
                        },
                        ConstructSpec {
                            name: "B".into(),
                            indicators: vec!["y1".into(), "y2".into(), "y3".into()],
                            mode: Mode::A,
                        },
                    ],
                    paths: vec![PathSpec {
                        from: "A".into(),
                        to: "B".into(),
                    }],
                },
            );
            project.delimiter = ";".into();
            project.layout.insert("A".into(), [160.0, 130.0]);
            project.layout.insert("B".into(), [420.0, 130.0]);
            project
                .model_types
                .insert("Synthetic PLS-SEM model".into(), "PLS-SEM".into());
            for indicator in ["x1", "x2", "x3", "y1", "y2", "y3"] {
                project.indicator_settings.insert(
                    indicator.into(),
                    IndicatorSettings::new(ScaleType::Metric, Some(1.0), Some(7.0)),
                );
            }
            let project_path = destination.join("project.json");
            project
                .save(&project_path)
                .map_err(|error| error.to_string())?;
            Ok(project_path)
        }
        other => Err(format!("Unknown sample project {other}")),
    }
}

impl SemberyApp {
    fn new(cc: &eframe::CreationContext<'_>, startup_crash: Option<String>) -> Self {
        let args: Vec<String> = std::env::args().collect();
        let mut prefs = Preferences::load();
        // CLI overrides for launch options, verification and screenshots.
        if let Some(theme) = parse_arg(&args, "--theme")
            .as_deref()
            .and_then(ThemeSet::parse)
        {
            prefs.theme = theme;
        }
        if let Some(language) = parse_arg(&args, "--lang").as_deref().and_then(Lang::parse) {
            prefs.language = language;
        }
        if let Some(scale) = parse_flag_f32(&args, "--ui-scale") {
            prefs.ui_scale = scale;
        }
        if let Some(level) = parse_arg(&args, "--animation-level")
            .as_deref()
            .and_then(AnimationLevel::parse)
        {
            prefs.animation_level = level;
        }
        let preview_request = parse_arg(&args, "--flip-preview").and_then(|text| {
            let (from, progress) = text.split_once(':')?;
            Some((ThemeSet::parse(from)?, progress.trim().parse::<f32>().ok()?))
        });
        let preview_target = prefs.theme;
        let theme_transition = preview_request.map(|(from, progress)| {
            prefs.theme = from;
            ThemeTransition::new_preview(from, preview_target, progress)
        });
        let prefs = prefs.sanitized();
        let screenshot_path = parse_arg(&args, "--screenshot").map(PathBuf::from);
        let settings_flag = parse_arg(&args, "--settings");
        let settings_category = settings_flag
            .as_deref()
            .and_then(SettingsCategory::parse)
            .unwrap_or(SettingsCategory::Appearance);
        let ready = prefs.rows_per_page;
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
            prefs_open: settings_flag.is_some()
                || args.iter().any(|argument| argument == "--preferences"),
            settings_category,
            theme_transition,
            theme_menu_force_open: args.iter().any(|argument| argument == "--theme-menu-open"),
            sound_menu_force_open: args.iter().any(|argument| argument == "--sound-menu-open"),
            zoom_slider_state: widgets::ZoomSliderState::default(),
            zoom_save_pending: false,
            update_state: Arc::new(Mutex::new(UpdateState::Idle)),
            last_update_seen: UpdateState::Idle,
            pending_update_apply: None,
            auto_stage_started: None,
            close_confirm_open: false,
            close_confirm_action: PendingCloseAction::Quit,
            recovery_entries: Vec::new(),
            recovery_open: false,
            recovery_file: None,
            recovery_scan: None,
            recovery_load: None,
            allow_close: false,
            geometry_dirty: false,
            last_geometry_save: None,
            reset_confirm: false,
            reset_confirm_at: None,
            fullscreen: false,
            native_scale: 1.0,
            last_window_title: String::new(),
            status: None,
            data_page: 0,
            data_tab: DataTab::Indicators,
            results_target: None,
            data_rows_per_page: ready,
            data_filter: String::new(),
            data_selected_rows: BTreeSet::new(),
            data_row_anchor: None,
            data_context_column: None,
            data_revision: 0,
            data_rows_cache: None,
            data_rows_generation: 0,
            data_width_cache: None,
            hidden_columns: Vec::new(),
            data_group_count: 2,
            data_group_source: String::new(),
            generated_group_column: None,
            named_group_name: String::new(),
            ipma_overlay: args.iter().any(|argument| argument == "--ipma-overlay"),
            selected_comment: None,
            selected_construct: None,
            selected_set: Vec::new(),
            selected_path: None,
            add_path_mode: false,
            connect_from: None,
            rename_buffer: String::new(),
            rename_focus: false,
            new_construct_name: String::new(),
            indicator_filter: String::new(),
            indicator_construct_name: String::new(),
            selected_indicators: BTreeSet::new(),
            dragging_indicator: None,
            new_model_name: String::new(),
            canvas_view: canvas::CanvasView::default(),
            show_indicators: true,
            clipboard: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            recent: Self::load_recent(),
            shortcuts_open: args.iter().any(|argument| argument == "--shortcuts"),
            workspace_focus: 1,
            latent_focus: 1,
            data_setup_focus: 1,
            settings_focus: 1,
            shortcuts_focus: 1,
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
            results_section: 0,
            form: AnalysisForm::default(),
            form_error: None,
            analysis_filter: String::new(),
            analysis_category: 0,
            overview_pls_settings_open: false,
            data_setup: None,
            calc_dialog: None,
            project_load: None,
            latent_dialog: None,
            selected_indicator: None,
            workspace_open: false,
            workspace_projects: Vec::new(),
            workspace_error: None,
            workspace_scan: None,
            new_project_dialog: None,
            model_dialog: None,
            pending_project_name: None,
            brand_icon: None,
            report_message: None,
            graph_dialog_open: args.iter().any(|argument| argument == "--graph-export"),
            graph_override_background: false,
            save_conflict: None,
            loaded_stamp: None,
            capture_outcome: Arc::new(Mutex::new(None)),
            last_view_for_fade: None,
            view_changed_at: 0.0,
            screenshot_path,
            screenshot_requested: false,
            screenshot_request_frame: 0,
            screenshot_done: Arc::new(AtomicBool::new(false)),
            frame_count: 0,
            exit_after_screenshot: parse_arg(&args, "--screenshot").is_some(),
        };
        app.apply_preferences_to(&cc.egui_ctx);
        app.brand_icon = Some(cc.egui_ctx.load_texture(
            "sembery_brand_icon",
            icon::app_icon_color_image(),
            egui::TextureOptions::LINEAR,
        ));
        let mut project_loaded = false;
        if let Some(project) =
            parse_arg(&args, "--project").or_else(|| positional_project_arg(&args))
        {
            app.load_project(PathBuf::from(project));
            project_loaded = true;
        }
        if !project_loaded
            && app.prefs.reopen_last_project
            && app.screenshot_path.is_none()
            && startup_crash.is_none()
        {
            if let Some(last) = app.recent.first().cloned() {
                let path = PathBuf::from(last);
                if path.is_file() {
                    app.load_project(path);
                }
            }
        }
        let config_dir = Preferences::config_dir();
        sweep_staging_dir(&config_dir);
        sweep_staging_dir(&recovery::recovery_dir(&config_dir));
        if app.screenshot_path.is_none() {
            app.recovery_scan = Some(spawn_recovery_scan(
                config_dir.clone(),
                Arc::new(AtomicBool::new(false)),
            ));
        }
        if args.iter().any(|argument| argument == "--graph-export") {
            app.graph_dialog_open = true;
        }
        if args.iter().any(|argument| argument == "--data-setup") {
            if let (Some(project), Some(dir)) = (app.project.as_ref(), app.project_dir.as_ref()) {
                let data_path = project.data_path(&dir.join("project.json"));
                let path = if data_path.exists() {
                    data_path
                } else {
                    PathBuf::from(&project.data)
                };
                app.open_data_setup(path, true);
            }
        }
        if let Some(path) = parse_arg(&args, "--import-setup") {
            app.open_data_setup(PathBuf::from(path), false);
            if let Some(state) = app.data_setup.as_mut() {
                if let Some(marker) = parse_arg(&args, "--setup-marker") {
                    state.missing_marker = marker;
                }
                if let Some(locale) = parse_arg(&args, "--setup-locale") {
                    state.decimal_choice = match locale.as_str() {
                        "comma" | "id" | "," => ",".to_string(),
                        "dot" | "us" | "." => ".".to_string(),
                        _ => String::new(),
                    };
                }
                if let Err(error) = state.sync_preview() {
                    state.error = Some(error.to_string());
                }
            }
        }
        if let Some(tab) = parse_arg(&args, "--data-tab")
            .as_deref()
            .and_then(DataTab::parse)
        {
            app.data_tab = tab;
        }
        if let Some(column) = parse_arg(&args, "--data-group-column") {
            app.form.group_column = column.clone();
            app.data_group_source = column;
        }
        if let Some(folder) = parse_arg(&args, "--workspace") {
            app.prefs.workspace_folder = Some(folder);
            app.open_workspace_browser();
        }
        if let Some(section) =
            parse_arg(&args, "--results-section").and_then(|value| value.parse::<usize>().ok())
        {
            app.results_section = section;
        }
        if let Some(file) = parse_arg(&args, "--results-file") {
            app.results_file = file;
            app.results_section = 0;
            app.results_target = None;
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
        if let Some(name) = parse_arg(&args, "--latent-dialog") {
            app.open_latent_dialog(&name);
        }
        if args
            .iter()
            .any(|argument| argument == "--new-project-dialog")
        {
            app.new_project_dialog = Some(NameDialogDraft {
                name: String::new(),
                error: None,
            });
        }
        if args
            .iter()
            .any(|argument| argument == "--create-model-dialog")
        {
            app.model_dialog = Some(ModelDialogDraft {
                name: String::new(),
                model_type: "PLS-SEM".into(),
                error: None,
            });
        }
        if let Some(kind) = parse_arg(&args, "--calculation-dialog")
            .as_deref()
            .and_then(AnalysisKind::from_slug)
        {
            let mut form = app.form.clone();
            form.kind = kind;
            app.open_calculation_dialog(form);
            if args
                .iter()
                .any(|argument| argument == "--calculation-progress-preview")
            {
                if let Some(dialog) = app.calc_dialog.as_mut() {
                    dialog.tab = 2;
                    dialog.running = true;
                    dialog.started = Some(Instant::now());
                    dialog.percent = 40;
                    dialog.progress = vec![
                        ("Reading score matrix of complete data set".to_string(), 4),
                        ("Original sample".to_string(), 10),
                        ("Running bootstrap samples [4000 done]".to_string(), 40),
                    ];
                }
            }
        }
        if let Some(selected) = parse_arg(&args, "--select") {
            if app.project.as_ref().is_some_and(|project| {
                project
                    .model
                    .constructs
                    .iter()
                    .any(|construct| construct.name == selected)
            }) {
                app.selected_construct = Some(selected.clone());
                app.rename_buffer = selected;
                app.selected_path = None;
            }
        }
        if let Some(notice) = startup_crash {
            diagnostics::log("app", &format!("previous session crash notice: {notice}"));
            app.status = Some((
                Tone::Error,
                "Sembery closed unexpectedly last time. Diagnostics were written to the local log; see Settings → About & updates.".into(),
            ));
        }
        diagnostics::log(
            "app",
            &format!(
                "ready: version {} | display scale {:.0}% | zoom {:.0}% | theme {} | lang {:?} | motion {:?}",
                env!("CARGO_PKG_VERSION"),
                app.native_scale * 100.0,
                app.prefs.ui_scale * 100.0,
                app.prefs.theme.label(),
                app.prefs.language,
                app.prefs.animation_level
            ),
        );
        app
    }

    fn apply_preferences_to(&mut self, ctx: &egui::Context) {
        i18n::set_language(self.prefs.language);
        sounds::set_enabled(self.prefs.sounds);
        sounds::configure(
            self.prefs.sound_tap.as_deref(),
            self.prefs.sound_success.as_deref(),
            self.prefs.sound_notify.as_deref(),
            self.prefs.sound_error.as_deref(),
        );
        motion::configure(
            self.prefs.animation_level,
            self.prefs.animation_intensity,
            self.prefs.animation_speed,
            self.screenshot_path.is_some(),
        );
        theme::apply(
            ctx,
            self.prefs.theme,
            self.prefs.high_contrast,
            self.prefs.font_scale,
        );
        // zoom_factor is relative to the monitor's native DPI scale, which egui
        // tracks automatically when the window moves between monitors.
        ctx.set_zoom_factor(self.prefs.ui_scale);
        ctx.all_styles_mut(|style| {
            style.animation_time = motion::style_seconds();
        });
        self.autosave_enabled = self.prefs.autosave;
        self.data_rows_per_page = self.prefs.rows_per_page;
        if let Some(native) = ctx.native_pixels_per_point() {
            self.native_scale = native;
        }
        self.applied_prefs = Some(self.prefs.clone());
    }

    fn theme_transition_allowed(&self) -> bool {
        self.screenshot_path.is_none()
            && self
                .theme_transition
                .as_ref()
                .is_none_or(|transition| transition.preview_progress.is_none())
    }

    /// Drives the capture stages of a theme change. Must run before the
    /// applied-preferences check so the target theme renders on the covered
    /// capture frame. Both textures come from pre-cover paint-callback
    /// readbacks (old while the old UI is on screen, new behind the old-UI
    /// cover), so the new theme is never presented uncovered.
    fn poll_theme_transition(&mut self, ctx: &egui::Context) {
        let Some(mut transition) = self.theme_transition.take() else {
            return;
        };
        let now = ctx.input(|input| input.time);
        let mut keep = true;
        match transition.stage {
            ThemeTransitionStage::CapturingOld => {
                if transition.settle_frames > 0 {
                    transition.settle_frames -= 1;
                    ctx.request_repaint();
                } else if transition.deadline == 0.0 {
                    transition.deadline = now + 1.5;
                    ctx.request_repaint();
                } else {
                    let image = transition
                        .old_slot
                        .lock()
                        .ok()
                        .and_then(|mut guard| guard.take());
                    if let Some(image) = image {
                        transition.old_texture = Some(ctx.load_texture(
                            "theme_transition_old",
                            image,
                            egui::TextureOptions::NEAREST,
                        ));
                        let target = transition.to;
                        if self.prefs.theme != target {
                            self.prefs.theme = target;
                            self.prefs = self.prefs.clone().sanitized();
                            if self.screenshot_path.is_none() {
                                self.prefs.save();
                            }
                        }
                        diagnostics::log(
                            "theme",
                            &format!(
                                "theme {} -> {}",
                                transition.from.label(),
                                transition.to.label()
                            ),
                        );
                        // The new theme is installed now, but this frame (and
                        // any waiting frame) is painted behind the old-UI
                        // cover while a pre-cover callback reads the incoming
                        // UI back.
                        transition.started = now;
                        transition.deadline = now + 1.5;
                        transition.stage = ThemeTransitionStage::CapturingNew;
                        transition.new_settle_frames = 1;
                        ctx.request_repaint();
                    } else if now > transition.deadline {
                        if self.prefs.theme != transition.to {
                            self.prefs.theme = transition.to;
                            self.prefs = self.prefs.clone().sanitized();
                            if self.screenshot_path.is_none() {
                                self.prefs.save();
                            }
                        }
                        diagnostics::log(
                            "theme",
                            "theme transition capture timed out; applied instantly",
                        );
                        keep = false;
                    } else {
                        ctx.request_repaint();
                    }
                }
            }
            ThemeTransitionStage::CapturingNew => {
                if transition.new_settle_frames > 0 {
                    transition.new_settle_frames -= 1;
                    ctx.request_repaint();
                }
                let image = transition
                    .new_slot
                    .lock()
                    .ok()
                    .and_then(|mut guard| guard.take());
                if let Some(image) = image {
                    transition.new_texture = Some(ctx.load_texture(
                        "theme_transition_new",
                        image,
                        egui::TextureOptions::NEAREST,
                    ));
                    transition.stage = ThemeTransitionStage::Playing;
                    ctx.request_repaint();
                } else if transition.deadline > 0.0 && now > transition.deadline {
                    diagnostics::log(
                        "theme",
                        "theme transition capture timed out; showing new theme",
                    );
                    keep = false;
                } else {
                    ctx.request_repaint();
                }
            }
            ThemeTransitionStage::Playing => {}
        }
        if keep {
            self.theme_transition = Some(transition);
        }
    }

    /// Persists preference changes made in the UI (visual changes apply on the
    /// next frame through `applied_prefs`).
    fn store_preferences(&mut self) {
        self.prefs = self.prefs.clone().sanitized();
        self.prefs.save();
    }

    /// Persists metadata (geometry/update timestamps) without re-running the
    /// visual preference pass unless something visible actually changed.
    fn persist_preferences(&mut self) {
        self.prefs = self.prefs.clone().sanitized();
        self.prefs.save();
        if let Some(applied) = self.applied_prefs.as_mut() {
            applied.window_size = self.prefs.window_size;
            applied.window_position = self.prefs.window_position;
            applied.window_maximized = self.prefs.window_maximized;
            applied.last_update_check = self.prefs.last_update_check;
        }
    }

    fn any_dialog_open(&self) -> bool {
        self.prefs_open
            || self.shortcuts_open
            || self.graph_dialog_open
            || self.data_setup.is_some()
            || self.calc_dialog.is_some()
            || self.project_load.is_some()
            || self.recovery_load.is_some()
            || self.latent_dialog.is_some()
            || self.workspace_open
            || self.new_project_dialog.is_some()
            || self.model_dialog.is_some()
            || self.save_conflict.is_some()
            || self.close_confirm_open
            || self.recovery_open
    }

    fn refresh_workspace_projects(&mut self) {
        if let Some(previous) = self.workspace_scan.take() {
            previous.cancel.store(true, Ordering::SeqCst);
        }
        self.workspace_projects.clear();
        self.workspace_error = None;
        let Some(folder) = self.prefs.workspace_folder.clone() else {
            return;
        };
        let path = PathBuf::from(&folder);
        if !path.is_dir() {
            self.workspace_error = Some(format!("Workspace folder not found: {folder}"));
            return;
        }
        if self.screenshot_path.is_some() {
            self.workspace_projects = scan_workspace_projects(&path);
            return;
        }
        self.workspace_scan = Some(spawn_workspace_scan(
            path,
            folder,
            Arc::new(AtomicBool::new(false)),
        ));
    }

    fn open_workspace_browser(&mut self) {
        if let Some(folder) = self.prefs.workspace_folder.clone() {
            self.remember_workspace(&folder);
        }
        self.refresh_workspace_projects();
        self.prefs_open = false;
        self.shortcuts_open = false;
        self.graph_dialog_open = false;
        self.recovery_open = false;
        self.workspace_open = true;
    }

    fn choose_workspace_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let folder_text = folder.display().to_string();
            self.prefs.workspace_folder = Some(folder_text.clone());
            self.remember_workspace(&folder_text);
            self.prefs.save();
            self.refresh_workspace_projects();
        }
    }

    fn remember_workspace(&mut self, folder: &str) {
        self.prefs.recent_workspaces.retain(|item| item != folder);
        self.prefs.recent_workspaces.insert(0, folder.to_string());
        self.prefs.recent_workspaces.truncate(8);
    }

    fn workspace_window(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.workspace_open {
            return;
        }
        let mut close = false;
        let mut cancel_scan = false;
        let scanning = self.workspace_scan.is_some();
        let mut choose = false;
        let mut open_project: Option<PathBuf> = None;
        let mut open_data_project: Option<PathBuf> = None;
        let mut open_model: Option<(PathBuf, String)> = None;
        let mut import_data = false;
        let mut new_project_clicked = false;
        let mut install_sample: Option<String> = None;
        let mut recent_clicked: Option<String> = None;
        let mut docs_clicked = false;
        let mut faq_clicked = false;
        let (focus, enter) = modal_focus_nav(ctx, self.workspace_focus, WORKSPACE_FOCUS_ITEMS);
        let projects = self.workspace_projects.clone();
        let folder = self.prefs.workspace_folder.clone();
        let recent_workspaces = self.prefs.recent_workspaces.clone();
        let error = self.workspace_error.clone();
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("workspace_modal"),
            true,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(680.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Workspace"))
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let response = icon_button(ui, p, Icon::Close, tr("Close"));
                                draw_focus_ring(ui, p, &response, focus == 0);
                                if response.clicked() || (enter && focus == 0) {
                                    close = true;
                                }
                            });
                        });
                        ui.label(
                            RichText::new(
                                folder
                                    .clone()
                                    .unwrap_or_else(|| tr("No workspace folder selected").to_string()),
                            )
                            .size(12.0)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            let choose_response =
                                outlined_button(ui, p, tr("Choose workspace folder..."));
                            draw_focus_ring(ui, p, &choose_response, focus == 1);
                            if choose_response.clicked() || (enter && focus == 1) {
                                choose = true;
                            }
                            if outlined_button(ui, p, tr("New workspace...")).clicked() {
                                choose = true;
                            }
                            let new_project_response = tonal_button(ui, p, tr("New project"));
                            draw_focus_ring(ui, p, &new_project_response, focus == 2);
                            if new_project_response.clicked() || (enter && focus == 2) {
                                new_project_clicked = true;
                            }
                            let import_response =
                                outlined_button(ui, p, tr("Import data into workspace..."));
                            draw_focus_ring(ui, p, &import_response, focus == 3);
                            if import_response.clicked() || (enter && focus == 3) {
                                import_data = true;
                            }
                            let docs_response =
                                outlined_button(ui, p, tr("Documentation"));
                            draw_focus_ring(ui, p, &docs_response, focus == 4);
                            if docs_response.clicked() || (enter && focus == 4) {
                                docs_clicked = true;
                            }
                            let faq_response = outlined_button(ui, p, tr("FAQ"));
                            draw_focus_ring(ui, p, &faq_response, focus == 5);
                            if faq_response.clicked() || (enter && focus == 5) {
                                faq_clicked = true;
                            }
                        });
                        if !recent_workspaces.is_empty() {
                            ui.add_space(6.0);
                            field_label(ui, p, tr("Recent workspaces"));
                            ui.horizontal_wrapped(|ui| {
                                for recent in &recent_workspaces {
                                    if widgets::chip(
                                        ui,
                                        p,
                                        recent,
                                        folder.as_deref() == Some(recent.as_str()),
                                    )
                                    .clicked()
                                    {
                                        recent_clicked = Some(recent.clone());
                                    }
                                }
                            });
                        }
                        ui.add_space(8.0);
                        if let Some(error) = &error {
                            banner(ui, p, Tone::Error, error);
                        }
                        if scanning {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                if outlined_button(ui, p, tr("Cancel")).clicked() {
                                    cancel_scan = true;
                                }
                            });
                        }
                        if !scanning && folder.is_some() && projects.is_empty() && error.is_none() {
                            ui.label(
                                RichText::new(tr(
                                    "No Sembery projects found in this folder. Save a project.json inside the workspace folder to see it here.",
                                ))
                                .size(12.5)
                                .color(p.on_surface_variant),
                            );
                        }
                        ScrollArea::vertical()
                            .id_salt("workspace_projects_scroll")
                            .max_height(340.0)
                            .show(ui, |ui| {
                                for project in &projects {
                                    widgets::card(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(&project.name)
                                                        .size(14.0)
                                                        .strong()
                                                        .color(p.on_surface),
                                                );
                                                ui.label(
                                                    RichText::new(project.path.display().to_string())
                                                        .size(11.5)
                                                        .color(p.on_surface_variant),
                                                );
                                            });
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if tonal_button(
                                                        ui,
                                                        p,
                                                        tr("Open project"),
                                                    )
                                                    .clicked()
                                                    {
                                                        open_project =
                                                            Some(project.path.clone());
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(4.0);
                                        if project.data.trim().is_empty() {
                                            ui.label(
                                                RichText::new(format!("{}: {}", tr("Data"), tr("no data file")))
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                            );
                                        } else {
                                            let data_name = Path::new(&project.data)
                                                .file_name()
                                                .map(|name| name.to_string_lossy().to_string())
                                                .unwrap_or_else(|| project.data.clone());
                                            ui.horizontal(|ui| {
                                                let cases = project
                                                    .cases
                                                    .map(|count| format!(" [{count}]"))
                                                    .unwrap_or_default();
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {data_name}{cases}",
                                                        tr("Data")
                                                    ))
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                                );
                                                if outlined_button(ui, p, tr("Open data")).clicked()
                                                {
                                                    open_data_project =
                                                        Some(project.path.clone());
                                                }
                                            });
                                        }
                                        ui.label(
                                            RichText::new(tr("Models"))
                                                .size(11.5)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        for (index, model) in project.models.iter().enumerate() {
                                            ui.horizontal(|ui| {
                                                let suffix = if index == 0 {
                                                    format!(" ({})", tr("active"))
                                                } else {
                                                    String::new()
                                                };
                                                ui.label(
                                                    RichText::new(format!("{model}{suffix}"))
                                                        .size(12.0)
                                                        .color(p.on_surface),
                                                );
                                                if outlined_button(ui, p, tr("Open model"))
                                                    .clicked()
                                                {
                                                    open_model = Some((
                                                        project.path.clone(),
                                                        model.clone(),
                                                    ));
                                                }
                                            });
                                        }
                                    });
                                    ui.add_space(6.0);
                                }
                            });
                        ui.add_space(8.0);
                        widgets::card(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(tr("Sample projects"))
                                    .size(13.5)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.label(
                                RichText::new(tr(
                                    "Install a ready-made project into the workspace sample folder with one click.",
                                ))
                                .size(11.5)
                                .color(p.on_surface_variant),
                            );
                            for (slug, label, description) in [
                                (
                                    "corporate",
                                    "Corporate Reputation (PLS-SEM primer)",
                                    "Bundled example with data, model and saved results.",
                                ),
                                (
                                    "synthetic",
                                    "Synthetic two-construct demo",
                                    "Generated Likert-scale dataset with A -> B model.",
                                ),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(label)
                                                .size(12.5)
                                                .strong()
                                                .color(p.on_surface),
                                        );
                                        ui.label(
                                            RichText::new(description)
                                                .size(11.0)
                                                .color(p.on_surface_variant),
                                        );
                                    });
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            if outlined_button(ui, p, tr("Install sample"))
                                                .clicked()
                                            {
                                                install_sample = Some(slug.to_string());
                                            }
                                        },
                                    );
                                });
                            }
                        });
                    });
            },
        );
        if backdrop || close {
            if let Some(task) = self.workspace_scan.take() {
                task.cancel.store(true, Ordering::SeqCst);
            }
            self.workspace_open = false;
            self.workspace_focus = 1;
            return;
        }
        if cancel_scan {
            self.cancel_workspace_scan();
        }
        self.workspace_focus = focus;
        if choose {
            self.choose_workspace_folder();
        }
        if let Some(recent) = recent_clicked {
            self.prefs.workspace_folder = Some(recent.clone());
            self.remember_workspace(&recent);
            self.prefs.save();
            self.refresh_workspace_projects();
        }
        if new_project_clicked {
            self.workspace_open = false;
            self.new_project_dialog = Some(NameDialogDraft {
                name: String::new(),
                error: None,
            });
        }
        if let Some(kind) = install_sample {
            match install_sample_project(&kind, folder.as_deref().map(Path::new)) {
                Ok(path) => {
                    self.workspace_open = false;
                    self.open_workspace_project(path, Some(View::Overview), None);
                    self.status = Some((
                        Tone::Success,
                        format!("Installed sample project {kind} and opened it."),
                    ));
                }
                Err(error) => {
                    self.workspace_error = Some(format!("Could not install sample: {error}"));
                }
            }
        }
        if import_data {
            self.workspace_open = false;
            self.import_data_dialog();
        }
        if docs_clicked {
            open_url("https://github.com/berliandro/Sembery#readme");
        }
        if faq_clicked {
            open_url("https://github.com/berliandro/Sembery/issues");
        }
        if let Some(path) = open_project {
            self.open_workspace_project(path, None, None);
        }
        if let Some(path) = open_data_project {
            self.open_workspace_project(path, Some(View::Data), None);
        }
        if let Some((path, model)) = open_model {
            self.open_workspace_project(path, Some(View::Model), Some(model));
        }
    }

    fn open_settings(&mut self, category: SettingsCategory) {
        if self.close_confirm_open || self.save_conflict.is_some() {
            return;
        }
        self.shortcuts_open = false;
        self.graph_dialog_open = false;
        self.settings_category = category;
        self.reset_confirm = false;
        self.prefs_open = true;
    }

    fn zoom_by(&mut self, delta: f32) {
        let next = ((self.prefs.ui_scale + delta).clamp(0.75, 1.75) * 20.0).round() / 20.0;
        if (next - self.prefs.ui_scale).abs() < 1e-4 {
            return;
        }
        self.prefs.ui_scale = next;
        self.prefs.save();
        self.status = Some((
            Tone::Info,
            format!(
                "Interface zoom {:.0}% (Windows display scale {:.0}%).",
                next * 100.0,
                self.native_scale * 100.0
            ),
        ));
    }

    fn start_update_check(&mut self) {
        if self.update_snapshot().is_busy() {
            return;
        }
        self.auto_stage_started = None;
        self.pending_update_apply = None;
        update::check_async(env!("CARGO_PKG_VERSION"), Arc::clone(&self.update_state));
        diagnostics::log("update", "checking GitHub Releases");
    }

    fn start_update_install(&mut self) {
        let UpdateState::Available(info) = self.update_snapshot() else {
            return;
        };
        let version = info.version.clone();
        self.pending_update_apply = Some(version.clone());
        self.auto_stage_started = Some(version);
        diagnostics::log("update", &format!("starting update to v{}", info.version));
        update::stage_async(info, Arc::clone(&self.update_state));
    }

    fn apply_update_and_restart(&mut self, ctx: &egui::Context) {
        let UpdateState::Ready(info, staged_dir) = self.update_snapshot() else {
            return;
        };
        if self.dirty {
            if self.project_file.is_some() {
                self.save_project(false);
                if self.dirty || self.save_conflict.is_some() {
                    self.pending_update_apply = None;
                    self.status = Some((
                        Tone::Error,
                        tr("Save the project before restarting to update.").into(),
                    ));
                    return;
                }
            } else {
                self.pending_update_apply = None;
                self.status = Some((
                    Tone::Error,
                    tr("Save the project before restarting to update.").into(),
                ));
                return;
            }
        }
        match update::spawn_apply_helper(&staged_dir, &info.version, self.project_file.as_deref()) {
            Ok(()) => {
                self.pending_update_apply = None;
                if let Ok(mut guard) = self.update_state.lock() {
                    *guard = UpdateState::Applying(info.version.clone());
                }
                self.status = Some((
                    Tone::Info,
                    format!("Restarting to update to v{}…", info.version),
                ));
                self.allow_close = true;
                self.save_exit_state();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(error) => {
                self.pending_update_apply = None;
                diagnostics::log("update", &format!("could not start update helper: {error}"));
                self.status = Some((Tone::Error, error));
            }
        }
    }

    fn tick_update(&mut self, ctx: &egui::Context) {
        let state = self.update_snapshot();
        if state != self.last_update_seen {
            let previous = std::mem::replace(&mut self.last_update_seen, state.clone());
            match &state {
                UpdateState::Available(info) => {
                    diagnostics::log("update", &format!("update available: v{}", info.version));
                    self.prefs.last_update_check = Some(diagnostics::now_secs());
                    self.persist_preferences();
                }
                UpdateState::UpToDate => {
                    diagnostics::log("update", "up to date");
                    self.prefs.last_update_check = Some(diagnostics::now_secs());
                    self.persist_preferences();
                }
                UpdateState::Failed(error) => {
                    if previous == UpdateState::Checking {
                        self.prefs.last_update_check = Some(diagnostics::now_secs());
                        self.persist_preferences();
                        diagnostics::log("update", &format!("check failed: {error}"));
                    } else {
                        diagnostics::log("update", &format!("update failed: {error}"));
                    }
                }
                UpdateState::Downloading(version) => {
                    diagnostics::log("update", &format!("downloading v{version}"));
                }
                UpdateState::Verifying(version) => {
                    diagnostics::log("update", &format!("verifying SHA-256 for v{version}"));
                }
                UpdateState::Ready(info, _) => {
                    diagnostics::log("update", &format!("v{} verified and staged", info.version));
                }
                UpdateState::Applying(version) => {
                    diagnostics::log("update", &format!("applying v{version}"));
                }
                UpdateState::Checking | UpdateState::Idle => {}
            }
        }
        if let UpdateState::Available(info) = self.update_snapshot() {
            if self.prefs.auto_update
                && self.auto_stage_started.as_deref() != Some(info.version.as_str())
                && self.pending_update_apply.is_none()
            {
                self.auto_stage_started = Some(info.version.clone());
                diagnostics::log("update", &format!("auto-staging v{}", info.version));
                update::stage_async(info, Arc::clone(&self.update_state));
            }
        }
        if let UpdateState::Ready(info, _) = self.update_snapshot() {
            if self.pending_update_apply.as_deref() == Some(info.version.as_str()) {
                self.apply_update_and_restart(ctx);
                return;
            }
        }
        if self.prefs.auto_update && self.screenshot_path.is_none() {
            let state = self.update_snapshot();
            if !state.is_busy() && !matches!(state, UpdateState::Ready(..)) {
                let interval_seconds = u64::from(self.prefs.update_interval_hours.max(1)) * 3600;
                let stale = self.prefs.last_update_check.is_none_or(|stamp| {
                    diagnostics::now_secs().saturating_sub(stamp) >= interval_seconds
                });
                if stale {
                    self.start_update_check();
                }
            }
        }
    }

    fn update_snapshot(&self) -> UpdateState {
        self.update_state
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or(UpdateState::Idle)
    }

    fn window_title(&self) -> String {
        match &self.project {
            Some(project) => format!(
                "{}{} · Sembery",
                if self.dirty { "• " } else { "" },
                project.name
            ),
            None => "Sembery · PLS-SEM".to_string(),
        }
    }

    fn track_window_geometry(&mut self, ctx: &egui::Context) {
        if self.screenshot_path.is_some() || self.frame_count < 5 {
            return;
        }
        let (inner, outer, maximized, minimized, fullscreen) = ctx.input(|input| {
            let viewport = input.viewport();
            (
                viewport.inner_rect,
                viewport.outer_rect,
                viewport.maximized,
                viewport.minimized,
                viewport.fullscreen,
            )
        });
        let zoom = self.prefs.ui_scale.max(0.1);
        if let Some(value) = fullscreen {
            self.fullscreen = value;
        }
        let mut changed = false;
        let maxed = maximized.unwrap_or(false);
        let minned = minimized.unwrap_or(false);
        if !maxed && !minned {
            if let Some(rect) = inner {
                let size = [
                    (rect.width() * zoom).round(),
                    (rect.height() * zoom).round(),
                ];
                if size[0] >= 600.0 && size[1] >= 420.0 && self.prefs.window_size != Some(size) {
                    self.prefs.window_size = Some(size);
                    changed = true;
                }
            }
            if let Some(rect) = outer {
                let position = [(rect.min.x * zoom).round(), (rect.min.y * zoom).round()];
                if self.prefs.window_position != Some(position) {
                    self.prefs.window_position = Some(position);
                    changed = true;
                }
            }
        }
        if let Some(value) = maximized {
            if !fullscreen.unwrap_or(false) && self.prefs.window_maximized != value {
                self.prefs.window_maximized = value;
                changed = true;
            }
        }
        if changed {
            self.geometry_dirty = true;
            if let Some(applied) = self.applied_prefs.as_mut() {
                applied.window_size = self.prefs.window_size;
                applied.window_position = self.prefs.window_position;
                applied.window_maximized = self.prefs.window_maximized;
            }
        }
        if self.geometry_dirty
            && self
                .last_geometry_save
                .is_none_or(|at| at.elapsed().as_millis() >= 800)
        {
            self.geometry_dirty = false;
            self.last_geometry_save = Some(Instant::now());
            self.prefs.save();
        }
    }

    fn save_exit_state(&mut self) {
        if self.screenshot_path.is_some() {
            return;
        }
        self.prefs = self.prefs.clone().sanitized();
        self.prefs.save();
        diagnostics::log("app", "window closing; preferences saved");
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if self.screenshot_path.is_some() || self.allow_close {
            return;
        }
        let close_requested = ctx.input(|input| input.viewport().close_requested());
        if !close_requested {
            return;
        }
        if self.dirty || self.close_confirm_open {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.close_confirm_open {
                self.close_confirm_action = PendingCloseAction::Quit;
                self.close_confirm_open = true;
                self.prefs_open = false;
                self.shortcuts_open = false;
                self.graph_dialog_open = false;
                self.recovery_open = false;
            }
            return;
        }
        self.save_exit_state();
    }

    fn invalidate_data_caches(&mut self) {
        self.data_revision = self.data_revision.wrapping_add(1);
        self.data_rows_cache = None;
        self.data_width_cache = None;
    }

    fn clear_document_state(&mut self) {
        self.project = None;
        self.dataset = None;
        self.project_file = None;
        self.project_path_input.clear();
        self.project_dir = None;
        self.results.clear();
        self.pls_result = None;
        self.results_file.clear();
        self.results_section = 0;
        self.view = View::Overview;
        self.selected_construct = None;
        self.selected_set.clear();
        self.selected_path = None;
        self.add_path_mode = false;
        self.connect_from = None;
        self.rename_buffer.clear();
        self.rename_focus = false;
        self.new_construct_name.clear();
        self.indicator_filter.clear();
        self.indicator_construct_name.clear();
        self.selected_indicators.clear();
        self.canvas_view.fit();
        self.show_indicators = true;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.data_page = 0;
        self.data_filter.clear();
        self.data_selected_rows.clear();
        self.data_row_anchor = None;
        self.data_context_column = None;
        self.hidden_columns.clear();
        self.data_summary_column.clear();
        self.data_sort_column.clear();
        self.data_sort_asc = true;
        self.data_group_source.clear();
        self.generated_group_column = None;
        self.data_group_count = 2;
        self.form = AnalysisForm::default();
        self.form_error = None;
        self.report_message = None;
        self.overview_pls_settings_open = false;
        self.graph_dialog_open = false;
        self.graph_override_background = false;
        self.save_conflict = None;
        self.loaded_stamp = None;
        self.dirty = false;
        self.model_dirty = false;
        self.dirty_since = None;
        self.last_autosave = None;
        self.auto_recalculate = false;
        self.recovery_file = None;
        self.close_confirm_open = false;
        self.close_confirm_action = PendingCloseAction::Quit;
        self.invalidate_data_caches();
    }

    fn unload_project(&mut self) {
        self.clear_document_state();
        self.status = Some((
            Tone::Info,
            "Project closed. Open a recent project or choose another file.".into(),
        ));
    }

    fn request_close_project(&mut self) {
        if self.project.is_none() {
            return;
        }
        if self.dirty {
            self.close_confirm_action = PendingCloseAction::CloseProject;
            self.begin_close_confirm();
        } else {
            self.unload_project();
        }
    }

    fn request_open_project(&mut self, path: PathBuf) {
        if self.project.is_some() && self.dirty {
            self.close_confirm_action = PendingCloseAction::OpenProject(path);
            self.begin_close_confirm();
        } else {
            self.begin_project_load(path, ProjectLoadRequest::default());
        }
    }

    fn request_import_data(&mut self, path: PathBuf) {
        let empty_project = self
            .project
            .as_ref()
            .is_some_and(|project| project.data.trim().is_empty());
        if self.project.is_some() && self.dirty && !empty_project {
            self.close_confirm_action = PendingCloseAction::ImportData(path);
            self.begin_close_confirm();
        } else {
            self.open_data_setup(path, false);
        }
    }

    fn open_data_setup(&mut self, path: PathBuf, for_current: bool) {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let is_text = matches!(extension.as_str(), "csv" | "txt" | "tsv");
        let delimiter_choice = if for_current {
            match self
                .project
                .as_ref()
                .map(|project| project.delimiter.clone())
                .unwrap_or_default()
                .as_str()
            {
                ";" => ";".to_string(),
                "," => ",".to_string(),
                "\t" => "tab".to_string(),
                _ => "auto".to_string(),
            }
        } else if is_text {
            match detect_delimiter(&path).ok() {
                Some(b';') => ";".to_string(),
                Some(b',') => ",".to_string(),
                Some(b'\t') => "tab".to_string(),
                _ => "auto".to_string(),
            }
        } else {
            "auto".to_string()
        };
        let (missing_strategy, missing_marker, decimal_choice, escape_choice, encoding_choice) =
            if for_current {
                let project = self.project.as_ref();
                (
                    project
                        .map(|project| project.missing_strategy)
                        .unwrap_or(MissingStrategy::MeanReplacement),
                    project
                        .map(|project| project.missing_marker.clone())
                        .unwrap_or_default(),
                    project
                        .map(|project| project.decimal_separator.clone())
                        .unwrap_or_default(),
                    project
                        .map(|project| project.escape_character.clone())
                        .unwrap_or_default(),
                    project
                        .map(|project| project.encoding.clone())
                        .filter(|encoding| !encoding.trim().is_empty())
                        .unwrap_or_else(|| "utf-8".to_string()),
                )
            } else {
                (
                    MissingStrategy::MeanReplacement,
                    String::new(),
                    String::new(),
                    String::new(),
                    "utf-8".to_string(),
                )
            };
        let mut state = DataSetupState {
            path,
            for_current,
            delimiter_choice,
            escape_choice,
            encoding_choice,
            missing_strategy,
            missing_marker,
            decimal_choice,
            columns: Vec::new(),
            cases: 0,
            missing_total: 0,
            bulk_scale_type: ScaleType::Metric,
            bulk_min: String::new(),
            bulk_max: String::new(),
            error: None,
            refresh: false,
        };
        if let Err(error) = state.sync_preview() {
            state.error = Some(error.to_string());
        }
        if for_current {
            if let Some(project) = self.project.as_ref() {
                for row in &mut state.columns {
                    let original = row.original.clone();
                    let previously_removed = project.removed_columns.contains(&original);
                    if previously_removed {
                        row.include = false;
                    }
                    let display = project
                        .column_renames
                        .get(&original)
                        .cloned()
                        .unwrap_or_else(|| original.clone());
                    row.current_name = display.clone();
                    row.name_draft = display.clone();
                    if let Some(settings) = project.indicator_settings.get(&display) {
                        row.scale_type = settings.scale_type;
                        if let Some(value) = settings.scale_min {
                            row.scale_min = trim_bound(value);
                        }
                        if let Some(value) = settings.scale_max {
                            row.scale_max = trim_bound(value);
                        }
                    }
                }
            }
        }
        self.prefs_open = false;
        self.shortcuts_open = false;
        self.graph_dialog_open = false;
        self.recovery_open = false;
        self.data_setup = Some(state);
    }

    fn fail_data_setup(&mut self, mut state: DataSetupState, message: String) {
        state.error = Some(message);
        state.refresh = false;
        self.data_setup = Some(state);
    }

    fn apply_data_setup(&mut self) {
        let Some(state) = self.data_setup.take() else {
            return;
        };
        let options = state.import_options();
        let raw_dataset = match read_data_with_options(&state.path, &options) {
            Ok(dataset) => dataset,
            Err(error) => {
                self.fail_data_setup(state, error.to_string());
                return;
            }
        };
        // Validate the per-indicator table before touching the project.
        let mut final_names: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        let mut settings_by_final: std::collections::BTreeMap<String, IndicatorSettings> =
            std::collections::BTreeMap::new();
        let validation: std::result::Result<(), String> = (|| {
            for row in &state.columns {
                if !row.include {
                    continue;
                }
                let name = row.name_draft.trim().to_string();
                if name.is_empty() {
                    return Err(format!(
                        "Indicator {} needs a name before importing.",
                        row.original
                    ));
                }
                if settings_by_final.contains_key(&name) {
                    return Err(format!("Indicator name {name} is used more than once."));
                }
                let min = parse_bound(&row.scale_min)
                    .map_err(|()| format!("Scale min for {name} must be a number or blank."))?;
                let max = parse_bound(&row.scale_max)
                    .map_err(|()| format!("Scale max for {name} must be a number or blank."))?;
                final_names.insert(row.original.clone(), name.clone());
                settings_by_final.insert(
                    name.clone(),
                    IndicatorSettings::new(row.scale_type, min, max),
                );
            }
            Ok(())
        })();
        if let Err(message) = validation {
            self.fail_data_setup(state, message);
            return;
        }
        let delimiter = match state.delimiter_choice.as_str() {
            ";" => ";".to_string(),
            "," => ",".to_string(),
            "tab" => "\t".to_string(),
            _ => ";".to_string(),
        };
        let encoding = TextEncoding::parse(&state.encoding_choice)
            .unwrap_or_default()
            .slug()
            .to_string();
        if !state.for_current {
            let empty_project_name = self
                .project
                .as_ref()
                .filter(|project| project.data.trim().is_empty())
                .map(|project| (project.name.clone(), project.model.name.clone()));
            let project_name = self
                .pending_project_name
                .take()
                .or_else(|| empty_project_name.as_ref().map(|(name, _)| name.clone()))
                .unwrap_or_else(|| {
                    state
                        .path
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                        .unwrap_or("Imported dataset")
                        .to_string()
                });
            let absolute =
                std::fs::canonicalize(&state.path).unwrap_or_else(|_| state.path.clone());
            let spec = ModelSpec {
                name: empty_project_name
                    .map(|(_, model_name)| model_name)
                    .unwrap_or_else(|| format!("{project_name} model")),
                constructs: Vec::new(),
                paths: Vec::new(),
            };
            let mut project =
                Project::new(project_name.clone(), absolute.display().to_string(), spec);
            let mut kept_columns = Vec::new();
            let mut kept_indices = Vec::new();
            let mut persisted_renames = std::collections::BTreeMap::new();
            let mut removed_columns = Vec::new();
            let mut kept_settings = std::collections::BTreeMap::new();
            for (index, original) in raw_dataset.columns.iter().enumerate() {
                if let Some(final_name) = final_names.get(original) {
                    if final_name != original {
                        persisted_renames.insert(original.clone(), final_name.clone());
                    }
                    kept_columns.push(final_name.clone());
                    kept_indices.push(index);
                    if let Some(settings) = settings_by_final.get(final_name) {
                        kept_settings.insert(final_name.clone(), settings.clone());
                    }
                } else {
                    removed_columns.push(original.clone());
                }
            }
            let rows: Vec<Vec<f64>> = raw_dataset
                .rows
                .iter()
                .map(|row| kept_indices.iter().map(|&index| row[index]).collect())
                .collect();
            let working = match Dataset::new(kept_columns, rows) {
                Ok(dataset) => dataset,
                Err(error) => {
                    self.fail_data_setup(state, error.to_string());
                    return;
                }
            };
            project.data = absolute.display().to_string();
            project.delimiter = delimiter;
            project.missing_strategy = state.missing_strategy;
            project.missing_marker = state.missing_marker.clone();
            project.decimal_separator = state.decimal_choice.clone();
            project.escape_character = state.escape_choice.clone();
            project.encoding = encoding;
            project.column_renames = persisted_renames;
            project.removed_columns = removed_columns;
            project.indicator_settings = kept_settings;
            let parent = state.path.parent().unwrap_or_else(|| Path::new("."));
            sweep_staging_dir(parent);
            self.project_dir = Some(parent.to_path_buf());
            self.project_file = None;
            self.project_path_input.clear();
            self.results.clear();
            self.pls_result = None;
            self.results_file.clear();
            self.results_section = 0;
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.data_page = 0;
            self.data_tab = DataTab::Indicators;
            self.selected_construct = None;
            self.selected_set.clear();
            self.selected_path = None;
            self.rename_buffer.clear();
            self.rename_focus = false;
            self.new_construct_name.clear();
            self.indicator_filter.clear();
            self.indicator_construct_name.clear();
            self.selected_indicators.clear();
            self.add_path_mode = false;
            self.connect_from = None;
            self.canvas_view.fit();
            self.data_summary_column.clear();
            self.data_sort_column.clear();
            self.data_filter.clear();
            self.data_selected_rows.clear();
            self.data_row_anchor = None;
            self.data_context_column = None;
            self.hidden_columns.clear();
            self.form = AnalysisForm::default();
            self.form_error = None;
            self.report_message = None;
            let observations = working.n_obs();
            let columns = working.n_vars();
            self.dataset = Some(working);
            self.project = Some(project);
            self.generated_group_column = None;
            self.loaded_stamp = None;
            self.save_conflict = None;
            self.recovery_file = None;
            self.last_autosave = None;
            self.invalidate_data_caches();
            self.init_form_defaults();
            self.dirty = true;
            self.dirty_since = Some(Instant::now());
            self.status = Some((
                Tone::Success,
                format!(
                    "Imported {project_name}: {observations} observations, {columns} columns. Next: build the model in Model, then Calculate."
                ),
            ));
            self.view = View::Data;
            return;
        }

        // Revisiting data setup for the current project: apply renames/removals,
        // block removing indicators used by a construct, and persist scales.
        let outcome = match self.project.as_mut() {
            Some(project) => apply_revisit_setup(
                project,
                &raw_dataset,
                &state,
                &settings_by_final,
                delimiter,
                encoding,
            ),
            None => Err("No project is open.".to_string()),
        };
        let (working, removed_current) = match outcome {
            Ok(value) => value,
            Err(message) => {
                self.fail_data_setup(state, message);
                return;
            }
        };
        let observations = working.n_obs();
        let columns = working.n_vars();
        self.dataset = Some(working);
        self.data_page = 0;
        self.data_filter.clear();
        self.data_selected_rows.clear();
        self.data_row_anchor = None;
        self.data_sort_column.clear();
        self.data_summary_column.clear();
        self.hidden_columns
            .retain(|name| !removed_current.contains(name));
        self.selected_indicators.clear();
        self.invalidate_data_caches();
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!("Updated data setup: {observations} observations, {columns} columns."),
        ));
    }

    pub(crate) fn open_current_data_setup(&mut self) {
        if let Some(project) = self.project.as_ref() {
            if let Some(dir) = self.project_dir.as_ref() {
                let data_path = project.data_path(&dir.join("project.json"));
                let path = if data_path.exists() {
                    data_path
                } else {
                    PathBuf::from(&project.data)
                };
                self.open_data_setup(path, true);
            }
        }
    }

    pub(crate) fn paste_data_from_clipboard(&mut self) {
        let text = match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_text()) {
            Ok(text) => text,
            Err(error) => {
                self.status = Some((
                    Tone::Error,
                    format!("Could not read the clipboard: {error}"),
                ));
                return;
            }
        };
        if let Err(error) = read_delimited_text(&text, None, MissingStrategy::MeanReplacement) {
            self.status = Some((
                Tone::Error,
                format!("Clipboard data could not be parsed: {error}"),
            ));
            return;
        }
        let dir = Preferences::config_dir().join("pasted");
        if let Err(error) = std::fs::create_dir_all(&dir) {
            self.status = Some((
                Tone::Error,
                format!("Could not prepare pasted data file: {error}"),
            ));
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = dir.join(format!("pasted_{stamp}.csv"));
        if let Err(error) = std::fs::write(&path, text.as_bytes()) {
            self.status = Some((Tone::Error, format!("Could not save pasted data: {error}")));
            return;
        }
        self.open_data_setup(path, false);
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
            self.request_import_data(path);
        }
    }

    pub(crate) fn import_data_file(&mut self, path: PathBuf) {
        self.open_data_setup(path, false);
    }

    fn begin_close_confirm(&mut self) {
        self.close_confirm_open = true;
        self.prefs_open = false;
        self.shortcuts_open = false;
        self.graph_dialog_open = false;
        self.recovery_open = false;
    }

    fn finish_close_action(&mut self, action: PendingCloseAction, ctx: &egui::Context) {
        match action {
            PendingCloseAction::Quit => {
                if let Some(path) = self.recovery_file.take() {
                    recovery::remove_snapshot(&path);
                }
                self.allow_close = true;
                self.save_exit_state();
                diagnostics::log("app", "closing after confirming unsaved changes");
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            PendingCloseAction::CloseProject => {
                self.unload_project();
            }
            PendingCloseAction::OpenProject(path) => {
                self.begin_project_load(path, ProjectLoadRequest::default());
            }
            PendingCloseAction::ImportData(path) => {
                self.import_data_file(path);
            }
        }
    }

    pub(crate) fn is_ready(&self) -> bool {
        self.project.is_some() && self.dataset.is_some()
    }

    fn load_project(&mut self, path: PathBuf) {
        match Project::load(&path) {
            Ok((project, dataset)) => {
                self.apply_loaded_project(
                    path,
                    project,
                    dataset,
                    ProjectLoadRequest::default(),
                    None,
                );
            }
            Err(error) => {
                diagnostics::log(
                    "file",
                    &format!("failed to open {}: {error}", path.display()),
                );
                self.status = Some((
                    Tone::Error,
                    format!("Could not load project: {error}. Check the path and its data file."),
                ));
            }
        }
    }

    fn begin_project_load(&mut self, path: PathBuf, request: ProjectLoadRequest) {
        if let Some(previous) = self.project_load.take() {
            previous.cancel.store(true, Ordering::SeqCst);
        }
        self.project_load = Some(spawn_project_load(
            path,
            request,
            Arc::new(AtomicBool::new(false)),
        ));
    }

    fn poll_project_load(&mut self, ctx: &egui::Context) {
        let Some(task) = self.project_load.as_ref() else {
            return;
        };
        match task.receiver.try_recv() {
            Ok(Ok(bundle)) => {
                let task = self.project_load.take().expect("project load task");
                self.apply_loaded_project(
                    task.path,
                    bundle.project,
                    bundle.dataset,
                    task.request,
                    Some((bundle.results, bundle.pls_result)),
                );
            }
            Ok(Err(error)) => {
                let task = self.project_load.take().expect("project load task");
                diagnostics::log(
                    "file",
                    &format!("failed to open {}: {error}", task.path.display()),
                );
                self.status = Some((
                    Tone::Error,
                    format!("Could not load project: {error}. Check the path and its data file."),
                ));
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let task = self.project_load.take().expect("project load task");
                diagnostics::log(
                    "file",
                    &format!("project loader stopped: {}", task.path.display()),
                );
                self.status = Some((
                    Tone::Error,
                    format!(
                        "Could not load project: {}. Check the path and its data file.",
                        task.path.display()
                    ),
                ));
            }
        }
    }

    fn cancel_project_load(&mut self) {
        if let Some(task) = self.project_load.take() {
            task.cancel.store(true, Ordering::SeqCst);
            diagnostics::log(
                "file",
                &format!("project load cancelled: {}", task.path.display()),
            );
            self.status = Some((Tone::Info, "Project load cancelled.".into()));
        }
    }

    fn poll_workspace_scan(&mut self, ctx: &egui::Context) {
        let Some(task) = self.workspace_scan.as_ref() else {
            return;
        };
        match task.receiver.try_recv() {
            Ok(Ok(projects)) => {
                let task = self.workspace_scan.take().expect("workspace scan task");
                if self.prefs.workspace_folder.as_deref() == Some(task.folder.as_str()) {
                    self.workspace_projects = projects;
                    self.workspace_error = None;
                }
            }
            Ok(Err(pls_core::PlsError::Cancelled)) => {
                let task = self.workspace_scan.take().expect("workspace scan task");
                diagnostics::log(
                    "file",
                    &format!("workspace scan cancelled: {}", task.folder),
                );
                self.workspace_projects.clear();
            }
            Ok(Err(error)) => {
                let task = self.workspace_scan.take().expect("workspace scan task");
                diagnostics::log(
                    "file",
                    &format!("workspace scan failed: {}: {error}", task.folder),
                );
                self.workspace_error = Some(format!("Workspace scan failed: {error}"));
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let task = self.workspace_scan.take().expect("workspace scan task");
                diagnostics::log(
                    "file",
                    &format!("workspace scanner stopped: {}", task.folder),
                );
                self.workspace_error = Some("Workspace scan stopped unexpectedly.".into());
            }
        }
    }

    fn cancel_workspace_scan(&mut self) {
        if let Some(task) = self.workspace_scan.take() {
            task.cancel.store(true, Ordering::SeqCst);
            diagnostics::log(
                "file",
                &format!("workspace scan cancelled: {}", task.folder),
            );
            self.status = Some((Tone::Info, "Workspace scan cancelled.".into()));
        }
    }

    fn poll_recovery_scan(&mut self, ctx: &egui::Context) {
        let Some(task) = self.recovery_scan.as_ref() else {
            return;
        };
        match task.receiver.try_recv() {
            Ok(Ok(entries)) => {
                let _task = self.recovery_scan.take().expect("recovery scan task");
                self.recovery_entries = entries;
                self.recovery_open = !self.recovery_entries.is_empty();
            }
            Ok(Err(error)) => {
                let _task = self.recovery_scan.take().expect("recovery scan task");
                diagnostics::log("file", &format!("recovery draft scan stopped: {error}"));
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let _task = self.recovery_scan.take().expect("recovery scan task");
                diagnostics::log("file", "recovery draft scanner stopped unexpectedly");
            }
        }
    }

    fn poll_recovery_load(&mut self, ctx: &egui::Context) {
        let Some(task) = self.recovery_load.as_ref() else {
            return;
        };
        match task.receiver.try_recv() {
            Ok(Ok(bundle)) => {
                let _task = self.recovery_load.take().expect("recovery load task");
                self.apply_recovered_entry(bundle);
            }
            Ok(Err(error)) => {
                let task = self.recovery_load.take().expect("recovery load task");
                diagnostics::log(
                    "file",
                    &format!(
                        "failed to recover draft {}: {error}",
                        task.entry_path.display()
                    ),
                );
                self.status = Some((
                    Tone::Error,
                    format!("Could not recover that draft: {error}"),
                ));
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint();
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let task = self.recovery_load.take().expect("recovery load task");
                diagnostics::log(
                    "file",
                    &format!("recovery loader stopped: {}", task.entry_path.display()),
                );
                self.status = Some((
                    Tone::Error,
                    "Could not recover that draft: recovery loader stopped.".into(),
                ));
            }
        }
    }

    fn cancel_recovery_load(&mut self) {
        if let Some(task) = self.recovery_load.take() {
            task.cancel.store(true, Ordering::SeqCst);
            diagnostics::log(
                "file",
                &format!("recovery load cancelled: {}", task.entry_path.display()),
            );
            self.status = Some((Tone::Info, "Recovery cancelled.".into()));
        }
    }

    fn apply_loaded_project(
        &mut self,
        path: PathBuf,
        project: Project,
        dataset: Dataset,
        request: ProjectLoadRequest,
        preloaded_results: Option<(BTreeMap<String, Value>, Option<PlsResult>)>,
    ) {
        let stamp = file_stamp(&path);
        let dir = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        sweep_staging_dir(&dir);
        let (results, pls_result) =
            preloaded_results.unwrap_or_else(|| (load_results(&dir), load_pls_result(&dir)));
        self.results = results;
        self.pls_result = pls_result;
        self.results_file = if self.results.contains_key("results.json") {
            "results.json".to_string()
        } else {
            self.results.keys().next().cloned().unwrap_or_default()
        };
        diagnostics::log(
            "file",
            &format!(
                "opened {} ({} observations, {} variables)",
                path.display(),
                dataset.n_obs(),
                dataset.n_vars()
            ),
        );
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
        self.data_selected_rows.clear();
        self.data_row_anchor = None;
        self.data_context_column = None;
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
        self.recovery_file = None;
        self.invalidate_data_caches();
        if let Some(path) = self.project_file.clone() {
            self.remember_recent(&path);
        }
        if request.from_workspace {
            if let Some(name) = request.model {
                if self
                    .project
                    .as_mut()
                    .is_some_and(|project| project.switch_model(&name))
                {
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.selected_path = None;
                    self.selected_indicator = None;
                    self.canvas_view.fit();
                }
            }
            if let Some(view) = request.view {
                self.view = view;
            }
            self.workspace_open = false;
        }
        if request.reload_status {
            self.status = Some((Tone::Info, tr("Reloaded project from disk.").into()));
        }
    }

    fn project_load_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(task) = self.project_load.as_ref() else {
            return;
        };
        let path = task.path.display().to_string();
        let mut cancel_clicked = false;
        let (_, _) = widgets::animated_modal(
            ctx,
            Id::unique("project_load_modal"),
            true,
            p,
            150,
            false,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(460.0);
                        ui.label(
                            RichText::new(tr("Open project"))
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(6.0);
                        ui.label(RichText::new(&path).size(12.5).color(p.on_surface_variant));
                        ui.add_space(12.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                cancel_clicked = true;
                            }
                        });
                    });
            },
        );
        if cancel_clicked || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.cancel_project_load();
        }
    }

    fn recovery_load_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(task) = self.recovery_load.as_ref() else {
            return;
        };
        let label = task.label.clone();
        let path = task.entry_path.display().to_string();
        let mut cancel_clicked = false;
        let (_, _) = widgets::animated_modal(
            ctx,
            Id::unique("recovery_load_modal"),
            true,
            p,
            150,
            false,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(460.0);
                        ui.label(
                            RichText::new(tr("Recover unsaved work"))
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(RichText::new(&label).size(12.5).color(p.on_surface_variant));
                        });
                        ui.label(RichText::new(&path).size(12.5).color(p.on_surface_variant));
                        ui.add_space(12.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                cancel_clicked = true;
                            }
                        });
                    });
            },
        );
        if cancel_clicked || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.cancel_recovery_load();
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Sembery project", &["json"])
            .pick_file()
        {
            self.request_open_project(path);
        }
    }

    /// Explicit Save / Save As. Writes the real project file atomically,
    /// clears the unsaved flag and removes any recovery draft for it.
    fn save_project(&mut self, save_as: bool) -> bool {
        if self.project.is_none() {
            self.status = Some((Tone::Error, "Open a project before saving.".into()));
            return false;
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
            return false;
        };
        if !save_as {
            if let (Some(loaded), Some(now)) = (self.loaded_stamp, file_stamp(&path)) {
                if loaded != now {
                    self.save_conflict = Some(path);
                    return false;
                }
            }
        }
        let previous_file = self.project_file.clone();
        let result = match self.project.as_ref() {
            Some(project) => project.save(&path),
            None => return false,
        };
        match result {
            Ok(()) => {
                self.project_file = Some(path.clone());
                self.project_path_input = path.display().to_string();
                self.dirty = false;
                self.dirty_since = None;
                self.last_autosave = Some(Instant::now());
                self.loaded_stamp = file_stamp(&path);
                let old_draft = self.recovery_file.take();
                if let Some(project) = self.project.as_ref() {
                    let draft = recovery::snapshot_path(
                        &Preferences::config_dir(),
                        Some(&path),
                        project,
                        self.project_dir.as_deref(),
                    );
                    recovery::remove_snapshot(&draft);
                    if let Some(previous) = previous_file.as_deref() {
                        let previous_draft = recovery::snapshot_path(
                            &Preferences::config_dir(),
                            Some(previous),
                            project,
                            self.project_dir.as_deref(),
                        );
                        recovery::remove_snapshot(&previous_draft);
                    }
                }
                if let Some(old_draft) = old_draft {
                    recovery::remove_snapshot(&old_draft);
                }
                self.remember_recent(&path);
                self.status = Some((Tone::Success, format!("Saved {}.", path.display())));
                true
            }
            Err(error) => {
                diagnostics::log(
                    "file",
                    &format!("failed to save {}: {error}", path.display()),
                );
                self.status = Some((Tone::Error, format!("Could not save project: {error}")));
                false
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

    fn handle_dropped_file(&mut self, path: PathBuf) {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_lowercase();
        match extension.as_str() {
            "json" => self.request_open_project(path),
            "csv" | "txt" | "tsv" | "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" | "sav" | "zsav" => {
                self.request_import_data(path)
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
            let candidate = unique_construct_name(&project.model.constructs, &base);
            let offset = index as f32 * 26.0;
            let bounds = canvas::CanvasBounds::from_count_and_layout(
                project.model.constructs.len() + 1,
                &project.layout,
            );
            let raw_position = if let Some([x, y]) = at {
                [x + offset, y + offset]
            } else if let Some(original) = project.layout.get(&base).copied() {
                [original[0] + 36.0 + offset, original[1] + 36.0 + offset]
            } else {
                [LOGICAL_WIDTH / 2.0 + offset, LOGICAL_HEIGHT / 2.0 + offset]
            };
            let position = bounds.clamp_position(raw_position, false);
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
                    let event = match tone {
                        Tone::Success => SoundEvent::Success,
                        Tone::Info => SoundEvent::Notify,
                        Tone::Error => SoundEvent::Error,
                    };
                    sounds::play_event(event, true);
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

    /// Autosave writes a crash-recovery draft inside the app's config folder;
    /// it never touches the user's project file. Explicit Save remains the
    /// only action that overwrites the project.
    fn tick_autosave(&mut self, ctx: &egui::Context) {
        if !self.autosave_enabled || !self.dirty {
            return;
        }
        let Some(since) = self.dirty_since else {
            return;
        };
        let elapsed = since.elapsed();
        if elapsed.as_millis() < 1500 {
            // The canvas/UI can go idle after an edit; wake up once the draft
            // delay has passed so recovery autosave still fires.
            ctx.request_repaint_after(std::time::Duration::from_millis(
                (1500 - elapsed.as_millis()) as u64 + 15,
            ));
            return;
        }
        let Some(project) = self.project.clone() else {
            return;
        };
        let snapshot = recovery::RecoverySnapshot::new(
            project,
            self.project_file.as_deref(),
            self.project_dir.as_deref(),
        );
        let config_dir = Preferences::config_dir();
        match snapshot.write(&config_dir) {
            Ok(path) => {
                self.recovery_file = Some(path);
                self.last_autosave = Some(Instant::now());
                self.dirty_since = None;
            }
            Err(error) => {
                diagnostics::log("file", &format!("recovery draft failed: {error}"));
                self.dirty_since = Some(Instant::now());
                ctx.request_repaint_after(std::time::Duration::from_millis(1515));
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
            Ok(outputs) => self.commit_analysis_outputs(form, outputs),
            Err(error) => {
                diagnostics::log(
                    "analysis",
                    &format!("{} failed: {error}", form.kind.label()),
                );
                self.form_error = Some(error.clone());
                self.status = Some((
                    Tone::Error,
                    format!("{} failed: {error}", form.kind.label()),
                ));
                None
            }
        }
    }

    pub(crate) fn model_validation_errors(&self) -> Vec<String> {
        let (Some(project), Some(dataset)) = (self.project.as_ref(), self.dataset.as_ref()) else {
            return vec!["Open or import a project first.".to_string()];
        };
        crate::validation::validate_model(dataset, project)
            .into_iter()
            .filter(|problem| problem.severity == crate::validation::Severity::Error)
            .map(|problem| problem.message)
            .collect()
    }

    pub(crate) fn ensure_valid_model(&mut self) -> bool {
        let errors = self.model_validation_errors();
        let Some(message) = crate::validation::calculation_gate_message(&errors) else {
            return true;
        };
        self.status = Some((Tone::Error, message));
        self.view = View::Model;
        false
    }

    fn run_pls(&mut self) {
        let mut form = self.form.clone();
        form.kind = AnalysisKind::Pls;
        self.open_calculation_dialog(form);
    }

    pub(crate) fn run_bootstrap(&mut self) {
        let mut form = self.form.clone();
        form.kind = AnalysisKind::Bootstrap;
        if form.bootstrap_samples == 0 {
            form.bootstrap_samples = form.kind.default_bootstrap_samples();
        }
        self.open_calculation_dialog(form);
    }

    pub(crate) fn handle_canvas_actions(&mut self, actions: Vec<CanvasAction>) {
        for action in actions {
            match action {
                CanvasAction::EditComment(index) => {
                    self.selected_comment = Some(index);
                    self.status = Some((
                        Tone::Info,
                        "Comment selected; edit its text in the Inspector comments card.".into(),
                    ));
                }
                CanvasAction::ClearSelection => {
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.selected_path = None;
                    self.selected_indicator = None;
                    self.rename_focus = false;
                }
                CanvasAction::SelectConstruct(name, additive) => {
                    self.selected_indicator = None;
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
                CanvasAction::SelectConnected(name) => {
                    let Some(project) = self.project.as_ref() else {
                        continue;
                    };
                    let mut connected: Vec<String> = vec![name.clone()];
                    let mut stack = vec![name];
                    while let Some(current) = stack.pop() {
                        for path in &project.model.paths {
                            let neighbor = if path.from == current {
                                Some(&path.to)
                            } else if path.to == current {
                                Some(&path.from)
                            } else {
                                None
                            };
                            if let Some(neighbor) = neighbor {
                                if !connected.iter().any(|item| item == neighbor) {
                                    connected.push(neighbor.clone());
                                    stack.push(neighbor.clone());
                                }
                            }
                        }
                    }
                    let ordered: Vec<String> = project
                        .model
                        .constructs
                        .iter()
                        .filter(|construct| connected.contains(&construct.name))
                        .map(|construct| construct.name.clone())
                        .collect();
                    self.selected_set = ordered.clone();
                    self.selected_construct = ordered.first().cloned();
                    self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    self.selected_path = None;
                    self.rename_focus = false;
                    self.status = Some((
                        Tone::Info,
                        format!(
                            "Selected {} connected construct{}.",
                            ordered.len(),
                            if ordered.len() == 1 { "" } else { "s" }
                        ),
                    ));
                }
                CanvasAction::SelectPath(index) => {
                    self.selected_path = Some(index);
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.selected_indicator = None;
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
                CanvasAction::BoxSelect { names, additive } => {
                    if additive {
                        for name in names {
                            if !self.selected_set.iter().any(|item| item == &name) {
                                self.selected_set.push(name);
                            }
                        }
                        if self.selected_construct.is_none() {
                            self.selected_construct = self.selected_set.last().cloned();
                        }
                    } else {
                        self.selected_set = names;
                        self.selected_construct = self.selected_set.first().cloned();
                    }
                    self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                    self.selected_path = None;
                    self.rename_focus = false;
                    if self.selected_set.len() > 1 {
                        self.status = Some((
                            Tone::Info,
                            format!("Selected {} constructs.", self.selected_set.len()),
                        ));
                    }
                }
                CanvasAction::RenameRequest(name) => {
                    self.selected_construct = Some(name.clone());
                    self.selected_set = vec![name.clone()];
                    self.selected_path = None;
                    self.rename_buffer = name;
                    self.rename_focus = true;
                }
                CanvasAction::EditSettings(name) => {
                    self.open_latent_dialog(&name);
                }
                CanvasAction::SelectIndicator {
                    construct,
                    indicator,
                } => {
                    self.selected_indicator = Some((construct.clone(), indicator));
                    self.selected_construct = Some(construct.clone());
                    self.selected_set = vec![construct.clone()];
                    self.rename_buffer = construct;
                    self.selected_path = None;
                    self.rename_focus = false;
                }
                CanvasAction::DeleteIndicator {
                    construct,
                    indicator,
                } => {
                    let count = self
                        .project
                        .as_ref()
                        .and_then(|project| {
                            project
                                .model
                                .constructs
                                .iter()
                                .find(|item| item.name == construct)
                                .map(|item| item.indicators.len())
                        })
                        .unwrap_or(0);
                    if count <= 1 {
                        self.status = Some((
                            Tone::Error,
                            "A construct needs at least one indicator.".into(),
                        ));
                        continue;
                    }
                    self.push_undo();
                    if let Some(project) = self.project.as_mut() {
                        if let Some(item) = project
                            .model
                            .constructs
                            .iter_mut()
                            .find(|item| item.name == construct)
                        {
                            item.indicators.retain(|name| name != &indicator);
                        }
                    }
                    if self.selected_indicator.as_ref()
                        == Some(&(construct.clone(), indicator.clone()))
                    {
                        self.selected_indicator = None;
                    }
                    self.mark_dirty();
                    self.status = Some((
                        Tone::Success,
                        format!("Deleted indicator {indicator} from {construct}."),
                    ));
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
                CanvasAction::DeleteSelection => {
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
                CanvasAction::CopySelection => {
                    self.copy_selected();
                }
                CanvasAction::DuplicateConstructs { names, delta } => {
                    self.duplicate_constructs(&names, delta);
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
                CanvasAction::BeginConnect(name) => {
                    self.add_path_mode = true;
                    self.connect_from = Some(name);
                    self.selected_path = None;
                    self.status = Some((
                        Tone::Info,
                        "Path mode: click the target construct (Esc cancels).".into(),
                    ));
                }
                CanvasAction::CancelConnect => {
                    self.add_path_mode = false;
                    self.connect_from = None;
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

    pub(crate) fn duplicate_selection(&mut self) {
        let names: Vec<String> = if !self.selected_set.is_empty() {
            self.selected_set.clone()
        } else {
            self.selected_construct.clone().into_iter().collect()
        };
        if names.is_empty() {
            self.status = Some((Tone::Info, "Select a construct to duplicate.".into()));
            return;
        }
        self.duplicate_constructs(&names, [26.0, 26.0]);
    }

    fn duplicate_constructs(&mut self, names: &[String], delta: [f32; 2]) {
        let existing: Vec<ConstructSpec> = self
            .project
            .as_ref()
            .map(|project| project.model.constructs.clone())
            .unwrap_or_default();
        let sources: Vec<ConstructSpec> = names
            .iter()
            .filter_map(|name| {
                existing
                    .iter()
                    .find(|construct| &construct.name == name)
                    .cloned()
            })
            .collect();
        if sources.is_empty() {
            return;
        }
        self.push_undo();
        let Some(project) = self.project.as_mut() else {
            return;
        };
        let layout_snapshot = project.layout.clone();
        let mut created = Vec::new();
        for source in sources {
            let base = layout_snapshot
                .get(&source.name)
                .copied()
                .unwrap_or([LOGICAL_WIDTH / 2.0, LOGICAL_HEIGHT / 2.0]);
            let bounds = canvas::CanvasBounds::from_count_and_layout(
                project.model.constructs.len() + 1,
                &project.layout,
            );
            let position = bounds.clamp_position([base[0] + delta[0], base[1] + delta[1]], false);
            let candidate = unique_construct_name(&project.model.constructs, &source.name);
            let mut clone = source;
            clone.name = candidate.clone();
            project.model.constructs.push(clone);
            project.layout.insert(candidate.clone(), position);
            created.push(candidate);
        }
        if let Some(first) = created.first() {
            self.selected_construct = Some(first.clone());
            self.rename_buffer = first.clone();
        }
        self.selected_set = created.clone();
        self.selected_path = None;
        self.rename_focus = false;
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!(
                "Duplicated {} construct{}.",
                created.len(),
                if created.len() == 1 { "" } else { "s" }
            ),
        ));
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

    fn commit_analysis_outputs(
        &mut self,
        form: &AnalysisForm,
        outputs: Vec<(String, Value)>,
    ) -> Option<String> {
        if let Some(dir) = self.project_dir.clone() {
            if let Err(error) = save_outputs(&dir, &outputs) {
                self.status = Some((Tone::Error, format!("Could not save results: {error}")));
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

    pub(crate) fn open_calculation_dialog(&mut self, form: AnalysisForm) {
        if !self.is_ready() {
            self.status = Some((Tone::Error, "Open a project before calculating.".into()));
            return;
        }
        if !self.ensure_valid_model() {
            return;
        }
        let pls_options = self
            .project
            .as_ref()
            .map(|project| project.options.clone())
            .unwrap_or_default();
        let mut form = form;
        if form.kind == AnalysisKind::Bootstrap && form.bootstrap_samples == 0 {
            form.bootstrap_samples = form.kind.default_bootstrap_samples();
        }
        if form.kind == AnalysisKind::Ipma && form.target.trim().is_empty() {
            if let Some(project) = self.project.as_ref() {
                if let Some(first) = project.model.constructs.first() {
                    form.target = first.name.clone();
                }
            }
        }
        self.form = form.clone();
        self.form_error = None;
        self.prefs_open = false;
        self.shortcuts_open = false;
        self.data_setup = None;
        self.latent_dialog = None;
        self.graph_dialog_open = false;
        self.recovery_open = false;
        self.calc_dialog = Some(CalculationDialog {
            form,
            pls_options,
            tab: 0,
            focus: 0,
            open_report: true,
            more_info: false,
            running: false,
            started: None,
            progress: Vec::new(),
            percent: 0,
            receiver: None,
            cancel: Arc::new(AtomicBool::new(false)),
            error: None,
            done: false,
            output_files: Vec::new(),
        });
    }

    fn start_calculation(&mut self) {
        let Some(mut dialog) = self.calc_dialog.take() else {
            return;
        };
        if dialog.running {
            self.calc_dialog = Some(dialog);
            return;
        }
        if let Some(project) = self.project.as_mut() {
            project.options = dialog.pls_options.clone();
        }
        let Some(project) = self.project.clone() else {
            dialog.error = Some("Open a project before calculating.".into());
            self.calc_dialog = Some(dialog);
            return;
        };
        let Some(dataset) = self.dataset.clone() else {
            dialog.error = Some("The project has no dataset.".into());
            self.calc_dialog = Some(dialog);
            return;
        };
        let form = dialog.form.clone();
        dialog.running = true;
        dialog.done = false;
        dialog.error = None;
        dialog.started = Some(Instant::now());
        dialog.percent = 4;
        dialog.progress.clear();
        dialog.output_files.clear();
        dialog
            .progress
            .push(("Reading score matrix of complete data set".to_string(), 4));
        let cancel = Arc::new(AtomicBool::new(false));
        dialog.cancel = Arc::clone(&cancel);
        let (sender, receiver) = mpsc::channel();
        dialog.receiver = Some(receiver);
        let kind = form.kind;
        std::thread::spawn(move || {
            let phase = match kind {
                AnalysisKind::Pls => "Running PLS-SEM iterations (max 3000)",
                AnalysisKind::Bootstrap => "Running bootstrap samples",
                AnalysisKind::Ipma => "Importance-performance map analysis",
                AnalysisKind::Predict => "PLSpredict cross-validation",
                AnalysisKind::Cvpat => "CVPAT loss comparison",
                _ => "Running analysis",
            };
            let _ = sender.send(CalcMsg::Step(phase.to_string(), 25));
            let result = run_analysis_with_cancel(&project, &dataset, &form, &cancel);
            if !cancel.load(Ordering::Relaxed) {
                let _ = sender.send(CalcMsg::Step("Writing output files".to_string(), 95));
            }
            let _ = sender.send(CalcMsg::Done(result));
        });
        self.calc_dialog = Some(dialog);
    }

    fn stop_calculation(&mut self, ctx: &egui::Context) {
        if let Some(dialog) = self.calc_dialog.as_mut() {
            if dialog.running {
                dialog.cancel.store(true, Ordering::Relaxed);
                dialog.running = false;
                dialog.receiver = None;
                dialog.error = Some("Stopped calculation.".into());
                dialog
                    .progress
                    .push(("Stopped by user".to_string(), dialog.percent));
                self.status = Some((Tone::Info, "Calculation stopped.".into()));
                ctx.request_repaint();
            }
        }
    }

    fn poll_calculation(&mut self, ctx: &egui::Context) {
        let mut finished: Option<(AnalysisForm, CalcOutcome)> = None;
        if let Some(dialog) = self.calc_dialog.as_mut() {
            if dialog.running {
                ctx.request_repaint();
                let mut messages = Vec::new();
                if let Some(receiver) = dialog.receiver.as_ref() {
                    while let Ok(message) = receiver.try_recv() {
                        messages.push(message);
                    }
                }
                for message in messages {
                    match message {
                        CalcMsg::Step(label, percent) => {
                            dialog.progress.push((label, percent));
                            dialog.percent = percent;
                        }
                        CalcMsg::Done(result) => {
                            dialog.running = false;
                            dialog.done = true;
                            dialog.receiver = None;
                            dialog.percent = 100;
                            finished = Some((dialog.form.clone(), result));
                        }
                    }
                }
            }
        }
        let Some((form, result)) = finished else {
            return;
        };
        match result {
            Ok(outputs) => {
                let files: Vec<String> = outputs.iter().map(|(file, _)| file.clone()).collect();
                let primary = self.commit_analysis_outputs(&form, outputs);
                if let Some(dialog) = self.calc_dialog.as_mut() {
                    dialog.progress.push(("Complete results".to_string(), 100));
                    dialog.output_files = files;
                    dialog.percent = 100;
                }
                let open_report = self
                    .calc_dialog
                    .as_ref()
                    .is_some_and(|dialog| dialog.open_report);
                if open_report {
                    if let Some(file) = primary {
                        self.results_file = file;
                        self.results_section = 0;
                        self.results_target = None;
                    }
                    self.view = View::Results;
                    self.calc_dialog = None;
                }
            }
            Err(error) => {
                diagnostics::log(
                    "analysis",
                    &format!("{} failed: {error}", form.kind.label()),
                );
                self.form_error = Some(error.clone());
                self.status = Some((
                    Tone::Error,
                    format!("{} failed: {error}", form.kind.label()),
                ));
                if let Some(dialog) = self.calc_dialog.as_mut() {
                    dialog.running = false;
                    dialog.receiver = None;
                    dialog.error = Some(error.clone());
                    dialog
                        .progress
                        .push((format!("Failed: {error}"), dialog.percent));
                }
            }
        }
    }

    fn calculation_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut dialog) = self.calc_dialog.take() else {
            return;
        };
        let dialog_text_focused = ctx.text_edit_focused();
        let (tab_forward, tab_backward, enter_pressed) = ctx.input(|input| {
            (
                !dialog_text_focused && input.key_pressed(egui::Key::Tab) && !input.modifiers.shift,
                !dialog_text_focused && input.key_pressed(egui::Key::Tab) && input.modifiers.shift,
                !dialog_text_focused && input.key_pressed(egui::Key::Enter),
            )
        });
        if tab_forward || tab_backward {
            dialog.focus = cycle_dialog_focus(dialog.focus, tab_forward, 7);
        }
        let dialog_focus = dialog.focus;
        let focus_ring = |ui: &Ui, response: &egui::Response, index: usize| {
            if dialog_focus == index {
                ui.painter().rect_stroke(
                    response.rect.expand(2.0),
                    CornerRadius::same(8),
                    Stroke::new(1.5, p.primary),
                    egui::StrokeKind::Outside,
                );
            }
        };
        let activate = |index: usize| dialog_focus == index && enter_pressed;
        let constructs: Vec<String> = self
            .project
            .as_ref()
            .map(|project| {
                project
                    .model
                    .constructs
                    .iter()
                    .map(|construct| construct.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let data_path = self
            .project
            .as_ref()
            .map(|project| project.data.clone())
            .unwrap_or_default();
        let dataset_info = self
            .dataset
            .as_ref()
            .map(|dataset| {
                format!(
                    "{} observations · {} columns · missing treatment: {}",
                    dataset.n_obs(),
                    dataset.n_vars(),
                    self.project
                        .as_ref()
                        .map(|project| project.missing_strategy.label())
                        .unwrap_or("Mean replacement")
                )
            })
            .unwrap_or_else(|| "No dataset loaded".into());
        let mut ipma_rows: Vec<Vec<String>> = Vec::new();
        if dialog.form.kind == AnalysisKind::Ipma {
            if let (Some(project), Some(dataset)) = (self.project.as_ref(), self.dataset.as_ref()) {
                for construct in &project.model.constructs {
                    for indicator in &construct.indicators {
                        let Some(column) = dataset.column_index(indicator) else {
                            continue;
                        };
                        let values: Vec<f64> = dataset
                            .rows
                            .iter()
                            .map(|row| row[column])
                            .filter(|value| value.is_finite())
                            .collect();
                        let observed_min = values.iter().copied().reduce(f64::min);
                        let observed_max = values.iter().copied().reduce(f64::max);
                        let settings = project.indicator_settings.get(indicator);
                        let scale_min = settings
                            .and_then(|settings| settings.scale_min)
                            .or(observed_min);
                        let scale_max = settings
                            .and_then(|settings| settings.scale_max)
                            .or(observed_max);
                        let format_opt = |value: Option<f64>| {
                            value
                                .map(|value| format!("{value:.3}"))
                                .unwrap_or_else(|| "n/a".into())
                        };
                        ipma_rows.push(vec![
                            indicator.clone(),
                            format_opt(scale_min),
                            format_opt(scale_max),
                            format_opt(observed_min),
                            format_opt(observed_max),
                        ]);
                    }
                }
            }
        }
        let mut close = false;
        let mut start = false;
        let mut stop = false;
        let mut defaults = false;
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("calculation_modal"),
            true,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(620.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(dialog.form.kind.label())
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let response = icon_button(ui, p, Icon::Close, tr("Close"));
                                focus_ring(ui, &response, 5);
                                if response.clicked() || activate(5) {
                                    close = true;
                                }
                            });
                        });
                        ui.label(
                            RichText::new(dialog.form.kind.description())
                                .size(12.0)
                                .color(p.on_surface_variant),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (index, label) in
                                [(0_u8, tr("Setup")), (1, tr("Data")), (2, tr("Progress"))]
                            {
                                let response =
                                    widgets::chip(ui, p, label, dialog.tab == index);
                                focus_ring(ui, &response, index as usize);
                                if response.clicked() || activate(index as usize) {
                                    dialog.tab = index;
                                }
                            }
                            let more = outlined_button(ui, p, tr("More info"));
                            focus_ring(ui, &more, 3);
                            if more.clicked() || activate(3) {
                                dialog.more_info = !dialog.more_info;
                            }
                            let default_button = outlined_button(ui, p, tr("Default settings"));
                            focus_ring(ui, &default_button, 4);
                            if default_button.clicked() || activate(4) {
                                defaults = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.checkbox(&mut dialog.open_report, tr("Open report"));
                            });
                        });
                        if dialog.more_info {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    dialog.form.kind.label(),
                                    dialog.form.kind.description()
                                ))
                                .size(12.0)
                                .color(p.on_surface_variant),
                            );
                        }
                        ui.add_space(8.0);
                        match dialog.tab {
                            0 => match dialog.form.kind {
                                AnalysisKind::Pls => {
                                    field_label(ui, p, tr("Weighting scheme"));
                                    ui.horizontal_wrapped(|ui| {
                                        for (scheme, label) in [
                                            (WeightingScheme::Path, "Path (default)"),
                                            (WeightingScheme::Factor, "Factor"),
                                            (WeightingScheme::Pca, "PCA"),
                                        ] {
                                            if widgets::chip(
                                                ui,
                                                p,
                                                label,
                                                dialog.pls_options.weighting == scheme,
                                            )
                                            .clicked()
                                            {
                                                dialog.pls_options.weighting = scheme;
                                            }
                                        }
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Type of results"));
                                        ui.horizontal(|ui| {
                                            if widgets::chip(
                                                ui,
                                                p,
                                                "Standardized",
                                                dialog.pls_options.standardize,
                                            )
                                            .clicked()
                                            {
                                                dialog.pls_options.standardize = true;
                                            }
                                            if widgets::chip(
                                                ui,
                                                p,
                                                "Unstandardized",
                                                !dialog.pls_options.standardize,
                                            )
                                            .clicked()
                                            {
                                                dialog.pls_options.standardize = false;
                                            }
                                        });
                                        field_label(ui, p, tr("Initial weight"));
                                        ui.label(
                                            RichText::new("Default").size(12.5).color(p.on_surface),
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Convergence tolerance"));
                                        ui.add(
                                            egui::DragValue::new(&mut dialog.pls_options.tolerance)
                                                .range(1e-12..=1e-2)
                                                .speed(1e-8)
                                                .fixed_decimals(8),
                                        );
                                        field_label(ui, p, tr("Max iterations"));
                                        ui.add(
                                            egui::DragValue::new(
                                                &mut dialog.pls_options.max_iterations,
                                            )
                                            .range(10..=3000)
                                            .speed(10.0),
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Pairwise missing scores"));
                                        if widgets::chip(
                                            ui,
                                            p,
                                            "Zero-filled means",
                                            dialog.pls_options.pairwise_scores
                                                == PairwiseScoreHandling::ZeroFilledMeans,
                                        )
                                        .clicked()
                                        {
                                            dialog.pls_options.pairwise_scores =
                                                PairwiseScoreHandling::ZeroFilledMeans;
                                        }
                                        if widgets::chip(
                                            ui,
                                            p,
                                            "Available-case scores",
                                            dialog.pls_options.pairwise_scores
                                                == PairwiseScoreHandling::AvailableCaseScores,
                                        )
                                        .clicked()
                                        {
                                            dialog.pls_options.pairwise_scores =
                                                PairwiseScoreHandling::AvailableCaseScores;
                                        }
                                    });
                                }
                                AnalysisKind::Bootstrap => {
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, "Subsamples");
                                        ui.add(
                                            egui::DragValue::new(
                                                &mut dialog.form.bootstrap_samples,
                                            )
                                            .range(10..=100_000)
                                            .speed(100.0),
                                        );
                                        ui.checkbox(
                                            &mut dialog.form.parallel_processing,
                                            "Do parallel processing",
                                        );
                                        ui.checkbox(
                                            &mut dialog.form.complete_results,
                                            "Complete results (slower)",
                                        );
                                        ui.checkbox(
                                            &mut dialog.form.save_per_sample,
                                            "Save results per sample",
                                        );
                                    });
                                    ui.add_space(6.0);
                                    field_label(ui, p, tr("Confidence interval method"));
                                    ui.horizontal_wrapped(|ui| {
                                        for method in [
                                            pls_core::resample::ConfidenceMethod::Percentile,
                                            pls_core::resample::ConfidenceMethod::BiasCorrected,
                                            pls_core::resample::ConfidenceMethod::Bca,
                                            pls_core::resample::ConfidenceMethod::Studentized,
                                        ] {
                                            if widgets::chip(
                                                ui,
                                                p,
                                                method.label(),
                                                dialog.form.confidence_method == method,
                                            )
                                            .clicked()
                                            {
                                                dialog.form.confidence_method = method;
                                            }
                                        }
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Test type"));
                                        if widgets::chip(ui, p, "Two tailed", dialog.form.two_sided)
                                            .clicked()
                                        {
                                            dialog.form.two_sided = true;
                                        }
                                        if widgets::chip(
                                            ui,
                                            p,
                                            "One tailed",
                                            !dialog.form.two_sided,
                                        )
                                        .clicked()
                                        {
                                            dialog.form.two_sided = false;
                                        }
                                        field_label(ui, p, tr("Significance level"));
                                        let mut level = dialog.form.significance_level;
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut level)
                                                    .range(0.001..=0.2)
                                                    .speed(0.001)
                                                    .fixed_decimals(5),
                                            )
                                            .changed()
                                        {
                                            dialog.form.significance_level = level;
                                        }
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Random number generator"));
                                        if widgets::chip(
                                            ui,
                                            p,
                                            "Fixed seed",
                                            dialog.form.fixed_seed,
                                        )
                                        .clicked()
                                        {
                                            dialog.form.fixed_seed = true;
                                        }
                                        if widgets::chip(
                                            ui,
                                            p,
                                            "Random seed",
                                            !dialog.form.fixed_seed,
                                        )
                                        .clicked()
                                        {
                                            dialog.form.fixed_seed = false;
                                        }
                                        if dialog.form.fixed_seed {
                                            field_label(ui, p, "Seed");
                                            ui.add(
                                                egui::DragValue::new(&mut dialog.form.seed)
                                                    .speed(1.0),
                                            );
                                        }
                                    });
                                }
                                AnalysisKind::Predict | AnalysisKind::Cvpat => {
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, "Folds");
                                        ui.add(
                                            egui::DragValue::new(&mut dialog.form.folds)
                                                .range(2..=50),
                                        );
                                        field_label(ui, p, "Repetitions");
                                        ui.add(
                                            egui::DragValue::new(&mut dialog.form.repetitions)
                                                .range(1..=100),
                                        );
                                        field_label(ui, p, "Seed");
                                        ui.add(
                                            egui::DragValue::new(&mut dialog.form.seed).speed(1.0),
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Prediction type"));
                                        if widgets::chip(
                                            ui,
                                            p,
                                            tr("Earliest antecedents"),
                                            dialog.form.prediction_type
                                                == PredictionType::EarliestAntecedents,
                                        )
                                        .clicked()
                                        {
                                            dialog.form.prediction_type =
                                                PredictionType::EarliestAntecedents;
                                        }
                                        if widgets::chip(
                                            ui,
                                            p,
                                            tr("Direct antecedents"),
                                            dialog.form.prediction_type
                                                == PredictionType::DirectAntecedents,
                                        )
                                        .clicked()
                                        {
                                            dialog.form.prediction_type =
                                                PredictionType::DirectAntecedents;
                                        }
                                    });
                                }
                                AnalysisKind::Ipma => {
                                    ui.horizontal_wrapped(|ui| {
                                        field_label(ui, p, tr("Target construct"));
                                        egui::ComboBox::from_id_salt("calc_ipma_target")
                                            .selected_text(if dialog.form.target.is_empty() {
                                                constructs.first().cloned().unwrap_or_default()
                                            } else {
                                                dialog.form.target.clone()
                                            })
                                            .show_ui(ui, |ui| {
                                                for construct in &constructs {
                                                    if ui
                                                        .selectable_label(
                                                            dialog.form.target == *construct,
                                                            construct,
                                                        )
                                                        .clicked()
                                                    {
                                                        dialog.form.target = construct.clone();
                                                    }
                                                }
                                            });
                                        ui.checkbox(
                                            &mut dialog.form.use_scale,
                                            tr("Use theoretical min and max"),
                                        );
                                    });
                                    if dialog.form.use_scale {
                                        ui.horizontal(|ui| {
                                            field_label(ui, p, tr("Scale minimum"));
                                            ui.add(
                                                egui::TextEdit::singleline(
                                                    &mut dialog.form.scale_min,
                                                )
                                                .desired_width(80.0),
                                            );
                                            field_label(ui, p, tr("Scale maximum"));
                                            ui.add(
                                                egui::TextEdit::singleline(
                                                    &mut dialog.form.scale_max,
                                                )
                                                .desired_width(80.0),
                                            );
                                        });
                                    }
                                    ui.add_space(6.0);
                                    field_label(ui, p, tr("Indicator scales (editable)"));
                                    let mut scale_changed = false;
                                    if let (Some(project), Some(dataset)) =
                                        (self.project.as_mut(), self.dataset.as_ref())
                                    {
                                        scale_changed = crate::views::ipma_indicator_scale_editor(
                                            ui, p, project, dataset,
                                        );
                                    }
                                    if scale_changed {
                                        self.mark_dirty();
                                    }
                                    if !ipma_rows.is_empty() {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} indicators · ranges persist in project settings",
                                                ipma_rows.len()
                                            ))
                                            .size(11.5)
                                            .color(p.on_surface_variant),
                                        );
                                    }
                                }
                                _ => {
                                    ui.label(
                                        RichText::new(
                                            "This analysis runs with its launcher form defaults.",
                                        )
                                        .size(12.5)
                                        .color(p.on_surface_variant),
                                    );
                                }
                            },
                            1 => {
                                egui::Grid::new("calc_data_tab")
                                    .striped(true)
                                    .spacing([18.0, 6.0])
                                    .show(ui, |ui| {
                                        for (label, value) in [
                                            (tr("Data file"), data_path.clone()),
                                            (tr("Data"), dataset_info.clone()),
                                            (
                                                tr("Model"),
                                                self.project
                                                    .as_ref()
                                                    .map(|project| project.model.name.clone())
                                                    .unwrap_or_default(),
                                            ),
                                        ] {
                                            ui.label(
                                                RichText::new(label)
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                            );
                                            ui.label(
                                                RichText::new(value).size(12.0).color(p.on_surface),
                                            );
                                            ui.end_row();
                                        }
                                    });
                            }
                            _ => {
                                if dialog.running {
                                    let elapsed = dialog
                                        .started
                                        .map(|started| started.elapsed().as_secs_f32())
                                        .unwrap_or(0.0);
                                    ui.label(
                                        RichText::new(format!("Running · {elapsed:.1} s"))
                                            .size(12.5)
                                            .strong()
                                            .color(p.on_surface),
                                    );
                                    ui.add(
                                        egui::ProgressBar::new(dialog.percent as f32 / 100.0)
                                            .text(format!("{}%", dialog.percent)),
                                    );
                                } else if dialog.done {
                                    ui.label(
                                        RichText::new(tr("Complete results"))
                                            .size(12.5)
                                            .strong()
                                            .color(p.success),
                                    );
                                    if !dialog.output_files.is_empty() {
                                        ui.label(
                                            RichText::new(format!(
                                                "Saved: {}",
                                                dialog.output_files.join(", ")
                                            ))
                                            .size(12.0)
                                            .color(p.on_surface_variant),
                                        );
                                    }
                                } else {
                                    ui.label(
                                        RichText::new(tr(
                                            "Press Start calculation to run this analysis.",
                                        ))
                                        .size(12.5)
                                        .color(p.on_surface_variant),
                                    );
                                }
                                ui.add_space(6.0);
                                ScrollArea::vertical()
                                    .id_salt("calc_progress_log")
                                    .max_height(220.0)
                                    .show(ui, |ui| {
                                        for (label, _) in &dialog.progress {
                                            ui.label(
                                                RichText::new(label)
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                            );
                                        }
                                    });
                            }
                        }
                        if let Some(error) = &dialog.error {
                            ui.add_space(8.0);
                            banner(ui, p, Tone::Error, error);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let close_button = outlined_button(ui, p, tr("Close"));
                            focus_ring(ui, &close_button, 5);
                            if close_button.clicked() || activate(5) {
                                close = true;
                            }
                            if dialog.running {
                                let stop_button = tonal_button(ui, p, tr("Stop calculation"));
                                focus_ring(ui, &stop_button, 6);
                                if stop_button.clicked() || activate(6) {
                                    stop = true;
                                }
                            } else {
                                let start_button = primary_button_icon(
                                    ui,
                                    p,
                                    Icon::Play,
                                    tr("Start calculation"),
                                );
                                focus_ring(ui, &start_button, 6);
                                if start_button.clicked() || activate(6) {
                                    start = true;
                                }
                            }
                        });
                    });
            },
        );
        if backdrop {
            close = true;
        }
        if defaults {
            match dialog.form.kind {
                AnalysisKind::Pls => dialog.pls_options = pls_core::PlsOptions::default(),
                AnalysisKind::Bootstrap => {
                    dialog.form.bootstrap_samples = dialog.form.kind.default_bootstrap_samples();
                    dialog.form.confidence_method =
                        pls_core::resample::ConfidenceMethod::Percentile;
                    dialog.form.two_sided = true;
                    dialog.form.significance_level = 0.05;
                    dialog.form.parallel_processing = true;
                    dialog.form.complete_results = true;
                    dialog.form.save_per_sample = false;
                    dialog.form.fixed_seed = true;
                    dialog.form.seed = 42;
                }
                AnalysisKind::Predict | AnalysisKind::Cvpat => {
                    dialog.form.folds = 10;
                    dialog.form.repetitions = 10;
                    dialog.form.seed = 42;
                    dialog.form.prediction_type = PredictionType::EarliestAntecedents;
                }
                AnalysisKind::Ipma => {
                    dialog.form.use_scale = false;
                    dialog.form.scale_min = "1".into();
                    dialog.form.scale_max = "5".into();
                }
                _ => {}
            }
        }
        if stop {
            self.calc_dialog = Some(dialog);
            self.stop_calculation(ctx);
            return;
        }
        if start {
            self.calc_dialog = Some(dialog);
            self.start_calculation();
            return;
        }
        if close {
            self.calc_dialog = None;
            return;
        }
        self.calc_dialog = Some(dialog);
    }

    fn create_empty_project(&mut self, name: String) {
        let model_name = format!("{name} model");
        let mut project = Project::new(
            name.clone(),
            "",
            ModelSpec {
                name: model_name.clone(),
                constructs: Vec::new(),
                paths: Vec::new(),
            },
        );
        project
            .model_types
            .insert(model_name, "PLS-SEM".to_string());
        self.project_file = None;
        self.project_dir = self.prefs.workspace_folder.as_ref().map(PathBuf::from);
        self.project_path_input.clear();
        self.dataset = None;
        self.results.clear();
        self.pls_result = None;
        self.results_file.clear();
        self.results_section = 0;
        self.results_target = None;
        self.data_tab = DataTab::Indicators;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.selected_construct = None;
        self.selected_set.clear();
        self.selected_path = None;
        self.selected_indicator = None;
        self.new_construct_name.clear();
        self.selected_indicators.clear();
        self.indicator_filter.clear();
        self.indicator_construct_name.clear();
        self.generated_group_column = None;
        self.form = AnalysisForm::default();
        self.form_error = None;
        self.pending_project_name = Some(name.clone());
        self.project = Some(project);
        self.loaded_stamp = None;
        self.save_conflict = None;
        self.dirty = true;
        self.dirty_since = Some(Instant::now());
        self.view = View::Overview;
        self.status = Some((
            Tone::Success,
            format!("Created project {name}. Next: Import data file."),
        ));
    }

    fn new_project_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut draft) = self.new_project_dialog.take() else {
            return;
        };
        let mut close = false;
        let mut create = false;
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("new_project_modal"),
            true,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(440.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("New project"))
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, p, Icon::Close, tr("Close")).clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Project name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.name)
                                .desired_width(ui.available_width())
                                .hint_text("e.g. Latihan"),
                        );
                        if let Some(error) = &draft.error {
                            ui.add_space(6.0);
                            banner(ui, p, Tone::Error, error);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                close = true;
                            }
                            if tonal_button(ui, p, tr("Create")).clicked() {
                                create = true;
                            }
                        });
                    });
            },
        );
        if backdrop || close {
            self.new_project_dialog = None;
            return;
        }
        if create {
            let name = draft.name.trim().to_string();
            if name.is_empty() {
                draft.error = Some("Must not be blank.".into());
                self.new_project_dialog = Some(draft);
            } else {
                self.create_empty_project(name);
            }
        } else {
            self.new_project_dialog = Some(draft);
        }
    }

    fn model_dialog_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut draft) = self.model_dialog.take() else {
            return;
        };
        let mut close = false;
        let mut save = false;
        let project_name = self
            .project
            .as_ref()
            .map(|project| project.name.clone())
            .unwrap_or_default();
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("create_model_modal"),
            true,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(460.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Create model"))
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, p, Icon::Close, tr("Close")).clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Project"));
                        ui.label(RichText::new(&project_name).size(13.0).color(p.on_surface));
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Model type"));
                        let types = ["PLS-SEM", "CB-SEM", "GSCA", "PROCESS", "REGRESSION"];
                        let selected = types
                            .iter()
                            .position(|kind| *kind == draft.model_type)
                            .unwrap_or(0);
                        if let Some(index) =
                            widgets::dropdown(ui, p, &types, selected, 180.0, false)
                        {
                            draft.model_type = types[index].to_string();
                        }
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Model name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.name)
                                .desired_width(ui.available_width())
                                .hint_text("e.g. Model COBA"),
                        );
                        if let Some(error) = &draft.error {
                            ui.add_space(6.0);
                            banner(ui, p, Tone::Error, error);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                close = true;
                            }
                            if tonal_button(ui, p, tr("Save")).clicked() {
                                save = true;
                            }
                        });
                    });
            },
        );
        if backdrop || close {
            self.model_dialog = None;
            return;
        }
        if save {
            let name = draft.name.trim().to_string();
            if name.is_empty() {
                draft.error = Some("Must not be blank.".into());
                self.model_dialog = Some(draft);
                return;
            }
            let created = self
                .project
                .as_mut()
                .is_some_and(|project| project.create_model_with_type(&name, &draft.model_type));
            if created {
                self.selected_construct = None;
                self.selected_set.clear();
                self.selected_path = None;
                self.selected_indicator = None;
                self.rename_buffer.clear();
                self.rename_focus = false;
                self.indicator_construct_name.clear();
                self.selected_indicators.clear();
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.canvas_view.fit();
                self.mark_dirty();
                self.status = Some((
                    Tone::Success,
                    format!("Created {} model {name}.", draft.model_type),
                ));
                self.model_dialog = None;
            } else {
                draft.error = Some(format!("A model named {name} already exists."));
                self.model_dialog = Some(draft);
            }
        } else {
            self.model_dialog = Some(draft);
        }
    }

    fn open_workspace_project(&mut self, path: PathBuf, view: Option<View>, model: Option<String>) {
        if self.dirty && self.project.is_some() {
            self.status = Some((
                Tone::Error,
                "Save or close the current project before opening another workspace project."
                    .into(),
            ));
            return;
        }
        self.begin_project_load(
            path,
            ProjectLoadRequest {
                view,
                model,
                from_workspace: true,
                reload_status: false,
            },
        );
    }

    pub(crate) fn open_latent_dialog(&mut self, name: &str) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        let Some(construct) = project
            .model
            .constructs
            .iter()
            .find(|construct| construct.name == name)
            .cloned()
        else {
            return;
        };
        let settings = project
            .construct_settings
            .get(name)
            .cloned()
            .unwrap_or_default();
        self.latent_dialog = Some(LatentVariableDraft {
            construct: name.to_string(),
            caption_in_model: settings.caption_in_model,
            caption_in_report: settings.caption_in_report,
            mode: construct.mode,
            weighting_mode: if settings.weighting_mode.trim().is_empty() {
                "Automatic".to_string()
            } else {
                settings.weighting_mode
            },
            reliability: if construct.mode == Mode::A {
                "1".to_string()
            } else {
                trim_bound(settings.reliability)
            },
            indicator_alignment: if settings.indicator_alignment.trim().is_empty() {
                "Right".to_string()
            } else {
                settings.indicator_alignment
            },
            indicator_sort_order: if settings.indicator_sort_order.trim().is_empty() {
                "Alphabetic".to_string()
            } else {
                settings.indicator_sort_order
            },
            margin: trim_bound(settings.margin),
            folded: settings.folded,
            error: None,
        });
        self.data_setup = None;
        self.prefs_open = false;
        self.shortcuts_open = false;
        self.graph_dialog_open = false;
        self.recovery_open = false;
    }

    fn latent_variable_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut draft) = self.latent_dialog.take() else {
            return;
        };
        let mut close = false;
        let mut apply = false;
        let (focus, enter) = modal_focus_nav(ctx, self.latent_focus, LATENT_FOCUS_ITEMS);
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("latent_variable_modal"),
            true,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(500.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    tr("Latent variable"),
                                    draft.construct
                                ))
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let response = icon_button(ui, p, Icon::Close, tr("Close"));
                                draw_focus_ring(ui, p, &response, focus == 0);
                                if response.clicked() || (enter && focus == 0) {
                                    close = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        field_label(ui, p, tr("Caption in model"));
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.caption_in_model)
                                .desired_width(ui.available_width())
                                .hint_text(&draft.construct),
                        );
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Caption in report"));
                        ui.add(
                            egui::TextEdit::singleline(&mut draft.caption_in_report)
                                .desired_width(ui.available_width())
                                .hint_text(&draft.construct),
                        );
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Measurement model"));
                        ui.horizontal(|ui| {
                            let mode_a_response = widgets::chip(
                                ui,
                                p,
                                &format!("{} (Mode A)", tr("Reflective")),
                                draft.mode == Mode::A,
                            );
                            draw_focus_ring(ui, p, &mode_a_response, focus == 1);
                            if mode_a_response.clicked() || (enter && focus == 1) {
                                draft.mode = Mode::A;
                                draft.reliability = "1".into();
                            }
                            let mode_b_response = widgets::chip(
                                ui,
                                p,
                                &format!("{} (Mode B)", tr("Formative")),
                                draft.mode == Mode::B,
                            );
                            draw_focus_ring(ui, p, &mode_b_response, focus == 2);
                            if mode_b_response.clicked() || (enter && focus == 2) {
                                draft.mode = Mode::B;
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Weighting mode"));
                                let weighting_labels = ["Automatic", "Path", "Factor", "PCA"];
                                let selected = weighting_labels
                                    .iter()
                                    .position(|label| *label == draft.weighting_mode)
                                    .unwrap_or(0);
                                if let Some(index) = widgets::dropdown(
                                    ui,
                                    p,
                                    &weighting_labels,
                                    selected,
                                    150.0,
                                    false,
                                ) {
                                    draft.weighting_mode = weighting_labels[index].to_string();
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Reliability"));
                                ui.add_enabled(
                                    draft.mode == Mode::B,
                                    egui::TextEdit::singleline(&mut draft.reliability)
                                        .desired_width(80.0),
                                );
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Margin"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.margin)
                                        .desired_width(70.0),
                                );
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Indicator alignment"));
                                let alignments = ["Right", "Left", "Top", "Bottom"];
                                let selected = alignments
                                    .iter()
                                    .position(|label| *label == draft.indicator_alignment)
                                    .unwrap_or(0);
                                if let Some(index) =
                                    widgets::dropdown(ui, p, &alignments, selected, 140.0, false)
                                {
                                    draft.indicator_alignment = alignments[index].to_string();
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Indicator sort order"));
                                let orders = ["Alphabetic", "Original"];
                                let selected = orders
                                    .iter()
                                    .position(|label| *label == draft.indicator_sort_order)
                                    .unwrap_or(0);
                                if let Some(index) =
                                    widgets::dropdown(ui, p, &orders, selected, 140.0, false)
                                {
                                    draft.indicator_sort_order = orders[index].to_string();
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.add_space(18.0);
                                let folded_response = ui.checkbox(&mut draft.folded, tr("Folded"));
                                draw_focus_ring(ui, p, &folded_response, focus == 3);
                                if enter && focus == 3 {
                                    draft.folded = !draft.folded;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        if let Some(error) = &draft.error {
                            banner(ui, p, Tone::Error, error);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let cancel_response = outlined_button(ui, p, tr("Cancel"));
                            draw_focus_ring(ui, p, &cancel_response, focus == 4);
                            if cancel_response.clicked() || (enter && focus == 4) {
                                close = true;
                            }
                            let apply_response = tonal_button(ui, p, tr("Apply"));
                            draw_focus_ring(ui, p, &apply_response, focus == 5);
                            if apply_response.clicked() || (enter && focus == 5) {
                                apply = true;
                            }
                        });
                    });
            },
        );
        if backdrop || close {
            self.latent_dialog = None;
            self.latent_focus = 1;
            return;
        }
        self.latent_focus = focus;
        if apply {
            let reliability = draft.reliability.trim().parse::<f64>();
            let margin = draft.margin.trim().parse::<f64>();
            let valid = reliability
                .as_ref()
                .is_ok_and(|value| value.is_finite() && *value > 0.0)
                && margin
                    .as_ref()
                    .is_ok_and(|value| value.is_finite() && *value >= 0.0);
            if !valid {
                draft.error = Some(
                    "Reliability must be a positive number and margin must be a non-negative number."
                        .into(),
                );
                self.latent_dialog = Some(draft);
                self.latent_focus = focus;
                return;
            }
            let reliability = if draft.mode == Mode::A {
                1.0
            } else {
                reliability.unwrap_or(1.0)
            };
            let margin = margin.unwrap_or(100.0);
            if let Some(project) = self.project.as_mut() {
                if let Some(construct) = project
                    .model
                    .constructs
                    .iter_mut()
                    .find(|construct| construct.name == draft.construct)
                {
                    construct.mode = draft.mode;
                }
                project.construct_settings.insert(
                    draft.construct.clone(),
                    pls_io::ConstructSettings {
                        caption_in_model: draft.caption_in_model.trim().to_string(),
                        caption_in_report: draft.caption_in_report.trim().to_string(),
                        weighting_mode: draft.weighting_mode.clone(),
                        reliability,
                        indicator_alignment: draft.indicator_alignment.clone(),
                        indicator_sort_order: draft.indicator_sort_order.clone(),
                        margin,
                        folded: draft.folded,
                    },
                );
            }
            self.mark_dirty();
            self.status = Some((
                Tone::Success,
                format!("Updated latent variable settings for {}.", draft.construct),
            ));
        } else {
            self.latent_dialog = Some(draft);
        }
    }

    fn data_setup_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut state) = self.data_setup.take() else {
            return;
        };
        let mut close = false;
        let mut apply = false;
        let mut changed = false;
        let open = true;
        let (focus, enter) = modal_focus_nav(ctx, self.data_setup_focus, DATA_SETUP_FOCUS_ITEMS);
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("data_setup_modal"),
            open,
            p,
            130,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(760.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(if state.for_current {
                                    tr("Data setup")
                                } else {
                                    tr("Import data")
                                })
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let response = icon_button(ui, p, Icon::Close, tr("Close"));
                                draw_focus_ring(ui, p, &response, focus == 0);
                                if response.clicked() || (enter && focus == 0) {
                                    close = true;
                                }
                            });
                        });
                        ui.label(
                            RichText::new(state.path.display().to_string())
                                .size(11.5)
                                .color(p.on_surface_variant),
                        );
                        ui.add_space(6.0);
                        field_label(ui, p, tr("Delimiter"));
                        ui.horizontal_wrapped(|ui| {
                            for (position, (value, label)) in [
                                ("auto", "Auto"),
                                (";", "Semicolon ;"),
                                (",", "Comma ,"),
                                ("tab", "Tab"),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                let item_focus = 1 + position;
                                let response = widgets::chip(
                                    ui,
                                    p,
                                    label,
                                    state.delimiter_choice == value,
                                );
                                draw_focus_ring(ui, p, &response, focus == item_focus);
                                if response.clicked() || (enter && focus == item_focus) {
                                    state.delimiter_choice = value.to_string();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        field_label(ui, p, tr("Escape character"));
                        ui.horizontal_wrapped(|ui| {
                            for (value, label) in [
                                ("", "None"),
                                ("\\", "Backslash \\"),
                                ("\"", "Quote \""),
                            ] {
                                if widgets::chip(ui, p, label, state.escape_choice == value)
                                    .clicked()
                                {
                                    state.escape_choice = value.to_string();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        field_label(ui, p, tr("Locale"));
                        ui.horizontal_wrapped(|ui| {
                            for (value, label) in [
                                ("", "Auto"),
                                (".", "US (1,000.23)"),
                                (",", "Indonesia (1.000,23)"),
                            ] {
                                if widgets::chip(ui, p, label, state.decimal_choice == value)
                                    .clicked()
                                {
                                    state.decimal_choice = value.to_string();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        field_label(ui, p, tr("Encoding"));
                        ui.horizontal_wrapped(|ui| {
                            for encoding in TextEncoding::ALL {
                                if widgets::chip(
                                    ui,
                                    p,
                                    encoding.label(),
                                    state.encoding_choice == encoding.slug(),
                                )
                                .clicked()
                                {
                                    state.encoding_choice = encoding.slug().to_string();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        field_label(ui, p, tr("Missing value treatment"));
                        ui.horizontal_wrapped(|ui| {
                            for strategy in [
                                MissingStrategy::None,
                                MissingStrategy::MeanReplacement,
                                MissingStrategy::CasewiseDeletion,
                                MissingStrategy::PairwiseDeletion,
                            ] {
                                if widgets::chip(
                                    ui,
                                    p,
                                    strategy.label(),
                                    state.missing_strategy == strategy,
                                )
                                .clicked()
                                {
                                    state.missing_strategy = strategy;
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                field_label(ui, p, tr("Missing value marker"));
                                let response = ui.add(
                                    egui::TextEdit::singleline(&mut state.missing_marker)
                                        .desired_width(120.0)
                                        .hint_text("e.g. -99"),
                                );
                                if response.changed() {
                                    changed = true;
                                }
                            });
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.add_space(18.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Cases: {}   Missing: {}",
                                        state.cases, state.missing_total
                                    ))
                                    .size(12.5)
                                    .strong()
                                    .color(if state.missing_total > 0 {
                                        p.error
                                    } else {
                                        p.on_surface
                                    }),
                                );
                            });
                        });
                        if state.missing_total > 0 {
                            ui.label(
                                RichText::new(tr(
                                    "Missing > 0 means blank rows/cells or missing codes not marked by the missing value marker.",
                                ))
                                .size(11.5)
                                .color(p.on_surface_variant),
                            );
                        }
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            field_label(ui, p, tr("Bulk change"));
                            let labels: Vec<&str> =
                                ScaleType::ALL.iter().map(|kind| kind.label()).collect();
                            let selected = ScaleType::ALL
                                .iter()
                                .position(|kind| *kind == state.bulk_scale_type)
                                .unwrap_or(0);
                            if let Some(index) =
                                widgets::dropdown(ui, p, &labels, selected, 118.0, false)
                            {
                                state.bulk_scale_type = ScaleType::ALL[index];
                            }
                            ui.label(RichText::new(tr("Min")).size(12.0));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.bulk_min)
                                    .desired_width(48.0)
                                    .hint_text("1"),
                            );
                            ui.label(RichText::new(tr("Max")).size(12.0));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.bulk_max)
                                    .desired_width(48.0)
                                    .hint_text("5"),
                            );
                            let bulk_response = tonal_button(ui, p, tr("Apply to all"));
                            draw_focus_ring(ui, p, &bulk_response, focus == 5);
                            if bulk_response.clicked() || (enter && focus == 5) {
                                state.apply_bulk_change();
                            }
                        });
                        ui.add_space(6.0);
                        ScrollArea::vertical()
                            .id_salt("data_setup_columns")
                            .max_height(230.0)
                            .show(ui, |ui| {
                                egui::Grid::new("data_setup_table")
                                    .striped(true)
                                    .spacing([12.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(tr("Include"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.label(
                                            RichText::new(tr("Name"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.label(
                                            RichText::new(tr("Missing"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.label(
                                            RichText::new(tr("Scale"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.label(
                                            RichText::new(tr("Min"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.label(
                                            RichText::new(tr("Max"))
                                                .size(11.0)
                                                .strong()
                                                .color(p.on_surface_variant),
                                        );
                                        ui.end_row();
                                        for row in &mut state.columns {
                                            let mut keep = row.include;
                                            if ui
                                                .checkbox(&mut keep, "")
                                                .on_hover_text(tr("Include this indicator"))
                                                .changed()
                                            {
                                                row.include = keep;
                                                changed = true;
                                            }
                                            let name_response = ui.add_enabled(
                                                keep,
                                                egui::TextEdit::singleline(&mut row.name_draft)
                                                    .desired_width(150.0),
                                            );
                                            if name_response.changed() {
                                                changed = true;
                                            }
                                            ui.label(
                                                RichText::new(row.missing.to_string())
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(if row.missing > 0 {
                                                        p.error
                                                    } else {
                                                        p.on_surface
                                                    }),
                                            );
                                            let labels: Vec<&str> = ScaleType::ALL
                                                .iter()
                                                .map(|kind| kind.label())
                                                .collect();
                                            let selected = ScaleType::ALL
                                                .iter()
                                                .position(|kind| *kind == row.scale_type)
                                                .unwrap_or(0);
                                            if let Some(index) = widgets::dropdown(
                                                ui, p, &labels, selected, 118.0, false,
                                            ) {
                                                row.scale_type = ScaleType::ALL[index];
                                            }
                                            let min_response = ui.add_enabled(
                                                keep,
                                                egui::TextEdit::singleline(&mut row.scale_min)
                                                    .desired_width(48.0),
                                            );
                                            if min_response.changed() {
                                                changed = true;
                                            }
                                            let max_response = ui.add_enabled(
                                                keep,
                                                egui::TextEdit::singleline(&mut row.scale_max)
                                                    .desired_width(48.0),
                                            );
                                            if max_response.changed() {
                                                changed = true;
                                            }
                                            ui.end_row();
                                        }
                                    });
                            });
                        ui.add_space(8.0);
                        if let Some(error) = &state.error {
                            banner(ui, p, Tone::Error, error);
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let cancel_response = outlined_button(ui, p, tr("Cancel"));
                            draw_focus_ring(ui, p, &cancel_response, focus == 6);
                            if cancel_response.clicked() || (enter && focus == 6) {
                                close = true;
                            }
                            if state.cases > 0 && state.error.is_none() {
                                let label = if state.for_current {
                                    tr("Apply settings")
                                } else {
                                    tr("Import")
                                };
                                let apply_response = tonal_button(ui, p, label);
                                draw_focus_ring(ui, p, &apply_response, focus == 7);
                                if apply_response.clicked() || (enter && focus == 7) {
                                    apply = true;
                                }
                            }
                        });
                    });
            },
        );
        if changed {
            match state.sync_preview() {
                Ok(()) => state.error = None,
                Err(error) => state.error = Some(error.to_string()),
            }
            state.refresh = false;
        }
        if backdrop || close {
            close = true;
        }
        if close {
            self.data_setup_focus = 1;
            return;
        }
        self.data_setup_focus = focus;
        if apply {
            self.data_setup = Some(state);
            self.apply_data_setup();
        } else {
            self.data_setup = Some(state);
        }
    }

    fn graph_dialog_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let open = self.graph_dialog_open;
        let mut close = false;
        let mut copy_png = false;
        let mut save_png = false;
        let mut save_svg = false;
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("graph_export_modal"),
            open,
            p,
            110,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(370.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Graph export"))
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if icon_button(ui, p, Icon::Close, tr("Close")).clicked() {
                                    close = true;
                                }
                            });
                        });
                        ui.label(
                            RichText::new(tr("Capture the current Model canvas as a clean image."))
                                .size(12.5)
                                .color(p.on_surface_variant),
                        );
                        ui.add_space(8.0);
                        ui.checkbox(
                            &mut self.graph_override_background,
                            RichText::new(tr("Override background"))
                                .size(13.0)
                                .color(p.on_surface),
                        );
                        ui.label(
                            RichText::new(tr(
                                "Plain white background without the canvas dot grid.",
                            ))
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
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            if primary_button_icon(ui, p, Icon::Copy, tr("Copy PNG to clipboard"))
                                .clicked()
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
            },
        );
        if open {
            if backdrop || close {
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
    }

    fn save_conflict_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let open = self.save_conflict.is_some();
        let display_path = self
            .save_conflict
            .clone()
            .or_else(|| self.project_file.clone())
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        let mut overwrite = false;
        let mut reload = false;
        let mut cancel = false;
        let (_, _) = widgets::animated_modal(
            ctx,
            Id::unique("save_conflict_modal"),
            open,
            p,
            140,
            false,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        ui.label(
                            RichText::new(tr("File changed on disk"))
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "{display_path} {}",
                                tr("was changed by another program since it was opened.")
                            ))
                            .size(13.0)
                            .color(p.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr("Choose whether to overwrite the external changes, reload the file from disk, or cancel saving."))
                                .size(12.5)
                                .color(p.on_surface_variant),
                        );
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            if primary_button_icon(ui, p, Icon::Check, tr("Overwrite disk"))
                                .clicked()
                            {
                                overwrite = true;
                            }
                            if outlined_button(ui, p, tr("Reload from disk")).clicked() {
                                reload = true;
                            }
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                cancel = true;
                            }
                        });
                    });
            },
        );
        if open && overwrite {
            diagnostics::log("file", "save conflict: overwrite chosen");
            self.save_conflict = None;
            self.loaded_stamp = None;
            self.save_project(false);
        } else if open && reload {
            diagnostics::log("file", "save conflict: reload chosen");
            if let Some(path) = self.save_conflict.take() {
                if let Some(draft) = self.recovery_file.take() {
                    recovery::remove_snapshot(&draft);
                }
                self.begin_project_load(
                    path,
                    ProjectLoadRequest {
                        reload_status: true,
                        ..ProjectLoadRequest::default()
                    },
                );
            }
        } else if open && cancel {
            self.save_conflict = None;
            self.status = Some((
                Tone::Info,
                tr("Save cancelled. The file on disk was not changed.").into(),
            ));
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context, p: &Palette) {
        const REPO_URL: &str = "https://github.com/berliandro/Sembery";
        const ISSUES_URL: &str = "https://github.com/berliandro/Sembery/issues";
        let now_time = ctx.input(|input| input.time);
        if self.reset_confirm && self.reset_confirm_at.is_some_and(|at| now_time - at > 4.0) {
            self.reset_confirm = false;
        }
        let update_snapshot = self.last_update_seen.clone();
        let screen = ctx.content_rect();
        let width = (screen.width() - 56.0).clamp(600.0, 840.0);
        let height = (screen.height() - 56.0).clamp(460.0, 660.0);
        let mut changed = false;
        let mut requested_theme: Option<ThemeSet> = None;
        let mut close_clicked = false;
        let mut category_clicked: Option<SettingsCategory> = None;
        let mut reset_all = false;
        let mut arm_reset = false;
        let mut clear_recent = false;
        let mut check_now = false;
        let mut install_update = false;
        let mut restart_for_update = false;
        let mut copied_diagnostics = false;
        let mut open_log = false;
        let mut open_config = false;
        let mut open_url: Option<String> = None;
        let open = self.prefs_open;
        let (focus, enter) = modal_focus_nav(ctx, self.settings_focus, SETTINGS_FOCUS_ITEMS);
        let brand_icon = self.brand_icon.clone();
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("settings_modal"),
            open,
            p,
            130,
            true,
            |ui| {
                ui.set_width(width);
                ui.set_height(height);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let left_total = 200.0;
                    let left_inner = left_total - 26.0;
                    egui::Frame::NONE
                        .fill(p.surface_container)
                        .corner_radius(CornerRadius {
                            nw: 20,
                            sw: 20,
                            ne: 0,
                            se: 0,
                        })
                        .inner_margin(Margin {
                            left: 14,
                            right: 12,
                            top: 18,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            ui.set_width(left_inner);
                            ui.set_height((height - 34.0).max(200.0));
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(tr("Settings"))
                                        .size(21.0)
                                        .strong()
                                        .color(p.on_surface),
                                );
                                ui.label(
                                    RichText::new(tr("Changes save automatically"))
                                        .size(11.5)
                                        .color(p.on_surface_variant),
                                );
                                ui.add_space(14.0);
                                for (position, category) in SettingsCategory::ALL.iter().enumerate() {
                                    let item_focus = 1 + position;
                                    let response = widgets::nav_item(
                                        ui,
                                        p,
                                        category.icon(),
                                        category.label(),
                                        self.settings_category == *category,
                                    );
                                    draw_focus_ring(ui, p, &response, focus == item_focus);
                                    if response.clicked() || (enter && focus == item_focus) {
                                        category_clicked = Some(*category);
                                    }
                                }
                                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "Sembery {} · local-first",
                                            env!("CARGO_PKG_VERSION")
                                        ))
                                        .size(11.0)
                                        .color(p.on_surface_variant),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Display scale {:.0}%",
                                            self.native_scale * 100.0
                                        ))
                                        .size(11.0)
                                        .color(p.on_surface_variant),
                                    );
                                });
                            });
                        });
                    let right_inner = (width - left_total - 44.0).max(260.0);
                    egui::Frame::NONE
                        .fill(p.surface)
                        .corner_radius(CornerRadius {
                            nw: 0,
                            sw: 0,
                            ne: 20,
                            se: 20,
                        })
                        .inner_margin(Margin {
                            left: 22,
                            right: 22,
                            top: 18,
                            bottom: 14,
                        })
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                            ui.set_width(right_inner);
                            ui.set_height((height - 32.0).max(200.0));
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(self.settings_category.heading())
                                            .size(22.0)
                                            .strong()
                                            .color(p.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let response =
                                            icon_button(ui, p, Icon::Close, tr("Close settings"));
                                        draw_focus_ring(ui, p, &response, focus == 0);
                                        if response.clicked() || (enter && focus == 0) {
                                            close_clicked = true;
                                        }
                                    });
                                });
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(tr(settings_category_intro(self.settings_category)))
                                        .size(12.5)
                                        .color(p.on_surface_variant),
                                );
                                ui.add_space(10.0);
                                ui.separator();
                                ui.add_space(10.0);
                                let scroll_height = (height - 32.0 - 118.0).max(180.0);
                                ScrollArea::vertical()
                                    .id_salt((
                                        "settings_scroll",
                                        self.settings_category.label(),
                                    ))
                                    .max_height(scroll_height)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        match self.settings_category {
                                            SettingsCategory::Appearance => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Theme"),
                                                    tr("Choose a colour palette with its sample swatches. Applies instantly."),
                                                );
                                                if let Some(theme) = widgets::theme_dropdown(
                                                    ui,
                                                    p,
                                                    self.prefs.theme,
                                                    self.prefs.high_contrast,
                                                    self.theme_menu_force_open,
                                                ) {
                                                    if theme != self.prefs.theme {
                                                        requested_theme = Some(theme);
                                                    }
                                                }
                                                ui.add_space(4.0);
                                                let palette = self.prefs.theme.palette(self.prefs.high_contrast);
                                                let note = if palette.texture {
                                                    tr("Matte theme with a procedural grain painted in code.")
                                                } else if self.prefs.theme.is_dark() {
                                                    tr("Dark palette tuned for long analysis sessions.")
                                                } else {
                                                    tr("Light palette with clear contrast for long sessions.")
                                                };
                                                ui.label(
                                                    RichText::new(note)
                                                        .size(11.5)
                                                        .color(p.on_surface_variant),
                                                );
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Zoom & text"),
                                                    tr("Follows the Windows display scale on each monitor automatically. Interface zoom multiplies it."),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {:.0}% · {}: {:.0}%",
                                                        tr("Display scale"),
                                                        self.native_scale * 100.0,
                                                        tr("Effective scale"),
                                                        self.native_scale * self.prefs.ui_scale * 100.0
                                                    ))
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                                );
                                                ui.add_space(4.0);
                                                let mut zoom_pct = self.prefs.ui_scale * 100.0;
                                                if widgets::zoom_slider(
                                                    ui,
                                                    p,
                                                    &mut zoom_pct,
                                                    &mut self.zoom_slider_state,
                                                    75.0,
                                                    175.0,
                                                    1.0,
                                                    5.0,
                                                ) {
                                                    self.prefs.ui_scale = zoom_pct / 100.0;
                                                    changed = true;
                                                }
                                                let mut font_pct = self.prefs.font_scale * 100.0;
                                                if widgets::slider(
                                                    ui,
                                                    p,
                                                    tr("Text size"),
                                                    &mut font_pct,
                                                    80.0,
                                                    140.0,
                                                    1.0,
                                                    5.0,
                                                    "%",
                                                    true,
                                                ) {
                                                    self.prefs.font_scale = font_pct / 100.0;
                                                    changed = true;
                                                }
                                                ui.horizontal_wrapped(|ui| {
                                                    if outlined_button(ui, p, tr("Reset zoom")).clicked() {
                                                        self.zoom_slider_state.reset();
                                                        self.prefs.ui_scale = 1.0;
                                                        changed = true;
                                                    }
                                                    if outlined_button(ui, p, tr("Reset text size")).clicked() {
                                                        self.prefs.font_scale = 1.0;
                                                        changed = true;
                                                    }
                                                    ui.label(
                                                        RichText::new("Ctrl+= / Ctrl+- / Ctrl+0")
                                                            .monospace()
                                                            .size(11.5)
                                                            .color(p.on_surface_variant),
                                                    );
                                                });
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Contrast"),
                                                    tr("Strengthens borders, text and shadows for every theme."),
                                                );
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
                                            }
                                            SettingsCategory::Motion => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Animation level"),
                                                    tr("Controls motion across the app. Dialogs animate both opening and closing at every level except Off."),
                                                );
                                                ui.horizontal_wrapped(|ui| {
                                                    for level in AnimationLevel::ALL {
                                                        if widgets::chip(
                                                            ui,
                                                            p,
                                                            tr(level.label()),
                                                            self.prefs.animation_level == level,
                                                        )
                                                        .on_hover_text(tr(level.description()))
                                                        .clicked()
                                                        {
                                                            self.prefs.animation_level = level;
                                                            changed = true;
                                                        }
                                                    }
                                                });
                                                ui.add_space(6.0);
                                                widgets::soft_card(p).show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.label(
                                                        RichText::new(tr(self.prefs.animation_level.label()))
                                                            .size(13.0)
                                                            .strong()
                                                            .color(p.on_surface),
                                                    );
                                                    ui.label(
                                                        RichText::new(tr(self
                                                            .prefs
                                                            .animation_level
                                                            .description()))
                                                            .size(12.0)
                                                            .color(p.on_surface_variant),
                                                    );
                                                });
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Intensity & speed"),
                                                    tr("Fine-tune how far things move and how fast transitions play."),
                                                );
                                                let enabled =
                                                    self.prefs.animation_level != AnimationLevel::Off;
                                                let mut intensity_pct =
                                                    self.prefs.animation_intensity * 100.0;
                                                if widgets::slider(
                                                    ui,
                                                    p,
                                                    tr("Intensity"),
                                                    &mut intensity_pct,
                                                    50.0,
                                                    150.0,
                                                    5.0,
                                                    5.0,
                                                    "%",
                                                    enabled,
                                                ) {
                                                    self.prefs.animation_intensity =
                                                        intensity_pct / 100.0;
                                                    changed = true;
                                                }
                                                let mut speed_pct = self.prefs.animation_speed * 100.0;
                                                if widgets::slider(
                                                    ui,
                                                    p,
                                                    tr("Speed"),
                                                    &mut speed_pct,
                                                    50.0,
                                                    150.0,
                                                    5.0,
                                                    5.0,
                                                    "%",
                                                    enabled,
                                                ) {
                                                    self.prefs.animation_speed = speed_pct / 100.0;
                                                    changed = true;
                                                }
                                                ui.horizontal(|ui| {
                                                    if outlined_button(ui, p, tr("Reset motion")).clicked() {
                                                        self.prefs.animation_intensity = 1.0;
                                                        self.prefs.animation_speed = 1.0;
                                                        changed = true;
                                                    }
                                                    if matches!(
                                                        self.prefs.animation_level,
                                                        AnimationLevel::Dynamic
                                                            | AnimationLevel::Exaggerated
                                                    ) {
                                                        ui.label(
                                                            RichText::new(tr("UI flip theme transition is active."))
                                                                .size(11.5)
                                                                .color(p.primary),
                                                        );
                                                    }
                                                });
                                            }
                                            SettingsCategory::Sound => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Sound notifications"),
                                                    tr("Off by default. Plays short bundled UI clips for taps, success, notifications and errors."),
                                                );
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.sounds,
                                                        RichText::new(tr("Enable sound notifications"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.add_space(14.0);
                                                ui.horizontal(|ui| {
                                                    ui.vertical(|ui| {
                                                        settings_section(
                                                            ui,
                                                            p,
                                                            tr("Sounds per event"),
                                                            tr("Choose a clip for each event, or None to silence it. Preview works even while notifications are off."),
                                                        );
                                                    });
                                                    widgets::hint_icon(
                                                        ui,
                                                        p,
                                                        tr("Clips: Kenney Interface Sounds (CC0 1.0), bundled in the app. No attribution required."),
                                                    );
                                                });
                                                for (index, event) in SoundEvent::ALL.iter().copied().enumerate() {
                                                    let current = match event {
                                                        SoundEvent::Tap => self.prefs.sound_tap.clone(),
                                                        SoundEvent::Success => self.prefs.sound_success.clone(),
                                                        SoundEvent::Notify => self.prefs.sound_notify.clone(),
                                                        SoundEvent::Error => self.prefs.sound_error.clone(),
                                                    };
                                                    let options = event.options();
                                                    let mut labels: Vec<&str> =
                                                        Vec::with_capacity(options.len() + 1);
                                                    labels.push(tr("None"));
                                                    for option in options {
                                                        labels.push(tr(option.label));
                                                    }
                                                    let selected_index = current
                                                        .as_deref()
                                                        .and_then(|id| {
                                                            options
                                                                .iter()
                                                                .position(|option| option.id == id)
                                                        })
                                                        .map(|position| position + 1)
                                                        .unwrap_or(0);
                                                    let force_open =
                                                        self.sound_menu_force_open && index == 0;
                                                    ui.horizontal(|ui| {
                                                        ui.vertical(|ui| {
                                                            ui.label(
                                                                RichText::new(tr(event.label()))
                                                                    .size(13.0)
                                                                    .color(p.on_surface),
                                                            );
                                                            ui.label(
                                                                RichText::new(tr(event.description()))
                                                                    .size(11.5)
                                                                    .color(p.on_surface_variant),
                                                            );
                                                        });
                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                let play_clicked = icon_button_enabled(
                                                                    ui,
                                                                    p,
                                                                    Icon::Play,
                                                                    tr("Preview sound"),
                                                                    current.is_some(),
                                                                )
                                                                .clicked();
                                                                if let Some(picked) = widgets::dropdown(
                                                                    ui,
                                                                    p,
                                                                    &labels,
                                                                    selected_index,
                                                                    162.0,
                                                                    force_open,
                                                                ) {
                                                                    let new_value = if picked == 0 {
                                                                        None
                                                                    } else {
                                                                        Some(
                                                                            options[picked - 1]
                                                                                .id
                                                                                .to_string(),
                                                                        )
                                                                    };
                                                                    match event {
                                                                        SoundEvent::Tap => {
                                                                            self.prefs.sound_tap =
                                                                                new_value.clone()
                                                                        }
                                                                        SoundEvent::Success => {
                                                                            self.prefs.sound_success =
                                                                                new_value.clone()
                                                                        }
                                                                        SoundEvent::Notify => {
                                                                            self.prefs.sound_notify =
                                                                                new_value.clone()
                                                                        }
                                                                        SoundEvent::Error => {
                                                                            self.prefs.sound_error =
                                                                                new_value.clone()
                                                                        }
                                                                    }
                                                                    if let Some(id) = &new_value {
                                                                        sounds::preview(id);
                                                                    }
                                                                    changed = true;
                                                                }
                                                                if play_clicked {
                                                                    if let Some(id) = &current {
                                                                        sounds::preview(id);
                                                                    }
                                                                }
                                                            },
                                                        );
                                                    });
                                                    ui.add_space(6.0);
                                                }
                                            }
                                            SettingsCategory::Language => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Interface language"),
                                                    tr("Applies immediately. Technical terms and some long descriptions fall back to English."),
                                                );
                                                ui.horizontal_wrapped(|ui| {
                                                    for language in [Lang::En, Lang::Id] {
                                                        if widgets::chip(
                                                            ui,
                                                            p,
                                                            language.label(),
                                                            self.prefs.language == language,
                                                        )
                                                        .clicked()
                                                        {
                                                            self.prefs.language = language;
                                                            changed = true;
                                                        }
                                                    }
                                                    widgets::hint_icon(
                                                        ui,
                                                        p,
                                                        tr("Statistical notation (PLS-SEM, AVE, HTMT, R², p) stays in standard form in every language."),
                                                    );
                                                });
                                            }
                                            SettingsCategory::Editor => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Model canvas"),
                                                    tr("Layout aids for the free-form path model editor."),
                                                );
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.snap_to_grid,
                                                        RichText::new(tr("Snap constructs to the 30 px grid"))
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
                                                        RichText::new(tr("Show the canvas dot grid"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Data table"),
                                                    tr("Rows shown per page in the Data view. Filtering, sorting and summaries follow this setting."),
                                                );
                                                ui.horizontal_wrapped(|ui| {
                                                    for option in [25usize, 50, 100] {
                                                        if widgets::chip(
                                                            ui,
                                                            p,
                                                            &format!("{option}"),
                                                            self.prefs.rows_per_page == option,
                                                        )
                                                        .clicked()
                                                        {
                                                            self.prefs.rows_per_page = option;
                                                            self.data_page = 0;
                                                            changed = true;
                                                        }
                                                    }
                                                    ui.label(
                                                        RichText::new(tr("rows per page"))
                                                            .size(12.0)
                                                            .color(p.on_surface_variant),
                                                    );
                                                });
                                            }
                                            SettingsCategory::Workspace => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Window"),
                                                    tr("Remembers size, position and maximized state. Restored positions are checked against connected monitors."),
                                                );
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.restore_window,
                                                        RichText::new(tr("Restore window size and position on launch"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Startup & saving"),
                                                    tr("Autosave writes recovery drafts to a separate folder after a short pause. Your project file changes only when you press Save, and unfinished drafts are offered for recovery after a crash."),
                                                );
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.autosave,
                                                        RichText::new(tr("Autosave recovery drafts"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.reopen_last_project,
                                                        RichText::new(tr("Reopen the most recent project on launch"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Recent projects"),
                                                    tr("Shown on the Overview screen and used by the reopen option."),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} {}",
                                                        self.recent.len(),
                                                        tr("recent projects saved")
                                                    ))
                                                    .size(12.0)
                                                    .color(p.on_surface_variant),
                                                );
                                                if outlined_button(ui, p, tr("Clear recent projects")).clicked() {
                                                    clear_recent = true;
                                                }
                                            }
                                            SettingsCategory::Keyboard => {
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Keyboard shortcuts"),
                                                    tr("Press F1 anywhere to open this reference as a dialog."),
                                                );
                                                let mut overrides = self.prefs.shortcut_overrides.clone();
                                                let mut keyboard_focus = 0usize;
                                                if shortcut_override_editor(
                                                    ui,
                                                    p,
                                                    &mut overrides,
                                                    &mut keyboard_focus,
                                                    false,
                                                ) {
                                                    self.prefs.shortcut_overrides = overrides.clone();
                                                    changed = true;
                                                }
                                                ui.add_space(10.0);
                                                shortcut_reference(ui, p, &overrides);
                                            }
                                            SettingsCategory::About => {
                                                ui.horizontal(|ui| {
                                                    if let Some(texture) = &brand_icon {
                                                        ui.add(
                                                            egui::Image::new(
                                                                egui::load::SizedTexture::new(
                                                                    texture.id(),
                                                                    Vec2::splat(46.0),
                                                                ),
                                                            )
                                                            .corner_radius(CornerRadius::same(13)),
                                                        );
                                                    } else {
                                                        let _ = ui.allocate_exact_size(
                                                            Vec2::splat(46.0),
                                                            Sense::hover(),
                                                        );
                                                    }
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "Sembery {}",
                                                                env!("CARGO_PKG_VERSION")
                                                            ))
                                                            .size(17.0)
                                                            .strong()
                                                            .color(p.on_surface),
                                                        );
                                                        ui.label(
                                                            RichText::new(tr("Clean-room PLS-SEM desktop workspace · MIT OR Apache-2.0"))
                                                                .size(12.0)
                                                                .color(p.on_surface_variant),
                                                        );
                                                    });
                                                });
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Updates"),
                                                    tr("Checks the public GitHub Releases page. Updates download, are verified with SHA-256 and install into your per-user app folder without admin rights or UAC."),
                                                );
                                                if ui
                                                    .checkbox(
                                                        &mut self.prefs.auto_update,
                                                        RichText::new(tr("Auto-update"))
                                                            .size(13.0)
                                                            .color(p.on_surface),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                                ui.label(
                                                    RichText::new(tr("Automatically checks in the background, downloads and verifies new versions, and prepares them for a one-click restart. On by default."))
                                                        .size(11.5)
                                                        .color(p.on_surface_variant),
                                                );
                                                if self.prefs.auto_update {
                                                    ui.add_space(2.0);
                                                    ui.horizontal(|ui| {
                                                        field_label(ui, p, tr("Check for updates"));
                                                        let interval_labels = [
                                                            tr("Every hour"),
                                                            tr("Every 6 hours"),
                                                            tr("Every 12 hours"),
                                                            tr("Every 24 hours"),
                                                            tr("Every 3 days"),
                                                            tr("Every 7 days"),
                                                        ];
                                                        let selected = crate::prefs::UPDATE_INTERVALS
                                                            .iter()
                                                            .position(|hours| {
                                                                *hours
                                                                    == self.prefs.update_interval_hours
                                                            })
                                                            .unwrap_or(3);
                                                        if let Some(index) = widgets::dropdown(
                                                            ui,
                                                            p,
                                                            &interval_labels,
                                                            selected,
                                                            176.0,
                                                            false,
                                                        ) {
                                                            self.prefs.update_interval_hours =
                                                                crate::prefs::UPDATE_INTERVALS[index];
                                                            changed = true;
                                                        }
                                                    });
                                                }
                                                ui.add_space(4.0);
                                                match &update_snapshot {
                                                    UpdateState::Idle => {
                                                        ui.label(
                                                            RichText::new(tr("Not checked yet."))
                                                                .size(12.0)
                                                                .color(p.on_surface_variant),
                                                        );
                                                    }
                                                    UpdateState::Checking => {
                                                        ui.label(
                                                            RichText::new(tr("Checking GitHub Releases…"))
                                                                .size(12.0)
                                                                .color(p.primary),
                                                        );
                                                    }
                                                    UpdateState::UpToDate => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{}",
                                                                tr("You are up to date on"),
                                                                env!("CARGO_PKG_VERSION")
                                                            ))
                                                            .size(12.0)
                                                            .color(p.success),
                                                        );
                                                    }
                                                    UpdateState::Available(info) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{} {} v{}",
                                                                tr("Update available:"),
                                                                info.version,
                                                                tr("— you have"),
                                                                env!("CARGO_PKG_VERSION")
                                                            ))
                                                            .size(12.5)
                                                            .strong()
                                                            .color(p.primary),
                                                        );
                                                        ui.add_space(2.0);
                                                        ui.horizontal_wrapped(|ui| {
                                                            if primary_button_icon(
                                                                ui,
                                                                p,
                                                                Icon::Download,
                                                                tr("Update & restart"),
                                                            )
                                                            .clicked()
                                                            {
                                                                install_update = true;
                                                            }
                                                            if tonal_button(
                                                                ui,
                                                                p,
                                                                tr("Open release page"),
                                                            )
                                                            .clicked()
                                                            {
                                                                open_url = Some(info.url.clone());
                                                            }
                                                        });
                                                    }
                                                    UpdateState::Downloading(version) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{}…",
                                                                tr("Downloading"),
                                                                version
                                                            ))
                                                            .size(12.0)
                                                            .color(p.primary),
                                                        );
                                                    }
                                                    UpdateState::Verifying(version) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{}…",
                                                                tr("Verifying SHA-256 checksum for"),
                                                                version
                                                            ))
                                                            .size(12.0)
                                                            .color(p.primary),
                                                        );
                                                    }
                                                    UpdateState::Ready(info, _) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{} {}",
                                                                tr("Update"),
                                                                info.version,
                                                                tr("is verified and ready to install.")
                                                            ))
                                                            .size(12.5)
                                                            .strong()
                                                            .color(p.success),
                                                        );
                                                        ui.add_space(2.0);
                                                        ui.horizontal_wrapped(|ui| {
                                                            if primary_button_icon(
                                                                ui,
                                                                p,
                                                                Icon::Refresh,
                                                                tr("Restart & update"),
                                                            )
                                                            .clicked()
                                                            {
                                                                restart_for_update = true;
                                                            }
                                                            if tonal_button(
                                                                ui,
                                                                p,
                                                                tr("Open release page"),
                                                            )
                                                            .clicked()
                                                            {
                                                                open_url = Some(info.url.clone());
                                                            }
                                                        });
                                                    }
                                                    UpdateState::Applying(version) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} v{}…",
                                                                tr("Restarting to install"),
                                                                version
                                                            ))
                                                            .size(12.0)
                                                            .color(p.primary),
                                                        );
                                                    }
                                                    UpdateState::Failed(error) => {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} {error}",
                                                                tr("Update failed:")
                                                            ))
                                                            .size(12.0)
                                                            .color(p.error),
                                                        );
                                                    }
                                                }
                                                ui.horizontal_wrapped(|ui| {
                                                    let busy = update_snapshot.is_busy()
                                                        || matches!(
                                                            update_snapshot,
                                                            UpdateState::Ready(..)
                                                        );
                                                    if busy {
                                                        let _ = widgets::disabled_button(
                                                            ui,
                                                            p,
                                                            tr("Check now"),
                                                        );
                                                    } else if outlined_button(
                                                        ui,
                                                        p,
                                                        tr("Check now"),
                                                    )
                                                    .clicked()
                                                    {
                                                        check_now = true;
                                                    }
                                                    if let Some(stamp) = self.prefs.last_update_check {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} {}",
                                                                tr("Last checked:"),
                                                                diagnostics::format_utc(stamp)
                                                            ))
                                                            .size(11.5)
                                                            .color(p.on_surface_variant),
                                                        );
                                                    }
                                                });
                                                ui.add_space(6.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    if outlined_button(ui, p, tr("GitHub repository")).clicked() {
                                                        open_url = Some(REPO_URL.to_string());
                                                    }
                                                    if outlined_button(ui, p, tr("Report an issue")).clicked() {
                                                        open_url = Some(ISSUES_URL.to_string());
                                                    }
                                                });
                                                ui.add_space(14.0);
                                                settings_section(
                                                    ui,
                                                    p,
                                                    tr("Diagnostics"),
                                                    tr("Local log and environment summary for troubleshooting. Nothing leaves this PC unless you copy it."),
                                                );
                                                ui.label(
                                                    RichText::new(tr("Environment"))
                                                        .size(12.0)
                                                        .strong()
                                                        .color(p.on_surface),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} {} · {} · {} {:.0}% · {} {:.0}%",
                                                        tr("OS"),
                                                        std::env::consts::OS,
                                                        std::env::consts::ARCH,
                                                        tr("Display scale"),
                                                        self.native_scale * 100.0,
                                                        tr("Zoom"),
                                                        self.prefs.ui_scale * 100.0
                                                    ))
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(p.on_surface_variant),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {}",
                                                        tr("Config file"),
                                                        Preferences::config_path().display()
                                                    ))
                                                    .size(11.5)
                                                    .color(p.on_surface_variant),
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {}",
                                                        tr("Log file"),
                                                        diagnostics::log_path().display()
                                                    ))
                                                    .size(11.5)
                                                    .color(p.on_surface_variant),
                                                );
                                                ui.add_space(4.0);
                                                ui.horizontal_wrapped(|ui| {
                                                    if outlined_button(ui, p, tr("Copy diagnostics")).clicked() {
                                                        let text = format!(
                                                            "{}\n\nRecent log:\n{}",
                                                            diagnostics::header(
                                                                Some(self.native_scale),
                                                                &self.prefs
                                                            ),
                                                            diagnostics::tail(40)
                                                        );
                                                        ui.ctx().copy_text(text);
                                                        copied_diagnostics = true;
                                                    }
                                                    if outlined_button(ui, p, tr("Open log file")).clicked() {
                                                        open_log = true;
                                                    }
                                                    if outlined_button(ui, p, tr("Open config folder")).clicked() {
                                                        open_config = true;
                                                    }
                                                });
                                                let recent_log = diagnostics::tail(6);
                                                if !recent_log.trim().is_empty() {
                                                    ui.add_space(6.0);
                                                    ui.label(
                                                        RichText::new(tr("Recent log"))
                                                            .size(12.0)
                                                            .strong()
                                                            .color(p.on_surface),
                                                    );
                                                    ScrollArea::vertical()
                                                        .id_salt("diagnostics_log_tail")
                                                        .max_height(92.0)
                                                        .show(ui, |ui| {
                                                            ui.label(
                                                                RichText::new(recent_log)
                                                                    .monospace()
                                                                    .size(10.5)
                                                                    .color(p.on_surface_variant),
                                                            );
                                                        });
                                                }
                                            }
                                        }
                                    });
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    let reset_label = if self.reset_confirm {
                                        tr("Confirm reset")
                                    } else {
                                        tr("Reset all settings")
                                    };
                                    let reset_response = if self.reset_confirm {
                                        widgets::danger_button(ui, p, None, reset_label)
                                    } else {
                                        outlined_button(ui, p, reset_label)
                                    };
                                    draw_focus_ring(ui, p, &reset_response, focus == 9);
                                    if reset_response.clicked() || (enter && focus == 9) {
                                        if self.reset_confirm {
                                            reset_all = true;
                                        } else {
                                            arm_reset = true;
                                        }
                                    }
                                    if self.reset_confirm {
                                        ui.label(
                                            RichText::new(tr("Click again within 4 s to confirm."))
                                                .size(11.5)
                                                .color(p.on_surface_variant),
                                        );
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let done_response =
                                            primary_button_icon(ui, p, Icon::Check, tr("Done"));
                                        draw_focus_ring(ui, p, &done_response, focus == 10);
                                        if done_response.clicked() || (enter && focus == 10) {
                                            close_clicked = true;
                                        }
                                    });
                                });
                            });
                        });
                });
            },
        );
        if let Some(category) = category_clicked {
            self.settings_category = category;
        }
        if close_clicked || (open && backdrop) {
            self.prefs_open = false;
            self.settings_focus = 1;
        } else {
            self.settings_focus = focus;
        }
        if arm_reset {
            self.reset_confirm = true;
            self.reset_confirm_at = Some(now_time);
        }
        if reset_all {
            let previous_theme = self.prefs.theme;
            self.prefs.reset_to_defaults();
            self.reset_confirm = false;
            changed = true;
            if self.prefs.theme != previous_theme {
                let target = self.prefs.theme;
                self.prefs.theme = previous_theme;
                requested_theme = Some(target);
            }
            self.status = Some((Tone::Info, tr("Settings reset to defaults.").into()));
        }
        if clear_recent {
            self.recent.clear();
            self.persist_recent();
            self.status = Some((Tone::Info, tr("Recent projects cleared.").into()));
        }
        if install_update {
            self.start_update_install();
        }
        if restart_for_update {
            self.apply_update_and_restart(ctx);
        }
        if check_now {
            self.start_update_check();
        }
        if open_log {
            diagnostics::reveal_path(&diagnostics::log_path());
        }
        if open_config {
            diagnostics::reveal_path(&Preferences::config_dir());
        }
        if let Some(url) = open_url {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        if copied_diagnostics {
            self.status = Some((
                Tone::Success,
                tr("Diagnostics copied to the clipboard.").into(),
            ));
        }
        if (self.settings_category != SettingsCategory::Appearance || !self.prefs_open)
            && self.zoom_slider_state.is_active()
        {
            self.zoom_slider_state.reset();
        }
        if changed {
            self.prefs = self.prefs.clone().sanitized();
            if self.zoom_slider_state.is_active() {
                self.zoom_save_pending = true;
            } else {
                self.prefs.save();
                self.zoom_save_pending = false;
            }
        }
        if self.zoom_save_pending && !self.zoom_slider_state.is_active() {
            self.prefs = self.prefs.clone().sanitized();
            self.prefs.save();
            self.zoom_save_pending = false;
        }
        if let Some(target) = requested_theme {
            if target != self.prefs.theme {
                let plan = if self.theme_transition_allowed() {
                    self.prefs
                        .animation_level
                        .theme_transition_plan(self.prefs.animation_speed)
                } else {
                    None
                };
                if let Some(plan) = plan {
                    self.theme_transition =
                        Some(ThemeTransition::new_capture(self.prefs.theme, target, plan));
                    ctx.request_repaint();
                } else {
                    let previous = self.prefs.theme;
                    self.prefs.theme = target;
                    self.prefs = self.prefs.clone().sanitized();
                    self.prefs.save();
                    diagnostics::log(
                        "theme",
                        &format!("theme {} -> {}", previous.label(), target.label()),
                    );
                }
            }
        }
    }

    /// Saves the current source column as a persistent named data group set.
    pub(crate) fn save_named_group_from_source(&mut self) -> bool {
        let collected = {
            let Some(dataset) = self.dataset.as_ref() else {
                return false;
            };
            let Some(column) = dataset.column_index(&self.data_group_source) else {
                self.status = Some((
                    Tone::Error,
                    "Choose a group column before saving a named group set.".into(),
                ));
                return false;
            };
            let labels: Vec<f64> = dataset.rows.iter().map(|row| row[column]).collect();
            (labels, dataset.n_obs())
        };
        let (labels, n_obs) = collected;
        let name = self.named_group_name.trim().to_string();
        let saved = self
            .project
            .as_mut()
            .is_some_and(|project| project.save_named_group(&name, labels));
        if !saved {
            self.status = Some((
                Tone::Error,
                "Named group sets need a name and at least two distinct group values.".into(),
            ));
            return false;
        }
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!("Saved named group set {name} ({n_obs} cases)."),
        ));
        true
    }

    /// Applies a saved named group set by materialising it as dataset group
    /// column `group:<name>` and selecting it for MGA/MICOM/CB-SEM MGA.
    pub(crate) fn apply_named_group(&mut self, name: &str) -> bool {
        let name = name.trim().to_string();
        let applied = {
            let Some(project) = self.project.as_ref() else {
                return false;
            };
            let Some(dataset) = self.dataset.as_mut() else {
                return false;
            };
            let labels = project.named_group_labels(&name).map(|l| l.to_vec());
            match (project.apply_named_group(dataset, &name), labels) {
                (Some(column), Some(labels)) => Some((column, labels)),
                _ => None,
            }
        };
        let Some((column, labels)) = applied else {
            self.status = Some((
                Tone::Error,
                format!("Named group set {name} does not match the loaded dataset."),
            ));
            return false;
        };
        self.invalidate_data_caches();
        let mut distinct: Vec<f64> = Vec::new();
        for value in &labels {
            if !distinct
                .iter()
                .any(|existing| (existing - value).abs() < 1e-9)
            {
                distinct.push(*value);
            }
        }
        distinct.sort_by(|a, b| a.total_cmp(b));
        self.data_group_source = column.clone();
        self.form.group_column = column.clone();
        if let Some(first) = distinct.first() {
            self.form.group_a = trim_number(*first);
        }
        if let Some(second) = distinct.get(1) {
            self.form.group_b = trim_number(*second);
        }
        self.status = Some((
            Tone::Success,
            format!(
                "Applied named group set {name} as column {column} (A={}, B={}).",
                self.form.group_a, self.form.group_b
            ),
        ));
        true
    }

    /// Deletes a named group set and removes its materialised group column.
    pub(crate) fn delete_named_group(&mut self, name: &str) -> bool {
        let name = name.trim().to_string();
        let removed = self
            .project
            .as_mut()
            .is_some_and(|project| project.delete_named_group(&name));
        if !removed {
            return false;
        }
        let column_name = format!("group:{name}");
        if let Some(dataset) = self.dataset.as_mut() {
            if let Some(column) = dataset.column_index(&column_name) {
                dataset.columns.remove(column);
                for row in dataset.rows.iter_mut() {
                    row.remove(column);
                }
            }
        }
        if self.form.group_column == column_name {
            self.form.group_column.clear();
        }
        if self.data_group_source == column_name {
            self.data_group_source.clear();
        }
        self.invalidate_data_caches();
        self.mark_dirty();
        self.status = Some((Tone::Info, format!("Deleted named group set {name}.")));
        true
    }

    pub(crate) fn generate_data_groups(&mut self) {
        if self.dataset.is_none() {
            return;
        }
        self.invalidate_data_caches();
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
        self.invalidate_data_caches();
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
        let open = self.shortcuts_open;
        let mut close = false;
        let mut overrides = self.prefs.shortcut_overrides.clone();
        let mut overrides_changed = false;
        let (mut focus, enter) = modal_focus_nav(ctx, self.shortcuts_focus, SHORTCUTS_FOCUS_ITEMS);
        let (_, backdrop) = widgets::animated_modal(
            ctx,
            Id::unique("shortcuts_modal"),
            open,
            p,
            110,
            true,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(460.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Keyboard shortcuts"))
                                    .size(18.0)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let response = icon_button(ui, p, Icon::Close, tr("Close"));
                                draw_focus_ring(ui, p, &response, focus == 0);
                                if response.clicked() || (enter && focus == 0) {
                                    close = true;
                                }
                            });
                        });
                        ui.label(
                            RichText::new(tr(
                                "Work faster on the canvas and across the workspace.",
                            ))
                            .size(12.5)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(8.0);
                        ScrollArea::vertical()
                            .id_salt("shortcuts_scroll")
                            .max_height(430.0)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(tr("Modify shortcuts"))
                                        .size(11.5)
                                        .strong()
                                        .color(p.primary),
                                );
                                if shortcut_override_editor(
                                    ui,
                                    p,
                                    &mut overrides,
                                    &mut focus,
                                    enter,
                                ) {
                                    overrides_changed = true;
                                }
                                ui.add_space(10.0);
                                shortcut_reference(ui, p, &overrides);
                            });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let footer_close = outlined_button(ui, p, tr("Close"));
                            draw_focus_ring(
                                ui,
                                p,
                                &footer_close,
                                focus == SHORTCUTS_FOCUS_ITEMS - 1,
                            );
                            if footer_close.clicked()
                                || (enter && focus == SHORTCUTS_FOCUS_ITEMS - 1)
                            {
                                close = true;
                            }
                            ui.label(
                                RichText::new("Sembery · clean-room SmartPLS 4 reimplementation")
                                    .size(11.5)
                                    .color(p.on_surface_variant),
                            );
                        });
                    });
            },
        );
        if overrides_changed {
            self.prefs.shortcut_overrides = overrides;
            self.prefs.save();
        }
        if open && (backdrop || close) {
            self.shortcuts_open = false;
            self.shortcuts_focus = 1;
        } else if open {
            self.shortcuts_focus = focus;
        }
    }

    fn close_confirm_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let open = self.close_confirm_open;
        let action = self.close_confirm_action.clone();
        let mut save_close = false;
        let mut discard_close = false;
        let mut cancel = false;
        let (_, _) = widgets::animated_modal(
            ctx,
            Id::unique("close_confirm_modal"),
            open,
            p,
            140,
            false,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(430.0);
                        ui.label(
                            RichText::new(tr("Unsaved changes"))
                                .size(18.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(4.0);
                        let name = self
                            .project
                            .as_ref()
                            .map(|project| project.name.clone())
                            .or_else(|| {
                                self.project_file
                                    .as_ref()
                                    .map(|path| path.display().to_string())
                            })
                            .unwrap_or_else(|| tr("This project").to_string());
                        ui.label(
                            RichText::new(format!(
                                "{name} {}",
                                tr("has unsaved changes. Save before closing?")
                            ))
                            .size(13.0)
                            .color(p.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                "If you discard, the last saved version on disk is kept.",
                            ))
                            .size(12.0)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(12.0);
                        ui.horizontal_wrapped(|ui| {
                            if primary_button_icon(ui, p, Icon::Check, tr("Save & close")).clicked()
                            {
                                save_close = true;
                            }
                            if widgets::danger_button(ui, p, None, tr("Discard & close")).clicked()
                            {
                                discard_close = true;
                            }
                            if outlined_button(ui, p, tr("Cancel")).clicked() {
                                cancel = true;
                            }
                        });
                    });
            },
        );
        if save_close {
            let saved = self.save_project(false);
            if saved {
                self.close_confirm_open = false;
                self.finish_close_action(action, ctx);
            } else if self.save_conflict.is_some() {
                self.close_confirm_open = false;
            }
        } else if discard_close {
            self.close_confirm_open = false;
            if let Some(draft) = self.recovery_file.take() {
                recovery::remove_snapshot(&draft);
            }
            // A saved project can also have an older draft path; remove it so
            // discarding really discards the unsaved work.
            if let (Some(project), Some(path)) =
                (self.project.as_ref(), self.project_file.as_deref())
            {
                let draft = recovery::snapshot_path(
                    &Preferences::config_dir(),
                    Some(path),
                    project,
                    self.project_dir.as_deref(),
                );
                recovery::remove_snapshot(&draft);
            }
            self.finish_close_action(action, ctx);
        } else if cancel {
            self.close_confirm_open = false;
            self.close_confirm_action = PendingCloseAction::Quit;
        }
    }

    fn recovery_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let open = self.recovery_open && !self.recovery_entries.is_empty();
        if !open {
            if self.recovery_open && self.recovery_entries.is_empty() {
                self.recovery_open = false;
            }
            return;
        }
        let entries = self.recovery_entries.clone();
        let mut recover_index: Option<usize> = None;
        let mut discard_index: Option<usize> = None;
        let mut later = false;
        let (_, _) = widgets::animated_modal(
            ctx,
            Id::unique("recovery_modal"),
            open,
            p,
            150,
            false,
            |ui| {
                egui::Frame::NONE
                    .inner_margin(Margin::same(22))
                    .show(ui, |ui| {
                        ui.set_width(540.0);
                        ui.label(
                            RichText::new(tr("Recover unsaved work"))
                                .size(19.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                "Sembery found autosaved recovery drafts from a session that did not close normally. Recover a draft to keep working; Discard deletes that draft. Saved project files were never overwritten by autosave.",
                            ))
                            .size(12.5)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(12.0);
                        ScrollArea::vertical()
                            .id_salt("recovery_list")
                            .max_height(290.0)
                            .show(ui, |ui| {
                                for (index, entry) in entries.iter().enumerate() {
                                    let snapshot = &entry.snapshot;
                                    let source = snapshot
                                        .source_path
                                        .clone()
                                        .unwrap_or_else(|| tr("Unsaved project").to_string());
                                    let stamp = format_saved_time(snapshot.saved_at_unix);
                                    egui::Frame::NONE
                                        .fill(p.surface_container)
                                        .stroke(Stroke::new(1.0, p.outline_variant))
                                        .corner_radius(CornerRadius::same(12))
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.set_width(272.0);
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&snapshot.project.name)
                                                                .size(14.0)
                                                                .strong()
                                                                .color(p.on_surface),
                                                        )
                                                        .truncate(),
                                                    );
                                                    let source_label = ui.add(
                                                        egui::Label::new(
                                                            RichText::new(source.clone())
                                                                .size(11.5)
                                                                .color(p.on_surface_variant),
                                                        )
                                                        .truncate(),
                                                    );
                                                    source_label.on_hover_text(source.clone());
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} {}",
                                                            tr("Draft saved"),
                                                            stamp
                                                        ))
                                                        .size(11.0)
                                                        .color(p.on_surface_variant),
                                                    );
                                                });
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        if outlined_button(
                                                            ui,
                                                            p,
                                                            tr("Discard"),
                                                        )
                                                        .clicked()
                                                        {
                                                            discard_index = Some(index);
                                                        }
                                                        if primary_button_icon(
                                                            ui,
                                                            p,
                                                            Icon::Check,
                                                            tr("Recover"),
                                                        )
                                                        .clicked()
                                                        {
                                                            recover_index = Some(index);
                                                        }
                                                    },
                                                );
                                            });
                                        });
                                    ui.add_space(6.0);
                                }
                            });
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr(
                                "You can also review drafts later; they stay in the recovery folder until saved, discarded or recovered.",
                            ))
                            .size(11.5)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(4.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if outlined_button(ui, p, tr("Later")).clicked() {
                                later = true;
                            }
                        });
                    });
            },
        );
        if later {
            self.recovery_open = false;
        }
        if let Some(index) = discard_index {
            if let Some(entry) = self.recovery_entries.get(index) {
                recovery::remove_snapshot(&entry.path);
            }
            if index < self.recovery_entries.len() {
                self.recovery_entries.remove(index);
            }
            if self.recovery_entries.is_empty() {
                self.recovery_open = false;
            }
            self.status = Some((Tone::Info, tr("Recovery draft discarded.").into()));
        }
        if let Some(index) = recover_index {
            if let Some(entry) = self.recovery_entries.get(index).cloned() {
                self.begin_recovery_load(entry);
            }
        }
    }

    fn begin_recovery_load(&mut self, entry: recovery::RecoveryEntry) {
        if let Some(previous) = self.recovery_load.take() {
            previous.cancel.store(true, Ordering::SeqCst);
        }
        self.recovery_load = Some(spawn_recovery_load(entry, Arc::new(AtomicBool::new(false))));
    }

    fn apply_recovered_entry(&mut self, bundle: LoadedRecoveryBundle) {
        let LoadedRecoveryBundle {
            entry,
            project,
            dataset,
            results,
            pls_result,
        } = bundle;
        recovery::remove_snapshot(&entry.path);
        self.recovery_entries.retain(|item| item.path != entry.path);
        if self.recovery_entries.is_empty() {
            self.recovery_open = false;
        }
        let source_path = entry.snapshot.source_path.as_deref().map(PathBuf::from);
        let dir = recovery_snapshot_dir(&entry.snapshot);
        let name = project.name.clone();
        self.clear_document_state();
        self.results = results;
        self.pls_result = pls_result;
        self.results_file = if self.results.contains_key("results.json") {
            "results.json".to_string()
        } else {
            self.results.keys().next().cloned().unwrap_or_default()
        };
        self.project_path_input = source_path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_default();
        self.loaded_stamp = source_path.as_deref().and_then(file_stamp);
        self.project_file = source_path;
        self.project_dir = dir;
        self.project = Some(project);
        self.dataset = Some(dataset);
        self.dirty = true;
        self.dirty_since = Some(Instant::now());
        self.last_autosave = Some(Instant::now());
        self.invalidate_data_caches();
        self.init_form_defaults();
        if let Some(path) = self.project_file.clone() {
            self.remember_recent(&path);
        }
        self.status = Some((
            Tone::Success,
            format!(
                "Recovered recovery draft for {name}. Review it and Save to update the project file."
            ),
        ));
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
        let brand = ui.horizontal(|ui| {
            if let Some(texture) = &self.brand_icon {
                ui.add(
                    egui::Image::new(egui::load::SizedTexture::new(
                        texture.id(),
                        Vec2::splat(40.0),
                    ))
                    .corner_radius(CornerRadius::same(12)),
                );
            } else {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(12), p.primary);
            }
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
        let brand_response = ui
            .interact(
                brand.response.rect,
                ui.make_persistent_id("brand_home"),
                Sense::click(),
            )
            .on_hover_text(tr("Go to Overview (home) · Ctrl+1"));
        if brand_response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_stroke(
                brand.response.rect,
                CornerRadius::same(12),
                Stroke::new(1.0, p.outline_variant),
                StrokeKind::Inside,
            );
        }
        brand_response
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, "Sembery — Overview"));
        if brand_response.clicked() {
            self.view = View::Overview;
            sounds::play_tap();
        }
        ui.add_space(18.0);
        ui.label(
            RichText::new(tr("Workspace"))
                .size(11.0)
                .strong()
                .color(p.on_surface_variant),
        );
        ui.add_space(4.0);
        let mut clicked: Option<View> = None;
        for (view, icon, shortcut) in [
            (View::Overview, Icon::Overview, "Ctrl+1"),
            (View::Data, Icon::Data, "Ctrl+2"),
            (View::Model, Icon::Model, "Ctrl+3"),
            (View::Results, Icon::Results, "Ctrl+4"),
            (View::Analysis, Icon::Chart, "Ctrl+5"),
            (View::Report, Icon::Report, "Ctrl+6"),
        ] {
            let selected = self.view == view;
            let label = match view {
                View::Analysis => "Analysis".to_string(),
                _ => view.title().to_string(),
            };
            if nav_item(ui, p, icon, &label, selected)
                .on_hover_text(format!("{} ({shortcut})", label))
                .clicked()
            {
                clicked = Some(view);
            }
        }
        if let Some(view) = clicked {
            self.view = view;
        }
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        if nav_item(ui, p, Icon::Gear, tr("Settings"), self.prefs_open)
            .on_hover_text(tr("Settings (Ctrl+,)"))
            .clicked()
        {
            self.open_settings(self.settings_category);
        }
        ui.add_space(10.0);
        let card = soft_card(p).show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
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
                        RichText::new(tr(
                            "Open a project.json to load data, model and saved results.",
                        ))
                        .size(11.5)
                        .color(p.on_surface_variant),
                    );
                }
            });
        });
        let has_project = self.project.is_some();
        let card_response = ui
            .interact(
                card.response.rect,
                ui.make_persistent_id("nav_project_card"),
                Sense::click(),
            )
            .on_hover_text(if has_project {
                tr("Open Overview")
            } else {
                tr("Open a project")
            });
        if card_response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_stroke(
                card.response.rect,
                CornerRadius::same(16),
                Stroke::new(1.2, p.primary),
                StrokeKind::Inside,
            );
        }
        card_response.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                if has_project {
                    "Open Overview"
                } else {
                    "Open a project"
                },
            )
        });
        if card_response.clicked() {
            if has_project {
                self.view = View::Overview;
            } else {
                self.open_dialog();
            }
            sounds::play_tap();
        }
    }

    fn top_bar(&mut self, ui: &mut Ui, p: &Palette) {
        let title = self.view.title().to_string();
        let subtitle = self.view_subtitle();
        let ready = self.is_ready();
        let mut run_clicked = false;
        let mut bootstrap_clicked = false;
        let mut ipma_clicked = false;
        let mut predict_clicked = false;
        let mut all_analyses_clicked = false;
        let mut save_clicked = false;
        let mut save_as_clicked = false;
        let mut open_clicked = false;
        let mut close_project_clicked = false;
        let mut recent_clicked: Option<String> = None;
        let mut help_clicked = false;
        let mut update_clicked = false;
        let mut workspace_clicked = false;
        let recent_projects = self.recent.clone();
        let has_project = self.project.is_some();
        let update_chip = match &self.last_update_seen {
            UpdateState::Available(info) => Some((format!("Update v{}", info.version), false)),
            UpdateState::Ready(info, _) => Some((format!("Restart for v{}", info.version), true)),
            UpdateState::Downloading(version) | UpdateState::Verifying(version) => {
                Some((format!("Updating v{version}…"), false))
            }
            _ => None,
        };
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
                ui.spacing_mut().item_spacing.x = 6.0;
                if ready {
                    let calc = primary_button_icon(ui, p, Icon::Play, tr("Calculate"))
                        .on_hover_text(tr(
                            "Calculate: PLS-SEM algorithm or Bootstrapping (Ctrl+Enter)",
                        ));
                    let _ = egui::Popup::from_toggle_button_response(&calc)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                        .width(250.0)
                        .gap(6.0)
                        .frame(widgets::popup_frame(p))
                        .show(|ui| {
                            ui.set_min_width(234.0);
                            if ui.button(tr("PLS-SEM algorithm")).clicked() {
                                run_clicked = true;
                                ui.close();
                            }
                            if ui.button(tr("Bootstrapping")).clicked() {
                                bootstrap_clicked = true;
                                ui.close();
                            }
                            if ui
                                .button(tr("Importance-performance map analysis (IPMA)"))
                                .clicked()
                            {
                                ipma_clicked = true;
                                ui.close();
                            }
                            if ui.button(tr("PLSpredict / CVPAT")).clicked() {
                                predict_clicked = true;
                                ui.close();
                            }
                            ui.separator();
                            if ui.button(tr("All analyses...")).clicked() {
                                all_analyses_clicked = true;
                                ui.close();
                            }
                        });
                } else {
                    let _ = widgets::disabled_button(ui, p, tr("Calculate"));
                }
                if ready {
                    if icon_button(
                        ui,
                        p,
                        Icon::Save,
                        tr("Save project (Ctrl+S) · Shift+click: Save as (Ctrl+Shift+S)"),
                    )
                    .clicked()
                    {
                        if ui.input(|input| input.modifiers.shift) {
                            save_as_clicked = true;
                        } else {
                            save_clicked = true;
                        }
                    }
                } else {
                    let _ = widgets::icon_button_enabled(
                        ui,
                        p,
                        Icon::Save,
                        tr("Save project (open a project first)"),
                        false,
                    );
                }
                if icon_button(ui, p, Icon::Open, tr("Open project (Ctrl+O)")).clicked() {
                    open_clicked = true;
                }
                let project_menu = icon_button(ui, p, Icon::More, tr("Project actions"));
                let _ = egui::Popup::from_toggle_button_response(&project_menu)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(244.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(228.0);
                        ui.label(
                            RichText::new(tr("Project"))
                                .size(11.5)
                                .strong()
                                .color(p.on_surface_variant),
                        );
                        ui.separator();
                        if ui.button(tr("Open project…")).clicked() {
                            open_clicked = true;
                            ui.close();
                        }
                        if ui.button(tr("Workspace folder...")).clicked() {
                            workspace_clicked = true;
                            ui.close();
                        }
                        ui.menu_button(tr("Recent projects"), |ui| {
                            ui.set_min_width(250.0);
                            if recent_projects.is_empty() {
                                ui.add_enabled(false, egui::Button::new(tr("No recent projects")));
                            }
                            for entry in &recent_projects {
                                let exists = Path::new(entry).is_file();
                                let label = Path::new(entry)
                                    .file_name()
                                    .map(|name| name.to_string_lossy().to_string())
                                    .unwrap_or_else(|| entry.clone());
                                let button = ui.add_enabled(
                                    exists,
                                    egui::Button::new(if exists {
                                        label
                                    } else {
                                        format!("{label} ({})", tr("missing"))
                                    }),
                                );
                                if button.clicked() {
                                    recent_clicked = Some(entry.clone());
                                    ui.close();
                                }
                            }
                        });
                        ui.separator();
                        if ui
                            .add_enabled(has_project, egui::Button::new(tr("Close project")))
                            .on_hover_text(tr(
                                "Unload this project and return to Overview with recent projects",
                            ))
                            .clicked()
                        {
                            close_project_clicked = true;
                            ui.close();
                        }
                    });
                widgets::toolbar_divider(ui, p);
                if icon_button(ui, p, Icon::Help, tr("Keyboard shortcuts (F1)")).clicked() {
                    help_clicked = true;
                }
                if let Some((label, ready_to_restart)) = update_chip {
                    let tooltip = if ready_to_restart {
                        tr("Restart Sembery to finish updating")
                    } else {
                        tr("Open Settings → About & updates")
                    };
                    if widgets::chip(ui, p, &label, ready_to_restart)
                        .on_hover_text(tooltip)
                        .clicked()
                    {
                        update_clicked = true;
                    }
                }
            });
        });
        if run_clicked {
            self.run_pls();
        }
        if bootstrap_clicked {
            self.run_bootstrap();
        }
        if ipma_clicked {
            let mut form = self.form.clone();
            form.kind = AnalysisKind::Ipma;
            self.open_calculation_dialog(form);
        }
        if predict_clicked {
            let mut form = self.form.clone();
            form.kind = AnalysisKind::Predict;
            self.open_calculation_dialog(form);
        }
        if all_analyses_clicked {
            self.view = View::Analysis;
        }
        if save_clicked {
            self.save_project(false);
        }
        if save_as_clicked {
            self.save_project(true);
        }
        if open_clicked {
            self.open_dialog();
        }
        if workspace_clicked {
            if self.prefs.workspace_folder.is_none() {
                self.choose_workspace_folder();
            }
            if self.prefs.workspace_folder.is_some() {
                self.open_workspace_browser();
            }
        }
        if let Some(path) = recent_clicked {
            self.request_open_project(PathBuf::from(path));
        }
        if close_project_clicked {
            self.request_close_project();
        }
        if help_clicked
            && !self.prefs_open
            && !self.close_confirm_open
            && !self.recovery_open
            && self.save_conflict.is_none()
        {
            self.shortcuts_open = !self.shortcuts_open;
        }
        if update_clicked && matches!(self.last_update_seen, UpdateState::Ready(..)) {
            let ctx = ui.ctx().clone();
            self.apply_update_and_restart(&ctx);
        } else if update_clicked {
            self.open_settings(SettingsCategory::About);
        }
    }

    fn overview_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(project) = self.project.as_ref() else {
            ui.add_space(20.0);
            let mut open_clicked = false;
            let mut import_clicked = false;
            let mut workspace_clicked = false;
            let mut paste_clicked = false;
            let mut new_project_clicked = false;
            let recent = self.recent.clone();
            let mut open_recent: Option<String> = None;
            let mut remove_recent: Option<String> = None;
            let mut reveal_recent: Option<String> = None;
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
                        new_project_clicked = outlined_button(ui, p, tr("New project")).clicked();
                        import_clicked = outlined_button(ui, p, tr("Import data file")).clicked();
                        workspace_clicked = outlined_button(ui, p, tr("Workspace...")).clicked();
                        paste_clicked = outlined_button(ui, p, tr("Paste data")).clicked();
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(tr("Tip: drop a project.json or data file (CSV, Excel, SPSS) anywhere in this window. Ctrl+O opens a project."))
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(tr(
                            "Workflow: 1) Import data  2) In Model, select indicators and create a construct  3) Connect constructs  4) Calculate (PLS-SEM algorithm)  5) Review Results and export a Report.",
                        ))
                        .size(12.0)
                        .color(p.on_surface_variant),
                    );
                    if !recent.is_empty() {
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr("Recent projects"))
                                .size(13.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        for entry in recent.iter().take(8) {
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
                                let response = response.on_hover_text(if exists {
                                    tr("Click: open project · Right-click: more actions")
                                } else {
                                    tr("File not found · Right-click to remove from recents")
                                });
                                if response.hovered() {
                                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                }
                                if response.clicked() && exists {
                                    open_recent = Some(entry.clone());
                                }
                                let entry_owned = entry.clone();
                                let entry_menu = entry.clone();
                                let exists_menu = exists;
                                response.context_menu(|ui| {
                                    if exists_menu && ui.button("Open project").clicked() {
                                        open_recent = Some(entry_menu.clone());
                                        ui.close();
                                    }
                                    if exists_menu && ui.button("Show in folder").clicked() {
                                        reveal_recent = Some(entry_menu.clone());
                                        ui.close();
                                    }
                                    if ui.button("Remove from recent list").clicked() {
                                        remove_recent = Some(entry_owned.clone());
                                        ui.close();
                                    }
                                });
                            });
                        }
                    }
                    ui.add_space(6.0);
                });
            });
            if open_clicked {
                self.open_dialog();
            }
            if new_project_clicked {
                self.new_project_dialog = Some(NameDialogDraft {
                    name: String::new(),
                    error: None,
                });
            }
            if import_clicked {
                self.import_data_dialog();
            }
            if paste_clicked {
                self.paste_data_from_clipboard();
            }
            if workspace_clicked {
                if self.prefs.workspace_folder.is_none() {
                    self.choose_workspace_folder();
                }
                if self.prefs.workspace_folder.is_some() {
                    self.open_workspace_browser();
                }
            }
            if let Some(path) = remove_recent {
                self.recent.retain(|item| item != &path);
                self.persist_recent();
                self.status = Some((Tone::Info, "Removed project from recent list.".into()));
            }
            if let Some(path) = reveal_recent {
                diagnostics::reveal_path(Path::new(&path));
            }
            if let Some(path) = open_recent {
                self.request_open_project(PathBuf::from(path));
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
        let mut launcher_clicked = false;
        let mut export_clicked = false;
        let mut open_result: Option<String> = None;
        let mut open_results_all = false;
        let mut open_clicked = false;
        let mut switch_project_clicked = false;
        let mut close_project_clicked = false;
        let mut import_clicked = false;
        let mut open_view: Option<View> = None;
        let mut summary_click: Option<ModelSummaryClick> = None;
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
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if self.dataset.is_none()
                        && tonal_button_icon(ui, p, Icon::Data, tr("Import data file")).clicked()
                    {
                        import_clicked = true;
                    }
                    if tonal_button_icon(ui, p, Icon::Chart, tr("Open analysis launcher")).clicked() {
                        launcher_clicked = true;
                    }
                    if outlined_button(ui, p, tr("Report & export")).clicked() {
                        export_clicked = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let more_response = icon_button(
                            ui,
                            p,
                            Icon::More,
                            tr("More project actions"),
                        );
                        let _ = egui::Popup::from_toggle_button_response(&more_response)
                            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                            .width(216.0)
                            .gap(6.0)
                            .frame(widgets::popup_frame(p))
                            .show(|ui| {
                                ui.set_min_width(200.0);
                                if ui.button(tr("Open another project…")).clicked() {
                                    switch_project_clicked = true;
                                    ui.close();
                                }
                                if ui.button(tr("Import data file…")).clicked() {
                                    import_clicked = true;
                                    ui.close();
                                }
                                if ui.button(tr("Open project folder")).clicked() {
                                    open_clicked = true;
                                    ui.close();
                                }
                                ui.separator();
                                if ui.button(tr("Close project")).clicked() {
                                    close_project_clicked = true;
                                    ui.close();
                                }
                            });
                    });
                });
            });
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                if stat_tile(
                    ui,
                    p,
                    Icon::Data,
                    tr("Observations"),
                    &n.to_string(),
                    "rows in the dataset",
                )
                .on_hover_text(tr("Open Data"))
                .clicked()
                {
                    open_view = Some(View::Data);
                }
                if stat_tile(
                    ui,
                    p,
                    Icon::Sliders,
                    tr("Columns"),
                    &columns.to_string(),
                    "observed variables",
                )
                .on_hover_text(tr("Open Data"))
                .clicked()
                {
                    open_view = Some(View::Data);
                }
                if stat_tile(
                    ui,
                    p,
                    Icon::Model,
                    tr("Constructs"),
                    &constructs.to_string(),
                    "composites in the model",
                )
                .on_hover_text(tr("Open Model"))
                .clicked()
                {
                    open_view = Some(View::Model);
                }
                if stat_tile(
                    ui,
                    p,
                    Icon::Connect,
                    tr("Paths"),
                    &paths.to_string(),
                    "structural relationships",
                )
                .on_hover_text(tr("Open Model"))
                .clicked()
                {
                    open_view = Some(View::Model);
                }
                if stat_tile(
                    ui,
                    p,
                    Icon::Results,
                    tr("Saved analyses"),
                    &saved.to_string(),
                    "result files on disk",
                )
                .on_hover_text(tr("Open Results"))
                .clicked()
                {
                    open_view = Some(View::Results);
                }
            });
            ui.add_space(20.0);
            if ui.available_width() > 980.0 {
                ui.columns(2, |columns| {
                    summary_click =
                        model_summary_card(&mut columns[0], p, &construct_names, &path_rows);
                    quick_actions_card(
                        &mut columns[1],
                        p,
                        &saved_files,
                        &mut open_result,
                        &mut open_results_all,
                    );
                });
            } else {
                summary_click = model_summary_card(ui, p, &construct_names, &path_rows);
                ui.add_space(14.0);
                quick_actions_card(
                    ui,
                    p,
                    &saved_files,
                    &mut open_result,
                    &mut open_results_all,
                );
            }
            ui.add_space(14.0);
            let mut settings_changed = false;
            let mut toggle_pls_settings = false;
            let pls_open = self.overview_pls_settings_open;
            let pls_summary = self.project.as_ref().map(|project| {
                format!(
                    "{} · tol {:.0e} · max {} · {}",
                    match project.options.weighting {
                        WeightingScheme::Path => tr("Path weighting"),
                        WeightingScheme::Factor => tr("Factor weighting"),
                        WeightingScheme::Pca => "PCA",
                    },
                    project.options.tolerance,
                    project.options.max_iterations,
                    if project.options.standardize {
                        tr("standardised")
                    } else {
                        tr("raw")
                    }
                )
            });
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let arrow = if pls_open { "▾" } else { "▸" };
                    let toggle = ui
                        .add(
                            egui::Button::new(
                                RichText::new(format!("{arrow} {}", tr("PLS algorithm settings")))
                                    .size(15.0)
                                    .strong()
                                    .color(p.on_surface),
                            )
                            .frame(false),
                        )
                        .on_hover_text(tr("Show or hide PLS algorithm settings"));
                    if toggle.clicked() {
                        toggle_pls_settings = true;
                    }
                    if let Some(summary) = &pls_summary {
                        ui.label(
                            RichText::new(summary)
                                .size(11.5)
                                .color(p.on_surface_variant),
                        );
                    }
                    widgets::hint_icon(
                        ui,
                        p,
                        tr("Applied the next time the model is estimated."),
                    );
                });
                if pls_open {
                if let Some(project) = self.project.as_mut() {
                    ui.add_space(8.0);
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
                }
            });
            if toggle_pls_settings {
                self.overview_pls_settings_open = !self.overview_pls_settings_open;
            }
            if settings_changed {
                self.mark_dirty();
            }
        });
        if launcher_clicked {
            self.view = View::Analysis;
        }
        if open_results_all {
            self.view = View::Results;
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
        if switch_project_clicked {
            self.open_dialog();
        }
        if close_project_clicked {
            self.request_close_project();
        }
        if import_clicked {
            self.import_data_dialog();
        }
        if let Some(view) = open_view {
            self.view = view;
        }
        if let Some(click) = summary_click {
            match click {
                ModelSummaryClick::Construct(name) => {
                    self.selected_construct = Some(name.clone());
                    self.selected_set = vec![name.clone()];
                    self.rename_buffer = name;
                    self.selected_path = None;
                    self.rename_focus = false;
                    self.view = View::Model;
                }
                ModelSummaryClick::Path(index) => {
                    self.selected_path = Some(index);
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.view = View::Model;
                }
            }
        }
        if let Some(file) = open_result {
            self.results_file = file;
            self.view = View::Results;
        }
    }

    fn data_display_rows(&self) -> Vec<usize> {
        let Some(dataset) = self.dataset.as_ref() else {
            return Vec::new();
        };
        let visible_columns: Vec<usize> = dataset
            .columns
            .iter()
            .enumerate()
            .filter(|(_, name)| !self.hidden_columns.contains(name))
            .map(|(index, _)| index)
            .collect();
        let filter_lower = self.data_filter.trim().to_lowercase();
        let mut rows: Vec<usize> = (0..dataset.n_obs())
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
        if let Some(column) = dataset
            .columns
            .iter()
            .position(|name| name == &self.data_sort_column)
        {
            let asc = self.data_sort_asc;
            rows.sort_by(|&left, &right| {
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
        rows
    }

    /// Filtered/sorted row order cached by dataset revision, filter, hidden
    /// columns and sort. Returns shared handles so scrolling/hovering does not
    /// recompute or copy the full row index list every frame.
    fn cached_display_rows(&mut self) -> (Rc<Vec<usize>>, Rc<HashSet<usize>>) {
        if self.dataset.is_none() {
            return (Rc::new(Vec::new()), Rc::new(HashSet::new()));
        }
        let key = DataRowsKey {
            revision: self.data_revision,
            filter: self.data_filter.clone(),
            hidden_columns: self.hidden_columns.clone(),
            sort_column: self.data_sort_column.clone(),
            sort_asc: self.data_sort_asc,
        };
        if let Some(cache) = self.data_rows_cache.as_ref() {
            if cache.key == key {
                return (Rc::clone(&cache.rows), Rc::clone(&cache.row_set));
            }
        }
        let rows = Rc::new(self.data_display_rows());
        let row_set = Rc::new(rows.iter().copied().collect::<HashSet<usize>>());
        self.data_rows_generation = self.data_rows_generation.wrapping_add(1);
        let generation = self.data_rows_generation;
        self.data_rows_cache = Some(DataRowsCache {
            key,
            rows: Rc::clone(&rows),
            row_set: Rc::clone(&row_set),
            generation,
        });
        (rows, row_set)
    }

    fn data_view(&mut self, ui: &mut Ui, p: &Palette) {
        if self.dataset.is_none() {
            empty_state(
                ui,
                p,
                Icon::Data,
                tr("No dataset loaded"),
                "Open a project with a CSV, Excel or SPSS data file to inspect observations here.",
            );
            return;
        }
        let (rows_filtered, row_set) = self.cached_display_rows();
        let Some(dataset) = self.dataset.take() else {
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
        let strategy = self
            .project
            .as_ref()
            .map(|project| project.missing_strategy.label().to_string());
        let construct_count = self
            .project
            .as_ref()
            .map(|project| project.model.constructs.len())
            .unwrap_or(0);
        let has_pls_result = self.results.contains_key("results.json");
        let mut goto_model = false;
        let mut goto_analysis = false;
        let mut goto_results = false;
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr("Workflow"))
                        .size(12.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                widgets::badge(ui, p, tr("1 Import data"), Tone::Success);
                if widgets::chip(
                    ui,
                    p,
                    tr("2 Build model"),
                    construct_count > 0,
                )
                .on_hover_text(tr("Open the Model editor to create constructs and indicators"))
                .clicked()
                {
                    goto_model = true;
                }
                if widgets::chip(
                    ui,
                    p,
                    tr("3 Calculate"),
                    has_pls_result,
                )
                .on_hover_text(tr("Open Calculate to run the PLS-SEM algorithm or Bootstrapping"))
                .clicked()
                {
                    if construct_count > 0 {
                        goto_analysis = true;
                    } else {
                        goto_model = true;
                    }
                }
                if widgets::chip(
                    ui,
                    p,
                    tr("4 Review results"),
                    has_pls_result,
                )
                .clicked()
                {
                    goto_results = true;
                }
                if construct_count == 0 {
                    ui.label(
                        RichText::new(tr(
                            "Next: open Model, select indicators on the left, create a construct, then Calculate.",
                        ))
                        .size(12.0)
                        .color(p.on_surface_variant),
                    );
                }
            });
        });
        ui.add_space(6.0);
        let preview = self.project.as_ref().and_then(|project| {
            let dir = self.project_dir.as_ref()?;
            let data_path = project.data_path(&dir.join("project.json"));
            let path = if data_path.exists() {
                data_path
            } else {
                PathBuf::from(&project.data)
            };
            preview_data_with_options(&path, &project.import_options()).ok()
        });
        let missing_counts = self
            .project
            .as_ref()
            .map(|project| source_missing_counts(project, &dataset, preview.as_ref()))
            .unwrap_or_default();
        let missing_total: usize = missing_counts.iter().sum();
        let current_tab = self.data_tab;
        let mut tab_clicked: Option<DataTab> = None;
        let mut back_clicked = false;
        let mut data_setup_clicked = false;
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                if outlined_button(ui, p, tr("Back")).clicked() {
                    back_clicked = true;
                }
                ui.label(
                    RichText::new(format!(
                        "Indicators {}   ·   Samples {}   ·   Missing values {}",
                        dataset.n_vars(),
                        n,
                        missing_total
                    ))
                    .size(12.5)
                    .strong()
                    .color(p.on_surface),
                );
                ui.add_space(8.0);
                for (tab, label) in [
                    (DataTab::Indicators, tr("Indicators")),
                    (DataTab::Correlations, tr("Correlations")),
                    (DataTab::DataGroups, tr("Data groups")),
                    (DataTab::RawData, tr("Raw data")),
                ] {
                    if widgets::chip(ui, p, label, current_tab == tab).clicked() {
                        tab_clicked = Some(tab);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if outlined_button(ui, p, tr("Setup")).clicked() {
                        data_setup_clicked = true;
                    }
                });
            });
        });
        if let Some(tab) = tab_clicked {
            self.data_tab = tab;
        }
        if back_clicked {
            self.dataset = Some(dataset);
            self.view = View::Overview;
            return;
        }
        if data_setup_clicked {
            self.dataset = Some(dataset);
            self.open_current_data_setup();
            return;
        }
        if self.data_tab != DataTab::RawData {
            let mut copied_status: Option<String> = None;
            let mut group_use_clicked = false;
            let mut group_generate_clicked = false;
            let mut group_clear_clicked = false;
            let mut named_group_save_clicked = false;
            let mut named_group_apply: Option<String> = None;
            let mut named_group_delete: Option<String> = None;
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.data_tab {
                    DataTab::Indicators => {
                        if let Some(project) = self.project.as_ref() {
                            let (headers, rows) =
                                indicator_statistics_table(&dataset, project, Some(&missing_counts));
                            ui.label(
                                RichText::new(tr(
                                    "Scale min/max come from data setup · Observed min/max and SD screen the data (SD below ~0.5 signals trouble on a 1–5 scale).",
                                ))
                                .size(11.5)
                                .color(p.on_surface_variant),
                            );
                            ui.add_space(4.0);
                            copied_status = widgets::render_table_tones(
                                ui,
                                p,
                                "data_indicators",
                                &headers,
                                &rows,
                                500,
                                None,
                            );
                        }
                    }
                    DataTab::Correlations => {
                        let (headers, rows) = correlation_table(&dataset);
                        ui.label(
                            RichText::new(tr(
                                "Pearson correlations between indicators (pairwise-complete observations).",
                            ))
                            .size(11.5)
                            .color(p.on_surface_variant),
                        );
                        ui.add_space(4.0);
                        copied_status = widgets::render_table_tones(
                            ui,
                            p,
                            "data_correlations",
                            &headers,
                            &rows,
                            500,
                            None,
                        );
                    }
                    DataTab::DataGroups => {
                        field_label(ui, p, tr("Group column"));
                        ui.horizontal_wrapped(|ui| {
                            for column in &columns {
                                if widgets::chip(
                                    ui,
                                    p,
                                    column,
                                    self.data_group_source == *column,
                                )
                                .clicked()
                                {
                                    self.data_group_source = column.clone();
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if outlined_button(ui, p, tr("Use as group column")).clicked() {
                                group_use_clicked = true;
                            }
                            ui.label(RichText::new(tr("Groups")).size(12.0));
                            ui.add(
                                egui::DragValue::new(&mut self.data_group_count)
                                    .range(2..=6)
                                    .speed(0.1),
                            );
                            if tonal_button(ui, p, tr("Generate groups")).clicked() {
                                group_generate_clicked = true;
                            }
                            if self.generated_group_column.is_some()
                                && outlined_button(ui, p, tr("Clear groups")).clicked()
                            {
                                group_clear_clicked = true;
                            }
                        });
                        ui.add_space(6.0);
                        if let Some(name) = &self.generated_group_column {
                            ui.label(
                                RichText::new(format!(
                                    "{} active · balanced groups column {name}",
                                    tr("Generated groups")
                                ))
                                .size(12.0)
                                .color(p.success),
                            );
                        }
                        let active_group = self.form.group_column.clone();
                        if active_group.is_empty() {
                            ui.label(
                                RichText::new(tr(
                                    "No group column selected yet. Choose a column above or generate groups.",
                                ))
                                .size(12.0)
                                .color(p.on_surface_variant),
                            );
                        } else {
                            let counts = group_counts(&dataset, &active_group);
                            let rows: Vec<Vec<String>> = counts
                                .iter()
                                .map(|(group, count)| vec![group.clone(), count.to_string()])
                                .collect();
                            let plain_headers = vec![
                                tr("Group").to_string(),
                                tr("Cases").to_string(),
                            ];
                            ui.label(
                                RichText::new(format!(
                                    "{}: {active_group}",
                                    tr("Active group column")
                                ))
                                .size(12.0)
                                .color(p.on_surface_variant),
                            );
                            ui.add_space(4.0);
                            copied_status = widgets::render_table_tones(
                                ui,
                                p,
                                "data_groups",
                                &plain_headers,
                                &rows,
                                500,
                                None,
                            );
                        }
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);
                        field_label(ui, p, tr("Named data group sets"));
                        ui.horizontal_wrapped(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.named_group_name)
                                    .desired_width(170.0)
                                    .hint_text(tr("Group set name")),
                            );
                            if tonal_button(ui, p, tr("Save named group")).clicked() {
                                named_group_save_clicked = true;
                            }
                            let source = if self.data_group_source.is_empty() {
                                tr("choose a group column above")
                            } else {
                                self.data_group_source.as_str()
                            };
                            ui.label(
                                RichText::new(format!("{}: {source}", tr("Source column")))
                                    .size(11.5)
                                    .color(p.on_surface_variant),
                            );
                        });
                        let saved_groups: Vec<(String, usize)> = self
                            .project
                            .as_ref()
                            .map(|project| {
                                project
                                    .named_groups
                                    .iter()
                                    .map(|(name, labels)| (name.clone(), labels.len()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        if saved_groups.is_empty() {
                            ui.label(
                                RichText::new(tr(
                                    "No named group sets saved yet. Saved sets persist in project.json and can be applied as group columns for MGA, MICOM and CB-SEM MGA.",
                                ))
                                .size(11.5)
                                .color(p.on_surface_variant),
                            );
                        } else {
                            for (name, cases) in &saved_groups {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("{name} · {cases}"))
                                            .size(12.0)
                                            .color(p.on_surface),
                                    );
                                    if outlined_button(ui, p, tr("Apply")).clicked() {
                                        named_group_apply = Some(name.clone());
                                    }
                                    if outlined_button(ui, p, tr("Delete")).clicked() {
                                        named_group_delete = Some(name.clone());
                                    }
                                });
                            }
                        }
                    }
                    DataTab::RawData => {}
                }
            });
            self.dataset = Some(dataset);
            if let Some(copied) = copied_status {
                self.status = Some((Tone::Success, format!("Copied {copied} to clipboard.")));
            }
            if group_use_clicked {
                self.use_group_source();
            }
            if group_generate_clicked {
                self.generate_data_groups();
            }
            if group_clear_clicked {
                self.clear_data_groups();
            }
            if named_group_save_clicked {
                self.save_named_group_from_source();
            }
            if let Some(name) = named_group_apply {
                self.apply_named_group(&name);
            }
            if let Some(name) = named_group_delete {
                self.delete_named_group(&name);
            }
            return;
        }
        let mut import_clicked = false;
        let mut export_clicked = false;
        let mut reset_view = false;
        let mut paste_data_clicked = false;
        let mut use_group = false;
        let mut generate_groups = false;
        let mut clear_groups = false;
        let hidden_count = self.hidden_columns.len();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            ui.horizontal(|ui| {
                widgets::search_field(
                    ui,
                    p,
                    "data_filter",
                    &mut self.data_filter,
                    tr("Search rows…"),
                    216.0,
                );
                // Columns popover (Airtable-style hide/show fields, kept open
                // while toggling so several columns can be changed at once).
                let columns_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    tr("Columns"),
                    Some(Icon::Columns),
                    hidden_count > 0,
                    if hidden_count > 0 {
                        format!(
                            "{} of {} columns shown · click to show or hide columns",
                            columns.len().saturating_sub(hidden_count),
                            columns.len()
                        )
                    } else {
                        format!("Show or hide columns ({} total)", columns.len())
                    },
                );
                let _ = egui::Popup::from_toggle_button_response(&columns_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(238.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(222.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Visible columns"))
                                    .size(12.5)
                                    .strong()
                                    .color(p.on_surface),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if hidden_count > 0
                                    && ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(tr("Show all"))
                                                    .size(12.0)
                                                    .color(p.primary),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                {
                                    self.hidden_columns.clear();
                                }
                            });
                        });
                        ui.separator();
                        ScrollArea::vertical()
                            .id_salt("data_columns_popup")
                            .max_height(270.0)
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                for column in &columns {
                                    let mut visible = !self.hidden_columns.contains(column);
                                    if ui
                                        .checkbox(
                                            &mut visible,
                                            RichText::new(column).size(12.5).color(p.on_surface),
                                        )
                                        .changed()
                                    {
                                        if visible {
                                            self.hidden_columns.retain(|item| item != column);
                                        } else if !self.hidden_columns.contains(column) {
                                            self.hidden_columns.push(column.clone());
                                        }
                                    }
                                }
                            });
                    });
                // Sort popover: one place for column, direction and reset.
                let sort_active = !self.data_sort_column.is_empty();
                let sort_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    tr("Sort"),
                    Some(Icon::Sort),
                    sort_active,
                    if sort_active {
                        format!(
                            "Sorted by {} ({})",
                            self.data_sort_column,
                            if self.data_sort_asc {
                                "ascending"
                            } else {
                                "descending"
                            }
                        )
                    } else {
                        tr("Sort rows by a column").to_string()
                    },
                );
                let _ = egui::Popup::from_toggle_button_response(&sort_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(226.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(210.0);
                        ui.label(
                            RichText::new(tr("Sort rows"))
                                .size(12.5)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.horizontal(|ui| {
                            if widgets::chip(ui, p, tr("Ascending"), self.data_sort_asc).clicked() {
                                self.data_sort_asc = true;
                            }
                            if widgets::chip(ui, p, tr("Descending"), !self.data_sort_asc)
                                .clicked()
                            {
                                self.data_sort_asc = false;
                            }
                        });
                        ui.separator();
                        ScrollArea::vertical()
                            .id_salt("data_sort_popup")
                            .max_height(250.0)
                            .show(ui, |ui| {
                                if ui
                                    .selectable_label(
                                        self.data_sort_column.is_empty(),
                                        tr("Dataset order"),
                                    )
                                    .clicked()
                                {
                                    self.data_sort_column.clear();
                                    self.data_page = 0;
                                }
                                for column in &columns {
                                    if ui
                                        .selectable_label(
                                            self.data_sort_column == *column,
                                            column,
                                        )
                                        .clicked()
                                    {
                                        self.data_sort_column = column.clone();
                                        self.data_page = 0;
                                    }
                                }
                            });
                    });
                // Group popover: group column, balanced group generation and reset.
                let group_active = self.generated_group_column.is_some();
                let group_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    tr("Group"),
                    Some(Icon::Group),
                    group_active,
                    if let Some(name) = &self.generated_group_column {
                        format!("Grouped by {name}")
                    } else {
                        tr("Create or clear data groups").to_string()
                    },
                );
                let _ = egui::Popup::from_toggle_button_response(&group_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(244.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(228.0);
                        ui.label(
                            RichText::new(tr("Group column"))
                                .size(12.5)
                                .strong()
                                .color(p.on_surface),
                        );
                        ScrollArea::vertical()
                            .id_salt("data_group_popup")
                            .max_height(150.0)
                            .show(ui, |ui| {
                                for column in &columns {
                                    if ui
                                        .selectable_label(
                                            self.data_group_source == *column,
                                            column,
                                        )
                                        .clicked()
                                    {
                                        self.data_group_source = column.clone();
                                    }
                                }
                            });
                        ui.add_space(2.0);
                        if outlined_button(ui, p, tr("Use as group column")).clicked() {
                            use_group = true;
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr("Groups"))
                                    .size(12.0)
                                    .color(p.on_surface_variant),
                            );
                            ui.add(
                                egui::DragValue::new(&mut self.data_group_count)
                                    .range(2..=6)
                                    .speed(0.1),
                            );
                            if tonal_button(ui, p, tr("Generate groups")).clicked() {
                                generate_groups = true;
                            }
                        });
                        if let Some(name) = &self.generated_group_column {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{name} active"))
                                        .size(11.5)
                                        .color(p.success),
                                );
                                if outlined_button(ui, p, tr("Clear groups")).clicked() {
                                    clear_groups = true;
                                }
                            });
                        }
                    });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let more_response = icon_button(ui, p, Icon::More, tr("More data actions"));
                    let _ = egui::Popup::from_toggle_button_response(&more_response)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .width(220.0)
                        .gap(6.0)
                        .frame(widgets::popup_frame(p))
                        .show(|ui| {
                            ui.set_min_width(204.0);
                            if ui.button(tr("Import data file…")).clicked() {
                                import_clicked = true;
                                ui.close();
                            }
                            if ui.button(tr("Export CSV…")).clicked() {
                                export_clicked = true;
                                ui.close();
                            }
                            ui.separator();
                            if ui.button(tr("Reset table view")).clicked() {
                                reset_view = true;
                                ui.close();
                            }
                            if ui.button(tr("Data setup...")).clicked() {
                                data_setup_clicked = true;
                                ui.close();
                            }
                            if ui.button(tr("Paste data from clipboard...")).clicked() {
                                paste_data_clicked = true;
                                ui.close();
                            }
                            if let Some(strategy) = &strategy {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("Missing values: {strategy}"))
                                        .size(11.5)
                                        .color(p.on_surface_variant),
                                );
                            }
                        });
                    widgets::hint_icon(
                        ui,
                        p,
                        "Click a row to select · Shift+click range · Ctrl+click toggle · Double-click copies a cell · Right-click for actions · Click a header to sort · Shift+click a header for summary",
                    );
                });
            });
        });
        if reset_view {
            self.data_filter.clear();
            self.data_sort_column.clear();
            self.data_sort_asc = true;
            self.data_summary_column.clear();
            self.hidden_columns.clear();
            self.data_page = 0;
        }
        ui.add_space(8.0);
        // Visible columns, row filter and sorting.
        let visible_columns: Vec<usize> = columns
            .iter()
            .enumerate()
            .filter(|(_, name)| !self.hidden_columns.contains(name))
            .map(|(index, _)| index)
            .collect();
        // Selection always tracks rows that are currently shown: filtering rows
        // out drops them from the selection so counts and copies stay honest.
        if !self.data_selected_rows.is_empty() {
            self.data_selected_rows.retain(|row| row_set.contains(row));
        }
        if self
            .data_row_anchor
            .is_some_and(|row| !row_set.contains(&row))
        {
            self.data_row_anchor = None;
        }
        let selected_display_rows: Vec<usize> = rows_filtered
            .iter()
            .copied()
            .filter(|row| self.data_selected_rows.contains(row))
            .collect();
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
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(column_summary_text(&self.data_summary_column, &values))
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                    if icon_button(ui, p, Icon::Close, tr("Clear column summary")).clicked() {
                        self.data_summary_column.clear();
                    }
                });
                ui.add_space(4.0);
            }
        }
        let per_page = self.data_rows_per_page.max(1);
        let pages = filtered_count.div_ceil(per_page).max(1);
        if self.data_page >= pages {
            self.data_page = pages - 1;
        }
        let start = (self.data_page * per_page).min(filtered_count);
        let end = (start + per_page).min(filtered_count);
        let mut prev = false;
        let mut next = false;
        let mut new_per_page = self.data_rows_per_page;
        let mut copy_selected_rows = false;
        let mut clear_row_selection = false;
        let mut row_action: Option<DataRowAction> = None;
        let mut header_action: Option<DataHeaderAction> = None;
        let mut sort_click: Option<(String, bool)> = None;
        let mut summary_click: Option<usize> = None;
        let header_font = FontId::proportional(11.5);
        let cell_font = FontId::monospace(12.5);
        let row_num_width = 60.0;
        // Column widths only depend on the visible columns and the current
        // page/filter/sort. Cache them so hover, scrolling and pointer motion
        // never re-measure every header/cell with the text layout engine.
        let rows_generation = self
            .data_rows_cache
            .as_ref()
            .map(|cache| cache.generation)
            .unwrap_or(0);
        let widths_cached = self.data_width_cache.as_ref().is_some_and(|cache| {
            cache.rows_generation == rows_generation
                && cache.revision == self.data_revision
                && cache.visible_columns == visible_columns
                && cache.start == start
                && cache.end == end
        });
        let column_widths: Vec<f32> = if widths_cached {
            self.data_width_cache
                .as_ref()
                .map(|cache| cache.widths.clone())
                .unwrap_or_default()
        } else {
            let mut widths: Vec<f32> = Vec::with_capacity(visible_columns.len());
            let sample_rows = &rows_filtered[start.min(filtered_count)..end.min(filtered_count)];
            for &column in &visible_columns {
                let mut width = ui
                    .painter()
                    .layout_no_wrap(
                        columns[column].to_uppercase(),
                        header_font.clone(),
                        p.on_surface_variant,
                    )
                    .size()
                    .x
                    + 30.0;
                for &row_index in sample_rows.iter().take(80) {
                    let cell_text = format_cell(dataset.rows[row_index][column]);
                    let cell_width = ui
                        .painter()
                        .layout_no_wrap(cell_text, cell_font.clone(), p.on_surface)
                        .size()
                        .x
                        + 28.0;
                    width = width.max(cell_width);
                }
                widths.push(width.clamp(76.0, 300.0));
            }
            self.data_width_cache = Some(DataWidthCache {
                rows_generation,
                revision: self.data_revision,
                visible_columns: visible_columns.clone(),
                start,
                end,
                widths: widths.clone(),
            });
            widths
        };
        let mut column_offsets: Vec<f32> = Vec::with_capacity(column_widths.len() + 1);
        column_offsets.push(0.0);
        for width in &column_widths {
            let next = column_offsets.last().copied().unwrap_or(0.0) + *width;
            column_offsets.push(next);
        }
        let total_width = row_num_width + column_widths.iter().sum::<f32>() + 16.0;
        let selected_rows_snapshot = selected_display_rows.clone();
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if filtered_count == 0 {
                ui.label(
                    RichText::new(tr("No rows match the current filter."))
                        .size(13.0)
                        .color(p.on_surface_variant),
                );
                return;
            }
            let max_height = (ui.available_height() - 58.0).max(200.0);
            egui::ScrollArea::both()
                .id_salt("data_scroll")
                .max_height(max_height)
                .show(ui, |ui| {
                    ui.set_min_width(total_width);
                    let clip = ui.clip_rect();
                    let (header_rect, _) =
                        ui.allocate_exact_size(Vec2::new(total_width, 32.0), Sense::hover());
                    let painter = ui.painter().clone();
                    painter.text(
                        Pos2::new(
                            header_rect.left() + row_num_width * 0.5,
                            header_rect.center().y,
                        ),
                        Align2::CENTER_CENTER,
                        "#",
                        header_font.clone(),
                        p.on_surface_variant,
                    );
                    let col_range = visible_column_range(
                        &column_offsets,
                        header_rect.left() + row_num_width,
                        clip.left(),
                        clip.right(),
                    );
                    for visible_index in col_range.clone() {
                        let column = visible_columns[visible_index];
                        let cell = Rect::from_min_size(
                            Pos2::new(
                                header_rect.left() + row_num_width + column_offsets[visible_index],
                                header_rect.top(),
                            ),
                            Vec2::new(column_widths[visible_index], header_rect.height()),
                        );
                        let response = ui.interact(
                            cell,
                            ui.make_persistent_id(("data_header", column)),
                            Sense::click(),
                        );
                        let sorted = self.data_sort_column == columns[column];
                        let summarized = self.data_summary_column == columns[column];
                        if response.hovered() {
                            painter.rect_filled(
                                cell.shrink2(Vec2::new(1.0, 3.0)),
                                CornerRadius::same(6),
                                mix(p.surface, p.surface_container, 0.8),
                            );
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if summarized {
                            painter.circle_filled(
                                Pos2::new(cell.left() + 9.0, cell.center().y),
                                2.5,
                                p.primary,
                            );
                        }
                        let arrow = if sorted {
                            if self.data_sort_asc { " ^" } else { " v" }
                        } else {
                            ""
                        };
                        let label = format!("{}{}", columns[column].to_uppercase(), arrow);
                        painter.with_clip_rect(cell).text(
                            Pos2::new(
                                cell.left() + if summarized { 17.0 } else { 10.0 },
                                cell.center().y,
                            ),
                            Align2::LEFT_CENTER,
                            label,
                            header_font.clone(),
                            if sorted {
                                p.primary
                            } else {
                                p.on_surface_variant
                            },
                        );
                        let response = response.on_hover_text(
                            "Click: sort · Shift+click: column summary · Right-click: more",
                        );
                        if response.clicked() {
                            let shift = ui.input(|input| input.modifiers.shift);
                            if shift {
                                summary_click = Some(column);
                            } else {
                                let asc = if self.data_sort_column == columns[column] {
                                    !self.data_sort_asc
                                } else {
                                    true
                                };
                                sort_click = Some((columns[column].clone(), asc));
                            }
                        }
                        let column_name = columns[column].clone();
                        let header_can_hide = visible_columns.len() > 1;
                        response.context_menu(|ui| {
                            ui.label(RichText::new(&column_name).strong());
                            ui.separator();
                            if ui.button("Sort ascending").clicked() {
                                header_action = Some(DataHeaderAction::SortAsc(column));
                                ui.close();
                            }
                            if ui.button("Sort descending").clicked() {
                                header_action = Some(DataHeaderAction::SortDesc(column));
                                ui.close();
                            }
                            if ui.button("Summarize column").clicked() {
                                header_action = Some(DataHeaderAction::Summarize(column));
                                ui.close();
                            }
                            if header_can_hide && ui.button("Hide column").clicked() {
                                header_action = Some(DataHeaderAction::Hide(column));
                                ui.close();
                            }
                            if ui.button("Copy column name").clicked() {
                                ui.ctx().copy_text(column_name.clone());
                                header_action = Some(DataHeaderAction::CopyName(column));
                                ui.close();
                            }
                        });
                    }
                    let page_len = end.saturating_sub(start);
                    let (body_rect, _) = ui.allocate_exact_size(
                        Vec2::new(total_width, (page_len as f32 * 28.0).max(1.0)),
                        Sense::hover(),
                    );
                    let row_range = visible_row_range(
                        body_rect.top(),
                        clip.top(),
                        clip.bottom(),
                        28.0,
                        page_len,
                    );
                    let selected_count = selected_rows_snapshot.len();
                    let can_hide = visible_columns.len() > 1;
                    let total_columns_width = column_offsets.last().copied().unwrap_or(0.0);
                    for local_index in row_range {
                        let row_index = rows_filtered[start + local_index];
                        let row_rect = Rect::from_min_size(
                            Pos2::new(
                                body_rect.left(),
                                body_rect.top() + local_index as f32 * 28.0,
                            ),
                            Vec2::new(total_width, 28.0),
                        );
                        let row_response = ui.interact(
                            row_rect,
                            ui.make_persistent_id(("data_row", row_index)),
                            Sense::click(),
                        );
                        let selected = self.data_selected_rows.contains(&row_index);
                        let hovered = row_response.hovered();
                        if selected {
                            painter.rect_filled(
                                row_rect.shrink2(Vec2::new(2.0, 1.0)),
                                CornerRadius::same(5),
                                p.primary_container,
                            );
                            painter.rect_stroke(
                                row_rect.shrink2(Vec2::new(2.0, 1.0)),
                                CornerRadius::same(5),
                                Stroke::new(1.0, p.primary),
                                StrokeKind::Inside,
                            );
                        } else if hovered {
                            painter.rect_filled(
                                row_rect.shrink2(Vec2::new(2.0, 1.0)),
                                CornerRadius::same(5),
                                mix(p.surface, p.surface_container, 0.7),
                            );
                        } else if local_index % 2 == 1 {
                            painter.rect_filled(
                                row_rect.shrink2(Vec2::new(2.0, 1.0)),
                                CornerRadius::same(5),
                                p.row_alt,
                            );
                        }
                        if hovered {
                            ui.ctx().set_cursor_icon(CursorIcon::Cell);
                        }
                        let text_color = if selected {
                            p.on_primary_container
                        } else {
                            p.on_surface
                        };
                        let muted = if selected {
                            mix(p.on_primary_container, p.primary, 0.5)
                        } else {
                            p.on_surface_variant
                        };
                        painter.text(
                            Pos2::new(row_rect.left() + row_num_width * 0.5, row_rect.center().y),
                            Align2::CENTER_CENTER,
                            (row_index + 1).to_string(),
                            FontId::monospace(11.5),
                            muted,
                        );
                        for visible_index in col_range.clone() {
                            let column = visible_columns[visible_index];
                            let cell = Rect::from_min_size(
                                Pos2::new(
                                    row_rect.left()
                                        + row_num_width
                                        + column_offsets[visible_index],
                                    row_rect.top(),
                                ),
                                Vec2::new(column_widths[visible_index], row_rect.height()),
                            );
                            let value = format_cell(dataset.rows[row_index][column]);
                            painter
                                .with_clip_rect(cell.shrink2(Vec2::new(2.0, 0.0)))
                                .text(
                                    Pos2::new(cell.left() + 10.0, cell.center().y),
                                    Align2::LEFT_CENTER,
                                    value,
                                    cell_font.clone(),
                                    text_color,
                                );
                        }
                        let pointer_pos = row_response
                            .interact_pointer_pos()
                            .or_else(|| ui.ctx().pointer_hover_pos());
                        let cells_left = row_rect.left() + row_num_width;
                        let cell_column = |px: f32| -> Option<usize> {
                            let rel = px - cells_left;
                            if rel < 0.0 || rel >= total_columns_width {
                                return None;
                            }
                            let index = column_offsets
                                .partition_point(|offset| *offset <= rel)
                                .saturating_sub(1);
                            visible_columns.get(index).copied()
                        };
                        if row_response.clicked() {
                            let (shift, ctrl) = ui.input(|input| {
                                let modifiers = input.modifiers;
                                (modifiers.shift, modifiers.ctrl || modifiers.command)
                            });
                            apply_row_selection(
                                &mut self.data_selected_rows,
                                &mut self.data_row_anchor,
                                &rows_filtered,
                                row_index,
                                shift,
                                ctrl,
                            );
                        }
                        if row_response.double_clicked() {
                            if let Some(pos) = pointer_pos {
                                if let Some(column) = cell_column(pos.x) {
                                    let value = format_cell(dataset.rows[row_index][column]);
                                    ui.ctx().copy_text(value.clone());
                                    row_action = Some(DataRowAction::Copied(value));
                                }
                            }
                        }
                        if row_response.secondary_clicked() {
                            let (shift, ctrl) = ui.input(|input| {
                                let modifiers = input.modifiers;
                                (modifiers.shift, modifiers.ctrl || modifiers.command)
                            });
                            if shift {
                                apply_row_selection(
                                    &mut self.data_selected_rows,
                                    &mut self.data_row_anchor,
                                    &rows_filtered,
                                    row_index,
                                    true,
                                    ctrl,
                                );
                            } else if !self.data_selected_rows.contains(&row_index) {
                                self.data_selected_rows.clear();
                                self.data_selected_rows.insert(row_index);
                                self.data_row_anchor = Some(row_index);
                            }
                            self.data_context_column =
                                pointer_pos.and_then(|pos| cell_column(pos.x));
                        }
                        let hover_column = if row_response.hovered() {
                            pointer_pos.and_then(|pos| cell_column(pos.x))
                        } else {
                            None
                        };
                        let clicked_column = self
                            .data_context_column
                            .or(hover_column)
                            .or_else(|| visible_columns.first().copied());
                        let menu_column = clicked_column;
                        let mut row_menu_action: Option<DataRowAction> = None;
                        row_response.context_menu(|ui| {
                            ui.set_min_width(220.0);
                            ui.label(RichText::new(format!("Row {}", row_index + 1)).strong());
                            ui.separator();
                            if let Some(column) = menu_column {
                                let value = format_cell(dataset.rows[row_index][column]);
                                if ui.button("Copy cell").clicked() {
                                    ui.ctx().copy_text(value.clone());
                                    row_menu_action = Some(DataRowAction::Copied(value.clone()));
                                    ui.close();
                                }
                                if ui.button("Copy row").clicked() {
                                    let text =
                                        data_row_copy_text(&dataset, &visible_columns, row_index);
                                    ui.ctx().copy_text(text);
                                    row_menu_action =
                                        Some(DataRowAction::Copied("row".to_string()));
                                    ui.close();
                                }
                                if selected_count > 1
                                    && ui
                                        .button(format!("Copy selected rows ({selected_count})"))
                                        .clicked()
                                {
                                    let text = selected_rows_snapshot
                                        .iter()
                                        .map(|&row| {
                                            data_row_copy_text(&dataset, &visible_columns, row)
                                        })
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    ui.ctx().copy_text(text.clone());
                                    row_menu_action = Some(DataRowAction::Copied(format!(
                                        "{} rows",
                                        selected_rows_snapshot.len()
                                    )));
                                    ui.close();
                                }
                                if ui.button(format!("Filter by \"{value}\"")).clicked() {
                                    row_menu_action = Some(DataRowAction::FilterBy(value.clone()));
                                    ui.close();
                                }
                                if ui
                                    .button(format!("Summarize column \"{}\"", columns[column]))
                                    .clicked()
                                {
                                    row_menu_action = Some(DataRowAction::SummarizeColumn(column));
                                    ui.close();
                                }
                                if can_hide
                                    && ui
                                        .button(format!("Hide column \"{}\"", columns[column]))
                                        .clicked()
                                {
                                    row_menu_action = Some(DataRowAction::HideColumn(column));
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if selected_count > 0 && ui.button("Clear selection").clicked() {
                                row_menu_action = Some(DataRowAction::ClearSelection);
                                ui.close();
                            }
                        });
                        if let Some(action) = row_menu_action {
                            row_action = Some(action);
                        }
                    }
                });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if self.data_selected_rows.is_empty() {
                    let range_text = if filtered_count == n {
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
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                } else {
                    ui.label(
                        RichText::new(format!("{} selected", self.data_selected_rows.len()))
                            .size(12.5)
                            .strong()
                            .color(p.on_surface),
                    );
                    if tonal_button(ui, p, tr("Copy selected")).clicked() {
                        copy_selected_rows = true;
                    }
                    if outlined_button(ui, p, tr("Clear selection")).clicked() {
                        clear_row_selection = true;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let page_size_response = widgets::toolbar_popup_button(
                        ui,
                        p,
                        &format!("{} / page", new_per_page),
                        None,
                        false,
                        tr("Rows per page"),
                    );
                    let _ = egui::Popup::from_toggle_button_response(&page_size_response)
                        .width(140.0)
                        .gap(4.0)
                        .frame(widgets::popup_frame(p))
                        .show(|ui| {
                            ui.set_min_width(124.0);
                            for option in [25usize, 50, 100] {
                                if ui
                                    .selectable_label(new_per_page == option, option.to_string())
                                    .clicked()
                                {
                                    new_per_page = option;
                                    ui.close();
                                }
                            }
                        });
                    if outlined_button(ui, p, tr("Next")).clicked() {
                        next = true;
                    }
                    if outlined_button(ui, p, tr("Previous")).clicked() {
                        prev = true;
                    }
                });
            });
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
            self.prefs.rows_per_page = new_per_page;
            self.store_preferences();
        }
        if let Some((column, ascending)) = sort_click {
            self.data_sort_column = column;
            self.data_sort_asc = ascending;
            self.data_page = 0;
        }
        if let Some(column) = summary_click {
            self.data_summary_column = if self.data_summary_column == columns[column] {
                String::new()
            } else {
                columns[column].clone()
            };
        }
        if let Some(action) = header_action {
            match action {
                DataHeaderAction::SortAsc(column) => {
                    self.data_sort_column = columns[column].clone();
                    self.data_sort_asc = true;
                    self.data_page = 0;
                }
                DataHeaderAction::SortDesc(column) => {
                    self.data_sort_column = columns[column].clone();
                    self.data_sort_asc = false;
                    self.data_page = 0;
                }
                DataHeaderAction::Summarize(column) => {
                    self.data_summary_column = columns[column].clone();
                }
                DataHeaderAction::Hide(column) => {
                    if visible_columns.len() > 1 {
                        let name = columns[column].clone();
                        if !self.hidden_columns.contains(&name) {
                            self.hidden_columns.push(name);
                        }
                    }
                }
                DataHeaderAction::CopyName(column) => {
                    let name = columns[column].clone();
                    self.status = Some((Tone::Success, format!("Copied column name: {name}")));
                }
            }
        }
        if let Some(action) = row_action {
            match action {
                DataRowAction::Copied(label) => {
                    self.status = Some((Tone::Success, format!("Copied {label} to clipboard.")));
                }
                DataRowAction::FilterBy(value) => {
                    self.data_filter = value;
                    self.data_page = 0;
                    self.data_selected_rows.clear();
                    self.data_row_anchor = None;
                }
                DataRowAction::SummarizeColumn(column) => {
                    self.data_summary_column = columns[column].clone();
                }
                DataRowAction::HideColumn(column) => {
                    if visible_columns.len() > 1 {
                        let name = columns[column].clone();
                        if !self.hidden_columns.contains(&name) {
                            self.hidden_columns.push(name);
                        }
                    }
                }
                DataRowAction::ClearSelection => {
                    self.data_selected_rows.clear();
                    self.data_row_anchor = None;
                }
            }
        }
        if copy_selected_rows {
            let text = selected_display_rows
                .iter()
                .map(|&row| data_row_copy_text(&dataset, &visible_columns, row))
                .collect::<Vec<_>>()
                .join("\n");
            if !text.is_empty() {
                let count = selected_display_rows.len();
                ui.ctx().copy_text(text);
                self.status = Some((
                    Tone::Success,
                    format!(
                        "Copied {count} selected row{} to clipboard.",
                        if count == 1 { "" } else { "s" }
                    ),
                ));
            }
        }
        if clear_row_selection {
            self.data_selected_rows.clear();
            self.data_row_anchor = None;
        }
        // Hand the dataset back before actions that call &mut self helpers.
        self.dataset = Some(dataset);
        if data_setup_clicked {
            self.open_current_data_setup();
        }
        if paste_data_clicked {
            self.paste_data_from_clipboard();
            return;
        }
        if goto_model {
            self.view = View::Model;
            return;
        }
        if goto_analysis {
            self.view = View::Analysis;
            return;
        }
        if goto_results {
            self.view = View::Results;
            return;
        }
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
        let mut export: Option<&'static str> = None;
        let mut open_folder = false;
        let mut open_result: Option<String> = None;
        let mut copied: Option<String> = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            ui.horizontal(|ui| {
                let included_label = format!(
                    "{} ({})",
                    tr("Included results"),
                    result_files.len()
                );
                let included_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    &included_label,
                    Some(Icon::Results),
                    false,
                    tr("Saved result files included in this report"),
                );
                let _ = egui::Popup::from_toggle_button_response(&included_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(264.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(248.0);
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                tr("Included results"),
                                result_files.len()
                            ))
                            .size(12.5)
                            .strong()
                            .color(p.on_surface),
                        );
                        ui.separator();
                        if result_files.is_empty() {
                            ui.label(
                                RichText::new(tr("No saved analyses yet. Run Calculate or any analysis first."))
                                    .size(12.0)
                                    .color(p.on_surface_variant),
                            );
                        } else {
                            ScrollArea::vertical()
                                .id_salt("report_results_popup")
                                .max_height(300.0)
                                .show(ui, |ui| {
                                    for file in &result_files {
                                        if ui
                                            .selectable_label(false, humanize(file))
                                            .on_hover_text(tr("Open saved result in Results"))
                                            .clicked()
                                        {
                                            open_result = Some(file.clone());
                                            ui.close();
                                        }
                                    }
                                });
                        }
                    });
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        sections.len(),
                        tr("report sections")
                    ))
                    .size(12.0)
                    .color(p.on_surface_variant),
                );
                widgets::hint_icon(
                    ui,
                    p,
                    tr(
                        "The report collects the core PLS tables and every saved analysis file in the project folder. Exports are written next to the project as report.* · Click a table header to sort · double-click a cell to copy · right-click a cell for copy options",
                    ).to_string(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let export_response = primary_button_icon(
                        ui,
                        p,
                        Icon::Download,
                        tr("Export report"),
                    );
                    let _ = egui::Popup::from_toggle_button_response(&export_response)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                        .width(214.0)
                        .gap(6.0)
                        .frame(widgets::popup_frame(p))
                        .show(|ui| {
                            ui.set_min_width(198.0);
                            for (label, format) in [
                                ("HTML report", "html"),
                                ("Markdown", "md"),
                                ("CSV tables", "csv"),
                                ("Excel workbook", "xlsx"),
                                ("Word document", "docx"),
                            ] {
                                if ui.button(tr(label)).clicked() {
                                    export = Some(format);
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button(tr("Export all formats")).clicked() {
                                export = Some("all");
                                ui.close();
                            }
                        });
                    if icon_button(ui, p, Icon::Open, tr("Open project folder")).clicked() {
                        open_folder = true;
                    }
                });
            });
        });
        ui.add_space(10.0);
        ScrollArea::vertical()
            .id_salt("report_scroll")
            .show(ui, |ui| {
                if let Some((tone, message)) = &self.report_message {
                    match tone {
                        Tone::Error => banner(ui, p, Tone::Error, message),
                        Tone::Success => banner(ui, p, Tone::Success, message),
                        Tone::Info => banner(ui, p, Tone::Info, message),
                    }
                    ui.add_space(10.0);
                }
                if sections.is_empty() {
                    widgets::card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(tr(
                                "No report sections yet. Run Calculate or any analysis first.",
                            ))
                            .size(13.0)
                            .color(p.on_surface_variant),
                        );
                    });
                }
                for (index, section) in sections.iter().enumerate() {
                    widgets::card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(&section.title)
                                .size(15.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        if let Some(note) = &section.note {
                            ui.label(RichText::new(note).size(12.5).color(p.on_surface_variant));
                        }
                        ui.add_space(4.0);
                        if let Some(text) = widgets::render_table_tones(
                            ui,
                            p,
                            &format!("report_table_{index}"),
                            &section.headers,
                            &section.rows,
                            200,
                            if section.tones.is_empty() {
                                None
                            } else {
                                Some(&section.tones)
                            },
                        ) {
                            copied = Some(text);
                        }
                    });
                    ui.add_space(12.0);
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
        if let Some(file) = open_result {
            self.results_file = file;
            self.view = View::Results;
        }
        if copied.is_some() {
            self.status = Some((Tone::Success, "Copied to clipboard.".into()));
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.text_edit_focused();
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
            duplicate: bool,
            paste: bool,
            delete: bool,
            rename: bool,
            edit_settings: bool,
            select_all: bool,
            zoom_in: bool,
            zoom_out: bool,
            zoom_reset: bool,
            fit: bool,
            view: Option<usize>,
            preferences: bool,
            fullscreen: bool,
            interface_zoom_in: bool,
            interface_zoom_out: bool,
            interface_zoom_reset: bool,
            arrow_left: bool,
            arrow_right: bool,
            arrow_up: bool,
            arrow_down: bool,
            fine_left: bool,
            fine_right: bool,
            fine_up: bool,
            fine_down: bool,
            next_construct: bool,
            next_connection: bool,
            invert_mode: bool,
            invert_path: bool,
            hide_indicators: bool,
            show_indicators: bool,
            align_top: bool,
            align_bottom: bool,
            align_left: bool,
            align_right: bool,
            tool_select: bool,
            tool_connect: bool,
            tool_delete: bool,
        }
        let shortcut_overrides = self.prefs.shortcut_overrides.clone();
        let keys = ctx.input(|input| {
            let modifiers = input.modifiers;
            let ctrl = modifiers.ctrl || modifiers.command;
            let shift = modifiers.shift;
            let pressed = |key: egui::Key| input.key_pressed(key);
            // egui-winit translates Ctrl+C / Ctrl+V into Event::Copy /
            // Event::Paste instead of ordinary key presses (so text fields
            // keep their native clipboard behaviour).
            let copy_event = input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Copy));
            let paste_event = input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Paste(_)));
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
            let mut keys = Keys {
                open: ctrl && pressed(egui::Key::O),
                save: ctrl && !shift && pressed(egui::Key::S),
                save_as: ctrl && shift && pressed(egui::Key::S),
                run: ctrl && pressed(egui::Key::Enter),
                help: pressed(egui::Key::F1),
                escape: pressed(egui::Key::Escape),
                undo: ctrl && !shift && pressed(egui::Key::Z),
                redo: (ctrl && shift && pressed(egui::Key::Z)) || (ctrl && pressed(egui::Key::Y)),
                copy: copy_event || (ctrl && pressed(egui::Key::C)),
                duplicate: ctrl && pressed(egui::Key::D),
                paste: paste_event || (ctrl && pressed(egui::Key::V)),
                delete: pressed(egui::Key::Delete) || pressed(egui::Key::Backspace),
                rename: pressed(egui::Key::F2),
                edit_settings: !typing && !ctrl && !modifiers.alt && pressed(egui::Key::Enter),
                select_all: ctrl && pressed(egui::Key::A),
                zoom_in: !ctrl && (pressed(egui::Key::Plus) || pressed(egui::Key::Equals)),
                zoom_out: !ctrl && pressed(egui::Key::Minus),
                zoom_reset: !ctrl && pressed(egui::Key::Num0),
                fit: !ctrl && pressed(egui::Key::F),
                view,
                preferences: ctrl && pressed(egui::Key::Comma),
                fullscreen: pressed(egui::Key::F11),
                interface_zoom_in: ctrl && (pressed(egui::Key::Plus) || pressed(egui::Key::Equals)),
                interface_zoom_out: ctrl && pressed(egui::Key::Minus),
                interface_zoom_reset: ctrl && pressed(egui::Key::Num0),
                arrow_left: !ctrl && pressed(egui::Key::ArrowLeft),
                arrow_right: !ctrl && pressed(egui::Key::ArrowRight),
                arrow_up: !ctrl && pressed(egui::Key::ArrowUp),
                arrow_down: !ctrl && pressed(egui::Key::ArrowDown),
                fine_left: ctrl && pressed(egui::Key::ArrowLeft),
                fine_right: ctrl && pressed(egui::Key::ArrowRight),
                fine_up: ctrl && pressed(egui::Key::ArrowUp),
                fine_down: ctrl && pressed(egui::Key::ArrowDown),
                next_construct: !modifiers.alt && pressed(egui::Key::N),
                next_connection: modifiers.alt && pressed(egui::Key::N),
                invert_mode: modifiers.alt && pressed(egui::Key::Q),
                invert_path: modifiers.alt && pressed(egui::Key::R),
                hide_indicators: modifiers.alt && pressed(egui::Key::X),
                show_indicators: modifiers.alt && pressed(egui::Key::C),
                align_top: modifiers.alt && pressed(egui::Key::W),
                align_bottom: modifiers.alt && pressed(egui::Key::S),
                align_left: modifiers.alt && pressed(egui::Key::A),
                align_right: modifiers.alt && pressed(egui::Key::D),
                tool_select: modifiers.alt && !ctrl && pressed(egui::Key::Num1),
                tool_connect: modifiers.alt && !ctrl && pressed(egui::Key::Num3),
                tool_delete: modifiers.alt && !ctrl && pressed(egui::Key::Num7),
            };
            if let Some(combo) = shortcut_overrides.get("Save") {
                keys.save = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Save as") {
                keys.save_as = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Open project") {
                keys.open = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Run calculation") {
                keys.run = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Keyboard shortcuts") {
                keys.help = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Cancel action or close dialog") {
                keys.escape = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Undo") {
                keys.undo = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Redo") {
                keys.redo = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Rename") {
                keys.rename = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Edit settings") {
                keys.edit_settings = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Select all") {
                keys.select_all = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Delete") {
                keys.delete = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Duplicate") {
                keys.duplicate = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Invert measurement model") {
                keys.invert_mode = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Invert connection") {
                keys.invert_path = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Select next construct") {
                keys.next_construct = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Select next connection") {
                keys.next_connection = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Hide indicators") {
                keys.hide_indicators = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Show indicators") {
                keys.show_indicators = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Align top") {
                keys.align_top = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Align bottom") {
                keys.align_bottom = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Align left") {
                keys.align_left = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Align right") {
                keys.align_right = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Select tool") {
                keys.tool_select = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Connect tool") {
                keys.tool_connect = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Delete tool") {
                keys.tool_delete = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Zoom in") {
                keys.zoom_in = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Zoom out") {
                keys.zoom_out = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Zoom reset") {
                keys.zoom_reset = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Fit canvas") {
                keys.fit = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Toggle fullscreen") {
                keys.fullscreen = shortcut_matches(input, combo);
            }
            if let Some(combo) = shortcut_overrides.get("Preferences") {
                keys.preferences = shortcut_matches(input, combo);
            }
            keys
        });
        if keys.help {
            if !self.prefs_open
                && !self.close_confirm_open
                && !self.recovery_open
                && self.save_conflict.is_none()
            {
                self.shortcuts_open = !self.shortcuts_open;
            }
            return;
        }
        if keys.escape && !egui::Popup::is_any_open(ctx) {
            if self.recovery_open {
                self.recovery_open = false;
            } else if self.close_confirm_open {
                self.close_confirm_open = false;
                self.close_confirm_action = PendingCloseAction::Quit;
            } else if self.save_conflict.is_some() {
                self.save_conflict = None;
                self.status = Some((
                    Tone::Info,
                    "Save cancelled. The file on disk was not changed.".into(),
                ));
            } else if self.data_setup.is_some() {
                self.data_setup = None;
            } else if self.workspace_open {
                self.workspace_open = false;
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
                if self.view == View::Data && !self.data_selected_rows.is_empty() {
                    self.data_selected_rows.clear();
                    self.data_row_anchor = None;
                }
            }
            return;
        }
        if keys.edit_settings
            && !typing
            && self.view == View::Model
            && !self.prefs_open
            && !self.close_confirm_open
            && !self.recovery_open
            && self.data_setup.is_none()
            && self.save_conflict.is_none()
            && self.calc_dialog.is_none()
            && self.latent_dialog.is_none()
            && let Some(name) = self.selected_construct.clone()
        {
            self.open_latent_dialog(&name);
            return;
        }
        if keys.preferences && !self.close_confirm_open && self.save_conflict.is_none() {
            if !self.prefs_open {
                self.open_settings(SettingsCategory::Appearance);
            }
            return;
        }
        if keys.fullscreen {
            self.fullscreen = !self.fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
            return;
        }
        if !self.close_confirm_open && self.save_conflict.is_none() {
            if keys.interface_zoom_in {
                self.zoom_by(0.05);
            }
            if keys.interface_zoom_out {
                self.zoom_by(-0.05);
            }
            if keys.interface_zoom_reset {
                let delta = 1.0 - self.prefs.ui_scale;
                if delta.abs() > 1e-4 {
                    self.zoom_by(delta);
                }
            }
        }
        if self.any_dialog_open() {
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
            if self.view == View::Analysis {
                let form = self.form.clone();
                if let Some(file) = self.run_form(&form) {
                    self.results_file = file;
                    self.view = View::Results;
                }
            } else {
                self.run_pls();
            }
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
            if self.view == View::Data && !self.data_selected_rows.is_empty() {
                let visible_columns: Vec<usize> = self
                    .dataset
                    .as_ref()
                    .map(|dataset| {
                        dataset
                            .columns
                            .iter()
                            .enumerate()
                            .filter(|(_, name)| !self.hidden_columns.contains(name))
                            .map(|(index, _)| index)
                            .collect()
                    })
                    .unwrap_or_default();
                let display_rows: Vec<usize> = self
                    .data_display_rows()
                    .into_iter()
                    .filter(|row| self.data_selected_rows.contains(row))
                    .collect();
                if let Some(dataset) = self.dataset.as_ref() {
                    let text = display_rows
                        .iter()
                        .map(|&row| data_row_copy_text(dataset, &visible_columns, row))
                        .collect::<Vec<_>>()
                        .join("\n");
                    if !text.is_empty() {
                        let count = display_rows.len();
                        ctx.copy_text(text);
                        self.status = Some((
                            Tone::Success,
                            format!(
                                "Copied {count} selected row{} to clipboard.",
                                if count == 1 { "" } else { "s" }
                            ),
                        ));
                    }
                }
            } else {
                self.copy_selected();
            }
        }
        if keys.paste {
            self.paste_clipboard(None);
        }
        if self.view == View::Data && keys.select_all {
            let rows = self.data_display_rows();
            self.data_selected_rows = rows.iter().copied().collect();
            self.data_row_anchor = rows.first().copied();
            if !rows.is_empty() {
                self.status = Some((
                    Tone::Info,
                    format!("Selected all {} shown rows.", rows.len()),
                ));
            }
        }
        if self.view == View::Model {
            if keys.duplicate {
                self.duplicate_selection();
            }
            if keys.delete && self.selected_indicator.is_none() {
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
            if keys.arrow_left
                || keys.arrow_right
                || keys.arrow_up
                || keys.arrow_down
                || keys.fine_left
                || keys.fine_right
                || keys.fine_up
                || keys.fine_down
            {
                let step = if keys.fine_left || keys.fine_right || keys.fine_up || keys.fine_down {
                    1.0
                } else {
                    10.0
                };
                let dx = if keys.arrow_right || keys.fine_right {
                    step
                } else if keys.arrow_left || keys.fine_left {
                    -step
                } else {
                    0.0
                };
                let dy = if keys.arrow_down || keys.fine_down {
                    step
                } else if keys.arrow_up || keys.fine_up {
                    -step
                } else {
                    0.0
                };
                let names: Vec<String> = if !self.selected_set.is_empty() {
                    self.selected_set.clone()
                } else {
                    self.selected_construct.clone().into_iter().collect()
                };
                if !names.is_empty() {
                    let bounds = self
                        .project
                        .as_ref()
                        .map(|project| {
                            canvas::CanvasBounds::for_model(
                                &project.model.constructs,
                                &project.layout,
                            )
                        })
                        .unwrap_or(canvas::CanvasBounds {
                            width: LOGICAL_WIDTH,
                            height: LOGICAL_HEIGHT,
                        });
                    self.push_undo();
                    if let Some(project) = self.project.as_mut() {
                        for name in &names {
                            if let Some(position) = project.layout.get(name).copied() {
                                project.layout.insert(
                                    name.clone(),
                                    bounds.clamp_position(
                                        [position[0] + dx, position[1] + dy],
                                        false,
                                    ),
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
                                    bounds.clamp_position(
                                        [default_position[0] + dx, default_position[1] + dy],
                                        false,
                                    ),
                                );
                            }
                        }
                    }
                    self.mark_dirty();
                }
            }
            if keys.next_construct {
                if let Some(project) = self.project.as_ref() {
                    let names: Vec<String> = project
                        .model
                        .constructs
                        .iter()
                        .map(|construct| construct.name.clone())
                        .collect();
                    if !names.is_empty() {
                        let next = self
                            .selected_construct
                            .as_ref()
                            .and_then(|selected| names.iter().position(|name| name == selected))
                            .map(|index| (index + 1) % names.len())
                            .unwrap_or(0);
                        let name = names[next].clone();
                        self.selected_construct = Some(name.clone());
                        self.selected_set = vec![name.clone()];
                        self.rename_buffer = name;
                        self.selected_path = None;
                        self.rename_focus = false;
                    }
                }
            }
            if keys.next_connection {
                if let Some(project) = self.project.as_ref() {
                    let count = project.model.paths.len();
                    if count > 0 {
                        let next = self
                            .selected_path
                            .map(|index| (index + 1) % count)
                            .unwrap_or(0);
                        self.selected_path = Some(next);
                        self.selected_construct = None;
                        self.selected_set.clear();
                        self.rename_focus = false;
                    }
                }
            }
            if keys.invert_mode {
                let names: Vec<String> = if !self.selected_set.is_empty() {
                    self.selected_set.clone()
                } else {
                    self.selected_construct.clone().into_iter().collect()
                };
                if !names.is_empty() {
                    self.push_undo();
                    if let Some(project) = self.project.as_mut() {
                        for construct in project.model.constructs.iter_mut() {
                            if names.contains(&construct.name) {
                                construct.mode = match construct.mode {
                                    Mode::A => Mode::B,
                                    Mode::B => Mode::A,
                                };
                            }
                        }
                    }
                    self.mark_dirty();
                    self.status = Some((
                        Tone::Info,
                        tr("Inverted measurement model for selected construct(s).").into(),
                    ));
                }
            }
            if keys.invert_path {
                if let Some(index) = self.selected_path {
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
                        self.status =
                            Some((Tone::Info, tr("Inverted selected connection.").into()));
                    }
                }
            }
            if keys.hide_indicators {
                self.show_indicators = false;
            }
            if keys.show_indicators {
                self.show_indicators = true;
            }
            let align_edge = if keys.align_top {
                Some("top")
            } else if keys.align_bottom {
                Some("bottom")
            } else if keys.align_left {
                Some("left")
            } else if keys.align_right {
                Some("right")
            } else {
                None
            };
            if let Some(edge) = align_edge {
                let names: Vec<String> = if !self.selected_set.is_empty() {
                    self.selected_set.clone()
                } else {
                    self.selected_construct.clone().into_iter().collect()
                };
                if !names.is_empty() {
                    self.align_selected(&names, edge);
                }
            }
            if keys.tool_select {
                self.add_path_mode = false;
                self.connect_from = None;
                self.status = Some((Tone::Info, tr("Select tool").into()));
            }
            if keys.tool_connect {
                self.add_path_mode = true;
                self.connect_from = None;
                self.status = Some((
                    Tone::Info,
                    tr("Connect tool: click the source construct (Esc cancels)").into(),
                ));
            }
            if keys.tool_delete {
                self.delete_selection();
            }
        }
    }

    fn status_bar(&mut self, ui: &mut Ui, p: &Palette) {
        let mut dismiss_status = false;
        let status_message = if self.screenshot_path.is_some() {
            None
        } else {
            self.status.clone()
        };
        ui.horizontal(|ui| {
            if let Some((tone, message)) = status_message {
                let (icon, color) = match tone {
                    Tone::Success => (Icon::Check, p.success),
                    Tone::Info => (Icon::Info, p.primary),
                    Tone::Error => (Icon::Warning, p.error),
                };
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    Rect::from_center_size(rect.center(), Vec2::splat(13.0)),
                    icon,
                    color,
                    1.8,
                );
                ui.add(
                    egui::Label::new(
                        RichText::new(&message)
                            .size(11.5)
                            .color(p.on_surface),
                    )
                    .truncate(),
                )
                .on_hover_text(&message);
                let close = ui
                    .add(
                        egui::Label::new(
                            RichText::new("×")
                                .size(14.0)
                                .color(p.on_surface_variant),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(tr("Dismiss message"));
                if close.clicked() {
                    dismiss_status = true;
                }
            } else {
                let ready_text =
                    if let (Some(project), Some(dataset)) = (&self.project, &self.dataset) {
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
                ui.add(
                    egui::Label::new(
                        RichText::new(ready_text)
                            .size(11.5)
                            .color(p.on_surface_variant),
                    )
                    .truncate(),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.view == View::Model {
                    let zoom_response = ui
                        .add(
                            egui::Label::new(
                                RichText::new(format!("Zoom {:.0}%", self.canvas_view.zoom * 100.0))
                                    .size(11.5)
                                    .color(p.on_surface_variant),
                            )
                            .sense(Sense::click()),
                        )
                        .on_hover_text(tr("Canvas zoom · click to fit (F)"));
                    if zoom_response.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if zoom_response.clicked() {
                        self.canvas_view.fit();
                    }
                    zoom_response.widget_info(|| {
                        WidgetInfo::labeled(Role::Button, true, "Fit canvas (F)")
                    });
                }
                let ui_response = ui
                    .add(
                        egui::Label::new(
                            RichText::new(format!("UI {:.0}%", self.prefs.ui_scale * 100.0))
                                .size(11.5)
                                .color(p.on_surface_variant),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(tr(
                        "Interface zoom · click: Appearance settings · Shift+click: reset 100% (Ctrl+= / Ctrl+- / Ctrl+0)",
                    ));
                if ui_response.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if ui_response.clicked() {
                    if ui.input(|input| input.modifiers.shift) {
                        self.zoom_by(1.0 - self.prefs.ui_scale);
                    } else {
                        self.open_settings(SettingsCategory::Appearance);
                    }
                }
                ui_response.widget_info(|| {
                    WidgetInfo::labeled(
                        Role::Button,
                        true,
                        format!("Interface zoom {:.0}%", self.prefs.ui_scale * 100.0),
                    )
                });
                let f1_response = ui
                    .add(
                        egui::Label::new(
                            RichText::new(tr("F1 shortcuts"))
                                .size(11.5)
                                .color(p.on_surface_variant),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(tr("Open keyboard shortcuts (F1)"));
                if f1_response.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if f1_response.clicked()
                    && !self.prefs_open
                    && !self.close_confirm_open
                    && self.save_conflict.is_none()
                {
                    self.shortcuts_open = !self.shortcuts_open;
                }
                f1_response.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, "Keyboard shortcuts (F1)")
                });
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
                        let text = if self.autosave_enabled
                            && self.dirty_since.is_none()
                            && self.last_autosave.is_some()
                        {
                            "Unsaved changes · recovery draft saved"
                        } else if self.autosave_enabled {
                            "Unsaved changes · recovery draft pending"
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
        if dismiss_status {
            self.status = None;
        }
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

fn settings_category_intro(category: SettingsCategory) -> &'static str {
    match category {
        SettingsCategory::Appearance => {
            "Theme, zoom, text size and contrast. Everything applies instantly."
        }
        SettingsCategory::Motion => {
            "Animation level, intensity and speed. Keep motion light or turn it off."
        }
        SettingsCategory::Sound => "Optional UI clips for taps, success, notifications and errors.",
        SettingsCategory::Language => "Interface language and how untranslated text falls back.",
        SettingsCategory::Editor => "Canvas guides and data table defaults.",
        SettingsCategory::Workspace => "Window memory, autosave, startup and recent projects.",
        SettingsCategory::Keyboard => "Every shortcut in one place.",
        SettingsCategory::About => "Version, updates, links and local-only diagnostics.",
    }
}

fn settings_section(ui: &mut Ui, p: &Palette, title: &str, description: &str) {
    ui.label(RichText::new(title).size(13.0).strong().color(p.on_surface));
    ui.label(
        RichText::new(description)
            .size(11.5)
            .color(p.on_surface_variant),
    );
    ui.add_space(5.0);
}

const SHORTCUT_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "General",
        &[
            ("Ctrl+O", "Open project"),
            ("Ctrl+S", "Save project"),
            ("Ctrl+Shift+S", "Save project as"),
            ("Ctrl+,", "Open Settings"),
            (
                "Ctrl+1 … Ctrl+6",
                "Switch views (Overview, Data, Model, Results, Analysis, Report)",
            ),
            (
                "Ctrl++ / Ctrl+- / Ctrl+0",
                "Interface zoom in / out / reset",
            ),
            (
                "Ctrl+Enter",
                "Calculate: PLS-SEM algorithm (or the current analysis in Analysis)",
            ),
            ("F11", "Toggle fullscreen"),
            ("F1", "Show or hide keyboard shortcuts"),
            (
                "Esc",
                "Cancel action, close dialog, or clear table selection",
            ),
        ],
    ),
    (
        "Clicks & modifiers",
        &[
            (
                "Click",
                "Select or activate · Sembery logo returns to Overview · stat tiles open their tab",
            ),
            (
                "Double-click",
                "Rename construct · add construct on empty canvas · copy a table cell",
            ),
            (
                "Right-click",
                "Context menu for the item under the pointer (actions also available in the UI)",
            ),
            (
                "Shift+click",
                "Add/toggle item selection (canvas) · select a row range (Data)",
            ),
            (
                "Ctrl+click",
                "Toggle item selection (canvas/Data) · remove inspector selection chip",
            ),
            (
                "Shift+Right-click",
                "Extend selection to the item, then open its context menu",
            ),
            (
                "Ctrl+Shift+click",
                "Select connected constructs (Model) · additive box select with drag",
            ),
            (
                "Alt+drag",
                "Duplicate the selected construct(s) on the Model canvas",
            ),
            (
                "Click column header",
                "Sort table ascending; click again to reverse",
            ),
            ("Shift+click header", "Toggle column summary (Data)"),
            ("Shift+click Save", "Save project as"),
            (
                "Click status readouts",
                "Zoom % fits canvas · UI % opens Appearance (Shift+click resets) · F1 opens shortcuts",
            ),
        ],
    ),
    (
        "Model canvas",
        &[
            ("Drag empty / middle-drag / Space+drag", "Pan canvas"),
            (
                "Shift+drag empty canvas",
                "Box-select constructs (Ctrl+Shift adds to selection)",
            ),
            ("Wheel", "Zoom canvas at pointer"),
            ("+ / - / 0", "Canvas zoom in / out / fit"),
            ("F", "Fit canvas"),
            ("Click", "Select construct or path"),
            (
                "Enter (New construct name)",
                "Create a construct from the selected indicators",
            ),
            ("Ctrl+Z", "Undo"),
            ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
            ("Ctrl+C / Ctrl+V", "Copy / paste selected constructs"),
            ("Ctrl+D", "Duplicate selected constructs"),
            ("Ctrl+A", "Select all constructs"),
            ("Delete", "Delete selected construct(s) or path"),
            ("F2 / double-click", "Rename selected construct"),
            ("Double-click empty canvas", "Add construct at pointer"),
            (
                "Arrow keys / Ctrl+arrows",
                "Nudge selected constructs (10 px / 1 px fine)",
            ),
            ("N / Alt+N", "Select next construct / next connection"),
            (
                "Alt+Q / Alt+R",
                "Invert measurement model / selected connection",
            ),
            ("Alt+X / Alt+C", "Hide / show indicators"),
            (
                "Alt+W / S / A / D",
                "Align selected constructs top / bottom / left / right",
            ),
            (
                "Alt+1 / Alt+3 / Alt+7",
                "Select tool / Connect tool / Delete tool",
            ),
        ],
    ),
    (
        "Tables (Data, Results, Report)",
        &[
            ("Click row", "Select row (Data)"),
            ("Shift+click row", "Select contiguous row range (Data)"),
            ("Ctrl+click row", "Toggle row in selection (Data)"),
            (
                "Right-click row",
                "Copy cell/row/selected rows · filter by value · summarize/hide column",
            ),
            (
                "Click header",
                "Sort table (ascending, click again for descending)",
            ),
            ("Double-click cell", "Copy cell value to clipboard"),
            ("Ctrl+A", "Select all shown rows (Data)"),
            ("Esc", "Clear row selection (Data)"),
        ],
    ),
];

fn shortcut_override_editor(
    ui: &mut Ui,
    p: &Palette,
    overrides: &mut std::collections::BTreeMap<String, String>,
    focus: &mut usize,
    enter: bool,
) -> bool {
    let mut changed = false;
    for (position, (action, default_combo)) in SHORTCUT_ACTIONS.iter().enumerate() {
        let row_focus = 1 + position;
        ui.horizontal(|ui| {
            ui.add_sized(
                [190.0, 22.0],
                egui::Label::new(RichText::new(tr(action)).size(12.0).color(p.on_surface)),
            );
            let mut value = overrides
                .get(*action)
                .cloned()
                .unwrap_or_else(|| default_combo.to_string());
            let response = ui.add_sized(
                [170.0, 24.0],
                egui::TextEdit::singleline(&mut value)
                    .hint_text(*default_combo)
                    .font(egui::TextStyle::Monospace),
            );
            draw_focus_ring(ui, p, &response, *focus == row_focus);
            if response.has_focus() {
                *focus = row_focus;
            } else if enter && *focus == row_focus {
                response.request_focus();
            }
            if response.changed() {
                let trimmed = value.trim();
                if trimmed.is_empty() || trimmed == *default_combo {
                    overrides.remove(*action);
                } else {
                    overrides.insert((*action).to_string(), trimmed.to_string());
                }
                changed = true;
            }
            if overrides.contains_key(*action) {
                if outlined_button(ui, p, tr("Reset")).clicked() {
                    overrides.remove(*action);
                    changed = true;
                }
            } else {
                ui.label(
                    RichText::new(format!("Default: {default_combo}"))
                        .monospace()
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
            }
        });
    }
    changed
}

fn shortcut_reference(
    ui: &mut Ui,
    p: &Palette,
    overrides: &std::collections::BTreeMap<String, String>,
) {
    if !overrides.is_empty() {
        ui.label(
            RichText::new(tr("Custom shortcuts"))
                .size(11.5)
                .strong()
                .color(p.primary),
        );
        ui.add_space(3.0);
        egui::Grid::new("shortcuts_custom_grid")
            .striped(true)
            .spacing([18.0, 6.0])
            .show(ui, |ui| {
                for (action, _combo) in SHORTCUT_ACTIONS {
                    if let Some(override_combo) = overrides.get(*action) {
                        ui.label(
                            RichText::new(override_combo)
                                .monospace()
                                .size(12.0)
                                .color(p.primary),
                        );
                        ui.label(RichText::new(tr(action)).size(12.5).color(p.on_surface));
                        ui.end_row();
                    }
                }
            });
        ui.add_space(10.0);
    }
    for (group, rows) in SHORTCUT_GROUPS {
        ui.label(
            RichText::new(tr(group))
                .size(11.5)
                .strong()
                .color(p.primary),
        );
        ui.add_space(3.0);
        egui::Grid::new(("shortcuts_grid", group))
            .striped(true)
            .spacing([18.0, 6.0])
            .show(ui, |ui| {
                for (shortcut, action) in rows.iter() {
                    ui.label(
                        RichText::new(*shortcut)
                            .monospace()
                            .size(12.0)
                            .color(p.primary),
                    );
                    ui.label(RichText::new(tr(action)).size(12.5).color(p.on_surface));
                    ui.end_row();
                }
            });
        ui.add_space(10.0);
    }
}

enum ModelSummaryClick {
    Construct(String),
    Path(usize),
}

fn model_summary_card(
    ui: &mut Ui,
    p: &Palette,
    constructs: &[String],
    paths: &[(String, String, Option<f64>)],
) -> Option<ModelSummaryClick> {
    let mut clicked: Option<ModelSummaryClick> = None;
    widgets::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(tr("Model structure"))
                .size(15.0)
                .strong()
                .color(p.on_surface),
        );
        ui.label(
            RichText::new(tr("Click a construct or path to open it in Model."))
                .size(12.0)
                .color(p.on_surface_variant),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for construct in constructs {
                if widgets::chip(ui, p, construct, false)
                    .on_hover_text(format!("Select {construct} in Model"))
                    .clicked()
                {
                    clicked = Some(ModelSummaryClick::Construct(construct.clone()));
                }
            }
        });
        ui.add_space(8.0);
        if paths.is_empty() {
            ui.label(
                RichText::new(tr(
                    "No structural paths yet. Open Model to connect constructs.",
                ))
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
                    RichText::new(tr("FROM"))
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new(tr("TO"))
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new(tr("PATH"))
                        .size(11.0)
                        .strong()
                        .color(p.on_surface_variant),
                );
                ui.end_row();
                for (index, (from, to, coefficient)) in paths.iter().enumerate() {
                    let from_response = ui
                        .add(
                            egui::Label::new(RichText::new(from).size(13.0).color(p.on_surface))
                                .sense(Sense::click()),
                        )
                        .on_hover_text("Open this path in Model");
                    let to_response = ui
                        .add(
                            egui::Label::new(RichText::new(to).size(13.0).color(p.on_surface))
                                .sense(Sense::click()),
                        )
                        .on_hover_text("Open this path in Model");
                    let value_response = match coefficient {
                        Some(value) => ui
                            .add(
                                egui::Label::new(
                                    RichText::new(format!("{value:.3}"))
                                        .monospace()
                                        .size(13.0)
                                        .color(p.primary),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_text("Open this path in Model"),
                        None => ui
                            .add(
                                egui::Label::new(
                                    RichText::new("—").size(13.0).color(p.on_surface_variant),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_text("Open this path in Model"),
                    };
                    if from_response.hovered() || to_response.hovered() || value_response.hovered()
                    {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if from_response.clicked() || to_response.clicked() || value_response.clicked()
                    {
                        clicked = Some(ModelSummaryClick::Path(index));
                    }
                    ui.end_row();
                }
            });
    });
    clicked
}

fn quick_actions_card(
    ui: &mut Ui,
    p: &Palette,
    saved_files: &[(String, String)],
    open_result: &mut Option<String>,
    view_results: &mut bool,
) {
    widgets::card(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr("Saved analyses"))
                    .size(15.0)
                    .strong()
                    .color(p.on_surface),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(saved_files.len().to_string())
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
            });
        });
        ui.add_space(6.0);
        if saved_files.is_empty() {
            ui.label(
                RichText::new(tr("No saved results yet."))
                    .size(12.5)
                    .color(p.on_surface_variant),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                for (file, label) in saved_files.iter().take(8) {
                    if widgets::chip(ui, p, label, false)
                        .on_hover_text(tr("Open saved result in Results"))
                        .clicked()
                    {
                        *open_result = Some(file.clone());
                    }
                }
            });
            if saved_files.len() > 8 {
                ui.add_space(4.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(format!(
                                "{} {} \u{2192}",
                                tr("View all"),
                                saved_files.len()
                            ))
                            .size(12.0)
                            .color(p.primary),
                        )
                        .frame(false),
                    )
                    .on_hover_text(tr("Open Results to browse every saved result"))
                    .clicked()
                {
                    *view_results = true;
                }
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
        self.poll_calculation(&ctx);
        self.poll_project_load(&ctx);
        self.poll_workspace_scan(&ctx);
        self.poll_recovery_scan(&ctx);
        self.poll_recovery_load(&ctx);
        // A modal owns the cursor: clear any grab/move cursor left over from
        // the canvas or a previous hover before widgets set their own cursor.
        if self.any_dialog_open() {
            ctx.set_cursor_icon(CursorIcon::Default);
        }
        let root_rect = ui.max_rect();
        let native_scale = ctx.native_pixels_per_point().unwrap_or(self.native_scale);
        if (native_scale - self.native_scale).abs() > 0.001 {
            self.native_scale = native_scale;
            diagnostics::log(
                "display",
                &format!(
                    "native display scale changed to {:.0}%",
                    native_scale * 100.0
                ),
            );
        }
        self.poll_theme_transition(&ctx);
        if self.applied_prefs.as_ref() != Some(&self.prefs) {
            self.apply_preferences_to(&ctx);
        }
        let now = ctx.input(|input| input.time);
        if self.last_view_for_fade != Some(self.view) {
            let first = self.last_view_for_fade.is_none();
            self.last_view_for_fade = Some(self.view);
            self.view_changed_at = if first { now - 10.0 } else { now };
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
        self.handle_close_request(&ctx);
        self.tick_status(&ctx);
        self.tick_auto_recalculate();
        self.tick_autosave(&ctx);
        self.tick_capture();
        self.tick_update(&ctx);
        self.track_window_geometry(&ctx);
        let desired_title = self.window_title();
        if desired_title != self.last_window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(desired_title.clone()));
            self.last_window_title = desired_title;
        }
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
                let view_seconds = motion::view_seconds();
                let progress = if view_seconds > 0.0 && self.screenshot_path.is_none() {
                    (((now - self.view_changed_at) as f32) / view_seconds).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let eased = 1.0 - (1.0 - progress).powi(3);
                ui.scope(|ui| {
                    ui.set_opacity(eased);
                    let travel = if progress < 1.0 {
                        (1.0 - eased) * motion::travel(10.0)
                    } else {
                        0.0
                    };
                    let mut draw_view = |ui: &mut Ui| match self.view {
                        View::Overview => self.overview_view(ui, &p),
                        View::Data => self.data_view(ui, &p),
                        View::Model => self.model_view(ui, &p),
                        View::Results => self.results_view(ui, &p),
                        View::Analysis => self.analysis_view(ui, &p),
                        View::Report => self.report_view(ui, &p),
                    };
                    if travel.abs() > 0.01 {
                        ui.with_visual_transform(
                            egui::emath::TSTransform::from_translation(Vec2::new(0.0, travel)),
                            |ui| draw_view(ui),
                        );
                    } else {
                        draw_view(ui);
                    }
                });
                if progress < 1.0 {
                    ctx.request_repaint();
                }
            });

        self.shortcuts_window(&ctx, &p);
        self.settings_window(&ctx, &p);
        self.data_setup_window(&ctx, &p);
        self.calculation_window(&ctx, &p);
        self.latent_variable_window(&ctx, &p);
        self.workspace_window(&ctx, &p);
        self.new_project_window(&ctx, &p);
        self.model_dialog_window(&ctx, &p);
        self.graph_dialog_window(&ctx, &p);
        self.save_conflict_window(&ctx, &p);
        self.close_confirm_window(&ctx, &p);
        self.recovery_window(&ctx, &p);
        self.project_load_window(&ctx, &p);
        self.recovery_load_window(&ctx, &p);

        // Theme transition overlay: textured slices of the real outgoing and
        // incoming UI flipping in place (or crossfading at lower levels).
        let mut finish_transition = false;
        if let Some(transition) = self.theme_transition.as_ref() {
            match transition.stage {
                ThemeTransitionStage::CapturingOld => {
                    if transition.settle_frames == 0 {
                        let painter =
                            ctx.layer_painter(LayerId::new(Order::Debug, Id::unique("theme_flip")));
                        push_screen_capture_callback(
                            &painter,
                            root_rect,
                            Arc::clone(&transition.old_slot),
                        );
                        ctx.request_repaint();
                    }
                }
                ThemeTransitionStage::CapturingNew => {
                    if let Some(old_tex) = transition.old_texture.as_ref() {
                        let painter =
                            ctx.layer_painter(LayerId::new(Order::Debug, Id::unique("theme_flip")));
                        // Capture the incoming UI before the old-UI cover is
                        // painted over it; the framebuffer never reaches the
                        // display without the old UI on top. The first covered
                        // frame only lets egui adopt the new style.
                        if transition.new_settle_frames == 0 {
                            push_screen_capture_callback(
                                &painter,
                                root_rect,
                                Arc::clone(&transition.new_slot),
                            );
                        }
                        motion::paint_old_ui_cover(&painter, root_rect, old_tex);
                        ctx.request_repaint();
                    } else {
                        finish_transition = true;
                    }
                }
                ThemeTransitionStage::Playing => {
                    if let (Some(old_tex), Some(new_tex)) = (
                        transition.old_texture.as_ref(),
                        transition.new_texture.as_ref(),
                    ) {
                        let preview = transition.preview_progress.is_some();
                        let user_input = !preview
                            && ctx.input(|input| {
                                input.raw.events.iter().any(|event| {
                                    matches!(
                                        event,
                                        egui::Event::PointerButton { pressed: true, .. }
                                            | egui::Event::Key { pressed: true, .. }
                                    )
                                })
                            });
                        let progress = transition.progress(now);
                        let finished = transition.plan.finished(transition.started, now);
                        if !preview && (finished || user_input) {
                            finish_transition = true;
                        } else {
                            let painter = ctx.layer_painter(LayerId::new(
                                Order::Debug,
                                Id::unique("theme_flip"),
                            ));
                            motion::paint_theme_transition(
                                &painter,
                                root_rect,
                                transition.plan,
                                progress,
                                ctx.pixels_per_point(),
                                old_tex,
                                new_tex,
                            );
                            ctx.request_repaint();
                        }
                    } else {
                        finish_transition = true;
                    }
                }
            }
        }
        if finish_transition {
            self.theme_transition = None;
        }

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
                tr("Drop to open"),
                egui::FontId::proportional(22.0),
                p.on_primary_container,
            );
            painter.text(
                card.center() + Vec2::new(0.0, 20.0),
                Align2::CENTER_CENTER,
                tr("project.json, CSV, TXT, Excel or SPSS data file"),
                egui::FontId::proportional(13.5),
                p.on_primary_container,
            );
        }

        self.screenshot_tick(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.screenshot_path.is_none() {
            self.prefs = self.prefs.clone().sanitized();
            self.prefs.save();
            diagnostics::log("app", "normal shutdown");
        }
    }
}

fn print_help() {
    println!(
        "Sembery {} · PLS-SEM desktop workspace\n\nUsage: sembery-gui [project.json] [options]\n\nOptions:\n  --project <path>           Open a Sembery project file\n  --view <name>              overview | data | model | results | analysis | report\n  --theme <slug>             classic, ash-grey, matte-carbon, nightfall, meteorite, aurora, sage, colorblind-dark\n  --lang <en|id>             Interface language\n  --ui-scale <0.75-1.75>     Interface zoom multiplier (on top of the Windows display scale)\n  --animation-level <level>  off | minimal | balanced | dynamic | exaggerated\n  --settings <category>      Open Settings on appearance, motion, sound, language, editor, workspace, keyboard or about\n  --preferences              Open Settings\n  --shortcuts                Open the keyboard shortcut reference\n  --graph-export             Open the graph export dialog (verification)\n  --theme-menu-open          Open the Settings theme dropdown (verification)\n  --sound-menu-open          Open the first sound dropdown in Settings (verification)\n  --data-setup               Open the Data setup dialog for the current project (verification)\n  --import-setup <path>      Open the Import data setup dialog for a file (verification)\n  --setup-marker <marker>    Prefill missing marker in the import setup dialog (verification)\n  --setup-locale <dot|comma> Prefill locale decimal separator in the import setup dialog (verification)\n  --data-tab <name>          Data view tab: indicators | correlations | groups | raw (verification)\n  --data-group-column <name> Preselect a data group column in the Data view (verification)\n  --latent-dialog <name>     Open the Latent variable dialog for a construct (verification)\n  --calculation-dialog <kind> Open an algorithm dialog: pls | bootstrap | ipma | predict | cvpat (verification)\n  --calculation-progress-preview Show the Progress tab preview for a dialog (verification)\n  --ipma-overlay             Show the IPMA results overlay on the model canvas (verification)\n  --workspace <folder>       Open the Workspace browser for a folder (verification)\n  --results-section <n>      Select a Results report section by index (verification)\n  --results-file <name>      Select a saved result file in Results (verification)\n  --flip-preview <theme>:<p> Preview the UI triangle-flip theme transition at progress p (verification)\n  --version, -V              Print version and exit\n  --help, -h                 Print this help and exit",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|argument| argument == "--apply-update") {
        std::process::exit(update::run_apply_update_cli(&args));
    }
    if args
        .iter()
        .any(|argument| argument == "--version" || argument == "-V")
    {
        println!("Sembery {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args
        .iter()
        .any(|argument| argument == "--help" || argument == "-h")
    {
        print_help();
        return Ok(());
    }
    let crash_notice = diagnostics::init();
    let prefs = Preferences::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 920.0])
        .with_min_inner_size([980.0, 660.0])
        .with_title("Sembery · PLS-SEM")
        .with_app_id("sembery")
        .with_icon(Arc::new(icon::app_icon()))
        .with_clamp_size_to_monitor_size(true);
    let mut has_position = false;
    if prefs.restore_window {
        if let Some(size) = prefs.window_size {
            viewport = viewport.with_inner_size(size);
        }
        if let Some(position) = prefs.window_position {
            let size = prefs.window_size.unwrap_or([1440.0, 920.0]);
            if saved_window_visible(position, size) {
                viewport = viewport.with_position(position);
                has_position = true;
            }
        }
        if prefs.window_maximized {
            viewport = viewport.with_maximized(true);
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: !has_position,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Sembery",
        options,
        Box::new(move |cc| Ok(Box::new(SemberyApp::new(cc, crash_notice)))),
    );
    if let Err(error) = &result {
        diagnostics::log("app", &format!("eframe exited with error: {error}"));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn saved_window_visibility_rejects_offscreen_positions() {
        assert!(saved_window_visible([0.0, 0.0], [800.0, 600.0]));
        assert!(!saved_window_visible(
            [-500_000.0, -500_000.0],
            [800.0, 600.0]
        ));
        assert!(!saved_window_visible(
            [5_000_000.0, 5_000_000.0],
            [800.0, 600.0]
        ));
    }

    #[test]
    fn row_selection_single_toggle_and_shift_range() {
        let displayed = vec![10usize, 20, 30, 40, 50];
        let mut selection = BTreeSet::new();
        let mut anchor = None;
        apply_row_selection(&mut selection, &mut anchor, &displayed, 20, false, false);
        assert_eq!(selection.iter().copied().collect::<Vec<_>>(), vec![20]);
        assert_eq!(anchor, Some(20));

        // Shift+click selects an inclusive contiguous range from the anchor.
        apply_row_selection(&mut selection, &mut anchor, &displayed, 40, true, false);
        assert_eq!(
            selection.iter().copied().collect::<Vec<_>>(),
            vec![20, 30, 40]
        );
        assert_eq!(anchor, Some(20));

        // Ctrl+click toggles non-adjacent rows and moves the anchor.
        apply_row_selection(&mut selection, &mut anchor, &displayed, 50, false, true);
        assert!(selection.contains(&50));
        assert_eq!(anchor, Some(50));
        apply_row_selection(&mut selection, &mut anchor, &displayed, 30, false, true);
        assert!(!selection.contains(&30));
        assert_eq!(anchor, Some(30));

        // Ctrl+Shift+click adds a range to the existing selection.
        selection.clear();
        selection.insert(10);
        anchor = Some(20);
        apply_row_selection(&mut selection, &mut anchor, &displayed, 40, true, true);
        assert_eq!(
            selection.iter().copied().collect::<Vec<_>>(),
            vec![10, 20, 30, 40]
        );

        // A plain click replaces the selection.
        apply_row_selection(&mut selection, &mut anchor, &displayed, 50, false, false);
        assert_eq!(selection.iter().copied().collect::<Vec<_>>(), vec![50]);
        assert_eq!(anchor, Some(50));
    }

    #[test]
    fn project_load_with_cancel_matches_legacy_and_propagates_cancel() {
        let dir = temp_setup_dir("load-cancel");
        let project_path = install_sample_project("synthetic", Some(&dir)).unwrap();
        let project_dir = project_path.parent().unwrap().to_path_buf();
        std::fs::write(
            project_dir.join("nca.json"),
            r#"{"cause":"x","outcome":"y","ceiling_type":"ce-fdh","effect_size":0.1,"p_value":null,"ceiling":[],"bottleneck":[]}"#,
        )
        .unwrap();
        let (legacy, legacy_dataset) = Project::load(&project_path).unwrap();
        let active = AtomicBool::new(false);
        let (loaded, loaded_dataset) =
            load_project_with_cancel(&project_path, Some(&active)).unwrap();
        assert_eq!(loaded.name, legacy.name);
        assert_eq!(loaded_dataset.columns, legacy_dataset.columns);
        assert_eq!(loaded_dataset.rows, legacy_dataset.rows);

        let cancel = AtomicBool::new(true);
        let error = load_project_with_cancel(&project_path, Some(&cancel)).unwrap_err();
        assert!(error.to_string().contains("calculation cancelled"));

        let cancelled_task = spawn_project_load(
            project_path.clone(),
            ProjectLoadRequest::default(),
            Arc::new(AtomicBool::new(true)),
        );
        let error = cancelled_task
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap_err();
        assert!(error.contains("calculation cancelled"), "got: {error}");

        let legacy_results = load_results(&project_dir);
        assert!(legacy_results.contains_key("nca.json"));
        let bundle = load_project_bundle_with_cancel(&project_path, Some(&active)).unwrap();
        assert_eq!(bundle.project.name, legacy.name);
        assert_eq!(bundle.dataset.columns, legacy_dataset.columns);
        assert_eq!(bundle.dataset.rows, legacy_dataset.rows);
        assert_eq!(bundle.results, legacy_results);
        assert_eq!(
            bundle.pls_result.is_some(),
            load_pls_result(&project_dir).is_some()
        );

        let task = spawn_project_load(
            project_path,
            ProjectLoadRequest::default(),
            Arc::new(AtomicBool::new(false)),
        );
        let bundle = task
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(bundle.project.name, legacy.name);
        assert_eq!(bundle.dataset.columns, legacy_dataset.columns);
        assert_eq!(bundle.dataset.rows, legacy_dataset.rows);
        assert_eq!(bundle.results, legacy_results);
        assert_eq!(
            bundle.pls_result.is_some(),
            load_pls_result(&project_dir).is_some()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn workspace_scan_task_matches_legacy_and_propagates_cancel() {
        let dir = temp_setup_dir("workspace-task");
        let project_path = install_sample_project("synthetic", Some(&dir)).unwrap();
        assert!(project_path.is_file());
        let legacy = scan_workspace_projects(&dir);
        assert!(!legacy.is_empty());
        let task = spawn_workspace_scan(
            dir.clone(),
            dir.display().to_string(),
            Arc::new(AtomicBool::new(false)),
        );
        let projects = task
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(
            projects
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            legacy
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!(projects[0].cases, legacy[0].cases);
        let cancelled = spawn_workspace_scan(
            dir.clone(),
            dir.display().to_string(),
            Arc::new(AtomicBool::new(true)),
        );
        assert!(matches!(
            cancelled
                .receiver
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap(),
            Err(pls_core::PlsError::Cancelled)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recovery_scan_and_load_tasks_match_legacy_and_propagate_cancel() {
        let dir = temp_setup_dir("recovery-task");
        let config = dir.join("config");
        let project_dir = dir.join("project");
        std::fs::create_dir_all(&project_dir).unwrap();
        std::fs::write(project_dir.join("data.csv"), "x;y\n1;2\n3;4\n").unwrap();
        let model = ModelSpec {
            name: "recovery".into(),
            constructs: Vec::new(),
            paths: Vec::new(),
        };
        let project = Project::new("Recovery Task", "data.csv", model);
        let snapshot = recovery::RecoverySnapshot::new(
            project,
            Some(&project_dir.join("project.json")),
            Some(&project_dir),
        );
        snapshot.write(&config).unwrap();
        let nca = serde_json::json!({
            "cause": "x", "outcome": "y", "ceiling_type": "ce-fdh",
            "effect_size": 0.1, "p_value": null, "ceiling": [], "bottleneck": []
        });
        std::fs::write(
            project_dir.join("nca.json"),
            serde_json::to_string_pretty(&nca).unwrap(),
        )
        .unwrap();

        let legacy_entries = recovery::scan(&config);
        let scan_task = spawn_recovery_scan(config.clone(), Arc::new(AtomicBool::new(false)));
        let entries = scan_task
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(entries.len(), legacy_entries.len());
        assert_eq!(entries[0].snapshot.project.name, "Recovery Task");
        let cancelled_scan = spawn_recovery_scan(config.clone(), Arc::new(AtomicBool::new(true)));
        assert!(matches!(
            cancelled_scan
                .receiver
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap(),
            Err(pls_core::PlsError::Cancelled)
        ));

        let entry = entries[0].clone();
        let (legacy_project, legacy_dataset) = entry.snapshot.load_project_dataset().unwrap();
        let legacy_results = load_results(&project_dir);
        assert!(legacy_results.contains_key("nca.json"));
        let active = AtomicBool::new(false);
        let bundle = load_recovery_bundle_with_cancel(entry.clone(), Some(&active)).unwrap();
        assert_eq!(bundle.project.name, legacy_project.name);
        assert_eq!(bundle.dataset.columns, legacy_dataset.columns);
        assert_eq!(bundle.dataset.rows, legacy_dataset.rows);
        assert_eq!(bundle.results, legacy_results);
        assert!(bundle.pls_result.is_none());
        let cancelled = AtomicBool::new(true);
        let error = load_recovery_bundle_with_cancel(entry.clone(), Some(&cancelled)).unwrap_err();
        assert!(error.contains("calculation cancelled"), "{error}");

        let load_task = spawn_recovery_load(entry.clone(), Arc::new(AtomicBool::new(false)));
        let bundle = load_task
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(bundle.project.name, "Recovery Task");
        assert_eq!(bundle.results, legacy_results);
        let cancelled_load = spawn_recovery_load(entry, Arc::new(AtomicBool::new(true)));
        let error = cancelled_load
            .receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap_err();
        assert!(error.contains("calculation cancelled"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn workspace_scan_finds_project_json_files() {
        let dir = std::env::temp_dir().join(format!(
            "sembery-workspace-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let project_a = dir.join("alpha");
        let project_b = dir.join("beta");
        std::fs::create_dir_all(&project_a).unwrap();
        std::fs::create_dir_all(&project_b).unwrap();
        let model = |name: &str| ModelSpec {
            name: name.into(),
            constructs: Vec::new(),
            paths: Vec::new(),
        };
        let project = |name: &str, model_name: &str| Project {
            name: name.into(),
            data: "data.csv".into(),
            delimiter: ";".into(),
            model: model(model_name),
            options: Default::default(),
            missing_strategy: MissingStrategy::MeanReplacement,
            missing_marker: String::new(),
            decimal_separator: String::new(),
            escape_character: String::new(),
            encoding: "utf-8".into(),
            indicator_settings: BTreeMap::new(),
            column_renames: BTreeMap::new(),
            removed_columns: Vec::new(),
            layout: BTreeMap::new(),
            other_models: Vec::new(),
            construct_settings: BTreeMap::new(),
            model_types: BTreeMap::new(),
            named_groups: BTreeMap::new(),
            canvas_comments: Vec::new(),
        };
        std::fs::write(project_a.join("data.csv"), "x1;x2\n1;2\n3;4\n").unwrap();
        project("Alpha Study", "alpha model")
            .save(&project_a.join("project.json"))
            .unwrap();
        project("Beta Study", "beta model")
            .save(&project_b.join("project.json"))
            .unwrap();
        std::fs::write(dir.join("notes.json"), "{}").unwrap();
        let found = scan_workspace_projects(&dir);
        let names: Vec<&str> = found.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"Alpha Study"));
        assert!(names.contains(&"Beta Study"));
        assert!(!names.contains(&"notes.json"));
        assert_eq!(found.len(), 2);
        let alpha = found
            .iter()
            .find(|entry| entry.name == "Alpha Study")
            .unwrap();
        assert_eq!(alpha.data, "data.csv");
        assert_eq!(alpha.cases, Some(2));
        assert_eq!(alpha.models, vec!["alpha model"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn workspace_scan_reads_legacy_project_metadata() {
        let dir = temp_setup_dir("workspace-legacy");
        let project_dir = dir.join("legacy");
        std::fs::create_dir_all(&project_dir).unwrap();
        std::fs::write(project_dir.join("data.csv"), "x1;x2\n1;2\n3;4\n5;6\n").unwrap();
        let legacy = r#"{
  "name": "Import Fixture",
  "data": "data.csv",
  "delimiter": ";",
  "model": {"name": "fixture model", "constructs": [
    {"name": "A", "indicators": ["x1", "x2"], "mode": "a"}], "paths": []},
  "missing_strategy": "mean_replacement",
  "missing_marker": "-99",
  "decimal_separator": "."
}"#;
        std::fs::write(
            project_dir.join("project.json"),
            format!("\u{feff}{legacy}"),
        )
        .unwrap();
        let found = scan_workspace_projects(&dir);
        assert_eq!(found.len(), 1, "legacy project should be scanned");
        assert_eq!(found[0].name, "Import Fixture");
        assert_eq!(found[0].data, "data.csv");
        assert_eq!(found[0].cases, Some(3));
        assert_eq!(found[0].models, vec!["fixture model"]);
        let active = AtomicBool::new(false);
        let cancellable = scan_workspace_projects_with_cancel(&dir, Some(&active)).unwrap();
        assert_eq!(cancellable.len(), 1);
        assert_eq!(cancellable[0].name, "Import Fixture");
        assert_eq!(cancellable[0].cases, Some(3));
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            scan_workspace_projects_with_cancel(&dir, Some(&cancelled)),
            Err(pls_core::PlsError::Cancelled)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn synthetic_sample_installs_and_loads() {
        let dir = temp_setup_dir("sample-install");
        let project_path = install_sample_project("synthetic", Some(&dir)).unwrap();
        assert!(project_path.is_file());
        let (project, dataset) = Project::load(&project_path).unwrap();
        assert_eq!(project.name, "Synthetic two-construct demo");
        assert_eq!(dataset.n_obs(), 40);
        assert_eq!(dataset.n_vars(), 6);
        assert_eq!(project.model.constructs.len(), 2);
        assert_eq!(project.model.paths.len(), 1);
        assert_eq!(
            project.indicator_settings("x1").unwrap().scale_max,
            Some(7.0)
        );
        assert_eq!(
            project.model_type("Synthetic PLS-SEM model"),
            Some("PLS-SEM")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn duplicate_construct_names_stay_unique() {
        let constructs = vec![
            ConstructSpec {
                name: "COMP".into(),
                indicators: vec![],
                mode: Mode::A,
            },
            ConstructSpec {
                name: "COMP_2".into(),
                indicators: vec![],
                mode: Mode::A,
            },
        ];
        assert_eq!(unique_construct_name(&constructs, "COMP"), "COMP_3");
        assert_eq!(unique_construct_name(&constructs, "LIKE"), "LIKE");
    }

    #[test]
    fn visible_column_range_virtualizes_wide_sheets() {
        let offsets = [0.0, 100.0, 200.0, 300.0, 400.0];
        assert_eq!(visible_column_range(&offsets, 60.0, 0.0, 250.0), 0..2);
        assert_eq!(visible_column_range(&offsets, 60.0, 0.0, 258.0), 0..3);
        assert_eq!(visible_column_range(&offsets, 60.0, 260.0, 460.0), 1..4);
        assert_eq!(visible_column_range(&offsets, 60.0, 600.0, 800.0), 4..4);
        assert_eq!(visible_column_range(&[0.0], 0.0, 0.0, 100.0), 0..0);
    }

    #[test]
    fn visible_row_range_virtualizes_tall_pages_with_buffer() {
        // Scrolled partway: row 0 is above the viewport.
        assert_eq!(visible_row_range(-20.0, 0.0, 56.0, 28.0, 50), 0..4);
        // Header scrolled away, body starts below clip top.
        assert_eq!(visible_row_range(100.0, 100.0, 156.0, 28.0, 50), 0..3);
        // Scrolled deep into the page.
        let range = visible_row_range(100.0, 268.0, 324.0, 28.0, 50);
        assert_eq!(range, 6..9);
        // Clamped to the page bounds.
        let tail = visible_row_range(100.0, 1260.0, 1400.0, 28.0, 10);
        assert_eq!(tail, 10..10);
        assert_eq!(visible_row_range(0.0, 0.0, 100.0, 28.0, 0), 0..0);
    }

    fn temp_setup_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sembery-gui-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn setup_state_for(path: &Path, for_current: bool) -> DataSetupState {
        let mut state = DataSetupState {
            path: path.to_path_buf(),
            for_current,
            delimiter_choice: ";".into(),
            escape_choice: String::new(),
            encoding_choice: "utf-8".into(),
            missing_strategy: MissingStrategy::MeanReplacement,
            missing_marker: "-99".into(),
            decimal_choice: ",".into(),
            columns: Vec::new(),
            cases: 0,
            missing_total: 0,
            bulk_scale_type: ScaleType::Metric,
            bulk_min: String::new(),
            bulk_max: String::new(),
            error: None,
            refresh: false,
        };
        state.sync_preview().unwrap();
        state
    }

    #[test]
    fn data_setup_preview_table_bulk_change_and_totals() {
        let dir = temp_setup_dir("setup-preview");
        let path = dir.join("data.csv");
        std::fs::write(&path, "a;b\n1,5;10\n-99;20\n3,5;-99\n;30\n5,5;40\n").unwrap();
        let mut state = setup_state_for(&path, false);
        assert_eq!(state.cases, 5);
        assert_eq!(state.missing_total, 3);
        assert_eq!(state.columns.len(), 2);
        let a = state
            .columns
            .iter()
            .find(|row| row.original == "a")
            .unwrap();
        assert_eq!(a.missing, 2);
        assert_eq!(a.observed_min, Some(1.5));
        assert_eq!(a.observed_max, Some(5.5));
        assert_eq!(a.scale_type, ScaleType::Metric);
        assert_eq!(a.scale_min, "1.5");
        assert_eq!(a.scale_max, "5.5");
        let b = state
            .columns
            .iter()
            .find(|row| row.original == "b")
            .unwrap();
        assert_eq!(b.missing, 1);
        assert_eq!(b.observed_min, Some(10.0));
        assert_eq!(b.observed_max, Some(40.0));

        // Bulk change updates included indicators only.
        state.columns[1].include = false;
        state.bulk_scale_type = ScaleType::Ordinal;
        state.bulk_min = "1".into();
        state.bulk_max = "7".into();
        state.apply_bulk_change();
        assert_eq!(state.columns[0].scale_type, ScaleType::Ordinal);
        assert_eq!(state.columns[0].scale_min, "1");
        assert_eq!(state.columns[0].scale_max, "7");
        assert_eq!(state.columns[1].scale_type, ScaleType::Metric);
        assert_eq!(state.columns[1].scale_min, "10");

        // Changing the missing marker recalculates missing counts/totals.
        state.missing_marker.clear();
        state.sync_preview().unwrap();
        assert_eq!(state.missing_total, 1);
        assert_eq!(
            state
                .columns
                .iter()
                .find(|row| row.original == "a")
                .unwrap()
                .missing,
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn revisit_setup_rename_remove_block_used_and_persist_round_trip() {
        let dir = temp_setup_dir("setup-revisit");
        let data_path = dir.join("data.csv");
        std::fs::write(&data_path, "x1;x2;x3\n1;2;3\n2;3;4\n3;4;5\n").unwrap();
        let project_path = dir.join("project.json");
        let mut project = Project::new(
            "revisit",
            "data.csv",
            ModelSpec {
                name: "m".into(),
                constructs: vec![ConstructSpec {
                    name: "A".into(),
                    indicators: vec!["x1".into(), "x2".into()],
                    mode: Mode::A,
                }],
                paths: Vec::new(),
            },
        );
        let raw = read_data_with_options(&data_path, &project.import_options()).unwrap();
        // Rename x2 -> item_2, set ordinal scale on x1, remove unused x3.
        let mut state = setup_state_for(&data_path, true);
        state.missing_marker.clear();
        state.sync_preview().unwrap();
        for row in &mut state.columns {
            match row.original.as_str() {
                "x1" => {
                    row.scale_type = ScaleType::Ordinal;
                    row.scale_min = "1".into();
                    row.scale_max = "5".into();
                }
                "x2" => {
                    row.name_draft = "item_2".into();
                    row.scale_type = ScaleType::Ordinal;
                    row.scale_min = "1".into();
                    row.scale_max = "5".into();
                }
                "x3" => row.include = false,
                _ => {}
            }
        }
        let mut settings_by_final = BTreeMap::new();
        for row in &state.columns {
            if row.include {
                settings_by_final.insert(
                    row.name_draft.clone(),
                    IndicatorSettings::new(
                        row.scale_type,
                        parse_bound(&row.scale_min).unwrap(),
                        parse_bound(&row.scale_max).unwrap(),
                    ),
                );
            }
        }
        let (working, removed_current) = apply_revisit_setup(
            &mut project,
            &raw,
            &state,
            &settings_by_final,
            ";".into(),
            "utf-8".into(),
        )
        .unwrap();
        assert_eq!(working.columns, vec!["x1", "item_2"]);
        assert_eq!(removed_current, vec!["x3"]);
        assert_eq!(project.model.constructs[0].indicators, vec!["x1", "item_2"]);
        assert_eq!(project.removed_columns, vec!["x3"]);
        assert_eq!(
            project.column_renames.get("x2").map(String::as_str),
            Some("item_2")
        );
        let saved = project.indicator_settings("item_2").unwrap();
        assert_eq!(saved.scale_type, ScaleType::Ordinal);
        assert_eq!(saved.scale_min, Some(1.0));
        assert_eq!(saved.scale_max, Some(5.0));
        project.save(&project_path).unwrap();
        let (reloaded, dataset) = Project::load(&project_path).unwrap();
        assert_eq!(dataset.columns, vec!["x1", "item_2"]);
        assert_eq!(dataset.rows[0], vec![1.0, 2.0]);
        assert_eq!(
            reloaded
                .model
                .constructs
                .iter()
                .find(|construct| construct.name == "A")
                .unwrap()
                .indicators,
            vec!["x1", "item_2"]
        );
        assert_eq!(
            reloaded.indicator_settings("item_2").unwrap().scale_type,
            ScaleType::Ordinal
        );

        // Removing an indicator used by construct A is blocked with a clear message.
        let mut blocked_state = setup_state_for(&data_path, true);
        blocked_state.missing_marker.clear();
        blocked_state.sync_preview().unwrap();
        for row in &mut blocked_state.columns {
            if row.original == "x1" {
                row.include = false;
            }
        }
        let error = apply_revisit_setup(
            &mut project,
            &raw,
            &blocked_state,
            &settings_by_final,
            ";".into(),
            "utf-8".into(),
        )
        .unwrap_err();
        assert!(
            error.contains("x1") && error.contains("used by construct A"),
            "{error}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn indicator_statistics_cover_type_missings_center_spread_and_scales() {
        let rows = vec![
            vec![1.0, 2.0, 3.0, 4.0],
            vec![2.0, 2.0, 4.0, 4.0],
            vec![3.0, 4.0, 2.0, 4.0],
            vec![4.0, 3.0, 3.0, 5.0],
            vec![5.0, 5.0, 4.0, 3.0],
        ];
        let dataset = Dataset::new(
            vec!["x1".into(), "x2".into(), "x3".into(), "x4".into()],
            rows,
        )
        .unwrap();
        let mut project = Project::new(
            "stats",
            "data.csv",
            ModelSpec {
                name: "m".into(),
                constructs: Vec::new(),
                paths: Vec::new(),
            },
        );
        project.indicator_settings.insert(
            "x1".into(),
            IndicatorSettings::new(ScaleType::Ordinal, Some(1.0), Some(7.0)),
        );
        let source_missing = vec![2usize, 0, 0, 0];
        let stats = indicator_statistics(&dataset, &project, Some(&source_missing));
        let x1 = &stats[0];
        assert_eq!(x1.name, "x1");
        assert_eq!(x1.number, 1);
        assert_eq!(x1.type_code, "ORD");
        assert_eq!(x1.missings, 2);
        assert!((x1.mean - 3.0).abs() < 1e-9);
        assert!((x1.median - 3.0).abs() < 1e-9);
        assert_eq!(x1.scale_min, Some(1.0));
        assert_eq!(x1.scale_max, Some(7.0));
        assert_eq!(x1.observed_min, Some(1.0));
        assert_eq!(x1.observed_max, Some(5.0));
        assert!((x1.sd - 2.5_f64.sqrt()).abs() < 1e-9);
        let x2 = &stats[1];
        assert_eq!(x2.type_code, "MET");
        assert_eq!(x2.missings, 0);
        assert!((x2.mean - 3.2).abs() < 1e-9);
        assert!((x2.median - 3.0).abs() < 1e-9);
        assert_eq!(x2.scale_min, Some(2.0));
        assert_eq!(x2.scale_max, Some(5.0));

        let (headers, table) = indicator_statistics_table(&dataset, &project, None);
        assert_eq!(
            headers,
            vec![
                "Name",
                "No.",
                "Type",
                "Missings",
                "Mean",
                "Median",
                "Scale min",
                "Scale max",
                "Observed min",
                "Observed max",
                "Standard deviation"
            ]
        );
        assert_eq!(table[0][0], "x1");
        assert_eq!(table[0][2], "ORD");
        assert_eq!(table[0][10], "1.581");
        assert_eq!(table[1][9], "5");

        // Correlations, groups and the enriched column summary.
        let (headers, corr) = correlation_table(&dataset);
        assert_eq!(headers.len(), 5);
        assert_eq!(corr[0][0], "x1");
        assert_eq!(corr[0][1], "1.000");
        assert_eq!(corr[0][2], "0.849");
        assert_eq!(corr[3][4], "1.000");
        let mut grouped = dataset.clone();
        grouped.columns.push("grp".into());
        for (row, value) in grouped.rows.iter_mut().zip([1.0, 1.0, 2.0, 2.0, 2.0]) {
            row.push(value);
        }
        let counts = group_counts(&grouped, "grp");
        assert_eq!(counts, vec![("1".into(), 2), ("2".into(), 3)]);
        let summary = column_summary_text("x1", &[1.0, 2.0, f64::NAN, 4.0, 5.0]);
        assert!(summary.contains("n=4"), "{summary}");
        assert!(summary.contains("missing 1"), "{summary}");
        assert!(summary.contains("median 3.000"), "{summary}");
        assert!(summary.contains("sd 1.826"), "{summary}");
    }

    #[test]
    fn named_group_set_materialises_for_data_groups_and_mga_group_columns() {
        let mut project = Project::new(
            "groups",
            "data.csv",
            ModelSpec {
                name: "model".into(),
                constructs: Vec::new(),
                paths: Vec::new(),
            },
        );
        assert!(project.save_named_group("class", vec![1.0, 1.0, 2.0, 2.0, 2.0]));
        let mut dataset = Dataset::new(
            vec!["x1".into()],
            vec![vec![1.0], vec![2.0], vec![3.0], vec![4.0], vec![5.0]],
        )
        .unwrap();
        let column = project.apply_named_group(&mut dataset, "class").unwrap();
        assert_eq!(column, "group:class");
        assert_eq!(
            group_counts(&dataset, &column),
            vec![("1".into(), 2), ("2".into(), 3)]
        );
        assert_eq!(dataset.column_index(&column), Some(1));
        assert!(project.delete_named_group("class"));
        assert!(project.named_groups.is_empty());
        // Free-form canvas comments are persisted on the project with serde defaults.
        project.canvas_comments.push(pls_io::CanvasComment {
            x: 320.0,
            y: 410.0,
            text: "Check HTMT before reporting".into(),
        });
        let value = serde_json::to_value(&project).unwrap();
        let parsed: Project = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.canvas_comments.len(), 1);
        assert_eq!(
            parsed.canvas_comments[0].text,
            "Check HTMT before reporting"
        );
    }

    #[test]
    fn modal_focus_orders_cycle_explicitly() {
        assert_eq!(WORKSPACE_FOCUS_ITEMS, 6);
        assert_eq!(LATENT_FOCUS_ITEMS, 6);
        assert_eq!(DATA_SETUP_FOCUS_ITEMS, 8);
        assert_eq!(SETTINGS_FOCUS_ITEMS, 3 + SettingsCategory::ALL.len());
        assert_eq!(SHORTCUTS_FOCUS_ITEMS, 2 + SHORTCUT_ACTIONS.len());
        for count in [
            WORKSPACE_FOCUS_ITEMS,
            LATENT_FOCUS_ITEMS,
            DATA_SETUP_FOCUS_ITEMS,
            SETTINGS_FOCUS_ITEMS,
            SHORTCUTS_FOCUS_ITEMS,
        ] {
            assert!(count >= 2);
            let mut focus = 0;
            for _ in 0..count {
                focus = cycle_dialog_focus(focus, true, count);
                assert!(focus < count);
            }
            assert_eq!(focus, 0);
            assert_eq!(cycle_dialog_focus(0, false, count), count - 1);
            assert_eq!(cycle_dialog_focus(count - 1, true, count), 0);
            assert_eq!(cycle_dialog_focus(0, true, 0), 0);
        }
    }
}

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
use std::sync::{Arc, Mutex};
use std::time::Instant;

use i18n::{Lang, tr};

use analysis::{
    AnalysisForm, AnalysisKind, collect_report_sections, export_report, humanize, load_pls_result,
    load_results, run_analysis, save_outputs,
};
use canvas::{CanvasAction, LOGICAL_HEIGHT, LOGICAL_WIDTH};
use eframe::egui::{
    self, Align, Align2, CornerRadius, CursorIcon, FontId, Frame, Id, LayerId, Layout, Margin,
    Order, Pos2, Rect, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
};
use motion::AnimationLevel;
use pls_core::Dataset;
use pls_core::algorithm::{PlsResult, WeightingScheme, estimate};
use pls_core::model::{ConstructSpec, Mode, ModelSpec, PathSpec};
use pls_io::Project;
use pls_io::formats::{MissingStrategy, read_data};
use prefs::Preferences;
use serde_json::Value;
use sounds::SoundEvent;
use theme::{Palette, ThemeSet};
use update::UpdateState;
use widgets::{
    Icon, Tone, badge, banner, empty_state, field_label, icon_button, icon_button_enabled, mix,
    nav_item, outlined_button, paint_icon, primary_button_icon, render_table, soft_card, stat_tile,
    tonal_button, tonal_button_icon,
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
    pub(crate) analysis_filter: String,
    pub(crate) analysis_category: usize,
    pub(crate) overview_pls_settings_open: bool,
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
    const VALUE_FLAGS: [&str; 11] = [
        "--project",
        "--view",
        "--theme",
        "--lang",
        "--select",
        "--analysis-kind",
        "--screenshot",
        "--ui-scale",
        "--animation-level",
        "--settings",
        "--flip-preview",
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
            shortcuts_open: args.iter().any(|argument| argument == "--shortcuts"),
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
            analysis_filter: String::new(),
            analysis_category: 0,
            overview_pls_settings_open: false,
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
            app.recovery_entries = recovery::scan(&Preferences::config_dir());
            app.recovery_open = !app.recovery_entries.is_empty();
        }
        if args.iter().any(|argument| argument == "--graph-export") {
            app.graph_dialog_open = true;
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
            || self.save_conflict.is_some()
            || self.close_confirm_open
            || self.recovery_open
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
        self.view = View::Overview;
        self.selected_construct = None;
        self.selected_set.clear();
        self.selected_path = None;
        self.add_path_mode = false;
        self.connect_from = None;
        self.rename_buffer.clear();
        self.rename_focus = false;
        self.new_construct_name.clear();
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
            self.load_project(path);
        }
    }

    fn request_import_data(&mut self, path: PathBuf) {
        if self.project.is_some() && self.dirty {
            self.close_confirm_action = PendingCloseAction::ImportData(path);
            self.begin_close_confirm();
        } else {
            self.import_data_file(path);
        }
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
                self.load_project(path);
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
                let stamp = file_stamp(&path);
                let dir = path
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf();
                sweep_staging_dir(&dir);
                self.results = load_results(&dir);
                self.pls_result = load_pls_result(&dir);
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
                let parent = path.parent().unwrap_or_else(|| Path::new("."));
                sweep_staging_dir(parent);
                self.project_dir = Some(parent.to_path_buf());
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
                self.data_filter.clear();
                self.data_selected_rows.clear();
                self.data_row_anchor = None;
                self.data_context_column = None;
                self.form = AnalysisForm::default();
                self.form_error = None;
                self.report_message = None;
                let observations = dataset.n_obs();
                let columns = dataset.n_vars();
                self.dataset = Some(dataset);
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
                        "Imported {stem}: {observations} observations, {columns} columns. Add constructs in Model, then Save."
                    ),
                ));
                self.view = View::Data;
            }
            Err(error) => {
                diagnostics::log(
                    "file",
                    &format!("failed to import {}: {error}", path.display()),
                );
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

    fn run_pls(&mut self) {
        let mut form = self.form.clone();
        form.kind = AnalysisKind::Pls;
        if let Some(file) = self.run_form(&form) {
            self.results_file = file;
            self.view = View::Results;
        }
    }

    pub(crate) fn handle_canvas_actions(&mut self, actions: Vec<CanvasAction>) {
        for action in actions {
            match action {
                CanvasAction::ClearSelection => {
                    self.selected_construct = None;
                    self.selected_set.clear();
                    self.selected_path = None;
                    self.rename_focus = false;
                }
                CanvasAction::SelectConstruct(name, additive) => {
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
                self.load_project(path);
            }
            self.status = Some((Tone::Info, tr("Reloaded project from disk.").into()));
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
                                for category in SettingsCategory::ALL {
                                    if widgets::nav_item(
                                        ui,
                                        p,
                                        category.icon(),
                                        category.label(),
                                        self.settings_category == category,
                                    )
                                    .clicked()
                                    {
                                        category_clicked = Some(category);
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
                                        if icon_button(ui, p, Icon::Close, tr("Close settings"))
                                            .clicked()
                                        {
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
                                                shortcut_reference(ui, p);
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
                                    if reset_response.clicked() {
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
                                        if primary_button_icon(ui, p, Icon::Check, tr("Done")).clicked() {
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
                                if icon_button(ui, p, Icon::Close, tr("Close")).clicked() {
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
                                shortcut_reference(ui, p);
                            });
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if outlined_button(ui, p, tr("Close")).clicked() {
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
        if open && (backdrop || close) {
            self.shortcuts_open = false;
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
                self.recover_entry(entry);
            }
        }
    }

    fn recover_entry(&mut self, entry: recovery::RecoveryEntry) {
        match entry.snapshot.load_project_dataset() {
            Ok((project, dataset)) => {
                recovery::remove_snapshot(&entry.path);
                self.recovery_entries.retain(|item| item.path != entry.path);
                if self.recovery_entries.is_empty() {
                    self.recovery_open = false;
                }
                let source_path = entry.snapshot.source_path.as_deref().map(PathBuf::from);
                let dir = entry
                    .snapshot
                    .project_dir
                    .as_deref()
                    .map(PathBuf::from)
                    .or_else(|| {
                        source_path
                            .as_deref()
                            .and_then(Path::parent)
                            .map(Path::to_path_buf)
                    });
                self.clear_document_state();
                self.results = dir
                    .as_ref()
                    .map(|dir| load_results(dir))
                    .unwrap_or_default();
                self.pls_result = dir.as_ref().and_then(|dir| load_pls_result(dir));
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
                let name = self
                    .project
                    .as_ref()
                    .map(|project| project.name.clone())
                    .unwrap_or_default();
                self.status = Some((
                    Tone::Success,
                    format!(
                        "Recovered recovery draft for {name}. Review it and Save to update the project file."
                    ),
                ));
            }
            Err(error) => {
                diagnostics::log(
                    "file",
                    &format!("failed to recover draft {}: {error}", entry.path.display()),
                );
                self.status = Some((
                    Tone::Error,
                    format!("Could not recover that draft: {error}"),
                ));
            }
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
        let mut save_clicked = false;
        let mut save_as_clicked = false;
        let mut open_clicked = false;
        let mut close_project_clicked = false;
        let mut recent_clicked: Option<String> = None;
        let mut help_clicked = false;
        let mut update_clicked = false;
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
                    if primary_button_icon(ui, p, Icon::Play, tr("Run PLS"))
                        .on_hover_text(tr("Run the PLS-SEM algorithm (Ctrl+Enter)"))
                        .clicked()
                    {
                        run_clicked = true;
                    }
                } else {
                    let _ = widgets::disabled_button(ui, p, tr("Run PLS"));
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
        if save_clicked {
            self.save_project(false);
        }
        if save_as_clicked {
            self.save_project(true);
        }
        if open_clicked {
            self.open_dialog();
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
                        import_clicked = outlined_button(ui, p, tr("Import data file")).clicked();
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(tr("Tip: drop a project.json or data file (CSV, Excel, SPSS) anywhere in this window. Ctrl+O opens a project."))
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
            if import_clicked {
                self.import_data_dialog();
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
        let strategy = self.project.as_ref().map(|project| {
            match format!("{:?}", project.missing_strategy).as_str() {
                "MeanReplacement" => "Mean replacement".to_string(),
                "CasewiseDeletion" => "Casewise deletion".to_string(),
                other => other.to_string(),
            }
        });
        let mut import_clicked = false;
        let mut export_clicked = false;
        let mut reset_view = false;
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
                let count = values.len();
                let sum: f64 = values.iter().sum();
                let mean = sum / count as f64;
                let min = values.iter().copied().fold(f64::INFINITY, f64::min);
                let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} · {}: n={count} · mean {mean:.3} · min {min:.3} · max {max:.3} · sum {sum:.3}",
                            tr("Column summary"),
                            self.data_summary_column
                        ))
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
                                RichText::new(tr("No saved analyses yet. Run PLS or any analysis first."))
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
                                "No report sections yet. Run PLS or any analysis first.",
                            ))
                            .size(13.0)
                            .color(p.on_surface_variant),
                        );
                    });
                }
                const PREVIEW_SECTIONS: usize = 5;
                for (index, section) in sections.iter().take(PREVIEW_SECTIONS).enumerate() {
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
                        if let Some(text) = render_table(
                            ui,
                            p,
                            &format!("report_table_{index}"),
                            &section.headers,
                            &section.rows,
                            if index == 0 { 10 } else { 6 },
                        ) {
                            copied = Some(text);
                        }
                    });
                    ui.add_space(12.0);
                }
                if sections.len() > PREVIEW_SECTIONS {
                    ui.label(
                        RichText::new(format!(
                            "Showing {PREVIEW_SECTIONS} of {} sections · export the report to include every section.",
                            sections.len()
                        ))
                        .size(12.0)
                        .color(p.on_surface_variant),
                    );
                    ui.add_space(8.0);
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
        }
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
            Keys {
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
            }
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
                "Run PLS (or the current analysis in Analysis)",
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
            ("Ctrl+Z", "Undo"),
            ("Ctrl+Y / Ctrl+Shift+Z", "Redo"),
            ("Ctrl+C / Ctrl+V", "Copy / paste selected constructs"),
            ("Ctrl+D", "Duplicate selected constructs"),
            ("Ctrl+A", "Select all constructs"),
            ("Delete", "Delete selected construct(s) or path"),
            ("F2 / double-click", "Rename selected construct"),
            ("Double-click empty canvas", "Add construct at pointer"),
            ("Arrow keys", "Nudge selected constructs"),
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

fn shortcut_reference(ui: &mut Ui, p: &Palette) {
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
        self.graph_dialog_window(&ctx, &p);
        self.save_conflict_window(&ctx, &p);
        self.close_confirm_window(&ctx, &p);
        self.recovery_window(&ctx, &p);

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
        "Sembery {} · PLS-SEM desktop workspace\n\nUsage: sembery-gui [project.json] [options]\n\nOptions:\n  --project <path>           Open a Sembery project file\n  --view <name>              overview | data | model | results | analysis | report\n  --theme <slug>             classic, ash-grey, matte-carbon, nightfall, meteorite, aurora, sage, colorblind-dark\n  --lang <en|id>             Interface language\n  --ui-scale <0.75-1.75>     Interface zoom multiplier (on top of the Windows display scale)\n  --animation-level <level>  off | minimal | balanced | dynamic | exaggerated\n  --settings <category>      Open Settings on appearance, motion, sound, language, editor, workspace, keyboard or about\n  --preferences              Open Settings\n  --shortcuts                Open the keyboard shortcut reference\n  --graph-export             Open the graph export dialog (verification)\n  --theme-menu-open          Open the Settings theme dropdown (verification)\n  --sound-menu-open          Open the first sound dropdown in Settings (verification)\n  --flip-preview <theme>:<p> Preview the UI triangle-flip theme transition at progress p (verification)\n  --version, -V              Print version and exit\n  --help, -h                 Print this help and exit",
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
}

mod analysis;
mod canvas;
mod theme;
mod views;
mod widgets;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use analysis::{
    AnalysisForm, AnalysisKind, collect_report_sections, export_report, humanize, load_pls_result,
    load_results, run_analysis, save_outputs,
};
use canvas::CanvasAction;
use eframe::egui::{
    self, Align, CornerRadius, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense, Ui, Vec2,
};
use pls_core::Dataset;
use pls_core::algorithm::PlsResult;
use pls_io::Project;
use serde_json::Value;
use theme::{Palette, ThemeMode};
use widgets::{
    Icon, Tone, badge, banner, empty_state, icon_button, nav_item, outlined_button, paint_icon,
    primary_button_icon, render_table, soft_card, stat_tile, tonal_button, tonal_button_icon,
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
        match self {
            View::Overview => "Overview",
            View::Data => "Data",
            View::Model => "Model",
            View::Results => "Results",
            View::Analysis => "Analysis",
            View::Report => "Report",
        }
    }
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
    pub(crate) theme: ThemeMode,
    applied_theme: Option<ThemeMode>,
    pub(crate) status: Option<(Tone, String)>,
    pub(crate) data_page: usize,
    pub(crate) data_rows_per_page: usize,
    pub(crate) selected_construct: Option<String>,
    pub(crate) selected_path: Option<usize>,
    pub(crate) add_path_mode: bool,
    pub(crate) connect_from: Option<String>,
    pub(crate) rename_buffer: String,
    pub(crate) new_construct_name: String,
    pub(crate) results_file: String,
    pub(crate) form: AnalysisForm,
    pub(crate) form_error: Option<String>,
    pub(crate) report_message: Option<(Tone, String)>,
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
        let theme = match parse_arg(&args, "--theme").as_deref() {
            Some("dark") => ThemeMode::Dark,
            _ => ThemeMode::Light,
        };
        theme::apply(&cc.egui_ctx, theme);
        let mut app = Self {
            project_file: None,
            project_path_input: String::new(),
            project: None,
            dataset: None,
            project_dir: None,
            results: BTreeMap::new(),
            pls_result: None,
            view: View::Overview,
            theme,
            applied_theme: Some(theme),
            status: None,
            data_page: 0,
            data_rows_per_page: 50,
            selected_construct: None,
            selected_path: None,
            add_path_mode: false,
            connect_from: None,
            rename_buffer: String::new(),
            new_construct_name: String::new(),
            results_file: String::new(),
            form: AnalysisForm::default(),
            form_error: None,
            report_message: None,
            screenshot_path: parse_arg(&args, "--screenshot").map(PathBuf::from),
            screenshot_requested: false,
            screenshot_request_frame: 0,
            screenshot_done: Arc::new(AtomicBool::new(false)),
            frame_count: 0,
            exit_after_screenshot: parse_arg(&args, "--screenshot").is_some(),
        };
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

    pub(crate) fn is_ready(&self) -> bool {
        self.project.is_some() && self.dataset.is_some()
    }

    fn load_project(&mut self, path: PathBuf) {
        match Project::load(&path) {
            Ok((project, dataset)) => {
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
                self.selected_path = None;
                self.add_path_mode = false;
                self.connect_from = None;
                self.new_construct_name.clear();
                self.form = AnalysisForm::default();
                self.form_error = None;
                self.report_message = None;
                self.init_form_defaults();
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

    fn save_project(&mut self) {
        let Some(project) = self.project.as_ref() else {
            self.status = Some((Tone::Error, "Open a project before saving.".into()));
            return;
        };
        let path = if let Some(path) = self.project_file.clone() {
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
        match project.save(&path) {
            Ok(()) => {
                self.project_file = Some(path.clone());
                self.project_path_input = path.display().to_string();
                self.status = Some((Tone::Success, format!("Saved {}.", path.display())));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not save project: {error}")));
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

    fn handle_canvas_actions(&mut self, actions: Vec<CanvasAction>) {
        for action in actions {
            match action {
                CanvasAction::ClearSelection => {
                    self.selected_construct = None;
                    self.selected_path = None;
                }
                CanvasAction::SelectConstruct(name) => {
                    if self.selected_construct.as_deref() != Some(name.as_str()) {
                        self.rename_buffer = name.clone();
                    }
                    self.selected_construct = Some(name);
                    self.selected_path = None;
                    self.form_error = None;
                }
                CanvasAction::SelectPath(index) => {
                    self.selected_path = Some(index);
                    self.selected_construct = None;
                }
                CanvasAction::Move(name, position) => {
                    if let Some(project) = self.project.as_mut() {
                        project.layout.insert(name, position);
                    }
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
                            if let Some(project) = self.project.as_mut() {
                                if project
                                    .model
                                    .paths
                                    .iter()
                                    .any(|path| path.from == source && path.to == name)
                                {
                                    duplicate = true;
                                } else {
                                    project.model.paths.push(pls_core::model::PathSpec {
                                        from: source.clone(),
                                        to: name.clone(),
                                    });
                                    added = true;
                                }
                            }
                            self.connect_from = None;
                            self.add_path_mode = false;
                            if added {
                                self.status =
                                    Some((Tone::Success, format!("Added path {source} → {name}.")));
                            } else if duplicate {
                                self.status = Some((
                                    Tone::Error,
                                    format!("The path {source} → {name} already exists."),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    fn view_subtitle(&self) -> String {
        match self.view {
            View::Overview => self
                .project
                .as_ref()
                .map(|project| project.name.clone())
                .unwrap_or_else(|| "Open a project to begin".into()),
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
            View::Model => "Draw constructs and structural paths".into(),
            View::Results => "Estimates saved for this project".into(),
            View::Analysis => "Run any SmartPLS analysis".into(),
            View::Report => "Export HTML, Markdown, CSV, Excel or Word".into(),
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
                            RichText::new("No project open")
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
        let dark = self.theme.is_dark();
        let mut run_clicked = false;
        let mut save_clicked = false;
        let mut open_clicked = false;
        let mut theme_clicked = false;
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
                    if primary_button_icon(ui, p, Icon::Play, "Run PLS").clicked() {
                        run_clicked = true;
                    }
                } else {
                    let _ = widgets::disabled_button(ui, p, "Run PLS");
                }
                if ready && outlined_button(ui, p, "Save").clicked() {
                    save_clicked = true;
                }
                if outlined_button(ui, p, "Open").clicked() {
                    open_clicked = true;
                }
                if icon_button(
                    ui,
                    p,
                    Icon::Theme,
                    if dark {
                        "Use light theme"
                    } else {
                        "Use dark theme"
                    },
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
            self.save_project();
        }
        if open_clicked {
            self.open_dialog();
        }
        if theme_clicked {
            self.theme = if self.theme.is_dark() {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            };
        }
    }

    fn overview_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(project) = self.project.as_ref() else {
            ui.add_space(20.0);
            let mut open_clicked = false;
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
                    RichText::new("Structural equation modeling, without the clutter")
                        .size(24.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(
                        "Open a Sembery project to inspect your data, draw a path model, run PLS-SEM analyses and export a report. Everything stays in plain JSON next to your data.",
                    )
                    .size(14.0)
                    .color(p.on_surface_variant),
                );
                ui.add_space(10.0);
                open_clicked = primary_button_icon(ui, p, Icon::Open, "Open project").clicked();
                ui.add_space(4.0);
                ui.label(
                    RichText::new("You can also launch with --project path/to/project.json")
                        .size(12.0)
                        .color(p.on_surface_variant),
                );
                ui.add_space(6.0);
            });
            if open_clicked {
                self.open_dialog();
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
                    if primary_button_icon(ui, p, Icon::Play, "Run PLS").clicked() {
                        run_clicked = true;
                    }
                    if tonal_button_icon(ui, p, Icon::Chart, "Open analysis launcher").clicked() {
                        launcher_clicked = true;
                    }
                    if outlined_button(ui, p, "Report & export").clicked() {
                        export_clicked = true;
                    }
                    if outlined_button(ui, p, "Open project folder").clicked() {
                        open_clicked = true;
                    }
                });
            });
            ui.add_space(14.0);
            ui.horizontal_wrapped(|ui| {
                stat_tile(ui, p, Icon::Data, "Observations", &n.to_string(), "rows in the dataset");
                stat_tile(ui, p, Icon::Sliders, "Columns", &columns.to_string(), "observed variables");
                stat_tile(ui, p, Icon::Model, "Constructs", &constructs.to_string(), "composites in the model");
                stat_tile(ui, p, Icon::Connect, "Paths", &paths.to_string(), "structural relationships");
                stat_tile(ui, p, Icon::Results, "Saved analyses", &saved.to_string(), "result files on disk");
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
        if let Some(file) = open_result {
            self.results_file = file;
            self.view = View::Results;
        }
    }

    fn data_view(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(dataset) = self.dataset.as_ref() else {
            empty_state(
                ui,
                p,
                Icon::Data,
                "No dataset loaded",
                "Open a project with a CSV, Excel or SPSS data file to inspect observations here.",
            );
            return;
        };
        let n = dataset.n_obs();
        let per_page = self.data_rows_per_page.max(1);
        let pages = n.div_ceil(per_page).max(1);
        if self.data_page >= pages {
            self.data_page = pages - 1;
        }
        let start = self.data_page * per_page;
        let end = (start + per_page).min(n);
        let columns = dataset.columns.clone();
        let rows: Vec<&Vec<f64>> = dataset.rows[start..end].iter().collect();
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
        ui.add_space(10.0);
        let mut prev = false;
        let mut next = false;
        let mut new_per_page = self.data_rows_per_page;
        ui.horizontal(|ui| {
            if outlined_button(ui, p, "Previous").clicked() {
                prev = true;
            }
            if outlined_button(ui, p, "Next").clicked() {
                next = true;
            }
            ui.label(
                RichText::new(format!(
                    "Rows {}–{} of {n} · page {} of {pages}",
                    if n == 0 { 0 } else { start + 1 },
                    end,
                    self.data_page + 1
                ))
                .size(12.5)
                .color(p.on_surface_variant),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("rows_per_page")
                    .selected_text(new_per_page.to_string())
                    .width(72.0)
                    .show_ui(ui, |ui| {
                        for option in [25usize, 50, 100] {
                            ui.selectable_value(&mut new_per_page, option, option.to_string());
                        }
                    });
                ui.label(
                    RichText::new("Rows per page")
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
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
        }
        ui.add_space(8.0);
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let max_height = (ui.available_height() - 20.0).max(240.0);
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
                            for column in &columns {
                                ui.label(
                                    RichText::new(column)
                                        .size(11.5)
                                        .strong()
                                        .color(p.on_surface_variant),
                                );
                            }
                            ui.end_row();
                            for (offset, row) in rows.iter().enumerate() {
                                ui.label(
                                    RichText::new((start + offset + 1).to_string())
                                        .monospace()
                                        .size(12.0)
                                        .color(p.on_surface_variant),
                                );
                                for value in row.iter() {
                                    ui.label(
                                        RichText::new(format_cell(*value))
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
                    RichText::new("Report export")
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
                    if primary_button_icon(ui, p, Icon::Download, "HTML report").clicked() {
                        export = Some("html");
                    }
                    if tonal_button(ui, p, "Markdown").clicked() {
                        export = Some("md");
                    }
                    if tonal_button(ui, p, "CSV tables").clicked() {
                        export = Some("csv");
                    }
                    if outlined_button(ui, p, "Excel workbook").clicked() {
                        export = Some("xlsx");
                    }
                    if outlined_button(ui, p, "Word document").clicked() {
                        export = Some("docx");
                    }
                    if outlined_button(ui, p, "Export all formats").clicked() {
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
                    RichText::new("Included results")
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
        let (open, save, run) = ctx.input(|input| {
            (
                input.modifiers.ctrl && input.key_pressed(egui::Key::O),
                input.modifiers.ctrl && input.key_pressed(egui::Key::S),
                input.modifiers.ctrl && input.key_pressed(egui::Key::Enter),
            )
        });
        if open {
            self.open_dialog();
        }
        if save {
            self.save_project();
        }
        if run {
            self.run_pls();
        }
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot_path.clone() else {
            return;
        };
        if !self.screenshot_requested && self.frame_count >= 8 {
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
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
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
            RichText::new("Model structure")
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
            RichText::new("Saved analyses")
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
        if self.applied_theme != Some(self.theme) {
            theme::apply(&ctx, self.theme);
            self.applied_theme = Some(self.theme);
        }
        self.handle_shortcuts(&ctx);
        if self.view == View::Model && ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.add_path_mode = false;
            self.connect_from = None;
        }
        let p = self.theme.palette();

        egui::Panel::left("nav_rail")
            .exact_size(236.0)
            .resizable(false)
            .frame(Frame::NONE.fill(p.surface).inner_margin(Margin {
                left: 14,
                right: 14,
                top: 18,
                bottom: 14,
            }))
            .show(ui, |ui| self.nav_rail(ui, &p));

        egui::Panel::top("top_bar")
            .frame(Frame::NONE.fill(p.bg).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 18,
                bottom: 8,
            }))
            .show(ui, |ui| self.top_bar(ui, &p));

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(p.bg).inner_margin(Margin {
                left: 28,
                right: 28,
                top: 8,
                bottom: 20,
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
                match self.view {
                    View::Overview => self.overview_view(ui, &p),
                    View::Data => self.data_view(ui, &p),
                    View::Model => self.model_view(ui, &p),
                    View::Results => self.results_view(ui, &p),
                    View::Analysis => self.analysis_view(ui, &p),
                    View::Report => self.report_view(ui, &p),
                }
            });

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

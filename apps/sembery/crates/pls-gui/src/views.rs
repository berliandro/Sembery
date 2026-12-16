//! Model editor view, results browser and analysis launcher.

use eframe::egui::{self, Align, Layout, RichText, ScrollArea, Ui, Vec2};
use pls_core::advanced::NcaCeiling;
use pls_core::model::{ConstructSpec, Mode};
use pls_io::report::{self, ReportSection};

use crate::SemberyApp;
use crate::View;
use crate::analysis::{AnalysisKind, humanize};
use crate::canvas;
use crate::theme::Palette;
use crate::validation::{Severity, validate_model};
use crate::widgets::{
    self, Icon, Tone, banner, danger_button, empty_state, field_label, icon_button,
    icon_button_enabled, outlined_button, outlined_button_icon, primary_button_icon, render_table,
    tonal_button_icon,
};

enum InspectorAction {
    Rename(String),
    SetMode(Mode),
    RemoveIndicator(String),
    AddIndicator(String),
    DeleteConstruct,
    DeletePath(usize),
    SwapPath(usize),
    AddConstruct,
    FocusConstruct(String),
    ToggleSelection(String),
}

impl SemberyApp {
    // ---------------------------------------------------------------------
    // Model editor
    // ---------------------------------------------------------------------

    pub(crate) fn model_view(&mut self, ui: &mut Ui, p: &Palette) {
        if !self.is_ready() {
            empty_state(
                ui,
                p,
                Icon::Model,
                crate::i18n::tr("No model loaded"),
                crate::i18n::tr(
                    "Open a project to draw its constructs, indicators and structural paths.",
                ),
            );
            return;
        }
        let available = ui.available_size();
        let inspector_width = if available.x > 1080.0 { 320.0 } else { 286.0 };
        let canvas_width = (available.x - inspector_width - 16.0).max(360.0);
        let mut actions: Vec<canvas::CanvasAction> = Vec::new();
        let mut toggle_connect = false;
        let mut auto_layout = false;
        let mut focus_new = false;
        let mut undo_clicked = false;
        let mut redo_clicked = false;
        let mut zoom_in = false;
        let mut zoom_out = false;
        let mut fit_view = false;
        let mut toggle_indicators = false;
        let mut paste_clicked = false;
        let mut toggle_auto_recalc = false;
        let mut graph_dialog_clicked = false;
        let mut toggle_snap = false;
        let auto_recalc = self.auto_recalculate;
        let problems = match (self.project.as_ref(), self.dataset.as_ref()) {
            (Some(project), Some(dataset)) => validate_model(dataset, project),
            _ => Vec::new(),
        };
        let error_constructs: Vec<String> = problems
            .iter()
            .filter(|problem| problem.severity == Severity::Error)
            .filter_map(|problem| problem.construct.clone())
            .collect();
        let warning_constructs: Vec<String> = problems
            .iter()
            .filter(|problem| problem.severity == Severity::Warning)
            .filter_map(|problem| problem.construct.clone())
            .collect();
        let error_paths: Vec<usize> = problems
            .iter()
            .filter(|problem| problem.severity == Severity::Error)
            .filter_map(|problem| problem.path)
            .collect();
        let bg_override = if self.graph_override_background {
            Some(egui::Color32::WHITE)
        } else {
            None
        };
        let show_grid = self.prefs.show_grid;
        let snap_to_grid = self.prefs.snap_to_grid;
        let mut problem_select: Option<(Option<String>, Option<usize>)> = None;
        let can_paste = !self.clipboard.is_empty();
        let can_undo = !self.undo_stack.is_empty();
        let can_redo = !self.redo_stack.is_empty();
        let zoom = self.canvas_view.zoom;
        let show_indicators = self.show_indicators;
        let selected_set = self.selected_set.clone();

        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(canvas_width, available.y),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 6.0);
                        ui.horizontal_wrapped(|ui| {
                            if tonal_button_icon(ui, p, Icon::Plus, crate::i18n::tr("New construct"))
                                .on_hover_text(crate::i18n::tr(
                                    "Add a construct and focus its name in the inspector",
                                ))
                                .clicked()
                            {
                                focus_new = true;
                            }
                            let connect_label = if self.add_path_mode {
                                crate::i18n::tr("Cancel connect")
                            } else {
                                crate::i18n::tr("Add path")
                            };
                            let connect_clicked = if self.add_path_mode {
                                tonal_button_icon(ui, p, Icon::Connect, connect_label)
                            } else {
                                outlined_button_icon(ui, p, Icon::Connect, connect_label)
                            }
                            .on_hover_text(crate::i18n::tr(
                                "Draw a structural path between constructs (Esc cancels)",
                            ))
                            .clicked();
                            if connect_clicked {
                                toggle_connect = true;
                            }
                            if icon_button_enabled(
                                ui,
                                p,
                                Icon::Paste,
                                crate::i18n::tr("Paste construct (Ctrl+V)"),
                                can_paste,
                            )
                            .clicked()
                            {
                                paste_clicked = true;
                            }
                            widgets::toolbar_divider(ui, p);
                            if icon_button_enabled(
                                ui,
                                p,
                                Icon::Undo,
                                crate::i18n::tr("Undo (Ctrl+Z)"),
                                can_undo,
                            )
                            .clicked()
                            {
                                undo_clicked = true;
                            }
                            if icon_button_enabled(
                                ui,
                                p,
                                Icon::Redo,
                                crate::i18n::tr("Redo (Ctrl+Y)"),
                                can_redo,
                            )
                            .clicked()
                            {
                                redo_clicked = true;
                            }
                            widgets::toolbar_divider(ui, p);
                            if icon_button(
                                ui,
                                p,
                                Icon::Refresh,
                                crate::i18n::tr("Auto layout · arrange constructs automatically"),
                            )
                            .clicked()
                            {
                                auto_layout = true;
                            }
                            if widgets::toolbar_toggle_button(
                                ui,
                                p,
                                Icon::Eye,
                                crate::i18n::tr("Show indicator labels on canvas"),
                                show_indicators,
                            )
                            .clicked()
                            {
                                toggle_indicators = true;
                            }
                            let mut auto_recalc_menu = auto_recalc;
                            let mut snap_menu = snap_to_grid;
                            let more_response =
                                icon_button(ui, p, Icon::More, crate::i18n::tr("More model actions"));
                            let _ = egui::Popup::from_toggle_button_response(&more_response)
                                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                .width(220.0)
                                .gap(6.0)
                                .frame(widgets::popup_frame(p))
                                .show(|ui| {
                                    ui.set_min_width(204.0);
                                    if ui
                                        .checkbox(
                                            &mut auto_recalc_menu,
                                            crate::i18n::tr("Auto recalc"),
                                        )
                                        .on_hover_text(crate::i18n::tr(
                                            "Recalculate the PLS model automatically after model edits",
                                        ))
                                        .changed()
                                    {
                                        toggle_auto_recalc = true;
                                    }
                                    if ui
                                        .checkbox(&mut snap_menu, crate::i18n::tr("Snap to grid"))
                                        .on_hover_text(crate::i18n::tr(
                                            "Snap dragged constructs to the 30 px grid",
                                        ))
                                        .changed()
                                    {
                                        toggle_snap = true;
                                    }
                                    ui.separator();
                                    if ui
                                        .button(crate::i18n::tr("Export graph…"))
                                        .on_hover_text(crate::i18n::tr(
                                            "Copy PNG or save PNG / SVG of the model canvas",
                                        ))
                                        .clicked()
                                    {
                                        graph_dialog_clicked = true;
                                        ui.close();
                                    }
                                });
                            if !problems.is_empty() {
                                let label = format!(
                                    "{} ({})",
                                    crate::i18n::tr("Problems"),
                                    problems.len()
                                );
                                let problems_response = widgets::toolbar_popup_button(
                                    ui,
                                    p,
                                    &label,
                                    Some(Icon::Warning),
                                    true,
                                    crate::i18n::tr("Validation problems · click to review"),
                                );
                                let _ = egui::Popup::from_toggle_button_response(&problems_response)
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                    .width(360.0)
                                    .gap(6.0)
                                    .frame(widgets::popup_frame(p))
                                    .show(|ui| {
                                        ui.set_min_width(344.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({})",
                                                crate::i18n::tr("Problems"),
                                                problems.len()
                                            ))
                                            .size(12.5)
                                            .strong()
                                            .color(p.on_surface),
                                        );
                                        ui.separator();
                                        ScrollArea::vertical()
                                            .id_salt("model_problems_popup")
                                            .max_height(220.0)
                                            .show(ui, |ui| {
                                                for problem in &problems {
                                                    let color = if problem.severity == Severity::Error {
                                                        p.error
                                                    } else {
                                                        p.chart_amber
                                                    };
                                                    let fill = if problem.severity == Severity::Error {
                                                        p.error_container
                                                    } else {
                                                        p.surface_container
                                                    };
                                                    let response = ui.add(
                                                        egui::Button::new(
                                                            RichText::new(&problem.message)
                                                                .size(12.0)
                                                                .color(color),
                                                        )
                                                        .fill(fill)
                                                        .stroke(egui::Stroke::new(1.0, color))
                                                        .corner_radius(egui::CornerRadius::same(8))
                                                        .min_size(Vec2::new(0.0, 26.0)),
                                                    );
                                                    if response
                                                        .on_hover_text(crate::i18n::tr(
                                                            "Click to select the affected element",
                                                        ))
                                                        .clicked()
                                                    {
                                                        problem_select = Some((
                                                            problem.construct.clone(),
                                                            problem.path,
                                                        ));
                                                        ui.close();
                                                    }
                                                }
                                            });
                                    });
                            }
                            if self.add_path_mode {
                                let hint = match &self.connect_from {
                                    Some(source) => {
                                        format!(
                                            "Click the target construct for {source} (Esc cancels)"
                                        )
                                    }
                                    None => crate::i18n::tr(
                                        "Click the source construct (Esc cancels)",
                                    )
                                    .to_string(),
                                };
                                ui.label(RichText::new(hint).size(12.0).color(p.secondary));
                            }
                            widgets::toolbar_divider(ui, p);
                            if icon_button(ui, p, Icon::ZoomOut, crate::i18n::tr("Zoom out (-)"))
                                .clicked()
                            {
                                zoom_out = true;
                            }
                            ui.label(
                                RichText::new(format!("{:.0}%", zoom * 100.0))
                                    .size(12.0)
                                    .color(p.on_surface_variant),
                            );
                            if icon_button(ui, p, Icon::ZoomIn, crate::i18n::tr("Zoom in (+)"))
                                .clicked()
                            {
                                zoom_in = true;
                            }
                            if icon_button(ui, p, Icon::Fit, crate::i18n::tr("Fit canvas (F)"))
                                .clicked()
                            {
                                fit_view = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    let Some(project) = self.project.as_mut() else {
                        return;
                    };
                    let result = self.pls_result.as_ref();
                    let selected_construct = self.selected_construct.as_deref();
                    let selected_path = self.selected_path;
                    let connect_from = self.connect_from.as_deref();
                    let add_path_mode = self.add_path_mode;
                    actions = canvas::show(
                        ui,
                        p,
                        &project.model.constructs,
                        &project.model.paths,
                        &mut project.layout,
                        result,
                        selected_construct,
                        &selected_set,
                        selected_path,
                        connect_from,
                        add_path_mode,
                        &mut self.canvas_view,
                        show_indicators,
                        &error_constructs,
                        &warning_constructs,
                        &error_paths,
                        bg_override,
                        show_grid,
                        snap_to_grid,
                        can_paste,
                    );
                },
            );
            ui.add_space(16.0);
            ui.allocate_ui_with_layout(
                Vec2::new(inspector_width, available.y),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_salt("inspector_scroll")
                        .show(ui, |ui| self.inspector(ui, p, focus_new));
                },
            );
        });

        if paste_clicked {
            self.paste_clipboard(None);
        }
        if undo_clicked {
            self.undo();
        }
        if redo_clicked {
            self.redo();
        }
        if zoom_in {
            self.canvas_view.zoom_by(1.15);
        }
        if zoom_out {
            self.canvas_view.zoom_by(1.0 / 1.15);
        }
        if fit_view {
            self.canvas_view.fit();
        }
        if toggle_indicators {
            self.show_indicators = !self.show_indicators;
        }
        if toggle_auto_recalc {
            self.auto_recalculate = !self.auto_recalculate;
            if self.auto_recalculate && self.pls_result.is_some() {
                self.model_dirty = true;
            }
        }
        if graph_dialog_clicked {
            self.graph_dialog_open = true;
        }
        if toggle_snap {
            self.prefs.snap_to_grid = !self.prefs.snap_to_grid;
            self.prefs.save();
        }
        if let Some((construct, path)) = problem_select {
            if let Some(name) = construct {
                self.selected_construct = Some(name.clone());
                self.selected_set = vec![name.clone()];
                self.rename_buffer = name;
                self.selected_path = None;
                self.rename_focus = false;
            } else if let Some(index) = path {
                self.selected_path = Some(index);
                self.selected_construct = None;
                self.selected_set.clear();
            }
        }
        if toggle_connect {
            self.add_path_mode = !self.add_path_mode;
            self.connect_from = None;
        }
        if auto_layout {
            self.handle_canvas_actions(vec![canvas::CanvasAction::AutoLayout]);
        }
        self.handle_canvas_actions(actions);
    }

    fn inspector(&mut self, ui: &mut Ui, p: &Palette, focus_new: bool) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        let mut action: Option<InspectorAction> = None;
        if self.selected_set.len() > 1 {
            let names = self.selected_set.clone();
            let mut copy = false;
            let mut delete = false;
            let mut align: Option<&'static str> = None;
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!("{} constructs selected", names.len()))
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(crate::i18n::tr(
                        "Drag any selected construct to move the group, or use the actions below.",
                    ))
                    .size(12.5)
                    .color(p.on_surface_variant),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for name in &names {
                        let response = widgets::chip(ui, p, name, true)
                            .on_hover_text(crate::i18n::tr(
                                "Click to select only this construct · Ctrl+click to remove it from the selection",
                            ));
                        if response.clicked() {
                            let ctrl = ui.input(|input| {
                                input.modifiers.ctrl || input.modifiers.command
                            });
                            if ctrl {
                                action = Some(InspectorAction::ToggleSelection(name.clone()));
                            } else {
                                action = Some(InspectorAction::FocusConstruct(name.clone()));
                            }
                        }
                    }
                });
                ui.add_space(8.0);
                field_label(ui, p, crate::i18n::tr("Align selected elements"));
                ui.horizontal_wrapped(|ui| {
                    if outlined_button(ui, p, crate::i18n::tr("Left")).clicked() {
                        align = Some("left");
                    }
                    if outlined_button(ui, p, crate::i18n::tr("Right")).clicked() {
                        align = Some("right");
                    }
                    if outlined_button(ui, p, crate::i18n::tr("Top")).clicked() {
                        align = Some("top");
                    }
                    if outlined_button(ui, p, crate::i18n::tr("Bottom")).clicked() {
                        align = Some("bottom");
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if tonal_button_icon(ui, p, Icon::Copy, crate::i18n::tr("Copy")).clicked() {
                        copy = true;
                    }
                    if danger_button(ui, p, Some(Icon::Trash), crate::i18n::tr("Delete selected"))
                        .clicked()
                    {
                        delete = true;
                    }
                });
            });
            if let Some(edge) = align {
                self.align_selected(&names, edge);
            }
            if copy {
                self.copy_selected();
            }
            if delete {
                self.delete_selection();
            }
            if let Some(action) = action {
                self.apply_inspector_action(action);
            }
            return;
        }
        let selected_construct = self.selected_construct.clone();
        let selected_path = self.selected_path;
        let path_info = selected_path.and_then(|index| {
            project.model.paths.get(index).map(|path| {
                (
                    path.from.clone(),
                    path.to.clone(),
                    project.model.paths.len(),
                )
            })
        });
        let construct_info = selected_construct.as_ref().and_then(|name| {
            project
                .model
                .constructs
                .iter()
                .find(|c| &c.name == name)
                .map(|construct| {
                    (
                        construct.name.clone(),
                        construct.indicators.clone(),
                        construct.mode,
                        construct.indicators.len(),
                    )
                })
        });
        let all_indicators: Vec<String> = project
            .model
            .constructs
            .iter()
            .flat_map(|construct| construct.indicators.clone())
            .collect();
        let available_columns: Vec<String> = self
            .dataset
            .as_ref()
            .map(|dataset| {
                dataset
                    .columns
                    .iter()
                    .filter(|column| !all_indicators.contains(column))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let construct_names: Vec<String> = project
            .model
            .constructs
            .iter()
            .map(|construct| construct.name.clone())
            .collect();
        if let Some((from, to, path_count)) = path_info {
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(crate::i18n::tr("Structural path")).size(15.0).strong().color(p.on_surface));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{from}  →  {to}"))
                        .size(17.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(crate::i18n::tr("Path coefficients are estimated by the PLS algorithm. Select a construct on the canvas to edit its indicators or measurement mode."))
                        .size(12.5)
                        .color(p.on_surface_variant),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if outlined_button_icon(ui, p, Icon::Refresh, crate::i18n::tr("Swap direction")).clicked() {
                        action = Some(InspectorAction::SwapPath(selected_path.unwrap_or(0)));
                    }
                    if danger_button(ui, p, Some(Icon::Trash), crate::i18n::tr("Delete path")).clicked() {
                        action = Some(InspectorAction::DeletePath(selected_path.unwrap_or(0)));
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{path_count} paths in the model"))
                        .size(12.0)
                        .color(p.on_surface_variant),
                );
            });
        } else if let Some((name, indicators, mode, indicator_count)) = construct_info {
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(crate::i18n::tr("Construct")).size(15.0).strong().color(p.on_surface));
                ui.add_space(4.0);
                field_label(ui, p, crate::i18n::tr("Name"));
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.rename_buffer)
                        .desired_width(ui.available_width())
                        .hint_text(crate::i18n::tr("Construct name")),
                );
                if self.rename_focus {
                    response.request_focus();
                    self.rename_focus = false;
                }
                let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                if self.rename_buffer.trim() != name && (response.lost_focus() || enter) {
                    action = Some(InspectorAction::Rename(self.rename_buffer.trim().to_string()));
                }
                ui.add_space(6.0);
                field_label(ui, p, crate::i18n::tr("Measurement mode"));
                ui.horizontal(|ui| {
                    if widgets::chip(ui, p, crate::i18n::tr("Reflective (Mode A)"), mode == Mode::A).clicked() {
                        action = Some(InspectorAction::SetMode(Mode::A));
                    }
                    if widgets::chip(ui, p, crate::i18n::tr("Formative (Mode B)"), mode == Mode::B).clicked() {
                        action = Some(InspectorAction::SetMode(Mode::B));
                    }
                });
                ui.label(
                    RichText::new(match mode {
                        Mode::A => crate::i18n::tr("Indicators reflect the construct; weights come from their covariances with the inner proxy."),
                        Mode::B => crate::i18n::tr("Indicators form the construct; weights come from a multiple regression on the inner proxy."),
                    })
                    .size(11.5)
                    .color(p.on_surface_variant),
                );
                ui.add_space(8.0);
                field_label(ui, p, &format!("{} ({indicator_count})", crate::i18n::tr("Indicators")));
                if indicators.is_empty() {
                    ui.label(
                        RichText::new(crate::i18n::tr("No indicators yet. Add at least one column below."))
                            .size(12.5)
                            .color(p.on_surface_variant),
                    );
                }
                for indicator in &indicators {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(indicator).size(13.0).color(p.on_surface));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if indicator_count > 1 && icon_button(ui, p, Icon::Close, crate::i18n::tr("Remove indicator")).clicked() {
                                action = Some(InspectorAction::RemoveIndicator(indicator.clone()));
                            }
                        });
                    });
                }
                ui.add_space(4.0);
                egui::ComboBox::from_id_salt("add_indicator_combo")
                    .selected_text(crate::i18n::tr("Add indicator..."))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        if available_columns.is_empty() {
                            ui.label(
                                RichText::new(crate::i18n::tr("All columns are already used."))
                                    .size(12.0)
                                    .color(p.on_surface_variant),
                            );
                        }
                        for column in &available_columns {
                            if ui.selectable_label(false, column).clicked() {
                                action = Some(InspectorAction::AddIndicator(column.clone()));
                            }
                        }
                    });
                if let Some(result) = &self.pls_result {
                    if let Some(index) = result.construct_names.iter().position(|n| n == &name) {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(4.0);
                        field_label(ui, p, crate::i18n::tr("Estimated quality"));
                        let metric = &result.metrics[index];
                        egui::Grid::new("inspector_quality").spacing([14.0, 4.0]).show(ui, |ui| {
                            for (label, value) in [
                                (crate::i18n::tr("Cronbach alpha"), metric.alpha),
                                ("rho_A", metric.rho_a),
                                ("rho_C", metric.rho_c),
                                ("AVE", metric.ave),
                                ("R²", result.r2[index]),
                            ] {
                                ui.label(RichText::new(label).size(12.0).color(p.on_surface_variant));
                                ui.label(RichText::new(format!("{value:.3}")).monospace().size(12.5).color(p.on_surface));
                                ui.end_row();
                            }
                        });
                    }
                }
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);
                if danger_button(ui, p, Some(Icon::Trash), crate::i18n::tr("Delete construct")).clicked() {
                    action = Some(InspectorAction::DeleteConstruct);
                }
            });
        } else {
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(crate::i18n::tr("Model builder"))
                        .size(15.0)
                        .strong()
                        .color(p.on_surface),
                );
                ui.label(
                    RichText::new(crate::i18n::tr(
                        "Select a construct or a path on the canvas to edit it.",
                    ))
                    .size(12.0)
                    .color(p.on_surface_variant),
                );
                ui.add_space(6.0);
                field_label(ui, p, crate::i18n::tr("New construct"));
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.new_construct_name)
                        .desired_width(ui.available_width())
                        .hint_text("e.g. SATISFACTION"),
                );
                if focus_new {
                    response.request_focus();
                }
                let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                ui.add_space(4.0);
                let add_clicked =
                    tonal_button_icon(ui, p, Icon::Plus, crate::i18n::tr("Add construct"))
                        .clicked();
                if add_clicked || (enter && response.has_focus()) {
                    action = Some(InspectorAction::AddConstruct);
                }
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                field_label(ui, p, crate::i18n::tr("Model at a glance"));
                ui.label(
                    RichText::new(format!(
                        "{} constructs · {} indicators · {} paths",
                        construct_names.len(),
                        all_indicators.len(),
                        project.model.paths.len()
                    ))
                    .size(12.5)
                    .color(p.on_surface_variant),
                );
            });
        }
        if let Some(action) = action {
            self.apply_inspector_action(action);
        }
    }

    fn align_selected(&mut self, names: &[String], edge: &str) {
        let Some(project) = self.project.as_ref() else {
            return;
        };
        let positions: Vec<(String, [f32; 2])> = names
            .iter()
            .filter_map(|name| {
                project
                    .layout
                    .get(name)
                    .map(|position| (name.clone(), *position))
            })
            .collect();
        if positions.len() < 2 {
            return;
        }
        let target = match edge {
            "left" => positions
                .iter()
                .map(|(_, position)| position[0])
                .fold(f32::INFINITY, f32::min),
            "right" => positions
                .iter()
                .map(|(_, position)| position[0])
                .fold(f32::NEG_INFINITY, f32::max),
            "top" => positions
                .iter()
                .map(|(_, position)| position[1])
                .fold(f32::INFINITY, f32::min),
            _ => positions
                .iter()
                .map(|(_, position)| position[1])
                .fold(f32::NEG_INFINITY, f32::max),
        };
        self.push_undo();
        if let Some(project) = self.project.as_mut() {
            for (name, mut position) in positions {
                match edge {
                    "left" | "right" => position[0] = target,
                    _ => position[1] = target,
                }
                project.layout.insert(name, position);
            }
        }
        self.mark_dirty();
        self.status = Some((Tone::Info, format!("Aligned selected constructs ({edge}).")));
    }

    fn apply_inspector_action(&mut self, action: InspectorAction) {
        match action {
            InspectorAction::FocusConstruct(name) => {
                self.selected_set = vec![name.clone()];
                self.selected_construct = Some(name.clone());
                self.rename_buffer = name;
                self.selected_path = None;
                self.rename_focus = false;
            }
            InspectorAction::ToggleSelection(name) => {
                self.selected_set.retain(|item| item != &name);
                if self.selected_construct.as_deref() == Some(name.as_str()) {
                    self.selected_construct = self.selected_set.last().cloned();
                }
                if self.selected_set.len() <= 1 {
                    self.selected_construct = self.selected_set.first().cloned();
                }
                self.rename_buffer = self.selected_construct.clone().unwrap_or_default();
                self.selected_path = None;
                self.rename_focus = false;
            }
            InspectorAction::Rename(new_name) => {
                let new_name = new_name.trim().to_string();
                let old_name = self.selected_construct.clone().unwrap_or_default();
                if new_name.is_empty() {
                    self.status = Some((
                        Tone::Error,
                        crate::i18n::tr("Construct name cannot be empty.").into(),
                    ));
                    self.rename_buffer = old_name;
                    return;
                }
                if new_name == old_name {
                    return;
                }
                if self.project.as_ref().is_some_and(|project| {
                    project.model.constructs.iter().any(|c| c.name == new_name)
                }) {
                    self.status = Some((
                        Tone::Error,
                        format!("A construct named {new_name} already exists."),
                    ));
                    self.rename_buffer = old_name;
                    return;
                }
                self.push_undo();
                let Some(project) = self.project.as_mut() else {
                    return;
                };
                if let Some(construct) = project
                    .model
                    .constructs
                    .iter_mut()
                    .find(|c| c.name == old_name)
                {
                    construct.name = new_name.clone();
                }
                for path in project.model.paths.iter_mut() {
                    if path.from == old_name {
                        path.from = new_name.clone();
                    }
                    if path.to == old_name {
                        path.to = new_name.clone();
                    }
                }
                if let Some(position) = project.layout.remove(&old_name) {
                    project.layout.insert(new_name.clone(), position);
                }
                self.selected_construct = Some(new_name.clone());
                self.selected_set = vec![new_name.clone()];
                self.rename_buffer = new_name.clone();
                self.rename_focus = false;
                self.mark_dirty();
                self.status = Some((Tone::Success, format!("Renamed {old_name} to {new_name}.")));
            }
            InspectorAction::SetMode(mode) => {
                let target = self.selected_construct.clone();
                let Some(name) = target else {
                    return;
                };
                let current = self.project.as_ref().and_then(|project| {
                    project
                        .model
                        .constructs
                        .iter()
                        .find(|construct| construct.name == name)
                        .map(|construct| construct.mode)
                });
                if current == Some(mode) {
                    return;
                }
                self.push_undo();
                if let Some(project) = self.project.as_mut() {
                    if let Some(construct) =
                        project.model.constructs.iter_mut().find(|c| c.name == name)
                    {
                        construct.mode = mode;
                    }
                }
                self.mark_dirty();
            }
            InspectorAction::RemoveIndicator(indicator) => {
                let target = self.selected_construct.clone();
                let Some(name) = target else {
                    return;
                };
                let Some(project) = self.project.as_ref() else {
                    return;
                };
                let Some(construct) = project.model.constructs.iter().find(|c| c.name == name)
                else {
                    return;
                };
                if construct.indicators.len() <= 1 {
                    self.status = Some((
                        Tone::Error,
                        crate::i18n::tr("A construct needs at least one indicator.").into(),
                    ));
                    return;
                }
                self.push_undo();
                if let Some(project) = self.project.as_mut() {
                    if let Some(construct) =
                        project.model.constructs.iter_mut().find(|c| c.name == name)
                    {
                        construct.indicators.retain(|item| item != &indicator);
                    }
                }
                self.mark_dirty();
            }
            InspectorAction::AddIndicator(column) => {
                let target = self.selected_construct.clone();
                let Some(name) = target else {
                    return;
                };
                let already_used = self.project.as_ref().is_some_and(|project| {
                    project
                        .model
                        .constructs
                        .iter()
                        .any(|construct| construct.indicators.contains(&column))
                });
                if already_used {
                    self.status = Some((
                        Tone::Error,
                        format!("{column} is already used by a construct."),
                    ));
                    return;
                }
                self.push_undo();
                if let Some(project) = self.project.as_mut() {
                    if let Some(construct) =
                        project.model.constructs.iter_mut().find(|c| c.name == name)
                    {
                        construct.indicators.push(column);
                    }
                }
                self.mark_dirty();
            }
            InspectorAction::DeleteConstruct => {
                let target = self.selected_construct.clone();
                let Some(name) = target else {
                    return;
                };
                self.push_undo();
                if let Some(project) = self.project.as_mut() {
                    project.model.constructs.retain(|c| c.name != name);
                    project
                        .model
                        .paths
                        .retain(|path| path.from != name && path.to != name);
                    project.layout.remove(&name);
                }
                self.selected_construct = None;
                self.selected_set.clear();
                self.selected_path = None;
                self.rename_buffer.clear();
                self.rename_focus = false;
                self.mark_dirty();
                self.status = Some((
                    Tone::Success,
                    format!("Deleted construct {name} and its paths."),
                ));
            }
            InspectorAction::DeletePath(index) => {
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
            InspectorAction::SwapPath(index) => {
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
                }
            }
            InspectorAction::AddConstruct => {
                let name = self.new_construct_name.trim().to_string();
                if name.is_empty() {
                    self.status = Some((
                        Tone::Error,
                        crate::i18n::tr("Type a name for the new construct first.").into(),
                    ));
                    return;
                }
                if self
                    .project
                    .as_ref()
                    .is_some_and(|project| project.model.constructs.iter().any(|c| c.name == name))
                {
                    self.status = Some((
                        Tone::Error,
                        format!("A construct named {name} already exists."),
                    ));
                    return;
                }
                self.push_undo();
                let Some(project) = self.project.as_mut() else {
                    return;
                };
                project.model.constructs.push(ConstructSpec {
                    name: name.clone(),
                    indicators: Vec::new(),
                    mode: Mode::A,
                });
                self.new_construct_name.clear();
                self.selected_construct = Some(name.clone());
                self.selected_set = vec![name.clone()];
                self.selected_path = None;
                self.rename_buffer = name.clone();
                self.rename_focus = false;
                self.mark_dirty();
                self.status = Some((
                    Tone::Info,
                    format!("Added construct {name}. Add its indicators in the inspector."),
                ));
            }
        }
    }

    // ---------------------------------------------------------------------
    // Results browser
    // ---------------------------------------------------------------------

    pub(crate) fn results_view(&mut self, ui: &mut Ui, p: &Palette) {
        if !self.is_ready() {
            empty_state(
                ui,
                p,
                Icon::Results,
                crate::i18n::tr("No project loaded"),
                crate::i18n::tr(
                    "Open a project to view its saved results, or run an analysis to create them.",
                ),
            );
            return;
        }
        if self.results.is_empty() {
            let mut launcher_clicked = false;
            empty_state(
                ui,
                p,
                Icon::Results,
                crate::i18n::tr("No results yet"),
                crate::i18n::tr(
                    "Run PLS from the top bar to estimate the model, or open the analysis launcher for the full SmartPLS family.",
                ),
            );
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                launcher_clicked = tonal_button_icon(
                    ui,
                    p,
                    Icon::Chart,
                    crate::i18n::tr("Open analysis launcher"),
                )
                .clicked();
            });
            if launcher_clicked {
                self.view = View::Analysis;
            }
            return;
        }
        let files: Vec<String> = self.results.keys().cloned().collect();
        if !files.contains(&self.results_file) {
            self.results_file = files.first().cloned().unwrap_or_default();
        }
        let result_label = |file: &str| -> String {
            if file == "results.json" {
                crate::i18n::tr("PLS-SEM results").to_string()
            } else {
                humanize(file)
            }
        };
        let mut select: Option<String> = None;
        let mut export_clicked = false;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            ui.horizontal(|ui| {
                let current_label = result_label(&self.results_file);
                let picker_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    &current_label,
                    Some(Icon::Results),
                    false,
                    format!(
                        "{} ({})",
                        crate::i18n::tr("Choose saved result"),
                        files.len()
                    ),
                );
                let _ = egui::Popup::from_toggle_button_response(&picker_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(252.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(236.0);
                        ui.label(
                            RichText::new(format!(
                                "{} · {}",
                                crate::i18n::tr("Saved results"),
                                files.len()
                            ))
                            .size(12.5)
                            .strong()
                            .color(p.on_surface),
                        );
                        ui.separator();
                        ScrollArea::vertical()
                            .id_salt("results_picker")
                            .max_height(300.0)
                            .show(ui, |ui| {
                                for file in &files {
                                    let selected = *file == self.results_file;
                                    if ui
                                        .selectable_label(selected, result_label(file))
                                        .on_hover_text(format!("Open {file}"))
                                        .clicked()
                                    {
                                        select = Some(file.clone());
                                        ui.close();
                                    }
                                }
                            });
                    });
                widgets::hint_icon(
                    ui,
                    p,
                    "Click a table header to sort · double-click a cell to copy · right-click a cell for copy options",
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tonal_button_icon(ui, p, Icon::Report, crate::i18n::tr("Export report"))
                        .clicked()
                    {
                        export_clicked = true;
                    }
                });
            });
        });
        if let Some(file) = select {
            self.results_file = file;
        }
        if export_clicked {
            self.view = View::Report;
        }
        ui.add_space(10.0);
        let Some(value) = self.results.get(&self.results_file).cloned() else {
            return;
        };
        let title = humanize(&self.results_file);
        let sections: Vec<ReportSection> = if self.results_file == "results.json" {
            if let Some(result) = &self.pls_result {
                report::sections_from_pls(&title, result)
            } else {
                report::sections_from_json(&title, &value)
            }
        } else {
            report::sections_from_json(&title, &value)
        };
        let mut copied: Option<String> = None;
        ScrollArea::vertical()
            .id_salt("results_scroll")
            .show(ui, |ui| {
                if sections.is_empty() {
                    widgets::card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let pretty = serde_json::to_string_pretty(&value).unwrap_or_default();
                        ui.label(
                            RichText::new(pretty)
                                .monospace()
                                .size(12.0)
                                .color(p.on_surface),
                        );
                    });
                }
                for (index, section) in sections.iter().enumerate() {
                    widgets::card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(&section.title)
                                .size(15.5)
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
                            &format!("result_table_{index}"),
                            &section.headers,
                            &section.rows,
                            250,
                        ) {
                            copied = Some(text);
                        }
                    });
                    ui.add_space(12.0);
                }
            });
        if copied.is_some() {
            self.status = Some((Tone::Success, "Copied to clipboard.".into()));
        }
    }

    // ---------------------------------------------------------------------
    // Analysis launcher
    // ---------------------------------------------------------------------

    pub(crate) fn analysis_view(&mut self, ui: &mut Ui, p: &Palette) {
        if !self.is_ready() {
            empty_state(
                ui,
                p,
                Icon::Chart,
                crate::i18n::tr("No project loaded"),
                crate::i18n::tr("Open a project to run PLS-SEM analyses."),
            );
            return;
        }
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
        let mut run_clicked = false;
        let mut kind_changed: Option<AnalysisKind> = None;
        let groups = [
            "Core PLS & validity",
            "Regression, PROCESS & NCA",
            "Heterogeneity",
            "Estimators & CB-SEM",
            "Utilities & comparison",
        ];
        let mut category_changed: Option<usize> = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            ui.horizontal(|ui| {
                widgets::search_field(
                    ui,
                    p,
                    "analysis_filter",
                    &mut self.analysis_filter,
                    crate::i18n::tr("Search analyses…"),
                    232.0,
                );
                let category_label = if self.analysis_category == 0 {
                    crate::i18n::tr("All categories").to_string()
                } else {
                    crate::i18n::tr(groups[(self.analysis_category - 1).min(groups.len() - 1)])
                        .to_string()
                };
                let category_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    &category_label,
                    Some(Icon::Group),
                    self.analysis_category != 0,
                    crate::i18n::tr("Filter analyses by category"),
                );
                let _ = egui::Popup::from_toggle_button_response(&category_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(238.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(222.0);
                        if ui
                            .selectable_label(self.analysis_category == 0, crate::i18n::tr("All categories"))
                            .clicked()
                        {
                            category_changed = Some(0);
                            ui.close();
                        }
                        ui.separator();
                        for (index, group) in groups.iter().enumerate() {
                            if ui
                                .selectable_label(
                                    self.analysis_category == index + 1,
                                    crate::i18n::tr(group),
                                )
                                .clicked()
                            {
                                category_changed = Some(index + 1);
                                ui.close();
                            }
                        }
                    });
                widgets::hint_icon(
                    ui,
                    p,
                    crate::i18n::tr(
                        "Pick an analysis, fill in its parameters and run it. Results are saved beside the project and open in Results.",
                    ),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button_icon(ui, p, Icon::Play, crate::i18n::tr("Run analysis"))
                        .on_hover_text(format!(
                            "{} (Ctrl+Enter) · {} {}",
                            crate::i18n::tr("Run analysis"),
                            crate::i18n::tr("Writes"),
                            self.form.kind.output_file()
                        ))
                        .clicked()
                    {
                        run_clicked = true;
                    }
                });
            });
        });
        if let Some(category) = category_changed {
            self.analysis_category = category;
        }
        ui.add_space(10.0);
        let needle = self.analysis_filter.trim().to_lowercase();
        let category_filter = self
            .analysis_category
            .checked_sub(1)
            .map(|index| groups[index.min(groups.len() - 1)]);
        let matches_filter = |kind: &AnalysisKind| -> bool {
            if let Some(category) = category_filter {
                if kind.group() != category {
                    return false;
                }
            }
            if needle.is_empty() {
                return true;
            }
            kind.label().to_lowercase().contains(&needle)
                || kind.description().to_lowercase().contains(&needle)
                || kind.group().to_lowercase().contains(&needle)
        };
        let list_width = 266.0;
        let body_height = ui.available_height();
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(list_width, body_height),
                Layout::top_down(Align::Min),
                |ui| {
                    widgets::card(p).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(crate::i18n::tr("Analyses"))
                                .size(13.0)
                                .strong()
                                .color(p.on_surface),
                        );
                        ui.add_space(2.0);
                        let list_height = (body_height - 96.0).max(240.0);
                        ScrollArea::vertical()
                            .id_salt("analysis_picker_scroll")
                            .max_height(list_height)
                            .show(ui, |ui| {
                                let mut any = false;
                                for group in groups {
                                    let kinds: Vec<AnalysisKind> = AnalysisKind::ALL
                                        .iter()
                                        .copied()
                                        .filter(|kind| {
                                            kind.group() == group && matches_filter(kind)
                                        })
                                        .collect();
                                    if kinds.is_empty() {
                                        continue;
                                    }
                                    any = true;
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(crate::i18n::tr(group))
                                            .size(10.5)
                                            .strong()
                                            .color(p.on_surface_variant),
                                    );
                                    ui.add_space(2.0);
                                    for kind in kinds {
                                        let selected = self.form.kind == kind;
                                        let (rect, response) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 30.0),
                                            egui::Sense::click(),
                                        );
                                        if response.hovered() {
                                            ui.ctx()
                                                .set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        if selected {
                                            ui.painter().rect_filled(
                                                rect,
                                                egui::CornerRadius::same(8),
                                                p.primary_container,
                                            );
                                        } else if response.hovered() {
                                            ui.painter().rect_filled(
                                                rect,
                                                egui::CornerRadius::same(8),
                                                widgets::mix(p.surface, p.surface_container, 0.8),
                                            );
                                        }
                                        ui.painter().text(
                                            egui::Pos2::new(rect.left() + 9.0, rect.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            kind.label(),
                                            egui::FontId::proportional(13.0),
                                            if selected {
                                                p.on_primary_container
                                            } else {
                                                p.on_surface
                                            },
                                        );
                                        let response = response.on_hover_text(kind.description());
                                        response.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::Role::Button,
                                                true,
                                                kind.label(),
                                            )
                                        });
                                        if response.clicked() {
                                            crate::sounds::play_tap();
                                            kind_changed = Some(kind);
                                        }
                                    }
                                }
                                if !any {
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(crate::i18n::tr("No matching analyses."))
                                            .size(12.0)
                                            .color(p.on_surface_variant),
                                    );
                                }
                            });
                    });
                },
            );
            ui.add_space(14.0);
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), body_height),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_salt("analysis_form_scroll")
                        .max_height(body_height)
                        .show(ui, |ui| {
                            widgets::card(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(self.form.kind.label())
                                            .size(17.0)
                                            .strong()
                                            .color(p.on_surface),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {}",
                                                crate::i18n::tr("Writes"),
                                                self.form.kind.output_file()
                                            ))
                                            .size(11.5)
                                            .color(p.on_surface_variant),
                                        );
                                    });
                                });
                                ui.label(
                                    RichText::new(self.form.kind.description())
                                        .size(13.0)
                                        .color(p.on_surface_variant),
                                );
                                ui.add_space(10.0);
                                self.form_fields(ui, p, &constructs, &columns);
                                if let Some(error) = self.form_error.clone() {
                                    ui.add_space(10.0);
                                    banner(ui, p, Tone::Error, &error);
                                }
                            });
                        });
                },
            );
        });
        if let Some(kind) = kind_changed {
            self.form.kind = kind;
            self.form_error = None;
        }
        if run_clicked {
            let form = self.form.clone();
            if let Some(file) = self.run_form(&form) {
                self.results_file = file;
                self.view = View::Results;
            }
        }
    }

    fn form_fields(&mut self, ui: &mut Ui, p: &Palette, constructs: &[String], columns: &[String]) {
        let form = &mut self.form;
        match form.kind {
            AnalysisKind::Pls => {
                ui.label(
                    RichText::new(crate::i18n::tr(
                        "Uses the project weighting scheme and convergence settings.",
                    ))
                    .size(13.0)
                    .color(p.on_surface_variant),
                );
            }
            AnalysisKind::Bootstrap => {
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Blindfold => {
                ui.horizontal_wrapped(|ui| {
                    number_field(ui, p, "Omission distance", &mut form.distance, 2, 100);
                });
            }
            AnalysisKind::Predict | AnalysisKind::Cvpat => {
                ui.horizontal_wrapped(|ui| {
                    number_field(ui, p, "Folds", &mut form.folds, 2, 50);
                    number_field(ui, p, "Repetitions", &mut form.repetitions, 1, 100);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Ipma => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "ipma_target",
                            crate::i18n::tr("Target construct"),
                            &mut form.target,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        field_label(ui, p, crate::i18n::tr("Performance scale"));
                        ui.checkbox(
                            &mut form.use_scale,
                            RichText::new(crate::i18n::tr("Use theoretical min and max"))
                                .size(13.0)
                                .color(p.on_surface),
                        );
                    });
                    if form.use_scale {
                        field_group(ui, |ui| {
                            field_label(ui, p, crate::i18n::tr("Scale minimum"));
                            ui.add(
                                egui::TextEdit::singleline(&mut form.scale_min)
                                    .desired_width(110.0),
                            );
                        });
                        field_group(ui, |ui| {
                            field_label(ui, p, crate::i18n::tr("Scale maximum"));
                            ui.add(
                                egui::TextEdit::singleline(&mut form.scale_max)
                                    .desired_width(110.0),
                            );
                        });
                    }
                });
            }
            AnalysisKind::Mga => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "mga_group",
                            crate::i18n::tr("Group column"),
                            &mut form.group_column,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    text_field(ui, p, "Group A value", &mut form.group_a);
                    text_field(ui, p, "Group B value", &mut form.group_b);
                    number_field(ui, p, "Permutations", &mut form.permutations, 0, 20000);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.run_bootstrap,
                    RichText::new(crate::i18n::tr("Also run bootstrap MGA"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                if form.run_bootstrap {
                    ui.horizontal_wrapped(|ui| {
                        number_field(
                            ui,
                            p,
                            "Bootstrap samples",
                            &mut form.bootstrap_samples,
                            10,
                            50000,
                        );
                    });
                }
            }
            AnalysisKind::Plsc => {
                ui.checkbox(
                    &mut form.run_bootstrap,
                    RichText::new(crate::i18n::tr("Also run PLSc bootstrap"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                if form.run_bootstrap {
                    ui.horizontal_wrapped(|ui| {
                        number_field(
                            ui,
                            p,
                            "Bootstrap samples",
                            &mut form.bootstrap_samples,
                            10,
                            50000,
                        );
                        number_field_u64(ui, p, "Seed", &mut form.seed);
                    });
                }
            }
            AnalysisKind::Micom => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "micom_group",
                            crate::i18n::tr("Group column"),
                            &mut form.group_column,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    number_field(ui, p, "Permutations", &mut form.permutations, 10, 20000);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Moderation => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "mod_from",
                            crate::i18n::tr("Predictor"),
                            &mut form.from,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "mod_moderator",
                            crate::i18n::tr("Moderator"),
                            &mut form.moderator,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "mod_to",
                            crate::i18n::tr("Outcome"),
                            &mut form.to,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                });
            }
            AnalysisKind::Mediation => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "med_from",
                            crate::i18n::tr("From construct"),
                            &mut form.from,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "med_to",
                            crate::i18n::tr("To construct"),
                            &mut form.to,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                });
                ui.add_space(4.0);
                toggle_list(
                    ui,
                    p,
                    "Mediator constructs",
                    constructs,
                    &mut form.mediators,
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Cta => {
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    float_field(ui, p, "Significance level", &mut form.alpha, 0.001, 0.2);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Fimix => {
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        if form.select_segments {
                            "Max segments"
                        } else {
                            "Segments"
                        },
                        &mut form.segments,
                        1,
                        10,
                    );
                    number_field(ui, p, "Repetitions", &mut form.repetitions, 1, 100);
                    number_field(ui, p, "Max iterations", &mut form.max_iterations, 10, 20000);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.select_segments,
                    RichText::new(crate::i18n::tr(
                        "Estimate 1..segments and select by BIC/AIC",
                    ))
                    .size(13.0)
                    .color(p.on_surface),
                );
            }
            AnalysisKind::Pos => {
                ui.horizontal_wrapped(|ui| {
                    number_field(ui, p, "Groups", &mut form.groups, 2, 10);
                    number_field(ui, p, "Repetitions", &mut form.repetitions, 1, 50);
                    number_field(ui, p, "Max iterations", &mut form.max_iterations, 1, 500);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.weighted,
                    RichText::new(crate::i18n::tr("Weight R² by group size"))
                        .size(13.0)
                        .color(p.on_surface),
                );
            }
            AnalysisKind::Weighted => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "wpls_column",
                            crate::i18n::tr("Weight column"),
                            &mut form.weight_column,
                            columns,
                            |s| s.clone(),
                        );
                    });
                });
            }
            AnalysisKind::Ordpls | AnalysisKind::Gsca => {
                ui.checkbox(
                    &mut form.run_bootstrap,
                    RichText::new(crate::i18n::tr("Also run bootstrap"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                if form.run_bootstrap {
                    ui.horizontal_wrapped(|ui| {
                        number_field(
                            ui,
                            p,
                            "Bootstrap samples",
                            &mut form.bootstrap_samples,
                            10,
                            50000,
                        );
                        number_field_u64(ui, p, "Seed", &mut form.seed);
                    });
                }
            }
            AnalysisKind::Cbsem | AnalysisKind::Cfa => {
                ui.checkbox(
                    &mut form.raw,
                    RichText::new(crate::i18n::tr(
                        "Use raw covariance matrix (unstandardised)",
                    ))
                    .size(13.0)
                    .color(p.on_surface),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        field_label(
                            ui,
                            p,
                            crate::i18n::tr("Cross-loadings (indicator=construct)"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut form.cbsem_cross_loadings)
                                .desired_width(290.0)
                                .hint_text("e.g. y3=F1, y2=F2"),
                        );
                    });
                    field_group(ui, |ui| {
                        field_label(ui, p, crate::i18n::tr("Correlated residuals (a=b)"));
                        ui.add(
                            egui::TextEdit::singleline(&mut form.cbsem_correlated_residuals)
                                .desired_width(260.0)
                                .hint_text("e.g. x1=y1"),
                        );
                    });
                });
                ui.label(
                    RichText::new(
                        crate::i18n::tr("Comma-separated pairs. Leave empty for a standard CFA/CB-SEM measurement model."),
                    )
                    .size(11.5)
                    .color(p.on_surface_variant),
                );
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.run_bootstrap,
                    RichText::new(crate::i18n::tr("Also run CB-SEM bootstrap"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                if form.run_bootstrap {
                    ui.horizontal_wrapped(|ui| {
                        number_field(
                            ui,
                            p,
                            "Bootstrap samples",
                            &mut form.bootstrap_samples,
                            2,
                            5000,
                        );
                        number_field_u64(ui, p, "Seed", &mut form.seed);
                    });
                }
            }
            AnalysisKind::CbsemMga => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "cbmga_group",
                            crate::i18n::tr("Group column"),
                            &mut form.group_column,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    text_field(ui, p, "Group A value", &mut form.group_a);
                    text_field(ui, p, "Group B value", &mut form.group_b);
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        2,
                        2000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::CbsemInvariance => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "cbinv_group",
                            crate::i18n::tr("Group column"),
                            &mut form.group_column,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    text_field(ui, p, "Group A value", &mut form.group_a);
                    text_field(ui, p, "Group B value", &mut form.group_b);
                });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.strict,
                    RichText::new(crate::i18n::tr(
                        "Include strict invariance (equal error variances)",
                    ))
                    .size(13.0)
                    .color(p.on_surface),
                );
            }
            AnalysisKind::CbsemCompare | AnalysisKind::CvpCompare => {
                field_label(ui, p, crate::i18n::tr("Second project"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.other_project)
                            .desired_width(460.0)
                            .hint_text(crate::i18n::tr("path to the other project.json")),
                    );
                    if outlined_button(ui, p, crate::i18n::tr("Choose file...")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(crate::i18n::tr("Sembery project"), &["json"])
                            .pick_file()
                        {
                            form.other_project = path.display().to_string();
                        }
                    }
                });
                if form.kind == AnalysisKind::CvpCompare {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        number_field(ui, p, "Folds", &mut form.folds, 2, 50);
                        number_field(ui, p, "Repetitions", &mut form.repetitions, 1, 100);
                        number_field_u64(ui, p, "Seed", &mut form.seed);
                    });
                }
            }
            AnalysisKind::Regression => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "reg_outcome",
                            crate::i18n::tr("Outcome"),
                            &mut form.outcome,
                            columns,
                            |s| s.clone(),
                        );
                    });
                });
                ui.add_space(4.0);
                toggle_list(ui, p, "Predictors", columns, &mut form.predictors);
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.run_bootstrap,
                    RichText::new(crate::i18n::tr("Also run regression bootstrap"))
                        .size(13.0)
                        .color(p.on_surface),
                );
                if form.run_bootstrap {
                    ui.horizontal_wrapped(|ui| {
                        number_field(
                            ui,
                            p,
                            "Bootstrap samples",
                            &mut form.bootstrap_samples,
                            10,
                            50000,
                        );
                        number_field_u64(ui, p, "Seed", &mut form.seed);
                    });
                }
            }
            AnalysisKind::Logistic => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "log_outcome",
                            crate::i18n::tr("Binary outcome"),
                            &mut form.outcome,
                            columns,
                            |s| s.clone(),
                        );
                    });
                });
                ui.add_space(4.0);
                toggle_list(ui, p, "Predictors", columns, &mut form.predictors);
            }
            AnalysisKind::Process => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "process_outcome",
                            crate::i18n::tr("Outcome"),
                            &mut form.outcome,
                            columns,
                            |s| s.clone(),
                        );
                    });
                });
                ui.add_space(4.0);
                toggle_list(ui, p, "Predictors", columns, &mut form.predictors);
                toggle_list(ui, p, "Mediators", columns, &mut form.mediators);
                toggle_list(ui, p, "Controls", columns, &mut form.controls);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut form.standardized,
                        RichText::new(crate::i18n::tr("Standardise variables"))
                            .size(13.0)
                            .color(p.on_surface),
                    );
                    ui.checkbox(
                        &mut form.no_controls,
                        RichText::new(crate::i18n::tr("Ignore control variables"))
                            .size(13.0)
                            .color(p.on_surface),
                    );
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Nca => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "nca_cause",
                            crate::i18n::tr("Cause column"),
                            &mut form.cause,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "nca_outcome",
                            crate::i18n::tr("Outcome column"),
                            &mut form.outcome,
                            columns,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "nca_ceiling",
                            crate::i18n::tr("Ceiling line"),
                            &mut form.ceiling,
                            &[NcaCeiling::CeFdh, NcaCeiling::CrFdh, NcaCeiling::CrLp],
                            |value| value.label().to_string(),
                        );
                    });
                    number_field(ui, p, "Permutations", &mut form.permutations, 0, 20000);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::CopulaRegression => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "cop_outcome",
                            crate::i18n::tr("Outcome"),
                            &mut form.outcome,
                            columns,
                            |s| s.clone(),
                        );
                    });
                });
                ui.add_space(4.0);
                toggle_list(ui, p, "Predictors", columns, &mut form.predictors);
                let predictor_options = form.predictors.clone();
                toggle_list(
                    ui,
                    p,
                    "Endogenous predictors (copula terms)",
                    &predictor_options,
                    &mut form.endogenous,
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::CopulaPls => {
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "cop_from",
                            crate::i18n::tr("Endogenous predictor"),
                            &mut form.from,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "cop_to",
                            crate::i18n::tr("Target construct"),
                            &mut form.to,
                            constructs,
                            |s| s.clone(),
                        );
                    });
                    number_field(
                        ui,
                        p,
                        "Bootstrap samples",
                        &mut form.bootstrap_samples,
                        10,
                        50000,
                    );
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                });
            }
            AnalysisKind::Pca => {
                ui.horizontal_wrapped(|ui| {
                    number_field(
                        ui,
                        p,
                        "Components (0 = all)",
                        &mut form.components,
                        0,
                        columns.len().max(1),
                    );
                });
            }
            AnalysisKind::HigherOrder => {
                ui.checkbox(
                    &mut form.higher_order_use_file,
                    RichText::new(crate::i18n::tr(
                        "Load second-stage ModelSpec from a JSON file",
                    ))
                    .size(13.0)
                    .color(p.on_surface),
                );
                ui.add_space(4.0);
                if form.higher_order_use_file {
                    field_label(ui, p, crate::i18n::tr("Second-stage ModelSpec JSON"));
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut form.higher_order_spec_file)
                                .desired_width(460.0)
                                .hint_text(crate::i18n::tr("path to second_stage_model.json")),
                        );
                        if outlined_button(ui, p, crate::i18n::tr("Choose file...")).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("ModelSpec JSON", &["json"])
                                .pick_file()
                            {
                                form.higher_order_spec_file = path.display().to_string();
                            }
                        }
                    });
                    ui.label(
                        RichText::new(crate::i18n::tr("The file lists constructs and paths; first-stage construct names are used as indicators."))
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                } else {
                    ui.horizontal_wrapped(|ui| {
                        field_group(ui, |ui| {
                            field_label(ui, p, crate::i18n::tr("Higher-order construct name"));
                            ui.add(
                                egui::TextEdit::singleline(&mut form.higher_order_name)
                                    .desired_width(200.0)
                                    .hint_text("e.g. HIGHER_ORDER"),
                            );
                        });
                        field_group(ui, |ui| {
                            widgets::labeled_combo(
                                ui,
                                p,
                                "ho_outcome",
                                crate::i18n::tr("Outcome construct"),
                                &mut form.higher_order_outcome,
                                constructs,
                                |s| s.clone(),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    toggle_list(
                        ui,
                        p,
                        "Indicators of the higher-order construct (first-stage constructs)",
                        constructs,
                        &mut form.higher_order_indicators,
                    );
                    ui.label(
                        RichText::new(crate::i18n::tr("Second stage: one higher-order construct (reflective) predicting a single-indicator outcome construct."))
                            .size(12.0)
                            .color(p.on_surface_variant),
                    );
                }
            }
            AnalysisKind::Power => {
                ui.horizontal_wrapped(|ui| {
                    float_field(
                        ui,
                        p,
                        "Expected path coefficient",
                        &mut form.path,
                        0.01,
                        0.99,
                    );
                    float_field(ui, p, "Alpha", &mut form.alpha, 0.001, 0.2);
                    float_field(ui, p, "Power", &mut form.power, 0.5, 0.999);
                });
                ui.add_space(4.0);
                ui.checkbox(
                    &mut form.two_tailed,
                    RichText::new(crate::i18n::tr("Two-tailed test"))
                        .size(13.0)
                        .color(p.on_surface),
                );
            }
        }
    }
}

fn field_group(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.set_width(230.0);
        add(ui);
    });
}

fn number_field(
    ui: &mut Ui,
    p: &Palette,
    label: &'static str,
    value: &mut usize,
    min: usize,
    max: usize,
) {
    ui.vertical(|ui| {
        ui.set_width(140.0);
        field_label(ui, p, crate::i18n::tr(label));
        ui.add(egui::DragValue::new(value).range(min..=max).speed(1.0));
    });
}

fn number_field_u64(ui: &mut Ui, p: &Palette, label: &'static str, value: &mut u64) {
    ui.vertical(|ui| {
        ui.set_width(140.0);
        field_label(ui, p, crate::i18n::tr(label));
        ui.add(egui::DragValue::new(value).speed(1.0));
    });
}

fn float_field(ui: &mut Ui, p: &Palette, label: &'static str, value: &mut f64, min: f64, max: f64) {
    ui.vertical(|ui| {
        ui.set_width(160.0);
        field_label(ui, p, crate::i18n::tr(label));
        ui.add(egui::DragValue::new(value).range(min..=max).speed(0.005));
    });
}

fn text_field(ui: &mut Ui, p: &Palette, label: &'static str, value: &mut String) {
    ui.vertical(|ui| {
        ui.set_width(120.0);
        field_label(ui, p, crate::i18n::tr(label));
        ui.add(egui::TextEdit::singleline(value).desired_width(100.0));
    });
}

fn toggle_list(
    ui: &mut Ui,
    p: &Palette,
    label: &'static str,
    options: &[String],
    selected: &mut Vec<String>,
) {
    ui.vertical(|ui| {
        field_label(ui, p, crate::i18n::tr(label));
        ui.horizontal_wrapped(|ui| {
            for option in options {
                let active = selected.contains(option);
                if widgets::chip(ui, p, option, active).clicked() {
                    if active {
                        selected.retain(|item| item != option);
                    } else {
                        selected.push(option.clone());
                    }
                }
            }
        });
    });
}

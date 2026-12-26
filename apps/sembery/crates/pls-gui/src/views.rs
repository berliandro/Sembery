//! Model editor view, results browser and analysis launcher.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, ScrollArea,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
use pls_core::Dataset;
use pls_core::advanced::NcaCeiling;
use pls_core::algorithm::PlsResult;
use pls_core::model::{ConstructSpec, Mode, PathSpec};
use pls_core::pos::{PosCriterion, PosInitialSeparation};
use pls_core::resample::PredictionType;
use pls_io::report::{self, ReportSection, ReportTreeNode, ReportTreeTarget};
use pls_io::{CanvasComment, Project};
use serde_json::Value;

use crate::SemberyApp;
use crate::View;
use crate::analysis::{AnalysisKind, humanize};
use crate::canvas;
use crate::theme::Palette;
use crate::validation::{Severity, validate_model};
use crate::widgets::{
    self, Icon, Tone, banner, danger_button, empty_state, field_label, icon_button,
    icon_button_enabled, outlined_button, outlined_button_icon, primary_button_icon,
    tonal_button_icon,
};

enum InspectorAction {
    Rename(String),
    EditSettings(String),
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

fn results_sections_for(
    file: &str,
    title: &str,
    value: &serde_json::Value,
    pls_result: Option<&pls_core::algorithm::PlsResult>,
) -> Vec<ReportSection> {
    if file == "results.json" {
        if let Some(result) = pls_result {
            report::sections_from_pls(title, result)
        } else {
            report::sections_from_json(title, value)
        }
    } else if file == "bootstrap.json" {
        report::sections_from_bootstrap(title, value)
    } else if file == "predict.json" {
        report::sections_from_predict(title, value)
    } else if file == "cvpat.json" {
        report::sections_from_cvpat(title, value)
    } else if file == "ipma.json" {
        report::sections_from_ipma(title, value)
    } else {
        report::sections_from_json(title, value)
    }
}

#[derive(Debug)]
struct ConstructDraft {
    name: String,
    indicators: Vec<String>,
    position: [f32; 2],
}

fn validate_construct_from_selection(
    project: &Project,
    dataset: &Dataset,
    name: &str,
    selected: &std::collections::BTreeSet<String>,
) -> Result<ConstructDraft, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(crate::i18n::tr("Type a name for the new construct first.").into());
    }
    if project
        .model
        .constructs
        .iter()
        .any(|construct| construct.name == name)
    {
        return Err(format!("A construct named {name} already exists."));
    }
    let indicators: Vec<String> = dataset
        .columns
        .iter()
        .filter(|column| selected.contains(*column))
        .cloned()
        .collect();
    if indicators.is_empty() {
        return Err(crate::i18n::tr("Select at least one indicator first.").into());
    }
    if let Some((indicator, owner)) = indicators.iter().find_map(|indicator| {
        project
            .model
            .constructs
            .iter()
            .find(|construct| construct.indicators.contains(indicator))
            .map(|construct| (indicator.clone(), construct.name.clone()))
    }) {
        return Err(format!("{indicator} is already used by construct {owner}."));
    }
    let index = project.model.constructs.len();
    let column = (index % 3) as f32;
    let row = (index / 3) as f32;
    Ok(ConstructDraft {
        name: name.to_string(),
        indicators,
        position: [160.0 + column * 240.0, 130.0 + row * 170.0],
    })
}

fn validate_dragged_construct(
    project: &Project,
    dataset: &Dataset,
    indicator: &str,
    logical: [f32; 2],
) -> Result<ConstructDraft, String> {
    if dataset.column_index(indicator).is_none() {
        return Err(format!("Unknown indicator: {indicator}."));
    }
    if let Some(owner) = project
        .model
        .constructs
        .iter()
        .find(|construct| construct.indicators.iter().any(|item| item == indicator))
    {
        return Err(format!(
            "{indicator} is already used by construct {}.",
            owner.name
        ));
    }
    let base_name = indicator
        .trim_end_matches(|ch: char| ch.is_ascii_digit() || ch == '_')
        .to_ascii_uppercase();
    let suggested = if base_name.is_empty() {
        indicator.to_ascii_uppercase()
    } else {
        base_name
    };
    let name = crate::unique_construct_name(&project.model.constructs, &suggested);
    Ok(ConstructDraft {
        name,
        indicators: vec![indicator.to_string()],
        position: [logical[0].max(30.0), logical[1].max(30.0)],
    })
}

fn commit_construct_draft(project: &mut Project, draft: ConstructDraft) {
    project.layout.insert(draft.name.clone(), draft.position);
    project.model.constructs.push(ConstructSpec {
        name: draft.name,
        indicators: draft.indicators,
        mode: Mode::A,
    });
}

#[derive(Debug)]
struct AddIndicatorsDraft {
    target: String,
    indicators: Vec<String>,
}

fn validate_add_indicators(
    project: &Project,
    dataset: &Dataset,
    target: &str,
    selected: &std::collections::BTreeSet<String>,
) -> Result<AddIndicatorsDraft, String> {
    if !project
        .model
        .constructs
        .iter()
        .any(|construct| construct.name == target)
    {
        return Err(format!("Construct {target} not found."));
    }
    let indicators: Vec<String> = dataset
        .columns
        .iter()
        .filter(|column| selected.contains(*column))
        .cloned()
        .collect();
    if indicators.is_empty() {
        return Err(crate::i18n::tr("Select at least one indicator first.").into());
    }
    for indicator in &indicators {
        if let Some(owner) = project
            .model
            .constructs
            .iter()
            .find(|construct| construct.indicators.contains(indicator))
        {
            return Err(format!(
                "{indicator} is already used by construct {}.",
                owner.name
            ));
        }
    }
    Ok(AddIndicatorsDraft {
        target: target.to_string(),
        indicators,
    })
}

fn commit_add_indicators(project: &mut Project, draft: AddIndicatorsDraft) {
    if let Some(construct) = project
        .model
        .constructs
        .iter_mut()
        .find(|construct| construct.name == draft.target)
    {
        construct.indicators.extend(draft.indicators);
    }
}

/// New-construct name field for the Indicators panel. Returns `true` when
/// Enter is pressed while the field is focused or loses focus on Enter, so the
/// selected indicators can be turned into a construct without the mouse.
pub(crate) fn indicator_construct_name_field(ui: &mut Ui, name: &mut String) -> bool {
    let response = ui
        .add(
            egui::TextEdit::singleline(name)
                .id(egui::Id::unique("indicator_construct_name_field"))
                .desired_width(ui.available_width())
                .hint_text(crate::i18n::tr("New construct name")),
        )
        .on_hover_text(crate::i18n::tr(
            "Press Enter to create the construct from the selected indicators",
        ));
    let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
    enter && (response.has_focus() || response.lost_focus())
}

fn threshold_color(tone: Option<report::ThresholdTone>, p: &Palette) -> Color32 {
    match tone {
        Some(report::ThresholdTone::Good) => Color32::from_rgb(21, 128, 61),
        Some(report::ThresholdTone::Attention) => p.chart_amber,
        Some(report::ThresholdTone::Poor) => Color32::from_rgb(185, 28, 28),
        None => p.on_surface,
    }
}

fn render_report_tree_node(
    ui: &mut Ui,
    p: &Palette,
    node: &ReportTreeNode,
    selected: Option<&ReportTreeTarget>,
    choice: &mut Option<ReportTreeTarget>,
    depth: usize,
) {
    if let Some(target) = &node.target {
        let is_selected = selected == Some(target);
        let response = ui
            .add(
                egui::Button::new(RichText::new(&node.label).size(12.5).color(if is_selected {
                    p.primary
                } else {
                    p.on_surface
                }))
                .fill(if is_selected {
                    p.primary_container
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(8))
                .min_size(Vec2::new(ui.available_width(), 27.0)),
            )
            .on_hover_text(&node.label);
        if response.clicked() {
            *choice = Some(target.clone());
        }
    } else {
        ui.add_space(if depth == 0 { 4.0 } else { 2.0 });
        ui.label(
            RichText::new(&node.label)
                .size(11.5)
                .strong()
                .color(p.on_surface_variant),
        );
        ui.indent(
            egui::Id::unique(("report_tree_indent", depth, node.label.as_str())),
            |ui| {
                for child in &node.children {
                    render_report_tree_node(ui, p, child, selected, choice, depth + 1);
                }
            },
        );
    }
}

/// Deterministic graphical-output layout: constructs are placed in columns by
/// structural level; each indicator gets its own node around the construct.
fn graphical_layout(
    constructs: &[ConstructSpec],
    paths: &[PathSpec],
) -> (Vec<Pos2>, Vec<Vec<Pos2>>, Vec2) {
    let n = constructs.len();
    let mut levels = vec![0usize; n];
    for _ in 0..n {
        for path in paths {
            if let (Some(from), Some(to)) = (
                constructs.iter().position(|c| c.name == path.from),
                constructs.iter().position(|c| c.name == path.to),
            ) {
                if from != to && levels[to] <= levels[from] {
                    levels[to] = levels[from] + 1;
                }
            }
        }
    }
    let column_width = 340.0_f32;
    let row_height = 260.0_f32;
    let origin = Pos2::new(190.0, 160.0);
    let mut per_level: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    let mut centers = Vec::with_capacity(n);
    let mut indicator_positions = Vec::with_capacity(n);
    for (index, construct) in constructs.iter().enumerate() {
        let level = levels[index];
        let row = per_level.get(&level).copied().unwrap_or(0);
        per_level.insert(level, row + 1);
        let center = Pos2::new(
            origin.x + level as f32 * column_width,
            origin.y + row as f32 * row_height,
        );
        centers.push(center);
        let count = construct.indicators.len();
        let mut positions = Vec::with_capacity(count);
        for position in 0..count {
            let angle = if count == 0 {
                0.0
            } else {
                -std::f32::consts::FRAC_PI_2
                    + position as f32 * std::f32::consts::TAU / count as f32
            };
            positions.push(center + Vec2::new(angle.cos() * 106.0, angle.sin() * 84.0));
        }
        indicator_positions.push(positions);
    }
    let max_level = levels.iter().max().copied().unwrap_or(0);
    let max_rows = per_level.values().max().copied().unwrap_or(1);
    let size = Vec2::new(
        (origin.x * 2.0 + max_level as f32 * column_width).max(640.0),
        (origin.y * 2.0 + (max_rows.saturating_sub(1)) as f32 * row_height).max(440.0),
    );
    (centers, indicator_positions, size)
}

fn draw_arrow(
    painter: &egui::Painter,
    start: Pos2,
    end: Pos2,
    color: Color32,
    width: f32,
    head_len: f32,
) {
    let delta = end - start;
    if delta.length_sq() < 1.0 {
        return;
    }
    let direction = delta.normalized();
    let normal = Vec2::new(-direction.y, direction.x);
    let base = end - direction * head_len;
    painter.line_segment([start, base], Stroke::new(width, color));
    painter.add(Shape::convex_polygon(
        vec![
            end,
            base + normal * head_len * 0.45,
            base - normal * head_len * 0.45,
        ],
        color,
        Stroke::NONE,
    ));
}

fn draw_value_pill(
    painter: &egui::Painter,
    center: Pos2,
    text: &str,
    color: Color32,
    bg: Color32,
    border: Color32,
) {
    let galley = painter.layout_no_wrap(text.to_string(), FontId::monospace(11.0), color);
    let pill = Rect::from_center_size(center, Vec2::new(galley.size().x + 14.0, 20.0));
    painter.rect_filled(pill, CornerRadius::same(8), bg);
    painter.rect_stroke(
        pill,
        CornerRadius::same(8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    painter.galley(pill.center() - galley.size() * 0.5, galley, color);
}

fn render_graphical_output(ui: &mut Ui, p: &Palette, project: &Project, result: &PlsResult) {
    let constructs = &project.model.constructs;
    if constructs.is_empty() {
        ui.label(
            RichText::new(crate::i18n::tr(
                "The model has no constructs to draw. Build the model, then Calculate.",
            ))
            .size(12.5)
            .color(p.on_surface_variant),
        );
        return;
    }
    let (centers, indicator_positions, size) = graphical_layout(constructs, &project.model.paths);
    let radius = 38.0_f32;
    ScrollArea::both()
        .id_salt("results_graphical_scroll")
        .max_height(520.0)
        .show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(14), p.row_alt);
            let origin = rect.min.to_vec2();
            let centers: Vec<Pos2> = centers.iter().map(|point| *point + origin).collect();
            let indicator_positions: Vec<Vec<Pos2>> = indicator_positions
                .iter()
                .map(|positions| positions.iter().map(|point| *point + origin).collect())
                .collect();
            // Structural paths with coefficients.
            for (from, row) in result.path_matrix.iter().enumerate() {
                if from >= centers.len() {
                    break;
                }
                for (to, value) in row.iter().enumerate() {
                    if to >= centers.len()
                        || from == to
                        || !value.is_finite()
                        || value.abs() <= 1e-12
                    {
                        continue;
                    }
                    let start_center = centers[from];
                    let end_center = centers[to];
                    let delta = end_center - start_center;
                    if delta.length_sq() < 1.0 {
                        continue;
                    }
                    let direction = delta.normalized();
                    let start = start_center + direction * radius;
                    let end = end_center - direction * (radius + 3.0);
                    draw_arrow(&painter, start, end, p.on_surface_variant, 1.9, 10.0);
                    let midpoint = start + (end - start) * 0.5;
                    draw_value_pill(
                        &painter,
                        midpoint,
                        &format!("{value:.3}"),
                        p.on_surface,
                        p.surface,
                        p.outline_variant,
                    );
                }
            }
            // Constructs and per-indicator nodes/arrows.
            for (ci, construct) in constructs.iter().enumerate() {
                let center = centers[ci];
                let result_index = result
                    .construct_names
                    .iter()
                    .position(|name| name == &construct.name)
                    .unwrap_or(ci);
                let positions = &indicator_positions[ci];
                for (pi, indicator) in construct.indicators.iter().enumerate() {
                    let node_center = positions[pi];
                    let loading = result
                        .loadings
                        .get(result_index)
                        .and_then(|block| block.get(pi))
                        .copied()
                        .unwrap_or(f64::NAN);
                    let weight = result
                        .weights
                        .get(result_index)
                        .and_then(|block| block.get(pi))
                        .copied()
                        .unwrap_or(f64::NAN);
                    let value = match construct.mode {
                        Mode::A => loading,
                        Mode::B => weight,
                    };
                    let direction = match construct.mode {
                        Mode::A => (center - node_center).normalized(),
                        Mode::B => (node_center - center).normalized(),
                    };
                    let (start, end) = match construct.mode {
                        Mode::A => (
                            node_center + direction * 14.0,
                            center - direction * (radius + 3.0),
                        ),
                        Mode::B => (
                            center + direction * (radius + 3.0),
                            node_center - direction * 14.0,
                        ),
                    };
                    let tone = report::loading_tone(if construct.mode == Mode::A {
                        loading
                    } else {
                        value
                    });
                    let tone_color = threshold_color(tone, p);
                    draw_arrow(&painter, start, end, p.outline_variant, 1.5, 8.0);
                    let midpoint = start + (end - start) * 0.55;
                    draw_value_pill(
                        &painter,
                        midpoint,
                        &format!("{value:.3}"),
                        tone_color,
                        p.surface,
                        p.outline_variant,
                    );
                    let label_galley = painter.layout_no_wrap(
                        indicator.clone(),
                        FontId::proportional(10.5),
                        p.on_surface,
                    );
                    let node_rect = Rect::from_center_size(
                        node_center,
                        Vec2::new((label_galley.size().x + 18.0).max(52.0), 24.0),
                    );
                    painter.rect_filled(node_rect, CornerRadius::same(8), p.surface);
                    painter.rect_stroke(
                        node_rect,
                        CornerRadius::same(8),
                        Stroke::new(1.2, p.secondary),
                        StrokeKind::Inside,
                    );
                    painter.galley(
                        node_rect.center() - label_galley.size() * 0.5,
                        label_galley,
                        p.on_surface,
                    );
                }
                painter.circle_filled(center, radius, p.surface);
                painter.circle_stroke(center, radius, Stroke::new(2.4, p.secondary));
                let name_label = if construct.name.chars().count() > 12 {
                    construct.name.chars().take(11).collect::<String>() + "…"
                } else {
                    construct.name.clone()
                };
                painter.text(
                    center + Vec2::new(0.0, -8.0),
                    Align2::CENTER_CENTER,
                    name_label,
                    FontId::proportional(11.0),
                    p.on_surface,
                );
                if let Some(r2) = result.r2.get(result_index) {
                    painter.text(
                        center + Vec2::new(0.0, 10.0),
                        Align2::CENTER_CENTER,
                        format!("R² {r2:.2}"),
                        FontId::monospace(9.5),
                        p.on_surface_variant,
                    );
                }
            }
        });
}

fn svg_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

type IpmaConstructPoint = (String, f64, f64);
type IpmaIndicatorPoint = (String, String, f64, f64);
type IpmaChartData = (Vec<IpmaConstructPoint>, Vec<IpmaIndicatorPoint>);

fn ipma_chart_series(value: &Value) -> IpmaChartData {
    let number = |item: &Value, key: &str| {
        item.get(key)
            .and_then(|value| value.as_f64())
            .unwrap_or(f64::NAN)
    };
    let points = value
        .get("points")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    (
                        item.get("construct")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_string(),
                        number(item, "importance"),
                        number(item, "performance"),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let indicators = value
        .get("indicators")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    (
                        item.get("construct")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_string(),
                        item.get("indicator")
                            .and_then(|value| value.as_str())
                            .unwrap_or("")
                            .to_string(),
                        number(item, "importance"),
                        number(item, "performance"),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    (points, indicators)
}

fn ipma_scatter_svg(value: &Value) -> String {
    let (points, indicators) = ipma_chart_series(value);
    let mut max_importance = 0.0_f64;
    for (_, importance, _) in &points {
        if importance.is_finite() {
            max_importance = max_importance.max(importance.abs());
        }
    }
    for (_, _, importance, _) in &indicators {
        if importance.is_finite() {
            max_importance = max_importance.max(importance.abs());
        }
    }
    let max_importance = if max_importance > 1e-9 {
        max_importance
    } else {
        1.0
    };
    let mut svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"660\" height=\"420\" viewBox=\"0 0 660 420\">\n\
         <rect width=\"660\" height=\"420\" fill=\"#ffffff\"/>\n\
         <text x=\"24\" y=\"26\" font-family=\"system-ui,sans-serif\" font-size=\"15\" font-weight=\"600\" fill=\"#111827\">Importance-performance map</text>\n\
         <line x1=\"70\" y1=\"370\" x2=\"630\" y2=\"370\" stroke=\"#6b7280\"/>\n\
         <line x1=\"70\" y1=\"50\" x2=\"70\" y2=\"370\" stroke=\"#6b7280\"/>\n\
         <text x=\"350\" y=\"405\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\" font-size=\"12\" fill=\"#374151\">Importance (total effects)</text>\n\
         <text x=\"18\" y=\"210\" transform=\"rotate(-90 18 210)\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\" font-size=\"12\" fill=\"#374151\">Performance (0-100)</text>\n",
    );
    let plot = |importance: f64, performance: f64| -> (f64, f64) {
        let x = 70.0 + (importance / max_importance).clamp(-1.0, 1.0) * 270.0 + 270.0;
        let y = 370.0 - (performance / 100.0).clamp(0.0, 1.0) * 320.0;
        (x, y)
    };
    svg.push_str("<g fill=\"#0ea5e9\" opacity=\"0.55\">\n");
    for (construct, indicator, importance, performance) in &indicators {
        if !importance.is_finite() || !performance.is_finite() {
            continue;
        }
        let (x, y) = plot(*importance, *performance);
        svg.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\"><title>{construct} / {indicator}</title></circle>\n"
        ));
    }
    svg.push_str("</g>\n<g fill=\"#b91c1c\">\n");
    for (construct, importance, performance) in &points {
        if !importance.is_finite() || !performance.is_finite() {
            continue;
        }
        let (x, y) = plot(*importance, *performance);
        svg.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"7\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"system-ui,sans-serif\" font-size=\"11\" fill=\"#111827\">{}</text>\n",
            x + 10.0,
            y - 8.0,
            svg_escape(construct)
        ));
    }
    svg.push_str("</g>\n</svg>\n");
    svg
}

struct BarPanel<'a> {
    title: &'a str,
    categories: &'a [String],
    series_a: &'a [f64],
    series_b: &'a [f64],
    label_a: &'a str,
    label_b: &'a str,
}

fn bar_chart_panels_svg(panels: &[BarPanel<'_>]) -> String {
    let height = 360 * panels.len().max(1);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"660\" height=\"{height}\" viewBox=\"0 0 660 {height}\">\n\
         <rect width=\"660\" height=\"{height}\" fill=\"#ffffff\"/>\n"
    );
    for (panel_index, panel) in panels.iter().enumerate() {
        let count = panel.categories.len().max(1);
        let max_value = panel
            .series_a
            .iter()
            .chain(panel.series_b.iter())
            .copied()
            .filter(|value| value.is_finite())
            .fold(0.0_f64, f64::max)
            .max(1e-9);
        let offset = 360.0 * panel_index as f64;
        svg.push_str(&format!(
            "<g transform=\"translate(0,{offset:.0})\">\n\
             <text x=\"24\" y=\"26\" font-family=\"system-ui,sans-serif\" font-size=\"15\" font-weight=\"600\" fill=\"#111827\">{}</text>\n\
             <line x1=\"60\" y1=\"310\" x2=\"640\" y2=\"310\" stroke=\"#6b7280\"/>\n\
             <rect x=\"410\" y=\"14\" width=\"12\" height=\"12\" fill=\"#b91c1c\"/><text x=\"428\" y=\"24\" font-family=\"system-ui,sans-serif\" font-size=\"11\" fill=\"#374151\">{}</text>\n\
             <rect x=\"520\" y=\"14\" width=\"12\" height=\"12\" fill=\"#6b7280\"/><text x=\"538\" y=\"24\" font-family=\"system-ui,sans-serif\" font-size=\"11\" fill=\"#374151\">{}</text>\n",
            svg_escape(panel.title),
            svg_escape(panel.label_a),
            svg_escape(panel.label_b)
        ));
        let slot = 560.0 / count as f64;
        for (index, category) in panel.categories.iter().enumerate() {
            let left = 60.0 + slot * index as f64;
            let bar_width = (slot * 0.32).max(4.0);
            let a = panel.series_a.get(index).copied().unwrap_or(f64::NAN);
            let b = panel.series_b.get(index).copied().unwrap_or(f64::NAN);
            if a.is_finite() {
                let height = (a / max_value) * 250.0;
                svg.push_str(&format!(
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{bar_width:.1}\" height=\"{height:.1}\" fill=\"#b91c1c\"/>\n",
                    left + slot * 0.08,
                    310.0 - height
                ));
            }
            if b.is_finite() {
                let height = (b / max_value) * 250.0;
                svg.push_str(&format!(
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{bar_width:.1}\" height=\"{height:.1}\" fill=\"#6b7280\"/>\n",
                    left + slot * 0.44,
                    310.0 - height
                ));
            }
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"330\" text-anchor=\"middle\" font-family=\"system-ui,sans-serif\" font-size=\"10\" fill=\"#374151\">{}</text>\n",
                60.0 + slot * (index as f64 + 0.5),
                svg_escape(&category.chars().take(12).collect::<String>())
            ));
        }
        svg.push_str("</g>\n");
    }
    svg.push_str("</svg>\n");
    svg
}

fn bar_chart_series_svg(
    title: &str,
    categories: &[String],
    series_a: &[f64],
    series_b: &[f64],
    label_a: &str,
    label_b: &str,
) -> String {
    bar_chart_panels_svg(&[BarPanel {
        title,
        categories,
        series_a,
        series_b,
        label_a,
        label_b,
    }])
}

struct PredictChartData {
    categories: Vec<String>,
    rmse: Vec<f64>,
    lm_rmse: Vec<f64>,
    mape: Vec<f64>,
    lm_mape: Vec<f64>,
}

fn predict_chart_data(value: &Value) -> PredictChartData {
    let mut data = PredictChartData {
        categories: Vec::new(),
        rmse: Vec::new(),
        lm_rmse: Vec::new(),
        mape: Vec::new(),
        lm_mape: Vec::new(),
    };
    if let Some(indicators) = value.get("indicators").and_then(|value| value.as_array()) {
        for item in indicators {
            data.categories.push(
                item.get("indicator")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string(),
            );
            for (key, target) in [
                ("rmse", &mut data.rmse),
                ("lm_rmse", &mut data.lm_rmse),
                ("mape", &mut data.mape),
                ("lm_mape", &mut data.lm_mape),
            ] {
                target.push(
                    item.get(key)
                        .and_then(|value| value.as_f64())
                        .unwrap_or(f64::NAN),
                );
            }
        }
    }
    data
}

fn cvpat_chart_data(value: &Value) -> (Vec<String>, Vec<f64>, Vec<f64>) {
    let mut categories = Vec::new();
    let mut model = Vec::new();
    let mut benchmark = Vec::new();
    if let Some(constructs) = value.get("constructs").and_then(|value| value.as_array()) {
        for item in constructs {
            categories.push(
                item.get("construct")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .to_string(),
            );
            model.push(
                item.get("model_loss")
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN),
            );
            benchmark.push(
                item.get("benchmark_loss")
                    .and_then(|value| value.as_f64())
                    .unwrap_or(f64::NAN),
            );
        }
    }
    if categories.is_empty() {
        categories.push("Overall".to_string());
        model.push(
            value
                .get("model_loss")
                .and_then(|value| value.as_f64())
                .unwrap_or(f64::NAN),
        );
        benchmark.push(
            value
                .get("benchmark_loss")
                .and_then(|value| value.as_f64())
                .unwrap_or(f64::NAN),
        );
    }
    (categories, model, benchmark)
}

fn active_chart_svg(file: &str, value: &Value) -> Option<String> {
    match file {
        "ipma.json" => Some(ipma_scatter_svg(value)),
        "predict.json" => {
            let data = predict_chart_data(value);
            let mut panels = vec![BarPanel {
                title: "PLSpredict RMSE: PLS-SEM vs LM",
                categories: &data.categories,
                series_a: &data.rmse,
                series_b: &data.lm_rmse,
                label_a: "PLS-SEM RMSE",
                label_b: "LM RMSE",
            }];
            if data
                .mape
                .iter()
                .chain(data.lm_mape.iter())
                .any(|value| value.is_finite())
            {
                panels.push(BarPanel {
                    title: "PLSpredict MAPE: PLS-SEM vs LM",
                    categories: &data.categories,
                    series_a: &data.mape,
                    series_b: &data.lm_mape,
                    label_a: "PLS-SEM MAPE",
                    label_b: "LM MAPE",
                });
            }
            Some(bar_chart_panels_svg(&panels))
        }
        "cvpat.json" => {
            let (categories, model, benchmark) = cvpat_chart_data(value);
            Some(bar_chart_series_svg(
                "CVPAT loss: PLS-SEM vs LM",
                &categories,
                &model,
                &benchmark,
                "PLS loss",
                "Benchmark loss",
            ))
        }
        _ => None,
    }
}

fn render_ipma_chart(ui: &mut Ui, p: &Palette, value: &Value) {
    let (points, indicators) = ipma_chart_series(value);
    let max_importance = points
        .iter()
        .map(|(_, importance, _)| importance.abs())
        .chain(
            indicators
                .iter()
                .map(|(_, _, importance, _)| importance.abs()),
        )
        .fold(0.0_f64, f64::max)
        .max(1e-9);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(620.0, 360.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(12), p.row_alt);
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 55.0, rect.top() + 24.0),
        Pos2::new(rect.right() - 24.0, rect.bottom() - 42.0),
    );
    painter.line_segment(
        [
            Pos2::new(plot.left(), plot.bottom()),
            Pos2::new(plot.right(), plot.bottom()),
        ],
        Stroke::new(1.2, p.on_surface_variant),
    );
    painter.line_segment(
        [
            Pos2::new(plot.left(), plot.top()),
            Pos2::new(plot.left(), plot.bottom()),
        ],
        Stroke::new(1.2, p.on_surface_variant),
    );
    painter.text(
        Pos2::new(plot.center().x, plot.bottom() + 24.0),
        Align2::CENTER_CENTER,
        "Importance (total effects)",
        FontId::proportional(11.0),
        p.on_surface_variant,
    );
    painter.text(
        Pos2::new(plot.left() + 6.0, plot.top() - 12.0),
        Align2::LEFT_CENTER,
        "Performance (0-100)",
        FontId::proportional(11.0),
        p.on_surface_variant,
    );
    let to_point = |importance: f64, performance: f64| -> Pos2 {
        let normalized_x = (importance / max_importance).clamp(-1.0, 1.0) as f32;
        let normalized_y = (performance / 100.0).clamp(0.0, 1.0) as f32;
        let x = plot.left() + normalized_x * plot.width() * 0.5 + plot.width() * 0.5;
        let y = plot.bottom() - normalized_y * plot.height();
        Pos2::new(x, y)
    };
    for (construct, importance, performance) in &points {
        if !importance.is_finite() || !performance.is_finite() {
            continue;
        }
        let position = to_point(*importance, *performance);
        painter.circle_filled(position, 6.0, p.primary);
        let label = format!("{construct} ({performance:.0})");
        if position.x > plot.right() - 90.0 {
            painter.text(
                position + Vec2::new(-9.0, -8.0),
                Align2::RIGHT_CENTER,
                label,
                FontId::proportional(10.5),
                p.on_surface,
            );
        } else {
            painter.text(
                position + Vec2::new(9.0, -8.0),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(10.5),
                p.on_surface,
            );
        }
    }
    for (_construct, indicator, importance, performance) in &indicators {
        if !importance.is_finite() || !performance.is_finite() {
            continue;
        }
        let position = to_point(*importance, *performance);
        painter.circle_filled(position, 3.0, p.secondary);
        let _ = indicator;
    }
}

#[allow(clippy::too_many_arguments)]
fn render_bar_chart(
    ui: &mut Ui,
    p: &Palette,
    title: &str,
    categories: &[String],
    series_a: &[f64],
    series_b: &[f64],
    label_a: &str,
    label_b: &str,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(620.0, 340.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(12), p.row_alt);
    painter.text(
        Pos2::new(rect.left() + 20.0, rect.top() + 20.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(12.5),
        p.on_surface,
    );
    painter.circle_filled(
        Pos2::new(rect.right() - 190.0, rect.top() + 20.0),
        4.0,
        p.primary,
    );
    painter.text(
        Pos2::new(rect.right() - 182.0, rect.top() + 20.0),
        Align2::LEFT_CENTER,
        label_a,
        FontId::proportional(10.5),
        p.on_surface_variant,
    );
    painter.circle_filled(
        Pos2::new(rect.right() - 96.0, rect.top() + 20.0),
        4.0,
        p.on_surface_variant,
    );
    painter.text(
        Pos2::new(rect.right() - 88.0, rect.top() + 20.0),
        Align2::LEFT_CENTER,
        label_b,
        FontId::proportional(10.5),
        p.on_surface_variant,
    );
    let max_value = series_a
        .iter()
        .chain(series_b.iter())
        .copied()
        .filter(|value| value.is_finite())
        .fold(0.0_f64, f64::max)
        .max(1e-9);
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 46.0, rect.top() + 40.0),
        Pos2::new(rect.right() - 18.0, rect.bottom() - 34.0),
    );
    painter.line_segment(
        [
            Pos2::new(plot.left(), plot.bottom()),
            Pos2::new(plot.right(), plot.bottom()),
        ],
        Stroke::new(1.2, p.on_surface_variant),
    );
    let count = categories.len().max(1);
    let slot = plot.width() / count as f32;
    for (index, category) in categories.iter().enumerate() {
        let left = plot.left() + slot * index as f32;
        let bar_width = (slot * 0.32).max(4.0);
        if let Some(value) = series_a
            .get(index)
            .copied()
            .filter(|value| value.is_finite())
        {
            let height = (value / max_value) as f32 * plot.height();
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(left + slot * 0.08, plot.bottom() - height),
                    Vec2::new(bar_width, height),
                ),
                CornerRadius::same(3),
                p.primary,
            );
        }
        if let Some(value) = series_b
            .get(index)
            .copied()
            .filter(|value| value.is_finite())
        {
            let height = (value / max_value) as f32 * plot.height();
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(left + slot * 0.44, plot.bottom() - height),
                    Vec2::new(bar_width, height),
                ),
                CornerRadius::same(3),
                p.on_surface_variant,
            );
        }
        painter.text(
            Pos2::new(left + slot * 0.5, plot.bottom() + 14.0),
            Align2::CENTER_CENTER,
            category.chars().take(12).collect::<String>(),
            FontId::proportional(9.5),
            p.on_surface_variant,
        );
    }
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
        let model_names = self
            .project
            .as_ref()
            .map(|project| project.model_names())
            .unwrap_or_default();
        let current_model = self
            .project
            .as_ref()
            .map(|project| project.model.name.clone())
            .unwrap_or_default();
        let mut switch_model: Option<String> = None;
        let mut open_model_dialog = false;
        let current_model_type = self
            .project
            .as_ref()
            .and_then(|project| project.model_type(&current_model))
            .unwrap_or("PLS-SEM")
            .to_string();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(crate::i18n::tr("Model"))
                    .size(12.5)
                    .strong()
                    .color(p.on_surface_variant),
            );
            egui::ComboBox::from_id_salt("project_model_select")
                .selected_text(format!("{current_model} · {current_model_type}"))
                .width(250.0)
                .show_ui(ui, |ui| {
                    for name in &model_names {
                        if ui.selectable_label(name == &current_model, name).clicked() {
                            switch_model = Some(name.clone());
                        }
                    }
                });
            if widgets::outlined_button(ui, p, crate::i18n::tr("New model")).clicked() {
                open_model_dialog = true;
            }
        });
        if open_model_dialog {
            self.model_dialog = Some(crate::ModelDialogDraft {
                name: self.new_model_name.clone(),
                model_type: "PLS-SEM".into(),
                error: None,
            });
        }
        if let Some(name) = switch_model {
            if self
                .project
                .as_mut()
                .is_some_and(|project| project.switch_model(&name))
            {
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
                self.status = Some((Tone::Success, format!("Switched to model {name}.")));
            }
        }
        ui.add_space(4.0);
        if !self.results.is_empty() || self.pls_result.is_some() {
            let mut open_results = false;
            let mut open_report = false;
            let mut discard_results = false;
            let algorithm = if self.results_file.is_empty() || self.results_file == "results.json" {
                "PLS-SEM algorithm".to_string()
            } else {
                humanize(&self.results_file)
            };
            let data_file = self
                .project
                .as_ref()
                .map(|project| project.data.clone())
                .unwrap_or_default();
            let path_count = self
                .project
                .as_ref()
                .map(|project| project.model.paths.len())
                .unwrap_or(0);
            let construct_names = self
                .project
                .as_ref()
                .map(|project| {
                    project
                        .model
                        .constructs
                        .iter()
                        .map(|construct| construct.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            let indicator_count = self
                .project
                .as_ref()
                .map(|project| {
                    project
                        .model
                        .constructs
                        .iter()
                        .flat_map(|construct| construct.indicators.clone())
                        .collect::<Vec<_>>()
                        .len()
                })
                .unwrap_or(0);
            widgets::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(crate::i18n::tr("Results summary"))
                            .size(12.0)
                            .strong()
                            .color(p.on_surface_variant),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Algorithm: {algorithm} · Data file: {data_file} · Structural: {path_count} paths · Measurement: {indicator_count} indicators · Constructs: {construct_names}"
                        ))
                        .size(11.5)
                        .color(p.on_surface_variant),
                    );
                    if outlined_button(ui, p, crate::i18n::tr("Other results")).clicked() {
                        open_results = true;
                    }
                    if tonal_button_icon(ui, p, Icon::Report, crate::i18n::tr("Open full report"))
                        .clicked()
                    {
                        open_report = true;
                    }
                    if outlined_button(ui, p, crate::i18n::tr("Discard results")).clicked() {
                        discard_results = true;
                    }
                });
            });
            if open_results {
                self.view = View::Results;
                return;
            }
            if open_report {
                self.view = View::Report;
                return;
            }
            if discard_results {
                self.discard_active_results();
                return;
            }
            ui.add_space(4.0);
        }
        let available = ui.available_size();
        let inspector_width = if available.x > 1180.0 { 320.0 } else { 286.0 };
        let indicators_width = if available.x > 1240.0 { 224.0 } else { 184.0 };
        let canvas_width = (available.x - inspector_width - indicators_width - 32.0).max(320.0);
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
        let mut select_tool = false;
        let mut latent_tool = false;
        let mut convert_tool = false;
        let mut quadratic_tool = false;
        let mut copula_tool = false;
        let mut comment_tool = false;
        let mut delete_tool = false;
        let mut toggle_ipma_overlay = false;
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
                Vec2::new(indicators_width, available.y),
                Layout::top_down(Align::Min),
                |ui| {
                    ScrollArea::vertical()
                        .id_salt("indicators_scroll")
                        .show(ui, |ui| self.indicators_panel(ui, p));
                },
            );
            ui.add_space(12.0);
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
                            if outlined_button(ui, p, crate::i18n::tr("Select")).clicked() {
                                select_tool = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Latent variable")).clicked() {
                                latent_tool = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Convert")).clicked() {
                                convert_tool = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Quadratic effect")).clicked() {
                                quadratic_tool = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Gaussian copula")).clicked() {
                                copula_tool = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Comment")).clicked() {
                                comment_tool = true;
                            }
                            if self.results.contains_key("ipma.json")
                                && outlined_button(
                                    ui,
                                    p,
                                    if self.ipma_overlay {
                                        crate::i18n::tr("IPMA overlay on")
                                    } else {
                                        crate::i18n::tr("IPMA overlay")
                                    },
                                )
                                .on_hover_text(crate::i18n::tr(
                                    "Show rescaled outer weights on indicator arrows and LV performance in constructs",
                                ))
                                .clicked()
                            {
                                toggle_ipma_overlay = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Delete")).clicked() {
                                delete_tool = true;
                            }
                            let connect_label = if self.add_path_mode {
                                crate::i18n::tr("Cancel connect")
                            } else {
                                crate::i18n::tr("Connect")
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
                    let selected_indicator = self.selected_indicator.clone();
                    let overlay_data = if self.ipma_overlay {
                        self.results
                            .get("ipma.json")
                            .map(ipma_overlay_from_value)
                    } else {
                        None
                    };
                    let Some(project) = self.project.as_mut() else {
                        return;
                    };
                    let settings = project.construct_settings.clone();
                    let comments = project.canvas_comments.clone();
                    let result = self.pls_result.as_ref();
                    let selected_construct = self.selected_construct.as_deref();
                    let selected_path = self.selected_path;
                    let connect_from = self.connect_from.as_deref();
                    let add_path_mode = self.add_path_mode;
                    let selected_indicator_ref = selected_indicator
                        .as_ref()
                        .map(|(construct, indicator)| (construct.as_str(), indicator.as_str()));
                    actions = canvas::show(
                        ui,
                        p,
                        &project.model.constructs,
                        &project.model.paths,
                        &mut project.layout,
                        result,
                        &settings,
                        selected_construct,
                        &selected_set,
                        selected_path,
                        selected_indicator_ref,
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
                        overlay_data.as_ref(),
                        &comments,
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
        if toggle_ipma_overlay {
            self.ipma_overlay = !self.ipma_overlay;
            self.status = Some((
                Tone::Info,
                if self.ipma_overlay {
                    "IPMA overlay enabled: rescaled outer weights and LV performance shown on the model."
                        .into()
                } else {
                    "IPMA overlay hidden.".into()
                },
            ));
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
        if select_tool {
            self.add_path_mode = false;
            self.connect_from = None;
            self.selected_indicator = None;
            self.status = Some((
                Tone::Info,
                "Select tool: click a construct, path or indicator.".into(),
            ));
        }
        if latent_tool {
            if let Some(name) = self.selected_construct.clone() {
                self.open_latent_dialog(&name);
            } else {
                self.status = Some((
                    Tone::Info,
                    "Select a construct first to edit its Latent variable settings.".into(),
                ));
            }
        }
        if convert_tool {
            if let Some(index) = self.selected_path {
                self.handle_canvas_actions(vec![canvas::CanvasAction::SwapPath(index)]);
            } else if let Some(name) = self.selected_construct.clone() {
                self.handle_canvas_actions(vec![canvas::CanvasAction::ToggleMode(name)]);
            } else {
                self.status = Some((
                    Tone::Info,
                    "Convert: select a path to reverse or a construct to invert its measurement model.".into(),
                ));
            }
        }
        if quadratic_tool {
            self.form.kind = AnalysisKind::Moderation;
            self.form_error = None;
            self.view = View::Analysis;
            self.status = Some((
                Tone::Info,
                "Quadratic effect: moderation form opened (select the predictor, moderator and outcome).".into(),
            ));
            return;
        }
        if copula_tool {
            self.form.kind = AnalysisKind::CopulaPls;
            self.form_error = None;
            self.view = View::Analysis;
            self.status = Some((
                Tone::Info,
                "Gaussian copula: copula PLS form opened.".into(),
            ));
            return;
        }
        if comment_tool {
            if let Some(project) = self.project.as_mut() {
                let offset = project.canvas_comments.len() as f32 * 20.0;
                project.canvas_comments.push(CanvasComment {
                    x: 300.0 + offset,
                    y: 390.0 + offset,
                    text: "New comment".into(),
                });
                self.selected_comment = Some(project.canvas_comments.len() - 1);
                self.mark_dirty();
                self.status = Some((
                    Tone::Info,
                    "Comment box added to the canvas; edit its text in the Inspector comments card."
                        .into(),
                ));
            }
        }
        if delete_tool {
            if let Some((construct, indicator)) = self.selected_indicator.clone() {
                self.handle_canvas_actions(vec![canvas::CanvasAction::DeleteIndicator {
                    construct,
                    indicator,
                }]);
            } else if let Some(index) = self.selected_path {
                self.handle_canvas_actions(vec![canvas::CanvasAction::DeletePath(index)]);
            } else if let Some(name) = self.selected_construct.clone() {
                self.handle_canvas_actions(vec![canvas::CanvasAction::DeleteConstruct(name)]);
            } else {
                self.status = Some((
                    Tone::Info,
                    "Delete tool: select a construct, path or indicator first.".into(),
                ));
            }
        }
        if auto_layout {
            self.handle_canvas_actions(vec![canvas::CanvasAction::AutoLayout]);
        }
        self.handle_canvas_actions(actions);
        if let Some(indicator) = self.dragging_indicator.clone() {
            let pointer = ui.ctx().pointer_hover_pos();
            let released = ui.ctx().input(|input| input.pointer.any_released());
            if let Some(pos) = pointer {
                if released {
                    if let (Some(rect), Some(dataset)) =
                        (self.canvas_view.last_rect, self.dataset.as_ref())
                    {
                        if rect.contains(pos) {
                            let base_scale = (rect.width() / canvas::LOGICAL_WIDTH)
                                .min(rect.height() / canvas::LOGICAL_HEIGHT)
                                .clamp(0.5, 1.15);
                            let scale = base_scale * self.canvas_view.zoom;
                            let logical_center = Vec2::new(
                                canvas::LOGICAL_WIDTH / 2.0,
                                canvas::LOGICAL_HEIGHT / 2.0,
                            );
                            let origin =
                                rect.center() - logical_center * scale + self.canvas_view.pan;
                            let logical_vec = (pos - origin) / scale;
                            let logical = [logical_vec.x, logical_vec.y];
                            if dataset.column_index(&indicator).is_some() {
                                self.create_construct_from_dragged(&indicator, logical);
                            }
                        }
                    }
                    self.dragging_indicator = None;
                } else {
                    let painter = ui.ctx().layer_painter(egui::LayerId::new(
                        egui::Order::Tooltip,
                        egui::Id::unique("indicator_drag_ghost"),
                    ));
                    let galley = painter.layout_no_wrap(
                        indicator.clone(),
                        egui::FontId::proportional(12.5),
                        p.on_primary_container,
                    );
                    let size = galley.size() + Vec2::new(22.0, 12.0);
                    let rect = Rect::from_center_size(pos + Vec2::new(18.0, 16.0), size);
                    painter.rect_filled(rect, CornerRadius::same(10), p.primary_container);
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(10),
                        Stroke::new(1.0, p.primary),
                        StrokeKind::Inside,
                    );
                    painter.galley(
                        rect.left_top() + Vec2::new(11.0, 6.0),
                        galley,
                        p.on_primary_container,
                    );
                }
            } else if released {
                self.dragging_indicator = None;
            }
        }
    }

    pub(crate) fn create_construct_from_dragged(&mut self, indicator: &str, logical: [f32; 2]) {
        let draft = {
            let (Some(project), Some(dataset)) = (self.project.as_ref(), self.dataset.as_ref())
            else {
                return;
            };
            validate_dragged_construct(project, dataset, indicator, logical)
        };
        let draft = match draft {
            Ok(draft) => draft,
            Err(message) => {
                self.status = Some((Tone::Error, message));
                return;
            }
        };
        let name = draft.name.clone();
        self.push_undo();
        if let Some(project) = self.project.as_mut() {
            commit_construct_draft(project, draft);
        }
        self.selected_indicators.remove(indicator);
        self.selected_construct = Some(name.clone());
        self.selected_set = vec![name.clone()];
        self.selected_path = None;
        self.rename_buffer = name.clone();
        self.rename_focus = true;
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!("Created {name} with indicator {indicator}. Type a name to rename it."),
        ));
    }

    fn indicators_panel(&mut self, ui: &mut Ui, p: &Palette) {
        let Some(dataset) = self.dataset.as_ref() else {
            return;
        };
        let columns = dataset.columns.clone();
        let used_by: std::collections::BTreeMap<String, String> = self
            .project
            .as_ref()
            .map(|project| {
                project
                    .model
                    .constructs
                    .iter()
                    .flat_map(|construct| {
                        construct
                            .indicators
                            .iter()
                            .map(move |indicator| (indicator.clone(), construct.name.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        widgets::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(crate::i18n::tr("Indicators"))
                    .size(14.0)
                    .strong()
                    .color(p.on_surface),
            );
            ui.label(
                RichText::new(crate::i18n::tr(
                    "Select indicators, then create a construct or add them to the selected construct.",
                ))
                .size(11.5)
                .color(p.on_surface_variant),
            );
            ui.add_space(4.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.indicator_filter)
                    .desired_width(ui.available_width())
                    .hint_text(crate::i18n::tr("Filter indicators...")),
            );
            ui.add_space(4.0);
            let filter = self.indicator_filter.trim().to_lowercase();
            let visible: Vec<String> = columns
                .iter()
                .filter(|column| filter.is_empty() || column.to_lowercase().contains(&filter))
                .cloned()
                .collect();
            ScrollArea::vertical()
                .id_salt("indicator_list_scroll")
                .max_height((ui.available_height() - 138.0).max(120.0))
                .show(ui, |ui| {
                    if visible.is_empty() {
                        ui.label(
                            RichText::new(crate::i18n::tr("No indicators match the filter."))
                                .size(12.0)
                                .color(p.on_surface_variant),
                        );
                    }
                    for column in &visible {
                        let owner = used_by.get(column);
                        let selected = self.selected_indicators.contains(column);
                        ui.horizontal(|ui| {
                            if let Some(owner) = owner {
                                ui.label(
                                    RichText::new(format!("{column} ({owner})"))
                                        .size(12.0)
                                        .color(p.on_surface_variant),
                                )
                                .on_hover_text(format!(
                                    "Already used by {owner}; duplicate indicators are rejected"
                                ));
                            } else {
                                let response = widgets::draggable_chip(ui, p, column, selected)
                                    .on_hover_text(crate::i18n::tr(
                                        "Click to select, or drag onto the canvas to create a construct",
                                    ));
                                if response.drag_started() {
                                    self.dragging_indicator = Some(column.clone());
                                }
                                if response.clicked() {
                                    if selected {
                                        self.selected_indicators.remove(column);
                                    } else {
                                        self.selected_indicators.insert(column.clone());
                                    }
                                }
                            }
                        });
                    }
                });
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    crate::i18n::tr("Selected:"),
                    self.selected_indicators.len()
                ))
                .size(11.5)
                .color(p.on_surface_variant),
            );
            let submit_by_keyboard =
                indicator_construct_name_field(ui, &mut self.indicator_construct_name);
            ui.add_space(2.0);
            let can_create = !self.selected_indicators.is_empty();
            if widgets::tonal_button(ui, p, crate::i18n::tr("Create construct")).clicked()
                || submit_by_keyboard
            {
                if !can_create {
                    self.status = Some((
                        Tone::Error,
                        crate::i18n::tr("Select at least one indicator first.").into(),
                    ));
                } else {
                    self.create_construct_from_selection();
                }
            }
            if self.selected_construct.is_some()
                && widgets::outlined_button(ui, p, crate::i18n::tr("Add to selected"))
                    .clicked()
            {
                if !can_create {
                    self.status = Some((
                        Tone::Error,
                        crate::i18n::tr("Select at least one indicator first.").into(),
                    ));
                } else {
                    self.add_selected_indicators_to_construct();
                }
            }
        });
    }

    pub(crate) fn create_construct_from_selection(&mut self) {
        let draft = {
            let (Some(project), Some(dataset)) = (self.project.as_ref(), self.dataset.as_ref())
            else {
                return;
            };
            validate_construct_from_selection(
                project,
                dataset,
                &self.indicator_construct_name,
                &self.selected_indicators,
            )
        };
        let draft = match draft {
            Ok(draft) => draft,
            Err(message) => {
                self.status = Some((Tone::Error, message));
                return;
            }
        };
        let name = draft.name.clone();
        self.push_undo();
        if let Some(project) = self.project.as_mut() {
            commit_construct_draft(project, draft);
        }
        self.indicator_construct_name.clear();
        self.selected_indicators.clear();
        self.selected_construct = Some(name.clone());
        self.selected_set = vec![name.clone()];
        self.selected_path = None;
        self.rename_buffer = name.clone();
        self.rename_focus = false;
        self.mark_dirty();
        self.status = Some((
            Tone::Success,
            format!("Created construct {name} from selected indicators."),
        ));
    }

    pub(crate) fn add_selected_indicators_to_construct(&mut self) {
        let Some(name) = self.selected_construct.clone() else {
            return;
        };
        let draft = {
            let (Some(project), Some(dataset)) = (self.project.as_ref(), self.dataset.as_ref())
            else {
                return;
            };
            validate_add_indicators(project, dataset, &name, &self.selected_indicators)
        };
        let draft = match draft {
            Ok(draft) => draft,
            Err(message) => {
                self.status = Some((Tone::Error, message));
                return;
            }
        };
        self.push_undo();
        if let Some(project) = self.project.as_mut() {
            commit_add_indicators(project, draft);
        }
        self.selected_indicators.clear();
        self.mark_dirty();
        self.status = Some((Tone::Success, format!("Added indicators to {name}.")));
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
                ui.add_space(4.0);
                if outlined_button(ui, p, crate::i18n::tr("Edit settings…")).clicked() {
                    action = Some(InspectorAction::EditSettings(name.clone()));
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
        let mut comment_changed = false;
        let mut delete_comment: Option<usize> = None;
        if let Some(project) = self.project.as_mut() {
            if !project.canvas_comments.is_empty() {
                widgets::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(crate::i18n::tr("Comments"))
                            .size(13.0)
                            .strong()
                            .color(p.on_surface),
                    );
                    ui.add_space(4.0);
                    for (index, comment) in project.canvas_comments.iter_mut().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            let response = ui.add(
                                egui::TextEdit::multiline(&mut comment.text)
                                    .desired_rows(2)
                                    .desired_width(180.0),
                            );
                            if response.changed() {
                                comment_changed = true;
                            }
                            if outlined_button(ui, p, crate::i18n::tr("Delete")).clicked() {
                                delete_comment = Some(index);
                            }
                        });
                        ui.add_space(2.0);
                    }
                });
            }
        }
        if let Some(index) = delete_comment {
            if let Some(project) = self.project.as_mut() {
                if index < project.canvas_comments.len() {
                    project.canvas_comments.remove(index);
                }
            }
            self.selected_comment = None;
            self.mark_dirty();
        }
        if comment_changed {
            self.mark_dirty();
        }
        if let Some(action) = action {
            self.apply_inspector_action(action);
        }
    }

    pub(crate) fn align_selected(&mut self, names: &[String], edge: &str) {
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
                if let Some(settings) = project.construct_settings.remove(&old_name) {
                    project
                        .construct_settings
                        .insert(new_name.clone(), settings);
                }
                self.selected_construct = Some(new_name.clone());
                self.selected_set = vec![new_name.clone()];
                self.rename_buffer = new_name.clone();
                self.rename_focus = false;
                self.mark_dirty();
                self.status = Some((Tone::Success, format!("Renamed {old_name} to {new_name}.")));
            }
            InspectorAction::EditSettings(name) => {
                self.open_latent_dialog(&name);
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

    fn project_output_dir(&self) -> Option<std::path::PathBuf> {
        self.project_dir.clone().or_else(|| {
            self.project_file
                .as_ref()
                .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
        })
    }

    fn save_active_results_json(&mut self) {
        let file = self.results_file.clone();
        let Some(value) = self.results.get(&file).cloned() else {
            return;
        };
        let Some(dir) = self.project_output_dir() else {
            self.status = Some((
                Tone::Error,
                "Save the project before saving results.".into(),
            ));
            return;
        };
        match serde_json::to_string_pretty(&value)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                std::fs::write(dir.join(&file), text).map_err(|error| error.to_string())
            }) {
            Ok(()) => {
                self.status = Some((Tone::Success, format!("Saved results file {file}.")));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not save {file}: {error}")));
            }
        }
    }

    fn export_active_results(&mut self, format: &str) {
        let Some(dir) = self.project_output_dir() else {
            self.status = Some((
                Tone::Error,
                "Save the project before exporting results.".into(),
            ));
            return;
        };
        match crate::analysis::export_report(&dir, "Sembery report", format, None) {
            Ok(paths) => {
                self.status = Some((
                    Tone::Success,
                    format!(
                        "Exported {} to {}",
                        format,
                        paths
                            .iter()
                            .map(|path| path.display().to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Report export failed: {error}")));
            }
        }
    }

    fn create_data_file_from_results(&mut self) {
        let Some(dir) = self.project_output_dir() else {
            self.status = Some((
                Tone::Error,
                "Save the project before creating a data file.".into(),
            ));
            return;
        };
        let (name, text) = if let Some(result) = self.pls_result.as_ref() {
            let observations = result.scores.first().map(Vec::len).unwrap_or(0);
            let mut out = String::new();
            out.push_str(&result.construct_names.join(","));
            out.push('\n');
            for row in 0..observations {
                let cells: Vec<String> = result
                    .scores
                    .iter()
                    .map(|column| {
                        column
                            .get(row)
                            .map(|value| format!("{value:.6}"))
                            .unwrap_or_else(|| "n/a".to_string())
                    })
                    .collect();
                out.push_str(&cells.join(","));
                out.push('\n');
            }
            ("latent_variables.csv", out)
        } else if let Some(dataset) = self.dataset.as_ref() {
            let mut out = String::new();
            out.push_str(&dataset.columns.join(","));
            out.push('\n');
            for row in &dataset.rows {
                out.push_str(
                    &row.iter()
                        .map(|value| crate::format_cell(*value))
                        .collect::<Vec<_>>()
                        .join(","),
                );
                out.push('\n');
            }
            ("data_file.csv", out)
        } else {
            return;
        };
        match std::fs::write(dir.join(name), text) {
            Ok(()) => {
                self.status = Some((
                    Tone::Success,
                    format!("Created data file {name} in {}", dir.display()),
                ));
            }
            Err(error) => {
                self.status = Some((Tone::Error, format!("Could not create {name}: {error}")));
            }
        }
    }

    fn discard_active_results(&mut self) {
        let mut file = self.results_file.clone();
        if file.is_empty() {
            file = self.results.keys().next().cloned().unwrap_or_default();
        }
        if file.is_empty() {
            return;
        }
        if let Some(dir) = self.project_output_dir() {
            let _ = std::fs::remove_file(dir.join(&file));
        }
        self.results.remove(&file);
        if file == "results.json" {
            self.pls_result = None;
        }
        self.results_file.clear();
        self.results_section = 0;
        self.results_target = None;
        self.status = Some((Tone::Info, format!("Discarded results {file}.")));
    }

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
                    "Use Calculate in the top bar to run the PLS-SEM algorithm, or open the analysis launcher for the full SmartPLS family.",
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
            self.results_section = 0;
            self.results_target = None;
        }
        let result_label = |file: &str| -> String {
            if file == "results.json" {
                crate::i18n::tr("PLS-SEM results").to_string()
            } else {
                humanize(file)
            }
        };
        let mut select: Option<String> = None;
        let mut edit_clicked = false;
        let mut save_clicked = false;
        let mut excel_clicked = false;
        let mut html_clicked = false;
        let mut create_data_clicked = false;
        let mut compare_clicked = false;
        let mut discard_clicked = false;
        let mut export_report_clicked = false;
        let mut open_report_clicked = false;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            ui.horizontal_wrapped(|ui| {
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
                                "{} ? {}",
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
                let other_response = widgets::toolbar_popup_button(
                    ui,
                    p,
                    crate::i18n::tr("Other results"),
                    None,
                    false,
                    crate::i18n::tr("Switch to another saved result set"),
                );
                let _ = egui::Popup::from_toggle_button_response(&other_response)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .width(240.0)
                    .gap(6.0)
                    .frame(widgets::popup_frame(p))
                    .show(|ui| {
                        ui.set_min_width(224.0);
                        for file in &files {
                            if ui
                                .selectable_label(*file == self.results_file, result_label(file))
                                .clicked()
                            {
                                select = Some(file.clone());
                                ui.close();
                            }
                        }
                    });
                if outlined_button(ui, p, crate::i18n::tr("Edit")).clicked() {
                    edit_clicked = true;
                }
                if outlined_button(ui, p, crate::i18n::tr("Save")).clicked() {
                    save_clicked = true;
                }
                if outlined_button(ui, p, "Excel").clicked() {
                    excel_clicked = true;
                }
                if outlined_button(ui, p, "HTML").clicked() {
                    html_clicked = true;
                }
                if outlined_button(ui, p, crate::i18n::tr("Create data file")).clicked() {
                    create_data_clicked = true;
                }
                if outlined_button(ui, p, crate::i18n::tr("Compare")).clicked() {
                    compare_clicked = true;
                }
                if tonal_button_icon(ui, p, Icon::Report, crate::i18n::tr("Open full report"))
                    .clicked()
                {
                    open_report_clicked = true;
                }
                if outlined_button(ui, p, crate::i18n::tr("Discard results")).clicked() {
                    discard_clicked = true;
                }
                if outlined_button(ui, p, crate::i18n::tr("Export report")).clicked() {
                    export_report_clicked = true;
                }
            });
            ui.add_space(2.0);
            widgets::hint_icon(
                ui,
                p,
                "Click a table header to sort ? double-click a cell to copy ? right-click a cell for copy options",
            );
        });
        if let Some(file) = select {
            if file != self.results_file {
                self.results_file = file;
                self.results_section = 0;
                self.results_target = None;
            }
        }
        if edit_clicked {
            self.view = View::Model;
        }
        if save_clicked {
            self.save_active_results_json();
        }
        if excel_clicked {
            self.export_active_results("xlsx");
        }
        if html_clicked {
            self.export_active_results("html");
        }
        if create_data_clicked {
            self.create_data_file_from_results();
        }
        if compare_clicked {
            self.form.kind = AnalysisKind::CvpCompare;
            self.form_error = None;
            self.view = View::Analysis;
            self.status = Some((
                Tone::Info,
                "Compare: choose the second project in the CVPAT model comparison form and run it."
                    .into(),
            ));
        }
        if open_report_clicked || export_report_clicked {
            self.view = View::Report;
        }
        if discard_clicked {
            self.discard_active_results();
            return;
        }
        ui.add_space(10.0);
        let Some(value) = self.results.get(&self.results_file).cloned() else {
            return;
        };
        let title = humanize(&self.results_file);
        let sections: Vec<ReportSection> =
            results_sections_for(&self.results_file, &title, &value, self.pls_result.as_ref());
        let has_graphical = (self.pls_result.is_some()
            && matches!(
                self.results_file.as_str(),
                "results.json" | "bootstrap.json"
            ))
            || matches!(
                self.results_file.as_str(),
                "ipma.json" | "predict.json" | "cvpat.json"
            );
        if self.results_target.is_none() {
            if self.results_section != 0 && self.results_section < sections.len() {
                self.results_target = Some(ReportTreeTarget::Section(self.results_section));
            } else if has_graphical {
                self.results_target = Some(ReportTreeTarget::Graphical);
            } else if !sections.is_empty() {
                self.results_target = Some(ReportTreeTarget::Section(0));
            }
        }
        if let Some(ReportTreeTarget::Section(index)) = &self.results_target {
            if *index >= sections.len() {
                self.results_target = if has_graphical {
                    Some(ReportTreeTarget::Graphical)
                } else if !sections.is_empty() {
                    Some(ReportTreeTarget::Section(0))
                } else {
                    None
                };
            }
        }
        let tree = report::report_tree(&self.results_file, has_graphical, &sections);
        let selected_target = self.results_target.clone();
        let mut choice: Option<ReportTreeTarget> = None;
        let mut copied: Option<String> = None;
        let mut chart_export_svg: Option<String> = None;
        if sections.is_empty() && !has_graphical {
            ScrollArea::vertical()
                .id_salt("results_scroll")
                .show(ui, |ui| {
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
                });
        } else {
            let available = ui.available_size();
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(244.0, available.y),
                    Layout::top_down(Align::Min),
                    |ui| {
                        widgets::card(p).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(crate::i18n::tr("Report navigation"))
                                    .size(12.0)
                                    .strong()
                                    .color(p.on_surface_variant),
                            );
                            ui.add_space(4.0);
                            ScrollArea::vertical()
                                .id_salt("results_nav_scroll")
                                .show(ui, |ui| {
                                    for node in &tree {
                                        render_report_tree_node(
                                            ui,
                                            p,
                                            node,
                                            selected_target.as_ref(),
                                            &mut choice,
                                            0,
                                        );
                                    }
                                });
                        });
                    },
                );
                ui.add_space(12.0);
                let active_target = choice.clone().or_else(|| selected_target.clone());
                ui.allocate_ui_with_layout(
                    Vec2::new((available.x - 268.0).max(280.0), available.y),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ScrollArea::vertical()
                            .id_salt("results_scroll")
                            .show(ui, |ui| match active_target {
                                Some(ReportTreeTarget::Graphical) => {
                                    widgets::card(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(crate::i18n::tr("Graphical output"))
                                                .size(15.5)
                                                .strong()
                                                .color(p.on_surface),
                                        );
                                        let chart_svg = active_chart_svg(&self.results_file, &value);
                                        if let Some(svg) = &chart_svg {
                                            ui.horizontal(|ui| {
                                                if outlined_button(ui, p, "Copy chart SVG").clicked() {
                                                    copied = Some(svg.clone());
                                                }
                                                if outlined_button(ui, p, "Export chart SVG").clicked() {
                                                    chart_export_svg = Some(svg.clone());
                                                }
                                            });
                                            ui.add_space(4.0);
                                        }
                                        match self.results_file.as_str() {
                                            "ipma.json" => render_ipma_chart(ui, p, &value),
                                            "predict.json" => {
                                                let data = predict_chart_data(&value);
                                                render_bar_chart(
                                                    ui,
                                                    p,
                                                    "PLSpredict RMSE: PLS-SEM vs LM",
                                                    &data.categories,
                                                    &data.rmse,
                                                    &data.lm_rmse,
                                                    "PLS-SEM RMSE",
                                                    "LM RMSE",
                                                );
                                                if data
                                                    .mape
                                                    .iter()
                                                    .chain(data.lm_mape.iter())
                                                    .any(|value| value.is_finite())
                                                {
                                                    render_bar_chart(
                                                        ui,
                                                        p,
                                                        "PLSpredict MAPE: PLS-SEM vs LM",
                                                        &data.categories,
                                                        &data.mape,
                                                        &data.lm_mape,
                                                        "PLS-SEM MAPE",
                                                        "LM MAPE",
                                                    );
                                                }
                                            }
                                            "cvpat.json" => {
                                                let (categories, model, benchmark) =
                                                    cvpat_chart_data(&value);
                                                render_bar_chart(
                                                    ui,
                                                    p,
                                                    "CVPAT loss: PLS-SEM vs LM",
                                                    &categories,
                                                    &model,
                                                    &benchmark,
                                                    "PLS loss",
                                                    "Benchmark loss",
                                                );
                                            }
                                            _ => {
                                                if let (Some(project), Some(result)) = (
                                                    self.project.as_ref(),
                                                    self.pls_result.as_ref(),
                                                ) {
                                                    render_graphical_output(ui, p, project, result);
                                                }
                                            }
                                        }
                                    });
                                }
                                Some(ReportTreeTarget::Section(index)) => {
                                    if let Some(section) = sections.get(index) {
                                        widgets::card(p).show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                RichText::new(&section.title)
                                                    .size(15.5)
                                                    .strong()
                                                    .color(p.on_surface),
                                            );
                                            if let Some(note) = &section.note {
                                                ui.label(
                                                    RichText::new(note)
                                                        .size(12.5)
                                                        .color(p.on_surface_variant),
                                                );
                                            }
                                            ui.add_space(4.0);
                                            if let Some(text) = widgets::render_table_tones(
                                                ui,
                                                p,
                                                &format!("result_table_{index}"),
                                                &section.headers,
                                                &section.rows,
                                                250,
                                                if section.tones.is_empty() {
                                                    None
                                                } else {
                                                    Some(&section.tones)
                                                },
                                            ) {
                                                copied = Some(text);
                                            }
                                        });
                                    }
                                }
                                Some(ReportTreeTarget::AlgorithmSetup) => {
                                    let options = self.project.as_ref().map(|project| {
                                        (
                                            project.options.weighting,
                                            project.options.tolerance,
                                            project.options.max_iterations,
                                            project.options.standardize,
                                        )
                                    });
                                    widgets::card(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(crate::i18n::tr("Algorithm setup"))
                                                .size(15.5)
                                                .strong()
                                                .color(p.on_surface),
                                        );
                                        if let Some((weighting, tolerance, max_iter, standardize)) =
                                            options
                                        {
                                            egui::Grid::new("results_algorithm_setup")
                                                .striped(true)
                                                .spacing([18.0, 6.0])
                                                .show(ui, |ui| {
                                                    for (label, value) in [
                                                        (
                                                            "Weighting scheme".to_string(),
                                                            format!("{weighting:?}"),
                                                        ),
                                                        (
                                                            "Convergence tolerance".to_string(),
                                                            format!("{tolerance:e}"),
                                                        ),
                                                        (
                                                            "Max iterations".to_string(),
                                                            max_iter.to_string(),
                                                        ),
                                                        (
                                                            "Type of results".to_string(),
                                                            if standardize {
                                                                "Standardized".to_string()
                                                            } else {
                                                                "Unstandardized".to_string()
                                                            },
                                                        ),
                                                    ] {
                                                        ui.label(
                                                            RichText::new(label)
                                                                .size(12.0)
                                                                .color(p.on_surface_variant),
                                                        );
                                                        ui.label(
                                                            RichText::new(value)
                                                                .monospace()
                                                                .size(12.5)
                                                                .color(p.on_surface),
                                                        );
                                                        ui.end_row();
                                                    }
                                                });
                                        }
                                    });
                                }
                                Some(ReportTreeTarget::AlgorithmStop) => {
                                    let iterations = self
                                        .pls_result
                                        .as_ref()
                                        .map(|result| result.iterations)
                                        .or_else(|| {
                                            value
                                                .get("iterations")
                                                .and_then(|v| v.as_u64())
                                                .map(|v| v as usize)
                                        });
                                    let converged = self
                                        .pls_result
                                        .as_ref()
                                        .map(|result| result.converged)
                                        .or_else(|| {
                                            value
                                                .get("converged")
                                                .and_then(|v| v.as_bool())
                                        });
                                    widgets::card(p).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(crate::i18n::tr("Stop criteria"))
                                                .size(15.5)
                                                .strong()
                                                .color(p.on_surface),
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "Converged: {} ? Iterations: {} ? Execution log: completed.",
                                                converged
                                                    .map(|value| value.to_string())
                                                    .unwrap_or_else(|| "n/a".into()),
                                                iterations
                                                    .map(|value| value.to_string())
                                                    .unwrap_or_else(|| "n/a".into())
                                            ))
                                            .size(12.5)
                                            .color(p.on_surface_variant),
                                        );
                                    });
                                }
                                None => {}
                            });
                    },
                );
            });
        }
        if let Some(target) = choice {
            if let ReportTreeTarget::Section(index) = &target {
                self.results_section = *index;
            }
            self.results_target = Some(target);
        }
        if chart_export_svg.is_some() || copied.is_some() {
            if let Some(svg) = chart_export_svg {
                if let Some(dir) = self.project_output_dir() {
                    match std::fs::write(dir.join("chart.svg"), svg) {
                        Ok(()) => {
                            self.status = Some((
                                Tone::Success,
                                format!(
                                    "Exported chart SVG to {}",
                                    dir.join("chart.svg").display()
                                ),
                            ));
                        }
                        Err(error) => {
                            self.status =
                                Some((Tone::Error, format!("Could not export chart SVG: {error}")));
                        }
                    }
                } else {
                    self.status = Some((
                        Tone::Error,
                        "Save the project before exporting a chart.".into(),
                    ));
                }
            } else if copied.is_some() {
                self.status = Some((Tone::Success, "Copied to clipboard.".into()));
            }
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
            self.form.bootstrap_samples = kind.default_bootstrap_samples();
            self.form.max_iterations = kind.default_max_iterations();
            self.form.permutations = kind.default_permutations();
            self.form_error = None;
        }
        if run_clicked {
            let form = self.form.clone();
            if matches!(
                form.kind,
                AnalysisKind::Pls
                    | AnalysisKind::Bootstrap
                    | AnalysisKind::Ipma
                    | AnalysisKind::Predict
                    | AnalysisKind::Cvpat
            ) {
                self.open_calculation_dialog(form);
            } else if let Some(file) = self.run_form(&form) {
                self.results_file = file;
                self.results_section = 0;
                self.results_target = None;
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
                    field_group(ui, |ui| {
                        field_label(ui, p, crate::i18n::tr("Confidence interval method"));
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
                                    form.confidence_method == method,
                                )
                                .clicked()
                                {
                                    form.confidence_method = method;
                                }
                            }
                        });
                        ui.checkbox(
                            &mut form.two_sided,
                            RichText::new(crate::i18n::tr("Two-sided significance test"))
                                .size(12.5)
                                .color(p.on_surface),
                        );
                    });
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
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "predict_prediction_type",
                            crate::i18n::tr("Prediction type"),
                            &mut form.prediction_type,
                            &[
                                PredictionType::EarliestAntecedents,
                                PredictionType::DirectAntecedents,
                            ],
                            |value| crate::i18n::tr(value.label()).to_string(),
                        );
                    });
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
                ui.add_space(6.0);
                field_label(ui, p, crate::i18n::tr("Indicator scales (editable)"));
                let mut adjust_scales = false;
                let mut scales_changed = false;
                if let (Some(project), Some(dataset)) =
                    (self.project.as_mut(), self.dataset.as_ref())
                {
                    scales_changed = ipma_indicator_scale_editor(ui, p, project, dataset);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(crate::i18n::tr(
                                "Edit Scale min/max here to persist per-indicator IPMA thresholds in the project; Reset falls back to observed ranges.",
                            ))
                            .size(11.5)
                            .color(p.on_surface_variant),
                        );
                        if outlined_button(ui, p, crate::i18n::tr("Adjust scales in Data setup…"))
                            .clicked()
                        {
                            adjust_scales = true;
                        }
                    });
                }
                if scales_changed {
                    self.mark_dirty();
                }
                if adjust_scales {
                    self.open_current_data_setup();
                }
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
                    number_field(ui, p, "Search depth", &mut form.pos_search_depth, 1, 100000);
                    number_field_u64(ui, p, "Seed", &mut form.seed);
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "pos_initial_separation",
                            crate::i18n::tr("Initial separation"),
                            &mut form.pos_initial_separation,
                            &[
                                PosInitialSeparation::RandomAssignment,
                                PosInitialSeparation::Fimix,
                            ],
                            |value| match value {
                                PosInitialSeparation::RandomAssignment => {
                                    crate::i18n::tr("Random assignment").to_string()
                                }
                                PosInitialSeparation::Fimix => {
                                    crate::i18n::tr("FIMIX segmentation").to_string()
                                }
                            },
                        );
                    });
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "pos_criterion",
                            crate::i18n::tr("Optimization criterion"),
                            &mut form.pos_criterion,
                            &[
                                PosCriterion::SumOfRSquares,
                                PosCriterion::TargetConstructRSquare,
                                PosCriterion::WeightedRSquares,
                                PosCriterion::TargetConstructWeightedRSquare,
                            ],
                            |value| crate::i18n::tr(value.label()).to_string(),
                        );
                    });
                    if form.pos_criterion.needs_target() {
                        field_group(ui, |ui| {
                            widgets::labeled_combo(
                                ui,
                                p,
                                "pos_target_construct",
                                crate::i18n::tr("Target construct"),
                                &mut form.pos_target_construct,
                                constructs,
                                |s| s.clone(),
                            );
                        });
                    }
                });
                ui.checkbox(
                    &mut form.pos_pre_segmentation,
                    RichText::new(crate::i18n::tr("Use pre-segmentation in the first round"))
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
                    field_group(ui, |ui| {
                        widgets::labeled_combo(
                            ui,
                            p,
                            "process_confidence_method",
                            crate::i18n::tr("Confidence interval method"),
                            &mut form.confidence_method,
                            &[
                                pls_core::resample::ConfidenceMethod::Percentile,
                                pls_core::resample::ConfidenceMethod::BiasCorrected,
                                pls_core::resample::ConfidenceMethod::Bca,
                                pls_core::resample::ConfidenceMethod::Studentized,
                            ],
                            |value| value.label().to_string(),
                        );
                    });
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
                    number_field(
                        ui,
                        p,
                        "Bottleneck table steps",
                        &mut form.nca_bottleneck_steps,
                        1,
                        100,
                    );
                    number_field(ui, p, "Ceiling search steps", &mut form.nca_steps, 10, 1000);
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

/// Editable per-indicator IPMA scale table backed by
/// `Project.indicator_settings`. Returns true when the user changed a value.
pub(crate) fn ipma_indicator_scale_editor(
    ui: &mut Ui,
    p: &Palette,
    project: &mut Project,
    dataset: &Dataset,
) -> bool {
    let mut rows: Vec<(String, Option<f64>, Option<f64>)> = Vec::new();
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
            rows.push((
                indicator.clone(),
                values.iter().copied().reduce(f64::min),
                values.iter().copied().reduce(f64::max),
            ));
        }
    }
    let mut changed = false;
    egui::Grid::new("ipma_scale_grid")
        .striped(true)
        .spacing([12.0, 5.0])
        .show(ui, |ui| {
            for header in [
                "Name",
                "Scale min",
                "Scale max",
                "Observed min",
                "Observed max",
                "",
            ] {
                ui.label(
                    RichText::new(crate::i18n::tr(header))
                        .size(11.5)
                        .strong()
                        .color(p.on_surface_variant),
                );
            }
            ui.end_row();
            for (indicator, observed_min, observed_max) in &rows {
                let entry = project
                    .indicator_settings
                    .entry(indicator.clone())
                    .or_insert_with(|| {
                        pls_io::formats::IndicatorSettings::new(
                            pls_io::formats::ScaleType::Metric,
                            None,
                            None,
                        )
                    });
                ui.label(RichText::new(indicator).size(12.0).color(p.on_surface));
                let mut min = entry.scale_min.or(*observed_min).unwrap_or(1.0);
                let mut max = entry.scale_max.or(*observed_max).unwrap_or(5.0);
                if ui
                    .add(egui::DragValue::new(&mut min).speed(0.1).max_decimals(3))
                    .changed()
                {
                    entry.scale_min = Some(min);
                    changed = true;
                }
                if ui
                    .add(egui::DragValue::new(&mut max).speed(0.1).max_decimals(3))
                    .changed()
                {
                    entry.scale_max = Some(max);
                    changed = true;
                }
                let format_opt = |value: Option<f64>| {
                    value
                        .map(|value| format!("{value:.3}"))
                        .unwrap_or_else(|| "n/a".into())
                };
                ui.label(
                    RichText::new(format_opt(*observed_min))
                        .monospace()
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
                ui.label(
                    RichText::new(format_opt(*observed_max))
                        .monospace()
                        .size(11.5)
                        .color(p.on_surface_variant),
                );
                if (entry.scale_min.is_some() || entry.scale_max.is_some())
                    && outlined_button(ui, p, crate::i18n::tr("Reset")).clicked()
                {
                    entry.scale_min = None;
                    entry.scale_max = None;
                    changed = true;
                }
                ui.end_row();
            }
        });
    changed
}

fn ipma_overlay_from_value(value: &Value) -> canvas::CanvasOverlay {
    let mut overlay = canvas::CanvasOverlay::default();
    if let Some(weights) = value.get("outer_weights").and_then(|v| v.as_array()) {
        for item in weights {
            let construct = item
                .get("construct")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let indicator = item
                .get("indicator")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(rescaled) = item.get("rescaled_weight").and_then(|v| v.as_f64()) {
                overlay
                    .indicator_weights
                    .insert((construct, indicator), rescaled);
            }
        }
    }
    if let Some(points) = value.get("points").and_then(|v| v.as_array()) {
        for point in points {
            if let (Some(construct), Some(performance)) = (
                point.get("construct").and_then(|v| v.as_str()),
                point.get("performance").and_then(|v| v.as_f64()),
            ) {
                overlay
                    .lv_performance
                    .insert(construct.to_string(), performance);
            }
        }
    }
    if let (Some(target), Some(performance)) = (
        value.get("target").and_then(|v| v.as_str()),
        value.get("target_performance").and_then(|v| v.as_f64()),
    ) {
        overlay
            .lv_performance
            .insert(target.to_string(), performance);
    }
    overlay
}

#[cfg(test)]
mod tests {
    use super::*;
    use pls_io::report::ThresholdTone;
    use std::path::PathBuf;

    fn example_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("examples")
            .join("corporate_reputation")
    }

    fn section<'a>(sections: &'a [ReportSection], title: &str) -> &'a ReportSection {
        sections
            .iter()
            .find(|section| section.title == title)
            .unwrap_or_else(|| panic!("missing section {title}"))
    }

    fn indicator_dataset() -> Dataset {
        let rows = vec![
            vec![1.0, 2.0, 3.0, 4.0],
            vec![2.0, 2.0, 4.0, 4.0],
            vec![3.0, 4.0, 2.0, 4.0],
            vec![4.0, 3.0, 3.0, 5.0],
            vec![5.0, 5.0, 4.0, 3.0],
        ];
        Dataset::new(
            vec!["x1".into(), "x2".into(), "x3".into(), "x4".into()],
            rows,
        )
        .unwrap()
    }

    fn empty_model_project() -> Project {
        Project::new(
            "indicator-first fixture",
            "data.csv",
            pls_core::model::ModelSpec {
                name: "fixture model".into(),
                constructs: Vec::new(),
                paths: Vec::new(),
            },
        )
    }

    #[test]
    fn indicator_first_selection_duplicate_single_and_drag_state() {
        let dataset = indicator_dataset();
        let mut project = empty_model_project();

        // Select x1, x2 and create construct A.
        let selected: std::collections::BTreeSet<String> =
            ["x1", "x2"].iter().map(|name| name.to_string()).collect();
        let draft = validate_construct_from_selection(&project, &dataset, "A", &selected).unwrap();
        assert_eq!(draft.name, "A");
        assert_eq!(draft.indicators, vec!["x1", "x2"]);
        assert_eq!(draft.position, [160.0, 130.0]);
        commit_construct_draft(&mut project, draft);
        assert_eq!(project.model.constructs.len(), 1);
        let construct_a = &project.model.constructs[0];
        assert_eq!(construct_a.name, "A");
        assert_eq!(construct_a.indicators, vec!["x1", "x2"]);
        assert_eq!(construct_a.mode, Mode::A);
        assert_eq!(project.layout.get("A"), Some(&[160.0, 130.0]));

        // Duplicate indicator across constructs is rejected with a clear message.
        let duplicate_selection: std::collections::BTreeSet<String> =
            ["x2", "x3"].iter().map(|name| name.to_string()).collect();
        let error =
            validate_construct_from_selection(&project, &dataset, "B", &duplicate_selection)
                .unwrap_err();
        assert!(
            error.contains("x2") && error.contains("already used by construct A"),
            "unexpected duplicate error: {error}"
        );
        assert_eq!(project.model.constructs.len(), 1);

        // Duplicate construct names are rejected too.
        let fresh_selection: std::collections::BTreeSet<String> =
            ["x3", "x4"].iter().map(|name| name.to_string()).collect();
        let name_error =
            validate_construct_from_selection(&project, &dataset, "A", &fresh_selection)
                .unwrap_err();
        assert!(name_error.contains("already exists"), "{name_error}");

        // Single-indicator construct is allowed.
        let single_selection: std::collections::BTreeSet<String> =
            ["x4"].iter().map(|name| name.to_string()).collect();
        let single_draft =
            validate_construct_from_selection(&project, &dataset, "B", &single_selection).unwrap();
        assert_eq!(single_draft.indicators, vec!["x4"]);
        assert_eq!(single_draft.position, [400.0, 130.0]);
        commit_construct_draft(&mut project, single_draft);
        let construct_b = project
            .model
            .constructs
            .iter()
            .find(|construct| construct.name == "B")
            .unwrap();
        assert_eq!(construct_b.indicators, vec!["x4"]);
        assert_eq!(construct_b.mode, Mode::A);
        assert_eq!(project.layout.get("B"), Some(&[400.0, 130.0]));

        // Dragging a free indicator creates a single-indicator Mode A construct
        // at the drop position; dragging an already-used one is rejected.
        let mut drag_project = empty_model_project();
        let drag_draft =
            validate_dragged_construct(&drag_project, &dataset, "x1", [123.5, 42.0]).unwrap();
        assert_eq!(drag_draft.name, "X");
        assert_eq!(drag_draft.indicators, vec!["x1"]);
        assert_eq!(drag_draft.position, [123.5, 42.0]);
        commit_construct_draft(&mut drag_project, drag_draft);
        assert_eq!(drag_project.model.constructs[0].indicators, vec!["x1"]);
        assert_eq!(drag_project.model.constructs[0].mode, Mode::A);
        assert_eq!(drag_project.layout.get("X"), Some(&[123.5, 42.0]));
        let drag_error =
            validate_dragged_construct(&drag_project, &dataset, "x1", [300.0, 300.0]).unwrap_err();
        assert!(drag_error.contains("already used by construct X"));

        // Adding selected indicators to the selected construct appends them,
        // and rejects duplicates (including indicators already in the target).
        let add_selection: std::collections::BTreeSet<String> =
            ["x3"].iter().map(|name| name.to_string()).collect();
        let add_draft = validate_add_indicators(&project, &dataset, "A", &add_selection).unwrap();
        commit_add_indicators(&mut project, add_draft);
        let construct_a = project
            .model
            .constructs
            .iter()
            .find(|construct| construct.name == "A")
            .unwrap();
        assert_eq!(construct_a.indicators, vec!["x1", "x2", "x3"]);
        let same_target =
            validate_add_indicators(&project, &dataset, "A", &add_selection).unwrap_err();
        assert!(same_target.contains("already used by construct A"));
        let cross_selection: std::collections::BTreeSet<String> =
            ["x3", "x4"].iter().map(|name| name.to_string()).collect();
        let add_error =
            validate_add_indicators(&project, &dataset, "B", &cross_selection).unwrap_err();
        assert!(
            add_error.contains("already used by construct A"),
            "{add_error}"
        );
        assert_eq!(
            project
                .model
                .constructs
                .iter()
                .find(|construct| construct.name == "B")
                .unwrap()
                .indicators,
            vec!["x4"]
        );
    }

    #[test]
    fn keyboard_enter_in_construct_name_field_submits_and_creates_construct() {
        use egui::{Event, Key, Modifiers, RawInput};

        let ctx = egui::Context::default();
        let field_id = egui::Id::unique("indicator_construct_name_field");
        let mut name = String::new();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 240.0));

        let run_frame = |ctx: &egui::Context, input: RawInput, name: &mut String| -> bool {
            let mut submitted = false;
            let mut output = ctx.run_ui(input, |ui| {
                if indicator_construct_name_field(ui, name) {
                    submitted = true;
                }
            });
            output.textures_delta.clear();
            submitted
        };

        // First frame creates the field in egui memory.
        assert!(!run_frame(
            &ctx,
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            &mut name,
        ));
        ctx.memory_mut(|memory| memory.request_focus(field_id));

        let submitted = run_frame(
            &ctx,
            RawInput {
                screen_rect: Some(screen),
                events: vec![
                    Event::Text("A".to_string()),
                    Event::Key {
                        key: Key::Enter,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            &mut name,
        );
        assert!(submitted, "Enter in the focused name field must submit");
        assert_eq!(name, "A");

        // The same submit path creates the construct from selected indicators.
        let dataset = indicator_dataset();
        let mut project = empty_model_project();
        let selected: std::collections::BTreeSet<String> =
            ["x1", "x2"].iter().map(|item| item.to_string()).collect();
        let draft =
            validate_construct_from_selection(&project, &dataset, &name, &selected).unwrap();
        commit_construct_draft(&mut project, draft);
        let created = &project.model.constructs[0];
        assert_eq!(created.name, "A");
        assert_eq!(created.indicators, vec!["x1", "x2"]);
        assert_eq!(created.mode, Mode::A);
        assert!(project.layout.contains_key("A"));
    }

    #[test]
    fn results_and_report_golden_sections_expose_vif_and_f2_with_tones() {
        let dir = example_dir();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("results.json")).unwrap())
                .unwrap();
        let result: pls_core::algorithm::PlsResult = serde_json::from_value(value.clone()).unwrap();

        let results_sections =
            results_sections_for("results.json", "PLS-SEM results", &value, Some(&result));
        let report_sections = crate::analysis::collect_report_sections(&dir, "Report");

        for sections in [&results_sections, &report_sections] {
            let inner = section(sections, "Collinearity statistics (VIF) - Inner model");
            assert_eq!(
                inner.headers,
                vec!["Predictor", "Endogenous construct", "VIF"]
            );
            assert!(inner.rows.contains(&vec![
                "COMP".to_string(),
                "CUSA".to_string(),
                "1.713".to_string()
            ]));
            assert!(inner.rows.contains(&vec![
                "CUSA".to_string(),
                "CUSL".to_string(),
                "1.418".to_string()
            ]));
            let inner_row = inner
                .rows
                .iter()
                .position(|row| {
                    row == &vec!["CUSA".to_string(), "CUSL".to_string(), "1.418".to_string()]
                })
                .unwrap();
            assert_eq!(inner.tone(inner_row, 2), Some(ThresholdTone::Good));

            let outer = section(sections, "Collinearity statistics (VIF) - Outer model");
            assert_eq!(outer.headers, vec!["Construct", "Indicator", "VIF"]);
            assert!(outer.rows.contains(&vec![
                "COMP".to_string(),
                "comp_1".to_string(),
                "1.397".to_string()
            ]));
            assert!(outer.rows.contains(&vec![
                "LIKE".to_string(),
                "like_2".to_string(),
                "2.000".to_string()
            ]));
            assert!(outer.rows.contains(&vec![
                "CUSA".to_string(),
                "cusa".to_string(),
                "1.000".to_string()
            ]));
            let outer_row = outer
                .rows
                .iter()
                .position(|row| row[0] == "COMP" && row[1] == "comp_1")
                .unwrap();
            assert_eq!(outer.tone(outer_row, 2), Some(ThresholdTone::Good));

            let f2 = section(sections, "f-square");
            assert_eq!(f2.headers, vec!["Predictor", "Endogenous construct", "f²"]);
            let expected_f2 = [
                ("COMP", "CUSA", "0.022", Some(ThresholdTone::Attention)),
                ("LIKE", "CUSA", "0.149", Some(ThresholdTone::Attention)),
                ("COMP", "CUSL", "0.000", Some(ThresholdTone::Poor)),
                ("LIKE", "CUSL", "0.136", Some(ThresholdTone::Attention)),
                ("CUSA", "CUSL", "0.410", Some(ThresholdTone::Good)),
            ];
            for (from, to, value, tone) in expected_f2 {
                let row = f2
                    .rows
                    .iter()
                    .position(|row| row[0] == from && row[1] == to)
                    .unwrap_or_else(|| panic!("missing f-square row {from} -> {to}"));
                assert_eq!(f2.rows[row][2], value, "{from} -> {to}");
                assert_eq!(f2.tone(row, 2), tone, "{from} -> {to}");
            }
        }
    }

    #[test]
    fn graphical_layout_places_each_indicator_around_leveled_constructs() {
        let constructs = vec![
            ConstructSpec {
                name: "A".into(),
                indicators: vec!["x1".into(), "x2".into(), "x3".into()],
                mode: Mode::A,
            },
            ConstructSpec {
                name: "B".into(),
                indicators: vec!["y1".into(), "y2".into()],
                mode: Mode::A,
            },
        ];
        let paths = vec![PathSpec {
            from: "A".into(),
            to: "B".into(),
        }];
        let (centers, indicators, size) = graphical_layout(&constructs, &paths);
        assert_eq!(centers.len(), 2);
        assert!(centers[1].x > centers[0].x, "B should be right of A");
        assert_eq!(indicators.len(), 2);
        assert_eq!(indicators[0].len(), 3);
        assert_eq!(indicators[1].len(), 2);
        for (construct_index, positions) in indicators.iter().enumerate() {
            for position in positions {
                assert!(
                    (*position - centers[construct_index]).length() > 60.0,
                    "indicator node must sit outside the construct circle"
                );
                assert!(position.x >= 0.0 && position.y >= 0.0);
            }
        }
        assert!(size.x >= centers[1].x);
        assert!(size.y >= centers[0].y);
    }

    #[test]
    fn active_chart_svg_renders_ipma_predict_and_cvpat() {
        let ipma = serde_json::json!({
            "target": "CUSL",
            "points": [{"construct": "CUSA", "importance": 0.4, "performance": 60.0}],
            "indicators": [{"construct": "CUSA", "indicator": "cusa", "importance": 0.4, "performance": 55.0}]
        });
        let svg = active_chart_svg("ipma.json", &ipma).unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Importance-performance map"));
        assert!(svg.contains("CUSA"));
        assert!(svg.contains("<circle"));
        assert!(svg.contains("<title>CUSA / cusa</title>"));

        let predict = serde_json::json!({
            "folds": 10, "repetitions": 10,
            "indicators": [{"construct": "B", "indicator": "y1", "rmse": 0.4, "lm_rmse": 0.5, "mape": 12.0, "lm_mape": 14.0}]
        });
        let svg = active_chart_svg("predict.json", &predict).unwrap();
        assert!(svg.contains("PLSpredict RMSE: PLS-SEM vs LM"));
        assert!(svg.contains("PLSpredict MAPE: PLS-SEM vs LM"));
        assert!(svg.contains("y1"));
        assert!(svg.contains("PLS-SEM RMSE"));
        assert!(svg.contains("PLS-SEM MAPE"));

        let cvpat = serde_json::json!({
            "model_loss": 0.2, "benchmark_loss": 0.25,
            "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}]
        });
        let svg = active_chart_svg("cvpat.json", &cvpat).unwrap();
        assert!(svg.contains("CVPAT loss: PLS-SEM vs LM"));
        assert!(svg.contains(">B<"));
    }
}

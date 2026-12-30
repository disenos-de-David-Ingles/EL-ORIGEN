use serde::{Deserialize, Serialize};
mod cad;
mod canvas;
mod editor;
mod panels;
mod projection;
mod render;
#[cfg(test)]
mod tests;
pub(crate) use editor::Scene;
use editor::*;
use egui::{
    vec2, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Layout, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, Ui,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkspaceMode {
    #[default]
    Troqueles,
    Diseno,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesignTool {
    #[default]
    Select,
    DirectSelect,
    Pen,
    Curvature,
    Text,
    Line,
    Rect,
    Ellipse,
    Brush,
    Pencil,
    Eraser,
    Rotate,
    Scale,
    Gradient,
    Eyedropper,
    Hand,
    Zoom,
    Artboard,
}

impl DesignTool {
    pub const ALL: [Self; 18] = [
        Self::Select,
        Self::DirectSelect,
        Self::Pen,
        Self::Curvature,
        Self::Text,
        Self::Line,
        Self::Rect,
        Self::Ellipse,
        Self::Brush,
        Self::Pencil,
        Self::Eraser,
        Self::Rotate,
        Self::Scale,
        Self::Gradient,
        Self::Eyedropper,
        Self::Hand,
        Self::Zoom,
        Self::Artboard,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Selección (V)",
            Self::DirectSelect => "Selección directa (A)",
            Self::Pen => "Pluma (P)",
            Self::Curvature => "Curvatura (Shift+~)",
            Self::Text => "Texto (T)",
            Self::Line => "Segmento de línea (\\)",
            Self::Rect => "Rectángulo (M)",
            Self::Ellipse => "Elipse (L)",
            Self::Brush => "Pincel (B)",
            Self::Pencil => "Lápiz (N)",
            Self::Eraser => "Borrador (Shift+E)",
            Self::Rotate => "Rotar (R)",
            Self::Scale => "Escalar (S)",
            Self::Gradient => "Degradado (G)",
            Self::Eyedropper => "Cuentagotas (I)",
            Self::Hand => "Mano (H)",
            Self::Zoom => "Zoom (Z)",
            Self::Artboard => "Mesa de trabajo (Shift+O)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaintTarget {
    #[default]
    Fill,
    Stroke,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaintKind {
    #[default]
    Solid,
    Gradient,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwatchView {
    #[default]
    Grid,
    List,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    SoftLight,
    Difference,
}

impl BlendMode {
    pub const ALL: [Self; 8] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::Darken,
        Self::Lighten,
        Self::SoftLight,
        Self::Difference,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Multiply => "Multiplicar",
            Self::Screen => "Trama",
            Self::Overlay => "Superponer",
            Self::Darken => "Oscurecer",
            Self::Lighten => "Aclarar",
            Self::SoftLight => "Luz suave",
            Self::Difference => "Diferencia",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
    Freeform,
}

impl GradientKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Linear => "Lineal",
            Self::Radial => "Radial",
            Self::Freeform => "Forma libre",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageMapKind {
    #[default]
    None,
    Rectangle,
    Polygon,
}

impl ImageMapKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Ninguno",
            Self::Rectangle => "Rectángulo",
            Self::Polygon => "Polígono",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GradientStop {
    pub y: f32,
    pub position: f32, // 0.0..=1.0
    pub color: Color32,
    pub opacity: f32, // 0.0..=100.0
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DesignLayer {
    pub id: u64,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub accent: Color32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SwatchItem {
    pub name: String,
    pub color: Option<Color32>, // None = sin relleno/trazo
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Style {
    pub fill_kind: PaintKind,
    pub stroke_kind: PaintKind,
    pub fill_color: Color32,
    pub stroke_color: Color32,
    pub stroke_width_mm: f32,
    pub fill_visible: bool,
    pub stroke_visible: bool,
    pub overprint_fill: bool,
    pub overprint_stroke: bool,
    pub image_map: ImageMapKind,
    pub attr_url: String,
    pub attr_note: String,
    pub blend_mode: BlendMode,
    pub opacity_pct: f32,
    pub mask_clip: bool,
    pub mask_invert: bool,
    pub gradient_kind: GradientKind,
    pub gradient_angle_deg: f32,
    pub gradient_aspect_pct: f32,
    pub gradient_stops: Vec<GradientStop>,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            fill_kind: PaintKind::Solid,
            stroke_kind: PaintKind::Solid,
            fill_color: Color32::WHITE,
            stroke_color: Color32::from_rgb(0x1e, 0x1e, 0x1e),
            stroke_width_mm: 0.35,
            fill_visible: true,
            stroke_visible: true,
            overprint_fill: false,
            overprint_stroke: false,
            image_map: ImageMapKind::None,
            attr_url: String::new(),
            attr_note: String::new(),
            blend_mode: BlendMode::Normal,
            opacity_pct: 100.0,
            mask_clip: true,
            mask_invert: false,
            gradient_kind: GradientKind::Linear,
            gradient_angle_deg: 0.0,
            gradient_aspect_pct: 100.0,
            gradient_stops: vec![
                GradientStop {
                    y: 0.5,
                    position: 0.0,
                    color: Color32::WHITE,
                    opacity: 100.0,
                },
                GradientStop {
                    y: 0.5,
                    position: 1.0,
                    color: Color32::BLACK,
                    opacity: 100.0,
                },
            ],
        }
    }
}
impl Style {
    // Apply only edited properties to a mixed selection.
    fn patch(&self, before: &Self, dest: &mut Self) {
        macro_rules! copy_changes {
            ($($field:ident),*) => {
                $(if self.$field != before.$field { dest.$field.clone_from(&self.$field); })*
            };
        }
        copy_changes!(
            stroke_width_mm,
            fill_visible,
            stroke_visible,
            overprint_fill,
            overprint_stroke,
            image_map,
            attr_url,
            attr_note,
            blend_mode,
            opacity_pct,
            mask_clip,
            mask_invert,
            gradient_kind,
            gradient_angle_deg,
            gradient_aspect_pct,
            gradient_stops
        );
        if self.fill_kind != before.fill_kind || self.fill_color != before.fill_color {
            dest.fill_color = self.fill_color;
            dest.fill_kind = self.fill_kind;
        }
        if self.stroke_kind != before.stroke_kind || self.stroke_color != before.stroke_color {
            dest.stroke_color = self.stroke_color;
            dest.stroke_kind = self.stroke_kind;
        }
    }
}
pub struct DesignUiState {
    style: Style,
    edit: Editor,
    pub active_tool: DesignTool,
    pub paint_target: PaintTarget,

    // Collapsible sections
    pub open_swatches: bool,
    pub open_attributes: bool,
    pub open_appearance: bool,
    pub open_transparency: bool,
    pub open_layers: bool,
    pub open_gradient: bool,
    pub open_color: bool,

    // Swatches
    pub swatch_view: SwatchView,
    pub open_grays: bool,
    pub open_brights: bool,
    pub selected_custom_swatch: Option<usize>,

    // Layers
    pub layer_search: String,
    pub selected_layer_id: u64,

    // Gradient
    pub editing_gradient: bool,
    pub selected_stop: usize,

    // Color panel (CMYK + Hex + HSV spectrum)
    pub cmyk: [f32; 4], // 0..100
    pub hsv: [f32; 3],  // h: 0..1, s: 0..1, v: 0..1
    pub hex_buf: String,
    pub recent_colors: Vec<Color32>,
}

impl Default for DesignUiState {
    fn default() -> Self {
        let mut s = Self {
            active_tool: DesignTool::Select,
            style: Style::default(),
            edit: Editor::default(),
            paint_target: PaintTarget::Fill,

            open_swatches: true,
            open_attributes: false,
            open_appearance: true,
            open_transparency: true,
            open_layers: true,
            open_gradient: true,
            open_color: true,

            swatch_view: SwatchView::Grid,
            open_grays: true,
            open_brights: true,
            selected_custom_swatch: None,

            layer_search: String::new(),
            selected_layer_id: 1,
            editing_gradient: false,
            selected_stop: 0,
            cmyk: [0.; 4],
            hsv: [0., 0., 1.],
            hex_buf: String::new(),
            recent_colors: vec![
                Color32::WHITE,
                Color32::BLACK,
                Color32::RED,
                Color32::BLUE,
                Color32::GREEN,
                Color32::YELLOW,
            ],
        };
        s.edit.panel = [true, true, true, true];
        s.edit.text = "Texto".into();
        s.edit.text_size = 12.;
        s.sync_color_controls_from_target();
        s
    }
}

impl DesignUiState {
    pub fn active_color(&self) -> Color32 {
        match self.paint_target {
            PaintTarget::Fill => self.style.fill_color,
            PaintTarget::Stroke => self.style.stroke_color,
        }
    }

    pub fn set_active_color(&mut self, color: Color32) {
        match self.paint_target {
            PaintTarget::Fill => {
                self.style.fill_color = color;
                self.style.fill_kind = PaintKind::Solid;
            }
            PaintTarget::Stroke => {
                self.style.stroke_color = color;
                self.style.stroke_kind = PaintKind::Solid;
            }
        }
        self.push_recent_color(color);
        self.sync_color_controls_from_target();
    }

    pub fn set_active_paint_kind(&mut self, kind: PaintKind) {
        match self.paint_target {
            PaintTarget::Fill => self.style.fill_kind = kind,
            PaintTarget::Stroke => self.style.stroke_kind = kind,
        }
    }

    pub fn swap_fill_and_stroke(&mut self) {
        std::mem::swap(&mut self.style.fill_color, &mut self.style.stroke_color);
        std::mem::swap(&mut self.style.fill_kind, &mut self.style.stroke_kind);
        self.sync_color_controls_from_target();
    }

    pub fn reset_default_colors(&mut self) {
        self.style.fill_color = Color32::WHITE;
        self.style.stroke_color = Color32::BLACK;
        self.style.fill_kind = PaintKind::Solid;
        self.style.stroke_kind = PaintKind::Solid;
        self.sync_color_controls_from_target();
    }

    pub fn select_paint_target(&mut self, target: PaintTarget) {
        if self.paint_target != target {
            self.paint_target = target;
            self.sync_color_controls_from_target();
        }
    }

    pub fn push_recent_color(&mut self, color: Color32) {
        self.recent_colors.retain(|c| *c != color);
        self.recent_colors.insert(0, color);
        self.recent_colors.truncate(12);
    }

    pub fn sync_color_controls_from_target(&mut self) {
        let c = self.active_color();
        self.cmyk = rgb_to_cmyk(c);
        self.hsv = rgb_to_hsv(c);
        self.hex_buf = format!("{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
    }

    pub fn add_layer(&mut self) {
        self.checkpoint();
        let id = self.edit.scene.next_layer_id;
        self.edit.scene.next_layer_id += 1;
        let accents = [
            Color32::from_rgb(0x4f, 0x80, 0xff),
            Color32::from_rgb(0xf4, 0x3f, 0x5e),
            Color32::from_rgb(0x10, 0xb9, 0x81),
            Color32::from_rgb(0xf5, 0x9e, 0x0b),
            Color32::from_rgb(0xa8, 0x55, 0xf7),
            Color32::from_rgb(0x06, 0xb6, 0xd4),
        ];
        let accent = accents[((id - 1) as usize) % accents.len()];
        self.edit.selected.clear();
        self.edit.scene.layers.insert(
            0,
            DesignLayer {
                id,
                name: format!("Capa {id}"),
                visible: true,
                locked: false,
                accent,
            },
        );
        self.selected_layer_id = id;
    }

    pub fn duplicate_selected_layer(&mut self) {
        let Some(pos) = self
            .edit
            .scene
            .layers
            .iter()
            .position(|l| l.id == self.selected_layer_id)
        else {
            return;
        };
        self.checkpoint();
        let src = self.edit.scene.layers[pos].clone();
        let id = self.edit.scene.next_layer_id;
        self.edit.scene.next_layer_id += 1;
        self.copy_layer(src.id, id);
        self.edit.scene.layers.insert(
            pos,
            DesignLayer {
                id,
                name: format!("{} copia", src.name),
                visible: src.visible,
                locked: src.locked,
                accent: src.accent,
            },
        );
        self.selected_layer_id = id;
    }

    pub fn delete_selected_layer(&mut self) {
        if self.edit.scene.layers.len() <= 1 {
            return;
        }
        if let Some(pos) = self
            .edit
            .scene
            .layers
            .iter()
            .position(|l| l.id == self.selected_layer_id)
        {
            self.checkpoint();
            self.edit
                .scene
                .items
                .retain(|i| i.layer != self.selected_layer_id);
            self.edit.selected.clear();
            self.edit.scene.layers.remove(pos);
            let next_idx = pos.min(self.edit.scene.layers.len() - 1);
            self.selected_layer_id = self.edit.scene.layers[next_idx].id;
        }
    }

    pub fn reverse_gradient_stops(&mut self) {
        for stop in &mut self.style.gradient_stops {
            stop.position = (1.0 - stop.position).clamp(0.0, 1.0);
        }
        self.style
            .gradient_stops
            .sort_by(|a, b| a.position.total_cmp(&b.position));
    }

    pub fn add_gradient_stop(&mut self) {
        if self.style.gradient_stops.len() >= 4096 {
            return;
        }
        self.style
            .gradient_stops
            .sort_by(|a, b| a.position.total_cmp(&b.position));
        let pos = self
            .style
            .gradient_stops
            .windows(2)
            .max_by(|a, b| {
                (a[1].position - a[0].position).total_cmp(&(b[1].position - b[0].position))
            })
            .map_or(0.5, |pair| 0.5 * (pair[0].position + pair[1].position));
        let c = sample_gradient(&self.style.gradient_stops, pos);
        let [red, green, blue, alpha] = c.to_srgba_unmultiplied();
        let color = Color32::from_rgb(red, green, blue);
        self.style.gradient_stops.push(GradientStop {
            y: 0.5,
            position: pos,
            color,
            opacity: alpha as f32 * 100.0 / 255.0,
        });
        self.style
            .gradient_stops
            .sort_by(|a, b| a.position.total_cmp(&b.position));
        self.selected_stop = self
            .style
            .gradient_stops
            .iter()
            .position(|s| (s.position - pos).abs() < 1e-4)
            .unwrap_or(0);
    }

    pub fn remove_selected_gradient_stop(&mut self) {
        if self.style.gradient_stops.len() <= 2 {
            return;
        }
        let idx = self.selected_stop.min(self.style.gradient_stops.len() - 1);
        self.style.gradient_stops.remove(idx);
        self.selected_stop = idx.min(self.style.gradient_stops.len() - 1);
    }
}

struct Palette {
    panel_bg: Color32,
    section_bg: Color32,
    header_bg: Color32,
    border: Color32,
    btn_bg: Color32,
    btn_hover: Color32,
    accent: Color32,
    accent_fill: Color32,
    text: Color32,
    muted: Color32,
}

impl Palette {
    fn for_theme(light: bool) -> Self {
        if light {
            Self {
                panel_bg: Color32::from_rgb(0xf4, 0xf6, 0xfa),
                section_bg: Color32::from_rgb(0xff, 0xff, 0xff),
                header_bg: Color32::from_rgb(0xe8, 0xec, 0xf3),
                border: Color32::from_rgb(0xc8, 0xd2, 0xe0),
                btn_bg: Color32::from_rgb(0xeb, 0xef, 0xf5),
                btn_hover: Color32::from_rgb(0xdc, 0xe4, 0xf0),
                accent: Color32::from_rgb(0x02, 0x84, 0xc7),
                accent_fill: Color32::from_rgba_unmultiplied(0x02, 0x84, 0xc7, 45),
                text: Color32::from_rgb(0x1e, 0x29, 0x3b),
                muted: Color32::from_rgb(0x64, 0x74, 0x8b),
            }
        } else {
            Self {
                panel_bg: Color32::from_rgb(0x16, 0x1b, 0x26),
                section_bg: Color32::from_rgb(0x1d, 0x23, 0x30),
                header_bg: Color32::from_rgb(0x25, 0x2c, 0x3b),
                border: Color32::from_rgb(0x2f, 0x38, 0x4b),
                btn_bg: Color32::from_rgb(0x26, 0x2e, 0x3e),
                btn_hover: Color32::from_rgb(0x33, 0x3e, 0x52),
                accent: Color32::from_rgb(0x38, 0xbd, 0xf8),
                accent_fill: Color32::from_rgba_unmultiplied(0x02, 0x84, 0xc7, 110),
                text: Color32::from_rgb(0xe2, 0xe8, 0xf0),
                muted: Color32::from_rgb(0x94, 0xa3, 0xb8),
            }
        }
    }
}

pub fn show_design_workspace(
    state: &mut DesignUiState,
    ctx: &egui::Context,
    light: bool,
    status: &mut String,
) {
    let pal = Palette::for_theme(light);
    let before = (!state.edit.selected.is_empty()
        && ctx.input(|i| !i.events.is_empty() || i.pointer.primary_down())
        || ctx.wants_keyboard_input())
    .then(|| state.style.clone());
    state.edit.selection_synced = false;
    let tool = state.active_tool;

    // 1. Far-left compact vertical vector tools strip (like Foto 2)
    egui::SidePanel::left("design_tools_strip")
        .resizable(false)
        .exact_width(68.0)
        .frame(
            egui::Frame::NONE
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .inner_margin(egui::Margin::symmetric(5, 8)),
        )
        .show(ctx, |ui| {
            show_tools_strip(state, ui, &pal, status);
        });

    // 2. Left docked panels column: Muestras, Atributos, Apariencia, Transparencia
    egui::SidePanel::left("design_left_panels")
        .resizable(true)
        .default_width(248.0)
        .min_width(218.0)
        .max_width(340.0)
        .frame(
            egui::Frame::NONE
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .inner_margin(egui::Margin::symmetric(6, 6)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("design_left_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    state.open_swatches =
                        section_card(ui, &pal, "Muestras", state.open_swatches, |ui| {
                            show_swatches_panel(state, ui, &pal, status);
                        });
                    state.geometry_panels(ui, &pal, status);
                    state.open_attributes =
                        section_card(ui, &pal, "Atributos", state.open_attributes, |ui| {
                            show_attributes_panel(state, ui, &pal);
                        });
                    state.open_appearance =
                        section_card(ui, &pal, "Apariencia", state.open_appearance, |ui| {
                            show_appearance_panel(state, ui, &pal, status);
                        });
                    state.open_transparency =
                        section_card(ui, &pal, "Transparencia", state.open_transparency, |ui| {
                            show_transparency_panel(state, ui, &pal, status);
                        });
                });
        });

    // 3. Right docked panels column: Capas, Degradado, Color
    egui::SidePanel::right("design_right_panels")
        .resizable(true)
        .default_width(268.0)
        .min_width(232.0)
        .max_width(360.0)
        .frame(
            egui::Frame::NONE
                .fill(pal.panel_bg)
                .stroke(Stroke::new(1.0_f32, pal.border))
                .inner_margin(egui::Margin::symmetric(6, 6)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("design_right_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    state.open_layers = section_card(ui, &pal, "Capas", state.open_layers, |ui| {
                        show_layers_panel(state, ui, &pal, status);
                    });
                    state.open_gradient =
                        section_card(ui, &pal, "Degradado", state.open_gradient, |ui| {
                            show_gradient_panel(state, ui, &pal, status);
                        });
                    state.open_color = section_card(ui, &pal, "Color", state.open_color, |ui| {
                        show_color_panel(state, ui, &pal, status);
                    });
                    state.resource_panels(ui, &pal, status);
                });
        });
    state.finish_panels(before, tool, ctx);
}

fn section_card(
    ui: &mut Ui,
    pal: &Palette,
    title: &str,
    mut open: bool,
    body: impl FnOnce(&mut Ui),
) -> bool {
    egui::Frame::NONE
        .fill(pal.section_bg)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(CornerRadius::same(5))
        .show(ui, |ui| {
            // Header bar
            let header_h = 24.0;
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), header_h), Sense::click());
            let hovered = resp.hovered();
            let p = ui.painter();
            p.rect_filled(
                rect,
                CornerRadius {
                    nw: 4,
                    ne: 4,
                    sw: if open { 0 } else { 4 },
                    se: if open { 0 } else { 4 },
                },
                if hovered {
                    pal.btn_hover
                } else {
                    pal.header_bg
                },
            );
            let chevron = if open { "▾" } else { "▸" };
            p.text(
                rect.left_center() + vec2(8.0, 0.0),
                Align2::LEFT_CENTER,
                format!("{chevron}  {title}"),
                FontId::proportional(11.5),
                pal.text,
            );
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                open = !open;
            }

            if open {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(8, 7))
                    .show(ui, body);
            }
        });
    open
}

fn show_tools_strip(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, status: &mut String) {
    egui::ScrollArea::vertical()
        .id_salt("design_tools_scroll")
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for pair in DesignTool::ALL.chunks(2) {
                ui.horizontal(|ui| {
                    for &tool in pair {
                        let active = state.active_tool == tool;
                        let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                        let hovered = resp.hovered();
                        let fill = if active {
                            pal.accent_fill
                        } else if hovered {
                            pal.btn_hover
                        } else {
                            Color32::TRANSPARENT
                        };
                        let border = if active {
                            Stroke::new(1.0_f32, pal.accent)
                        } else if hovered {
                            Stroke::new(1.0_f32, pal.border)
                        } else {
                            Stroke::NONE
                        };
                        let fg = if active { pal.accent } else { pal.text };
                        let p = ui.painter();
                        p.rect_filled(rect, 4.0, fill);
                        if border != Stroke::NONE {
                            p.rect_stroke(rect, 4.0, border, StrokeKind::Inside);
                        }
                        draw_design_tool_icon(p, rect.shrink(5.0), tool, fg);
                        if resp
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text(tool.label())
                            .clicked()
                        {
                            state.active_tool = tool;
                            state.editing_gradient = tool == DesignTool::Gradient;
                            *status = format!("Diseño · Herramienta: {}", tool.label());
                        }
                    }
                });
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            // Fill / Stroke overlapping widget
            draw_fill_stroke_widget(state, ui, pal, 42.0);

            ui.add_space(4.0);
            // Solid / Gradient / None mini-buttons
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let active_kind = match state.paint_target {
                    PaintTarget::Fill => state.style.fill_kind,
                    PaintTarget::Stroke => state.style.stroke_kind,
                };
                for (kind, tip) in [
                    (PaintKind::Solid, "Color sólido"),
                    (PaintKind::Gradient, "Degradado"),
                    (PaintKind::None, "Ninguno"),
                ] {
                    let is_sel = active_kind == kind;
                    let (r, resp) = ui.allocate_exact_size(vec2(17.0, 15.0), Sense::click());
                    let p = ui.painter();
                    match kind {
                        PaintKind::Solid => {
                            p.rect_filled(r.shrink(2.0), 2.0, state.active_color());
                        }
                        PaintKind::Gradient => {
                            draw_mini_gradient(p, r.shrink(2.0), &state.style.gradient_stops);
                        }
                        PaintKind::None => {
                            p.rect_filled(r.shrink(2.0), 2.0, Color32::WHITE);
                            p.line_segment(
                                [r.shrink(2.0).left_bottom(), r.shrink(2.0).right_top()],
                                Stroke::new(1.5_f32, Color32::from_rgb(0xe5, 0x39, 0x35)),
                            );
                        }
                    }
                    p.rect_stroke(
                        r,
                        2.0,
                        Stroke::new(1.0_f32, if is_sel { pal.accent } else { pal.border }),
                        StrokeKind::Inside,
                    );
                    if resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        state.set_active_paint_kind(kind);
                    }
                }
            });
        });
}

fn draw_fill_stroke_widget(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size + 12.0, size), Sense::hover());
    let box_sz = size * 0.56;
    let fill_rect = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(box_sz, box_sz));
    let stroke_rect = Rect::from_min_size(
        rect.min + vec2(box_sz * 0.55 + 2.0, box_sz * 0.55 + 2.0),
        vec2(box_sz, box_sz),
    );
    let swap_rect = Rect::from_min_size(
        Pos2::new(fill_rect.right() + 3.0, fill_rect.top()),
        vec2(13.0, 13.0),
    );
    let reset_rect = Rect::from_min_size(
        Pos2::new(fill_rect.left(), stroke_rect.bottom() - 12.0),
        vec2(13.0, 12.0),
    );

    let fill_resp = ui.interact(
        fill_rect,
        ui.make_persistent_id(("design_fill_box", size as u32)),
        Sense::click(),
    );
    let stroke_resp = ui.interact(
        stroke_rect,
        ui.make_persistent_id(("design_stroke_box", size as u32)),
        Sense::click(),
    );
    let swap_resp = ui.interact(
        swap_rect,
        ui.make_persistent_id(("design_swap_box", size as u32)),
        Sense::click(),
    );
    let reset_resp = ui.interact(
        reset_rect,
        ui.make_persistent_id(("design_reset_box", size as u32)),
        Sense::click(),
    );

    let p = ui.painter();
    let draw_stroke_box = |p: &egui::Painter| {
        let col = if state.style.stroke_kind == PaintKind::None {
            Color32::WHITE
        } else {
            state.style.stroke_color
        };
        p.rect_filled(stroke_rect, 2.0, col);
        p.rect_filled(stroke_rect.shrink(4.5), 1.0, pal.panel_bg);
        if state.style.stroke_kind == PaintKind::None {
            p.line_segment(
                [stroke_rect.left_bottom(), stroke_rect.right_top()],
                Stroke::new(1.5_f32, Color32::from_rgb(0xe5, 0x39, 0x35)),
            );
        }
        let border = if state.paint_target == PaintTarget::Stroke {
            pal.accent
        } else {
            pal.border
        };
        p.rect_stroke(
            stroke_rect,
            2.0,
            Stroke::new(1.2_f32, border),
            StrokeKind::Inside,
        );
    };
    let draw_fill_box = |p: &egui::Painter| {
        match state.style.fill_kind {
            PaintKind::Solid => {
                p.rect_filled(fill_rect, 2.0, state.style.fill_color);
            }
            PaintKind::Gradient => {
                draw_mini_gradient(p, fill_rect, &state.style.gradient_stops);
            }
            PaintKind::None => {
                p.rect_filled(fill_rect, 2.0, Color32::WHITE);
                p.line_segment(
                    [fill_rect.left_bottom(), fill_rect.right_top()],
                    Stroke::new(1.5_f32, Color32::from_rgb(0xe5, 0x39, 0x35)),
                );
            }
        }
        let border = if state.paint_target == PaintTarget::Fill {
            pal.accent
        } else {
            pal.border
        };
        p.rect_stroke(
            fill_rect,
            2.0,
            Stroke::new(1.2_f32, border),
            StrokeKind::Inside,
        );
    };

    if state.paint_target == PaintTarget::Fill {
        draw_stroke_box(p);
        draw_fill_box(p);
    } else {
        draw_fill_box(p);
        draw_stroke_box(p);
    }

    // Swap icon
    p.text(
        swap_rect.center(),
        Align2::CENTER_CENTER,
        "⇄",
        FontId::proportional(11.0),
        if swap_resp.hovered() {
            pal.accent
        } else {
            pal.muted
        },
    );

    // Default B/W icon
    let r1 = Rect::from_min_size(reset_rect.min + vec2(4.0, 3.0), vec2(7.0, 7.0));
    let r2 = Rect::from_min_size(reset_rect.min, vec2(7.0, 7.0));
    p.rect_filled(r1, 1.0, Color32::BLACK);
    p.rect_filled(r2, 1.0, Color32::WHITE);
    p.rect_stroke(
        r2,
        1.0,
        Stroke::new(0.8_f32, Color32::BLACK),
        StrokeKind::Inside,
    );

    if fill_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Editar Relleno")
        .clicked()
    {
        state.select_paint_target(PaintTarget::Fill);
    }
    if stroke_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Editar Trazo")
        .clicked()
    {
        state.select_paint_target(PaintTarget::Stroke);
    }
    if swap_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Intercambiar relleno y trazo")
        .clicked()
    {
        state.swap_fill_and_stroke();
    }
    if reset_resp
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Colores por defecto (Blanco / Negro)")
        .clicked()
    {
        state.reset_default_colors();
    }
}

fn show_swatches_panel(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, status: &mut String) {
    // Top row: mini fill/stroke indicator + Grid/List toggle
    ui.horizontal(|ui| {
        draw_fill_stroke_widget(state, ui, pal, 30.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for (view, icon, tip) in [
                (SwatchView::List, "☰", "Vista de lista"),
                (SwatchView::Grid, "⊞", "Vista de cuadrícula"),
            ] {
                let sel = state.swatch_view == view;
                let btn = egui::Button::new(RichText::new(icon).size(12.0).color(if sel {
                    pal.accent
                } else {
                    pal.text
                }))
                .fill(if sel { pal.accent_fill } else { pal.btn_bg })
                .stroke(Stroke::new(
                    1.0_f32,
                    if sel { pal.accent } else { pal.border },
                ))
                .min_size(vec2(22.0, 20.0));
                if ui.add(btn).on_hover_text(tip).clicked() {
                    state.swatch_view = view;
                }
            }
        });
    });

    ui.add_space(4.0);

    let main_swatches: &[(&str, Option<Color32>)] = &[
        ("Ninguno", None),
        ("Blanco", Some(Color32::WHITE)),
        ("Negro", Some(Color32::BLACK)),
        ("Rojo", Some(Color32::from_rgb(0xe5, 0x39, 0x35))),
        ("Naranja", Some(Color32::from_rgb(0xfb, 0x8c, 0x00))),
        ("Ámbar", Some(Color32::from_rgb(0xff, 0xb3, 0x00))),
        ("Amarillo", Some(Color32::from_rgb(0xfd, 0xd8, 0x35))),
        ("Lima", Some(Color32::from_rgb(0x9c, 0xcc, 0x65))),
        ("Verde", Some(Color32::from_rgb(0x43, 0xa0, 0x47))),
        ("Turquesa", Some(Color32::from_rgb(0x00, 0xac, 0xc1))),
        ("Cian", Some(Color32::from_rgb(0x29, 0xb6, 0xf6))),
        ("Azul", Some(Color32::from_rgb(0x1e, 0x88, 0xe5))),
        ("Índigo", Some(Color32::from_rgb(0x39, 0x49, 0xab))),
        ("Violeta", Some(Color32::from_rgb(0x8e, 0x24, 0xaa))),
        ("Magenta", Some(Color32::from_rgb(0xd8, 0x1b, 0x60))),
        ("Rosa", Some(Color32::from_rgb(0xf0, 0x62, 0x92))),
        ("Marrón", Some(Color32::from_rgb(0x6d, 0x4c, 0x41))),
        ("Kraft", Some(Color32::from_rgb(0xc6, 0x9c, 0x6d))),
        ("Crema", Some(Color32::from_rgb(0xf5, 0xeb, 0xdc))),
        ("Gris oscuro", Some(Color32::from_rgb(0x45, 0x5a, 0x64))),
    ];

    render_swatch_collection(state, ui, pal, main_swatches, status);

    ui.add_space(5.0);
    // Collapsible group: Grays
    let gray_swatches: &[(&str, Option<Color32>)] = &[
        ("Gris 90%", Some(Color32::from_gray(26))),
        ("Gris 80%", Some(Color32::from_gray(51))),
        ("Gris 70%", Some(Color32::from_gray(77))),
        ("Gris 60%", Some(Color32::from_gray(102))),
        ("Gris 50%", Some(Color32::from_gray(128))),
        ("Gris 40%", Some(Color32::from_gray(153))),
        ("Gris 30%", Some(Color32::from_gray(179))),
        ("Gris 20%", Some(Color32::from_gray(204))),
        ("Gris 10%", Some(Color32::from_gray(230))),
    ];
    swatch_group_header(
        ui,
        pal,
        "Grises",
        gray_swatches.len(),
        &mut state.open_grays,
    );
    if state.open_grays {
        render_swatch_collection(state, ui, pal, gray_swatches, status);
    }

    ui.add_space(4.0);
    // Collapsible group: Brights
    let bright_swatches: &[(&str, Option<Color32>)] = &[
        ("Rojo vivo", Some(Color32::from_rgb(0xff, 0x2a, 0x2a))),
        ("Amarillo vivo", Some(Color32::from_rgb(0xff, 0xeb, 0x00))),
        ("Verde vivo", Some(Color32::from_rgb(0x00, 0xd2, 0x6a))),
        ("Cian vivo", Some(Color32::from_rgb(0x00, 0xb8, 0xff))),
        ("Magenta vivo", Some(Color32::from_rgb(0xff, 0x00, 0xa8))),
    ];
    swatch_group_header(
        ui,
        pal,
        "Vivos",
        bright_swatches.len(),
        &mut state.open_brights,
    );
    if state.open_brights {
        render_swatch_collection(state, ui, pal, bright_swatches, status);
    }

    if !state.edit.scene.custom_swatches.is_empty() {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "Personalizadas ({})",
                state.edit.scene.custom_swatches.len()
            ))
            .size(10.5)
            .color(pal.muted),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            let mut clicked: Option<(usize, Option<Color32>, String)> = None;
            for (idx, sw) in state.edit.scene.custom_swatches.iter().enumerate() {
                let is_sel = state.selected_custom_swatch == Some(idx);
                if draw_swatch_tile(ui, pal, sw.color, &sw.name, is_sel).clicked() {
                    clicked = Some((idx, sw.color, sw.name.clone()));
                }
            }
            if let Some((idx, col, name)) = clicked {
                state.selected_custom_swatch = Some(idx);
                match col {
                    Some(c) => state.set_active_color(c),
                    None => state.set_active_paint_kind(PaintKind::None),
                }
                *status = format!("Muestra aplicada: {name}");
            }
        });
    }

    ui.add_space(5.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let can_del = state.selected_custom_swatch.is_some();
            if ui
                .add_enabled(
                    can_del,
                    egui::Button::new(RichText::new("🗑").size(11.0))
                        .fill(pal.btn_bg)
                        .min_size(vec2(22.0, 20.0)),
                )
                .on_hover_text("Eliminar muestra personalizada")
                .clicked()
            {
                if let Some(idx) = state.selected_custom_swatch.take() {
                    if idx < state.edit.scene.custom_swatches.len() {
                        state.checkpoint();
                        state.edit.scene.custom_swatches.remove(idx);
                    }
                }
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("+").size(12.0).strong())
                        .fill(pal.btn_bg)
                        .min_size(vec2(22.0, 20.0)),
                )
                .on_hover_text("Guardar color actual como nueva muestra")
                .clicked()
            {
                let c = state.active_color();
                let name = format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
                state.checkpoint();
                state.edit.scene.custom_swatches.push(SwatchItem {
                    name: name.clone(),
                    color: Some(c),
                });
                state.selected_custom_swatch = Some(state.edit.scene.custom_swatches.len() - 1);
                *status = format!("Nueva muestra guardada: {name}");
            }
        });
    });
}

fn swatch_group_header(ui: &mut Ui, pal: &Palette, name: &str, count: usize, open: &mut bool) {
    ui.horizontal(|ui| {
        let chevron = if *open { "▾" } else { "▸" };
        if ui
            .add(
                egui::Button::new(
                    RichText::new(format!("{chevron}  {name}"))
                        .size(11.0)
                        .color(pal.text),
                )
                .frame(false),
            )
            .clicked()
        {
            *open = !*open;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{count} presets"))
                    .size(10.0)
                    .color(pal.muted),
            );
        });
    });
}

fn render_swatch_collection(
    state: &mut DesignUiState,
    ui: &mut Ui,
    pal: &Palette,
    items: &[(&str, Option<Color32>)],
    status: &mut String,
) {
    let active_col = state.active_color();
    let active_none = match state.paint_target {
        PaintTarget::Fill => state.style.fill_kind == PaintKind::None,
        PaintTarget::Stroke => state.style.stroke_kind == PaintKind::None,
    };
    match state.swatch_view {
        SwatchView::Grid => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                for &(name, col) in items {
                    let selected = match col {
                        None => active_none,
                        Some(c) => !active_none && c == active_col,
                    };
                    if draw_swatch_tile(ui, pal, col, name, selected).clicked() {
                        match col {
                            Some(c) => state.set_active_color(c),
                            None => state.set_active_paint_kind(PaintKind::None),
                        }
                        *status = format!("Muestra aplicada: {name}");
                    }
                }
            });
        }
        SwatchView::List => {
            for &(name, col) in items {
                ui.horizontal(|ui| {
                    let selected = match col {
                        None => active_none,
                        Some(c) => !active_none && c == active_col,
                    };
                    let tile = draw_swatch_tile(ui, pal, col, name, selected);
                    let lbl = ui.add(
                        egui::Button::new(RichText::new(name).size(11.0).color(pal.text))
                            .frame(false),
                    );
                    if tile.clicked() || lbl.clicked() {
                        match col {
                            Some(c) => state.set_active_color(c),
                            None => state.set_active_paint_kind(PaintKind::None),
                        }
                        *status = format!("Muestra aplicada: {name}");
                    }
                });
            }
        }
    }
}

fn draw_swatch_tile(
    ui: &mut Ui,
    pal: &Palette,
    color: Option<Color32>,
    tip: &str,
    selected: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
    let p = ui.painter();
    match color {
        Some(c) => {
            p.rect_filled(rect.shrink(1.0), 2.0, c);
        }
        None => {
            p.rect_filled(rect.shrink(1.0), 2.0, Color32::WHITE);
            p.line_segment(
                [rect.shrink(2.0).left_bottom(), rect.shrink(2.0).right_top()],
                Stroke::new(1.5_f32, Color32::from_rgb(0xe5, 0x39, 0x35)),
            );
        }
    }
    let border = if selected {
        Stroke::new(1.5_f32, pal.accent)
    } else if resp.hovered() {
        Stroke::new(1.2_f32, pal.text)
    } else {
        Stroke::new(0.8_f32, pal.border)
    };
    p.rect_stroke(rect, 2.0, border, StrokeKind::Inside);
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
}

fn show_attributes_panel(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut state.style.overprint_fill, "Sobreimp. relleno");
        ui.checkbox(&mut state.style.overprint_stroke, "Sobreimp. trazo");
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Mapa de imagen:").size(11.0).color(pal.muted));
        egui::ComboBox::from_id_salt("design_attr_imap")
            .selected_text(state.style.image_map.label())
            .width(105.0)
            .show_ui(ui, |ui| {
                for kind in [
                    ImageMapKind::None,
                    ImageMapKind::Rectangle,
                    ImageMapKind::Polygon,
                ] {
                    ui.selectable_value(&mut state.style.image_map, kind, kind.label());
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("URL:").size(11.0).color(pal.muted));
        ui.add(
            egui::TextEdit::singleline(&mut state.style.attr_url)
                .desired_width(ui.available_width()),
        );
    });
    ui.label(RichText::new("Nota:").size(11.0).color(pal.muted));
    ui.add(
        egui::TextEdit::multiline(&mut state.style.attr_note)
            .desired_rows(2)
            .desired_width(ui.available_width()),
    );
}

fn show_appearance_panel(
    state: &mut DesignUiState,
    ui: &mut Ui,
    pal: &Palette,
    status: &mut String,
) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
        ui.painter().rect_filled(r, 2.0, state.style.fill_color);
        ui.painter()
            .rect_stroke(r, 2.0, Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);
        ui.label(
            RichText::new(format!("Trazo y relleno ({})", state.active_tool.label()))
                .size(11.0)
                .strong()
                .color(pal.text),
        );
    });
    ui.add_space(4.0);

    // Trazo row
    ui.horizontal(|ui| {
        if eye_toggle(ui, pal, state.style.stroke_visible, "Mostrar/ocultar trazo").clicked() {
            state.style.stroke_visible = !state.style.stroke_visible;
        }
        ui.label(RichText::new("Trazo:").size(11.5).color(pal.text));
        let col = if state.style.stroke_kind == PaintKind::None {
            None
        } else {
            Some(state.style.stroke_color)
        };
        if draw_swatch_tile(
            ui,
            pal,
            col,
            "Seleccionar trazo",
            state.paint_target == PaintTarget::Stroke,
        )
        .clicked()
        {
            state.select_paint_target(PaintTarget::Stroke);
        }
        ui.add(
            egui::DragValue::new(&mut state.style.stroke_width_mm)
                .range(0.0..=50.0)
                .speed(0.05)
                .fixed_decimals(2)
                .suffix(" mm"),
        );
    });

    // Relleno row
    ui.horizontal(|ui| {
        if eye_toggle(ui, pal, state.style.fill_visible, "Mostrar/ocultar relleno").clicked() {
            state.style.fill_visible = !state.style.fill_visible;
        }
        ui.label(RichText::new("Relleno:").size(11.5).color(pal.text));
        let col = if state.style.fill_kind == PaintKind::None {
            None
        } else {
            Some(state.style.fill_color)
        };
        if draw_swatch_tile(
            ui,
            pal,
            col,
            "Seleccionar relleno",
            state.paint_target == PaintTarget::Fill,
        )
        .clicked()
        {
            state.select_paint_target(PaintTarget::Fill);
        }
        let kind_txt = match state.style.fill_kind {
            PaintKind::Solid => "Sólido",
            PaintKind::Gradient => "Degradado",
            PaintKind::None => "Ninguno",
        };
        ui.label(RichText::new(kind_txt).size(11.0).color(pal.muted));
    });

    // Opacidad summary
    ui.horizontal(|ui| {
        ui.add_space(22.0);
        ui.label(
            RichText::new(format!(
                "Opacidad: {:.0}% ({})",
                state.style.opacity_pct,
                state.style.blend_mode.label()
            ))
            .size(11.0)
            .color(pal.muted),
        );
    });

    ui.add_space(4.0);
    ui.separator();
    ui.horizontal(|ui| {
        if ui
            .add(
                egui::Button::new(RichText::new("□").size(12.0))
                    .fill(pal.btn_bg)
                    .min_size(vec2(24.0, 20.0)),
            )
            .on_hover_text("Activar trazo")
            .clicked()
        {
            state.style.stroke_visible = true;
            state.style.stroke_kind = PaintKind::Solid;
            state.select_paint_target(PaintTarget::Stroke);
            *status = "Apariencia: Trazo activado.".into();
        }
        if ui
            .add(
                egui::Button::new(RichText::new("■").size(12.0))
                    .fill(pal.btn_bg)
                    .min_size(vec2(24.0, 20.0)),
            )
            .on_hover_text("Activar relleno")
            .clicked()
        {
            state.style.fill_visible = true;
            state.style.fill_kind = PaintKind::Solid;
            state.select_paint_target(PaintTarget::Fill);
            *status = "Apariencia: Relleno activado.".into();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new("↺").size(12.0))
                        .fill(pal.btn_bg)
                        .min_size(vec2(24.0, 20.0)),
                )
                .on_hover_text("Restablecer apariencia por defecto")
                .clicked()
            {
                state.reset_default_colors();
                state.style.stroke_width_mm = 0.35;
                state.style.fill_visible = true;
                state.style.stroke_visible = true;
                state.style.opacity_pct = 100.0;
                state.style.blend_mode = BlendMode::Normal;
                *status = "Apariencia restablecida.".into();
            }
        });
    });
}

fn show_transparency_panel(
    state: &mut DesignUiState,
    ui: &mut Ui,
    pal: &Palette,
    status: &mut String,
) {
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("design_blend_mode")
            .selected_text(state.style.blend_mode.label())
            .width(102.0)
            .show_ui(ui, |ui| {
                for mode in BlendMode::ALL {
                    ui.selectable_value(&mut state.style.blend_mode, mode, mode.label());
                }
            });
        ui.label(RichText::new("Opacidad:").size(11.0).color(pal.muted));
        ui.add(
            egui::DragValue::new(&mut state.style.opacity_pct)
                .range(0.0..=100.0)
                .speed(1.0)
                .fixed_decimals(0)
                .suffix("%"),
        );
    });
    ui.add(egui::Slider::new(&mut state.style.opacity_pct, 0.0..=100.0).show_value(false));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        // Preview square
        let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 3.0, pal.panel_bg);
        let alpha = ((state.style.opacity_pct / 100.0).clamp(0.0, 1.0) * 255.0) as u8;
        let preview_col = Color32::from_rgba_unmultiplied(
            state.style.fill_color.r(),
            state.style.fill_color.g(),
            state.style.fill_color.b(),
            alpha,
        );
        p.rect_filled(r.shrink(5.0), 2.0, preview_col);
        p.rect_stroke(r, 3.0, Stroke::new(1.0_f32, pal.border), StrokeKind::Inside);

        ui.vertical(|ui| {
            let masked = state.has_mask();
            let mask_label = if masked {
                "Soltar máscara"
            } else {
                "Crear máscara"
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(mask_label).size(11.0)).fill(if masked {
                        pal.accent_fill
                    } else {
                        pal.btn_bg
                    }),
                )
                .clicked()
            {
                state.toggle_mask(status);
            }
            ui.horizontal(|ui| {
                ui.checkbox(&mut state.style.mask_clip, "Recortar");
                ui.checkbox(&mut state.style.mask_invert, "Invertir");
            });
        });
    });
}

fn show_layers_panel(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, status: &mut String) {
    ui.add(
        egui::TextEdit::singleline(&mut state.layer_search)
            .hint_text("🔍 Buscar en todo")
            .desired_width(ui.available_width()),
    );
    ui.add_space(4.0);

    let mut toggle = None;
    let query = state.layer_search.trim().to_lowercase();
    egui::ScrollArea::vertical()
        .id_salt("design_layers_list")
        .max_height(160.0)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for layer in &mut state.edit.scene.layers {
                if !query.is_empty() && !layer.name.to_lowercase().contains(&query) {
                    continue;
                }
                let is_sel = layer.id == state.selected_layer_id;
                let row_bg = if is_sel {
                    pal.accent_fill
                } else {
                    pal.panel_bg
                };
                egui::Frame::NONE
                    .fill(row_bg)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if is_sel { pal.accent } else { pal.border },
                    ))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(5, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if eye_toggle(ui, pal, layer.visible, "Mostrar/ocultar capa").clicked()
                            {
                                toggle = Some((layer.id, true));
                            }
                            let lock_txt = if layer.locked { "🔒" } else { "·" };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(lock_txt).size(11.0).color(if layer.locked {
                                            pal.accent
                                        } else {
                                            pal.muted
                                        }),
                                    )
                                    .frame(false)
                                    .min_size(vec2(16.0, 16.0)),
                                )
                                .on_hover_text("Bloquear/desbloquear capa")
                                .clicked()
                            {
                                toggle = Some((layer.id, false));
                            }
                            // Color bar
                            let (bar_r, _) =
                                ui.allocate_exact_size(vec2(4.0, 16.0), Sense::hover());
                            ui.painter().rect_filled(bar_r, 1.0, layer.accent);

                            let name_resp = ui.add(
                                egui::Button::new(
                                    RichText::new(&layer.name).size(11.5).color(pal.text),
                                )
                                .frame(false),
                            );
                            if name_resp.clicked() {
                                state.selected_layer_id = layer.id;
                                state.edit.selected.clear();
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let (dot_r, dot_resp) =
                                    ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
                                ui.painter().circle_stroke(
                                    dot_r.center(),
                                    4.5,
                                    Stroke::new(
                                        1.2_f32,
                                        if is_sel { pal.accent } else { pal.muted },
                                    ),
                                );
                                if is_sel {
                                    ui.painter().circle_filled(dot_r.center(), 2.0, pal.accent);
                                }
                                if dot_resp
                                    .on_hover_cursor(CursorIcon::PointingHand)
                                    .on_hover_text("Seleccionar capa")
                                    .clicked()
                                {
                                    state.selected_layer_id = layer.id;
                                    state.edit.selected.clear();
                                }
                            });
                        });
                    });
            }
        });

    ui.add_space(5.0);
    ui.separator();
    ui.horizontal(|ui| {
        if let Some((id, visible)) = toggle {
            state.toggle_layer(id, visible);
        }
        let count = state.edit.scene.layers.len();
        let word = if count == 1 { "capa" } else { "capas" };
        ui.label(
            RichText::new(format!("{count} {word}"))
                .size(10.5)
                .color(pal.muted),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add_enabled(
                    state.edit.scene.layers.len() > 1,
                    egui::Button::new(RichText::new("🗑").size(11.0))
                        .fill(pal.btn_bg)
                        .min_size(vec2(22.0, 20.0)),
                )
                .on_hover_text("Eliminar capa seleccionada")
                .clicked()
            {
                state.delete_selected_layer();
                *status = "Capa eliminada.".into();
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("⧉").size(11.0))
                        .fill(pal.btn_bg)
                        .min_size(vec2(22.0, 20.0)),
                )
                .on_hover_text("Duplicar capa seleccionada")
                .clicked()
            {
                state.duplicate_selected_layer();
                *status = "Capa duplicada.".into();
            }
            if ui
                .add(
                    egui::Button::new(RichText::new("+").size(12.0).strong())
                        .fill(pal.btn_bg)
                        .min_size(vec2(22.0, 20.0)),
                )
                .on_hover_text("Crear nueva capa")
                .clicked()
            {
                state.add_layer();
                *status = "Nueva capa creada.".into();
            }
        });
    });
}

fn show_gradient_panel(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, status: &mut String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Tipo:").size(11.0).color(pal.muted));
        for kind in [
            GradientKind::Linear,
            GradientKind::Radial,
            GradientKind::Freeform,
        ] {
            let sel = state.style.gradient_kind == kind;
            let btn = egui::Button::new(RichText::new(kind.label()).size(10.5).color(if sel {
                pal.accent
            } else {
                pal.text
            }))
            .fill(if sel { pal.accent_fill } else { pal.btn_bg })
            .stroke(Stroke::new(
                1.0_f32,
                if sel { pal.accent } else { pal.border },
            ));
            if ui.add(btn).clicked() {
                state.style.gradient_kind = kind;
                state.set_active_paint_kind(PaintKind::Gradient);
                *status = format!("Degradado: {}", kind.label());
            }
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let edit_btn = egui::Button::new(RichText::new("Editar degradado").size(11.0))
            .fill(if state.editing_gradient {
                pal.accent_fill
            } else {
                pal.btn_bg
            })
            .stroke(Stroke::new(
                1.0_f32,
                if state.editing_gradient {
                    pal.accent
                } else {
                    pal.border
                },
            ));
        if ui.add(edit_btn).clicked() {
            state.editing_gradient = !state.editing_gradient;
            if state.editing_gradient {
                state.set_active_paint_kind(PaintKind::Gradient);
                state.active_tool = DesignTool::Gradient;
            }
        }
        if ui
            .add(
                egui::Button::new(RichText::new("⇄").size(11.5))
                    .fill(pal.btn_bg)
                    .min_size(vec2(24.0, 20.0)),
            )
            .on_hover_text("Invertir degradado")
            .clicked()
        {
            state.reverse_gradient_stops();
        }
    });

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Ángulo:").size(11.0).color(pal.muted));
        ui.add(
            egui::DragValue::new(&mut state.style.gradient_angle_deg)
                .range(-180.0..=180.0)
                .speed(1.0)
                .fixed_decimals(0)
                .suffix("°"),
        );
        ui.label(RichText::new("Prop.:").size(11.0).color(pal.muted));
        ui.add(
            egui::DragValue::new(&mut state.style.gradient_aspect_pct)
                .range(10.0..=1000.0)
                .speed(1.0)
                .fixed_decimals(0)
                .suffix("%"),
        );
    });

    ui.add_space(6.0);

    // Interactive gradient bar + stops
    let bar_w = ui.available_width();
    let (bar_rect, bar_resp) = ui.allocate_exact_size(vec2(bar_w, 22.0), Sense::click());
    draw_mini_gradient(ui.painter(), bar_rect, &state.style.gradient_stops);
    ui.painter().rect_stroke(
        bar_rect,
        2.0,
        Stroke::new(1.0_f32, pal.border),
        StrokeKind::Inside,
    );

    // Clicking the gradient bar selects the nearest stop
    if bar_resp.clicked() {
        if let Some(pos) = bar_resp.interact_pointer_pos() {
            let t = ((pos.x - bar_rect.left()) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
            if let Some((idx, _)) = state
                .style
                .gradient_stops
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| (a.position - t).abs().total_cmp(&(b.position - t).abs()))
            {
                state.selected_stop = idx;
            }
        }
    }

    // Stop markers row under bar
    let (stops_rect, _) = ui.allocate_exact_size(vec2(bar_w, 16.0), Sense::hover());
    let mut clicked_stop: Option<usize> = None;
    for (idx, stop) in state.style.gradient_stops.iter().enumerate() {
        let cx = stops_rect.left() + stop.position.clamp(0.0, 1.0) * stops_rect.width();
        let marker = Rect::from_center_size(Pos2::new(cx, stops_rect.center().y), vec2(12.0, 14.0));
        let resp = ui.interact(
            marker,
            ui.make_persistent_id(("grad_stop", idx)),
            Sense::click(),
        );
        let sel = idx == state.selected_stop;
        let p = ui.painter();
        p.rect_filled(marker.shrink(1.0), 2.0, stop.color);
        p.rect_stroke(
            marker,
            2.0,
            Stroke::new(
                if sel { 1.6_f32 } else { 1.0_f32 },
                if sel { pal.accent } else { pal.border },
            ),
            StrokeKind::Inside,
        );
        if resp
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(format!(
                "Parada {} ({:.0}%)",
                idx + 1,
                stop.position * 100.0
            ))
            .clicked()
        {
            clicked_stop = Some(idx);
        }
    }
    if let Some(idx) = clicked_stop {
        state.selected_stop = idx;
    }

    // Selected stop controls
    if !state.style.gradient_stops.is_empty() {
        let idx = state
            .selected_stop
            .min(state.style.gradient_stops.len() - 1);
        state.selected_stop = idx;
        if state.style.gradient_kind == GradientKind::Freeform {
            ui.add(
                egui::Slider::new(&mut state.style.gradient_stops[idx].y, 0.0..=1.0).text("Altura"),
            );
        }
        ui.horizontal(|ui| {
            ui.label("Color de parada");
            if ui
                .color_edit_button_srgba(&mut state.style.gradient_stops[idx].color)
                .changed()
            {
                state.set_active_paint_kind(PaintKind::Gradient);
            }
        });
        let mut loc_pct = state.style.gradient_stops[idx].position * 100.0;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Opac.:").size(10.5).color(pal.muted));
            ui.add(
                egui::DragValue::new(&mut state.style.gradient_stops[idx].opacity)
                    .range(0.0..=100.0)
                    .speed(1.0)
                    .fixed_decimals(0)
                    .suffix("%"),
            );
            ui.label(RichText::new("Ubic.:").size(10.5).color(pal.muted));
            if ui
                .add(
                    egui::DragValue::new(&mut loc_pct)
                        .range(0.0..=100.0)
                        .speed(1.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                state.style.gradient_stops[idx].position = (loc_pct / 100.0).clamp(0.0, 1.0);
            }
        });
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new("Usar color actual").size(10.5))
                        .fill(pal.btn_bg),
                )
                .clicked()
            {
                let c = state.active_color();
                state.style.gradient_stops[idx].color = c;
                state.set_active_paint_kind(PaintKind::Gradient);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        state.style.gradient_stops.len() > 2,
                        egui::Button::new(RichText::new("🗑").size(11.0))
                            .fill(pal.btn_bg)
                            .min_size(vec2(22.0, 20.0)),
                    )
                    .on_hover_text("Eliminar parada seleccionada")
                    .clicked()
                {
                    state.remove_selected_gradient_stop();
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("+").size(12.0).strong())
                            .fill(pal.btn_bg)
                            .min_size(vec2(22.0, 20.0)),
                    )
                    .on_hover_text("Añadir parada de degradado")
                    .clicked()
                {
                    state.add_gradient_stop();
                }
            });
        });
    }
}

fn show_color_panel(state: &mut DesignUiState, ui: &mut Ui, pal: &Palette, status: &mut String) {
    ui.horizontal(|ui| {
        draw_fill_stroke_widget(state, ui, pal, 30.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            let labels = [
                ("C", Color32::from_rgb(0x00, 0xae, 0xef)),
                ("M", Color32::from_rgb(0xec, 0x00, 0x8c)),
                ("Y", Color32::from_rgb(0xff, 0xf2, 0x00)),
                ("K", Color32::from_rgb(0x1e, 0x1e, 0x1e)),
            ];
            let mut cmyk_changed = false;
            for (idx, (lbl, end_col)) in labels.into_iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(lbl).size(11.0).strong().color(pal.text));
                    let bar_w = (ui.available_width() - 48.0).max(60.0);
                    if cmyk_gradient_slider(ui, pal, &mut state.cmyk[idx], bar_w, end_col) {
                        cmyk_changed = true;
                    }
                    if ui
                        .add(
                            egui::DragValue::new(&mut state.cmyk[idx])
                                .range(0.0..=100.0)
                                .speed(1.0)
                                .fixed_decimals(0)
                                .suffix("%"),
                        )
                        .changed()
                    {
                        cmyk_changed = true;
                    }
                });
            }
            if cmyk_changed {
                let c = cmyk_to_rgb(state.cmyk);
                state.set_active_color(c);
            }
        });
    });

    ui.add_space(5.0);

    // Quick swatches (None / Black / White) + # HEX input
    ui.horizontal(|ui| {
        if draw_swatch_tile(ui, pal, None, "Ninguno", false).clicked() {
            state.set_active_paint_kind(PaintKind::None);
            *status = "Color: Ninguno".into();
        }
        if draw_swatch_tile(ui, pal, Some(Color32::BLACK), "Negro", false).clicked() {
            state.set_active_color(Color32::BLACK);
        }
        if draw_swatch_tile(ui, pal, Some(Color32::WHITE), "Blanco", false).clicked() {
            state.set_active_color(Color32::WHITE);
        }
        ui.label(RichText::new("#").size(11.5).strong().color(pal.muted));
        let hex_resp = ui.add(
            egui::TextEdit::singleline(&mut state.hex_buf)
                .desired_width(ui.available_width())
                .font(FontId::monospace(11.5)),
        );
        if hex_resp.changed() {
            if let Some(c) = parse_hex_color(&state.hex_buf) {
                match state.paint_target {
                    PaintTarget::Fill => {
                        state.style.fill_color = c;
                        state.style.fill_kind = PaintKind::Solid;
                    }
                    PaintTarget::Stroke => {
                        state.style.stroke_color = c;
                        state.style.stroke_kind = PaintKind::Solid;
                    }
                }
                state.cmyk = rgb_to_cmyk(c);
                state.hsv = rgb_to_hsv(c);
                state.push_recent_color(c);
            }
        }
    });

    ui.add_space(6.0);

    // 2D Color spectrum + Value bar
    ui.horizontal(|ui| {
        let total_w = ui.available_width();
        let val_w = 16.0;
        let spec_w = (total_w - val_w - 6.0).max(80.0);
        let spec_h = 68.0;

        let (spec_rect, spec_resp) =
            ui.allocate_exact_size(vec2(spec_w, spec_h), Sense::click_and_drag());
        draw_spectrum_2d(ui.painter(), spec_rect, state.hsv[2]);
        ui.painter().rect_stroke(
            spec_rect,
            2.0,
            Stroke::new(1.0_f32, pal.border),
            StrokeKind::Inside,
        );
        // Crosshair
        let cx = spec_rect.left() + state.hsv[0].clamp(0.0, 1.0) * spec_rect.width();
        let cy = spec_rect.top() + (1.0 - state.hsv[1].clamp(0.0, 1.0)) * spec_rect.height();
        ui.painter()
            .circle_stroke(Pos2::new(cx, cy), 4.5, Stroke::new(1.5_f32, Color32::WHITE));
        ui.painter()
            .circle_stroke(Pos2::new(cx, cy), 5.5, Stroke::new(1.0_f32, Color32::BLACK));
        if spec_resp.clicked() || spec_resp.dragged() {
            if let Some(p) = spec_resp.interact_pointer_pos() {
                let h = ((p.x - spec_rect.left()) / spec_rect.width().max(1.0)).clamp(0.0, 1.0);
                let s =
                    (1.0 - (p.y - spec_rect.top()) / spec_rect.height().max(1.0)).clamp(0.0, 1.0);
                state.hsv[0] = h;
                state.hsv[1] = s;
                let c = hsv_to_rgb(state.hsv);
                state.set_active_color(c);
            }
        }

        // Value (brightness) vertical strip
        let (val_rect, val_resp) =
            ui.allocate_exact_size(vec2(val_w, spec_h), Sense::click_and_drag());
        let steps = 16;
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let t1 = (i + 1) as f32 / steps as f32;
            let v = 1.0 - (t0 + t1) * 0.5;
            let col = Color32::from_gray((v * 255.0) as u8);
            let y0 = val_rect.top() + t0 * val_rect.height();
            let y1 = val_rect.top() + t1 * val_rect.height();
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(val_rect.left(), y0),
                    Pos2::new(val_rect.right(), y1),
                ),
                0.0,
                col,
            );
        }
        ui.painter().rect_stroke(
            val_rect,
            2.0,
            Stroke::new(1.0_f32, pal.border),
            StrokeKind::Inside,
        );
        let vy = val_rect.top() + (1.0 - state.hsv[2].clamp(0.0, 1.0)) * val_rect.height();
        ui.painter().line_segment(
            [
                Pos2::new(val_rect.left(), vy),
                Pos2::new(val_rect.right(), vy),
            ],
            Stroke::new(2.0_f32, pal.accent),
        );
        if val_resp.clicked() || val_resp.dragged() {
            if let Some(p) = val_resp.interact_pointer_pos() {
                let v = (1.0 - (p.y - val_rect.top()) / val_rect.height().max(1.0)).clamp(0.0, 1.0);
                state.hsv[2] = v;
                let c = hsv_to_rgb(state.hsv);
                state.set_active_color(c);
            }
        }
    });

    ui.add_space(5.0);
    ui.label(
        RichText::new("Colores recientes")
            .size(10.5)
            .color(pal.muted),
    );
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        let recents = state.recent_colors.clone();
        for c in recents {
            let tip = format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
            if draw_swatch_tile(ui, pal, Some(c), &tip, c == state.active_color()).clicked() {
                state.set_active_color(c);
            }
        }
    });
}

fn cmyk_gradient_slider(
    ui: &mut Ui,
    pal: &Palette,
    value: &mut f32,
    width: f32,
    end_color: Color32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 14.0), Sense::click_and_drag());
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.center().y - 4.0),
        Pos2::new(rect.right(), rect.center().y + 4.0),
    );
    let steps = 16;
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let col = lerp_color(Color32::WHITE, end_color, t);
        let x0 = bar.left() + (i as f32 / steps as f32) * bar.width();
        let x1 = bar.left() + ((i + 1) as f32 / steps as f32) * bar.width();
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(x0, bar.top()), Pos2::new(x1, bar.bottom())),
            0.0,
            col,
        );
    }
    ui.painter().rect_stroke(
        bar,
        1.5,
        Stroke::new(0.8_f32, pal.border),
        StrokeKind::Inside,
    );

    let tx = bar.left() + (*value / 100.0).clamp(0.0, 1.0) * bar.width();
    let tri = vec![
        Pos2::new(tx, bar.bottom() - 1.0),
        Pos2::new(tx - 4.0, rect.bottom()),
        Pos2::new(tx + 4.0, rect.bottom()),
    ];
    ui.painter()
        .add(Shape::convex_polygon(tri, pal.text, Stroke::NONE));

    if resp.clicked() || resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() {
            let new_val =
                (((p.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0) * 100.0).round();
            if (new_val - *value).abs() > 0.01 {
                *value = new_val;
                return true;
            }
        }
    }
    false
}

fn eye_toggle(ui: &mut Ui, pal: &Palette, visible: bool, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 16.0), Sense::click());
    let c = rect.center();
    let fg = if visible { pal.text } else { pal.muted };
    let p = ui.painter();
    p.circle_stroke(c, 5.0, Stroke::new(1.1_f32, fg));
    if visible {
        p.circle_filled(c, 2.0, fg);
    } else {
        p.line_segment(
            [c + vec2(-5.5, 5.5), c + vec2(5.5, -5.5)],
            Stroke::new(1.2_f32, fg),
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
}

fn draw_mini_gradient(painter: &egui::Painter, rect: Rect, stops: &[GradientStop]) {
    let steps = 24;
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let col = sample_gradient(stops, t);
        let x0 = rect.left() + (i as f32 / steps as f32) * rect.width();
        let x1 = rect.left() + ((i + 1) as f32 / steps as f32) * rect.width();
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(x0, rect.top()), Pos2::new(x1, rect.bottom())),
            0.0,
            col,
        );
    }
}

fn draw_spectrum_2d(painter: &egui::Painter, rect: Rect, value: f32) {
    let cols = 24;
    let rows = 8;
    for ix in 0..cols {
        let h = (ix as f32 + 0.5) / cols as f32;
        let x0 = rect.left() + (ix as f32 / cols as f32) * rect.width();
        let x1 = rect.left() + ((ix + 1) as f32 / cols as f32) * rect.width();
        for iy in 0..rows {
            let s = 1.0 - (iy as f32 + 0.5) / rows as f32;
            let y0 = rect.top() + (iy as f32 / rows as f32) * rect.height();
            let y1 = rect.top() + ((iy + 1) as f32 / rows as f32) * rect.height();
            let col = hsv_to_rgb([h, s, value]);
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1)),
                0.0,
                col,
            );
        }
    }
}

fn draw_design_tool_icon(painter: &egui::Painter, rect: Rect, tool: DesignTool, fg: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;
    let pt = |x: f32, y: f32| c + vec2(x * s, y * s);
    let st = Stroke::new(1.35_f32, fg);

    match tool {
        DesignTool::Select => {
            let pts = vec![
                pt(-0.6, -0.8),
                pt(-0.6, 0.75),
                pt(-0.15, 0.35),
                pt(0.2, 0.85),
                pt(0.45, 0.7),
                pt(0.1, 0.2),
                pt(0.65, 0.2),
            ];
            painter.add(Shape::convex_polygon(pts, fg, Stroke::NONE));
        }
        DesignTool::DirectSelect => {
            let pts = vec![pt(-0.6, -0.8), pt(-0.6, 0.75), pt(-0.1, 0.3), pt(0.65, 0.2)];
            painter.add(Shape::closed_line(pts, st));
        }
        DesignTool::Pen => {
            painter.add(Shape::closed_line(
                vec![
                    pt(0.0, -0.85),
                    pt(0.55, 0.15),
                    pt(0.25, 0.8),
                    pt(-0.25, 0.8),
                    pt(-0.55, 0.15),
                ],
                st,
            ));
            painter.line_segment([pt(0.0, -0.85), pt(0.0, 0.1)], st);
            painter.circle_filled(pt(0.0, 0.15), 1.8, fg);
        }
        DesignTool::Curvature => {
            painter.add(Shape::line(
                vec![
                    pt(-0.75, 0.55),
                    pt(-0.2, -0.55),
                    pt(0.35, -0.45),
                    pt(0.75, 0.45),
                ],
                st,
            ));
            painter.circle_filled(pt(-0.2, -0.55), 2.0, fg);
            painter.circle_filled(pt(0.75, 0.45), 2.0, fg);
        }
        DesignTool::Text => {
            painter.text(
                c,
                Align2::CENTER_CENTER,
                "T",
                FontId::proportional(14.0),
                fg,
            );
        }
        DesignTool::Line => {
            painter.line_segment([pt(-0.75, 0.75), pt(0.75, -0.75)], st);
        }
        DesignTool::Rect => {
            painter.rect_stroke(rect.shrink(1.5), 1.0, st, StrokeKind::Middle);
        }
        DesignTool::Ellipse => {
            painter.circle_stroke(c, s * 0.8, st);
        }
        DesignTool::Brush => {
            painter.line_segment([pt(-0.7, 0.7), pt(0.45, -0.45)], Stroke::new(2.0_f32, fg));
            painter.circle_filled(pt(0.6, -0.6), 2.6, fg);
        }
        DesignTool::Pencil => {
            painter.line_segment([pt(-0.75, 0.75), pt(0.55, -0.55)], st);
            painter.line_segment([pt(-0.75, 0.75), pt(-0.35, 0.65)], st);
            painter.line_segment([pt(-0.75, 0.75), pt(-0.65, 0.35)], st);
        }
        DesignTool::Eraser => {
            let pts = vec![
                pt(-0.2, -0.65),
                pt(0.75, 0.05),
                pt(0.2, 0.75),
                pt(-0.75, 0.05),
            ];
            painter.add(Shape::closed_line(pts, st));
            painter.line_segment([pt(-0.2, 0.75), pt(0.75, 0.75)], st);
        }
        DesignTool::Rotate => {
            painter.circle_stroke(c, s * 0.68, st);
            painter.line_segment([pt(0.4, -0.8), pt(0.75, -0.35)], st);
            painter.line_segment([pt(0.75, -0.35), pt(0.25, -0.25)], st);
        }
        DesignTool::Scale => {
            painter.rect_stroke(
                Rect::from_min_max(pt(-0.8, -0.1), pt(0.0, 0.75)),
                0.5,
                st,
                StrokeKind::Middle,
            );
            painter.line_segment([pt(0.1, -0.1), pt(0.75, -0.75)], st);
            painter.line_segment([pt(0.3, -0.75), pt(0.75, -0.75)], st);
            painter.line_segment([pt(0.75, -0.3), pt(0.75, -0.75)], st);
        }
        DesignTool::Gradient => {
            let r = rect.shrink(1.5);
            painter.rect_filled(
                Rect::from_min_max(r.min, Pos2::new(r.center().x, r.max.y)),
                0.0,
                fg.gamma_multiply(0.35),
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(r.center().x, r.min.y), r.max),
                0.0,
                fg.gamma_multiply(0.85),
            );
            painter.rect_stroke(r, 1.0, st, StrokeKind::Middle);
        }
        DesignTool::Eyedropper => {
            painter.line_segment([pt(-0.7, 0.7), pt(0.4, -0.4)], st);
            painter.line_segment([pt(0.1, -0.65), pt(0.65, -0.1)], st);
            painter.circle_filled(pt(0.58, -0.58), 2.2, fg);
        }
        DesignTool::Hand => {
            painter.rect_stroke(
                Rect::from_min_max(pt(-0.45, -0.1), pt(0.45, 0.75)),
                2.0,
                st,
                StrokeKind::Middle,
            );
            for dx in [-0.35, -0.1, 0.15, 0.4] {
                painter.line_segment([pt(dx, -0.1), pt(dx, -0.75)], st);
            }
        }
        DesignTool::Zoom => {
            painter.circle_stroke(pt(-0.15, -0.15), s * 0.55, st);
            painter.line_segment([pt(0.25, 0.25), pt(0.8, 0.8)], Stroke::new(1.8_f32, fg));
        }
        DesignTool::Artboard => {
            painter.rect_stroke(rect.shrink(3.0), 0.5, st, StrokeKind::Middle);
            painter.line_segment([pt(-0.85, -0.45), pt(-0.5, -0.45)], st);
            painter.line_segment([pt(-0.45, -0.85), pt(-0.45, -0.5)], st);
        }
    }
}

pub fn sample_gradient(stops: &[GradientStop], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::WHITE;
    }
    let t = t.clamp(0.0, 1.0);
    let mut lower = None;
    let mut upper = None;
    for stop in stops {
        if stop.position <= t && lower.is_none_or(|a: &GradientStop| a.position < stop.position) {
            lower = Some(stop);
        }
        if stop.position >= t && upper.is_none_or(|b: &GradientStop| b.position > stop.position) {
            upper = Some(stop);
        }
    }
    let color = |stop: &GradientStop| stop.color.gamma_multiply(stop.opacity * 0.01);
    match (lower, upper) {
        (Some(a), Some(b)) => lerp_color(
            color(a),
            color(b),
            (t - a.position) / (b.position - a.position).max(1e-5),
        ),
        (Some(a), _) | (_, Some(a)) => color(a),
        _ => Color32::WHITE,
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |u: u8, v: u8| ((u as f32) + ((v as f32) - (u as f32)) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

pub fn rgb_to_cmyk(c: Color32) -> [f32; 4] {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let k = 1.0 - r.max(g).max(b);
    if k >= 1.0 - 1e-5 {
        return [0.0, 0.0, 0.0, 100.0];
    }
    let denom = 1.0 - k;
    let cy = ((1.0 - r - k) / denom * 100.0).round();
    let m = ((1.0 - g - k) / denom * 100.0).round();
    let y = ((1.0 - b - k) / denom * 100.0).round();
    [cy, m, y, (k * 100.0).round()]
}

pub fn cmyk_to_rgb(cmyk: [f32; 4]) -> Color32 {
    let c = (cmyk[0] / 100.0).clamp(0.0, 1.0);
    let m = (cmyk[1] / 100.0).clamp(0.0, 1.0);
    let y = (cmyk[2] / 100.0).clamp(0.0, 1.0);
    let k = (cmyk[3] / 100.0).clamp(0.0, 1.0);
    let r = ((1.0 - c) * (1.0 - k) * 255.0).round() as u8;
    let g = ((1.0 - m) * (1.0 - k) * 255.0).round() as u8;
    let b = ((1.0 - y) * (1.0 - k) * 255.0).round() as u8;
    Color32::from_rgb(r, g, b)
}

pub fn rgb_to_hsv(c: Color32) -> [f32; 3] {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        (((g - b) / d) % 6.0 + 6.0) % 6.0 / 6.0
    } else if (max - g).abs() < 1e-6 {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max < 1e-6 { 0.0 } else { d / max };
    [h, s, max]
}

pub fn hsv_to_rgb(hsv: [f32; 3]) -> Color32 {
    let h = hsv[0].rem_euclid(1.0) * 6.0;
    let s = hsv[1].clamp(0.0, 1.0);
    let v = hsv[2].clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color32::from_rgb(
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

pub fn parse_hex_color(input: &str) -> Option<Color32> {
    let s = input.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

#[cfg(test)]
mod control_tests {
    use super::*;

    #[test]
    fn default_workspace_mode_is_troqueles() {
        assert_eq!(WorkspaceMode::default(), WorkspaceMode::Troqueles);
    }

    #[test]
    fn swap_and_reset_fill_stroke_colors() {
        let mut s = DesignUiState::default();
        s.set_active_color(Color32::from_rgb(0xff, 0x00, 0x00));
        s.swap_fill_and_stroke();
        assert_eq!(s.style.stroke_color, Color32::from_rgb(0xff, 0x00, 0x00));
        s.reset_default_colors();
        assert_eq!(s.style.fill_color, Color32::WHITE);
        assert_eq!(s.style.stroke_color, Color32::BLACK);
    }

    #[test]
    fn layers_add_duplicate_and_keep_at_least_one() {
        let mut s = DesignUiState::default();
        assert_eq!(s.edit.scene.layers.len(), 1);
        s.delete_selected_layer();
        assert_eq!(s.edit.scene.layers.len(), 1);
        s.add_layer();
        assert_eq!(s.edit.scene.layers.len(), 2);
        s.duplicate_selected_layer();
        assert_eq!(s.edit.scene.layers.len(), 3);
        s.delete_selected_layer();
        assert_eq!(s.edit.scene.layers.len(), 2);
    }

    #[test]
    fn cmyk_and_hex_roundtrip() {
        let c = parse_hex_color("#1E88E5").expect("valid hex");
        assert_eq!(c, Color32::from_rgb(0x1e, 0x88, 0xe5));
        let cmyk = rgb_to_cmyk(Color32::from_rgb(0, 255, 255));
        assert_eq!(cmyk, [100.0, 0.0, 0.0, 0.0]);
        assert_eq!(cmyk_to_rgb(cmyk), Color32::from_rgb(0, 255, 255));
    }

    #[test]
    fn gradient_stops_add_reverse_remove() {
        let mut s = DesignUiState::default();
        assert_eq!(s.style.gradient_stops.len(), 2);
        s.remove_selected_gradient_stop();
        assert_eq!(s.style.gradient_stops.len(), 2);
        s.add_gradient_stop();
        assert_eq!(s.style.gradient_stops.len(), 3);
        s.reverse_gradient_stops();
        assert!((s.style.gradient_stops[0].position - 0.0).abs() < 1e-4);
        s.remove_selected_gradient_stop();
        assert_eq!(s.style.gradient_stops.len(), 2);
    }
}

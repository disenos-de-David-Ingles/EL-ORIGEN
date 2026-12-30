//! Rasterize visible curves only on document or camera changes. egui uploads one
//! premultiplied texture into the existing wgpu renderer, without a second device.
use super::*;
use crate::model::{Camera2D, Vec2};
use craft_geom::{Affine, PathData, PathEl, Rect as Bounds};
use tiny_skia as sk;

#[derive(Default)]
pub(super) struct Cache {
    pub(super) print: Option<projection::Projection>,
    view: Option<(Bounds, u32, u32)>,
    texture: Option<egui::TextureHandle>,
}
impl Cache {
    pub fn invalidate(&mut self) {
        self.view = None;
        self.print = None;
    }
}

fn transform(xf: Affine) -> sk::Transform {
    let [a, b, c, d, e, f] = xf.as_coeffs().map(|n| n as f32);
    sk::Transform::from_row(a, b, c, d, e, f)
}
fn path(data: &PathData) -> Option<sk::Path> {
    let mut b = sk::PathBuilder::new();
    for el in data.to_bezpath().iter() {
        match el {
            PathEl::MoveTo(p) => b.move_to(p.x as f32, p.y as f32),
            PathEl::LineTo(p) => b.line_to(p.x as f32, p.y as f32),
            PathEl::QuadTo(a, p) => b.quad_to(a.x as f32, a.y as f32, p.x as f32, p.y as f32),
            PathEl::CurveTo(a, c, p) => b.cubic_to(
                a.x as f32, a.y as f32, c.x as f32, c.y as f32, p.x as f32, p.y as f32,
            ),
            PathEl::ClosePath => b.close(),
        }
    }
    b.finish()
}
fn blend(mode: BlendMode) -> sk::BlendMode {
    match mode {
        BlendMode::Normal => sk::BlendMode::SourceOver,
        BlendMode::Multiply => sk::BlendMode::Multiply,
        BlendMode::Screen => sk::BlendMode::Screen,
        BlendMode::Overlay => sk::BlendMode::Overlay,
        BlendMode::Darken => sk::BlendMode::Darken,
        BlendMode::Lighten => sk::BlendMode::Lighten,
        BlendMode::SoftLight => sk::BlendMode::SoftLight,
        BlendMode::Difference => sk::BlendMode::Difference,
    }
}
fn color(c: Color32, opacity: f32) -> sk::Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    sk::Color::from_rgba8(r, g, b, (opacity * 0.01 * a as f32).round() as u8)
}
fn gradient(style: &Style, r: Bounds) -> Option<sk::Shader<'static>> {
    let mut points: Vec<_> = style.gradient_stops.iter().collect();
    points.sort_by(|a, b| a.position.total_cmp(&b.position));
    let stops = points
        .into_iter()
        .map(|s| sk::GradientStop::new(s.position, color(s.color, s.opacity)))
        .collect();
    let angle = (style.gradient_angle_deg as f64).to_radians();
    let axis = Affine::translate(r.center().to_vec2()) * Affine::rotate(angle);
    let extent =
        ((r.width() * angle.cos().abs() + r.height() * angle.sin().abs()) * 0.5).max(0.001);
    let aspect = (style.gradient_aspect_pct as f64 * 0.01).max(0.01);
    let origin = sk::Point::from_xy(0., 0.);
    if style.gradient_kind == GradientKind::Radial {
        sk::RadialGradient::new(
            origin,
            0.,
            origin,
            extent as f32,
            stops,
            sk::SpreadMode::Pad,
            transform(axis * Affine::scale_non_uniform(1., aspect)),
        )
    } else {
        let d = (extent * aspect) as f32;
        sk::LinearGradient::new(
            sk::Point::from_xy(-d, 0.),
            sk::Point::from_xy(d, 0.),
            stops,
            sk::SpreadMode::Pad,
            transform(axis),
        )
    }
}

// Inverse-distance interpolation of independently positioned colour points.
fn freeform(style: &Style) -> Option<sk::Pixmap> {
    let mut pix = sk::Pixmap::new(96, 96)?;
    for (n, p) in pix.data_mut().chunks_exact_mut(4).enumerate() {
        let x = (n % 96) as f32 / 95.;
        let y = (n / 96) as f32 / 95.;
        let mut sum = 0.;
        let mut rgba = [0.; 4];
        for stop in &style.gradient_stops {
            let w = 1. / ((x - stop.position).powi(2) + (y - stop.y).powi(2) + 0.00001);
            sum += w;
            for (dst, src) in rgba.iter_mut().zip(stop.color.to_array()) {
                *dst += src as f32 * w * stop.opacity * 0.01;
            }
        }
        p.copy_from_slice(&rgba.map(|v| (v / sum).round() as u8));
    }
    Some(pix)
}

fn draw(pix: &mut sk::Pixmap, data: &PathData, s: &Style, xf: Affine) {
    let Some(path) = path(data) else { return };
    let Some(r) = data.bounds() else { return };
    let tile = if s.gradient_kind == GradientKind::Freeform
        && (s.stroke_kind == PaintKind::Gradient || s.fill_kind == PaintKind::Gradient)
    {
        freeform(s)
    } else {
        None
    };
    for (stroke, visible, kind, c) in [
        (false, s.fill_visible, s.fill_kind, s.fill_color),
        (true, s.stroke_visible, s.stroke_kind, s.stroke_color),
    ] {
        if !visible || kind == PaintKind::None {
            continue;
        }
        let mut paint = sk::Paint::default();
        paint.set_color(color(c, 100.));
        if kind == PaintKind::Gradient {
            if let Some(t) = &tile {
                let map = Affine::translate((r.x0, r.y0))
                    * Affine::scale_non_uniform(
                        r.width().max(0.001) / 96.,
                        r.height().max(0.001) / 96.,
                    );
                paint.shader = sk::Pattern::new(
                    t.as_ref(),
                    sk::SpreadMode::Pad,
                    sk::FilterQuality::Bilinear,
                    1.,
                    transform(map),
                );
            } else if let Some(shader) = gradient(s, r) {
                paint.shader = shader;
            }
        }
        if stroke {
            let pen = sk::Stroke {
                width: s.stroke_width_mm,
                line_cap: sk::LineCap::Round,
                line_join: sk::LineJoin::Round,
                ..Default::default()
            };
            pix.stroke_path(&path, &paint, &pen, transform(xf), None);
        } else {
            pix.fill_path(&path, &paint, sk::FillRule::Winding, transform(xf), None);
        }
    }
}

impl Scene {
    pub(super) fn raster(&self, view: Bounds, w: u32, h: u32) -> Option<sk::Pixmap> {
        let mut pix = sk::Pixmap::new(w, h)?;
        let map = Affine::scale_non_uniform(w as f64 / view.width(), -(h as f64) / view.height())
            * Affine::translate((-view.x0, -view.y1));
        for (_, item) in self.ordered() {
            let g = item.graphic(&self.symbols);
            let s = &g.style;
            let pad = s.stroke_width_mm as f64
                * 0.5
                * item.xf.as_coeffs()[..4]
                    .iter()
                    .map(|v| v * v)
                    .sum::<f64>()
                    .sqrt()
                + view.width() / w as f64;
            let bounds = item.bounds.inflate(pad, pad).intersect(view);
            if bounds.width() <= 0. || bounds.height() <= 0. || s.opacity_pct <= 0. {
                continue;
            }
            let xf = map * item.xf;
            if s.opacity_pct >= 100. && s.blend_mode == BlendMode::Normal && g.mask.is_none() {
                draw(&mut pix, &g.path, s, xf);
                continue;
            }
            // Isolate fill and stroke so object opacity is applied once at overlapping edges.
            let r = map.transform_rect_bbox(bounds).expand();
            let Some(mut tmp) = sk::Pixmap::new(r.width() as u32, r.height() as u32) else {
                continue;
            };
            let local = Affine::translate((-r.x0, -r.y0)) * xf;
            if let Some(mask) = &g.mask {
                if !s.mask_clip {
                    tmp.fill(sk::Color::WHITE);
                }
                draw(&mut tmp, &mask.path, &mask.style, local);
                let mut alpha = sk::Mask::from_pixmap(tmp.as_ref(), sk::MaskType::Luminance);
                if s.mask_invert {
                    alpha.invert();
                }
                tmp.fill(sk::Color::TRANSPARENT);
                draw(&mut tmp, &g.path, s, local);
                tmp.apply_mask(&alpha);
            } else {
                draw(&mut tmp, &g.path, s, local);
            }
            pix.draw_pixmap(
                r.x0 as i32,
                r.y0 as i32,
                tmp.as_ref(),
                &sk::PixmapPaint {
                    opacity: s.opacity_pct * 0.01,
                    blend_mode: blend(s.blend_mode),
                    ..Default::default()
                },
                sk::Transform::identity(),
                None,
            );
        }
        Some(pix)
    }
}
impl DesignUiState {
    pub(crate) fn draw(&mut self, p: &egui::Painter, r: Rect, cam: &Camera2D, editing: bool) {
        let e = &mut self.edit;
        if editing {
            for (idx, b) in e.scene.boards.iter().enumerate() {
                let a = cam.world_to_screen(r, Vec2::new(b.rect.x0, b.rect.y1));
                let z = cam.world_to_screen(r, Vec2::new(b.rect.x1, b.rect.y0));
                let col = if idx == e.board {
                    Color32::LIGHT_BLUE
                } else {
                    Color32::GRAY
                };
                p.rect_stroke(
                    Rect::from_two_pos(a, z),
                    0.,
                    Stroke::new(1.5_f32, col),
                    StrokeKind::Outside,
                );
                p.text(
                    a - vec2(0., 4.),
                    Align2::LEFT_BOTTOM,
                    &b.name,
                    FontId::proportional(12.),
                    col,
                );
            }
        }
        if e.scene.items.is_empty() {
            e.cache = Cache::default();
            return;
        }
        if r.width() < 1. || r.height() < 1. {
            return;
        }
        let a = cam.screen_to_world(r, r.left_bottom());
        let b = cam.screen_to_world(r, r.right_top());
        let view = Bounds::new(a.x, a.y, b.x, b.y);
        let max_side = p.ctx().input(|i| i.max_texture_side.min(4096)) as f32;
        let scale = p
            .ctx()
            .pixels_per_point()
            .min(max_side / r.width().max(r.height()))
            .min((4_194_304. / r.area()).sqrt());
        let w = (r.width() * scale).round().max(1.) as u32;
        let h = (r.height() * scale).round().max(1.) as u32;
        if e.cache.view != Some((view, w, h)) {
            let Some(pix) = e.scene.raster(view, w, h) else {
                return;
            };
            let image =
                egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pix.data());
            if let Some(t) = &mut e.cache.texture {
                t.set(image, egui::TextureOptions::LINEAR)
            } else {
                e.cache.texture = Some(p.ctx().load_texture(
                    "Diseño",
                    image,
                    egui::TextureOptions::LINEAR,
                ));
            }
            e.cache.view = Some((view, w, h));
        }
        if let Some(t) = &e.cache.texture {
            p.image(
                t.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
    }
}
pub(super) fn straight_rgba(pix: sk::Pixmap) -> Vec<u8> {
    let mut rgba = pix.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    rgba
}

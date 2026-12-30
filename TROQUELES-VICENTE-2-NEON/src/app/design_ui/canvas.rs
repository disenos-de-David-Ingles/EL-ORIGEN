use super::*;
use crate::model::{Camera2D, Vec2 as World};
use craft_geom::{shapes, Affine, Anchor, BezPath, PathData, Point, Rect as Bounds, SubPath, Vec2};
use std::sync::Arc;
use DesignTool::{Rect as Rectangle, *};

pub(super) struct Gesture {
    start: Point,
    end: Point,
    tool: DesignTool,
    points: Vec<Point>,
    node: Option<(usize, usize, usize, u8)>,
    marquee: bool,
}

fn world(cam: &Camera2D, r: egui::Rect, p: Pos2) -> Point {
    let v = cam.screen_to_world(r, p);
    Point::new(v.x, v.y)
}
fn screen(cam: &Camera2D, r: egui::Rect, p: Point) -> Pos2 {
    cam.world_to_screen(r, World::new(p.x, p.y))
}

fn preview(
    p: &egui::Painter,
    cam: &Camera2D,
    r: egui::Rect,
    path: &PathData,
    xf: Affine,
    stroke: Stroke,
) {
    let mut pts = Vec::new();
    craft_geom::flatten(xf * path.to_bezpath(), 0.45 / cam.zoom, |el| match el {
        craft_geom::PathEl::MoveTo(pt) => {
            if pts.len() > 1 {
                p.add(Shape::line(std::mem::take(&mut pts), stroke));
            }
            pts.clear();
            pts.push(screen(cam, r, pt));
        }
        craft_geom::PathEl::LineTo(pt) => pts.push(screen(cam, r, pt)),
        craft_geom::PathEl::ClosePath => {
            if let Some(&pt) = pts.first() {
                pts.push(pt);
            }
        }
        _ => {}
    });
    if pts.len() > 1 {
        p.add(Shape::line(pts, stroke));
    }
}

struct Outline(BezPath);
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((x as f64, y as f64));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((x as f64, y as f64));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to((a as f64, b as f64), (x as f64, y as f64));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.curve_to(
            (a as f64, b as f64),
            (c as f64, d as f64),
            (x as f64, y as f64),
        );
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}
pub(super) fn letters(text: &str, size: f64, origin: Point) -> Option<PathData> {
    let font = ttf_parser::Face::parse(epaint_default_fonts::UBUNTU_LIGHT, 0).ok()?;
    let scale = size / font.units_per_em() as f64;
    let mut x = origin.x;
    let mut path = PathData::default();
    for ch in text.chars() {
        let id = font.glyph_index(ch).or_else(|| font.glyph_index('?'))?;
        let mut outline = Outline(BezPath::new());
        font.outline_glyph(id, &mut outline);
        let xf = Affine::translate((x, origin.y)) * Affine::scale(scale);
        path.subpaths
            .extend(PathData::from_bezpath(&(xf * outline.0)).subpaths);
        x += font.glyph_hor_advance(id).unwrap_or_default() as f64 * scale;
    }
    (!path.is_empty()).then_some(path)
}
fn pen_path(nodes: &[Anchor], smooth: bool, closed: bool) -> PathData {
    let mut sub = SubPath::new(nodes.to_vec(), closed);
    if smooth {
        for i in 0..nodes.len() {
            sub.smooth_anchor(i);
        }
    }
    PathData::single(sub)
}
impl Gesture {
    fn path(&self) -> PathData {
        let r = Bounds::from_points(self.start, self.end);
        match self.tool {
            Rectangle | Artboard => shapes::rectangle(r),
            Ellipse => shapes::ellipse(r),
            Brush | Pencil => {
                let mut pts = self.points.clone();
                if pts.last() != Some(&self.end) {
                    pts.push(self.end);
                }
                if self.tool == Pencil || pts.len() < 3 {
                    return PathData::single(SubPath::polyline(&pts, false));
                }
                let curves = craft_pathops::fit_cubics(
                    &pts,
                    (pts[1] - pts[0]).normalize(),
                    (pts[pts.len() - 2] - self.end).normalize(),
                    0.15,
                );
                let mut b = BezPath::new();
                b.move_to(self.start);
                for c in curves {
                    b.curve_to(c.p1, c.p2, c.p3);
                }
                PathData::from_bezpath(&b)
            }
            _ => shapes::line(self.start, self.end),
        }
    }
    fn transform(&self, center: Point) -> Affine {
        let a = self.start - center;
        let b = self.end - center;
        let local = match self.tool {
            Rotate => Affine::rotate(b.atan2() - a.atan2()),
            Scale => Affine::scale((b.hypot() / a.hypot().max(0.001)).clamp(0.01, 100.)),
            _ => return Affine::translate(self.end - self.start),
        };
        Affine::translate(center.to_vec2()) * local * Affine::translate(-center.to_vec2())
    }
}
impl DesignUiState {
    pub(crate) fn finish_pen(&mut self, closed: bool, status: &mut String) {
        if self.edit.pen.len() < 2 {
            return;
        }
        let path = pen_path(&self.edit.pen, self.active_tool == Curvature, closed);
        self.edit.pen.clear();
        self.add_path(path, None, status);
    }
    pub(crate) fn keys(&mut self, ctx: &egui::Context, status: &mut String) {
        if ctx.wants_keyboard_input() {
            return;
        }
        use egui::Key;
        ctx.input(|i| {
            for event in &i.events {
                let (key, m) = match event {
                    egui::Event::Copy => {
                        self.copy();
                        continue;
                    }
                    egui::Event::Cut => {
                        self.copy();
                        self.delete_selection();
                        continue;
                    }
                    egui::Event::Paste(_) => {
                        self.paste();
                        continue;
                    }
                    egui::Event::Key {
                        key,
                        modifiers,
                        pressed: true,
                        ..
                    } => (*key, *modifiers),
                    _ => continue,
                };
                if m.command || m.ctrl {
                    match key {
                        Key::Z | Key::Y => self.history(key == Key::Y || m.shift),
                        Key::A => {
                            let e = &mut self.edit;
                            e.selected = e
                                .scene
                                .ordered()
                                .filter(|(_, i)| e.scene.editable(i.layer))
                                .map(|(n, _)| n)
                                .collect();
                            self.sync_selection();
                        }
                        Key::D => {
                            self.copy();
                            self.paste();
                        }
                        Key::C if !i.events.iter().any(|e| matches!(e, egui::Event::Copy)) => {
                            self.copy()
                        }
                        Key::V if !i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))) => {
                            self.paste()
                        }
                        _ => {}
                    }
                    continue;
                }
                if m.alt {
                    continue;
                }
                let tool = match key {
                    Key::V => Select,
                    Key::A => DirectSelect,
                    Key::P => Pen,
                    Key::T => Text,
                    Key::Backslash => Line,
                    Key::M => Rectangle,
                    Key::L => Ellipse,
                    Key::B => Brush,
                    Key::N => Pencil,
                    Key::E if m.shift => Eraser,
                    Key::R => Rotate,
                    Key::S => Scale,
                    Key::G => Gradient,
                    Key::I => Eyedropper,
                    Key::H => Hand,
                    Key::Z => Zoom,
                    Key::O if m.shift => Artboard,
                    Key::Backtick if m.shift => Curvature,
                    Key::Enter => {
                        self.finish_pen(false, status);
                        continue;
                    }
                    Key::Escape => {
                        self.cancel();
                        self.edit.selected.clear();
                        continue;
                    }
                    Key::Delete | Key::Backspace => {
                        if self.edit.pen.pop().is_none() {
                            self.delete_selection();
                        }
                        continue;
                    }
                    Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => {
                        let step = if m.shift { 10. } else { 1. };
                        self.transform(Affine::translate(match key {
                            Key::ArrowUp => (0., step),
                            Key::ArrowDown => (0., -step),
                            Key::ArrowLeft => (-step, 0.),
                            _ => (step, 0.),
                        }));
                        continue;
                    }
                    _ => continue,
                };
                self.cancel();
                self.active_tool = tool;
                self.editing_gradient = tool == Gradient;
                *status = tool.label().into();
            }
        });
    }
    fn pick_node(&self, p: Point, tol: f64) -> Option<(usize, usize, usize, u8)> {
        let e = &self.edit;
        for &idx in &e.selected {
            let i = &e.scene.items[idx];
            for (sub, n, a) in i.graphic(&e.scene.symbols).path.anchors() {
                for (k, v) in [a.p, a.h_in, a.h_out].into_iter().enumerate() {
                    if (i.xf * v).distance(p) < tol {
                        return Some((idx, sub, n, k as u8));
                    }
                }
            }
        }
        None
    }
    fn begin(&mut self, p: Point, tol: f64, shift: bool, status: &mut String) {
        let tool = self.active_tool;
        let mut drag = Gesture {
            start: p,
            end: p,
            tool,
            points: vec![p],
            node: None,
            marquee: false,
        };
        if tool == DirectSelect {
            drag.node = self.pick_node(p, tol);
        }
        match tool {
            Select | DirectSelect if drag.node.is_none() => {
                let hit = self.edit.scene.hit(p, tol);
                let sel = &mut self.edit.selected;
                if let Some(idx) = hit {
                    if !shift && !sel.contains(&idx) {
                        sel.clear();
                    }
                    if shift && sel.contains(&idx) {
                        sel.remove(&idx);
                    } else {
                        sel.insert(idx);
                    }
                    self.sync_selection();
                    if tool == DirectSelect {
                        drag.node = self.pick_node(p, tol);
                    }
                } else {
                    if !shift {
                        sel.clear();
                    }
                    drag.marquee = true;
                }
            }
            Gradient | Rotate | Scale if self.edit.selected.is_empty() => {
                if let Some(n) = self.edit.scene.hit(p, tol) {
                    self.edit.selected.insert(n);
                    self.sync_selection();
                } else {
                    *status = "Selecciona primero un objeto.".into();
                    return;
                }
            }
            Eyedropper => {
                if let Some(n) = self.edit.scene.hit(p, tol) {
                    let before = self.style.clone();
                    self.style = self.edit.scene.items[n]
                        .graphic(&self.edit.scene.symbols)
                        .style
                        .clone();
                    self.sync_color_controls_from_target();
                    if !self.edit.selected.is_empty() {
                        self.checkpoint();
                        let e = &mut self.edit;
                        for &n in &e.selected {
                            e.scene.items[n]
                                .detach(&e.scene.symbols)
                                .style
                                .clone_from(&self.style);
                        }
                    } else if self.style == before {
                        *status = "Misma apariencia.".into();
                    }
                }
                return;
            }
            Text => {
                if let Some(path) = letters(&self.edit.text, self.edit.text_size, p) {
                    self.add_path(
                        path,
                        Some((self.edit.text.clone(), self.edit.text_size)),
                        status,
                    );
                } else {
                    *status = "Escribe el texto en la barra superior.".into();
                }
                return;
            }
            Pen | Curvature if self.edit.pen.len() >= 3 && self.edit.pen[0].p.distance(p) < tol => {
                self.finish_pen(true, status);
                return;
            }
            _ => {}
        }
        self.edit.gesture = Some(drag);
    }
    fn commit(&mut self, d: Gesture, tol: f64, status: &mut String) {
        let dist = d.start.distance(d.end);
        if matches!(d.tool, Pen | Curvature) {
            if self
                .edit
                .pen
                .last()
                .is_none_or(|a| a.p.distance(d.start) > tol * 0.25)
            {
                self.edit.pen.push(if dist > tol * 0.3 {
                    Anchor::smooth(d.start, d.end)
                } else {
                    Anchor::corner(d.start)
                });
            }
            return;
        }
        if d.tool == Eraser {
            let e = &mut self.edit;
            let ids = d
                .points
                .iter()
                .chain([&d.end])
                .filter_map(|&p| e.scene.hit(p, tol))
                .collect();
            e.selected = ids;
            self.delete_selection();
            return;
        }
        if dist < tol * 0.25 && d.points.len() < 2 {
            return;
        }
        let r = Bounds::from_points(d.start, d.end);
        if d.marquee {
            let e = &mut self.edit;
            for (n, item) in e.scene.ordered() {
                if e.scene.editable(item.layer) && r.contains_rect(item.bounds) {
                    e.selected.insert(n);
                }
            }
            self.sync_selection();
            return;
        }
        if let Some((n, sub, a, k)) = d.node {
            if !self.edit.selected.contains(&n) {
                return;
            }
            self.checkpoint();
            let e = &mut self.edit;
            let i = &mut e.scene.items[n];
            let pos = i.xf.inverse() * d.end;
            let g = i.detach(&e.scene.symbols);
            g.text = None;
            if let Some(anchor) = Arc::make_mut(&mut g.path).anchor_mut(sub, a) {
                if k == 0 {
                    anchor.translate(pos - anchor.p)
                } else {
                    anchor.set_handle(k == 2, pos, true)
                }
            }
            i.refresh(&e.scene.symbols);
            return;
        }
        match d.tool {
            Select | DirectSelect | Scale | Rotate => {
                if let Some(b) = self.bounds() {
                    self.transform(d.transform(b.center()));
                }
            }
            Gradient => {
                let Some(b) = self.bounds() else { return };
                let angle = (d.end - d.start).atan2();
                let width = b.width() * angle.cos().abs() + b.height() * angle.sin().abs();
                self.style.gradient_angle_deg = angle.to_degrees() as f32;
                self.style.gradient_aspect_pct =
                    (100. * dist / width.max(0.001)).clamp(1., 500.) as f32;
                self.set_active_paint_kind(PaintKind::Gradient);
                self.checkpoint();
                let e = &mut self.edit;
                for &n in &e.selected {
                    let s = &mut e.scene.items[n].detach(&e.scene.symbols).style;
                    s.gradient_angle_deg = self.style.gradient_angle_deg;
                    s.gradient_aspect_pct = self.style.gradient_aspect_pct;
                    s.gradient_kind = self.style.gradient_kind;
                    s.gradient_stops.clone_from(&self.style.gradient_stops);
                    match self.paint_target {
                        PaintTarget::Fill => s.fill_kind = PaintKind::Gradient,
                        PaintTarget::Stroke => s.stroke_kind = PaintKind::Gradient,
                    }
                }
            }
            Artboard => {
                if r.area() > 0. {
                    self.add_board(r);
                }
            }
            Brush | Pencil | Line | Ellipse | Rectangle => {
                if matches!(d.tool, Ellipse | Rectangle) && r.area() == 0. {
                    return;
                }
                self.add_path(d.path(), None, status);
            }
            _ => {}
        }
    }

    pub(crate) fn input(&mut self, resp: &Response, cam: &mut Camera2D, status: &mut String) {
        let r = resp.rect;
        let ctx = &resp.ctx;
        if let Some(b) = self.edit.focus.take() {
            cam.center = World::new(b.center().x, b.center().y);
            cam.zoom = (0.86
                * (r.width() as f64 / b.width().max(1.))
                    .min(r.height() as f64 / b.height().max(1.)))
            .clamp(0.05, 300.);
        }
        let (scroll, shift, alt, space, delta, origin, pos, down) = ctx.input(|i| {
            (
                i.smooth_scroll_delta.y,
                i.modifiers.shift,
                i.modifiers.alt,
                i.key_down(egui::Key::Space),
                i.pointer.delta(),
                i.pointer.press_origin(),
                i.pointer.interact_pos(),
                i.pointer.primary_down(),
            )
        });
        if resp.hovered() {
            ctx.set_cursor_icon(match self.active_tool {
                Select | DirectSelect => CursorIcon::Default,
                Hand => CursorIcon::Grab,
                Zoom => {
                    if alt {
                        CursorIcon::ZoomOut
                    } else {
                        CursorIcon::ZoomIn
                    }
                }
                _ => CursorIcon::Crosshair,
            });
            if let Some(p) = pos {
                if scroll.abs() > 0.01 {
                    cam.zoom_at(r, p, (scroll as f64 * 0.004).exp());
                }
                if self.active_tool == Zoom && resp.clicked() {
                    cam.zoom_at(r, p, if alt { 0.65 } else { 1.5 });
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Middle)
            || ((space || self.active_tool == Hand)
                && resp.dragged_by(egui::PointerButton::Primary))
        {
            self.edit.gesture = None;
            cam.center.x -= delta.x as f64 / cam.zoom;
            cam.center.y += delta.y as f64 / cam.zoom;
            return;
        }
        if matches!(self.active_tool, Hand | Zoom) || space {
            return;
        }
        if resp.secondary_clicked() {
            self.finish_pen(false, status);
            return;
        }
        let tol = 6. / cam.zoom;
        if resp.drag_started_by(egui::PointerButton::Primary)
            || resp.clicked_by(egui::PointerButton::Primary)
        {
            if let Some(p) = origin
                .or(resp.interact_pointer_pos())
                .filter(|p| r.contains(*p))
            {
                self.begin(world(cam, r, p), tol, shift, status);
            }
        }
        if let Some(g) = self.edit.gesture.as_mut() {
            if let Some(p) = pos {
                g.end = world(cam, r, p);
                if shift && matches!(g.tool, Rectangle | Ellipse) {
                    let d = g.end - g.start;
                    let size = d.x.abs().max(d.y.abs());
                    g.end = g.start + Vec2::new(d.x.signum() * size, d.y.signum() * size);
                } else if shift && g.tool == Line {
                    g.end = g.start + craft_geom::constrain_angle(g.end - g.start, 45.);
                }
                if matches!(g.tool, Brush | Pencil | Eraser)
                    && g.points
                        .last()
                        .is_some_and(|p| p.distance(g.end) > 1.5 / cam.zoom)
                {
                    g.points.push(g.end);
                }
            }
        }
        if !down || resp.drag_stopped_by(egui::PointerButton::Primary) {
            if let Some(d) = self.edit.gesture.take() {
                self.commit(d, tol, status);
            }
        }
        if resp.double_clicked() {
            self.finish_pen(false, status);
        }
    }
    pub(crate) fn handles(&self, p: &egui::Painter, r: egui::Rect, cam: &Camera2D) {
        let e = &self.edit;
        let blue = Color32::from_rgb(35, 178, 255);
        let stroke = Stroke::new(1.35_f32, blue);
        let at = |pt| screen(cam, r, pt);
        let frame = |b: Bounds| {
            p.rect_stroke(
                egui::Rect::from_two_pos(at(b.origin()), at(Point::new(b.x1, b.y1))),
                0.,
                stroke,
                StrokeKind::Outside,
            );
        };
        for &idx in &e.selected {
            let i = &e.scene.items[idx];
            let g = i.graphic(&e.scene.symbols);
            if self.active_tool == DirectSelect {
                preview(p, cam, r, &g.path, i.xf, stroke);
                for (_, _, a) in g.path.anchors() {
                    let center = at(i.xf * a.p);
                    for h in [a.h_in, a.h_out] {
                        if h != a.p {
                            let pt = at(i.xf * h);
                            p.line_segment([center, pt], stroke);
                            p.circle_filled(pt, 3., blue);
                        }
                    }
                    p.rect_filled(egui::Rect::from_center_size(center, vec2(6., 6.)), 1., blue);
                }
            } else {
                frame(i.bounds);
            }
        }
        if !e.pen.is_empty() {
            preview(
                p,
                cam,
                r,
                &pen_path(&e.pen, self.active_tool == Curvature, false),
                Affine::IDENTITY,
                stroke,
            );
            for a in &e.pen {
                p.circle_filled(at(a.p), 3.5, blue);
            }
            if let (Some(a), Some(mouse)) = (
                e.pen.last(),
                p.ctx().pointer_hover_pos().filter(|v| r.contains(*v)),
            ) {
                p.line_segment([at(a.p), mouse], stroke);
            }
        }
        let Some(d) = &e.gesture else { return };
        if d.marquee {
            frame(Bounds::from_points(d.start, d.end));
        } else if let Some((idx, _, _, _)) = d.node {
            if e.selected.contains(&idx) {
                p.line_segment([at(d.start), at(d.end)], stroke);
                p.circle_filled(at(d.end), 4., blue);
            }
        } else if matches!(d.tool, Select | DirectSelect | Scale | Rotate) {
            if let Some(b) = self.bounds() {
                for &n in &e.selected {
                    let i = &e.scene.items[n];
                    preview(
                        p,
                        cam,
                        r,
                        &i.graphic(&e.scene.symbols).path,
                        d.transform(b.center()) * i.xf,
                        stroke,
                    );
                }
            }
        } else if matches!(d.tool, Brush | Pencil | Eraser) {
            p.add(Shape::line(
                d.points.iter().copied().map(at).collect(),
                stroke,
            ));
        } else {
            preview(p, cam, r, &d.path(), Affine::IDENTITY, stroke);
        }
    }
}

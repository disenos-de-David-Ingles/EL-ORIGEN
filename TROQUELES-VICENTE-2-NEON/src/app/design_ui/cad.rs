use super::*;
use crate::{
    model::{BezierNode, BezierPath, Document, StrokeKind as Kind, Vec2},
    planar::PlanarGraph,
};
use craft_geom::{PathData, Point, SubPath};

impl DesignUiState {
    pub(crate) fn bridge(
        &mut self,
        ui: &mut Ui,
        doc: &mut Document,
        editable: bool,
        status: &mut String,
    ) -> bool {
        let mut copied = false;
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(self.edit.trace, "Calcar cara")
                .on_hover_text("Crea un objeto a partir de una cara del troquel y sus ventanas")
                .clicked()
            {
                let trace = !self.edit.trace;
                self.cancel();
                self.edit.trace = trace;
                if trace {
                    *status = "Haz clic dentro de una cara del troquel. Esc para cancelar.".into();
                }
            }
            if ui
                .add_enabled(
                    editable && !self.edit.selected.is_empty(),
                    egui::Button::new("Copiar al CAD"),
                )
                .on_hover_text(
                    "Crea curvas de referencia editables en Troqueles, sin añadir cortes",
                )
                .clicked()
            {
                copied = self.copy_to_cad(doc) > 0;
                *status = if copied {
                    "Curvas copiadas como referencias CAD. Deshacer en Troqueles."
                } else {
                    "No hay curvas de tamaño suficiente."
                }
                .into();
            }
        });
        copied
    }
    pub(crate) fn trace_face(
        &mut self,
        resp: &Response,
        cam: &crate::model::Camera2D,
        planar: &PlanarGraph,
        status: &mut String,
    ) -> bool {
        if !self.edit.trace {
            return false;
        }
        if resp.hovered() {
            resp.ctx.set_cursor_icon(CursorIcon::Crosshair);
        }
        if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.clicked()) {
            let id = planar.face_at_point(cam.screen_to_world(resp.rect, p));
            let Some(face) = planar.faces.iter().find(|f| Some(f.id) == id) else {
                *status = "Elige una cara cerrada del cartón.".into();
                return true;
            };
            let contour = |pts: &[Vec2]| {
                SubPath::polyline(
                    &pts.iter().map(|p| Point::new(p.x, p.y)).collect::<Vec<_>>(),
                    true,
                )
            };
            let outer = contour(&face.polygon);
            let winding = outer.signed_area().signum();
            let mut paths = vec![outer];
            for points in &face.holes {
                let mut hole = contour(points);
                if hole.signed_area().signum() == winding {
                    hole.reverse();
                }
                paths.push(hole);
            }
            self.add_path(PathData::new(paths), None, status);
            self.edit.trace = false;
            self.active_tool = DesignTool::Select;
        }
        true
    }
    pub(super) fn copy_to_cad(&self, doc: &mut Document) -> usize {
        let e = &self.edit;
        if e.selected.is_empty() {
            return 0;
        }
        doc.push_undo();
        let mut copied = 0;
        for &idx in &e.selected {
            let i = &e.scene.items[idx];
            let g = i.graphic(&e.scene.symbols);
            let world = |p: Point| {
                let v = i.xf * p;
                Vec2::new(v.x, v.y)
            };
            for sub in &g.path.subpaths {
                if sub.anchors.len() < 2 {
                    continue;
                }
                let nodes = sub
                    .anchors
                    .iter()
                    .map(|a| BezierNode {
                        anchor: world(a.p),
                        handle_in: a.has_in().then(|| world(a.h_in)),
                        handle_out: a.has_out().then(|| world(a.h_out)),
                    })
                    .collect();
                let id = doc.alloc_id();
                doc.bezier_paths.push(BezierPath {
                    id,
                    kind: Kind::Reference,
                    stroke_color: None,
                    nodes,
                    closed: sub.closed,
                });
                if crate::geometry::rebuild_bezier_segments(doc, id) > 0 {
                    copied += 1;
                } else {
                    doc.bezier_paths.pop();
                }
            }
        }
        if copied == 0 {
            doc.undo();
        }
        copied
    }
}

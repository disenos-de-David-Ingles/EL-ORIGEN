use super::*;
use craft_geom::{shapes, Affine, Point, Rect as Bounds};
use craft_pathops::PathfinderOp;
use std::sync::Arc;

fn rect(s: &mut DesignUiState, x: f64) {
    s.add_path(
        shapes::rectangle(Bounds::new(x, 0., x + 20., 10.)),
        None,
        &mut String::new(),
    );
}

#[test]
fn boolean_curves_hit_test_history_and_shared_geometry() {
    let mut s = DesignUiState::default();
    rect(&mut s, 0.);
    let original = s.edit.scene.items[0].graphic(&[]).path.clone();
    s.add_path(
        shapes::ellipse(Bounds::new(10., 0., 30., 10.)),
        None,
        &mut String::new(),
    );
    s.edit.selected.insert(0);
    s.pathfinder(PathfinderOp::MinusFront, &mut String::new());
    assert_eq!(s.edit.scene.items.len(), 1);
    let at = |x| Point::new(x, 5.);
    assert!(s.edit.scene.hit(at(3.), 0.01).is_some());
    assert!(s.edit.scene.hit(at(15.), 0.01).is_none());
    assert!(s.edit.scene.items[0]
        .graphic(&[])
        .path
        .anchors()
        .any(|(_, _, a)| a.has_in() || a.has_out()));
    s.history(false);
    assert_eq!(s.edit.scene.items.len(), 2);
    assert!(Arc::ptr_eq(
        &original,
        &s.edit.scene.items[0].graphic(&[]).path
    ));
    s.history(true);
    assert_eq!(s.edit.scene.items.len(), 1);
}
#[test]
fn align_to_board_distribute_and_protect_layers() {
    let mut s = DesignUiState::default();
    for x in [0., 12., 60.] {
        rect(&mut s, x);
    }
    s.edit.selected.extend(0..3);
    s.align(false, 3);
    assert_eq!(s.edit.scene.items[1].bounds.x0, 30.);
    s.add_board(Bounds::new(-10., -50., 100., 100.));
    s.edit.align_board = true;
    s.align(true, 2);
    assert!(s.edit.scene.items.iter().all(|i| i.bounds.y1 == 100.));
    s.duplicate_selected_layer();
    assert_eq!(s.edit.scene.items.len(), 6);
    s.toggle_layer(2, false);
    s.toggle_layer(1, true);
    assert!(s.edit.scene.hit(Point::new(5., 95.), 0.1).is_none());
    s.toggle_layer(2, false);
    assert!(s.edit.scene.hit(Point::new(5., 95.), 0.1).is_some());
}
#[test]
fn symbols_attributes_and_editable_text_roundtrip() {
    let mut s = DesignUiState::default();
    s.style.attr_note = "Pliegue".into();
    s.style.overprint_fill = true;
    s.add_path(
        canvas::letters("Estuche", 12., Point::ORIGIN).unwrap(),
        Some(("Estuche".into(), 12.)),
        &mut String::new(),
    );
    s.define_symbol(None);
    s.instance(0, &mut String::new());
    s.transform(Affine::translate((50., 0.)));
    let mut doc: Scene =
        serde_json::from_slice(&serde_json::to_vec(&s.snapshot().unwrap()).unwrap()).unwrap();
    doc.validate().unwrap();
    let (a, b) = (&doc.items[0], &doc.items[1]);
    assert!(b.bounds.x0 > a.bounds.x1);
    let g = a.graphic(&doc.symbols);
    assert!(std::ptr::eq(g, b.graphic(&doc.symbols)));
    assert!(g.style.overprint_fill);
    assert_eq!(g.style.attr_note, "Pliegue");
    assert_eq!(g.text.as_ref().unwrap().0, "Estuche");
    doc.symbols.clear();
    assert!(doc.validate().is_err());
}
#[test]
fn pixels_match_gradient_blending_and_opacity_mask() {
    let mut s = DesignUiState::default();
    s.style.stroke_visible = false;
    s.style.fill_kind = PaintKind::Gradient;
    let view = Bounds::new(0., 0., 20., 10.);
    rect(&mut s, 0.);
    let pix = s.edit.scene.raster(view, 100, 50).unwrap();
    assert!(pix.pixel(10, 25).unwrap().red() > pix.pixel(90, 25).unwrap().red());
    s.style.fill_kind = PaintKind::Solid;
    s.style.fill_color = Color32::RED;
    s.style.opacity_pct = 50.;
    s.style.blend_mode = BlendMode::Multiply;
    rect(&mut s, 10.);
    let pix = s.edit.scene.raster(view, 100, 50).unwrap();
    assert!(pix.pixel(60, 25).unwrap().red() > pix.pixel(60, 25).unwrap().blue());
    s.edit.selected.insert(0);
    s.toggle_mask(&mut String::new());
    let pix = s.edit.scene.raster(view, 100, 50).unwrap();
    assert_eq!(pix.pixel(10, 25).unwrap().alpha(), 0);
    assert!(pix.pixel(80, 25).unwrap().alpha() > 0);
    s.toggle_mask(&mut String::new());
    assert_eq!(s.edit.scene.items.len(), 2);
}

#[test]
fn cad_transfer_preserves_handles_scale_and_never_introduces_cut_lines() {
    use crate::model::{Document, StrokeKind};
    let mut s = DesignUiState::default();
    s.add_path(
        shapes::ellipse(Bounds::new(0., 0., 40., 20.)),
        None,
        &mut String::new(),
    );
    s.transform(Affine::translate((47., 12.)));
    let mut doc = Document::new();
    assert_eq!(s.copy_to_cad(&mut doc), 1);
    assert!(doc.bezier_paths[0]
        .nodes
        .iter()
        .any(|a| a.handle_in.is_some()));
    assert!(doc
        .segments
        .iter()
        .all(|s| s.kind == StrokeKind::Reference && s.p1.x >= 47. - 1e-6));
    doc.undo();
    assert!(doc.segments.is_empty() && doc.bezier_paths.is_empty());
}
#[test]
fn folded_texture_uses_die_bounds_not_screen_coordinates() {
    use crate::model::Vec2;
    let mut s = DesignUiState::default();
    s.style.stroke_visible = false;
    s.style.fill_color = Color32::RED;
    rect(&mut s, 0.);
    let bbox = Some((Vec2::new(0., -10.), Vec2::new(40., 10.)));
    s.prepare_projection(None, bbox, None);
    let p = s.projection().unwrap();
    let pixel = |x: usize, y: usize| {
        let off = (y * p.width as usize + x) * 4;
        &p.pixels[off..off + 4]
    };
    assert_eq!(pixel(100, 100), [255, 0, 0, 255]);
    assert_eq!(pixel(100, 900), [0, 0, 0, 0]);
    assert_eq!(pixel(1600, 100), [0, 0, 0, 0]);
    s.delete_selection();
    assert!(s.projection().is_none());
}

#[test]
fn opacity_changes_preserve_distinct_fills_and_coalesce_one_drag() {
    let mut s = DesignUiState::default();
    s.style.fill_color = Color32::RED;
    rect(&mut s, 0.);
    s.style.fill_color = Color32::GREEN;
    rect(&mut s, 30.);
    s.edit.selected.insert(0);
    let ctx = egui::Context::default();
    let press = egui::Event::PointerButton {
        pos: Pos2::ZERO,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = ctx.run(
        egui::RawInput {
            events: vec![press],
            ..Default::default()
        },
        |ctx| {
            for opacity in [90., 80., 25.] {
                let before = s.style.clone();
                s.style.opacity_pct = opacity;
                s.finish_panels(Some(before), s.active_tool, ctx);
            }
        },
    );
    let items = &s.edit.scene.items;
    assert_eq!(items[0].graphic(&[]).style.fill_color, Color32::RED);
    assert_eq!(items[1].graphic(&[]).style.fill_color, Color32::GREEN);
    assert!(items
        .iter()
        .all(|i| i.graphic(&[]).style.opacity_pct == 25.));
    s.history(false);
    assert!(s
        .edit
        .scene
        .items
        .iter()
        .all(|i| i.graphic(&[]).style.opacity_pct == 100.));
}

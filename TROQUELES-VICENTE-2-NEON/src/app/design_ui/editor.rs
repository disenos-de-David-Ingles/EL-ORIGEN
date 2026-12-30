//! Document space is the CAD world in mm (positive Y up). Selection and GPU data are per tab.
use super::*;
use craft_geom::{hit, Affine, FillRule, PathData, Point, Rect as Bounds, Vec2};
use craft_pathops::{PathfinderOp, Shape as Operand};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::Arc,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Graphic {
    pub path: Arc<PathData>,
    pub style: Style,
    pub mask: Option<Arc<Mask>>,
    pub text: Option<(String, f64)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Mask {
    pub path: PathData,
    pub style: Style,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) enum Source {
    Local(Arc<Graphic>),
    Symbol(usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Item {
    pub layer: u64,
    pub source: Source,
    pub xf: Affine,
    #[serde(skip)]
    pub bounds: Bounds,
}
impl Item {
    pub fn new(layer: u64, graphic: Graphic) -> Self {
        Self {
            layer,
            bounds: graphic.path.bounds().unwrap_or_default(),
            source: Source::Local(Arc::new(graphic)),
            xf: Affine::IDENTITY,
        }
    }
    pub fn graphic<'a>(&'a self, symbols: &'a [Symbol]) -> &'a Graphic {
        match &self.source {
            Source::Local(g) => g,
            Source::Symbol(id) => &symbols[*id].graphic,
        }
    }
    pub fn detach(&mut self, symbols: &[Symbol]) -> &mut Graphic {
        if let Source::Symbol(id) = self.source {
            self.source = Source::Local(symbols[id].graphic.clone());
        }
        match &mut self.source {
            Source::Local(g) => Arc::make_mut(g),
            Source::Symbol(_) => unreachable!(),
        }
    }
    pub fn refresh(&mut self, symbols: &[Symbol]) {
        self.bounds = self
            .graphic(symbols)
            .path
            .transformed(self.xf)
            .bounds()
            .unwrap_or_default();
    }
    pub fn transform(&mut self, xf: Affine, symbols: &[Symbol]) {
        self.xf = xf * self.xf;
        if xf.as_coeffs()[1] == 0. && xf.as_coeffs()[2] == 0. {
            self.bounds = xf.transform_rect_bbox(self.bounds);
        } else {
            self.refresh(symbols);
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Symbol {
    pub name: String,
    pub graphic: Arc<Graphic>,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Board {
    pub name: String,
    pub rect: Bounds,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Scene {
    pub(super) layers: Vec<DesignLayer>,
    pub(super) next_layer_id: u64,
    pub(super) custom_swatches: Vec<SwatchItem>,
    pub(super) items: Vec<Item>,
    pub(super) symbols: Vec<Symbol>,
    pub(super) boards: Vec<Board>,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            layers: vec![DesignLayer {
                id: 1,
                name: "Capa 1".into(),
                visible: true,
                locked: false,
                accent: Color32::from_rgb(79, 128, 255),
            }],
            next_layer_id: 2,
            custom_swatches: Vec::new(),
            items: Vec::new(),
            symbols: Vec::new(),
            boards: Vec::new(),
        }
    }
}
impl Scene {
    pub(crate) fn validate(&mut self) -> Result<(), String> {
        let valid_style = |s: &Style| {
            (2..=4096).contains(&s.gradient_stops.len())
                && (0.0..=50.0).contains(&s.stroke_width_mm)
                && (0.0..=100.0).contains(&s.opacity_pct)
                && s.gradient_stops.iter().all(|p| {
                    (0.0..=1.0).contains(&p.position)
                        && (0.0..=1.0).contains(&p.y)
                        && (0.0..=100.0).contains(&p.opacity)
                })
        };
        let valid = |g: &Graphic| {
            !g.path.is_empty()
                && g.path
                    .anchors()
                    .all(|(_, _, a)| a.p.is_finite() && a.h_in.is_finite() && a.h_out.is_finite())
                && valid_style(&g.style)
                && g.mask
                    .as_ref()
                    .is_none_or(|m| valid_style(&m.style) && !m.path.is_empty())
        };
        if self.layers.is_empty()
            || self
                .layers
                .iter()
                .map(|l| l.id)
                .collect::<BTreeSet<_>>()
                .len()
                != self.layers.len()
            || self.layers.iter().any(|l| l.id >= self.next_layer_id)
            || self.next_layer_id > u64::MAX / 2
            || self.symbols.iter().any(|s| !valid(&s.graphic))
            || self
                .boards
                .iter()
                .any(|b| !b.rect.is_finite() || b.rect.width() <= 0. || b.rect.height() <= 0.)
        {
            return Err("Recursos de diseño no válidos.".into());
        }
        for item in &mut self.items {
            if matches!(item.source,Source::Symbol(i) if i>=self.symbols.len())
                || !self.layers.iter().any(|l| l.id == item.layer)
                || !item.xf.inverse().is_finite()
                || !valid(item.graphic(&self.symbols))
            {
                return Err("Objeto de diseño no válido.".into());
            }
            item.refresh(&self.symbols);
            if !item.bounds.is_finite() {
                return Err("Geometría fuera de rango.".into());
            }
        }
        Ok(())
    }
    pub fn editable(&self, id: u64) -> bool {
        self.layers
            .iter()
            .any(|l| l.id == id && l.visible && !l.locked)
    }
    pub(super) fn ordered(&self) -> impl DoubleEndedIterator<Item = (usize, &Item)> {
        self.layers
            .iter()
            .rev()
            .filter(|l| l.visible)
            .flat_map(|l| {
                self.items
                    .iter()
                    .enumerate()
                    .filter(move |(_, i)| i.layer == l.id)
            })
    }
    pub fn hit(&self, p: Point, tol: f64) -> Option<usize> {
        self.ordered().rev().find_map(|(idx, i)| {
            let g = i.graphic(&self.symbols);
            let [a, b, _, _, _, _] = i.xf.as_coeffs();
            let half = g.style.stroke_width_mm as f64 * a.hypot(b) * 0.5;
            if !i.bounds.inflate(tol + half, tol + half).contains(p) || !self.editable(i.layer) {
                return None;
            }
            let path = i.xf * g.path.to_bezpath();
            let fill = g.style.fill_visible && g.style.fill_kind != PaintKind::None;
            ((fill && hit::fill_contains(&path, FillRule::NonZero, p))
                || hit::distance_to_outline(&path, p) <= tol + half)
                .then_some(idx)
        })
    }
}

#[derive(Default)]
pub(super) struct Editor {
    pub scene: Scene,
    pub trace: bool,
    pub selection_synced: bool,
    pub selected: BTreeSet<usize>,
    undo: VecDeque<Scene>,
    redo: Vec<Scene>,
    coalescing: bool,
    pub cache: render::Cache,
    pub gesture: Option<canvas::Gesture>,
    pub pen: Vec<craft_geom::Anchor>,
    pub board: usize,
    pub align_board: bool,
    pub panel: [bool; 4],
    pub text: String,
    pub text_size: f64,
    pub focus: Option<Bounds>,
    pub clipboard: Vec<Item>,
}
impl DesignUiState {
    pub(crate) fn snapshot(&self) -> Option<&Scene> {
        let s = &self.edit.scene;
        (!s.items.is_empty()
            || !s.boards.is_empty()
            || !s.symbols.is_empty()
            || !s.custom_swatches.is_empty()
            || s.layers.len() != 1
            || !s.editable(1))
        .then_some(s)
    }
    pub(crate) fn load(&mut self, scene: Scene) {
        *self = Self::default();
        self.selected_layer_id = scene.layers[0].id;
        self.edit.scene = scene;
    }
    pub(crate) fn release_cache(&mut self) {
        self.edit.gesture = None;
        self.edit.cache = Default::default();
    }
    pub(crate) fn cancel(&mut self) {
        self.edit.trace = false;
        self.edit.pen.clear();
        self.edit.gesture = None;
    }
    pub(super) fn checkpoint(&mut self) {
        let e = &mut self.edit;
        e.cache.invalidate();
        e.coalescing = false;
        e.redo.clear();
        // History shares immutable paths, styles and symbol masters. Bound even the index copies.
        let entries = e.scene.items.len()
            + e.scene.boards.len()
            + e.scene.layers.len()
            + e.scene.custom_swatches.len()
            + e.scene.symbols.len();
        let limit = (128_000 / entries.max(1)).clamp(1, 64);
        while e.undo.len() >= limit {
            e.undo.pop_front();
        }
        e.undo.push_back(e.scene.clone());
    }
    pub(crate) fn can_history(&self, redo: bool) -> bool {
        if redo {
            !self.edit.redo.is_empty()
        } else {
            !self.edit.undo.is_empty() || !self.edit.pen.is_empty()
        }
    }
    pub(crate) fn history(&mut self, redo: bool) {
        if !redo && self.edit.pen.pop().is_some() {
            return;
        }
        self.cancel();
        let e = &mut self.edit;
        if redo {
            if let Some(s) = e.redo.pop() {
                e.undo.push_back(std::mem::replace(&mut e.scene, s));
            }
        } else if let Some(s) = e.undo.pop_back() {
            e.redo.push(std::mem::replace(&mut e.scene, s));
        }
        e.selected.clear();
        e.coalescing = false;
        e.cache.invalidate();
        e.board = e.board.min(e.scene.boards.len().saturating_sub(1));
        self.selected_layer_id = e.scene.layers[0].id;
        if e.scene.boards.is_empty() {
            e.align_board = false;
        }
        self.selected_custom_swatch = None;
    }
    pub(super) fn copy_layer(&mut self, src: u64, id: u64) {
        let e = &mut self.edit;
        e.selected.clear();
        for n in 0..e.scene.items.len() {
            if e.scene.items[n].layer == src {
                let mut item = e.scene.items[n].clone();
                item.layer = id;
                e.scene.items.push(item);
            }
        }
    }
    pub(super) fn toggle_layer(&mut self, id: u64, visibility: bool) {
        self.checkpoint();
        let e = &mut self.edit;
        if let Some(l) = e.scene.layers.iter_mut().find(|l| l.id == id) {
            if visibility {
                l.visible = !l.visible
            } else {
                l.locked = !l.locked
            }
            e.selected.retain(|n| e.scene.items[*n].layer != id);
        }
    }
    pub(super) fn bounds(&self) -> Option<Bounds> {
        self.edit
            .selected
            .iter()
            .map(|&i| self.edit.scene.items[i].bounds)
            .reduce(|a, b| a.union(b))
    }
    pub(super) fn sync_selection(&mut self) {
        let e = &mut self.edit;
        if let Some(&n) = e.selected.last() {
            e.selection_synced = true;
            let i = &e.scene.items[n];
            let g = i.graphic(&e.scene.symbols);
            self.selected_layer_id = i.layer;
            self.style = g.style.clone();
            if let Some((text, size)) = &g.text {
                e.text.clone_from(text);
                e.text_size = *size;
            }
            self.selected_stop = 0;
            self.sync_color_controls_from_target();
        }
    }
    pub(super) fn finish_panels(
        &mut self,
        before: Option<Style>,
        tool: DesignTool,
        ctx: &egui::Context,
    ) {
        if tool != self.active_tool {
            self.cancel();
        }
        if let Some(before) = before.filter(|style| {
            !self.edit.selection_synced && &self.style != style && !self.edit.selected.is_empty()
        }) {
            if !self.edit.coalescing {
                self.checkpoint();
            }
            self.edit.cache.invalidate();
            let e = &mut self.edit;
            for &n in &e.selected {
                let g = e.scene.items[n].detach(&e.scene.symbols);
                self.style.patch(&before, &mut g.style);
            }
            e.coalescing = true;
        }
        if !ctx.input(|i| i.pointer.primary_down()) && !ctx.wants_keyboard_input() {
            self.edit.coalescing = false;
        }
    }
    pub(super) fn add_path(
        &mut self,
        path: PathData,
        text: Option<(String, f64)>,
        status: &mut String,
    ) {
        if !self.edit.scene.editable(self.selected_layer_id) {
            *status = "La capa está bloqueada u oculta.".into();
            return;
        }
        if path.is_empty() {
            return;
        }
        self.checkpoint();
        let mut style = self.style.clone();
        if !path.is_closed() {
            style.fill_kind = PaintKind::None;
            if style.stroke_kind == PaintKind::None || !style.stroke_visible {
                style.stroke_visible = true;
                style.stroke_color = style.fill_color;
                style.stroke_kind = PaintKind::Solid;
            }
        }
        let e = &mut self.edit;
        e.selected = BTreeSet::from([e.scene.items.len()]);
        e.scene.items.push(Item::new(
            self.selected_layer_id,
            Graphic {
                path: Arc::new(path),
                style,
                mask: None,
                text,
            },
        ));
        *status = format!("Diseño · {} objetos", e.scene.items.len());
    }
    pub(super) fn transform(&mut self, xf: Affine) {
        if self.edit.selected.is_empty() || !xf.inverse().is_finite() {
            return;
        }
        self.checkpoint();
        let e = &mut self.edit;
        for &n in &e.selected {
            e.scene.items[n].transform(xf, &e.scene.symbols);
        }
    }
    pub(super) fn delete_selection(&mut self) {
        if self.edit.selected.is_empty() {
            return;
        }
        self.checkpoint();
        self.remove_selected();
    }
    fn remove_selected(&mut self) {
        let e = &mut self.edit;
        let mut n = 0;
        e.scene.items.retain(|_| {
            n += 1;
            !e.selected.contains(&(n - 1))
        });
        e.selected.clear();
    }
    pub(super) fn copy(&mut self) {
        let e = &mut self.edit;
        e.clipboard = e
            .selected
            .iter()
            .map(|&n| {
                let mut i = e.scene.items[n].clone();
                if let Source::Symbol(id) = i.source {
                    i.source = Source::Local(e.scene.symbols[id].graphic.clone())
                }
                i
            })
            .collect();
    }
    pub(super) fn paste(&mut self) {
        if self.edit.clipboard.is_empty() || !self.edit.scene.editable(self.selected_layer_id) {
            return;
        }
        self.checkpoint();
        let e = &mut self.edit;
        e.selected.clear();
        for i in &mut e.clipboard {
            i.layer = self.selected_layer_id;
            i.transform(Affine::translate((5., -5.)), &e.scene.symbols);
            e.selected.insert(e.scene.items.len());
            e.scene.items.push(i.clone());
        }
        self.sync_selection();
    }

    pub(super) fn pathfinder(&mut self, op: PathfinderOp, status: &mut String) {
        let e = &self.edit;
        if e.selected.len() < 2 {
            return;
        }
        let mut paints: Vec<(Style, u64)> = Vec::new();
        let mut operands = Vec::new();
        for (n, item) in e.scene.ordered().filter(|(n, _)| e.selected.contains(n)) {
            let g = item.graphic(&e.scene.symbols);
            if g.mask.is_some() {
                *status = "Suelta la máscara antes de combinar.".into();
                return;
            }
            let key = if op == PathfinderOp::Merge {
                paints.iter().position(|(s, _)| *s == g.style)
            } else {
                None
            }
            .unwrap_or_else(|| {
                paints.push((g.style.clone(), e.scene.items[n].layer));
                paints.len() - 1
            });
            operands.push(Operand::new(
                g.path.transformed(item.xf),
                FillRule::NonZero,
                key as u64,
            ));
        }
        let Ok(result) = craft_pathops::try_pathfinder_with(op, &operands, 0.001) else {
            *status = "Demasiadas piezas para combinar.".into();
            return;
        };
        if result.is_empty() {
            *status = "Resultado vacío. Se conservan los originales.".into();
            return;
        }
        self.checkpoint();
        self.remove_selected();
        let e = &mut self.edit;
        for r in result {
            let (mut style, layer) = paints[r.key as usize].clone();
            if op == PathfinderOp::Outline {
                style.stroke_kind = PaintKind::Solid;
                style.stroke_visible = true;
                style.stroke_color = style.fill_color;
                style.fill_kind = PaintKind::None;
            }
            e.selected.insert(e.scene.items.len());
            e.scene.items.push(Item::new(
                layer,
                Graphic {
                    path: Arc::new(r.path),
                    style,
                    mask: None,
                    text: None,
                },
            ));
        }
        *status = format!("Buscatrazos · {} objetos", e.selected.len());
        self.sync_selection();
    }
    pub(super) fn has_mask(&self) -> bool {
        let e = &self.edit;
        e.selected.len() == 1
            && e.selected
                .iter()
                .any(|&n| e.scene.items[n].graphic(&e.scene.symbols).mask.is_some())
    }
    pub(super) fn toggle_mask(&mut self, status: &mut String) {
        if self.has_mask() {
            self.checkpoint();
            let e = &mut self.edit;
            let n = e.selected.first().copied().unwrap_or_default();
            let item = &mut e.scene.items[n];
            if let Some(mask) = item.detach(&e.scene.symbols).mask.take() {
                let path = mask.path.transformed(item.xf);
                let layer = item.layer;
                e.scene.items.push(Item::new(
                    layer,
                    Graphic {
                        path: Arc::new(path),
                        style: mask.style.clone(),
                        mask: None,
                        text: None,
                    },
                ));
                *status = "Máscara soltada.".into();
            }
        } else {
            let e = &self.edit;
            if e.selected.len() != 2
                || e.selected
                    .iter()
                    .any(|&n| e.scene.items[n].graphic(&e.scene.symbols).mask.is_some())
            {
                *status =
                    "Selecciona dos objetos sin máscara. El superior controla la opacidad.".into();
                return;
            }
            let pair: Vec<_> = e
                .scene
                .ordered()
                .filter(|(n, _)| e.selected.contains(n))
                .collect();
            let (bottom, base) = pair[0];
            let (top, front) = pair[1];
            let g = front.graphic(&e.scene.symbols);
            let mask = Mask {
                path: g.path.transformed(base.xf.inverse() * front.xf),
                style: g.style.clone(),
            };
            self.checkpoint();
            let e = &mut self.edit;
            e.scene.items[bottom].detach(&e.scene.symbols).mask = Some(Arc::new(mask));
            e.scene.items.remove(top);
            e.selected = BTreeSet::from([bottom - usize::from(top < bottom)]);
            self.sync_selection();
            *status = "Máscara de opacidad creada.".into();
        }
    }
    pub(super) fn align(&mut self, vertical: bool, mode: usize) {
        let e = &self.edit;
        let Some(mut target) = self.bounds() else {
            return;
        };
        if e.align_board {
            if let Some(b) = e.scene.boards.get(e.board) {
                target = b.rect;
            }
        }
        let pos = |r: Bounds| {
            let (lo, hi) = if vertical { (r.y0, r.y1) } else { (r.x0, r.x1) };
            match mode {
                0 => lo,
                2 => hi,
                _ => (lo + hi) * 0.5,
            }
        };
        let mut order: Vec<_> = e
            .selected
            .iter()
            .map(|&n| (n, pos(e.scene.items[n].bounds)))
            .collect();
        order.sort_by(|a, b| a.1.total_cmp(&b.1));
        if mode == 3 && order.len() < 3 {
            return;
        }
        let (start, end) = (order[0].1, order[order.len() - 1].1);
        let step = (end - start) / (order.len() - 1).max(1) as f64;
        self.checkpoint();
        let e = &mut self.edit;
        for (index, (n, from)) in order.into_iter().enumerate() {
            let delta = if mode == 3 {
                start + index as f64 * step
            } else {
                pos(target)
            } - from;
            let offset = if vertical {
                Vec2::new(0., delta)
            } else {
                Vec2::new(delta, 0.)
            };
            e.scene.items[n].transform(Affine::translate(offset), &e.scene.symbols);
        }
    }
}

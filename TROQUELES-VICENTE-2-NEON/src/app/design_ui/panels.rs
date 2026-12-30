use super::*;
use craft_geom::{Affine, Point, Rect as Bounds};
use craft_pathops::PathfinderOp;
use std::sync::Arc;

impl DesignUiState {
    pub(crate) fn toolbar(&mut self, ui: &mut Ui, status: &mut String) {
        ui.horizontal_wrapped(|ui| {
            let count = self.edit.selected.len();
            ui.strong(RichText::new(self.active_tool.label()).color(ui.visuals().hyperlink_color));
            ui.separator();
            match self.active_tool {
                DesignTool::Pen | DesignTool::Curvature => {
                    if ui
                        .add_enabled(
                            self.edit.pen.len() > 1,
                            egui::Button::new("Finalizar · Enter"),
                        )
                        .clicked()
                    {
                        self.finish_pen(false, status);
                    }
                    if ui
                        .add_enabled(self.edit.pen.len() > 2, egui::Button::new("Cerrar trazado"))
                        .clicked()
                    {
                        self.finish_pen(true, status);
                    }
                    ui.label("Clic para añadir · Arrastra para curvar · Esc para cancelar");
                }
                DesignTool::Text => {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.edit.text)
                            .char_limit(1024)
                            .desired_width(200.),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.edit.text_size)
                            .range(0.5..=500.)
                            .suffix(" mm"),
                    );
                    if ui
                        .add_enabled(count == 1, egui::Button::new("Actualizar texto"))
                        .clicked()
                    {
                        self.update_text();
                    }
                    ui.label("Clic para colocar");
                }
                DesignTool::Artboard => {
                    ui.label("Arrastra para crear una mesa. El PNG usa la mesa activa.");
                }
                DesignTool::Eraser => {
                    ui.label("Clic o arrastre para borrar objetos");
                }
                DesignTool::Gradient => {
                    ui.label("Arrastra para orientar y extender el degradado");
                }
                DesignTool::DirectSelect => {
                    ui.label("Arrastra un nodo o su tirador");
                }
                _ => {
                    ui.label("Mayús para añadir a la selección · Espacio para desplazar");
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} objetos · {} seleccionados",
                self.edit.scene.items.len(),
                self.edit.selected.len()
            ));
            let selected = !self.edit.selected.is_empty();
            ui.add_enabled_ui(selected, |ui| {
                if ui.button("Duplicar").clicked() {
                    self.copy();
                    self.paste();
                }
                if ui.button("Eliminar").clicked() {
                    self.delete_selection();
                }
                if ui.button("Al frente").clicked() {
                    self.reorder(true);
                }
                if ui.button("Al fondo").clicked() {
                    self.reorder(false);
                }
            });
            if ui.button("Encajar").clicked() {
                self.fit_all();
            }
            if let Some(b) = self.bounds() {
                ui.label(format!(
                    "Ancho {:.2} · Alto {:.2} mm",
                    b.width(),
                    b.height()
                ));
            }
        });
    }
    fn update_text(&mut self) {
        let Some(&n) = self.edit.selected.first() else {
            return;
        };
        let item = &self.edit.scene.items[n];
        let g = item.graphic(&self.edit.scene.symbols);
        if g.text.is_none() {
            return;
        }
        let Some(orig) = g.path.bounds() else { return };
        let Some(mut path) = canvas::letters(&self.edit.text, self.edit.text_size, Point::ORIGIN)
        else {
            return;
        };
        if let Some(r) = path.bounds() {
            path.transform(Affine::translate(orig.origin() - r.origin()));
        }
        self.checkpoint();
        let e = &mut self.edit;
        let item = &mut e.scene.items[n];
        let g = item.detach(&e.scene.symbols);
        g.path = Arc::new(path);
        g.text = Some((e.text.clone(), e.text_size));
        item.refresh(&e.scene.symbols);
    }
    fn reorder(&mut self, front: bool) {
        self.checkpoint();
        let e = &mut self.edit;
        let (mut sel, mut rest) = (Vec::new(), Vec::new());
        for (n, item) in e.scene.items.drain(..).enumerate() {
            if e.selected.contains(&n) {
                sel.push(item)
            } else {
                rest.push(item)
            }
        }
        let start = if front { rest.len() } else { 0 };
        e.selected = (start..start + sel.len()).collect();
        if front {
            rest.extend(sel);
            e.scene.items = rest;
        } else {
            sel.extend(rest);
            e.scene.items = sel;
        }
    }
    pub(super) fn geometry_panels(&mut self, ui: &mut Ui, pal: &Palette, status: &mut String) {
        self.edit.panel[0] = section_card(ui, pal, "Alinear", self.edit.panel[0], |ui| {
            let count = self.edit.selected.len();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.edit.align_board, false, "Selección");
                ui.add_enabled_ui(!self.edit.scene.boards.is_empty(), |ui| {
                    ui.selectable_value(&mut self.edit.align_board, true, "Mesa activa");
                });
            });
            ui.add_enabled_ui(count >= 2 || (count == 1 && self.edit.align_board), |ui| {
                for (vertical, names) in [
                    (false, ["Izquierda", "Centro H", "Derecha"]),
                    (true, ["Abajo", "Centro V", "Arriba"]),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        for (mode, label) in names.into_iter().enumerate() {
                            if ui.small_button(label).clicked() {
                                self.align(vertical, mode);
                            }
                        }
                    });
                }
            });
            ui.add_enabled_ui(count > 2, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Distribuir H").clicked() {
                        self.align(false, 3);
                    }
                    if ui.small_button("Distribuir V").clicked() {
                        self.align(true, 3);
                    }
                });
            });
        });
        self.edit.panel[1] = section_card(ui, pal, "Buscatrazos", self.edit.panel[1], |ui| {
            use PathfinderOp::*;
            ui.add_enabled_ui(self.edit.selected.len() >= 2, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (label, op) in [
                        ("Unir", Unite),
                        ("Menos frente", MinusFront),
                        ("Intersecar", Intersect),
                        ("Excluir", Exclude),
                        ("Dividir", Divide),
                        ("Recortar", Trim),
                        ("Combinar", Merge),
                        ("Ceñir", Crop),
                        ("Contorno", Outline),
                        ("Menos fondo", MinusBack),
                    ] {
                        if ui.small_button(label).clicked() {
                            self.pathfinder(op, status);
                        }
                    }
                });
            });
        });
    }
    pub(super) fn resource_panels(&mut self, ui: &mut Ui, pal: &Palette, status: &mut String) {
        self.edit.panel[2] = section_card(ui, pal, "Símbolos", self.edit.panel[2], |ui| {
            let single = self.edit.selected.len() == 1;
            if ui
                .add_enabled(single, egui::Button::new("Crear desde la selección"))
                .clicked()
            {
                self.define_symbol(None);
            }
            ui.small("Editar una copia la desvincula. Redefinir actualiza las instancias.");
            for n in 0..self.edit.scene.symbols.len() {
                ui.push_id(n, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(&self.edit.scene.symbols[n].name);
                        if ui.small_button("Insertar").clicked() {
                            self.instance(n, status);
                        }
                        if ui
                            .add_enabled(single, egui::Button::new("Redefinir").small())
                            .clicked()
                        {
                            self.define_symbol(Some(n));
                        }
                        if ui
                            .small_button("×")
                            .on_hover_text("Eliminar símbolo y desvincular copias")
                            .clicked()
                        {
                            self.remove_symbol(n);
                        }
                    });
                });
                if n + 1 >= self.edit.scene.symbols.len() {
                    break;
                }
            }
        });
        self.edit.panel[3] = section_card(ui, pal, "Mesas de trabajo", self.edit.panel[3], |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Dibujar").clicked() {
                    self.active_tool = DesignTool::Artboard;
                }
                if ui.button("A4").clicked() {
                    self.add_board(Bounds::new(-105., -148.5, 105., 148.5));
                }
                if ui
                    .add_enabled(
                        self.bounds().is_some(),
                        egui::Button::new("Ajustar a selección"),
                    )
                    .clicked()
                {
                    if let Some(r) = self.bounds() {
                        self.add_board(r.inflate(1., 1.));
                    }
                }
            });
            for (n, b) in self.edit.scene.boards.iter().enumerate() {
                if ui
                    .selectable_label(
                        n == self.edit.board,
                        format!(
                            "{} · {:.1} × {:.1} mm",
                            b.name,
                            b.rect.width(),
                            b.rect.height()
                        ),
                    )
                    .clicked()
                {
                    self.edit.board = n;
                    self.edit.focus = Some(b.rect);
                }
            }
            let n = self.edit.board;
            if let Some(b) = self.edit.scene.boards.get(n) {
                let mut r = b.rect;
                ui.horizontal_wrapped(|ui| {
                    let (mut w, mut h) = (r.width(), r.height());
                    ui.add(
                        egui::DragValue::new(&mut w)
                            .range(0.1..=100000.)
                            .prefix("Ancho ")
                            .suffix(" mm"),
                    );
                    ui.add(
                        egui::DragValue::new(&mut h)
                            .range(0.1..=100000.)
                            .prefix("Alto ")
                            .suffix(" mm"),
                    );
                    if w != r.width() {
                        r.x1 = r.x0 + w;
                    }
                    if h != r.height() {
                        r.y0 = r.y1 - h;
                    }
                });
                if r != b.rect {
                    self.checkpoint();
                    self.edit.scene.boards[n].rect = r;
                }
                ui.horizontal(|ui| {
                    if ui.button("Centrar").clicked() {
                        self.edit.focus = Some(r);
                    }
                    if ui.button("Eliminar mesa").clicked() {
                        self.checkpoint();
                        self.edit.scene.boards.remove(n);
                        self.edit.board = n.saturating_sub(1);
                        if self.edit.scene.boards.is_empty() {
                            self.edit.align_board = false;
                        }
                    }
                });
            }
        });
    }
    pub(super) fn define_symbol(&mut self, id: Option<usize>) {
        let Some(&n) = self.edit.selected.first() else {
            return;
        };
        self.checkpoint();
        let e = &mut self.edit;
        let s = &mut e.scene;
        let item = &s.items[n];
        let mut g = item.graphic(&s.symbols).clone();
        let xf = Affine::translate(-item.bounds.center().to_vec2()) * item.xf;
        g.path = Arc::new(g.path.transformed(xf));
        if let Some(m) = &mut g.mask {
            Arc::make_mut(m).path.transform(xf);
        }
        let graphic = Arc::new(g);
        if let Some(id) = id {
            s.symbols[id].graphic = graphic;
            for i in &mut s.items {
                if matches!(i.source,Source::Symbol(k) if k==id) {
                    i.refresh(&s.symbols);
                }
            }
        } else {
            let id = s.symbols.len();
            s.symbols.push(Symbol {
                name: format!("Símbolo {}", id + 1),
                graphic,
            });
            let i = &mut s.items[n];
            i.xf = Affine::translate(i.bounds.center().to_vec2());
            i.source = Source::Symbol(id);
        }
    }
    pub(super) fn instance(&mut self, n: usize, status: &mut String) {
        if !self.edit.scene.editable(self.selected_layer_id) {
            *status = "Capa bloqueada u oculta.".into();
            return;
        }
        let center = self
            .bounds()
            .map(|b| b.center() + craft_geom::Vec2::new(8., -8.))
            .or_else(|| {
                self.edit
                    .scene
                    .boards
                    .get(self.edit.board)
                    .map(|b| b.rect.center())
            })
            .unwrap_or(Point::ORIGIN);
        self.checkpoint();
        let e = &mut self.edit;
        let mut item = Item {
            layer: self.selected_layer_id,
            xf: Affine::translate(center.to_vec2()),
            source: Source::Symbol(n),
            bounds: Bounds::ZERO,
        };
        item.refresh(&e.scene.symbols);
        e.selected.clear();
        e.selected.insert(e.scene.items.len());
        e.scene.items.push(item);
        self.active_tool = DesignTool::Select;
        self.sync_selection();
    }
    fn remove_symbol(&mut self, n: usize) {
        self.checkpoint();
        let s = &mut self.edit.scene;
        for i in &mut s.items {
            if let Source::Symbol(id) = &mut i.source {
                if *id == n {
                    i.source = Source::Local(s.symbols[n].graphic.clone());
                } else if *id > n {
                    *id -= 1;
                }
            }
        }
        s.symbols.remove(n);
    }
    pub(super) fn add_board(&mut self, rect: Bounds) {
        self.checkpoint();
        let e = &mut self.edit;
        e.board = e.scene.boards.len();
        e.scene.boards.push(Board {
            name: format!("Mesa {}", e.board + 1),
            rect,
        });
    }
    fn extent(&self) -> Option<Bounds> {
        self.edit
            .scene
            .ordered()
            .map(|(_, i)| i.bounds)
            .reduce(|a, b| a.union(b))
            .map(|b| b.inflate(2., 2.))
    }
    pub(crate) fn fit_all(&mut self) {
        self.edit.focus = self
            .extent()
            .into_iter()
            .chain(self.edit.scene.boards.iter().map(|b| b.rect))
            .reduce(|a, b| a.union(b));
    }
    pub(crate) fn export_png(&self, status: &mut String) {
        let Some(r) = self
            .edit
            .scene
            .boards
            .get(self.edit.board)
            .map(|b| b.rect)
            .or_else(|| self.extent())
        else {
            *status = "No hay diseño visible para exportar.".into();
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Ilustración PNG", &["png"])
            .set_file_name("Diseño.png")
            .save_file()
        else {
            return;
        };
        let scale = (4096. / r.width().max(r.height())).min(300. / 25.4);
        let w = (r.width() * scale).round().max(1.) as u32;
        let h = (r.height() * scale).round().max(1.) as u32;
        let Some(pix) = self.edit.scene.raster(r, w, h) else {
            *status = "No se pudo crear el PNG.".into();
            return;
        };
        let bytes = super::render::straight_rgba(pix);
        *status = match image::save_buffer_with_format(
            path,
            &bytes,
            w,
            h,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        ) {
            Ok(()) => format!("Diseño exportado · {w} × {h} px"),
            Err(err) => err.to_string(),
        };
    }
}

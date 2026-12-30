//! The folding mesh has one artwork UV set. Composite the existing image and
//! the design in world coordinates, independently of zoom and folding angles.
use super::*;
use crate::{
    fold_3d::ArtworkTransform, model::Vec2, photo_3d::PhotoArtworkRef, renderer_2d::ArtworkOverlay,
};
use craft_geom::Rect as Bounds;
use std::hash::{Hash, Hasher};

pub(super) struct Projection {
    key: u64,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    texture: Option<egui::TextureHandle>,
}
impl DesignUiState {
    pub(crate) fn projection_transform(
        &self,
        bbox: Option<(Vec2, Vec2)>,
    ) -> Option<ArtworkTransform> {
        let (a, b) = bbox?;
        if self.edit.scene.items.is_empty() || b.x <= a.x || b.y <= a.y {
            return None;
        }
        Some(ArtworkTransform {
            center: Vec2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5),
            width_mm: b.x - a.x,
            height_mm: b.y - a.y,
            rotation_deg: 0.,
            flip_x: false,
            flip_y: false,
        })
    }
    pub(crate) fn prepare_projection(
        &mut self,
        ctx: Option<&egui::Context>,
        bbox: Option<(Vec2, Vec2)>,
        art: Option<&ArtworkOverlay>,
    ) {
        let Some(xf) = self.projection_transform(bbox) else {
            self.edit.cache.print = None;
            return;
        };
        let art = art.filter(|a| a.visible && (a.show_print || a.show_notes));
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        let mut hash_transform = |t: ArtworkTransform| {
            [
                t.center.x,
                t.center.y,
                t.width_mm,
                t.height_mm,
                t.rotation_deg,
            ]
            .map(f64::to_bits)
            .hash(&mut hash);
            (t.flip_x, t.flip_y).hash(&mut hash);
        };
        hash_transform(xf);
        if let Some(a) = art {
            hash_transform(a.effective_3d_transform());
            (
                a.effective_3d_texture_id(),
                a.pixel_rev,
                a.opacity.to_bits(),
            )
                .hash(&mut hash);
        }
        let key = hash.finish();
        let cache = &mut self.edit.cache.print;
        if cache.as_ref().is_none_or(|c| c.key != key) {
            let limit = ctx.map_or(2048, |c| c.input(|i| i.max_texture_side.min(2048)));
            let scale = limit as f64 / xf.width_mm.max(xf.height_mm);
            let width = (xf.width_mm * scale).round().max(1.) as u32;
            let height = (xf.height_mm * scale).round().max(1.) as u32;
            let r = Bounds::new(
                xf.center.x - xf.width_mm / 2.,
                xf.center.y - xf.height_mm / 2.,
                xf.center.x + xf.width_mm / 2.,
                xf.center.y + xf.height_mm / 2.,
            );
            let Some(mut pix) = self.edit.scene.raster(r, width, height) else {
                *cache = None;
                return;
            };
            if let Some(a) = art {
                composite_under(pix.data_mut(), width, height, r, a);
            }
            *cache = Some(Projection {
                width,
                height,
                key,
                rgba: render::straight_rgba(pix),
                texture: None,
            });
        }
        if let (Some(ctx), Some(c)) = (ctx, cache) {
            if c.texture.is_none() {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [c.width as usize, c.height as usize],
                    &c.rgba,
                );
                c.texture =
                    Some(ctx.load_texture("Diseño 3D", image, egui::TextureOptions::LINEAR));
            }
        }
    }
    pub(crate) fn projection_id(&self) -> Option<(egui::TextureId, bool)> {
        Some((
            self.edit.cache.print.as_ref()?.texture.as_ref()?.id(),
            false,
        ))
    }
    pub(crate) fn projection(&self) -> Option<PhotoArtworkRef<'_>> {
        let c = self.edit.cache.print.as_ref()?;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        c.key.hash(&mut h);
        self.projection_id().hash(&mut h);
        Some(PhotoArtworkRef {
            pixels: &c.rgba,
            width: c.width,
            height: c.height,
            multiply: false,
            opacity: 1.,
            signature: h.finish().max(1),
        })
    }
}
fn composite_under(pixels: &mut [u8], w: u32, h: u32, view: Bounds, a: &ArtworkOverlay) {
    let (src, sw, sh) = a.effective_3d_rgba();
    let t = a.effective_3d_transform();
    let (sin, cos) = (-t.rotation_deg).to_radians().sin_cos();
    let sx = if t.flip_x { -1. } else { 1. } / t.width_mm;
    let sy = if t.flip_y { 1. } else { -1. } / t.height_mm;
    for (row, line) in pixels.chunks_exact_mut(w as usize * 4).enumerate() {
        let y = view.y1 - (row as f64 + 0.5) * view.height() / h as f64 - t.center.y;
        for (col, p) in line.chunks_exact_mut(4).enumerate() {
            if p[3] == 255 {
                continue;
            }
            let x = view.x0 + (col as f64 + 0.5) * view.width() / w as f64 - t.center.x;
            let u = 0.5 + sx * (x * cos - y * sin);
            let v = 0.5 + sy * (x * sin + y * cos);
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let n = ((v * sh as f64) as usize * sw + (u * sw as f64) as usize) * 4;
            let alpha = src[n + 3] as f32 * a.opacity * (255 - p[3]) as f32 / 255.;
            for k in 0..3 {
                p[k] = p[k].saturating_add((src[n + k] as f32 * alpha / 255.).round() as u8);
            }
            p[3] = p[3].saturating_add(alpha.round() as u8);
        }
    }
}

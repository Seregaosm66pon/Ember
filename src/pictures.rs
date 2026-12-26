use eframe::egui::*;
use std::collections::HashMap;

const SIDE: usize = 64;
const COLUMNS: usize = 4;
const PER_SHEET: usize = COLUMNS * COLUMNS;
const SHEET: usize = SIDE * COLUMNS;

// Each 256 KiB texture holds up to 16 icons. Allocate sheets on demand so
// accounts with a few servers do not pay for a full 200-icon texture.
#[derive(Default)]
pub struct Pictures {
    sheets: Vec<TextureHandle>,
    slots: HashMap<String, (usize, Rect)>,
}

pub fn decode_png(bytes: &[u8], max_side: u32) -> Option<ColorImage> {
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(max_side);
    limits.max_image_height = Some(max_side);
    limits.max_alloc = Some(8 * u64::from(max_side).pow(2) + 1_048_576);
    reader.limits(limits);
    let image = reader.decode().ok()?.into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, &image))
}

impl Pictures {
    pub fn get(&self, key: &str) -> Option<(&TextureHandle, Rect)> {
        let &(slot, uv) = self.slots.get(key)?;
        Some((&self.sheets[slot / PER_SHEET], uv))
    }

    pub fn load(&mut self, ctx: &Context, key: String, bytes: &[u8]) {
        if let Some(image) = decode_png(bytes, SIDE as u32) {
            self.insert(ctx, key, image);
        }
    }

    pub fn insert(&mut self, ctx: &Context, key: String, image: ColorImage) {
        if image.size.iter().any(|d| !(1..=SIDE).contains(d)) {
            return;
        }
        let next = self.slots.len();
        let slot = self.slots.get(&key).map_or(next, |s| s.0);
        let sheet = slot / PER_SHEET;
        if sheet == self.sheets.len() {
            self.sheets.push(ctx.load_texture(
                "Discord icons",
                ColorImage::new([SHEET, SHEET], Color32::TRANSPARENT),
                TextureOptions::LINEAR,
            ));
        }
        let x = slot % COLUMNS * SIDE;
        let y = slot % PER_SHEET / COLUMNS * SIDE;
        // Sample pixel centers to prevent neighboring icons bleeding through
        // when the GPU scales or rounds the corners of a tile.
        let uv = Rect::from_min_max(
            pos2(x as f32 + 0.5, y as f32 + 0.5) / SHEET as f32,
            pos2(
                (x + image.width()) as f32 - 0.5,
                (y + image.height()) as f32 - 0.5,
            ) / SHEET as f32,
        );
        self.sheets[sheet].set_partial([x, y], image, TextureOptions::LINEAR);
        self.slots.insert(key, (slot, uv));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_icons_without_overlapping_or_growing_on_update() {
        let ctx = Context::default();
        let mut pics = Pictures::default();
        for i in 0..201 {
            pics.insert(
                &ctx,
                i.to_string(),
                ColorImage::new([64, 64], Color32::WHITE),
            );
        }
        assert_eq!(pics.sheets.len(), 13);
        let (first, uv) = pics.get("0").unwrap();
        let (next, right) = pics.get("1").unwrap();
        assert_eq!(first.id(), next.id());
        assert!(uv.right() < right.left());
        assert_ne!(first.id(), pics.get("16").unwrap().0.id());
        pics.insert(&ctx, "1".into(), ColorImage::new([32, 32], Color32::RED));
        assert!(pics.get("1").unwrap().1.width() < uv.width());
        assert_eq!(pics.slots.len(), 201);
        pics.insert(
            &ctx,
            "large".into(),
            ColorImage::new([65, 65], Color32::BLUE),
        );
        assert!(pics.get("large").is_none());
    }
}

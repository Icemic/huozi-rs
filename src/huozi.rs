use log::warn;
use lru::LruCache;
use std::collections::HashMap;
use std::num::NonZeroUsize;
use tiqian::layout::paragraph_layout_engine::{
    ParagraphLayoutEngine, ParagraphLayoutEngineBuilder,
};

use crate::constant::{FONT_SIZE, GRID_SIZE, TEXTURE_SIZE};
use crate::font_backend::{FontSource, HuoziFontManager};
use crate::glyph_metrics::GlyphMetrics;
use crate::glyph_rasterizer::{GlyphBitmap, rasterize_outline};
use crate::sdf::calculate_sdf;
use crate::shape::{ShapeKey, ShapeTemplate};
use tiqian::core::font_face::FontFaceId;

pub use crate::layout::ColorSpace;

const ATLAS_PAGE_COUNT: u32 = 4;

#[derive(Debug, Clone, Default)]
pub struct Glyph {
    pub ch: char,
    pub font_face: Option<FontFaceId>,
    pub glyph_id: u32,
    pub metrics: GlyphMetrics,
    pub page: i32,
    pub index: u32,
    pub grid_width: u32,
    pub grid_height: u32,
    pub u_min: f32,
    pub u_max: f32,
    pub v_min: f32,
    pub v_max: f32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum AtlasKey {
    ShapedGlyph { face: FontFaceId, glyph_id: u32 },
}

/// 一个已经写入图集的位图占用的网格位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AtlasSlot {
    /// 图集页（RGBA 通道）下标，直接用于 `Vertex::page`。
    pub(crate) page: i32,
    /// 网格块在页内的线性下标；`index % line_count` 是列，其余是行。
    pub(crate) index: u32,
    pub(crate) grid_width: u32,
    pub(crate) grid_height: u32,
    /// 网格块左上角在图集中的像素坐标。
    pub(crate) grid_x: i32,
    pub(crate) grid_y: i32,
    /// 位图左上角在图集中的像素坐标；块内居中，因此与 `grid_*` 之间是一圈余量。
    pub(crate) offset_x: i32,
    pub(crate) offset_y: i32,
}

pub struct TextureAtlas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl TextureAtlas {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width as usize * height as usize * 4],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn clear_channel_rect(&mut self, channel: usize, x: i32, y: i32, width: i32, height: i32) {
        for y in y..y + height {
            for x in x..x + width {
                self.set_channel(channel, x, y, 0);
            }
        }
    }

    fn set_channel(&mut self, channel: usize, x: i32, y: i32, value: u8) {
        let index = ((y as usize * self.width as usize + x as usize) * 4) + channel;
        self.pixels[index] = value;
    }
}

pub struct Huozi {
    pub(crate) font_manager: HuoziFontManager,
    pub(crate) layout_engine: ParagraphLayoutEngine,
    texture: TextureAtlas,
    cache: lru::LruCache<AtlasKey, Glyph>,
    fallback_glyph_ids: LruCache<AtlasKey, u32>,
    occupied_grid_rows: Vec<u32>,
    /// 常驻的形状模板，按需生成。不参与 LRU 淘汰，因此调用方可以长期复用它们的 UV。
    pub(crate) shapes: HashMap<ShapeKey, ShapeTemplate>,
    /// increase this flag when the cache is changed
    image_version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HuoziError {
    NoValidFontFaces { detail: String },
}

impl std::fmt::Display for HuoziError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoValidFontFaces { detail } => {
                write!(formatter, "没有可用的字体 face：{detail}")
            }
        }
    }
}

impl std::error::Error for HuoziError {}

impl Huozi {
    pub fn new(font_sources: Vec<FontSource>) -> Result<Self, HuoziError> {
        let font_manager = HuoziFontManager::from_sources(font_sources)
            .map_err(|detail| HuoziError::NoValidFontFaces { detail })?;
        let layout_engine =
            ParagraphLayoutEngineBuilder::new(Box::new(font_manager.clone())).build();

        let texture = TextureAtlas::new(TEXTURE_SIZE, TEXTURE_SIZE);

        let grid_line_count = TEXTURE_SIZE / GRID_SIZE as u32;
        assert!(grid_line_count <= u32::BITS);
        let cache_capacity =
            NonZeroUsize::new((grid_line_count * grid_line_count) as usize * 4).unwrap();
        let cache = LruCache::new(cache_capacity);

        Ok(Self {
            font_manager,
            layout_engine,
            texture,
            cache,
            fallback_glyph_ids: LruCache::new(cache_capacity),
            occupied_grid_rows: vec![0; (grid_line_count * ATLAS_PAGE_COUNT) as usize],
            shapes: HashMap::new(),
            image_version: 0,
        })
    }

    /// 借出 tiqian 段落布局引擎，供站内编辑模块刷新区段布局。
    pub(crate) fn layout_engine_mut(&mut self) -> &mut ParagraphLayoutEngine {
        &mut self.layout_engine
    }

    /// 查询或生成图集字形。若需跨查询保留数据，请先复制所需字段或克隆字形。
    pub fn get_glyph_by_id(&mut self, face: &FontFaceId, glyph_id: u32) -> &Glyph {
        let key = AtlasKey::ShapedGlyph {
            face: face.clone(),
            glyph_id,
        };
        if !self.cache.promote(&key) {
            self.cache_missing_glyph(face, glyph_id, key);
        }
        // 命中、插入和同字体回退均将实际图块置于队首，无需再次按键查询。
        self.cache.peek_mru().expect("图集刚提升或插入了字形").1
    }

    fn cache_missing_glyph(&mut self, face: &FontFaceId, glyph_id: u32, key: AtlasKey) {
        if let Some(actual_glyph_id) = self.fallback_glyph_ids.get(&key).copied() {
            let fallback_key = AtlasKey::ShapedGlyph {
                face: face.clone(),
                glyph_id: actual_glyph_id,
            };
            if self.cache.promote(&fallback_key) {
                return;
            }
            self.fallback_glyph_ids.pop(&key);
        }

        if self.font_manager.has_color_glyph(face, glyph_id) {
            warn!("color glyph {glyph_id} from {face} uses the same-face glyph 0 SDF fallback");
            return self.cache_fallback_glyph(face, key);
        }

        let bitmap = match rasterize_outline(&self.font_manager, face, glyph_id, FONT_SIZE) {
            Ok(Some(bitmap)) if !bitmap.alpha.is_empty() => bitmap,
            Ok(_) if glyph_id != 0 => {
                warn!(
                    "glyph {glyph_id} from {face} has no single-channel outline; uses the same-face glyph 0 SDF fallback"
                );
                return self.cache_fallback_glyph(face, key);
            }
            Ok(_) => GlyphBitmap {
                alpha: Vec::new(),
                width: 0,
                height: 0,
                x_min: 0.0,
                y_min: 0.0,
                x_max: 0.0,
                y_max: 0.0,
            },
            Err(error) if glyph_id != 0 => {
                warn!("failed to rasterize glyph {glyph_id} from {face}: {error:?}");
                return self.cache_fallback_glyph(face, key);
            }
            Err(error) => {
                warn!("failed to rasterize glyph 0 from {face}: {error:?}");
                GlyphBitmap {
                    alpha: Vec::new(),
                    width: 0,
                    height: 0,
                    x_min: 0.0,
                    y_min: 0.0,
                    x_max: 0.0,
                    y_max: 0.0,
                }
            }
        };

        let metrics = GlyphMetrics {
            width: bitmap.width,
            height: bitmap.height,
            x_min: bitmap.x_min,
            y_min: bitmap.y_min,
            x_max: bitmap.x_max,
            y_max: bitmap.y_max,
            ..Default::default()
        };
        let (bitmap, width, height) = calculate_sdf(&bitmap.alpha, bitmap.width, bitmap.height);
        let slot = self.write_atlas_bitmap(&bitmap, width, height);
        let texture_size = self.texture.width as f32;
        let grid_size = GRID_SIZE as f32;
        // 字形路径的 UV 覆盖整个网格块：块内余量承载描边外扩、阴影偏移与模糊。
        let glyph = Glyph {
            ch: '\0',
            font_face: Some(face.clone()),
            glyph_id,
            metrics,
            page: slot.page,
            index: slot.index,
            grid_width: slot.grid_width,
            grid_height: slot.grid_height,
            u_min: slot.grid_x as f32 / texture_size,
            u_max: (slot.grid_x as f32 + grid_size * slot.grid_width as f32) / texture_size,
            v_min: slot.grid_y as f32 / texture_size,
            v_max: (slot.grid_y as f32 + grid_size * slot.grid_height as f32) / texture_size,
        };
        if let Some((_, expired_glyph)) = self.cache.push(key, glyph) {
            self.release_grid_rect(&expired_glyph);
        }
    }

    fn cache_fallback_glyph(&mut self, face: &FontFaceId, requested_key: AtlasKey) {
        self.get_glyph_by_id(face, 0);
        self.fallback_glyph_ids.put(requested_key, 0);
    }

    /// 把一个单通道位图写入图集，返回它占用的位置。
    ///
    /// 按整格预留网格块，位图在块内居中。块由 `ceil` 得出，两侧余量最多相差一个 texel。空间不足
    /// 时照常淘汰字形，直到腾出一块。
    pub(crate) fn write_atlas_bitmap(
        &mut self,
        bitmap: &[u8],
        width: u32,
        height: u32,
    ) -> AtlasSlot {
        debug_assert_eq!(bitmap.len(), (width * height) as usize);
        let width = width.max(1);
        let height = height.max(1);
        let grid_width = width.div_ceil(GRID_SIZE as u32).max(1);
        let grid_height = height.div_ceil(GRID_SIZE as u32).max(1);
        let grid_size = GRID_SIZE as i32;
        let line_count = self.texture.width() as i32 / grid_size;
        let (page, index) = loop {
            if let Some(grid_rect) = self.reserve_grid_rect(grid_width, grid_height) {
                break grid_rect;
            }
            let (_, expired_glyph) = self
                .cache
                .pop_lru()
                .expect("SDF atlas has no cached glyph available for eviction");
            self.release_grid_rect(&expired_glyph);
        };
        let grid_x = grid_size * (index % line_count);
        let grid_y = grid_size * (index / line_count);
        let offset_x =
            grid_x + ((GRID_SIZE * grid_width as f32) / 2.0 - width as f32 / 2.0).ceil() as i32;
        let offset_y =
            grid_y + ((GRID_SIZE * grid_height as f32) / 2.0 - height as f32 / 2.0).ceil() as i32;
        let texture_width = self.texture.width as usize;
        let channel = page as usize;
        for (source_y, row) in bitmap.chunks_exact(width as usize).enumerate() {
            let mut target =
                ((offset_y as usize + source_y) * texture_width + offset_x as usize) * 4 + channel;
            for &value in row {
                self.texture.pixels[target] = value;
                target += 4;
            }
        }
        self.image_version += 1;
        AtlasSlot {
            page,
            index: index as u32,
            grid_width,
            grid_height,
            grid_x,
            grid_y,
            offset_x,
            offset_y,
        }
    }

    fn reserve_grid_rect(&mut self, width: u32, height: u32) -> Option<(i32, i32)> {
        let line_count = self.texture.width() / GRID_SIZE as u32;
        assert!(
            width <= line_count && height <= line_count && line_count <= u32::BITS,
            "glyph SDF exceeds atlas dimensions"
        );
        let available_columns = u32::MAX >> (u32::BITS - line_count);
        let grid_mask = u32::MAX >> (u32::BITS - width);
        for page in 0..ATLAS_PAGE_COUNT {
            for y in 0..=line_count - height {
                let row_index = (page * line_count + y) as usize;
                let occupied_columns = self.occupied_grid_rows
                    [row_index..row_index + height as usize]
                    .iter()
                    .fold(0, |occupied, row| occupied | row);
                let available = !occupied_columns & available_columns;
                let mut starts = available;
                for offset in 1..width {
                    starts &= available >> offset;
                }
                if starts != 0 {
                    let x = starts.trailing_zeros();
                    let occupied = grid_mask << x;
                    for row in &mut self.occupied_grid_rows[row_index..row_index + height as usize]
                    {
                        *row |= occupied;
                    }
                    return Some((page as i32, (y * line_count + x) as i32));
                }
            }
        }
        None
    }

    fn release_grid_rect(&mut self, glyph: &Glyph) {
        let line_count = self.texture.width() / GRID_SIZE as u32;
        let page = glyph.page as u32;
        let grid_x = glyph.index % line_count;
        let grid_y = glyph.index / line_count;
        let occupied = (u32::MAX >> (u32::BITS - glyph.grid_width)) << grid_x;
        let row_index = (page * line_count + grid_y) as usize;
        for row in &mut self.occupied_grid_rows[row_index..row_index + glyph.grid_height as usize] {
            *row &= !occupied;
        }
        self.texture.clear_channel_rect(
            glyph.page as usize,
            (grid_x * GRID_SIZE as u32) as i32,
            (grid_y * GRID_SIZE as u32) as i32,
            (glyph.grid_width * GRID_SIZE as u32) as i32,
            (glyph.grid_height * GRID_SIZE as u32) as i32,
        );
    }

    pub fn image_version(&self) -> u64 {
        self.image_version
    }

    pub fn texture_pixels(&self) -> &TextureAtlas {
        &self.texture
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FontSource;
    use crate::constant::CUTOFF;
    use crate::glyph_vertices::UnitVertices;
    use crate::layout::tiqian_input::HuoziTiqianInputAdapter;
    use crate::layout::tiqian_output::HuoziTiqianOutputAdapter;
    use crate::layout::{ColorSpace, LayoutStyle};
    use crate::parser::{
        ScalarOffset as HuoziScalarOffset, Segment, SegmentId, ShadowStyle, SourceRange,
        StrokeStyle, TextRun, TextSpan, TextStyle as HuoziTextStyle,
    };
    use tiqian::core::geometry::{Size, text_range};
    use tiqian::core::int_range::IntRange;
    use tiqian::core::layout_model::{LayoutResult, LineBox};
    use tiqian::core::text::Text;
    use tiqian::core::text_model::TextStyle;
    use tiqian::font::font_policy::FontRole;
    use tiqian::shaping::font_backend::{FontBackend, FontBackendRequest};
    use tiqian::shaping::replayable_font_backend::ReplayableFontCatalog;

    #[test]
    fn huozi_is_send_and_sync() {
        fn assert_send_and_sync<T: Send + Sync>() {}

        assert_send_and_sync::<Huozi>();
    }

    #[test]
    fn reports_a_structured_error_when_no_font_source_is_valid() {
        let result = Huozi::new(vec![FontSource::new(vec![0])]);

        assert!(matches!(result, Err(HuoziError::NoValidFontFaces { .. })));
    }

    #[test]
    fn grid_rect_reservation_reuses_a_released_multi_row_region() {
        let font = include_bytes!("../resources/fonts/FiraCode-VF.ttf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();

        let first = huozi.reserve_grid_rect(2, 2).unwrap();
        let second = huozi.reserve_grid_rect(2, 2).unwrap();
        assert_eq!(first, (0, 0));
        assert_eq!(second, (0, 2));

        huozi.release_grid_rect(&Glyph {
            page: first.0,
            index: first.1 as u32,
            grid_width: 2,
            grid_height: 2,
            ..Glyph::default()
        });

        assert_eq!(huozi.reserve_grid_rect(2, 2), Some(first));
    }

    #[test]
    fn glyph_id_atlas_preserves_the_selected_font_face_and_glyph_id() {
        let fira_code = include_bytes!("../resources/fonts/FiraCode-VF.ttf");
        let source_han_sans = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![
            FontSource::with_alias(fira_code.to_vec(), "fira".to_owned()),
            FontSource::with_alias(source_han_sans.to_vec(), "source-han".to_owned()),
        ])
        .unwrap();
        let first_face = huozi.font_manager.faces()[0].id.clone();
        let second_face = huozi.font_manager.faces()[1].id.clone();

        assert_ne!(first_face, second_face);
        for face in [&first_face, &second_face] {
            let glyph = huozi.get_glyph_by_id(face, 0);
            assert_eq!(glyph.font_face.as_ref(), Some(face));
            assert_eq!(glyph.glyph_id, 0);
        }

        let image_version = huozi.image_version();
        for face in [&first_face, &second_face] {
            let cached = huozi.get_glyph_by_id(face, 0);
            assert_eq!(cached.font_face.as_ref(), Some(face));
        }
        assert_eq!(huozi.image_version(), image_version);
    }

    #[test]
    fn fira_code_long_ligature_uses_a_multi_grid_sdf_region() {
        let font = include_bytes!("../resources/fonts/FiraCode-VF.ttf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle::default();
        let output = huozi
            .layout_parse(
                &vec![Segment::dummy("!==")],
                &LayoutStyle::default(),
                &style,
                ColorSpace::SRGB,
                None,
            )
            .unwrap();
        let vertices = output.glyphs;

        assert_eq!(vertices.len(), 1);
        let glyph = text_vertices(&vertices[0]);
        let texture_width = glyph.fill[3].tex_coords[0] - glyph.fill[0].tex_coords[0];
        assert!(texture_width > GRID_SIZE as f32 / TEXTURE_SIZE as f32);
    }

    #[test]
    fn glyph_id_atlas_uses_same_face_notdef_when_outline_is_absent() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let text = Text::from("中");
        let request = FontBackendRequest::new(
            text.clone(),
            text_range(0, text.scalar_len().value()),
            TextStyle::default(),
            FontRole::CjkText,
        );
        let shaped = huozi.font_manager.shape(&request);
        let body_id = shaped.shaping.glyph_runs[0].glyphs[0].id;
        huozi.cache.resize(NonZeroUsize::MIN);
        let glyph = huozi.get_glyph_by_id(&shaped.face, u32::MAX);

        assert_eq!(glyph.font_face.as_ref(), Some(&shaped.face));
        assert_eq!(glyph.glyph_id, 0);
        let image_version = huozi.image_version();
        let cached = huozi.get_glyph_by_id(&shaped.face, u32::MAX);

        assert_eq!(cached.glyph_id, 0);
        assert_eq!(huozi.image_version(), image_version);
        assert_eq!(huozi.fallback_glyph_ids.len(), 1);

        // 正文字形挤掉缺字图块后，仍在缓存的回退映射不能指向刚写入的正文。
        let body = huozi.get_glyph_by_id(&shaped.face, body_id);
        assert_ne!(body.glyph_id, 0);
        let version = huozi.image_version();
        let restored = huozi.get_glyph_by_id(&shaped.face, u32::MAX);
        assert_eq!(restored.font_face.as_ref(), Some(&shaped.face));
        assert_eq!(restored.glyph_id, 0);
        assert!(huozi.image_version() > version);
    }

    #[test]
    fn tiqian_output_replays_glyphs_paints_and_segment_identity() {
        let font = include_bytes!("../resources/fonts/SourceHanSerifCN-Regular.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle {
            font_weight: 700,
            fill_color: csscolorparser::Color::from_rgba8(0x12, 0x34, 0x56, 0x78),
            stroke: Some(StrokeStyle {
                stroke_color: csscolorparser::Color::from_rgba8(0x9a, 0xbc, 0xde, 0xf0),
                stroke_width: 2.0,
            }),
            shadow: Some(ShadowStyle {
                shadow_color: csscolorparser::Color::from_rgba8(0x11, 0x22, 0x33, 0x44),
                shadow_offset_x: 0.25,
                shadow_offset_y: 0.5,
                shadow_blur: 8.0,
                shadow_width: 3.0,
            }),
            ..HuoziTextStyle::default()
        };
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![TextRun {
                    text: "中".to_string(),
                    style: style.clone(),
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(7)),
                        start: HuoziScalarOffset(0),
                        end: HuoziScalarOffset(1),
                    },
                }],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &style,
        );
        let crate::layout::tiqian_input::HuoziTiqianInput {
            layout_input,
            source_map,
            ..
        } = input;
        let text = layout_input.content.text.clone();
        let request = FontBackendRequest::new(
            text.clone(),
            text_range(0, text.scalar_len().value()),
            layout_input.text_style.clone(),
            FontRole::CjkText,
        );
        let shaped = huozi.font_manager.shape(&request);
        let layout_result = LayoutResult::new(
            layout_input,
            Size {
                width: shaped.shaping.glyph_runs[0].advance,
                height: 48.0,
            },
            shaped.shaping.clusters,
            shaped.shaping.glyph_runs,
            vec![
                LineBox::builder(
                    text_range(0, 1),
                    IntRange::new(0, 0),
                    32.0,
                    0.0,
                    48.0,
                    32.0,
                    32.0,
                    32.0,
                )
                .build(),
            ],
        );

        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &layout_result,
            Some(&source_map),
            &[],
            &ColorSpace::SRGB,
            0,
            0.0,
            f32::INFINITY,
        );
        let glyphs = output.glyphs;
        let spans = crate::layout::tiqian_output::segment_glyph_spans(&output.glyph_segments);
        let width = output.width;
        let height = output.height;

        assert_eq!(glyphs.len(), 1);
        let glyph = text_vertices(&glyphs[0]);
        assert_eq!(glyph.fill.len(), 4);
        assert_eq!(
            glyph.fill[0].color,
            [
                0x12 as f32 / 255.0,
                0x34 as f32 / 255.0,
                0x56 as f32 / 255.0,
                0x78 as f32 / 255.0
            ]
        );
        assert!(glyph.fill[0].buffer < 1. - CUTOFF);
        assert_eq!(glyph.fill[0].fill_buffer, 2.0);
        assert!(glyph.fill.iter().all(|vertex| vertex.page >= 0));
        assert!(glyph.fill.iter().all(|vertex| {
            vertex.tex_coords[0] >= 0.0
                && vertex.tex_coords[0] <= 1.0
                && vertex.tex_coords[1] >= 0.0
                && vertex.tex_coords[1] <= 1.0
        }));
        let stroke = glyph.stroke.unwrap();
        assert_eq!(
            stroke[0].color,
            [
                0x9a as f32 / 255.0,
                0xbc as f32 / 255.0,
                0xde as f32 / 255.0,
                0xf0 as f32 / 255.0
            ]
        );
        assert_eq!(stroke[0].buffer, glyph.fill[0].buffer - 2.0 * 0.125);
        assert_eq!(stroke[0].fill_buffer, glyph.fill[0].buffer);
        let shadow = glyph.shadow.unwrap();
        assert_eq!(
            shadow[0].color,
            [
                0x11 as f32 / 255.0,
                0x22 as f32 / 255.0,
                0x33 as f32 / 255.0,
                0x44 as f32 / 255.0
            ]
        );
        assert_eq!(shadow[0].position[0] - glyph.fill[0].position[0], 0.25);
        assert_eq!(shadow[0].position[1] - glyph.fill[0].position[1], 0.5);
        assert_eq!(shadow[0].buffer, stroke[0].buffer - 3.0 * 0.125);
        assert!(shadow[0].gamma > glyph.fill[0].gamma);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].segment_id, SegmentId::Lite(7));
        assert_eq!(spans[0].glyph_range, 0..1);
        assert_eq!(width, layout_result.size.width);
        assert_eq!(height, 48.0);
    }

    #[test]
    fn tiqian_output_keeps_all_glyphs_in_a_shaping_cluster() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle::default();
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![TextRun {
                    text: "中国".to_string(),
                    style: style.clone(),
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(8)),
                        start: HuoziScalarOffset(0),
                        end: HuoziScalarOffset(2),
                    },
                }],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &style,
        );
        let crate::layout::tiqian_input::HuoziTiqianInput {
            layout_input,
            source_map,
            ..
        } = input;
        let text = layout_input.content.text.clone();
        // R0009 后多字 CjkText 会按字拆分 Cluster；此处使用 WesternText 构造单 cluster 含多字形的夹具。
        let request = FontBackendRequest::new(
            text.clone(),
            text_range(0, text.scalar_len().value()),
            layout_input.text_style.clone(),
            FontRole::WesternText,
        );
        let shaped = huozi.font_manager.shape(&request);
        let glyph_count = shaped.shaping.glyph_runs[0].glyphs.len();
        let layout_result = LayoutResult::new(
            layout_input,
            Size {
                width: shaped.shaping.glyph_runs[0].advance,
                height: 48.0,
            },
            shaped.shaping.clusters,
            shaped.shaping.glyph_runs,
            vec![
                LineBox::builder(
                    text_range(0, 2),
                    IntRange::new(0, 0),
                    32.0,
                    0.0,
                    48.0,
                    64.0,
                    64.0,
                    64.0,
                )
                .build(),
            ],
        );

        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &layout_result,
            Some(&source_map),
            &[],
            &ColorSpace::SRGB,
            0,
            0.0,
            f32::INFINITY,
        );
        let glyphs = output.glyphs;
        let spans = crate::layout::tiqian_output::segment_glyph_spans(&output.glyph_segments);

        assert_eq!(glyphs.len(), glyph_count);
        assert_eq!(text_vertices(&glyphs[0]).row, 0);
        assert_eq!(text_vertices(&glyphs[0]).col, 0);
        assert_eq!(text_vertices(&glyphs[1]).row, 0);
        assert_eq!(text_vertices(&glyphs[1]).col, 0);
        assert_ne!(
            text_vertices(&glyphs[0]).fill[0].position[0],
            text_vertices(&glyphs[1]).fill[0].position[0]
        );
        assert_eq!(spans[0].segment_id, SegmentId::Lite(8));
        assert_eq!(spans[0].glyph_range, 0..glyph_count);
    }

    #[test]
    fn tiqian_output_replays_line_end_hyphen_at_the_line_visual_end() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle::default();
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![TextRun {
                    text: "中".to_string(),
                    style: style.clone(),
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(10)),
                        start: HuoziScalarOffset(0),
                        end: HuoziScalarOffset(1),
                    },
                }],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &style,
        );
        let crate::layout::tiqian_input::HuoziTiqianInput {
            layout_input,
            source_map,
            ..
        } = input;
        let text = layout_input.content.text.clone();
        let request = FontBackendRequest::new(
            text.clone(),
            text_range(0, text.scalar_len().value()),
            layout_input.text_style.clone(),
            FontRole::CjkText,
        );
        let shaped = huozi.font_manager.shape(&request);
        let hyphen = huozi.font_manager.shape(&FontBackendRequest::new(
            Text::from("-"),
            text_range(0, 1),
            layout_input.text_style.clone(),
            FontRole::WesternText,
        ));
        let hyphen_advance = hyphen.shaping.clusters[0].advance;
        let hyphen_glyphs = hyphen
            .shaping
            .glyph_runs
            .into_iter()
            .flat_map(|run| run.glyphs)
            .collect();
        let layout_result = LayoutResult::new(
            layout_input,
            Size {
                width: 48.0,
                height: 48.0,
            },
            shaped.shaping.clusters,
            shaped.shaping.glyph_runs,
            vec![
                LineBox::builder(
                    text_range(0, 1),
                    IntRange::new(0, 0),
                    32.0,
                    0.0,
                    48.0,
                    48.0,
                    48.0,
                    48.0,
                )
                .hyphen_advance(hyphen_advance)
                .hyphen_glyphs(hyphen_glyphs)
                .build(),
            ],
        );

        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &layout_result,
            Some(&source_map),
            &[],
            &ColorSpace::SRGB,
            0,
            0.0,
            f32::INFINITY,
        );
        let glyphs = output.glyphs;
        let spans = crate::layout::tiqian_output::segment_glyph_spans(&output.glyph_segments);

        assert_eq!(glyphs.len(), 2);
        assert_eq!(text_vertices(&glyphs[1]).x, 48);
        assert_eq!(text_vertices(&glyphs[1]).row, 0);
        assert_eq!(text_vertices(&glyphs[1]).col, 0);
        assert_eq!(spans[0].segment_id, SegmentId::Lite(10));
        assert_eq!(spans[0].glyph_range, 0..2);
    }

    #[test]
    fn tiqian_output_drops_a_line_that_exceeds_box_height() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle::default();
        let layout_style = LayoutStyle {
            box_height: Some(40.0),
            ..LayoutStyle::default()
        };
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![TextRun {
                    text: "中".to_string(),
                    style: style.clone(),
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(9)),
                        start: HuoziScalarOffset(0),
                        end: HuoziScalarOffset(1),
                    },
                }],
                span_id: None,
            }],
            &layout_style,
            &style,
        );
        let crate::layout::tiqian_input::HuoziTiqianInput {
            layout_input,
            source_map,
            ..
        } = input;
        let text = layout_input.content.text.clone();
        let request = FontBackendRequest::new(
            text.clone(),
            text_range(0, text.scalar_len().value()),
            layout_input.text_style.clone(),
            FontRole::CjkText,
        );
        let shaped = huozi.font_manager.shape(&request);
        let layout_result = LayoutResult::new(
            layout_input,
            Size {
                width: shaped.shaping.glyph_runs[0].advance,
                height: 48.0,
            },
            shaped.shaping.clusters,
            shaped.shaping.glyph_runs,
            vec![
                LineBox::builder(
                    text_range(0, 1),
                    IntRange::new(0, 0),
                    32.0,
                    0.0,
                    48.0,
                    32.0,
                    32.0,
                    32.0,
                )
                .build(),
            ],
        );

        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &layout_result,
            Some(&source_map),
            &[],
            &ColorSpace::SRGB,
            0,
            0.0,
            40.0,
        );
        let glyphs = output.glyphs;
        let spans = crate::layout::tiqian_output::segment_glyph_spans(&output.glyph_segments);
        let height = output.height;

        assert!(glyphs.is_empty());
        assert!(spans.is_empty());
        assert_eq!(height, 0.0);
    }

    #[test]
    fn tiqian_output_measures_the_marker_on_an_independent_empty_line() {
        use crate::glyph_vertices::TextRole;
        use crate::layout::Ellipsis;
        use tiqian::core::geometry::BlockContinuation;

        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let mut input = HuoziTiqianInputAdapter::adapt(
            &[],
            &LayoutStyle {
                box_width: Some(96.0),
                block_indent: 1.0,
                block_ellipsis: Some(Ellipsis::new("末")),
                ..Default::default()
            },
            &HuoziTextStyle::default(),
        )
        .layout_input;
        input.constraints = input
            .constraints
            .with_block_continuation(BlockContinuation::Hidden);
        let result = huozi.layout_engine.layout(input);
        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &result,
            None,
            &[],
            &ColorSpace::SRGB,
            2,
            96.0,
            48.0,
        );
        assert_eq!(1, output.visual_lines);
        assert_eq!(1, output.glyphs.len());
        let marker = text_vertices(&output.glyphs[0]);
        assert_eq!(
            (TextRole::Ellipsis, 2, 0),
            (marker.role, marker.row, marker.col)
        );
        assert_eq!((32, 96), (marker.x, marker.y));
        assert_eq!(64.0, output.ellipses[0].rect.right);
        assert_eq!((64.0, 48.0), (output.width, output.height));
    }

    #[test]
    fn tiqian_output_accepts_missing_source_map_and_document_offsets() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let style = HuoziTextStyle::default();
        let input = HuoziTiqianInputAdapter::adapt(
            &[TextSpan {
                runs: vec![TextRun {
                    text: "中".to_string(),
                    style: style.clone(),
                    source_range: SourceRange {
                        segment_id: Some(SegmentId::Lite(11)),
                        start: HuoziScalarOffset(0),
                        end: HuoziScalarOffset(1),
                    },
                }],
                span_id: None,
            }],
            &LayoutStyle::default(),
            &style,
        );
        let layout_result = huozi.layout_engine.layout(input.layout_input);

        let output = HuoziTiqianOutputAdapter::adapt(
            &mut huozi,
            &layout_result,
            None,
            &[],
            &ColorSpace::SRGB,
            5,
            10.0,
            f32::INFINITY,
        );
        let glyphs = output.glyphs;
        let spans = crate::layout::tiqian_output::segment_glyph_spans(&output.glyph_segments);

        assert_eq!(glyphs.len(), 1);
        let glyph = text_vertices(&glyphs[0]);
        assert_eq!(glyph.row, 5);
        assert_eq!(glyph.col, 0);
        assert_eq!(glyph.y, 10);
        assert!(spans.is_empty());
    }

    /// 图集写入沿用字形路径的放置约定：按整格预留网格块，位图在块内居中。
    ///
    /// 若改成靠块左上角放置，块内余量会全部堆在右侧与下侧；模板的描边与阴影外扩范围也会随之
    /// 不对称。
    #[test]
    fn atlas_bitmap_is_centered_in_its_grid_block() {
        let font = include_bytes!("../resources/fonts/SourceHanSansSC-VF.otf");
        let mut huozi = Huozi::new(vec![FontSource::new(font.to_vec())]).unwrap();
        let grid_size = GRID_SIZE as i32;

        // 一个单格尺寸，一个跨两格的尺寸；两者块内都会留下余量。
        for (width, height) in [(40_u32, 20_u32), (140, 20)] {
            let bitmap = vec![0_u8; (width * height) as usize];
            let slot = huozi.write_atlas_bitmap(&bitmap, width, height);

            let left = slot.offset_x - slot.grid_x;
            let right =
                slot.grid_x + grid_size * slot.grid_width as i32 - slot.offset_x - width as i32;
            assert!(left >= 0 && right >= 0, "位图超出了网格块");
            assert!(
                (left - right).abs() <= 1,
                "{width}x{height} 的左右余量不对称：{left} vs {right}"
            );

            let top = slot.offset_y - slot.grid_y;
            let bottom =
                slot.grid_y + grid_size * slot.grid_height as i32 - slot.offset_y - height as i32;
            assert!(top >= 0 && bottom >= 0, "位图超出了网格块");
            assert!(
                (top - bottom).abs() <= 1,
                "{width}x{height} 的上下余量不对称：{top} vs {bottom}"
            );
        }
    }

    /// 取出文字变体；测试遇到其他变体说明该用例假设已被破坏。
    fn text_vertices(element: &UnitVertices) -> &crate::glyph_vertices::TextVertices {
        match element {
            UnitVertices::Text(text) => text,
            other => panic!("expected a text element, got {other:?}"),
        }
    }
}

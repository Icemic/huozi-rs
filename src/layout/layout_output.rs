use tiqian::core::geometry::Rect;
pub use tiqian::layout::ellipsis::EllipsisDirection;

use crate::glyph_vertices::UnitVertices;

use super::SegmentGlyphSpan;

/// 富文本布局的公开输出。
#[derive(Debug, Clone)]
pub struct RichTextLayoutOutput {
    pub glyphs: Vec<UnitVertices>,
    pub segment_glyph_spans: Vec<SegmentGlyphSpan>,
    pub interactions: Vec<Interaction>,
    /// 静态布局有正文被截短或有行未能完整显示。标记放不下时仍可能为真。
    pub truncated: bool,
    /// 按文档行号排列的合成标记，包含成功应用的空字符串标记。
    pub ellipses: Vec<EllipsisPlacement>,
    pub width: u32,
    pub height: u32,
}

/// 一枚行尾标记的文档几何，不属于正文或交互区。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EllipsisPlacement {
    pub direction: EllipsisDirection,
    pub row: u32,
    /// 标记占用框，不含与正文的间距或行尾预留区。
    pub rect: Rect,
    /// 配置的行尾预留量，单位为布局像素，可为负数。
    pub offset: f32,
}

/// 调用方声明的交互元素及其可见区域。
#[derive(Debug, Clone, PartialEq)]
pub struct Interaction {
    pub id: String,
    pub areas: Vec<InteractionArea>,
}

/// 一个最终排版单元对应的交互区域。
#[derive(Debug, Clone, PartialEq)]
pub struct InteractionArea {
    pub rect: Rect,
    pub row: u32,
    pub col: u32,
}

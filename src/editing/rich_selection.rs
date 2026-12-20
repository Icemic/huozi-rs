use tiqian::core::geometry::{ScalarOffset, TextRange};
use tiqian::editing::Affinity;

pub use tiqian::editing::SelectionGranularity as DocumentSelectionGranularity;

use super::rich_document::RichParagraph;

/// 文档级光标位置：文档 scalar offset 与附着方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DocumentCursor {
    offset: ScalarOffset,
    affinity: Affinity,
}

impl DocumentCursor {
    pub(crate) fn new(offset: ScalarOffset, affinity: Affinity) -> Self {
        Self { offset, affinity }
    }

    pub fn offset(self) -> ScalarOffset {
        self.offset
    }

    pub fn affinity(self) -> Affinity {
        self.affinity
    }
}

/// 文档级选区锚点粒度。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum DocumentAnchorBase {
    #[default]
    Cluster,
    Word(DocumentCursor, DocumentCursor),
    Line(DocumentCursor, DocumentCursor),
}

/// 跨段落的文档级选区状态。
#[derive(Clone, Copy, Debug, Default)]
pub struct DocumentSelection {
    anchor: DocumentCursor,
    focus: DocumentCursor,
    anchor_base: DocumentAnchorBase,
    h_pos: Option<f32>,
}

impl PartialEq for DocumentSelection {
    fn eq(&self, other: &Self) -> bool {
        self.anchor == other.anchor && self.focus == other.focus
    }
}

impl Eq for DocumentSelection {}

impl DocumentSelection {
    pub(crate) fn new(anchor: DocumentCursor, focus: DocumentCursor) -> Self {
        Self {
            anchor,
            focus,
            anchor_base: DocumentAnchorBase::Cluster,
            h_pos: None,
        }
    }

    pub(crate) fn with_granularity_base(
        anchor: DocumentCursor,
        focus: DocumentCursor,
        granularity: DocumentSelectionGranularity,
        base: Option<[DocumentCursor; 2]>,
        h_pos: Option<f32>,
    ) -> Self {
        let anchor_base = match (granularity, base) {
            (DocumentSelectionGranularity::Word, Some([start, end])) => {
                DocumentAnchorBase::Word(start, end)
            }
            (DocumentSelectionGranularity::Line, Some([start, end])) => {
                DocumentAnchorBase::Line(start, end)
            }
            _ => DocumentAnchorBase::Cluster,
        };
        Self {
            anchor,
            focus,
            anchor_base,
            h_pos,
        }
    }

    pub fn anchor(&self) -> DocumentCursor {
        self.anchor
    }

    pub fn focus(&self) -> DocumentCursor {
        self.focus
    }

    pub fn granularity(&self) -> DocumentSelectionGranularity {
        match self.anchor_base {
            DocumentAnchorBase::Cluster => DocumentSelectionGranularity::Cluster,
            DocumentAnchorBase::Word(_, _) => DocumentSelectionGranularity::Word,
            DocumentAnchorBase::Line(_, _) => DocumentSelectionGranularity::Line,
        }
    }

    pub fn is_collapsed(&self) -> bool {
        self.anchor.offset == self.focus.offset
    }

    pub fn text_range(&self) -> TextRange {
        let start = self.anchor.offset.min(self.focus.offset);
        let end = self.anchor.offset.max(self.focus.offset);
        TextRange::new(start, end)
    }

    pub fn h_pos(&self) -> Option<f32> {
        self.h_pos
    }

    pub fn collapse(&self) -> Self {
        Self::new(self.focus, self.focus)
    }

    pub fn extend(&self, focus: DocumentCursor) -> Self {
        Self::new(self.anchor, focus)
    }

    pub(crate) fn base_range(&self) -> Option<[DocumentCursor; 2]> {
        match self.anchor_base {
            DocumentAnchorBase::Cluster => None,
            DocumentAnchorBase::Word(start, end) | DocumentAnchorBase::Line(start, end) => {
                Some([start, end])
            }
        }
    }
}

/// 段落显示文本在文档坐标中的起点与长度映射。
#[derive(Clone, Debug, Default)]
pub(crate) struct DocumentOffsets {
    starts: Vec<ScalarOffset>,
    lengths: Vec<ScalarOffset>,
    total: ScalarOffset,
}

impl DocumentOffsets {
    pub(crate) fn new(paragraphs: &[RichParagraph]) -> Self {
        let lengths = paragraphs
            .iter()
            .map(RichParagraph::scalar_len)
            .collect();
        Self::from_lengths(lengths)
    }

    pub(crate) fn from_lengths(lengths: Vec<ScalarOffset>) -> Self {
        let mut offsets = Self {
            starts: vec![ScalarOffset::ZERO; lengths.len()],
            lengths,
            total: ScalarOffset::ZERO,
        };
        offsets.rebuild_starts();
        offsets
    }

    pub(crate) fn update_length(&mut self, paragraph_index: usize, length: ScalarOffset) {
        if let Some(slot) = self.lengths.get_mut(paragraph_index) {
            *slot = length;
            self.rebuild_starts();
        }
    }

    pub(crate) fn insert_paragraph(&mut self, paragraph_index: usize, length: ScalarOffset) {
        let index = paragraph_index.min(self.lengths.len());
        self.lengths.insert(index, length);
        self.starts.insert(index, ScalarOffset::ZERO);
        self.rebuild_starts();
    }

    pub(crate) fn remove_paragraphs(&mut self, start: usize, count: usize) {
        if start >= self.lengths.len() || count == 0 {
            return;
        }
        let end = (start + count).min(self.lengths.len());
        self.lengths.drain(start..end);
        self.starts.drain(start..end);
        self.rebuild_starts();
    }

    fn rebuild_starts(&mut self) {
        let mut cursor = 0_i32;
        for (index, length) in self.lengths.iter().enumerate() {
            self.starts[index] = ScalarOffset::new(cursor);
            cursor += length.value() + 1;
        }
        self.total = match (self.starts.last(), self.lengths.last()) {
            (Some(start), Some(length)) => {
                ScalarOffset::new(start.value() + length.value())
            }
            _ => ScalarOffset::ZERO,
        };
    }

    pub(crate) fn total(&self) -> ScalarOffset {
        self.total
    }

    pub(crate) fn start(&self, paragraph_index: usize) -> ScalarOffset {
        self.starts
            .get(paragraph_index)
            .copied()
            .unwrap_or(ScalarOffset::ZERO)
    }

    pub(crate) fn length(&self, paragraph_index: usize) -> ScalarOffset {
        self.lengths
            .get(paragraph_index)
            .copied()
            .unwrap_or(ScalarOffset::ZERO)
    }

    pub(crate) fn paragraph_at(&self, offset: ScalarOffset) -> usize {
        let last = self.starts.len().saturating_sub(1);
        let offset = offset.min(self.total);
        self.starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
            .min(last)
    }

    pub(crate) fn locate(&self, offset: ScalarOffset) -> (usize, ScalarOffset) {
        let index = self.paragraph_at(offset);
        let local = (offset.min(self.total) - self.start(index))
            .clamp(0, self.length(index).value());
        (index, ScalarOffset::new(local))
    }

    pub(crate) fn to_document(
        &self,
        paragraph_index: usize,
        local: ScalarOffset,
    ) -> ScalarOffset {
        ScalarOffset::new(self.start(paragraph_index).value() + local.value())
    }
}

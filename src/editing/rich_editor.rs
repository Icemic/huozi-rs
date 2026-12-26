use tiqian::core::geometry::{LayoutConstraints, Rect, ScalarOffset, Size, TextRange};
use tiqian::core::layout_interaction_index::LayoutInteractionIndex;
use tiqian::core::layout_model::LayoutResult;
use tiqian::core::layout_queries::{empty_line_box, get_text_for_copy};
use tiqian::core::source_interaction_boundaries::SourceBoundaryBias;
use tiqian::core::text::Text;
use tiqian::core::text_model::{
    LayoutInput, RichTextLayer, RichTextLayerKind, RichTextLinePaint, RichTextPaint, RichTextSpan,
    TiqianTextContent,
};
use tiqian::editing::{Affinity, Cursor, Generation, Selection};
use tiqian::font::font_metrics::MetricBox;

use crate::Huozi;
use crate::layout::tiqian_input::{paragraph_style, tiqian_text_style};
use crate::layout::tiqian_output::{HuoziTiqianOutputAdapter, build_layout_output};
use crate::layout::{ColorSpace, LayoutStyle, RichTextLayoutOutput};
use crate::parser::{InlineScopeKind, ParagraphStyleOverride, TextStyle};

use super::rich_document::{RichDocument, RichParagraph};
use super::rich_projection::project_paragraph;
use super::rich_selection::{
    DocumentCursor, DocumentOffsets, DocumentSelection, DocumentSelectionGranularity,
};
use super::rich_style::{ScopeKey, StyleState, StyleValueState, TextStyleField};

/// 富文本文档编辑器与段落布局缓存。
pub struct RichTextEditor {
    document: RichDocument,
    layout_style: LayoutStyle,
    layouts: Vec<ParagraphLayout>,
    offsets: DocumentOffsets,
    active_paragraph: usize,
    selection: DocumentSelection,
    compose: Option<ComposeState>,
    show_cursor: bool,
    generation: Generation,
    /// 文档内容或样式修改代号；仅选择移动不改变该值。
    document_revision: u64,
}

#[derive(Clone, Copy, Debug)]
struct SingleCompose {
    paragraph_index: usize,
    base_local_range: TextRange,
}

struct ComposeState {
    /// 组合开始前文档坐标中的替换范围。
    base_range: TextRange,
    base_selection: DocumentSelection,
    text: String,
    /// 当前有效布局文档坐标中的组合范围。
    compose_range: TextRange,
    /// 组合下划线所在的段落下标与段内范围。
    underline: (usize, TextRange),
    single: Option<SingleCompose>,
    /// 跨段组合时保存的临时文档；单段组合使用局部 overlay 投影。
    overlay_document: Option<RichDocument>,
}

struct ParagraphLayout {
    result: LayoutResult,
    interaction: LayoutInteractionIndex,
    height: f32,
    width: f32,
    y_offset: f32,
    row_offset: u32,
    visual_lines: u32,
    dirty: bool,
    /// 该段缓存的刷新次数，用于判断哪些段落实际重排过。
    revision: u64,
}

impl ParagraphLayout {
    fn new(result: LayoutResult, dirty: bool) -> Self {
        let interaction = LayoutInteractionIndex::new(&result);
        let height = result
            .lines
            .last()
            .map(|line| line.bottom)
            .or_else(|| empty_line_box(&result).map(|line| line.bottom))
            .unwrap_or(0.0)
            .max(0.0);
        let width = result.size.width.max(0.0);
        let visual_lines = if !result.lines.is_empty() {
            result.lines.len() as u32
        } else if empty_line_box(&result).is_some() {
            1
        } else {
            0
        };
        Self {
            result,
            interaction,
            height,
            width,
            y_offset: 0.0,
            row_offset: 0,
            visual_lines,
            dirty,
            revision: 0,
        }
    }
}

impl RichTextEditor {
    pub fn new(initial_text_style: TextStyle) -> Self {
        Self::from_document(RichDocument::new(initial_text_style))
    }

    pub fn from_paragraph(paragraph: RichParagraph, initial_text_style: TextStyle) -> Self {
        Self::from_document(RichDocument {
            initial_text_style,
            paragraphs: vec![paragraph],
        })
    }

    pub fn from_document(mut document: RichDocument) -> Self {
        if document.paragraphs.is_empty() {
            log::warn!("rich text editor document has no paragraphs; inserting empty paragraph");
            document.paragraphs.push(RichParagraph::default());
        }
        let layout_style = LayoutStyle::default();
        let layouts = document
            .paragraphs
            .iter()
            .map(|paragraph| {
                placeholder_layout(paragraph, &layout_style, &document.initial_text_style)
            })
            .collect();
        let offsets = DocumentOffsets::new(&document.paragraphs);
        Self {
            document,
            layout_style,
            layouts,
            offsets,
            active_paragraph: 0,
            selection: DocumentSelection::default(),
            compose: None,
            show_cursor: true,
            generation: Generation::default(),
            document_revision: 0,
        }
    }

    pub fn document(&self) -> &RichDocument {
        &self.document
    }

    pub fn paragraph(&self) -> &RichParagraph {
        self.document
            .paragraphs
            .get(self.active_paragraph)
            .unwrap_or(&self.document.paragraphs[0])
    }

    pub fn active_paragraph_index(&self) -> usize {
        self.active_paragraph
    }

    pub fn layout_style(&self) -> &LayoutStyle {
        &self.layout_style
    }

    pub fn selection(&self) -> &DocumentSelection {
        &self.selection
    }

    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// 文档内容或样式修改代号；仅移动选区与布局样式变化不递增。
    pub fn document_revision(&self) -> u64 {
        self.document_revision
    }

    pub fn is_composing(&self) -> bool {
        self.compose.is_some()
    }

    pub fn compose_range(&self) -> Option<TextRange> {
        self.compose.as_ref().map(|compose| compose.compose_range)
    }

    pub fn set_layout_style(&mut self, style: LayoutStyle) {
        self.layout_style = style;
        for layout in &mut self.layouts {
            layout.dirty = true;
        }
        self.generation.bump();
    }

    pub fn set_paragraph_style(&mut self, style: ParagraphStyleOverride) {
        if self.is_composing() {
            return;
        }
        let Some(paragraph) = self.document.paragraphs.get_mut(self.active_paragraph) else {
            return;
        };
        if paragraph.paragraph_style == style {
            return;
        }
        paragraph.paragraph_style = style;
        if let Some(layout) = self.layouts.get_mut(self.active_paragraph) {
            layout.dirty = true;
        }
        self.document_revision = self.document_revision.wrapping_add(1);
        self.generation.bump();
    }

    /// 替换编辑器文档，保留 `LayoutStyle` 与当前选区的受限位置。
    pub fn set_document(&mut self, mut document: RichDocument) {
        if document.paragraphs.is_empty() {
            log::warn!("rich text editor document has no paragraphs; inserting empty paragraph");
            document.paragraphs.push(RichParagraph::default());
        }
        self.document = document;
        self.compose = None;
        self.show_cursor = true;
        self.layouts = self
            .document
            .paragraphs
            .iter()
            .map(|paragraph| {
                placeholder_layout(
                    paragraph,
                    &self.layout_style,
                    &self.document.initial_text_style,
                )
            })
            .collect();
        self.offsets = DocumentOffsets::new(&self.document.paragraphs);
        let total = self.offsets.total();
        let anchor_offset = self.selection.anchor().offset().min(total);
        let focus_offset = self.selection.focus().offset().min(total);
        let anchor = DocumentCursor::new(anchor_offset, self.selection.anchor().affinity());
        let focus = DocumentCursor::new(focus_offset, self.selection.focus().affinity());
        self.selection = DocumentSelection::new(anchor, focus);
        self.active_paragraph = self.offsets.paragraph_at(focus_offset);
        self.document_revision = self.document_revision.wrapping_add(1);
        self.generation.bump();
    }

    /// 当前选区或折叠光标位置是否存在可操作的文字样式目标。
    pub fn has_text_style_target(&self) -> bool {
        self.document
            .target_range(&self.offsets, self.selection.text_range(), None)
            .is_some()
    }

    /// 当前选区或折叠光标目标上的文字样式开关状态。
    pub fn text_style_state(&self, predicate: impl Fn(&TextStyle) -> bool) -> StyleState {
        self.document.text_style_state_with_offsets(
            &self.offsets,
            self.selection.text_range(),
            predicate,
        )
    }

    /// 当前选区或折叠光标目标上的文字样式字段值状态。
    pub fn text_style_value_state<T: PartialEq>(
        &self,
        extract: impl Fn(&TextStyle) -> T,
    ) -> StyleValueState<T> {
        self.document.text_style_value_state_with_offsets(
            &self.offsets,
            self.selection.text_range(),
            extract,
        )
    }

    /// 当前选区或折叠光标目标上的范围语义开关状态。
    pub fn scope_state(&self, key: ScopeKey) -> StyleState {
        self.document
            .scope_state_with_offsets(&self.offsets, self.selection.text_range(), key)
    }

    /// 当前选区或折叠光标目标上的范围语义属性值状态。
    pub fn scope_value_state<T: PartialEq>(
        &self,
        key: ScopeKey,
        extract: impl Fn(&InlineScopeKind) -> T,
    ) -> StyleValueState<T> {
        self.document.scope_value_state_with_offsets(
            &self.offsets,
            self.selection.text_range(),
            key,
            extract,
        )
    }

    /// 对当前选区或折叠光标目标应用文字样式变换。
    pub fn update_text_style(
        &mut self,
        huozi: &mut Huozi,
        mut update: impl FnMut(&mut TextStyle),
    ) -> bool {
        if self.is_composing() {
            return false;
        }
        let affected = self.document.transform_text_style_range(
            &self.offsets,
            self.selection.text_range(),
            |style, _| update(style),
        );
        self.finish_style_command(huozi, affected)
    }

    /// 清除当前选区或折叠光标目标上的指定文字样式字段覆盖。
    pub fn clear_text_style_field(&mut self, huozi: &mut Huozi, field: TextStyleField) -> bool {
        if self.is_composing() {
            return false;
        }
        let affected = self.document.transform_text_style_range(
            &self.offsets,
            self.selection.text_range(),
            |style, inherited| {
                field.restore(style, inherited);
            },
        );
        self.finish_style_command(huozi, affected)
    }

    /// 清除当前选区或折叠光标目标上的全部局部文字样式。
    pub fn clear_text_style(&mut self, huozi: &mut Huozi) -> bool {
        if self.is_composing() {
            return false;
        }
        let affected = self.document.transform_text_style_range(
            &self.offsets,
            self.selection.text_range(),
            TextStyle::clone_from,
        );
        self.finish_style_command(huozi, affected)
    }

    /// 清除当前选区或折叠光标目标上的局部文字样式与全部范围语义。
    pub fn clear_local_formatting(&mut self, huozi: &mut Huozi) -> bool {
        if self.is_composing() {
            return false;
        }
        let range = self.selection.text_range();
        let Some(target) = self.document.target_range(&self.offsets, range, None) else {
            return false;
        };
        let mut affected =
            self.document
                .transform_text_style_range(&self.offsets, target, TextStyle::clone_from);
        affected.extend(
            self.document
                .mutate_scope_range(&self.offsets, target, None, None),
        );
        affected.sort_unstable();
        affected.dedup();
        self.finish_style_command(huozi, affected)
    }

    /// 当前选区或折叠光标目标内是否存在局部文字样式或范围语义。
    pub fn has_local_formatting(&self) -> bool {
        self.document
            .has_local_formatting_with_offsets(&self.offsets, self.selection.text_range())
    }

    /// 在当前选区或折叠光标目标上添加或替换范围语义。
    pub fn set_scope(&mut self, huozi: &mut Huozi, kind: InlineScopeKind) -> bool {
        if self.is_composing() {
            return false;
        }
        let affected = self.document.mutate_scope_range(
            &self.offsets,
            self.selection.text_range(),
            Some(ScopeKey::of(&kind)),
            Some(&kind),
        );
        self.finish_style_command(huozi, affected)
    }

    /// 从当前选区或折叠光标目标移除指定类别范围语义。
    pub fn remove_scope(&mut self, huozi: &mut Huozi, key: ScopeKey) -> bool {
        if self.is_composing() {
            return false;
        }
        let affected = self.document.mutate_scope_range(
            &self.offsets,
            self.selection.text_range(),
            Some(key),
            None,
        );
        self.finish_style_command(huozi, affected)
    }

    /// 切换范围语义：当前全部覆盖时移除，否则添加或替换。
    pub fn toggle_scope(&mut self, huozi: &mut Huozi, kind: InlineScopeKind) -> bool {
        match self.scope_state(ScopeKey::of(&kind)) {
            StyleState::Active => self.remove_scope(huozi, ScopeKey::of(&kind)),
            StyleState::Inactive | StyleState::Mixed => self.set_scope(huozi, kind),
            StyleState::Disabled => false,
        }
    }

    fn finish_style_command(&mut self, huozi: &mut Huozi, affected: Vec<usize>) -> bool {
        if affected.is_empty() {
            return false;
        }
        for index in affected {
            if let Some(layout) = self.layouts.get_mut(index) {
                layout.dirty = true;
            }
        }
        self.document_revision = self.document_revision.wrapping_add(1);
        self.generation.bump();
        self.refresh_layout(huozi);
        true
    }

    /// 按需刷新所有脏段落的布局缓存。
    pub fn refresh_layout(&mut self, huozi: &mut Huozi) {
        let mut layout_changed = false;
        {
            let Self {
                document,
                layout_style,
                layouts,
                compose,
                ..
            } = self;
            if let Some(compose) = compose.as_ref().filter(|c| c.overlay_document.is_some()) {
                let overlay = compose.overlay_document.as_ref().unwrap();
                let underline = compose.underline;
                for index in 0..overlay.paragraphs.len() {
                    if !layouts[index].dirty {
                        continue;
                    }
                    let mut input = project_paragraph(
                        &overlay.paragraphs[index],
                        layout_style,
                        &overlay.initial_text_style,
                        f32::INFINITY,
                        0,
                    );
                    if underline.0 == index {
                        add_compose_underline(&mut input.layout_input, underline.1);
                    }
                    let result = huozi.layout_engine_mut().layout(input.layout_input);
                    let revision = layouts[index].revision.wrapping_add(1);
                    let mut layout = ParagraphLayout::new(result, false);
                    layout.revision = revision;
                    layouts[index] = layout;
                    layout_changed = true;
                }
            } else {
                let single = compose.as_ref().and_then(|compose| compose.single);
                let compose_text = compose.as_ref().map(|compose| compose.text.as_str());
                for index in 0..document.paragraphs.len() {
                    if !layouts[index].dirty {
                        continue;
                    }
                    let input = if let (Some(single), Some(text)) = (single, compose_text)
                        && single.paragraph_index == index
                    {
                        let mut overlay = document.paragraphs[index].clone();
                        let inserted = overlay.replace_range(single.base_local_range, text);
                        let mut input = project_paragraph(
                            &overlay,
                            layout_style,
                            &document.initial_text_style,
                            f32::INFINITY,
                            0,
                        );
                        add_compose_underline(&mut input.layout_input, inserted);
                        input
                    } else {
                        project_paragraph(
                            &document.paragraphs[index],
                            layout_style,
                            &document.initial_text_style,
                            f32::INFINITY,
                            0,
                        )
                    };
                    let result = huozi.layout_engine_mut().layout(input.layout_input);
                    let revision = layouts[index].revision.wrapping_add(1);
                    let mut layout = ParagraphLayout::new(result, false);
                    layout.revision = revision;
                    layouts[index] = layout;
                    layout_changed = true;
                }
            }
        }
        if layout_changed {
            self.update_layout_positions();
            self.generation.bump();
            self.refresh_selection();
        }
    }

    fn update_layout_positions(&mut self) {
        let mut y = 0.0_f32;
        let mut row = 0_u32;
        for layout in &mut self.layouts {
            layout.y_offset = y;
            layout.row_offset = row;
            y += layout.height;
            row += layout.visual_lines;
        }
    }

    fn refresh_selection(&mut self) {
        let selection = self.normalize_selection(self.selection);
        self.set_selection(selection);
    }

    pub fn layout<'a>(&'a mut self, huozi: &mut Huozi) -> RichEditorLayout<'a> {
        self.refresh_layout(huozi);
        RichEditorLayout { editor: self }
    }

    fn set_selection(&mut self, selection: DocumentSelection) {
        if selection != self.selection {
            self.selection = selection;
            self.generation.bump();
        } else {
            self.selection = selection;
        }
        self.active_paragraph = self.offsets.paragraph_at(self.selection.focus().offset());
    }

    fn normalize_document_cursor(&self, cursor: DocumentCursor) -> DocumentCursor {
        let total = self.offsets.total();
        let offset = cursor.offset().min(total);
        let (paragraph_index, local) = self.offsets.locate(offset);
        let Some(layout) = self.layouts.get(paragraph_index) else {
            return DocumentCursor::new(offset, cursor.affinity());
        };
        let local_cursor = Cursor::from_offset(
            &layout.result,
            &layout.interaction,
            local,
            cursor.affinity(),
        );
        DocumentCursor::new(
            self.offsets
                .to_document(paragraph_index, local_cursor.offset()),
            local_cursor.affinity(),
        )
    }

    fn normalize_selection(&self, selection: DocumentSelection) -> DocumentSelection {
        let anchor = self.normalize_document_cursor(selection.anchor());
        let focus = self.normalize_document_cursor(selection.focus());
        let base = selection.base_range().map(|[start, end]| {
            [
                self.normalize_document_cursor(start),
                self.normalize_document_cursor(end),
            ]
        });
        DocumentSelection::with_granularity_base(
            anchor,
            focus,
            selection.granularity(),
            base,
            selection.h_pos(),
        )
    }

    fn local_cursor_for(&self, cursor: DocumentCursor) -> (usize, Cursor) {
        let normalized = self.normalize_document_cursor(cursor);
        let (paragraph_index, local) = self.offsets.locate(normalized.offset());
        let layout = &self.layouts[paragraph_index];
        let local_cursor = Cursor::from_offset(
            &layout.result,
            &layout.interaction,
            local,
            normalized.affinity(),
        );
        (paragraph_index, local_cursor)
    }

    fn doc_cursor_from_local(&self, paragraph_index: usize, cursor: Cursor) -> DocumentCursor {
        DocumentCursor::new(
            self.offsets.to_document(paragraph_index, cursor.offset()),
            cursor.affinity(),
        )
    }

    fn doc_cursor_at(&self, offset: ScalarOffset, affinity: Affinity) -> DocumentCursor {
        self.normalize_document_cursor(DocumentCursor::new(offset, affinity))
    }

    fn set_collapsed_doc_selection(&mut self, offset: ScalarOffset, affinity: Affinity) {
        let cursor = self.doc_cursor_at(offset, affinity);
        self.set_selection(DocumentSelection::new(cursor, cursor));
    }

    fn update_selection(
        &mut self,
        huozi: &mut Huozi,
        update: impl FnOnce(&Self) -> DocumentSelection,
    ) {
        if self.is_composing() {
            return;
        }
        self.refresh_layout(huozi);
        let selection = update(self);
        self.set_selection(selection);
    }

    pub fn collapse_selection(&mut self) {
        if self.is_composing() {
            return;
        }
        self.set_selection(self.selection.collapse());
    }

    pub fn move_to_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| {
            let cursor = editor.cursor_at_point(x, y);
            DocumentSelection::new(cursor, cursor)
        });
    }

    pub fn move_to_offset(&mut self, huozi: &mut Huozi, offset: ScalarOffset) {
        self.update_selection(huozi, |editor| {
            let cursor = editor.doc_cursor_at(offset, Affinity::Downstream);
            DocumentSelection::new(cursor, cursor)
        });
    }

    pub fn move_left(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_visual(&editor.selection, false, false)
        });
    }

    pub fn move_right(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_visual(&editor.selection, true, false)
        });
    }

    pub fn move_word_left(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_word(&editor.selection, false, false)
        });
    }

    pub fn move_word_right(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_word(&editor.selection, true, false)
        });
    }

    pub fn move_up(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line(&editor.selection, -1, false)
        });
    }

    pub fn move_down(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line(&editor.selection, 1, false)
        });
    }

    pub fn move_to_line_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::Start, false)
        });
    }

    pub fn move_to_line_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::End, false)
        });
    }

    pub fn move_to_hard_line_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::HardStart, false)
        });
    }

    pub fn move_to_hard_line_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::HardEnd, false)
        });
    }

    pub fn move_to_text_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            let cursor = editor.doc_cursor_at(ScalarOffset::ZERO, Affinity::Downstream);
            DocumentSelection::new(cursor, cursor)
        });
    }

    pub fn move_to_text_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            let cursor = editor.doc_cursor_at(editor.offsets.total(), Affinity::Upstream);
            DocumentSelection::new(cursor, cursor)
        });
    }

    pub fn select_left(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_visual(&editor.selection, false, true)
        });
    }

    pub fn select_right(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_visual(&editor.selection, true, true)
        });
    }

    pub fn select_word_left(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_word(&editor.selection, false, true)
        });
    }

    pub fn select_word_right(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_word(&editor.selection, true, true)
        });
    }

    pub fn select_up(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line(&editor.selection, -1, true)
        });
    }

    pub fn select_down(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| editor.move_line(&editor.selection, 1, true));
    }

    pub fn select_to_line_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::Start, true)
        });
    }

    pub fn select_to_line_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::End, true)
        });
    }

    pub fn select_to_hard_line_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::HardStart, true)
        });
    }

    pub fn select_to_hard_line_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.move_line_edge(&editor.selection, LineEdge::HardEnd, true)
        });
    }

    pub fn select_to_text_start(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            let target = editor.doc_cursor_at(ScalarOffset::ZERO, Affinity::Downstream);
            editor.maybe_extend(&editor.selection, target, true, None)
        });
    }

    pub fn select_to_text_end(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            let target = editor.doc_cursor_at(editor.offsets.total(), Affinity::Upstream);
            editor.maybe_extend(&editor.selection, target, true, None)
        });
    }

    pub fn select_all(&mut self, huozi: &mut Huozi) {
        self.update_selection(huozi, |editor| {
            editor.select_document_range(TextRange::new(ScalarOffset::ZERO, editor.offsets.total()))
        });
    }

    pub fn select_range(&mut self, huozi: &mut Huozi, range: TextRange) {
        self.update_selection(huozi, |editor| editor.select_document_range(range));
    }

    pub fn select_word_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| editor.word_selection_at_point(x, y));
    }

    pub fn select_line_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| editor.line_selection_at_point(x, y, false));
    }

    pub fn select_hard_line_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| editor.line_selection_at_point(x, y, true));
    }

    pub fn extend_selection_to_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| {
            editor.extend_selection_to_point_in(&editor.selection, x, y)
        });
    }

    pub fn shift_click_extension(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.update_selection(huozi, |editor| {
            editor.shift_click_in(&editor.selection, x, y)
        });
    }

    pub fn extend_selection_to_offset(&mut self, huozi: &mut Huozi, offset: ScalarOffset) {
        self.update_selection(huozi, |editor| {
            let focus = editor.doc_cursor_at(offset, Affinity::Downstream);
            editor.selection.extend(focus)
        });
    }

    pub fn insert_or_replace_selection(&mut self, huozi: &mut Huozi, text: &str) {
        self.replace_selection_with(huozi, text);
    }

    pub fn delete_selection(&mut self, huozi: &mut Huozi) {
        self.replace_selection_with(huozi, "");
    }

    pub fn delete(&mut self, huozi: &mut Huozi) {
        if self.is_composing() {
            return;
        }
        if !self.selection.is_collapsed() {
            self.replace_selection_with(huozi, "");
            return;
        }
        self.refresh_layout(huozi);
        let focus = self.selection.focus();
        let (paragraph_index, local_cursor) = self.local_cursor_for(focus);
        let layout = &self.layouts[paragraph_index];
        let text_len = layout.result.input.content.text.scalar_len();
        let normalized = layout.interaction.text.coerce_offset(
            local_cursor.offset().min(text_len),
            SourceBoundaryBias::Nearest,
        );
        let boundaries = layout.interaction.text.unit_boundaries();
        let next = boundaries.partition_point(|&boundary| boundary <= normalized);
        let local_range = boundaries
            .get(next)
            .copied()
            .filter(|&end| end > normalized)
            .map(|end| TextRange::new(normalized, end));
        let doc_cursor_offset = self.offsets.to_document(paragraph_index, normalized);
        let paragraph_len = self.offsets.length(paragraph_index);
        if let Some(local_range) = local_range {
            let range = TextRange::new(
                self.offsets
                    .to_document(paragraph_index, local_range.start()),
                self.offsets.to_document(paragraph_index, local_range.end()),
            );
            self.replace_range_caret(huozi, range, "", focus.affinity(), false);
        } else if normalized.value() == paragraph_len.value()
            && paragraph_index + 1 < self.layouts.len()
        {
            let range = TextRange::new(
                doc_cursor_offset,
                ScalarOffset::new(doc_cursor_offset.value() + 1),
            );
            self.replace_range_caret(huozi, range, "", focus.affinity(), false);
        } else {
            self.set_collapsed_doc_selection(doc_cursor_offset, focus.affinity());
        }
    }

    pub fn backdelete(&mut self, huozi: &mut Huozi) {
        if self.is_composing() {
            return;
        }
        if !self.selection.is_collapsed() {
            self.replace_selection_with(huozi, "");
            return;
        }
        self.refresh_layout(huozi);
        let focus = self.selection.focus();
        let (paragraph_index, local_cursor) = self.local_cursor_for(focus);
        let layout = &self.layouts[paragraph_index];
        let text_len = layout.result.input.content.text.scalar_len();
        let normalized = layout.interaction.text.coerce_offset(
            local_cursor.offset().min(text_len),
            SourceBoundaryBias::Nearest,
        );
        let boundaries = layout.interaction.text.unit_boundaries();
        let count = boundaries.partition_point(|&boundary| boundary < normalized);
        let local_range = count
            .checked_sub(1)
            .and_then(|index| boundaries.get(index))
            .copied()
            .filter(|&start| start < normalized)
            .map(|start| TextRange::new(start, normalized));
        let doc_cursor_offset = self.offsets.to_document(paragraph_index, normalized);
        if let Some(local_range) = local_range {
            let range = TextRange::new(
                self.offsets
                    .to_document(paragraph_index, local_range.start()),
                self.offsets.to_document(paragraph_index, local_range.end()),
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else if normalized == ScalarOffset::ZERO && paragraph_index > 0 {
            let range = TextRange::new(
                ScalarOffset::new(doc_cursor_offset.value() - 1),
                doc_cursor_offset,
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else {
            self.set_collapsed_doc_selection(doc_cursor_offset, Affinity::Downstream);
        }
    }

    pub fn delete_word(&mut self, huozi: &mut Huozi) {
        if self.is_composing() {
            return;
        }
        if !self.selection.is_collapsed() {
            self.replace_selection_with(huozi, "");
            return;
        }
        self.refresh_layout(huozi);
        let focus = self.selection.focus();
        let (paragraph_index, local_cursor) = self.local_cursor_for(focus);
        let layout = &self.layouts[paragraph_index];
        let text_len = layout.result.input.content.text.scalar_len();
        let normalized = layout.interaction.text.coerce_offset(
            local_cursor.offset().min(text_len),
            SourceBoundaryBias::Nearest,
        );
        let end = layout.interaction.text.next_word_offset(normalized);
        let doc_cursor_offset = self.offsets.to_document(paragraph_index, normalized);
        let paragraph_len = self.offsets.length(paragraph_index);
        if end > normalized {
            let range = TextRange::new(
                doc_cursor_offset,
                self.offsets.to_document(paragraph_index, end),
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else if normalized.value() == paragraph_len.value()
            && paragraph_index + 1 < self.layouts.len()
        {
            let range = TextRange::new(
                doc_cursor_offset,
                ScalarOffset::new(doc_cursor_offset.value() + 1),
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else {
            self.set_collapsed_doc_selection(doc_cursor_offset, Affinity::Downstream);
        }
    }

    pub fn backdelete_word(&mut self, huozi: &mut Huozi) {
        if self.is_composing() {
            return;
        }
        if !self.selection.is_collapsed() {
            self.replace_selection_with(huozi, "");
            return;
        }
        self.refresh_layout(huozi);
        let focus = self.selection.focus();
        let (paragraph_index, local_cursor) = self.local_cursor_for(focus);
        let layout = &self.layouts[paragraph_index];
        let text_len = layout.result.input.content.text.scalar_len();
        let normalized = layout.interaction.text.coerce_offset(
            local_cursor.offset().min(text_len),
            SourceBoundaryBias::Nearest,
        );
        let start = layout.interaction.text.previous_word_offset(normalized);
        let doc_cursor_offset = self.offsets.to_document(paragraph_index, normalized);
        if start < normalized {
            let range = TextRange::new(
                self.offsets.to_document(paragraph_index, start),
                doc_cursor_offset,
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else if normalized == ScalarOffset::ZERO && paragraph_index > 0 {
            let range = TextRange::new(
                ScalarOffset::new(doc_cursor_offset.value() - 1),
                doc_cursor_offset,
            );
            self.replace_range_caret(huozi, range, "", Affinity::Downstream, false);
        } else {
            self.set_collapsed_doc_selection(doc_cursor_offset, Affinity::Downstream);
        }
    }

    pub fn insert_paragraph_break(&mut self, huozi: &mut Huozi) {
        if self.is_composing() {
            return;
        }
        if !self.selection.is_collapsed() {
            self.replace_selection_with(huozi, "");
        }
        self.refresh_layout(huozi);
        let cursor = self.selection.focus();
        let (paragraph_index, local) = self.offsets.locate(cursor.offset());
        let right = self.document.paragraphs[paragraph_index].split_at(local);
        self.document.paragraphs.insert(paragraph_index + 1, right);
        let left_len = self.document.paragraphs[paragraph_index].scalar_len();
        let right_len = self.document.paragraphs[paragraph_index + 1].scalar_len();
        let placeholder = placeholder_layout(
            &self.document.paragraphs[paragraph_index + 1],
            &self.layout_style,
            &self.document.initial_text_style,
        );
        self.layouts.insert(paragraph_index + 1, placeholder);
        self.layouts[paragraph_index].dirty = true;
        self.offsets.update_length(paragraph_index, left_len);
        self.offsets
            .insert_paragraph(paragraph_index + 1, right_len);
        self.document_revision = self.document_revision.wrapping_add(1);
        self.generation.bump();
        self.refresh_layout(huozi);
        let new_offset = self.offsets.start(paragraph_index + 1);
        self.set_collapsed_doc_selection(new_offset, Affinity::Downstream);
    }

    fn replace_selection_with(&mut self, huozi: &mut Huozi, replacement: &str) {
        if self.is_composing() {
            return;
        }
        self.refresh_layout(huozi);
        let range = self.selection.text_range();
        if range.is_empty() && replacement.is_empty() {
            return;
        }
        let inserted = self.replace_document_range_model(range, replacement);
        self.generation.bump();
        self.refresh_layout(huozi);
        let affinity = if ends_with_line_break(replacement) {
            Affinity::Downstream
        } else {
            Affinity::Upstream
        };
        self.set_collapsed_doc_selection(inserted.end(), affinity);
    }

    fn replace_range_caret(
        &mut self,
        huozi: &mut Huozi,
        range: TextRange,
        replacement: &str,
        affinity: Affinity,
        caret_at_end: bool,
    ) {
        let inserted = self.replace_document_range_model(range, replacement);
        self.generation.bump();
        self.refresh_layout(huozi);
        let offset = if caret_at_end {
            inserted.end()
        } else {
            inserted.start()
        };
        self.set_collapsed_doc_selection(offset, affinity);
    }

    fn replace_document_range_model(&mut self, range: TextRange, replacement: &str) -> TextRange {
        let outcome = replace_document_range_in(
            &mut self.document.paragraphs,
            &mut self.offsets,
            range,
            replacement,
        );
        if outcome.removed_paragraphs > 0 {
            let start = outcome.first_paragraph + 1;
            let end = start + outcome.removed_paragraphs;
            if end <= self.layouts.len() {
                self.layouts.drain(start..end);
            }
        }
        if let Some(layout) = self.layouts.get_mut(outcome.first_paragraph) {
            layout.dirty = true;
        }
        self.document_revision = self.document_revision.wrapping_add(1);
        outcome.inserted
    }

    pub fn set_compose(&mut self, huozi: &mut Huozi, text: &str, cursor: Option<(usize, usize)>) {
        if text.is_empty() {
            self.clear_compose(huozi);
            return;
        }
        if self.compose.is_none() {
            self.refresh_layout(huozi);
        }
        let preedit_len = ScalarOffset::new(text.chars().count() as i32);
        let (base_range, base_selection) = match self.compose.as_ref() {
            Some(compose) => (compose.base_range, compose.base_selection),
            None => (self.selection.text_range(), self.selection),
        };
        let compose_range = TextRange::new(
            base_range.start(),
            ScalarOffset::new(base_range.start().value() + preedit_len.value()),
        );
        let is_cross = if let Some(compose) = self.compose.as_ref() {
            compose.overlay_document.is_some()
        } else {
            let total = self.offsets.total();
            let (start_paragraph, _) = self.offsets.locate(base_range.start().min(total));
            let (end_paragraph, _) = self.offsets.locate(base_range.end().min(total));
            start_paragraph != end_paragraph
        };

        if is_cross {
            let mut overlay = self.document.clone();
            let mut overlay_offsets = DocumentOffsets::new(&overlay.paragraphs);
            let outcome = replace_document_range_in(
                &mut overlay.paragraphs,
                &mut overlay_offsets,
                base_range,
                text,
            );
            let (underline_paragraph, underline_local) =
                overlay_offsets.locate(outcome.inserted.start());
            let underline = (
                underline_paragraph,
                TextRange::new(
                    underline_local,
                    ScalarOffset::new(underline_local.value() + outcome.inserted.length()),
                ),
            );
            self.layouts = overlay
                .paragraphs
                .iter()
                .map(|paragraph| {
                    placeholder_layout(
                        paragraph,
                        &self.layout_style,
                        &self.document.initial_text_style,
                    )
                })
                .collect();
            self.offsets = overlay_offsets;
            self.compose = Some(ComposeState {
                base_range,
                base_selection,
                text: text.to_string(),
                compose_range: outcome.inserted,
                underline,
                single: None,
                overlay_document: Some(overlay),
            });
        } else {
            let single = if let Some(single) = self.compose.as_ref().and_then(|c| c.single) {
                single
            } else {
                let (paragraph_index, local_start) = self.offsets.locate(base_range.start());
                let (_, local_end) = self.offsets.locate(base_range.end());
                SingleCompose {
                    paragraph_index,
                    base_local_range: TextRange::new(local_start, local_end),
                }
            };
            let old_preedit_len = self
                .compose
                .as_ref()
                .map(|compose| ScalarOffset::new(compose.text.chars().count() as i32))
                .unwrap_or(ScalarOffset::ZERO);
            let effective_len = self.offsets.length(single.paragraph_index);
            let new_effective_len = if self.compose.is_some() {
                ScalarOffset::new(
                    effective_len.value() - old_preedit_len.value() + preedit_len.value(),
                )
            } else {
                ScalarOffset::new(
                    effective_len.value() - single.base_local_range.length() + preedit_len.value(),
                )
            };
            self.offsets
                .update_length(single.paragraph_index, new_effective_len);
            let underline_local = TextRange::new(
                single.base_local_range.start(),
                ScalarOffset::new(single.base_local_range.start().value() + preedit_len.value()),
            );
            if let Some(layout) = self.layouts.get_mut(single.paragraph_index) {
                layout.dirty = true;
            }
            self.compose = Some(ComposeState {
                base_range,
                base_selection,
                text: text.to_string(),
                compose_range,
                underline: (single.paragraph_index, underline_local),
                single: Some(single),
                overlay_document: None,
            });
        }

        self.show_cursor = cursor.is_some();
        self.generation.bump();
        self.refresh_layout(huozi);

        let (anchor_offset, focus_offset) = match cursor {
            Some((start_byte, end_byte)) => (
                ScalarOffset::new(
                    compose_range.start().value()
                        + preedit_scalar_at_byte(text, start_byte).value(),
                ),
                ScalarOffset::new(
                    compose_range.start().value() + preedit_scalar_at_byte(text, end_byte).value(),
                ),
            ),
            None => (compose_range.start(), compose_range.start()),
        };
        let anchor = self.doc_cursor_at(anchor_offset, Affinity::Downstream);
        let selection = if anchor.offset() == focus_offset || anchor_offset == focus_offset {
            DocumentSelection::new(anchor, anchor)
        } else {
            let focus = self.doc_cursor_at(focus_offset, Affinity::Upstream);
            if anchor.offset() == focus.offset() {
                DocumentSelection::new(anchor, anchor)
            } else {
                DocumentSelection::new(anchor, focus)
            }
        };
        self.set_selection(selection);
    }

    pub fn clear_compose(&mut self, huozi: &mut Huozi) {
        let Some(compose) = self.compose.take() else {
            return;
        };
        self.show_cursor = true;
        if compose.overlay_document.is_some() {
            self.offsets = DocumentOffsets::new(&self.document.paragraphs);
            self.layouts = self
                .document
                .paragraphs
                .iter()
                .map(|paragraph| {
                    placeholder_layout(
                        paragraph,
                        &self.layout_style,
                        &self.document.initial_text_style,
                    )
                })
                .collect();
        } else if let Some(single) = compose.single {
            let committed_len = self.document.paragraphs[single.paragraph_index].scalar_len();
            self.offsets
                .update_length(single.paragraph_index, committed_len);
            if let Some(layout) = self.layouts.get_mut(single.paragraph_index) {
                layout.dirty = true;
            }
        }
        self.generation.bump();
        self.refresh_layout(huozi);
        let selection = self.normalize_selection(compose.base_selection);
        self.set_selection(selection);
    }

    pub fn finish_compose(&mut self, huozi: &mut Huozi) {
        let Some(compose) = self.compose.take() else {
            return;
        };
        self.show_cursor = true;
        if compose.overlay_document.is_some() {
            self.offsets = DocumentOffsets::new(&self.document.paragraphs);
            self.layouts = self
                .document
                .paragraphs
                .iter()
                .map(|paragraph| {
                    placeholder_layout(
                        paragraph,
                        &self.layout_style,
                        &self.document.initial_text_style,
                    )
                })
                .collect();
        } else if let Some(single) = compose.single {
            let committed_len = self.document.paragraphs[single.paragraph_index].scalar_len();
            self.offsets
                .update_length(single.paragraph_index, committed_len);
        }
        let inserted = self.replace_document_range_model(compose.base_range, &compose.text);
        self.generation.bump();
        self.refresh_layout(huozi);
        let affinity = if ends_with_line_break(&compose.text) {
            Affinity::Downstream
        } else {
            Affinity::Upstream
        };
        self.set_collapsed_doc_selection(inserted.end(), affinity);
    }

    fn maybe_extend(
        &self,
        selection: &DocumentSelection,
        focus: DocumentCursor,
        extend: bool,
        h_pos: Option<f32>,
    ) -> DocumentSelection {
        if extend {
            DocumentSelection::with_granularity_base(
                selection.anchor(),
                focus,
                DocumentSelectionGranularity::Cluster,
                None,
                h_pos,
            )
        } else {
            DocumentSelection::with_granularity_base(
                focus,
                focus,
                DocumentSelectionGranularity::Cluster,
                None,
                h_pos,
            )
        }
    }

    fn cursor_visual_key(&self, cursor: DocumentCursor) -> (usize, f32, f32) {
        let normalized = self.normalize_document_cursor(cursor);
        let paragraph_index = self.offsets.paragraph_at(normalized.offset());
        let rect = self.cursor_geometry(normalized, 0.0);
        (paragraph_index, rect.top, rect.left)
    }

    fn move_visual(
        &self,
        selection: &DocumentSelection,
        forward: bool,
        extend: bool,
    ) -> DocumentSelection {
        if !selection.is_collapsed() && !extend {
            let anchor_key = self.cursor_visual_key(selection.anchor());
            let focus_key = self.cursor_visual_key(selection.focus());
            let chosen = if forward {
                if anchor_key > focus_key {
                    selection.anchor()
                } else {
                    selection.focus()
                }
            } else if anchor_key < focus_key {
                selection.anchor()
            } else {
                selection.focus()
            };
            return DocumentSelection::new(chosen, chosen);
        }
        let (paragraph_index, local_cursor) = self.local_cursor_for(selection.focus());
        let layout = &self.layouts[paragraph_index];
        let next_local = if forward {
            local_cursor.next_visual(&layout.result, &layout.interaction)
        } else {
            local_cursor.previous_visual(&layout.result, &layout.interaction)
        };
        let target = if next_local.offset() != local_cursor.offset()
            || next_local.affinity() != local_cursor.affinity()
        {
            self.doc_cursor_from_local(paragraph_index, next_local)
        } else if forward {
            if paragraph_index + 1 < self.layouts.len() {
                self.doc_cursor_at(
                    self.offsets.start(paragraph_index + 1),
                    Affinity::Downstream,
                )
            } else {
                self.doc_cursor_from_local(paragraph_index, local_cursor)
            }
        } else if paragraph_index > 0 {
            self.doc_cursor_at(
                ScalarOffset::new(self.offsets.start(paragraph_index).value() - 1),
                Affinity::Upstream,
            )
        } else {
            self.doc_cursor_from_local(paragraph_index, local_cursor)
        };
        self.maybe_extend(selection, target, extend, None)
    }

    fn move_word(
        &self,
        selection: &DocumentSelection,
        forward: bool,
        extend: bool,
    ) -> DocumentSelection {
        let (paragraph_index, local_cursor) = self.local_cursor_for(selection.focus());
        let layout = &self.layouts[paragraph_index];
        let next_local = if forward {
            local_cursor.next_visual_word(&layout.result, &layout.interaction)
        } else {
            local_cursor.previous_visual_word(&layout.result, &layout.interaction)
        };
        let target = if next_local.offset() != local_cursor.offset()
            || next_local.affinity() != local_cursor.affinity()
        {
            self.doc_cursor_from_local(paragraph_index, next_local)
        } else if forward {
            if paragraph_index + 1 < self.layouts.len() {
                self.doc_cursor_at(
                    self.offsets.start(paragraph_index + 1),
                    Affinity::Downstream,
                )
            } else {
                self.doc_cursor_from_local(paragraph_index, local_cursor)
            }
        } else if paragraph_index > 0 {
            self.doc_cursor_at(
                ScalarOffset::new(self.offsets.start(paragraph_index).value() - 1),
                Affinity::Upstream,
            )
        } else {
            self.doc_cursor_from_local(paragraph_index, local_cursor)
        };
        self.maybe_extend(selection, target, extend, None)
    }

    fn move_line(
        &self,
        selection: &DocumentSelection,
        delta: i32,
        extend: bool,
    ) -> DocumentSelection {
        let (paragraph_index, local_cursor) = self.local_cursor_for(selection.focus());
        let layout = &self.layouts[paragraph_index];
        let focus_rect = local_cursor.geometry(&layout.result, &layout.interaction, 0.0);
        let preferred_x = selection.h_pos().unwrap_or(focus_rect.left);
        let line_index = line_index_for_cursor(layout, local_cursor);
        let target = if delta < 0 {
            if let Some(index) = line_index
                && index > 0
            {
                self.cursor_on_line_at_x(paragraph_index, index - 1, preferred_x)
            } else if paragraph_index > 0 {
                let target_layout = &self.layouts[paragraph_index - 1];
                let last_index = target_layout.result.lines.len().saturating_sub(1);
                self.cursor_on_line_at_x(paragraph_index - 1, last_index, preferred_x)
            } else {
                self.doc_cursor_at(ScalarOffset::ZERO, Affinity::Downstream)
            }
        } else {
            let line_count = layout.result.lines.len();
            if let Some(index) = line_index {
                if index + 1 < line_count {
                    self.cursor_on_line_at_x(paragraph_index, index + 1, preferred_x)
                } else if paragraph_index + 1 < self.layouts.len() {
                    self.cursor_on_line_at_x(paragraph_index + 1, 0, preferred_x)
                } else {
                    self.doc_cursor_at(self.offsets.total(), Affinity::Upstream)
                }
            } else if paragraph_index + 1 < self.layouts.len() {
                self.cursor_on_line_at_x(paragraph_index + 1, 0, preferred_x)
            } else {
                self.doc_cursor_at(self.offsets.total(), Affinity::Upstream)
            }
        };
        self.maybe_extend(selection, target, extend, Some(preferred_x))
    }

    fn move_line_edge(
        &self,
        selection: &DocumentSelection,
        edge: LineEdge,
        extend: bool,
    ) -> DocumentSelection {
        let (paragraph_index, local_cursor) = self.local_cursor_for(selection.focus());
        let layout = &self.layouts[paragraph_index];
        let local = match edge {
            LineEdge::Start => local_cursor.line_start(&layout.result, &layout.interaction),
            LineEdge::End => local_cursor.line_end(&layout.result, &layout.interaction),
            LineEdge::HardStart => {
                local_cursor.hard_line_start(&layout.result, &layout.interaction)
            }
            LineEdge::HardEnd => local_cursor.hard_line_end(&layout.result, &layout.interaction),
        };
        let target = self.doc_cursor_from_local(paragraph_index, local);
        self.maybe_extend(selection, target, extend, None)
    }

    fn cursor_on_line_at_x(
        &self,
        paragraph_index: usize,
        line_index: usize,
        x: f32,
    ) -> DocumentCursor {
        let layout = &self.layouts[paragraph_index];
        let y = if let Some(line) = layout.result.lines.get(line_index) {
            (line.top + line.bottom) * 0.5
        } else if let Some(empty) = empty_line_box(&layout.result) {
            (empty.top + empty.bottom) * 0.5
        } else {
            layout.height * 0.5
        };
        let local = Cursor::from_point(&layout.result, &layout.interaction, x, y);
        self.doc_cursor_from_local(paragraph_index, local)
    }

    fn paragraph_at_point(&self, x: f32, y: f32) -> (usize, f32, f32) {
        let y = y.max(0.0);
        for (index, layout) in self.layouts.iter().enumerate() {
            let top = layout.y_offset;
            let bottom = top + layout.height;
            if y >= top && y < bottom {
                return (index, x, (y - top).max(0.0));
            }
        }
        if let Some(first) = self.layouts.first()
            && y <= first.y_offset
        {
            return (0, x, 0.0);
        }
        let last = self.layouts.len().saturating_sub(1);
        let local_y = self.layouts.get(last).map_or(0.0, |layout| layout.height);
        (last, x, local_y)
    }

    fn cursor_at_point(&self, x: f32, y: f32) -> DocumentCursor {
        let (paragraph_index, local_x, local_y) = self.paragraph_at_point(x, y);
        let layout = &self.layouts[paragraph_index];
        let local = Cursor::from_point(&layout.result, &layout.interaction, local_x, local_y);
        self.doc_cursor_from_local(paragraph_index, local)
    }

    fn document_selection_from_local(
        &self,
        paragraph_index: usize,
        selection: Selection,
    ) -> DocumentSelection {
        let anchor = self.doc_cursor_from_local(paragraph_index, selection.anchor());
        let focus = self.doc_cursor_from_local(paragraph_index, selection.focus());
        let granularity = selection.granularity();
        let base =
            (granularity != DocumentSelectionGranularity::Cluster).then_some([anchor, focus]);
        DocumentSelection::with_granularity_base(anchor, focus, granularity, base, None)
    }

    fn word_selection_at_point(&self, x: f32, y: f32) -> DocumentSelection {
        let (paragraph_index, local_x, local_y) = self.paragraph_at_point(x, y);
        let layout = &self.layouts[paragraph_index];
        let selection =
            Selection::word_from_point(&layout.result, &layout.interaction, local_x, local_y);
        self.document_selection_from_local(paragraph_index, selection)
    }

    fn line_selection_at_point(&self, x: f32, y: f32, hard: bool) -> DocumentSelection {
        let (paragraph_index, local_x, local_y) = self.paragraph_at_point(x, y);
        let layout = &self.layouts[paragraph_index];
        let selection = if hard {
            Selection::hard_line_from_point(&layout.result, &layout.interaction, local_x, local_y)
        } else {
            Selection::line_from_point(&layout.result, &layout.interaction, local_x, local_y)
        };
        self.document_selection_from_local(paragraph_index, selection)
    }

    fn extend_selection_to_point_in(
        &self,
        selection: &DocumentSelection,
        x: f32,
        y: f32,
    ) -> DocumentSelection {
        match selection.granularity() {
            DocumentSelectionGranularity::Cluster => {
                let target = self.cursor_at_point(x, y);
                DocumentSelection::new(selection.anchor(), target)
            }
            granularity => {
                let (paragraph_index, local_x, local_y) = self.paragraph_at_point(x, y);
                let layout = &self.layouts[paragraph_index];
                let target = if granularity == DocumentSelectionGranularity::Word {
                    Selection::word_from_point(
                        &layout.result,
                        &layout.interaction,
                        local_x,
                        local_y,
                    )
                } else {
                    Selection::line_from_point(
                        &layout.result,
                        &layout.interaction,
                        local_x,
                        local_y,
                    )
                };
                let target_start = self.doc_cursor_from_local(paragraph_index, target.anchor());
                let target_end = self.doc_cursor_from_local(paragraph_index, target.focus());
                let base = selection
                    .base_range()
                    .unwrap_or([selection.anchor(), selection.focus()]);
                let [anchor, focus] =
                    extend_document_selection_range(base, [target_start, target_end]);
                DocumentSelection::with_granularity_base(
                    anchor,
                    focus,
                    granularity,
                    Some(base),
                    None,
                )
            }
        }
    }

    fn shift_click_in(&self, selection: &DocumentSelection, x: f32, y: f32) -> DocumentSelection {
        let target = self.cursor_at_point(x, y);
        if let Some(base) = selection.base_range() {
            let anchor = if target.offset() < base[0].offset() {
                base[1]
            } else {
                base[0]
            };
            DocumentSelection::with_granularity_base(
                anchor,
                target,
                selection.granularity(),
                Some(base),
                None,
            )
        } else {
            DocumentSelection::new(selection.anchor(), target)
        }
    }

    fn select_document_range(&self, range: TextRange) -> DocumentSelection {
        let total = self.offsets.total();
        let start = range.start().min(total);
        let end = range.end().min(total).max(start);
        let start_cursor = self.doc_cursor_at(start, Affinity::Downstream);
        let end_cursor = self.doc_cursor_at(end, Affinity::Upstream);
        if start_cursor.offset() == end_cursor.offset() {
            DocumentSelection::new(start_cursor, start_cursor)
        } else if start_cursor.offset() < end_cursor.offset() {
            DocumentSelection::new(start_cursor, end_cursor)
        } else {
            DocumentSelection::new(end_cursor, start_cursor)
        }
    }

    fn cursor_geometry(&self, cursor: DocumentCursor, width: f32) -> Rect {
        let normalized = self.normalize_document_cursor(cursor);
        let (paragraph_index, local) = self.offsets.locate(normalized.offset());
        let Some(layout) = self.layouts.get(paragraph_index) else {
            return zero_rect();
        };
        let local_cursor = Cursor::from_offset(
            &layout.result,
            &layout.interaction,
            local,
            normalized.affinity(),
        );
        let rect = local_cursor.geometry(&layout.result, &layout.interaction, width);
        shift_vertical(rect, layout.y_offset)
    }

    fn selection_geometry_range(&self, range: TextRange) -> Vec<Rect> {
        let total = self.offsets.total();
        let start = range.start().min(total).value();
        let end = range.end().min(total).max(ScalarOffset::new(start)).value();
        if start >= end {
            return Vec::new();
        }
        let mut rects = Vec::new();
        for paragraph_index in 0..self.layouts.len() {
            let paragraph_start = self.offsets.start(paragraph_index).value();
            let paragraph_len = self.offsets.length(paragraph_index).value();
            let paragraph_end = paragraph_start + paragraph_len;
            let local_start = start.max(paragraph_start) - paragraph_start;
            let local_end = end.min(paragraph_end) - paragraph_start;
            if local_start < local_end {
                let layout = &self.layouts[paragraph_index];
                let boxes = layout.interaction.selection_boxes(
                    &layout.result,
                    TextRange::new(ScalarOffset::new(local_start), ScalarOffset::new(local_end)),
                );
                for rect in boxes {
                    push_merged_rect(&mut rects, shift_vertical(rect, layout.y_offset));
                }
            }
            if paragraph_index + 1 < self.layouts.len()
                && start <= paragraph_end
                && end > paragraph_end
            {
                let rect = self.break_placeholder_rect(paragraph_index);
                push_merged_rect(&mut rects, rect);
            }
        }
        rects
    }

    fn break_placeholder_rect(&self, paragraph_index: usize) -> Rect {
        let layout = &self.layouts[paragraph_index];
        let width = break_width_for_layout(layout);
        if let Some(last_line) = layout.result.lines.last() {
            let left = last_line.indent + last_line.visual_width + last_line.hyphen_advance;
            Rect {
                left,
                top: last_line.top + layout.y_offset,
                right: left + width,
                bottom: last_line.bottom + layout.y_offset,
            }
        } else if let Some(empty) = empty_line_box(&layout.result) {
            let left = empty.indent;
            Rect {
                left,
                top: empty.top + layout.y_offset,
                right: left + width,
                bottom: empty.bottom + layout.y_offset,
            }
        } else {
            Rect {
                left: 0.0,
                top: layout.y_offset,
                right: width,
                bottom: layout.y_offset + layout.height,
            }
        }
    }

    fn ime_cursor_area(&self, selection: &DocumentSelection) -> Rect {
        let focus_rect = self.cursor_geometry(selection.focus(), 0.0);
        let area = if let Some(compose) = self
            .compose
            .as_ref()
            .map(|compose| compose.compose_range)
            .filter(|range| !range.is_empty())
        {
            self.selection_geometry_range(compose)
                .into_iter()
                .reduce(union_rect)
                .unwrap_or(focus_rect)
        } else {
            let mut area = focus_rect;
            for rect in self.selection_geometry_range(selection.text_range()) {
                if rect.top == focus_rect.top {
                    area = union_rect(area, rect);
                }
            }
            area
        };
        let normalized = self.normalize_document_cursor(selection.focus());
        let (paragraph_index, local) = self.offsets.locate(normalized.offset());
        let font_size = self.layouts.get(paragraph_index).map_or(32.0, |layout| {
            let result = &layout.result;
            result
                .input
                .content
                .spans
                .iter()
                .rev()
                .find(|span| span.range.start() <= local && local < span.range.end())
                .map_or(result.input.text_style.font_size, |span| {
                    span.style.font_size
                })
        });
        let inflate = 3.0 * 0.6 * font_size;
        let left = (area.left - inflate).max(0.0);
        let right = match self.layout_style.box_width {
            Some(width) => (area.right + inflate).min(width as f32),
            None => area.right + inflate,
        };
        Rect {
            left,
            top: area.top,
            right,
            bottom: area.bottom,
        }
    }

    fn text_for_document_range(&self, range: TextRange) -> Text {
        let total = self.offsets.total();
        let start = range.start().min(total).value();
        let end = range.end().min(total).max(ScalarOffset::new(start)).value();
        let mut out = String::new();
        for paragraph_index in 0..self.layouts.len() {
            let paragraph_start = self.offsets.start(paragraph_index).value();
            let paragraph_end = paragraph_start + self.offsets.length(paragraph_index).value();
            let local_start = start.max(paragraph_start) - paragraph_start;
            let local_end = end.min(paragraph_end) - paragraph_start;
            if local_start < local_end {
                let copy = get_text_for_copy(
                    &self.layouts[paragraph_index].result,
                    TextRange::new(ScalarOffset::new(local_start), ScalarOffset::new(local_end)),
                );
                out.push_str(copy.as_str());
            }
            if paragraph_index + 1 < self.layouts.len()
                && start <= paragraph_end
                && end > paragraph_end
            {
                out.push('\n');
            }
        }
        Text::from(out)
    }

    fn raw_text_for_document_range(&self, range: TextRange) -> String {
        let total = self.offsets.total();
        let start = range.start().min(total).value();
        let end = range.end().min(total).max(ScalarOffset::new(start)).value();
        let mut out = String::new();
        for paragraph_index in 0..self.layouts.len() {
            let paragraph_start = self.offsets.start(paragraph_index).value();
            let paragraph_end = paragraph_start + self.offsets.length(paragraph_index).value();
            let local_start = start.max(paragraph_start) - paragraph_start;
            let local_end = end.min(paragraph_end) - paragraph_start;
            if local_start < local_end {
                let result = &self.layouts[paragraph_index].result;
                out.push_str(
                    result.input.content.text.slice_offsets(
                        ScalarOffset::new(local_start),
                        ScalarOffset::new(local_end),
                    ),
                );
            }
            if paragraph_index + 1 < self.layouts.len()
                && start <= paragraph_end
                && end > paragraph_end
            {
                out.push('\n');
            }
        }
        out
    }
}

/// 富文本编辑器刷新后的只读视图。
pub struct RichEditorLayout<'a> {
    editor: &'a RichTextEditor,
}

impl<'a> RichEditorLayout<'a> {
    fn active_layout(&self) -> Option<&'a ParagraphLayout> {
        self.editor.layouts.get(self.editor.active_paragraph)
    }

    pub fn result(&self) -> &'a LayoutResult {
        &self
            .active_layout()
            .expect("active paragraph layout")
            .result
    }

    pub fn interaction_index(&self) -> &'a LayoutInteractionIndex {
        &self
            .active_layout()
            .expect("active paragraph layout")
            .interaction
    }

    pub fn paragraph_count(&self) -> usize {
        self.editor.layouts.len()
    }

    pub fn paragraph_result(&self, paragraph_index: usize) -> Option<&'a LayoutResult> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| &layout.result)
    }

    pub fn paragraph_interaction_index(
        &self,
        paragraph_index: usize,
    ) -> Option<&'a LayoutInteractionIndex> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| &layout.interaction)
    }

    pub fn paragraph_height(&self) -> f32 {
        self.active_layout().map_or(0.0, |layout| layout.height)
    }

    pub fn paragraph_width(&self) -> f32 {
        self.active_layout().map_or(0.0, |layout| layout.width)
    }

    pub fn paragraph_height_at(&self, paragraph_index: usize) -> Option<f32> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| layout.height)
    }

    pub fn paragraph_width_at(&self, paragraph_index: usize) -> Option<f32> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| layout.width)
    }

    pub fn paragraph_y_offset(&self, paragraph_index: usize) -> Option<f32> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| layout.y_offset)
    }

    pub fn paragraph_row_offset(&self, paragraph_index: usize) -> Option<u32> {
        self.editor
            .layouts
            .get(paragraph_index)
            .map(|layout| layout.row_offset)
    }

    pub fn selection_geometry(&self) -> Vec<Rect> {
        self.editor
            .selection_geometry_range(self.editor.selection.text_range())
    }

    pub fn selection_geometry_with(&self, mut f: impl FnMut(Rect)) {
        for rect in self.selection_geometry() {
            f(rect);
        }
    }

    pub fn cursor_geometry(&self, width: f32) -> Option<Rect> {
        self.editor.show_cursor.then(|| {
            self.editor
                .cursor_geometry(self.editor.selection.focus(), width)
        })
    }

    pub fn ime_cursor_area(&self) -> Rect {
        self.editor.ime_cursor_area(&self.editor.selection)
    }

    pub fn text_for_copy(&self, range: TextRange) -> Text {
        self.editor.text_for_document_range(range)
    }

    pub fn selected_text_for_copy(&self) -> Option<Text> {
        if self.editor.is_composing() || self.editor.selection.is_collapsed() {
            return None;
        }
        Some(self.text_for_copy(self.editor.selection.text_range()))
    }

    pub fn text(&self) -> &'a str {
        self.editor.paragraph().text.as_str()
    }

    pub fn selected_text(&self) -> Option<String> {
        if self.editor.is_composing() || self.editor.selection.is_collapsed() {
            return None;
        }
        Some(
            self.editor
                .raw_text_for_document_range(self.editor.selection.text_range()),
        )
    }

    pub fn compose_range(&self) -> Option<TextRange> {
        self.editor.compose_range()
    }

    /// 从缓存的段落布局生成文档级绘制输出。
    ///
    /// `box_height` 仅用于可见行裁剪；只有调用本方法才会访问图集与 SDF 顶点。
    pub fn render(&self, huozi: &mut Huozi, color_space: ColorSpace) -> RichTextLayoutOutput {
        let box_height = self.editor.layout_style.box_height;
        let mut glyphs = Vec::new();
        let mut glyph_segments = Vec::new();
        let mut interactions = Vec::new();
        let mut width = 0.0_f32;
        let mut y = 0.0_f32;
        let mut rows = 0_u32;
        for layout in &self.editor.layouts {
            let remaining = match box_height {
                Some(height) => {
                    let remaining = height as f32 - y;
                    if remaining > 0.0 {
                        Some(remaining)
                    } else {
                        None
                    }
                }
                None => Some(f32::INFINITY),
            };
            if layout.result.input.content.text.is_empty() {
                let Some(remaining) = remaining else {
                    continue;
                };
                if layout.height > remaining {
                    continue;
                }
                y += layout.height;
                rows += 1;
                continue;
            }
            let Some(remaining) = remaining else {
                break;
            };
            let output = HuoziTiqianOutputAdapter::adapt(
                huozi,
                &layout.result,
                None,
                &[],
                &color_space,
                rows,
                y,
                remaining,
            );
            if output.visual_lines == 0 {
                continue;
            }
            width = width.max(output.width);
            y += output.height;
            rows += output.visual_lines;
            glyphs.extend(output.glyphs);
            glyph_segments.extend(output.glyph_segments);
            interactions.extend(output.interactions);
        }
        build_layout_output(
            glyphs,
            &glyph_segments,
            interactions,
            false,
            Vec::new(),
            width,
            y,
        )
    }
}

enum LineEdge {
    Start,
    End,
    HardStart,
    HardEnd,
}

struct ReplaceOutcome {
    inserted: TextRange,
    first_paragraph: usize,
    removed_paragraphs: usize,
}

fn replace_document_range_in(
    paragraphs: &mut Vec<RichParagraph>,
    offsets: &mut DocumentOffsets,
    range: TextRange,
    replacement: &str,
) -> ReplaceOutcome {
    let total = offsets.total();
    let start = range.start().min(total);
    let end = range.end().min(total);
    let (start_v, end_v) = if start.value() <= end.value() {
        (start.value(), end.value())
    } else {
        (end.value(), start.value())
    };
    let (first_paragraph, local_start) = offsets.locate(ScalarOffset::new(start_v));
    let (last_paragraph, local_end) = offsets.locate(ScalarOffset::new(end_v));
    if first_paragraph == last_paragraph {
        let inserted = paragraphs[first_paragraph]
            .replace_range(TextRange::new(local_start, local_end), replacement);
        let new_length = paragraphs[first_paragraph].scalar_len();
        offsets.update_length(first_paragraph, new_length);
        let doc_start = offsets.to_document(first_paragraph, inserted.start());
        return ReplaceOutcome {
            inserted: TextRange::new(
                doc_start,
                ScalarOffset::new(doc_start.value() + inserted.length()),
            ),
            first_paragraph,
            removed_paragraphs: 0,
        };
    }
    let first_len = paragraphs[first_paragraph].scalar_len();
    let inserted_local = paragraphs[first_paragraph]
        .replace_range(TextRange::new(local_start, first_len), replacement);
    let suffix = paragraphs[last_paragraph].split_at(local_end);
    paragraphs[first_paragraph].append(suffix);
    let removed_paragraphs = last_paragraph - first_paragraph;
    paragraphs.drain(first_paragraph + 1..last_paragraph + 1);
    offsets.remove_paragraphs(first_paragraph + 1, removed_paragraphs);
    let new_first_length = paragraphs[first_paragraph].scalar_len();
    offsets.update_length(first_paragraph, new_first_length);
    let doc_start = offsets.to_document(first_paragraph, inserted_local.start());
    ReplaceOutcome {
        inserted: TextRange::new(
            doc_start,
            ScalarOffset::new(doc_start.value() + inserted_local.length()),
        ),
        first_paragraph,
        removed_paragraphs,
    }
}

fn extend_document_selection_range(
    base: [DocumentCursor; 2],
    target: [DocumentCursor; 2],
) -> [DocumentCursor; 2] {
    let extending_to_the_right = target[0].offset() >= base[0].offset();
    let cursors = [target[0], target[1], base[0], base[1]];
    let mut min = cursors[0];
    let mut max = cursors[0];
    for cursor in cursors {
        if cursor.offset() < min.offset() {
            min = cursor;
        }
        if cursor.offset() > max.offset() {
            max = cursor;
        }
    }
    if extending_to_the_right {
        [min, max]
    } else {
        [max, min]
    }
}

fn line_index_for_cursor(layout: &ParagraphLayout, cursor: Cursor) -> Option<usize> {
    if layout.result.lines.is_empty() {
        return None;
    }
    let rect = cursor.geometry(&layout.result, &layout.interaction, 0.0);
    layout.result.lines.iter().position(|line| {
        (line.top - rect.top).abs() < 0.01 && (line.bottom - rect.bottom).abs() < 0.01
    })
}

fn placeholder_layout(
    paragraph: &RichParagraph,
    layout_style: &LayoutStyle,
    initial_text_style: &TextStyle,
) -> ParagraphLayout {
    let max_width = layout_style
        .box_width
        .map_or(f32::INFINITY, |width| width as f32);
    let input = LayoutInput::builder(
        TiqianTextContent::new(Text::new()),
        LayoutConstraints::with_defaults(max_width),
    )
    .text_style(tiqian_text_style(initial_text_style))
    .paragraph_style(paragraph_style(
        layout_style,
        initial_text_style,
        &paragraph.paragraph_style,
    ))
    .build();
    let result = LayoutResult::new(
        input,
        Size {
            width: 0.0,
            height: 0.0,
        },
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    ParagraphLayout::new(result, true)
}

fn add_compose_underline(input: &mut LayoutInput, range: TextRange) {
    if range.is_empty() {
        return;
    }
    input.content.source_boundaries.insert(range.start());
    input.content.source_boundaries.insert(range.end());
    let span = RichTextSpan {
        range,
        layers: vec![RichTextLayer {
            kind: RichTextLayerKind::Underline {
                line: RichTextLinePaint::default(),
            },
            paints: vec![RichTextPaint::default()],
            id: None,
        }],
        semantics: Vec::new(),
    };
    let index = input
        .rich_text
        .partition_point(|existing| existing.range.start() <= range.start());
    input.rich_text.insert(index, span);
}

fn break_width_for_layout(layout: &ParagraphLayout) -> f32 {
    let result = &layout.result;
    let end_offset = result.input.content.text.scalar_len();
    let font_size = result
        .input
        .content
        .spans
        .iter()
        .rev()
        .find(|span| span.range.start() <= end_offset)
        .map_or(result.input.text_style.font_size, |span| {
            span.style.font_size
        });
    let face_height = result
        .layout
        .font_metrics
        .iter()
        .find(|metric| metric.metric_box == MetricBox::IdeographicEmBox)
        .map(|metric| metric.ascent + metric.descent)
        .or_else(|| {
            result
                .layout
                .font_metrics
                .last()
                .map(|metric| metric.ascent + metric.descent)
        })
        .unwrap_or(font_size * (0.88 + 0.12));
    face_height * 0.25
}

fn preedit_scalar_at_byte(text: &str, byte_index: usize) -> ScalarOffset {
    let mut scalar = 0;
    for (index, _) in text.char_indices() {
        if index >= byte_index {
            break;
        }
        scalar += 1;
    }
    ScalarOffset::new(scalar)
}

fn ends_with_line_break(text: &str) -> bool {
    text.chars().next_back().is_some_and(|character| {
        matches!(
            character,
            '\n' | '\r' | '\u{000B}' | '\u{000C}' | '\u{0085}' | '\u{2028}' | '\u{2029}'
        )
    })
}

fn shift_vertical(rect: Rect, y: f32) -> Rect {
    Rect {
        left: rect.left,
        top: rect.top + y,
        right: rect.right,
        bottom: rect.bottom + y,
    }
}

fn zero_rect() -> Rect {
    Rect {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    }
}

fn push_merged_rect(rects: &mut Vec<Rect>, rect: Rect) {
    if let Some(last) = rects.last_mut()
        && (last.top - rect.top).abs() < 0.01
        && (last.bottom - rect.bottom).abs() < 0.01
        && rect.left <= last.right + 0.01
        && rect.right >= last.left - 0.01
    {
        last.left = last.left.min(rect.left);
        last.right = last.right.max(rect.right);
        return;
    }
    rects.push(rect);
}

fn union_rect(left: Rect, right: Rect) -> Rect {
    Rect {
        left: left.left.min(right.left),
        top: left.top.min(right.top),
        right: left.right.max(right.right),
        bottom: left.bottom.max(right.bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FontSource;
    use crate::parser::Segment;
    use tiqian::core::geometry::text_range;

    const TEST_FONT: &[u8] = include_bytes!("../../resources/fonts/SourceHanSansSC-VF.otf");

    #[test]
    fn editing_active_paragraph_only_relayouts_dirty_paragraph() {
        let mut huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
        let parsed = huozi
            .parse_text(
                &vec![Segment::dummy("第一段[br /]第二段")],
                &TextStyle::default(),
                None,
            )
            .unwrap();
        let document = RichDocument::from_parsed_text(&parsed, &TextStyle::default());
        let mut editor = RichTextEditor::from_document(document);
        editor.refresh_layout(&mut huozi);
        assert_eq!(1, editor.layouts[0].revision);
        assert_eq!(1, editor.layouts[1].revision);

        editor.insert_or_replace_selection(&mut huozi, "新");
        assert_eq!("新第一段", editor.document().paragraphs[0].text);
        assert_eq!(2, editor.layouts[0].revision);
        assert_eq!(1, editor.layouts[1].revision);

        editor.set_layout_style(LayoutStyle {
            box_width: Some(120.0),
            ..LayoutStyle::default()
        });
        editor.refresh_layout(&mut huozi);
        assert_eq!(3, editor.layouts[0].revision);
        assert_eq!(2, editor.layouts[1].revision);
    }

    #[test]
    fn style_command_only_relayouts_target_paragraph() {
        let mut huozi = Huozi::new(vec![FontSource::new(TEST_FONT.to_vec())]).unwrap();
        let parsed = huozi
            .parse_text(
                &vec![Segment::dummy("第一段[br /]第二段[br /]第三段")],
                &TextStyle::default(),
                None,
            )
            .unwrap();
        let document = RichDocument::from_parsed_text(&parsed, &TextStyle::default());
        let mut editor = RichTextEditor::from_document(document);
        editor.refresh_layout(&mut huozi);
        assert_eq!(1, editor.layouts[0].revision);
        assert_eq!(1, editor.layouts[1].revision);
        assert_eq!(1, editor.layouts[2].revision);

        editor.select_range(&mut huozi, text_range(4, 7));
        assert!(editor.update_text_style(&mut huozi, |style| style.font_size = 48.0));
        assert_eq!(1, editor.layouts[0].revision);
        assert_eq!(2, editor.layouts[1].revision);
        assert_eq!(1, editor.layouts[2].revision);
    }
}

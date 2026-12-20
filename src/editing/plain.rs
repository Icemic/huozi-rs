use tiqian::core::geometry::{Rect, ScalarOffset, TextRange};
use tiqian::core::layout_interaction_index::LayoutInteractionIndex;
use tiqian::core::layout_model::LayoutResult;
use tiqian::core::text::Text;
use tiqian::core::text_model::RichTextPaint;
use tiqian::editing::{
    Generation, PlainEditor as TiqianPlainEditor, Selection, SplitText,
};

use crate::Huozi;
use crate::layout::tiqian_input::{paragraph_style, tiqian_paints, tiqian_text_style};
use crate::layout::tiqian_output::{HuoziTiqianOutputAdapter, build_layout_output};
use crate::layout::{ColorSpace, LayoutStyle, RichTextLayoutOutput};
use crate::parser::{ParagraphStyleOverride, TextStyle};

/// 基于 tiqian `PlainEditor` 的纯文本编辑器。
///
/// 编辑器只保存文本、样式与选区状态，不拥有 `Huozi`；需要布局或几何的交互方法接收
/// `&mut Huozi` 并按需刷新布局。
pub struct PlainEditor {
    inner: TiqianPlainEditor,
    text_style: TextStyle,
    layout_style: LayoutStyle,
    /// 与 `text_style` 对应的正文绘制参数，供输出适配器在没有富文本 paint 层时使用。
    paints: Vec<RichTextPaint>,
}

impl PlainEditor {
    pub fn new(text_style: TextStyle) -> Self {
        let inner_style = tiqian_text_style(&text_style);
        let paints = tiqian_paints(&text_style);
        let layout_style = LayoutStyle::default();
        let mut editor = Self {
            inner: TiqianPlainEditor::new(inner_style),
            text_style,
            layout_style,
            paints,
        };
        editor.sync_layout_style();
        editor
    }

    fn tiqian_paragraph_style(&self) -> tiqian::core::text_model::ParagraphStyle {
        paragraph_style(
            &self.layout_style,
            &self.text_style,
            &ParagraphStyleOverride::default(),
        )
    }

    fn current_width(&self) -> Option<f32> {
        self.layout_style.box_width.map(|width| width as f32)
    }

    fn sync_layout_style(&mut self) {
        let paragraph_style = self.tiqian_paragraph_style();
        self.inner.set_paragraph_style(paragraph_style);
        let width = self.current_width();
        self.inner.set_width(width);
    }

    pub fn generation(&self) -> Generation {
        self.inner.generation()
    }

    pub fn text_style(&self) -> &TextStyle {
        &self.text_style
    }

    pub fn layout_style(&self) -> &LayoutStyle {
        &self.layout_style
    }

    pub fn width(&self) -> Option<f32> {
        self.current_width()
    }

    pub fn set_text_style(&mut self, style: TextStyle) {
        self.paints = tiqian_paints(&style);
        self.text_style = style;
        self.inner.set_text_style(tiqian_text_style(&self.text_style));
        let paragraph_style = self.tiqian_paragraph_style();
        self.inner.set_paragraph_style(paragraph_style);
    }

    pub fn set_layout_style(&mut self, style: LayoutStyle) {
        self.layout_style = style;
        self.sync_layout_style();
    }

    pub fn set_width(&mut self, width: Option<f32>) {
        self.layout_style.box_width = width.map(f64::from);
        self.sync_layout_style();
    }

    pub fn raw_text(&self) -> &str {
        self.inner.raw_text()
    }

    pub fn text(&self) -> SplitText<'_> {
        self.inner.text()
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.inner.selected_text()
    }

    pub fn raw_selection(&self) -> &Selection {
        self.inner.raw_selection()
    }

    pub fn raw_compose(&self) -> Option<TextRange> {
        self.inner.raw_compose()
    }

    pub fn compose_range(&self) -> Option<TextRange> {
        self.inner.compose_range()
    }

    pub fn is_composing(&self) -> bool {
        self.inner.is_composing()
    }

    pub fn set_text(&mut self, text: &str) {
        self.inner.set_text(text);
    }

    pub fn insert_or_replace_selection(&mut self, text: &str) {
        self.inner.insert_or_replace_selection(text);
    }

    pub fn delete_selection(&mut self) {
        self.inner.delete_selection();
    }

    pub fn delete(&mut self) {
        self.inner.delete();
    }

    pub fn backdelete(&mut self) {
        self.inner.backdelete();
    }

    pub fn delete_word(&mut self) {
        self.inner.delete_word();
    }

    pub fn backdelete_word(&mut self) {
        self.inner.backdelete_word();
    }

    pub fn set_compose(&mut self, text: &str, cursor: Option<(usize, usize)>) {
        self.inner.set_compose(text, cursor);
    }

    pub fn clear_compose(&mut self) {
        self.inner.clear_compose();
    }

    pub fn finish_compose(&mut self) {
        self.inner.finish_compose();
    }

    pub fn collapse_selection(&mut self) {
        self.inner.collapse_selection();
    }

    pub fn refresh_layout(&mut self, huozi: &mut Huozi) {
        self.inner
            .refresh_layout(huozi.layout_engine_mut());
    }

    /// 按需刷新布局并返回只读编辑视图。
    pub fn layout<'a>(&'a mut self, huozi: &mut Huozi) -> EditorLayout<'a> {
        let Self {
            inner,
            paints,
            layout_style,
            ..
        } = self;
        let remaining_height = layout_style
            .box_height
            .map_or(f32::INFINITY, |height| height as f32);
        let inner = inner.layout(huozi.layout_engine_mut());
        EditorLayout {
            inner,
            paints,
            remaining_height,
        }
    }

    pub fn move_to_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .move_to_point(huozi.layout_engine_mut(), x, y);
    }

    pub fn move_to_offset(&mut self, huozi: &mut Huozi, offset: ScalarOffset) {
        self.inner
            .move_to_offset(huozi.layout_engine_mut(), offset);
    }

    pub fn move_left(&mut self, huozi: &mut Huozi) {
        self.inner.move_left(huozi.layout_engine_mut());
    }

    pub fn move_right(&mut self, huozi: &mut Huozi) {
        self.inner.move_right(huozi.layout_engine_mut());
    }

    pub fn move_word_left(&mut self, huozi: &mut Huozi) {
        self.inner.move_word_left(huozi.layout_engine_mut());
    }

    pub fn move_word_right(&mut self, huozi: &mut Huozi) {
        self.inner.move_word_right(huozi.layout_engine_mut());
    }

    pub fn move_up(&mut self, huozi: &mut Huozi) {
        self.inner.move_up(huozi.layout_engine_mut());
    }

    pub fn move_down(&mut self, huozi: &mut Huozi) {
        self.inner.move_down(huozi.layout_engine_mut());
    }

    pub fn move_to_line_start(&mut self, huozi: &mut Huozi) {
        self.inner.move_to_line_start(huozi.layout_engine_mut());
    }

    pub fn move_to_line_end(&mut self, huozi: &mut Huozi) {
        self.inner.move_to_line_end(huozi.layout_engine_mut());
    }

    pub fn move_to_hard_line_start(&mut self, huozi: &mut Huozi) {
        self.inner
            .move_to_hard_line_start(huozi.layout_engine_mut());
    }

    pub fn move_to_hard_line_end(&mut self, huozi: &mut Huozi) {
        self.inner
            .move_to_hard_line_end(huozi.layout_engine_mut());
    }

    pub fn move_to_text_start(&mut self, huozi: &mut Huozi) {
        self.inner.move_to_text_start(huozi.layout_engine_mut());
    }

    pub fn move_to_text_end(&mut self, huozi: &mut Huozi) {
        self.inner.move_to_text_end(huozi.layout_engine_mut());
    }

    pub fn select_left(&mut self, huozi: &mut Huozi) {
        self.inner.select_left(huozi.layout_engine_mut());
    }

    pub fn select_right(&mut self, huozi: &mut Huozi) {
        self.inner.select_right(huozi.layout_engine_mut());
    }

    pub fn select_word_left(&mut self, huozi: &mut Huozi) {
        self.inner.select_word_left(huozi.layout_engine_mut());
    }

    pub fn select_word_right(&mut self, huozi: &mut Huozi) {
        self.inner.select_word_right(huozi.layout_engine_mut());
    }

    pub fn select_up(&mut self, huozi: &mut Huozi) {
        self.inner.select_up(huozi.layout_engine_mut());
    }

    pub fn select_down(&mut self, huozi: &mut Huozi) {
        self.inner.select_down(huozi.layout_engine_mut());
    }

    pub fn select_to_line_start(&mut self, huozi: &mut Huozi) {
        self.inner
            .select_to_line_start(huozi.layout_engine_mut());
    }

    pub fn select_to_line_end(&mut self, huozi: &mut Huozi) {
        self.inner.select_to_line_end(huozi.layout_engine_mut());
    }

    pub fn select_to_hard_line_start(&mut self, huozi: &mut Huozi) {
        self.inner
            .select_to_hard_line_start(huozi.layout_engine_mut());
    }

    pub fn select_to_hard_line_end(&mut self, huozi: &mut Huozi) {
        self.inner
            .select_to_hard_line_end(huozi.layout_engine_mut());
    }

    pub fn select_to_text_start(&mut self, huozi: &mut Huozi) {
        self.inner
            .select_to_text_start(huozi.layout_engine_mut());
    }

    pub fn select_to_text_end(&mut self, huozi: &mut Huozi) {
        self.inner.select_to_text_end(huozi.layout_engine_mut());
    }

    pub fn select_all(&mut self, huozi: &mut Huozi) {
        self.inner.select_all(huozi.layout_engine_mut());
    }

    pub fn select_range(&mut self, huozi: &mut Huozi, range: TextRange) {
        self.inner.select_range(huozi.layout_engine_mut(), range);
    }

    pub fn select_word_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .select_word_at_point(huozi.layout_engine_mut(), x, y);
    }

    pub fn select_line_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .select_line_at_point(huozi.layout_engine_mut(), x, y);
    }

    pub fn select_hard_line_at_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .select_hard_line_at_point(huozi.layout_engine_mut(), x, y);
    }

    pub fn extend_selection_to_point(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .extend_selection_to_point(huozi.layout_engine_mut(), x, y);
    }

    pub fn shift_click_extension(&mut self, huozi: &mut Huozi, x: f32, y: f32) {
        self.inner
            .shift_click_extension(huozi.layout_engine_mut(), x, y);
    }

    pub fn extend_selection_to_offset(&mut self, huozi: &mut Huozi, offset: ScalarOffset) {
        self.inner
            .extend_selection_to_offset(huozi.layout_engine_mut(), offset);
    }
}

/// 刷新后的纯文本只读编辑视图。
pub struct EditorLayout<'a> {
    inner: tiqian::editing::EditorLayout<'a>,
    paints: &'a [RichTextPaint],
    remaining_height: f32,
}

impl<'a> EditorLayout<'a> {
    pub fn result(&self) -> &'a LayoutResult {
        self.inner.result()
    }

    pub fn interaction_index(&self) -> &'a LayoutInteractionIndex {
        self.inner.interaction_index()
    }

    pub fn selection_geometry(&self) -> Vec<Rect> {
        self.inner.selection_geometry()
    }

    pub fn selection_geometry_with(&self, f: impl FnMut(Rect)) {
        self.inner.selection_geometry_with(f);
    }

    pub fn cursor_geometry(&self, width: f32) -> Option<Rect> {
        self.inner.cursor_geometry(width)
    }

    pub fn ime_cursor_area(&self) -> Rect {
        self.inner.ime_cursor_area()
    }

    pub fn text_for_copy(&self, range: TextRange) -> Text {
        self.inner.text_for_copy(range)
    }

    pub fn selected_text_for_copy(&self) -> Option<Text> {
        self.inner.selected_text_for_copy()
    }

    pub fn text(&self) -> SplitText<'_> {
        self.inner.text()
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.inner.selected_text()
    }

    /// 通过 huozi 输出适配器生成当前纯文本编辑视图的绘制输出。
    ///
    /// `box_height` 仅用于裁剪可见行，不改变内部布局结果。
    pub fn render(&self, huozi: &mut Huozi, color_space: ColorSpace) -> RichTextLayoutOutput {
        let output = HuoziTiqianOutputAdapter::adapt(
            huozi,
            self.inner.result(),
            None,
            self.paints,
            &color_space,
            0,
            0.0,
            self.remaining_height,
        );
        build_layout_output(
            output.glyphs,
            &output.glyph_segments,
            output.interactions,
            output.width,
            output.height,
        )
    }
}

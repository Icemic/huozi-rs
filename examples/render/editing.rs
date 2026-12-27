//! Demo 编辑模式、事件处理、几何覆盖层与 IME 接入。

use std::time::{Duration, Instant};

use csscolorparser::Color;
use egui::Color32;
use huozi::Huozi;
use huozi::editing::{Generation, PlainEditor, RichDocument, RichTextEditor};
use huozi::layout::{ColorSpace, LayoutStyle};
use huozi::parser::{FontSynthesis, InlineAttachment, Segment, TextStyle};
use tiqian::core::geometry::Rect as LayoutRect;
use winit::event::Ime;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use crate::State;

const CURSOR_WIDTH: f32 = 2.0;
const CLICK_INTERVAL: Duration = Duration::from_millis(400);
const CLICK_DISTANCE: f32 = 5.0;

const DEFAULT_PLAIN_TEXT: &str = "Tiqian PlainEditor 参考演示\n点击文本定位光标，拖动选择，双击选词，三击选行。\n支持方向键、Shift 选择、Ctrl+左右按词移动、Backspace/Delete、Enter 换行与 IME preedit。\n中文排版：提椠（tíqiàn）专注于中日韩文本。";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DemoMode {
    Rich,
    Plain,
}

/// 富文本工具栏弹层使用的输入状态。
#[derive(Clone, Debug)]
pub(crate) struct MarkupToolbarState {
    last_synced: Option<(Generation, u64)>,
    pub(crate) font_size: f64,
    pub(crate) font_weight: i32,
    pub(crate) font_family: String,
    pub(crate) locale: String,
    pub(crate) font_synthesis: FontSynthesis,
    pub(crate) baseline_shift: f32,
    pub(crate) inline_attachment: InlineAttachment,
    pub(crate) fill_color: Color,
    pub(crate) background_color: Color,
    pub(crate) stroke_color: Color,
    pub(crate) stroke_width: f32,
    pub(crate) shadow_color: Color,
    pub(crate) shadow_offset_x: f32,
    pub(crate) shadow_offset_y: f32,
    pub(crate) shadow_blur: f32,
    pub(crate) shadow_width: f32,
    pub(crate) link_target: String,
    pub(crate) link_id: String,
    pub(crate) ruby_text: String,
    pub(crate) ruby_font: String,
    pub(crate) ruby_locale: String,
    pub(crate) box_start: f32,
    pub(crate) box_end: f32,
    pub(crate) box_spacing_source: bool,
}

impl MarkupToolbarState {
    fn new(text_style: &TextStyle) -> Self {
        Self {
            last_synced: None,
            font_size: text_style.font_size,
            font_weight: 700,
            font_family: String::new(),
            locale: text_style.locale.clone(),
            font_synthesis: text_style.font_synthesis,
            baseline_shift: text_style.baseline_shift,
            inline_attachment: text_style.inline_attachment,
            fill_color: text_style.fill_color,
            background_color: Color::from_rgba8(255, 243, 191, 255),
            stroke_color: Color::from_rgba8(15, 23, 42, 255),
            stroke_width: 1.0,
            shadow_color: Color::from_rgba8(0, 0, 0, 128),
            shadow_offset_x: 1.5,
            shadow_offset_y: 1.5,
            shadow_blur: 2.0,
            shadow_width: 1.0,
            link_target: "https://example.com".to_string(),
            link_id: String::new(),
            ruby_text: "tí qiàn".to_string(),
            ruby_font: String::new(),
            ruby_locale: "zh-Hans".to_string(),
            box_start: 2.0,
            box_end: 2.0,
            box_spacing_source: false,
        }
    }

    /// 选区或文档变化时回填统一属性值。用户在弹层输入时保留尚未应用的值。
    pub(crate) fn sync(&mut self, editor: &RichTextEditor) {
        let key = (editor.generation(), editor.document_revision());
        if self.last_synced == Some(key) {
            return;
        }
        self.last_synced = Some(key);
        macro_rules! text_field {
            ($target:ident, $extract:expr) => {
                if let Some(value) = editor.text_style_value_state($extract).into_value() {
                    self.$target = value;
                }
            };
        }
        text_field!(font_size, |style| style.font_size);
        text_field!(font_weight, |style| style.font_weight);
        text_field!(font_family, |style| style.font_families.join(", "));
        text_field!(locale, |style| style.locale.clone());
        text_field!(font_synthesis, |style| style.font_synthesis);
        text_field!(baseline_shift, |style| style.baseline_shift);
        text_field!(inline_attachment, |style| style.inline_attachment);
        text_field!(fill_color, |style| style.fill_color);
        if let Some(Some(stroke)) = editor
            .text_style_value_state(|style| style.stroke.clone())
            .into_value()
        {
            self.stroke_color = stroke.stroke_color;
            self.stroke_width = stroke.stroke_width;
        }
        if let Some(Some(shadow)) = editor
            .text_style_value_state(|style| style.shadow.clone())
            .into_value()
        {
            self.shadow_color = shadow.shadow_color;
            self.shadow_offset_x = shadow.shadow_offset_x;
            self.shadow_offset_y = shadow.shadow_offset_y;
            self.shadow_blur = shadow.shadow_blur;
            self.shadow_width = shadow.shadow_width;
        }
        for key in [
            huozi::editing::ScopeKey::Background,
            huozi::editing::ScopeKey::Link,
            huozi::editing::ScopeKey::InlineBox,
            huozi::editing::ScopeKey::Ruby(huozi::parser::RubyKind::Pinyin),
            huozi::editing::ScopeKey::Ruby(huozi::parser::RubyKind::Bopomofo),
        ] {
            match editor.scope_value_state(key, Clone::clone).into_value() {
                Some(huozi::parser::InlineScopeKind::Background(style)) => {
                    self.background_color = style.fill_color
                }
                Some(huozi::parser::InlineScopeKind::Link { id, target }) => {
                    self.link_id = id.unwrap_or_default();
                    self.link_target = target;
                }
                Some(huozi::parser::InlineScopeKind::InlineBox(style)) => {
                    self.box_start = style.start;
                    self.box_end = style.end;
                    self.box_spacing_source =
                        style.spacing == huozi::parser::InlineBoxSpacing::Source;
                }
                Some(huozi::parser::InlineScopeKind::Ruby(style)) => {
                    self.ruby_text = style.text;
                    self.ruby_font = style.font_families.join(", ");
                    self.ruby_locale = style.locale.unwrap_or_default();
                }
                _ => {}
            }
        }
    }
}

pub(crate) struct EditorState {
    pub(crate) mode: DemoMode,
    pub(crate) rich_editor: Option<RichTextEditor>,
    plain_editor: Option<PlainEditor>,
    pub(crate) editing_focused: bool,
    pub(crate) pointer_down: bool,
    pub(crate) follow_cursor: bool,
    pub(crate) modifiers: ModifiersState,
    last_click: Option<(Instant, f32, f32)>,
    click_count: u32,
    last_text_config: TextStyle,
    last_layout_config: LayoutStyle,
    pub(crate) layout_dirty: bool,
    last_image_version: u64,
    pub(crate) ime_cursor_area: Option<LayoutRect>,
    pub(crate) raw_markup: String,
    pub(crate) raw_markup_changed: bool,
    pub(crate) raw_markup_focused: bool,
    last_synced_document_revision: u64,
    pub(crate) toolbar: MarkupToolbarState,
}

impl EditorState {
    pub(crate) fn new(layout_style: &LayoutStyle, text_style: &TextStyle) -> Self {
        Self {
            mode: DemoMode::Rich,
            rich_editor: None,
            plain_editor: None,
            editing_focused: false,
            pointer_down: false,
            follow_cursor: false,
            modifiers: ModifiersState::default(),
            last_click: None,
            click_count: 0,
            last_text_config: text_style.clone(),
            last_layout_config: layout_style.clone(),
            layout_dirty: true,
            last_image_version: 0,
            ime_cursor_area: None,
            raw_markup: crate::DEFAULT_TEXT.to_string(),
            raw_markup_changed: false,
            raw_markup_focused: false,
            last_synced_document_revision: 0,
            toolbar: MarkupToolbarState::new(text_style),
        }
    }

    pub(crate) fn toggle_mode(&mut self) {
        self.raw_markup_focused = false;
        self.pointer_down = false;
        self.last_click = None;
        self.mode = match self.mode {
            DemoMode::Rich => DemoMode::Plain,
            DemoMode::Plain => DemoMode::Rich,
        };
        self.layout_dirty = true;
        self.follow_cursor = true;
    }

    fn is_active_composing(&self) -> bool {
        match self.mode {
            DemoMode::Rich => self
                .rich_editor
                .as_ref()
                .is_some_and(RichTextEditor::is_composing),
            DemoMode::Plain => self
                .plain_editor
                .as_ref()
                .is_some_and(PlainEditor::is_composing),
        }
    }
}

fn parse_rich_document(huozi: &Huozi, markup: &str, text_style: &TextStyle) -> RichDocument {
    match huozi.parse_text(&vec![Segment::dummy(markup)], text_style, None) {
        Ok(parsed) => RichDocument::from_parsed_text(&parsed, text_style),
        Err(error) => {
            log::error!("parse rich markup failed: {error}");
            RichDocument::new(text_style.clone())
        }
    }
}

/// 在原始标记文本与富文本编辑器之间执行一次单向同步。
///
/// 原始文本修改时解析并替换预览文档，不写回源码；预览或工具栏修改时按规范标记写回，
/// 并记录编辑器文档代号，避免同一次修改在下一轮触发反向解析。
fn sync_rich_markup(
    raw_markup: &mut String,
    raw_markup_changed: &mut bool,
    editor: &mut RichTextEditor,
    huozi: &Huozi,
    text_style: &TextStyle,
    last_synced_revision: &mut u64,
) -> bool {
    if *raw_markup_changed {
        *raw_markup_changed = false;
        let document = parse_rich_document(huozi, raw_markup, text_style);
        editor.set_document(document);
        *last_synced_revision = editor.document_revision();
        return true;
    }
    let revision = editor.document_revision();
    if revision != *last_synced_revision {
        *raw_markup = editor.document().to_markup();
        *last_synced_revision = revision;
    }
    false
}

impl State {
    pub(crate) fn toggle_mode(&mut self) {
        if self.editor.is_active_composing() {
            self.handle_ime(Ime::Disabled);
        }
        self.editor.toggle_mode();
    }

    pub(super) fn ensure_huozi(&mut self) -> bool {
        if self.huozi.is_none() {
            let enabled_fonts = self
                .font_fallbacks
                .iter()
                .filter(|font| font.enabled)
                .collect::<Vec<_>>();
            if enabled_fonts.is_empty() {
                self.layout_output = None;
                self.vertex_buffer = None;
                self.index_buffer = None;
                self.num_indices = None;
                self.interactions.clear();
                self.editor.ime_cursor_area = None;
                return false;
            }

            log::info!(
                "load font fallbacks: {:?}",
                enabled_fonts
                    .iter()
                    .map(|font| &font.name)
                    .collect::<Vec<_>>()
            );
            let t = Instant::now();
            let font_sources = enabled_fonts
                .iter()
                .map(|font_fallback| {
                    let font = self
                        .font_files
                        .iter()
                        .find(|font| font.name == font_fallback.name)
                        .expect("font fallback sequence contains an unknown font file");
                    let source = huozi::FontSource::new(font.data.clone());
                    match font_fallback.kind {
                        Some(kind) => source.with_kind(kind),
                        None => source,
                    }
                })
                .collect();
            log::info!("font files loaded, {:?}", t.elapsed());
            let huozi = Huozi::new(font_sources).expect("Failed to initialize Huozi font manager");

            let old_rich_document = self
                .editor
                .rich_editor
                .as_ref()
                .map(|editor| editor.document().clone());
            let old_plain_text = self
                .editor
                .plain_editor
                .as_ref()
                .map(|editor| editor.raw_text().to_string());

            self.huozi = Some(huozi);
            self.editor.last_image_version = 0;
            if let Some(document) = old_rich_document {
                let mut editor = RichTextEditor::from_document(document);
                editor.set_layout_style(self.layout_config.clone());
                self.editor.last_synced_document_revision = editor.document_revision();
                self.editor.rich_editor = Some(editor);
            }
            if let Some(text) = old_plain_text {
                let mut editor = PlainEditor::new(self.text_config.clone());
                editor.set_layout_style(self.layout_config.clone());
                editor.set_text(&text);
                self.editor.plain_editor = Some(editor);
            }
            self.editor.layout_dirty = true;
        }
        true
    }

    fn build_rich_editor(&self, huozi: &Huozi) -> RichTextEditor {
        let document = parse_rich_document(huozi, &self.editor.raw_markup, &self.text_config);
        let mut editor = RichTextEditor::from_document(document);
        editor.set_layout_style(self.layout_config.clone());
        editor
    }

    /// 同步编辑器布局、渲染输出与覆盖层绘制。
    pub(crate) fn sync_editors_and_paint(&mut self, ctx: &egui::Context) {
        if !self.ensure_huozi() {
            return;
        }
        let Some(mut huozi) = self.huozi.take() else {
            return;
        };

        let text_config_changed = self.text_config != self.editor.last_text_config;
        let layout_config_changed = self.layout_config != self.editor.last_layout_config;

        if self.editor.rich_editor.is_none() {
            let editor = self.build_rich_editor(&huozi);
            self.editor.last_synced_document_revision = editor.document_revision();
            self.editor.rich_editor = Some(editor);
            self.editor.raw_markup_changed = false;
            self.editor.layout_dirty = true;
        }
        if self.editor.plain_editor.is_none() {
            let mut editor = PlainEditor::new(self.text_config.clone());
            editor.set_layout_style(self.layout_config.clone());
            editor.set_text(DEFAULT_PLAIN_TEXT);
            self.editor.plain_editor = Some(editor);
            self.editor.layout_dirty = true;
        }
        if text_config_changed {
            self.editor.last_text_config = self.text_config.clone();
            if let Some(plain) = self.editor.plain_editor.as_mut() {
                plain.set_text_style(self.text_config.clone());
            }
            // 按新基础样式重新解析当前源码，通过 set_document 保留选区。
            self.editor.raw_markup_changed = true;
        }
        if layout_config_changed {
            self.editor.last_layout_config = self.layout_config.clone();
            if let Some(rich) = self.editor.rich_editor.as_mut() {
                rich.set_layout_style(self.layout_config.clone());
            }
            if let Some(plain) = self.editor.plain_editor.as_mut() {
                plain.set_layout_style(self.layout_config.clone());
            }
            self.editor.layout_dirty = true;
        }

        {
            let EditorState {
                raw_markup,
                raw_markup_changed,
                rich_editor,
                last_synced_document_revision,
                layout_dirty,
                ..
            } = &mut self.editor;
            if let Some(rich) = rich_editor.as_mut() {
                let replaced = sync_rich_markup(
                    raw_markup,
                    raw_markup_changed,
                    rich,
                    &huozi,
                    &self.text_config,
                    last_synced_document_revision,
                );
                if replaced {
                    *layout_dirty = true;
                }
            }
        }

        let (new_output, overlay) = {
            let EditorState {
                mode,
                rich_editor,
                plain_editor,
                layout_dirty,
                ..
            } = &mut self.editor;
            let mut new_output = None;
            let mut overlay = None;
            match *mode {
                DemoMode::Rich => {
                    if let Some(editor) = rich_editor.as_mut() {
                        let view = editor.layout(&mut huozi);
                        if *layout_dirty {
                            new_output = Some(view.render(&mut huozi, ColorSpace::SRGB));
                            *layout_dirty = false;
                        }
                        overlay = Some((
                            view.selection_geometry(),
                            view.cursor_geometry(CURSOR_WIDTH),
                            view.ime_cursor_area(),
                        ));
                    }
                }
                DemoMode::Plain => {
                    if let Some(editor) = plain_editor.as_mut() {
                        let view = editor.layout(&mut huozi);
                        if *layout_dirty {
                            new_output = Some(view.render(&mut huozi, ColorSpace::SRGB));
                            *layout_dirty = false;
                        }
                        overlay = Some((
                            view.selection_geometry(),
                            view.cursor_geometry(CURSOR_WIDTH),
                            view.ime_cursor_area(),
                        ));
                    }
                }
            }
            (new_output, overlay)
        };

        let mut output_updated = false;
        if let Some(output) = new_output {
            let image_version = huozi.image_version();
            if image_version != self.editor.last_image_version {
                let atlas = huozi.texture_pixels();
                let width = atlas.width();
                let height = atlas.height();
                let pixels = atlas.pixels();
                let State { texture, queue, .. } = self;
                texture.write_pixels(queue, pixels, width, height);
                self.editor.last_image_version = image_version;
            }
            self.interactions = output.interactions.clone();
            self.layout_output = Some(output);
            output_updated = true;
        }

        let mut scroll_changed = false;
        let max_scroll = self.max_scroll();
        if self.scroll > max_scroll {
            self.scroll = max_scroll;
            scroll_changed = true;
        }
        if let Some((selection, cursor, ime)) = overlay.as_ref() {
            self.editor.ime_cursor_area = Some(*ime);
            if self.editor.editing_focused
                && self.editor.follow_cursor
                && let Some(cursor) = *cursor
            {
                let top = cursor.top - self.scroll;
                let bottom = cursor.bottom - self.scroll;
                let mut target = self.scroll;
                if top < 0.0 {
                    target += top;
                } else if bottom > self.viewport_height {
                    target += bottom - self.viewport_height;
                }
                target = target.clamp(0.0, max_scroll);
                if (target - self.scroll).abs() > 0.01 {
                    self.scroll = target;
                    scroll_changed = true;
                }
            }
            self.editor.follow_cursor = false;
            if output_updated {
                self.apply_layout_output();
            } else if scroll_changed {
                self.scroll_changed = true;
            }
            if self.editor.editing_focused {
                paint_overlay(ctx, selection, *cursor, self.scroll, self.viewport_height);
            }
        } else if output_updated {
            self.apply_layout_output();
        }

        self.huozi = Some(huozi);
    }

    pub(crate) fn handle_escape(&mut self) -> bool {
        if self.editor.raw_markup_focused {
            self.egui_context
                .memory_mut(|memory| memory.stop_text_input());
            self.editor.raw_markup_focused = false;
            return true;
        }
        if self
            .egui_context
            .memory(|memory| memory.focused().is_some())
        {
            self.egui_context
                .memory_mut(|memory| memory.stop_text_input());
            return true;
        }
        if self.editor.is_active_composing() {
            let State { huozi, editor, .. } = self;
            match editor.mode {
                DemoMode::Rich => {
                    if let (Some(huozi), Some(editor)) =
                        (huozi.as_mut(), editor.rich_editor.as_mut())
                    {
                        editor.clear_compose(huozi);
                    }
                }
                DemoMode::Plain => {
                    if let Some(editor) = editor.plain_editor.as_mut() {
                        editor.clear_compose();
                    }
                }
            }
            editor.layout_dirty = true;
            return true;
        }
        if self.editor.editing_focused {
            self.editor.editing_focused = false;
            return true;
        }
        false
    }

    pub(crate) fn handle_pointer_press(&mut self, x: f32, y: f32) {
        if self.editor.is_active_composing() {
            return;
        }
        let now = Instant::now();
        let click_count = match self.editor.last_click {
            Some((time, last_x, last_y))
                if now.duration_since(time) <= CLICK_INTERVAL
                    && (x - last_x).hypot(y - last_y) <= CLICK_DISTANCE =>
            {
                (self.editor.click_count % 3) + 1
            }
            _ => 1,
        };
        self.editor.last_click = Some((now, x, y));
        self.editor.click_count = click_count;
        self.egui_context
            .memory_mut(|memory| memory.stop_text_input());
        self.editor.raw_markup_focused = false;
        self.editor.editing_focused = true;
        self.editor.follow_cursor = true;
        self.editor.pointer_down = true;

        let doc_y = y + self.scroll;
        let shift = self.editor.modifiers.shift_key();
        let State { huozi, editor, .. } = self;
        let Some(huozi) = huozi.as_mut() else {
            return;
        };
        match editor.mode {
            DemoMode::Rich => {
                if let Some(ed) = editor.rich_editor.as_mut() {
                    match click_count {
                        2 => ed.select_word_at_point(huozi, x, doc_y),
                        3 => ed.select_hard_line_at_point(huozi, x, doc_y),
                        _ if shift => ed.shift_click_extension(huozi, x, doc_y),
                        _ => ed.move_to_point(huozi, x, doc_y),
                    }
                }
            }
            DemoMode::Plain => {
                if let Some(ed) = editor.plain_editor.as_mut() {
                    match click_count {
                        2 => ed.select_word_at_point(huozi, x, doc_y),
                        3 => ed.select_hard_line_at_point(huozi, x, doc_y),
                        _ if shift => ed.shift_click_extension(huozi, x, doc_y),
                        _ => ed.move_to_point(huozi, x, doc_y),
                    }
                }
            }
        }
    }

    pub(crate) fn handle_pointer_drag(&mut self, x: f32, y: f32) {
        if !self.editor.editing_focused
            || !self.editor.pointer_down
            || self.editor.is_active_composing()
        {
            return;
        }
        let doc_y = y + self.scroll;
        self.editor.follow_cursor = true;
        let State { huozi, editor, .. } = self;
        let Some(huozi) = huozi.as_mut() else {
            return;
        };
        match editor.mode {
            DemoMode::Rich => {
                if let Some(ed) = editor.rich_editor.as_mut() {
                    ed.extend_selection_to_point(huozi, x, doc_y);
                }
            }
            DemoMode::Plain => {
                if let Some(ed) = editor.plain_editor.as_mut() {
                    ed.extend_selection_to_point(huozi, x, doc_y);
                }
            }
        }
    }

    pub(crate) fn handle_pointer_release(&mut self) {
        self.editor.pointer_down = false;
    }

    pub(crate) fn handle_ime(&mut self, ime: Ime) {
        if !self.editor.editing_focused && !matches!(ime, Ime::Disabled) {
            return;
        }
        self.editor.follow_cursor = true;
        let State { huozi, editor, .. } = self;
        let mut layout_changed = false;
        match editor.mode {
            DemoMode::Rich => {
                if let (Some(huozi), Some(editor)) = (huozi.as_mut(), editor.rich_editor.as_mut()) {
                    match ime {
                        Ime::Preedit(text, cursor) => {
                            if text.is_empty() {
                                editor.clear_compose(huozi);
                            } else {
                                editor.set_compose(huozi, &text, cursor);
                            }
                            layout_changed = true;
                        }
                        Ime::Commit(text) => {
                            if editor.is_composing() {
                                editor.set_compose(huozi, &text, None);
                                editor.finish_compose(huozi);
                            } else {
                                editor.insert_or_replace_selection(huozi, &text);
                            }
                            layout_changed = true;
                        }
                        Ime::Disabled => {
                            editor.clear_compose(huozi);
                            layout_changed = true;
                        }
                        Ime::Enabled => {}
                    }
                }
            }
            DemoMode::Plain => {
                if let Some(editor) = editor.plain_editor.as_mut() {
                    match ime {
                        Ime::Preedit(text, cursor) => {
                            if text.is_empty() {
                                editor.clear_compose();
                            } else {
                                editor.set_compose(&text, cursor);
                            }
                            layout_changed = true;
                        }
                        Ime::Commit(text) => {
                            if editor.is_composing() {
                                editor.set_compose(&text, None);
                                editor.finish_compose();
                            } else {
                                editor.insert_or_replace_selection(&text);
                            }
                            layout_changed = true;
                        }
                        Ime::Disabled => {
                            editor.clear_compose();
                            layout_changed = true;
                        }
                        Ime::Enabled => {}
                    }
                }
            }
        }
        if layout_changed {
            editor.layout_dirty = true;
        }
    }

    pub(crate) fn handle_key(&mut self, logical_key: &Key, text: Option<&str>) {
        if !self.editor.editing_focused || self.editor.is_active_composing() {
            return;
        }
        self.editor.follow_cursor = true;
        let shift = self.editor.modifiers.shift_key();
        let ctrl = self.editor.modifiers.control_key() || self.editor.modifiers.super_key();
        let alt = self.editor.modifiers.alt_key();

        if ctrl && matches!(logical_key, Key::Character(ch) if ch.eq_ignore_ascii_case("a")) {
            let State { huozi, editor, .. } = self;
            let Some(huozi) = huozi.as_mut() else {
                return;
            };
            match editor.mode {
                DemoMode::Rich => {
                    if let Some(ed) = editor.rich_editor.as_mut() {
                        ed.select_all(huozi);
                    }
                }
                DemoMode::Plain => {
                    if let Some(ed) = editor.plain_editor.as_mut() {
                        ed.select_all(huozi);
                    }
                }
            }
            return;
        }

        macro_rules! handle_movement {
            ($editor:expr, $huozi:expr) => {
                match logical_key {
                    Key::Named(NamedKey::ArrowLeft) => {
                        if ctrl {
                            if shift {
                                $editor.select_word_left($huozi);
                            } else {
                                $editor.move_word_left($huozi);
                            }
                        } else if shift {
                            $editor.select_left($huozi);
                        } else {
                            $editor.move_left($huozi);
                        }
                        true
                    }
                    Key::Named(NamedKey::ArrowRight) => {
                        if ctrl {
                            if shift {
                                $editor.select_word_right($huozi);
                            } else {
                                $editor.move_word_right($huozi);
                            }
                        } else if shift {
                            $editor.select_right($huozi);
                        } else {
                            $editor.move_right($huozi);
                        }
                        true
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        if shift {
                            $editor.select_up($huozi);
                        } else {
                            $editor.move_up($huozi);
                        }
                        true
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        if shift {
                            $editor.select_down($huozi);
                        } else {
                            $editor.move_down($huozi);
                        }
                        true
                    }
                    Key::Named(NamedKey::Home) => {
                        if ctrl {
                            if shift {
                                $editor.select_to_text_start($huozi);
                            } else {
                                $editor.move_to_text_start($huozi);
                            }
                        } else if shift {
                            $editor.select_to_line_start($huozi);
                        } else {
                            $editor.move_to_line_start($huozi);
                        }
                        true
                    }
                    Key::Named(NamedKey::End) => {
                        if ctrl {
                            if shift {
                                $editor.select_to_text_end($huozi);
                            } else {
                                $editor.move_to_text_end($huozi);
                            }
                        } else if shift {
                            $editor.select_to_line_end($huozi);
                        } else {
                            $editor.move_to_line_end($huozi);
                        }
                        true
                    }
                    _ => false,
                }
            };
        }

        let State { huozi, editor, .. } = self;
        let Some(huozi) = huozi.as_mut() else {
            return;
        };
        let moved = match editor.mode {
            DemoMode::Rich => {
                if let Some(ed) = editor.rich_editor.as_mut() {
                    handle_movement!(ed, huozi)
                } else {
                    false
                }
            }
            DemoMode::Plain => {
                if let Some(ed) = editor.plain_editor.as_mut() {
                    handle_movement!(ed, huozi)
                } else {
                    false
                }
            }
        };
        if moved {
            return;
        }

        let mut layout_changed = false;
        match editor.mode {
            DemoMode::Rich => {
                if let Some(ed) = editor.rich_editor.as_mut() {
                    match logical_key {
                        Key::Named(NamedKey::Backspace) => {
                            if ctrl {
                                ed.backdelete_word(huozi);
                            } else {
                                ed.backdelete(huozi);
                            }
                            layout_changed = true;
                        }
                        Key::Named(NamedKey::Delete) => {
                            if ctrl {
                                ed.delete_word(huozi);
                            } else {
                                ed.delete(huozi);
                            }
                            layout_changed = true;
                        }
                        Key::Named(NamedKey::Enter) => {
                            ed.insert_paragraph_break(huozi);
                            layout_changed = true;
                        }
                        _ => {
                            if !ctrl
                                && !alt
                                && let Some(text) = text
                                && !text.is_empty()
                                && !text.chars().all(char::is_control)
                            {
                                ed.insert_or_replace_selection(huozi, text);
                                layout_changed = true;
                            }
                        }
                    }
                }
            }
            DemoMode::Plain => {
                if let Some(ed) = editor.plain_editor.as_mut() {
                    match logical_key {
                        Key::Named(NamedKey::Backspace) => {
                            if ctrl {
                                ed.backdelete_word();
                            } else {
                                ed.backdelete();
                            }
                            layout_changed = true;
                        }
                        Key::Named(NamedKey::Delete) => {
                            if ctrl {
                                ed.delete_word();
                            } else {
                                ed.delete();
                            }
                            layout_changed = true;
                        }
                        Key::Named(NamedKey::Enter) => {
                            ed.insert_or_replace_selection("\n");
                            layout_changed = true;
                        }
                        _ => {
                            if !ctrl
                                && !alt
                                && let Some(text) = text
                                && !text.is_empty()
                                && !text.chars().all(char::is_control)
                            {
                                ed.insert_or_replace_selection(text);
                                layout_changed = true;
                            }
                        }
                    }
                }
            }
        }
        if layout_changed {
            editor.layout_dirty = true;
        }
    }
}

fn paint_overlay(
    ctx: &egui::Context,
    selection: &[LayoutRect],
    cursor: Option<LayoutRect>,
    scroll: f32,
    viewport_height: f32,
) {
    let screen = ctx.content_rect();
    let clip = egui::Rect::from_min_max(
        egui::pos2(0.0, 0.0),
        egui::pos2(screen.width(), viewport_height.max(0.0)),
    );
    let painter = ctx
        .layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("huozi_editor_overlay"),
        ))
        .with_clip_rect(clip);
    for rect in selection {
        let top = rect.top - scroll;
        let bottom = rect.bottom - scroll;
        if bottom <= 0.0 || top >= viewport_height {
            continue;
        }
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.left, top), egui::pos2(rect.right, bottom)),
            0.0,
            Color32::from_rgba_unmultiplied(64, 150, 255, 96),
        );
    }
    if let Some(rect) = cursor {
        let top = rect.top - scroll;
        let bottom = rect.bottom - scroll;
        if bottom > 0.0 && top < viewport_height {
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(rect.left, top),
                    egui::pos2(rect.right, bottom),
                ),
                0.0,
                Color32::from_rgb(255, 255, 255),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use huozi::editing::StyleState;

    const TEST_FONT: &[u8] = include_bytes!("../../resources/fonts/SourceHanSansSC-VF.otf");

    fn test_engine() -> Huozi {
        Huozi::new(vec![huozi::FontSource::new(TEST_FONT.to_vec())]).unwrap()
    }

    #[test]
    fn toolbar_parameters_follow_selection_and_preserve_pending_input() {
        use tiqian::core::geometry::text_range;
        let mut huozi = test_engine();
        let initial = TextStyle::default();
        let document = parse_rich_document(
            &huozi,
            "[span size=48 locale=ja-JP]甲[/span][link target=example id=a]乙[/link]",
            &initial,
        );
        let mut editor = RichTextEditor::from_document(document);
        let mut toolbar = MarkupToolbarState::new(&initial);
        editor.select_range(&mut huozi, text_range(0, 1));
        toolbar.sync(&editor);
        assert_eq!(toolbar.font_size, 48.0);
        assert_eq!(toolbar.locale, "ja-JP");
        toolbar.locale = "en".to_string();
        toolbar.sync(&editor);
        assert_eq!(toolbar.locale, "en");
        editor.select_range(&mut huozi, text_range(1, 2));
        toolbar.sync(&editor);
        assert_eq!(toolbar.locale, initial.locale);
        assert_eq!(toolbar.link_target, "example");
        assert_eq!(toolbar.link_id, "a");
    }

    #[test]
    fn raw_markup_edit_updates_preview_without_rewriting_source() {
        let huozi = test_engine();
        let text_style = TextStyle::default();
        let mut editor = RichTextEditor::new(text_style.clone());
        let source = "[weight=700]粗体[/weight]尾<未闭合";
        let mut raw_markup = source.to_string();
        let mut raw_markup_changed = true;
        let mut last_synced_revision = 0;
        let replaced = sync_rich_markup(
            &mut raw_markup,
            &mut raw_markup_changed,
            &mut editor,
            &huozi,
            &text_style,
            &mut last_synced_revision,
        );
        assert!(replaced);
        assert!(!raw_markup_changed);
        assert_eq!(raw_markup, source);
        assert_eq!(editor.document().paragraphs[0].text, "粗体尾<未闭合");
        assert_eq!(last_synced_revision, editor.document_revision());
        assert_eq!(
            editor.text_style_state(|style| style.font_weight >= 700),
            StyleState::Active
        );
    }

    #[test]
    fn preview_edit_writes_canonical_markup_without_reverse_parse() {
        let mut huozi = test_engine();
        let text_style = TextStyle::default();
        let mut editor = RichTextEditor::new(text_style.clone());
        let mut raw_markup = String::new();
        let mut raw_markup_changed = false;
        let mut last_synced_revision = 0;

        editor.insert_or_replace_selection(&mut huozi, "甲[乙]");
        let replaced = sync_rich_markup(
            &mut raw_markup,
            &mut raw_markup_changed,
            &mut editor,
            &huozi,
            &text_style,
            &mut last_synced_revision,
        );
        assert!(!replaced);
        assert_eq!(raw_markup, "甲[[乙]]");
        assert_eq!(last_synced_revision, editor.document_revision());

        let revision_before = editor.document_revision();
        let document_before = editor.document().clone();
        let replaced = sync_rich_markup(
            &mut raw_markup,
            &mut raw_markup_changed,
            &mut editor,
            &huozi,
            &text_style,
            &mut last_synced_revision,
        );
        assert!(!replaced);
        assert_eq!(raw_markup, "甲[[乙]]");
        assert_eq!(editor.document_revision(), revision_before);
        assert_eq!(editor.document(), &document_before);
    }

    #[test]
    fn default_demo_layout_matches_direct_parser_layout() {
        let mut huozi = test_engine();
        let text_style = crate::defaults::text_style_default();
        let layout_style = LayoutStyle {
            box_width: Some(1280.0),
            box_height: Some(800.0),
            line_height: 1.5,
            indent: huozi::layout::FirstLineIndent::Fixed(0.0),
            ..LayoutStyle::default()
        };
        let document = parse_rich_document(&huozi, crate::DEFAULT_TEXT, &text_style);
        let mut editor = RichTextEditor::from_document(document);
        editor.set_layout_style(layout_style.clone());
        let editor_output = editor
            .layout(&mut huozi)
            .render(&mut huozi, ColorSpace::SRGB);
        let direct = huozi
            .layout_parse(
                &vec![Segment::dummy(crate::DEFAULT_TEXT)],
                &layout_style,
                &text_style,
                ColorSpace::SRGB,
                None,
            )
            .unwrap();
        assert_eq!(editor_output.width, direct.width, "width");
        assert_eq!(editor_output.height, direct.height, "height");
        assert_eq!(
            editor_output.glyphs.len(),
            direct.glyphs.len(),
            "glyph count"
        );
        assert_eq!(
            format!("{:?}", editor_output.glyphs),
            format!("{:?}", direct.glyphs),
            "glyph layout"
        );
    }

    #[test]
    fn raw_incomplete_tag_recovers_and_next_preview_edit_canonicalizes() {
        let mut huozi = test_engine();
        let text_style = TextStyle::default();
        let mut editor = RichTextEditor::new(text_style.clone());
        let mut raw_markup = "甲[weight=700]乙".to_string();
        let mut raw_markup_changed = true;
        let mut last_synced_revision = 0;
        assert!(sync_rich_markup(
            &mut raw_markup,
            &mut raw_markup_changed,
            &mut editor,
            &huozi,
            &text_style,
            &mut last_synced_revision,
        ));
        assert_eq!(raw_markup, "甲[weight=700]乙");
        let text = &editor.document().paragraphs[0].text;
        assert!(text.contains('甲') && text.contains('乙'));

        editor.select_all(&mut huozi);
        editor.insert_or_replace_selection(&mut huozi, "丙");
        assert!(!sync_rich_markup(
            &mut raw_markup,
            &mut raw_markup_changed,
            &mut editor,
            &huozi,
            &text_style,
            &mut last_synced_revision,
        ));
        assert_eq!(raw_markup, "丙");
    }
}

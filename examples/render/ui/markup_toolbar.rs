//! 富文本标记工具栏：选区状态查询与样式命令入口。

use csscolorparser::Color;
use egui::Color32;
use huozi::editing::{ScopeKey, StyleState, TextStyleField};
use huozi::parser::{
    BackgroundStyle, DecorationKind, FontSynthesis, InlineAttachment, InlineBoxSpacing,
    InlineBoxStyle, InlineCodeStyle, InlineScopeKind, LineStyle, RubyKind, RubyStyle, ShadowStyle,
    StrokeStyle,
};

use crate::State;
use crate::editing::DemoMode;
use crate::ui::color_picker;

#[derive(Clone, Copy, Default)]
struct ToolbarSnapshot {
    text_enabled: bool,
    bold: StyleState,
    italic: StyleState,
    underline: StyleState,
    line_through: StyleState,
    background: StyleState,
    inline_code: StyleState,
    link: StyleState,
    ruby: StyleState,
    bopomofo: StyleState,
    inline_box: StyleState,
    emphasis: StyleState,
    mourning: StyleState,
    proper_noun: StyleState,
    book_title: StyleState,
    no_auto_space: StyleState,
    technical: StyleState,
    clear_style: StyleState,
}

impl ToolbarSnapshot {
    fn collect(state: &State) -> Self {
        let Some(editor) = state.editor.rich_editor.as_ref() else {
            return Self::default();
        };
        if editor.is_composing() || !editor.has_text_style_target() {
            return Self::default();
        }
        let scope = |key| editor.scope_state(key);
        Self {
            text_enabled: true,
            bold: editor.text_style_state(|style| style.font_weight >= 700),
            italic: editor.text_style_state(|style| style.italic),
            underline: scope(ScopeKey::Underline),
            line_through: scope(ScopeKey::LineThrough),
            background: scope(ScopeKey::Background),
            inline_code: scope(ScopeKey::InlineCode),
            link: scope(ScopeKey::Link),
            ruby: scope(ScopeKey::Ruby(RubyKind::Pinyin)),
            bopomofo: scope(ScopeKey::Ruby(RubyKind::Bopomofo)),
            inline_box: scope(ScopeKey::InlineBox),
            emphasis: scope(ScopeKey::Decoration(DecorationKind::Emphasis)),
            mourning: scope(ScopeKey::Decoration(DecorationKind::Mourning)),
            proper_noun: scope(ScopeKey::Decoration(DecorationKind::ProperNoun)),
            book_title: scope(ScopeKey::Decoration(DecorationKind::BookTitle)),
            no_auto_space: scope(ScopeKey::AutoSpaceSuppressed),
            technical: scope(ScopeKey::Technical),
            clear_style: if editor.has_local_formatting() {
                StyleState::Active
            } else {
                StyleState::Inactive
            },
        }
    }
}

enum ToolbarAction {
    ToggleBold,
    ToggleItalic,
    SetFontSize(f64),
    SetFontWeight(i32),
    SetFontFamily(String),
    SetLocale(String),
    SetFontSynthesis(FontSynthesis),
    SetBaselineShift(f32),
    SetInlineAttachment(InlineAttachment),
    SetFillColor(Color),
    SetStroke { color: Color, width: f32 },
    SetShadow(ShadowStyle),
    ClearField(TextStyleField),
    ToggleScope(InlineScopeKind),
    SetScope(InlineScopeKind),
    RemoveScope(ScopeKey),
    ClearFormatting,
}

fn preset_underline() -> LineStyle {
    LineStyle {
        fill_color: Color::from_rgba8(22, 119, 255, 255),
        ..LineStyle::default()
    }
}

fn preset_line_through() -> LineStyle {
    LineStyle {
        fill_color: Color::from_rgba8(148, 163, 184, 255),
        ..LineStyle::default()
    }
}

fn preset_code(base_style: &huozi::parser::TextStyle) -> InlineCodeStyle {
    InlineCodeStyle {
        text_style: base_style.clone(),
        background: BackgroundStyle {
            fill_color: Color::from_rgba8(30, 41, 59, 255),
            padding_x: 4.0,
            padding_y: 2.0,
            radius: 4.0,
            ..BackgroundStyle::default()
        },
    }
}

fn color_to_color32(color: Color) -> Color32 {
    let [r, g, b, a] = color.to_rgba8();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn color32_to_color(color: Color32) -> Color {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    Color::from_rgba8(r, g, b, a)
}

fn toggle_button(ui: &mut egui::Ui, label: &str, state: StyleState, tooltip: &str) -> bool {
    let enabled = state.is_enabled();
    let active = state.is_active();
    let text = match state {
        StyleState::Mixed => format!("{label}◐"),
        _ => label.to_string(),
    };
    ui.add_enabled_ui(enabled, |ui| {
        let response = if active {
            ui.selectable_label(true, text)
        } else {
            ui.button(text)
        };
        response
            .on_hover_text(format!("{tooltip} ({state:?})"))
            .clicked()
    })
    .inner
}

fn apply_action(state: &mut State, action: ToolbarAction) {
    let changed = {
        let State { huozi, editor, .. } = state;
        let Some(huozi) = huozi.as_mut() else {
            return;
        };
        let Some(rich) = editor.rich_editor.as_mut() else {
            return;
        };
        match action {
            ToolbarAction::ToggleBold => {
                match rich.text_style_state(|style| style.font_weight >= 700) {
                    StyleState::Active => {
                        rich.clear_text_style_field(huozi, TextStyleField::FontWeight)
                    }
                    StyleState::Inactive | StyleState::Mixed => {
                        rich.update_text_style(huozi, |style| {
                            style.font_weight = 700;
                        })
                    }
                    StyleState::Disabled => false,
                }
            }
            ToolbarAction::ToggleItalic => match rich.text_style_state(|style| style.italic) {
                StyleState::Active => rich.clear_text_style_field(huozi, TextStyleField::Italic),
                StyleState::Inactive | StyleState::Mixed => {
                    rich.update_text_style(huozi, |style| {
                        style.italic = true;
                    })
                }
                StyleState::Disabled => false,
            },
            ToolbarAction::SetFontSize(size) => rich.update_text_style(huozi, |style| {
                style.font_size = size;
            }),
            ToolbarAction::SetFontWeight(weight) => rich.update_text_style(huozi, |style| {
                style.font_weight = weight;
            }),
            ToolbarAction::SetFontFamily(family) => rich.update_text_style(huozi, |style| {
                style.font_families = family
                    .split(',')
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(ToOwned::to_owned)
                    .collect();
            }),
            ToolbarAction::SetLocale(locale) => rich.update_text_style(huozi, |style| {
                style.locale = locale.clone();
            }),
            ToolbarAction::SetFontSynthesis(synthesis) => rich.update_text_style(huozi, |style| {
                style.font_synthesis = synthesis;
            }),
            ToolbarAction::SetBaselineShift(shift) => rich.update_text_style(huozi, |style| {
                style.baseline_shift = shift;
            }),
            ToolbarAction::SetInlineAttachment(attachment) => {
                rich.update_text_style(huozi, |style| {
                    style.inline_attachment = attachment;
                })
            }
            ToolbarAction::SetFillColor(color) => rich.update_text_style(huozi, |style| {
                style.fill_color = color;
            }),
            ToolbarAction::SetStroke { color, width } => rich.update_text_style(huozi, |style| {
                style.stroke = Some(StrokeStyle {
                    stroke_color: color,
                    stroke_width: width,
                });
            }),
            ToolbarAction::SetShadow(shadow) => rich.update_text_style(huozi, |style| {
                style.shadow = Some(shadow.clone());
            }),
            ToolbarAction::ClearField(field) => rich.clear_text_style_field(huozi, field),
            ToolbarAction::ToggleScope(kind) => rich.toggle_scope(huozi, kind),
            ToolbarAction::SetScope(kind) => rich.set_scope(huozi, kind),
            ToolbarAction::RemoveScope(key) => rich.remove_scope(huozi, key),
            ToolbarAction::ClearFormatting => rich.clear_local_formatting(huozi),
        }
    };
    if changed {
        state.editor.layout_dirty = true;
    }
}

pub fn render_markup_toolbar(state: &mut State, ui: &mut egui::Ui) {
    if state.editor.mode != DemoMode::Rich {
        return;
    }
    if let Some(editor) = state.editor.rich_editor.as_ref() {
        state.editor.toolbar.sync(editor);
    }
    let snapshot = ToolbarSnapshot::collect(state);
    let base_text_style = &state.text_config;

    let mut actions = Vec::new();
    let mut toolbar_text_focused = false;
    {
        let toolbar = &mut state.editor.toolbar;
        ui.horizontal(|ui| {
            ui.strong("样式");
            if toggle_button(ui, "B", snapshot.bold, "加粗") {
                actions.push(ToolbarAction::ToggleBold);
            }
            if toggle_button(ui, "I", snapshot.italic, "斜体") {
                actions.push(ToolbarAction::ToggleItalic);
            }
            ui.add_enabled_ui(snapshot.text_enabled, |ui| {
                ui.menu_button("字号", |ui| {
                    ui.add(
                        egui::DragValue::new(&mut toolbar.font_size)
                            .speed(0.5)
                            .range(8.0..=128.0),
                    );
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetFontSize(toolbar.font_size));
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::FontSize));
                        ui.close();
                    }
                });
                ui.menu_button("字重", |ui| {
                    ui.add(
                        egui::DragValue::new(&mut toolbar.font_weight)
                            .speed(10.0)
                            .range(100..=900),
                    );
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetFontWeight(toolbar.font_weight));
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::FontWeight));
                        ui.close();
                    }
                });
                ui.menu_button("字体", |ui| {
                    let mut available_fonts: Vec<_> = state
                        .font_files
                        .iter()
                        .map(|font| font.display_name.as_str())
                        .collect();
                    available_fonts.sort_unstable();
                    available_fonts.dedup();
                    egui::ScrollArea::vertical()
                        .max_height(220.0)
                        .show(ui, |ui| {
                            for font in available_fonts {
                                if ui
                                    .selectable_label(toolbar.font_family == font, font)
                                    .clicked()
                                {
                                    toolbar.font_family = font.to_owned();
                                    actions.push(ToolbarAction::SetFontFamily(font.to_owned()));
                                    ui.close();
                                }
                            }
                        });
                    let response = ui.text_edit_singleline(&mut toolbar.font_family);
                    toolbar_text_focused |= response.has_focus();
                    if ui.button("应用字体族").clicked() {
                        if !toolbar.font_family.is_empty() {
                            actions.push(ToolbarAction::SetFontFamily(toolbar.font_family.clone()));
                        }
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::FontFamilies));
                        ui.close();
                    }
                });
                ui.menu_button("Locale", |ui| {
                    let response = ui.text_edit_singleline(&mut toolbar.locale);
                    toolbar_text_focused |= response.has_focus();
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetLocale(toolbar.locale.clone()));
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::Locale));
                        ui.close();
                    }
                    ui.separator();
                    for locale in ["zh-Hans", "zh-Hant", "ja-JP", "ko-KR", "en"] {
                        if ui
                            .selectable_label(toolbar.locale == locale, locale)
                            .clicked()
                        {
                            toolbar.locale = locale.to_string();
                            actions.push(ToolbarAction::SetLocale(toolbar.locale.clone()));
                            ui.close();
                        }
                    }
                });
                ui.menu_button("文字", |ui| {
                    ui.label("字体合成");
                    egui::ComboBox::from_id_salt("toolbar_font_synthesis")
                        .selected_text(font_synthesis_label(toolbar.font_synthesis))
                        .show_ui(ui, |ui| {
                            for synthesis in [
                                FontSynthesis::None,
                                FontSynthesis::Weight,
                                FontSynthesis::Style,
                                FontSynthesis::All,
                            ] {
                                ui.selectable_value(
                                    &mut toolbar.font_synthesis,
                                    synthesis,
                                    font_synthesis_label(synthesis),
                                );
                            }
                        });
                    if ui.button("应用合成").clicked() {
                        actions.push(ToolbarAction::SetFontSynthesis(toolbar.font_synthesis));
                    }
                    if ui.button("清除合成覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::FontSynthesis));
                        ui.close();
                    }
                    ui.separator();
                    ui.label("基线偏移");
                    ui.add(
                        egui::DragValue::new(&mut toolbar.baseline_shift)
                            .speed(0.5)
                            .range(-128.0..=128.0),
                    );
                    if ui.button("应用基线").clicked() {
                        actions.push(ToolbarAction::SetBaselineShift(toolbar.baseline_shift));
                    }
                    if ui.button("清除基线覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::BaselineShift));
                        ui.close();
                    }
                    ui.separator();
                    ui.label("行内附着");
                    egui::ComboBox::from_id_salt("toolbar_inline_attachment")
                        .selected_text(inline_attachment_label(toolbar.inline_attachment))
                        .show_ui(ui, |ui| {
                            for attachment in [InlineAttachment::None, InlineAttachment::Previous] {
                                ui.selectable_value(
                                    &mut toolbar.inline_attachment,
                                    attachment,
                                    inline_attachment_label(attachment),
                                );
                            }
                        });
                    if ui.button("应用附着").clicked() {
                        actions.push(ToolbarAction::SetInlineAttachment(
                            toolbar.inline_attachment,
                        ));
                    }
                    if ui.button("清除附着覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::InlineAttachment));
                        ui.close();
                    }
                });
                ui.label("填充");
                let response = color_picker::color_picker_srgba(ui, &mut toolbar.fill_color);
                if response.changed() {
                    actions.push(ToolbarAction::SetFillColor(toolbar.fill_color));
                }
                if ui
                    .small_button("×")
                    .on_hover_text("清除填充色覆盖")
                    .clicked()
                {
                    actions.push(ToolbarAction::ClearField(TextStyleField::FillColor));
                }
                ui.menu_button("描边", |ui| {
                    let mut color = color_to_color32(toolbar.stroke_color);
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        toolbar.stroke_color = color32_to_color(color);
                    }
                    ui.add(
                        egui::DragValue::new(&mut toolbar.stroke_width)
                            .speed(0.1)
                            .range(0.0..=30.0)
                            .prefix("宽度 "),
                    );
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetStroke {
                            color: toolbar.stroke_color,
                            width: toolbar.stroke_width,
                        });
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::Stroke));
                        ui.close();
                    }
                });
                ui.menu_button("阴影", |ui| {
                    let mut color = color_to_color32(toolbar.shadow_color);
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        toolbar.shadow_color = color32_to_color(color);
                    }
                    ui.add(
                        egui::DragValue::new(&mut toolbar.shadow_offset_x)
                            .speed(0.5)
                            .range(-50.0..=50.0)
                            .prefix("X "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut toolbar.shadow_offset_y)
                            .speed(0.5)
                            .range(-50.0..=50.0)
                            .prefix("Y "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut toolbar.shadow_blur)
                            .speed(0.5)
                            .range(0.0..=100.0)
                            .prefix("模糊 "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut toolbar.shadow_width)
                            .speed(0.1)
                            .range(0.0..=20.0)
                            .prefix("宽度 "),
                    );
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetShadow(ShadowStyle {
                            shadow_color: toolbar.shadow_color,
                            shadow_offset_x: toolbar.shadow_offset_x,
                            shadow_offset_y: toolbar.shadow_offset_y,
                            shadow_blur: toolbar.shadow_blur,
                            shadow_width: toolbar.shadow_width,
                        }));
                        ui.close();
                    }
                    if ui.button("清除局部覆盖").clicked() {
                        actions.push(ToolbarAction::ClearField(TextStyleField::Shadow));
                        ui.close();
                    }
                });
                if toggle_button(
                    ui,
                    "清除",
                    snapshot.clear_style,
                    "清除局部文字样式与范围语义",
                ) {
                    actions.push(ToolbarAction::ClearFormatting);
                }
            });
            ui.separator();
            ui.strong("范围");
            if toggle_button(ui, "下划线", snapshot.underline, "下划线") {
                actions.push(ToolbarAction::ToggleScope(InlineScopeKind::Underline(
                    preset_underline(),
                )));
            }
            if toggle_button(ui, "删除线", snapshot.line_through, "删除线") {
                actions.push(ToolbarAction::ToggleScope(InlineScopeKind::LineThrough(
                    preset_line_through(),
                )));
            }
            ui.add_enabled_ui(snapshot.background.is_enabled(), |ui| {
                ui.menu_button("背景", |ui| {
                    let mut color = color_to_color32(toolbar.background_color);
                    if ui.color_edit_button_srgba(&mut color).changed() {
                        toolbar.background_color = color32_to_color(color);
                    }
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetScope(InlineScopeKind::Background(
                            BackgroundStyle {
                                fill_color: toolbar.background_color,
                                padding_x: 4.0,
                                padding_y: 2.0,
                                radius: 4.0,
                                ..BackgroundStyle::default()
                            },
                        )));
                        ui.close();
                    }
                    if ui.button("移除").clicked() {
                        actions.push(ToolbarAction::RemoveScope(ScopeKey::Background));
                        ui.close();
                    }
                });
            });
            if toggle_button(ui, "代码", snapshot.inline_code, "行内代码") {
                actions.push(ToolbarAction::ToggleScope(InlineScopeKind::InlineCode(
                    preset_code(base_text_style),
                )));
            }
            ui.add_enabled_ui(snapshot.link.is_enabled(), |ui| {
                ui.menu_button("链接", |ui| {
                    ui.label("target");
                    let response = ui.text_edit_singleline(&mut toolbar.link_target);
                    toolbar_text_focused |= response.has_focus();
                    ui.label("id（可选）");
                    let response = ui.text_edit_singleline(&mut toolbar.link_id);
                    toolbar_text_focused |= response.has_focus();
                    if ui.button("应用").clicked() {
                        let id = (!toolbar.link_id.trim().is_empty())
                            .then(|| toolbar.link_id.trim().to_string());
                        actions.push(ToolbarAction::SetScope(InlineScopeKind::Link {
                            id,
                            target: toolbar.link_target.clone(),
                        }));
                        ui.close();
                    }
                    if ui.button("移除").clicked() {
                        actions.push(ToolbarAction::RemoveScope(ScopeKey::Link));
                        ui.close();
                    }
                });
            });
            for (label, status, kind) in [
                ("注音", snapshot.ruby, RubyKind::Pinyin),
                ("注音符号", snapshot.bopomofo, RubyKind::Bopomofo),
            ] {
                ui.add_enabled_ui(status.is_enabled(), |ui| {
                    ui.menu_button(label, |ui| {
                        for (name, value) in [
                            ("注文", &mut toolbar.ruby_text),
                            ("字体（可选）", &mut toolbar.ruby_font),
                            ("locale（可选）", &mut toolbar.ruby_locale),
                        ] {
                            ui.label(name);
                            toolbar_text_focused |= ui.text_edit_singleline(value).has_focus();
                        }
                        if ui.button("应用").clicked() {
                            actions.push(ToolbarAction::SetScope(InlineScopeKind::Ruby(
                                ruby_style_from_toolbar(toolbar, kind),
                            )));
                            ui.close();
                        }
                        if ui.button("移除").clicked() {
                            actions.push(ToolbarAction::RemoveScope(ScopeKey::Ruby(kind)));
                            ui.close();
                        }
                    });
                });
            }
            ui.add_enabled_ui(snapshot.inline_box.is_enabled(), |ui| {
                ui.menu_button("行内盒", |ui| {
                    ui.add(
                        egui::DragValue::new(&mut toolbar.box_start)
                            .speed(0.5)
                            .range(-100.0..=100.0)
                            .prefix("前 "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut toolbar.box_end)
                            .speed(0.5)
                            .range(-100.0..=100.0)
                            .prefix("后 "),
                    );
                    ui.checkbox(&mut toolbar.box_spacing_source, "spacing=source");
                    if ui.button("应用").clicked() {
                        actions.push(ToolbarAction::SetScope(InlineScopeKind::InlineBox(
                            InlineBoxStyle {
                                start: toolbar.box_start,
                                end: toolbar.box_end,
                                spacing: if toolbar.box_spacing_source {
                                    InlineBoxSpacing::Source
                                } else {
                                    InlineBoxSpacing::Narrow
                                },
                            },
                        )));
                        ui.close();
                    }
                    if ui.button("移除").clicked() {
                        actions.push(ToolbarAction::RemoveScope(ScopeKey::InlineBox));
                        ui.close();
                    }
                });
            });
            let decoration_states = [
                ("着重号", snapshot.emphasis, DecorationKind::Emphasis),
                ("示亡号", snapshot.mourning, DecorationKind::Mourning),
                ("专名号", snapshot.proper_noun, DecorationKind::ProperNoun),
                ("书名号", snapshot.book_title, DecorationKind::BookTitle),
            ];
            let decorations_enabled = decoration_states
                .iter()
                .any(|(_, state, _)| state.is_enabled());
            ui.add_enabled_ui(decorations_enabled, |ui| {
                ui.menu_button("装饰", |ui| {
                    for (label, state, kind) in decoration_states {
                        if toggle_button(ui, label, state, label) {
                            actions.push(ToolbarAction::ToggleScope(InlineScopeKind::Decoration(
                                kind,
                            )));
                            ui.close();
                        }
                    }
                });
            });
            if toggle_button(ui, "间距", snapshot.no_auto_space, "noAutoSpace") {
                actions.push(ToolbarAction::ToggleScope(
                    InlineScopeKind::AutoSpaceSuppressed,
                ));
            }
            if toggle_button(ui, "技术", snapshot.technical, "technical") {
                actions.push(ToolbarAction::ToggleScope(InlineScopeKind::Technical));
            }
        });
    }
    if toolbar_text_focused {
        state.editor.editing_focused = false;
    }
    for action in actions {
        apply_action(state, action);
    }
}

fn font_synthesis_label(synthesis: FontSynthesis) -> &'static str {
    match synthesis {
        FontSynthesis::None => "none",
        FontSynthesis::Weight => "weight",
        FontSynthesis::Style => "style",
        FontSynthesis::All => "all",
    }
}

fn inline_attachment_label(attachment: InlineAttachment) -> &'static str {
    match attachment {
        InlineAttachment::None => "none",
        InlineAttachment::Previous => "previous",
    }
}

fn ruby_style_from_toolbar(
    toolbar: &crate::editing::MarkupToolbarState,
    kind: RubyKind,
) -> RubyStyle {
    let font_families = toolbar
        .ruby_font
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect();
    let locale =
        (!toolbar.ruby_locale.trim().is_empty()).then(|| toolbar.ruby_locale.trim().to_string());
    RubyStyle {
        text: toolbar.ruby_text.clone(),
        font_families,
        locale,
        kind,
    }
}

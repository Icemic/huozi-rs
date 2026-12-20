mod color_picker;
mod display;
mod fonts;
mod grid;
mod layout;
mod markup_toolbar;
mod progress;
mod switch;
mod text_style;

use egui::FullOutput;
use winit::window::Window;

use crate::State;
use crate::ui::display::render_display_ui;
use crate::ui::fonts::render_fonts_ui;
use crate::ui::layout::render_layout_ui;
use crate::ui::markup_toolbar::render_markup_toolbar;
use crate::ui::progress::render_progress_ui;
use crate::ui::text_style::render_text_style_ui;

/// 绘制左上角的交互提示浮层。
fn render_interaction_notice(state: &mut State, ui: &mut egui::Ui) {
    let Some(notice) = state.interaction_notice.clone() else {
        return;
    };
    egui::Window::new("交互提示")
        .anchor(egui::Align2::CENTER_TOP, [0.0, 16.0])
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label(notice);
            if ui.button("关闭").clicked() {
                state.interaction_notice = None;
            }
        });
}

/// 绘制编辑模式切换与原始标记文本编辑区。
fn render_editor_panel(state: &mut State, ui: &mut egui::Ui) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let title = match state.editor.mode {
                crate::editing::DemoMode::Rich => "Markup",
                crate::editing::DemoMode::Plain => "Plain Editor",
            };
            ui.heading(title);
            if ui.small_button("F1 切换模式").clicked() {
                state.toggle_mode();
            }
        });
        if matches!(state.editor.mode, crate::editing::DemoMode::Rich) {
            ui.label("编辑后更新预览，不回写源码");
            let raw_markup = &mut state.editor.raw_markup;
            let mut changed = false;
            let mut focused = false;
            let text_style = egui::TextStyle::Name("custom_font".into());
            let height = ui.text_style_height(&text_style) * 14.0;
            egui::ScrollArea::vertical()
                .id_salt("raw_markup_scroll")
                .max_height(height)
                .min_scrolled_height(height)
                .auto_shrink([true, false])
                .show(ui, |ui| {
                    let response = ui.add(
                        egui::TextEdit::multiline(raw_markup)
                            .desired_width(500.0)
                            .desired_rows(14)
                            .font(text_style),
                    );
                    changed |= response.changed();
                    focused |= response.has_focus();
                });
            if changed {
                state.editor.raw_markup_changed = true;
            }
            state.editor.raw_markup_focused = focused;
            if focused {
                state.editor.editing_focused = false;
            }
        } else {
            ui.label("画布内输入；Backspace / Delete / Enter / IME 可用。");
        }
    });
}

pub fn render_control_panel_ui(state: &mut State, window: &Window) -> FullOutput {
    let raw_input = state.egui_state.take_egui_input(window);
    // 先取出上下文：`egui::Context` 内部是共享句柄，克隆很轻，且能避免它借用整个 `state`，
    // 从而允许回调里修改其他字段。
    let context = state.egui_context.clone();
    context.run_ui(raw_input, |ui| {
        render_interaction_notice(state, ui);

        // 底部面板：左侧编辑模式面板，右侧配置分组。
        let panel = egui::Panel::bottom("text_input_panel")
            .resizable(true)
            .default_size(410.0)
            .show(ui, |ui| {
                ui.add_space(6.);

                ui.vertical(|ui| {
                    // 富文本工具栏紧贴预览区域，按钮状态跟随当前富文本选区。
                    if matches!(state.editor.mode, crate::editing::DemoMode::Rich) {
                        render_markup_toolbar(state, ui);
                        ui.separator();
                    }
                    // 逐字进度：配置面板最上方一条占满宽度的滑条，按 `glyphs` 结束下标推进。
                    render_progress_ui(state, ui);
                    ui.horizontal(|ui| {
                        render_editor_panel(state, ui);
                        ui.separator();
                        ui.vertical(|ui| {
                            render_display_ui(state, ui);
                            render_fonts_ui(state, ui);
                            ui.add_space(10.);
                            render_layout_ui(state, ui);
                        });
                        ui.separator();
                        render_text_style_ui(state, ui);
                    });
                });
                ui.add_space(6.);
            });
        // 面板上边缘就是渲染区域的可见底边，滚动范围以它为准。
        state.viewport_height = panel.response.rect.top();
        state.sync_editors_and_paint(ui.ctx());
    })
}

//! 静态省略样张。编辑器始终排全文，这里直接走公开的富文本布局入口。

use super::{State, assemble, text_style_default};
use egui::{Align2, Color32, FontId, Pos2, pos2, vec2};
use huozi::Huozi;
use huozi::layout::{ColorSpace, Ellipsis, LayoutStyle, RichTextLayoutOutput, TextWrapMode};
use huozi::parser::Segment;
use std::sync::LazyLock;

const WIDTH: f32 = 576.0;
const VIEWPORT: f32 = 90.0;
const LINES: &str = "第一行　城门在日落前关闭。\n第二行　巡逻队将沿河岸返回\n第三行　错过渡船的人要在码头等到清晨。";
const STORY: &str = "入夜后，灯塔的光扫过海面。码头上只剩最后一艘渡船，船长正招呼旅客登船。远处的钟声响起，岸上的灯一盏接一盏地熄灭了。";

fn origin(i: usize) -> Pos2 {
    pos2(
        96.0 + (i % 2) as f32 * 672.0,
        150.0 + (i / 2) as f32 * 186.0,
    )
}

// 最后一排并列展示同一视口的两种输出。只在 GPU 提交时裁剪，保留第三行原始顶点。
pub(super) fn clip_bottom() -> f32 {
    origin(6).y + VIEWPORT
}

static SAMPLES: LazyLock<[(&str, &str, LayoutStyle); 8]> = LazyLock::new(|| {
    let base = LayoutStyle {
        box_width: Some(WIDTH as f64),
        ..Default::default()
    };
    let inline = LayoutStyle {
        text_wrap: TextWrapMode::NoWrap,
        inline_ellipsis: Some(Ellipsis::new("……")),
        ..base.clone()
    };
    let summary = LayoutStyle {
        max_lines: Some(2),
        block_ellipsis: Some(Ellipsis::new("……")),
        ..base.clone()
    };
    let viewport = LayoutStyle {
        box_height: Some(VIEWPORT as f64),
        ..base
    };
    [
        ("01   单行超宽", STORY, inline.clone()),
        ("02   自动换行 · 最多两行", STORY, summary.clone()),
        (
            "03   跨段 · 余高不足",
            "第一段　船票已经售罄。[br blockEllipsis=…… /]第二段　请到柜台登记候补[br /]第三段　请携带证件。",
            LayoutStyle {
                block_ellipsis: Some(Ellipsis::new("…")),
                ..viewport.clone()
            },
        ),
        (
            "04   连续换段 · 空行承载标记",
            "第一段之后有一个空段。[br blockIndent=1 /][br /]下一段",
            summary.clone(),
        ),
        (
            "05   继承末字样式 · 背景与下划线",
            "线索：[background color=#234846][underline color=#77DFCB][span color=#A5F5DB weight=700]沿着河岸向北走，直到看见一座亮着灯的石桥，再穿过桥下的小径。[/span][/underline][/background]",
            inline,
        ),
        (
            "06   行尾预留 72 px · 展开位置",
            STORY,
            LayoutStyle {
                block_ellipsis: Some(Ellipsis::new("……").offset(72.0)),
                ..summary
            },
        ),
        ("07   高 90 px · 裁剪第三行", LINES, viewport.clone()),
        (
            "08   高 90 px · 省略在第二行",
            LINES,
            LayoutStyle {
                block_ellipsis: Some(Ellipsis::new("……")),
                ..viewport
            },
        ),
    ]
});

fn layout(huozi: &mut Huozi, text: &str, style: &LayoutStyle) -> RichTextLayoutOutput {
    huozi
        .layout_parse(
            &vec![Segment::dummy(text)],
            style,
            &text_style_default(),
            ColorSpace::SRGB,
            None,
        )
        .expect("省略样张应能正常解析")
}

impl State {
    /// 所有样张共享一个图集和一对缓冲，窗口重绘只更新说明文字。
    pub(super) fn show_ellipsis_samples(&mut self, ui: &egui::Ui) {
        if self.vertex_buffer.is_none() && self.ensure_huozi() {
            let huozi = self.huozi.as_mut().unwrap();
            let mut vertices = Vec::new();
            let mut indices = Vec::new();
            let mut append = |output: &RichTextLayoutOutput, at: Pos2| {
                let (mut mesh, order) = assemble(&output.glyphs);
                for v in &mut mesh {
                    v.position[0] += at.x;
                    v.position[1] += at.y;
                }
                let base = vertices.len() as u32;
                indices.extend(order.into_iter().map(|idx| base + idx));
                vertices.extend(mesh);
            };
            for (i, (_, text, style)) in SAMPLES.iter().enumerate() {
                let output = layout(huozi, text, style);
                append(&output, origin(i));
                if let Some(marker) = output.ellipses.last().filter(|m| m.offset > 0.0) {
                    let expand = layout(
                        huozi,
                        "[span color=#80E6D2]展开[/span]",
                        &LayoutStyle::default(),
                    );
                    append(
                        &expand,
                        origin(i) + vec2(marker.rect.right + 12.0, marker.rect.top),
                    );
                }
            }
            let atlas = huozi.texture_pixels();
            self.texture
                .write_pixels(&self.queue, atlas.pixels(), atlas.width(), atlas.height());
            self.upload_mesh(&vertices, &indices);
        }
        let painter = ui.painter();
        let accent = Color32::from_rgb(128, 230, 210);
        painter.text(
            pos2(96.0, 38.0),
            Align2::LEFT_TOP,
            "活字   /   行尾省略",
            FontId::proportional(30.0),
            Color32::WHITE,
        );
        painter.text(
            pos2(1344.0, 52.0),
            Align2::RIGHT_TOP,
            "字号 24 px     行高 36 px     栏宽 576 px",
            FontId::proportional(16.0),
            Color32::LIGHT_GRAY,
        );
        for (i, (label, _, _)) in SAMPLES.iter().enumerate() {
            let at = origin(i);
            painter.text(
                at - vec2(0.0, 40.0),
                Align2::LEFT_TOP,
                label,
                FontId::proportional(17.0),
                accent,
            );
            painter.hline(
                at.x..=at.x + WIDTH,
                at.y - 9.0,
                (1.0, Color32::from_gray(96)),
            );
            if i >= 6 {
                painter.hline(at.x..=at.x + WIDTH, clip_bottom(), (1.0, accent));
            }
        }
    }
}

#[test]
fn gallery_uses_static_layout_and_retains_the_clipped_line() {
    use huozi::{
        FontSource, FontSourceKind,
        glyph_vertices::{TextRole, UnitVertices},
    };
    let mut engine = Huozi::new(vec![
        FontSource::new(include_bytes!("../../resources/fonts/InterVariable.ttf").to_vec())
            .with_kind(FontSourceKind::Western),
        FontSource::new(include_bytes!("../../resources/fonts/SourceHanSansSC-VF.otf").to_vec())
            .with_kind(FontSourceKind::Cjk),
    ])
    .unwrap();
    for (i, (label, text, style)) in SAMPLES.iter().enumerate() {
        let output = layout(&mut engine, text, style);
        assert!(output.truncated, "{label}");
        assert_eq!(usize::from(i != 6), output.ellipses.len(), "{label}");
        assert_eq!(
            [36, 72, 72, 72, 36, 72, 108, 72][i],
            output.height,
            "{label}"
        );
        let markers = output
            .glyphs
            .iter()
            .filter_map(|unit| match unit {
                UnitVertices::Text(t) if t.role == TextRole::Ellipsis => Some(t),
                _ => None,
            })
            .collect::<Vec<_>>();
        if i == 6 {
            assert!(markers.is_empty());
            assert!(origin(i).y + output.height as f32 > clip_bottom());
            continue;
        }
        let placement = output.ellipses[0];
        assert_eq!(2, markers.len(), "{label}");
        assert!(
            markers
                .iter()
                .all(|t| t.row == placement.row && t.col == markers[0].col)
        );
        if i == 3 {
            assert_eq!((1, 0), (placement.row, markers[0].col));
        }
        if i == 4 {
            assert_eq!(markers[0].fill[0].color[1], 245.0 / 255.0);
        }
        if i == 5 {
            assert!(placement.rect.right + 72.0 <= WIDTH);
        }
    }
}

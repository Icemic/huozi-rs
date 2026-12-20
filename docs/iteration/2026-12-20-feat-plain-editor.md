# 2026-12-20 huozi 编辑能力阶段 1：纯文本模式

> 状态：已完成
>
> 分类：feat
>
> 关联设计：[文本编辑与光标能力 roadmap](../roadmap/text-editing.md)、
> [任务清单](../roadmap/text-editing-tasks.md)

## 目标

完成 roadmap 阶段 1：在 huozi 中提供纯文本 `PlainEditor` 包装、只读 `EditorLayout` 视图与渲染输出，
承接 tiqian `PlainEditor` 的全部编辑能力，并保持现有布局入口的行为与输出不变。

## 设计

| 文件 | 改动 |
| --- | --- |
| `src/editing/plain.rs` | 新增 huozi `PlainEditor` 与 `EditorLayout`：包装 tiqian `PlainEditor`，转换 huozi 样式/布局样式，转发编辑、移动、选择与 IME 方法，提供几何视图与渲染 |
| `src/editing/mod.rs` | 导出 `PlainEditor`、`EditorLayout`、`Generation`、`SplitText` 与 tiqian 光标/选区类型 |
| `src/layout/tiqian_input.rs` | 既有 TextStyle、ParagraphStyle、paint 转换函数提升为 crate 内可见，供纯文本编辑器复用 |
| `src/layout/tiqian_output.rs` | 输出适配器新增默认正文 paint 参数与 `build_layout_output` 组装函数；没有富文本 Text paint 层时使用默认 paint |
| `src/layout.rs` | 现有分段布局路径传入空默认 paint 并复用 `build_layout_output` |
| `src/huozi.rs` | 新增 crate 内 `layout_engine_mut` 供编辑层刷新布局；更新适配器测试调用 |
| `tests/plain_editor.rs` | 新增 8 项纯文本模式测试 |

### 关键行为

- `PlainEditor` 保存文本、`TextStyle`、`LayoutStyle` 与正文 paint，不拥有 `Huozi`；交互方法接收
  `&mut Huozi`，通过内部 `layout_engine_mut` 按需刷新布局。
- huozi `TextStyle`、`LayoutStyle` 通过 `tiqian_input` 现有转换函数生成 tiqian 文字与段落样式；宽度来自
  `LayoutStyle.box_width`；`set_text_style` / `set_layout_style` / `set_width` 更新内部样式并导致重排。
- 纯状态编辑、删除、IME 状态与文本查询不接收 `Huozi`；移动、选择、点击/拖拽/双击/三击/Shift 点击与
  折叠后的交互方法在内部刷新布局后执行。
- 只读 `EditorLayout` 委托 tiqian 视图提供选区几何、光标几何、IME 候选区、复制文本与文本视图；
  `render` 通过 `HuoziTiqianOutputAdapter` 生成 `RichTextLayoutOutput`，缺失来源映射时不输出 segment
  映射，正文 paint 来自编辑器保存的 `TextStyle`。
- `LayoutStyle.box_height` 只用于渲染时的可见行裁剪，内部布局保留全部行供编辑查询。

## 兼容性

- 新增公开类型 `huozi::editing::PlainEditor`、`EditorLayout`，并额外重导出 `Generation`、`SplitText`。
- 输出适配器新增默认正文 paint 参数；现有布局路径统一传入空默认 paint，输出结果保持不变。
- `build_layout_output` 统一文档级结果组装，现有布局入口的宽度/高度取整与 segment span 逻辑不变。
- 回滚方式：移除纯文本编辑器文件与导出、还原转换函数可见性、输出适配器参数与测试，并更新 roadmap 状态。

## 验证

1. `cargo test`：主库 77 项、`plain_editor` 8 项、其余集成测试与文档测试全部通过。
2. `cargo check --all-targets --no-default-features --features "wgpu,charsets"`：关闭 `editing` 时通过。
3. `cargo test --no-default-features --features "editing" --test plain_editor`：只启用 `editing` 时通过。
4. `git diff --check`：通过。

# 2026-12-20 huozi 编辑能力阶段 2：富文本文档模型与投影

> 状态：已完成
>
> 分类：feat
>
> 关联设计：[文本编辑与光标能力 roadmap](../roadmap/text-editing.md)、
> [任务清单](../roadmap/text-editing-tasks.md)

## 目标

完成 roadmap 阶段 2：定义扁平富文本文档模型与范围编辑操作，从标签解析结果生成模型，并把模型投影为
tiqian 布局输入，验证投影与现有解析布局等价。

## 设计

| 文件 | 改动 |
| --- | --- |
| `src/editing/rich_document.rs` | 新增 `RichDocument`、`RichParagraph`、`RichStyleRun`、`RichSpan`、`RichInlineObject`；实现 `from_parsed_text`、范围替换、段落拆分与合并 |
| `src/editing/rich_projection.rs` | 新增段落投影：按范围嵌套重建 scope 栈，按 style run 切分文字，处理行内对象与非法交叉范围退化 |
| `src/editing/mod.rs` | 导出富文本文档模型类型 |
| `src/layout/tiqian_input.rs` | 抽出共享的 `with_inline_scope` 与 `tiqian_text_style_override`，结构化解析输入与扁平投影复用同一 scope 语义；连续性身份从 `LoweringState` 拆出 |
| `src/parser/text_style.rs`、`src/parser/parsed_text.rs` | 为文字样式、范围语义与段落样式覆盖补充 `PartialEq`，用于样式与范围等价比较 |
| `tests/rich_document.rs` | 新增 6 项公开模型测试 |

### 模型与范围变换

- 段落保存显示文本、段落样式覆盖、非重叠 `style_runs`、独立 `spans` 与行内对象；所有范围使用 tiqian
  `ScalarOffset` / `TextRange`。
- `from_parsed_text` 按遍历顺序展开文本、对象与 scope；scope 的 `order` 在文档内递增，跨拆分后保持
  同一身份，便于合并段落时恢复被拆开的同一范围。
- `RichParagraph::replace_range` 统一执行文本替换与范围映射：
  - 折叠插入继承前一字符的样式与范围；段落开头继承后一字符；空段落使用基础样式；
  - 非折叠替换继承选区起点字符的样式与范围；
  - 相邻且样式相同的 run 合并，空范围清理；
  - 注解仅在范围被删空时消失，不因内容修改主动删除；
  - 与替换范围相交的行内对象整体删除；折叠插入落在对象内部时移动到对象末尾。
- `RichParagraph::split_at` 拆分文本、样式、范围与对象；跨拆分点的范围在两侧保留同一 `order` 片段；
  右段继承当前段落的 `ParagraphStyleOverride`。`RichParagraph::append` 拼接后续段落，保留当前段落
  样式覆盖，合并相邻同样式 run 并恢复同一 `order` 的范围片段。

### 投影

- `project_paragraph` 复用 `tiqian_input` 的 TextStyle、ParagraphStyle、paint 与 `with_inline_scope`
  转换，按范围包含关系构建 span 树并递归打开 builder scope。
- 文字按 style run 边界、行内对象范围与 scope 边界切分为连续区块，样式与 paint 通过
  `with_text_style` / `with_paints` 写入。
- 空样式区间退回 `RichParagraph` 所属文档的 `initial_text_style`，并应用其 paint。
- 交叉范围按静默退化原则忽略并记录 `warn`；超出文本长度的范围在投影时裁剪。
- 投影产出的 `HuoziTiqianInput` 不携带来源映射。

## 兼容性

- 新增公开类型 `RichDocument`、`RichParagraph`、`RichStyleRun`、`RichSpan`、`RichInlineObject` 及
  对应方法；现有布局入口与输出不变。
- `tiqian_input` 的 scope 转换抽成共享函数，解析输入与投影共用同一语义；现有布局测试全部通过。
- parser 类型新增 `PartialEq` 派生，不改变解析与布局行为。
- 回滚方式：移除富文本模型与投影模块、还原 `tiqian_input` 共享抽取与 parser 派生、移除新增测试并更新
  roadmap 状态。

## 验证

1. `cargo test`：主库 79 项（含 2 项投影单元测试）、`rich_document` 6 项、`plain_editor` 8 项、其余
   集成测试与文档测试全部通过。
2. 投影单元测试：带背景、下划线、删除线、ruby、bopomofo、四种装饰、链接、技术文本、行内代码、
   `noAutoSpace`、行内盒与行内对象的多段样张逐段比较 `LayoutResult` 尺寸、行、cluster、glyph run、
   空行几何与输出适配结果；交叉范围退化用例通过。
3. `cargo check --all-targets`：通过。
4. `git diff --check`：通过。

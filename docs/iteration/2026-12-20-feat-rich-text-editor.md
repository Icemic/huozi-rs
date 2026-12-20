# 2026-12-20 huozi 编辑能力阶段 3：富文本编辑核心（单段）

> 状态：已完成
>
> 分类：feat
>
> 关联设计：[文本编辑与光标能力 roadmap](../roadmap/text-editing.md)、
> [任务清单](../roadmap/text-editing-tasks.md)

## 目标

完成 roadmap 阶段 3：在扁平富文本模型之上建立段落布局缓存、tiqian 光标/选区接入、文本与对象编辑、
IME preedit overlay 与只读编辑视图，并保持现有布局入口与输出不变。

## 设计

| 文件 | 改动 |
| --- | --- |
| `src/editing/rich_editor.rs` | 新增 `RichTextEditor`、`RichEditorLayout`、段落布局缓存、选区交互、编辑命令、IME overlay 与几何视图 |
| `src/editing/mod.rs` | 导出 `RichTextEditor` 与 `RichEditorLayout` |
| `src/editing/rich_projection.rs` | 移除阶段 2 的占位 `allow(dead_code)`，由编辑器接入投影 |
| `tests/rich_editor.rs` | 新增 7 项富文本编辑器集成测试 |
| tiqian `src/editing/editor.rs` | `Generation` 新增公开 `bump` 入口，供上层编辑器复用状态变化代号 |

### 布局缓存与刷新

- 每个段落缓存 `LayoutResult`、`LayoutInteractionIndex`、高度、宽度、脏标记与刷新次数。
- 文本、范围或段落样式变化只标记当前活动段落待更新；布局样式变化标记全部段落待更新。
- `refresh_layout` 只重排脏段落；`Generation` 在内容、布局或选区变化时递增。
- 编辑器内部按无限高度布局段落，`box_height` 仅留给后续渲染阶段做可见行裁剪。

### 选区与编辑

- 当前活动段落直接复用 tiqian `Cursor` / `Selection` / `LayoutInteractionIndex`：
  - 左右/按词/上下/行首尾/硬换行首尾/文档首尾移动与对应 Shift 扩展；
  - 点击/拖拽/双击选词/三击选行/Shift 点击与选区几何；
  - 显式换行选区占位沿用 tiqian 底层实现。
- 插入、替换与删除通过 `RichParagraph::replace_range` 写入模型，自动继承样式与范围语义并刷新投影。
- 删除、退格、按词删除使用当前布局交互索引的原子单元边界与词移动算法，行内对象整体删除。
- `RichEditorLayout` 提供布局结果、交互索引、选区/光标几何、IME 候选区、复制文本与原始文本视图；
  `selected_text_for_copy` 复用 tiqian 复制投影，包含 ruby 注文与对象替代文本。

### IME overlay

- 组合期间文档模型保持不变，在投影副本上通过 `replace_range` 临时插入 preedit 文本并继承插入位置样式。
- 投影结果额外加入组合范围下划线 layer 与组合端点 source boundary；`RichEditorLayout` 暴露组合区间。
- 组合期间禁用手动编辑、光标移动与指针选择；`cursor = None` 隐藏光标。
- 取消恢复组合前选区并移除 overlay；提交通过普通范围替换写入文档并折叠光标到提交文本末尾。
- `Generation` 在组合开始/更新/取消/提交与选区变化时更新。

## 兼容性

- 新增公开类型 `RichTextEditor`、`RichEditorLayout`；现有布局入口、输出与纯文本编辑器行为不变。
- tiqian `Generation` 新增公开 `bump` 方法，不改变既有递增语义。
- 回滚方式：移除富文本编辑器与视图、还原投影模块可见性、移除测试并更新 roadmap 状态；tiqian 移除
  `Generation::bump` 新增方法。

## 验证

1. `cargo test`：主库 80 项（含 1 项脏段落刷新测试）、`rich_editor` 7 项、`rich_document` 6 项、
   `plain_editor` 8 项及其余集成与文档测试全部通过。
2. tiqian `cargo test --all-targets`：全部通过，`tiqian-tests` 集成测试 1418 项。
3. 关闭 `editing` 与只启用 `editing` 的构建/测试矩阵通过。
4. `git diff --check`：通过。

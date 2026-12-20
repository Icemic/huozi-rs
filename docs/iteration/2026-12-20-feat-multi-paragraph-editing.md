# 2026-12-20 huozi 编辑能力阶段 4：多段文档编辑与渲染

> 状态：已完成
>
> 分类：feat
>
> 关联设计：[文本编辑与光标能力 roadmap](../roadmap/text-editing.md)、
> [任务清单](../roadmap/text-editing-tasks.md)

## 目标

完成 roadmap 阶段 4：建立文档级 scalar 坐标与跨段落选区，支持跨段移动、选择、复制与删除、段落拆分
合并、增量位置刷新和基于缓存的文档级渲染输出。

## 设计

| 文件 | 改动 |
| --- | --- |
| `src/editing/rich_selection.rs` | 新增 `DocumentCursor`、`DocumentSelection`、`DocumentSelectionGranularity` 与段落偏移映射 `DocumentOffsets` |
| `src/editing/rich_editor.rs` | 将富文本编辑器扩展为文档级选区与多段操作；实现跨段复制/删除、拆段合段、增量 y/row 偏移、段落分隔符几何与缓存渲染 |
| `src/editing/mod.rs` | 导出文档光标与选区类型 |
| `tests/rich_document_editor.rs` | 新增 9 项多段编辑与渲染集成测试 |

### 文档坐标与选区

- 文档坐标由各段显示文本与段落之间的虚拟分隔符（1 个 scalar）组成；
- `DocumentOffsets` 保存每段起点、长度与文档总长，段落长度变化时增量更新长度并重建起点表，支持
  文档 offset 与（段落下标，段内 offset）双向映射；
- `DocumentCursor` 保存文档 offset 与 `Affinity`；
- `DocumentSelection` 保存 anchor/focus、粒度（Cluster / Word / Line）、Word/Line 锚点范围与 `h_pos`；
- 单段内移动、扩展、点击、选词与选行复用 tiqian `Cursor` / `Selection` / `LayoutInteractionIndex`；
  跨段左右/按词移动在相邻段落边界间衔接，上下移动按段落缓存坐标定位目标行并保持 `h_pos`。

### 多段操作

- 指针命中按段落 `y_offset` 与高度定位目标段落，支持跨段点击、拖拽、双击选词、三击选行与 Shift 点击。
- 跨段复制按段调用 tiqian 复制投影并以 `\n` 连接结果，保留 ruby 注文与对象替代文本。
- 文档范围替换统一由 `replace_document_range_in` 处理：
  - 段内替换沿用 `RichParagraph::replace_range` 的样式与范围继承；
  - 跨段替换保留首段前缀、插入文本与末段后缀，删除中间段落，保留首段 `ParagraphStyleOverride`；
  - 段首 Backspace 与段尾 Delete 删除段落分隔符并合并相邻段落。
- `insert_paragraph_break` 拆分当前段落并插入新段，右段继承左段 `ParagraphStyleOverride`，跨拆分点的
  范围在两侧保留同一身份片段。
- 选区几何由各段 `selection_boxes` 加上段落 `y_offset` 组成；段落分隔符被选中时按解析字体高度的
  `0.25` 倍宽度在上一段末行末尾或空段行盒合成占位，并与同线相邻矩形合并；空段光标与占位复用
  tiqian 空行几何。

### 增量刷新与渲染

- 文本编辑只标记受影响段落待更新；布局样式变化标记全部段落待更新；
- `refresh_layout` 只重排脏段落，随后按缓存高度与视觉行数重新计算全部段落的 `y_offset` /
  `row_offset`，不重排未变段落；
- 内部编辑布局忽略 `box_height`，被视口裁掉的行仍可定位与编辑；
- `RichEditorLayout::render` 按文档顺序遍历缓存布局，通过输出适配器生成带文档级 `row`/`col`、
  `y` 偏移与可见行裁剪的 `RichTextLayoutOutput`，复用 `build_layout_output` 组装结果；空段落按缓存
  行高占位；只有渲染路径访问图集与 SDF 顶点；
- IME 组合单段时使用局部 overlay 段落并维护有效段落长度；跨段组合使用临时 overlay 文档，取消恢复
  原文档与选区，提交通过文档范围替换写入。

## 兼容性

- 新增公开类型 `DocumentCursor`、`DocumentSelection`、`DocumentSelectionGranularity`；
- `RichTextEditor::selection` 返回文档级选区，`move_to_offset`、`select_range` 等方法使用文档坐标；
- `RichEditorLayout` 新增按段落的布局/几何访问与 `render`；原有活动段落几何方法保留；
- 既有 `layout_*` 入口、纯文本 `PlainEditor` 与布局输出不受影响；
- 回滚方式：移除文档级选区与偏移映射、恢复单段编辑器实现与视图、移除新增测试并更新 roadmap 状态。

## 验证

1. `cargo test`：主库 80 项、`rich_document_editor` 9 项、`rich_editor` 7 项、`rich_document` 6 项、
   `plain_editor` 8 项及其余集成与文档测试全部通过。
2. 渲染等价：多段含空段、样式/范围/对象样张的 `render` 输出与 `Huozi::layout_parse` 在完整高度与
   `box_height` 裁剪两种情况下逐项一致。
3. 图集访问：布局刷新、选区几何、光标几何与候选区查询不改变 `image_version`，只有 `render` 后变化。
4. 关闭 `editing` 与只启用 `editing` 的构建/测试通过；`git diff --check` 通过。

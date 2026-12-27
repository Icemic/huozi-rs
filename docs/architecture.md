# 活字架构

本文档描述当前 `huozi` crate 的实现与对外边界。

**最后更新**：2026-12-20 ｜ **状态**：持续维护文档，随功能迭代同步更新

## 项目定位

活字是一个面向游戏富文本的 Rust CJK 文字排印与 SDF 字形渲染核心。调用方提供内存中的有序字体字节，以及带可选来源标识的普通文本或富文本；活字完成：

1. 富文本标签解析、样式展开和来源范围记录。
2. 字体选择、OpenType shaping、简体中文横排段落布局。
3. glyph 轮廓栅格化、SDF 生成和纹理图集缓存。
4. 从同一套 SDF 模板生成背景、线条与装饰的图形顶点。
5. 与渲染器无关的绘制元素序列、顶点、来源映射和交互区域输出。

活字不负责创建窗口、管理 GPU 设备或提交 draw call。用户需要自行创建渲染表面、上传纹理，并按输出中的顶点自行绘制。`examples/render` 是 WGPU 渲染接入示例，不属于库的运行时依赖。输出序列按逐字显示顺序排列，且每个元素都自带顶点，因此游戏只需要按进度取前缀、按绘制层拼一遍就能实现打字机效果。

当前段落布局能力以简体中文横排及相关 LTR 文本为目标。竖排、完整 bidi/RTL、分页、多栏和交互查询不属于当前公开能力。

## 技术栈

| 范围                 | 当前实现                                                         |
| -------------------- | ---------------------------------------------------------------- |
| 语言与构建           | Rust Edition 2024，crate 名为 `huozi`                            |
| 段落布局             | `tiqian` 的 `ParagraphLayoutEngine`                              |
| 字体解析、度量与轮廓 | `skrifa`；可选 `wuff` 解码 WOFF 与 WOFF2                         |
| OpenType shaping     | `harfrust`                                                       |
| 轮廓栅格化           | `ab_glyph_rasterizer`                                            |
| 富文本标签解析       | 手写 Unicode scalar scanner 与显式 frame 栈恢复                  |
| SDF 缓存             | `lru` 与 CPU 距离变换                                            |
| 颜色与数据序列化     | `csscolorparser`、`serde`                                        |
| 顶点二进制布局       | `bytemuck`                                                       |
| GPU 示例             | 可选的 `wgpu` feature；示例还使用 `winit`、`egui` 与 `egui-wgpu` |

默认 feature 为 `wgpu`、`charsets` 和 `editing`。段落布局、字体后端、SDF 图集和顶点输出始终可用；`wgpu` 只为 `Vertex::desc()` 等 GPU 接口提供类型支持，`charsets` 控制预定义字符集模块，`editing` 转发到 tiqian 的 editing feature 并提供编辑能力入口。非默认 `woff` feature 使用 `wuff` 将 WOFF 和 WOFF2 解码为现有字体管线使用的 OpenType 字节。

## 分层架构

```mermaid
flowchart TD
    A[用户输入\nVec Segment 或 TextSpan] --> B[富文本层\nparser]
    B --> C[结构化文本\nParsedText / TextSpan]
    C --> D[输入适配\nHuoziTiqianInputAdapter]
    D --> E[tiqian LayoutInput]
    F[有序 FontSource] --> G[字体层\nHuoziFontManager]
    G --> H[HarfRust shaping\nSkRifa metrics / outline]
    E --> I[tiqian\nParagraphLayoutEngine]
    H --> I
    I --> J[LayoutResult]
    J --> K[输出适配\nHuoziTiqianOutputAdapter]
    K --> L[SDF 图集\nFontFaceId + glyph_id]
    L --> M[UnitVertices]
    K --> S[形状模板与图形顶点\nsrc/shape]
    L --> S
    S --> M
    K --> N[SegmentGlyphSpan]
    K --> Q[Interaction]
    M --> O[用户渲染器]
    N --> O
    Q --> O
    L --> P[TextureAtlas pixels]
    P --> O
```

### 1. 对外入口与生命周期层

相关文件：`src/lib.rs`、`src/huozi.rs`、`src/layout.rs`。

`Huozi` 是单个排版与图集状态实例。它持有字体目录、可复用的 tiqian 段落引擎、一个 SDF `TextureAtlas`、glyph LRU 缓存和图集网格占用状态。

创建实例时，`Huozi::new(font_sources)` 按输入顺序读取字体。单个无效字体来源会被记录并跳过；没有任何可用 face 时返回 `HuoziError::NoValidFontFaces`。字体目录在此时读取 family、weight、normal/italic/oblique style 和标准可变轴元数据。`FontSource` 可选声明 `FontSourceKind::Cjk` 或 `FontSourceKind::Western`；未声明的来源保留通用 fallback 用途。未指定字体族或请求的字体族均未注册时，字体来源顺序是基础 family fallback 优先级；需要改变该顺序时应新建 `Huozi`，以同时重建字体目录和 SDF 图集。

`Huozi` 实现 `Send + Sync`，可安全跨线程转移或置于外部同步容器。布局和 atlas 查询仍需要可变借用；一次布局可能生成新的 SDF 条目、淘汰旧条目并修改 atlas 像素，因此同一实例的实际并发访问需要由调用方串行化。渲染器应在 `image_version()` 变化后重新上传纹理内容。

### 2. 富文本输入层

相关文件：`src/parser.rs`、`src/parser/`。

富文本输入按三个维度建模：

| 类型       | 职责                                                            |
| ---------- | --------------------------------------------------------------- |
| `Segment`  | 调用方的原始文本分片，包含可选 `SegmentId` 与 `Cow<str>` 内容。 |
| `Element`  | 标签解析结果，表示原始文本或带标签、参数及子元素的块。          |
| `ParsedText` | 标签 parser 的结构化结果，顺序持有逻辑段落。                  |
| `ParsedParagraph` | 一个逻辑段落的行内节点和段落样式覆盖。                         |
| `InlineNode` | 文本叶子、富文本范围或行内对象。                               |
| `TextSpan` | 直接布局 API 使用的手工文本结构，顺序持有多个 `TextRun`。     |
| `TextRun`  | 同一份生效样式的一段显示文本，附带原始输入中的 `SourceRange`。  |

默认标签形式为 `[tag]...[/tag]`，支持旧单值、命名属性和自闭合标签。手写 Unicode scalar scanner 负责标签头、属性和引号值；显式 frame 栈负责嵌套、未闭合标签和错误恢复。也可通过带 const 泛型符号的入口使用其他开闭符号。双开闭符号用于输出字面量标签符号，例如 `[[` 输出 `[`。

`SourceRange` 以 Unicode scalar value 为单位，使用半开范围 `[start, end)` 指向单个原始 `Segment.content`。它可以包含标签和转义符号的位置，不等同于 tiqian 拼接后显示文本的范围。

`TextStyle` 表示 run 级字体族、字号、locale、字重、斜体、`fontSynthesis`、基线偏移、附着方式、填充色、描边和阴影。`fontSynthesis` 的 `none`、`weight`、`style`、`all` 分别禁止全部合成、仅允许仿粗、仅允许仿斜、允许两者，默认 `all`。`InlineScopeKind` 保存背景、线条、注音、装饰、链接、技术文本、行内代码、自动间距和行内盒等范围语义。配置结构体的字段名使用 camelCase，枚举取值使用 kebab-case（例如 `preserve-breaks`、`vertical-rl`）；标签属性与 serde 表示共用同一套写法：纯 unit 枚举通过 `src/de_str.rs` 的 `EnumAccess` 桥接复用 `Deserialize` 实现 `FromStr`，带 payload 或非枚举表示的配置仍手写解析。

`LayoutStyle` 表示整个布局调用的宽高约束、相对基础字号的行高倍率、首行缩进（固定字数或 `Auto` 自适应策略）、整段缩进、段落 `align`、书写方向 `writingMode`、空白模式 `whiteSpace`、换行控制 `textWrap`、Tab stop `tabSize`、行长量化 `lineLengthGrid`、注音行高策略 `rubyLineHeightMode`、行内对象净空 `inlineObjectMinimumClearance` 和着重号净空 `emphasisDotGap`；`ParagraphStyleOverride` 保存 `[br /]` 对后续段落的同组覆盖字段。两者覆盖 Tiqian `ParagraphStyle` 的全部字段，其中 `writingMode` 仅透传，当前布局不消费。

静态布局还可设置 `LayoutStyle.max_lines: Option<u32>`、`inline_ellipsis` 和 `block_ellipsis`。三者默认均为 `None`，即不限行、两种标记都关闭。`layout::Ellipsis` 包含纯文本 `text` 和以布局像素计的 `offset`。serde 接受字符串或对象，写出对象；例如 `"inlineEllipsis": "…"` 与 `"inlineEllipsis": {"text":"…","offset":0}` 等效。空字符串仍会截断。

`[br /]` 不重置文档行数和高度。`ParagraphStyleOverride` 用 `Option<Option<Ellipsis>>` 分别记录两种标记。解析时先继承上一段，外层 `None` 使用文档默认值，`Some(None)` 显式关闭，`Some(Some(marker))` 覆盖文字和偏移。属性名和示例见[段落标签](parser.md#位置标签和段落)。

### 3. 字体、fallback 与 shaping 层

相关文件：`src/font_backend.rs`。

调用方通过 `FontSource` 提供字体文件字节和可选别名。字体目录会识别单字体文件与字体集合；启用 `woff` feature 时还会按文件签名解码 WOFF 与 WOFF2。字体目录按以下顺序注册候选 face：

1. `Vec<FontSource>` 的输入顺序。
2. 同一字体集合中的 `collection_index` 升序。

内部 `HuoziFontManager` 是唯一的生产字体入口。它同时实现 tiqian 的 `FontBackend` 与 `ReplayableFontCatalog`，并管理字体度量、glyph ink bounds、轮廓查询和 SDF 所需的字体身份。family 名称来自字体的 typographic family、family、兼容 family 和调用方提供的 alias，匹配时去除首尾空白并忽略 ASCII 大小写。

对 tiqian 发出的一个 shaping 请求，字体后端先按请求的 family 顺序构造候选域；没有 family 命中时按注册 family 顺序退化。`CjkText` 与 `CjkPunctuation` 会在该域内优先尝试 `FontSourceKind::Cjk`，`LatinText` 会优先尝试 `FontSourceKind::Western`；`Symbol`、`Emoji` 与 `Unknown` 保持基础顺序。显式 `[font]` 列表只定义候选域，角色优先级不会选择列表外的 family。每个候选部分内先按 normal、italic、oblique 的请求顺序选择 style 档，再按 CSS Fonts weight 规则排列 face。字体后端依次对候选完整执行 HarfRust shaping，第一个不含 glyph id `0` 的候选被选中；所有候选均缺字时，保留第一个候选的 shaping 结果和 `.notdef` glyph。

variable font 会根据文字样式设置 `wght`，斜体请求优先设置 `ital=1`，没有 `ital` 时设置 `slnt=-14`，所有值均限制在字体声明的轴范围内。真实静态 face 与实际生效的标准轴始终优先；仍无法满足请求时，`fontSynthesis` 可为字重请求 `>= 600` 生成固定单侧 `1/60em` 仿粗，为斜体请求生成 `14°` 右倾仿斜。HarfRust 始终只使用物理 face 与真实 variation；合成参数仅写入最终 `FontFaceId`，不增加 shaping attempt，也不伪装为 OpenType axis。每个输出 glyph 都携带包含 variation 与实际 synthesis 的 `FontFaceId`；SkRifa metrics、glyph bounds、轮廓回放和 SDF 图集使用同一实例。仿斜通过同一个 `ShearingPen` 同时变换 raster outline 与 ink bounds；仿粗在每侧扩张 `1/60em × 字号` 的 ink bounds，横向与纵向尺寸总计各增加 `1/30em × 字号`，保持 advance、baseline 与纵向 metrics 不变。每个字体 face 的 HarfRust `ShaperData` 在字体目录初始化时创建并复用，variation-specific `ShaperInstance` 按请求构造。字体后端还持有 1024 项的未缩放 glyph ink bounds LRU，key 包含字体实例和 glyph id；排版时按字号缩放，连续加入新字符时旧 bounds 会被淘汰，缓存内存保持固定上界。`ReplayableFontCatalog` 按物理资源与 collection member 回查 descriptor，不为 variation 或 synthesis 复制 descriptor。库当前不向调用方开放任意字体轴配置。

### 4. 段落输入与布局层

相关文件：`src/layout.rs`、`src/layout/tiqian_input.rs`。

`HuoziTiqianInputAdapter` 具有两个单段入口：直接 `TextSpan` / `TextRun` 布局入口，以及 `ParsedParagraph` 输入入口。两者都会写入一个 tiqian 段落：

- 将显示文本顺序拼接为 `LayoutInput`；
- 将每个 run 的完整局部文字样式写入 tiqian 文字样式覆盖；
- 将填充、描边、阴影写入 tiqian `RichTextPaint`；
- 将背景、线条、注音、装饰、链接、技术文本、行内代码、自动间距、行内盒和对象写入对应的 Tiqian builder scope；
- 合并 `LayoutStyle` 与段落覆盖，得到 tiqian 的基础段落样式。静态入口在 `static_paragraph_builder` 中另加行内和块省略标记，传入宽度、剩余高度和剩余行数。单段行数上限不超过 `i32::MAX`；
- 同时建立私有 `HuoziSourceMap`，关联显示文本 scalar range 与原始 `SourceRange`。

tiqian 是段落几何的唯一来源。它负责字体请求时机、shaping 结果消费、CLREQ 标点规则、断行、行调整和最终 placement。Huozi 不维护另一套字符 advance、标点压缩、悬挂标点、断行或两端对齐规则。`LayoutStyle.align` 的 `Start`、`Center`、`End` 映射为 Tiqian `LastLineAlignment`；段落结束行居中或靠末端，自动换行行继续使用 Tiqian 的既有正文行调整。`box_width` 未指定时，`Center` 与 `End` 退化为 `Start`，避免非有限位置。

`layout_parse` 与 `layout_parse_with` 逐段调用这个适配器：每段建立自己的 tiqian 段落，段落之间的纵向坐标与视觉行号由 `DocumentBuilder` 累加。此外，输入适配在每个输入 Segment 的显示范围端点处声明 tiqian source boundary，使 cluster 不跨 Segment，每个绘制元素至多属于一个 `SegmentId`；同时把富文本范围的身份写进 tiqian 层身份，供输出侧把同一个 range 的片段归为一组。

两个编辑器只使用基础段落样式，不应用静态行数限制和标记。`RichDocument` 保留段落覆盖，`to_markup()` 可写回 `[br]` 省略属性。编辑器继续按全文计算光标和选区，`box_height` 仅在渲染时裁剪。

### 5. SDF 图集层

相关文件：`src/huozi.rs`、`src/glyph_rasterizer.rs`、`src/sdf.rs`、`src/constant.rs`。

SDF 图集以完整 `FontFaceId + glyph_id` 标识 glyph；normal、仿粗、仿斜与组合实例可分别缓存。缓存未命中时，活字从同一最终字体实例读取轮廓，栅格化为 alpha bitmap，再生成带 buffer 的 SDF。正常 glyph 使用固定 `96 px` 基准栅格；输出 quad 按实际文字字号缩放。

`TextureAtlas` 是一个 `2048 × 2048` 的 RGBA 像素缓冲。四个颜色通道分别作为独立 page 使用。图集按 `128 × 128` 网格分配，glyph 可以占用多行、多列连续网格，以容纳连字或其他延展 glyph。缓存满时按 LRU 淘汰旧 glyph，清理其矩形区域后复用空间。

每次 atlas 像素发生实际变化时，`image_version` 递增。对已缓存 glyph 的重复查询不会改变版本。顶点重放借用本次命中或写入的图集项。回退时提升同一字体的实际缺字图块，若图块已被淘汰则重新生成。`get_glyph_by_id` 直接返回借自 `Huozi` 的 `&Glyph`。如需在下一次查询后继续使用字形数据，请先复制所需字段或克隆字形。

图集同时承载字形与非文字图形。图形模板由活字内部按需生成：圆角矩形（按整数半径）、圆点、线带、波浪周期与示亡号边框各一份，用到哪个生成哪个，在实例存续期间常驻、不参与 LRU 淘汰；空间不足时照常淘汰字形。模板的基准尺寸、过采样倍率与距离裕量都是内部数值决策，不对外暴露。

SDF 只处理单通道轮廓。彩色 glyph、缺少可用轮廓的 glyph 或轮廓栅格化失败时，图集会记录警告，并使用同一 face 的 glyph id `0` 作为 SDF 降级结果。该机制不渲染字体原生的彩色图层。

### 6. 布局结果与渲染输出层

相关文件：`src/layout/tiqian_output.rs`、`src/glyph_vertices.rs`、`src/layout/vertex.rs`、`src/layout/glyph_span.rs`。

`HuoziTiqianOutputAdapter` 只为可见行中的簇登记正文 glyph，保留各 run 内和跨 run 的原始顺序。链接和对象的交互区域直接取自可见定位簇。只有图形、装饰、注音或行内对象需要额外建立按文本范围查询位置的索引。

适配器消费 tiqian 的最终 cluster、glyph run 和行信息：

1. 取最终 `draw_x`、baseline、glyph offset 和选定 `FontFaceId`。
2. 查询或生成对应的 glyph-id SDF 图集项。
3. 结合 glyph bitmap bounds 生成 SDF quad。
4. 将 tiqian 保留的 fill、stroke、shadow paint 写为顶点层。
5. 按 positioned cluster 分配 `row`、`col`；同一 cluster 的多个 glyph 和行尾连字符共用同一组编号。
6. 按来源映射恢复 `SegmentId`，生成连续的 `SegmentGlyphSpan`。
7. 静态布局保留提椠筛选后的行，编辑器按视口高度筛选完整行。重放行尾连字符、省略标记、拼音与注音符号。
8. 转写 tiqian 的逐 cluster 富文本几何：背景、下划线、删除线、示亡号、专名号、书名号与着重号。背景、下划线或删除线存在时，使用正文的整段定位簇调用一次 `rich_text_layer_cluster_segments_from_clusters`，背景与线条共用查询结果。
9. 把同一个 authored range 的图形片段交给 `src/shape` 定形与切段，使每个片段自带顶点。
10. 从 tiqian 的链接语义和行内对象生成 `Interaction` 与 `InteractionArea`，并输出对象自身的 `InlineObject` 结果。
11. 把全部结果排成逐字显示顺序（见下）。静态文档直接接管首批绘制元素及其来源数组，之后按段追加。交互数组独立接管，允许交互从后续段落开始。

`UnitVertices` 是具名 enum，一条平铺序列同时表达文字、背景、线条、装饰与行内对象：

| 变体 | 内容 |
| --- | --- |
| `Text` | fill、可选 stroke 与 shadow 的 SDF 四边形、占位矩形、缩放比与文字角色。 |
| `Background` | 一个排版单元的背景片段：矩形、四角半径与三层顶点。 |
| `Line` | 下划线与删除线的片段：横向区间、中心线、线宽、pattern 与三层顶点。 |
| `Decoration` | 着重号的圆点锚点与直径，或示亡号、专名号、书名号的矩形与开口标记，以及三层顶点。 |
| `InlineObject` | 行内对象的矩形、调用方资源键与替代文本（没有顶点，由调用方按自己的资源绘制）。 |

非文字变体的顶点放在 `ShapeVertices`（`shadow`、`stroke`、`fill` 三个 `Vec<Vertex>`）。每 4 个连续顶点构成一个四边形，顺序为左上、左下、右下、右上，按 `[0, 1, 2, 0, 2, 3]` 展开即可。

一个 authored range 跨多个排版单元时，活字先在整段上定形，再按各单元的范围切成段：相邻片段在上一段的右边界处切开，接缝两侧正好衔接；整段的首尾不设边界，因此圆角、描边、阴影与端帽都不会被切掉。每段自带顶点，拼起来就是完整图形，逐字推进时图形跟着长。着重号按字符独立成形，不参与合并。

文字变体的绘制顺序是：

```text
shadow → stroke → fill
```

`Vertex` 包含位置、UV、atlas page、SDF 阈值与过渡参数、RGBA 颜色。渲染器根据 `page` 从 atlas 的 R/G/B/A 通道取样。仿粗后的 fill 轮廓是 text paint 的基准：stroke 从该轮廓继续按用户宽度外扩，shadow 从 fill 与 stroke 的外缘继续按用户扩张半径外扩；用户设置的描边宽度、阴影扩张、偏移和 `blur` 仍按各自逻辑像素参数转换。fragment shader 负责 SDF coverage、抗锯齿和阴影平滑。

### 输出顺序与逐字显示

`glyphs` 按**逐字显示顺序**排列，库保证该顺序：`(row, col)` 为主序，同一排版单元内按绘制层排列（背景、正文文字、线条与装饰、注音、行内对象）。因此调用方取 `glyphs[..end]` 就是“打印到第 `end` 个元素”的完整可见状态，不需要自己重排。

每个元素自带顶点，但数组顺序是逐字顺序，与绘制层顺序不同，因此提交前需要按固定绘制层拼一遍：背景的阴影、描边、填充，文字的阴影、描边、填充，然后是装饰与对象。这一步是纯顶点搬运，不涉及图集与模板。

文字角色 `TextRole` 区分正文、合成行尾标记、拼音注音与注音符号，共用同一个 SDF 图集与 shader。注音和标记直接重放提椠已经定位的字形。

### 行尾标记

适配器逐行读取 `ellipsis_glyphs()`，按字形的字体实例与编号查询图集。提椠已计入字号、基线偏移、字间距与对齐，活字只补上段落在文档中的纵向偏移。没有正文簇时仍能重放标记。独立空段的标记位于 `layout.empty_line`，此时用空行盒的缩进加视觉宽度计宽，沿用普通段落的容器宽度上限。

`style_source` 指向最后保留的正文样式，决定填充、描边和阴影。没有来源时采用段落默认文字样式。背景、下划线和删除线沿用提椠延伸后的片段。链接、对象、注音和着重号只关联可见正文，标记没有交互区域。

合成标记的所有字形都使用 `TextRole::Ellipsis`，即使跨字体也共用行尾单独一列。只有标记时列号为 0。逐字显示时按 `(row, col)` 一次取出整枚标记。标记字形没有 `SegmentId`，同一来源在标记两侧分别生成 `SegmentGlyphSpan`。原文中的「……」仍是 `TextRole::Body`。

### 多段文档

`layout_parse` 和 `layout_parse_with` 按段落顺序排版。整份文档共用 `max_lines` 与 `box_height`，每段传入剩余行数和高度。`DocumentBuilder` 把段落坐标平移到文档坐标，`row` 从 0 连续计数。遇到首个无法完整显示的行时停止向后取行，后面的短段即使能放下也不再显示。仅行内截短时仍可继续显示后段。

行底边等于剩余高度算完整。开启块省略时，最后一个完整行承载本段的块标记，没有完整行就不画标记。关闭块省略时保留顶部在视口内的相交行，字形、基线和行盒沿用原坐标。此时静态输出的 `height` 可大于 `box_height`，调用方按视口裁剪像素和命中。例如三行各 48px、视口高 120px，关闭块省略时输出高 144px，开启时只输出前两行，第二行尝试块标记。行数上限始终有效。

跨段标记取决于最后一个完整行所在段的配置。提椠用 `layout.has_hidden_lines` 报告本段未完整显示的行，活字用 `BlockContinuation` 告知提椠后面是否还有段落：

1. 末段用 `None`，其余段首次布局传 `Following`。本段内部已有隐藏行，或后面还有段落且本段用完额度时，提椠直接尝试块标记。全文都能放下时无需标记。
2. 只有本段开启块省略、后面还有段落、尚有行数且余高有限并大于零时，暂存本段结果与来源表。下一段的输入扣除暂存段占用的行数和高度，连续样式身份也从暂存段之后开始。
3. 下一段首行完整放下时，提交暂存段并复用下一段结果。否则释放探测结果，取回暂存段原输入，以 `Hidden` 重排一次后结束。这样能按原文重新选择断点，替换先前的行内标记。每份文档最多额外重排一次，只有最终结果生成顶点、来源区间和交互区。

硬换行末尾的空行在普通行列表里。连续或末尾 `[br /]` 形成的独立空段按提椠的 `layout.empty_line` 计一行、一次高度。最后完整行为空行时，标记直接落在该行，遵循该段缩进和对齐。单段接口 `layout`、`layout_plain` 的空文本仍为零内容行。

### 7. 编辑层（`editing` feature）

相关文件：`src/editing/plain.rs`、`src/editing/rich_document.rs`、`src/editing/rich_projection.rs`、`src/editing/rich_selection.rs`、`src/editing/rich_editor.rs`、`src/editing/rich_style.rs`、`src/editing/markup.rs`、`src/editing/mod.rs`。

`PlainEditor` 包装 tiqian `PlainEditor`，持有 huozi `TextStyle`、`LayoutStyle` 与正文 paint。编辑器不拥有 `Huozi`；需要布局或几何的交互方法接收 `&mut Huozi`，通过内部段落引擎按需刷新布局，连续移动与几何查询复用 tiqian 的缓存布局与交互索引。`TextStyle`、`LayoutStyle` 到 tiqian 文字/段落样式的转换复用 `src/layout/tiqian_input.rs` 的现有函数，宽度来自 `LayoutStyle.box_width`。

`EditorLayout` 只读视图委托 tiqian 视图提供选区几何、光标几何、IME 候选区、复制文本与文本视图；`render` 通过 `HuoziTiqianOutputAdapter` 生成 `RichTextLayoutOutput`，使用 `TextStyle` 的填充、描边与阴影作为默认正文 paint，缺少来源映射时不输出来源 segment 映射。`LayoutStyle.box_height` 只在渲染时用于裁剪可见行，内部布局保留全部行供编辑查询。

富文本文档模型由 `RichDocument` / `RichParagraph` 组成：每段保存显示文本、段落样式覆盖、非重叠样式 run、独立范围语义与行内对象范围。`from_parsed_text` 将标签解析结果展开为扁平模型，`replace_range`、`split_at` 与 `append` 同步映射样式、范围与对象。内部投影把段落重建为嵌套 builder scope 与样式区块，并复用 `with_inline_scope` 等输入转换。

`RichDocument::to_markup` 将扁平模型规范序列化为默认 `[` `]` 标记文本：正文转义开闭符号，属性按需加引号并转义，颜色优先输出十六进制并在无法无损往返时使用 `color(srgb r g b / a)`，数字使用可往返的十进制格式。文字样式相对初始样式输出差量，`InlineCode` 的文字样式差量置于 `code` 外层包裹，`code` 标签自身只输出背景属性，正文相对 parser 的继承值补充冲突字段差量。序列化与布局投影共享范围树和文本游标。范围按包含关系与 `order` 重建嵌套树，输出全部范围语义与属性；交叉范围按投影策略忽略并记录 warn；行内对象输出 `[object ... /]`；段落之间输出 `[br ... /]` 与段落样式覆盖属性。

`rich_style` 模块在扁平模型上提供样式命令与选区状态查询：`update_text_style_range`、`clear_text_style_field_range`、`clear_text_style_range` 对选区按段落裁剪，在选区边界与 `InlineCode` 边界拆分 style run，按继承样式恢复并合并相邻同样式片段；`set_scope_range` 与 `remove_scope_range` 在边界处按需拆分 span 后添加或移除指定类别范围，新范围分配文档级 `order`，保持层状嵌套且不删除无关范围与行内对象；`clear_scope_range` 移除范围内全部范围语义并裁剪保留跨出选区的片段，`has_local_formatting` 判断目标范围是否存在局部文字样式或范围语义。折叠光标优先命中同类别最内层 span，其次命中局部样式 run 或最内层已有 span；普通未格式化文本与空段落返回无目标。选区边界切入对象替代文本时扩展到对象边界，添加 ruby/bopomofo 时跳过含对象的目标段，保持已有内容。`StyleState` 与 `StyleValueState<T>` 区分禁用、未激活、激活、混合与属性值状态；投影对稀疏 style run 使用当前范围继承样式填充未覆盖文字。

`RichTextEditor` 提供文档级富文本编辑：文档坐标由各段显示文本与一个虚拟段落分隔符组成，支持跨段移动、选择、复制与删除、段落拆分合并。每个段落缓存 `LayoutResult`、`LayoutInteractionIndex`、高度、宽度、`y_offset`、`row_offset` 与脏标记，编辑只重排受影响段落并按缓存高度重算后续段落位置。`DocumentSelection` 保存文档级 anchor/focus、粒度与 `h_pos`；单段操作复用 tiqian `Cursor` / `Selection` / `LayoutInteractionIndex`，跨段操作由编辑器组合。插入与删除经范围替换继承样式与范围；IME preedit 以投影副本 overlay、下划线 layer 与 source boundary 实现，不修改文档模型。`set_document` 用于替换文档并保留布局样式、约束选区；样式命令与状态查询委托文档层，只把实际修改的段落标记为待更新并刷新布局，命令与查询复用偏移表并二分定位目标段，无变化的样式命令保留文档代号和缓存，`clear_local_formatting` 同时清除局部文字样式与全部范围语义，`document_revision` 记录内容与样式修改供原始标记同步防止循环。`RichEditorLayout` 提供按段落的布局/几何访问、文档级选区与光标几何、IME 候选区、复制投影和基于缓存布局的 `render` 输出；只有 `render` 访问图集与 SDF 顶点。

桌面端执行 `cargo run --release --example render -- --ellipsis` 可查看[静态省略样张](../examples/render/ellipsis.rs)。八组样张直接调用 `layout_parse`，共用编辑示例的 SDF 图集与绘制管线。样张 06 用 `EllipsisPlacement.rect.right` 定位额外绘制的「展开」文字。样张 07、08 用相同的 90px 视口展示半行裁剪和块省略，WGPU 的裁剪矩形按窗口缩放比例换算成物理像素。

不传参数时，`examples/render` 提供富文本与纯文本两种编辑模式（`F1` 切换）：富文本模式使用 `RichTextEditor`，底部面板包含原始标记文本编辑区与工具栏，原始文本修改后解析更新预览，预览或工具栏修改后规范写回标记文本并用文档修改代号防止循环；工具栏覆盖文字样式、范围语义、装饰、注音、链接、行内盒与描边/阴影参数，按钮状态随选区变化，参数输入在选区或文档代号变化时回填统一属性值。纯文本模式使用 `PlainEditor`。示例负责把画布指针、键盘与 IME 事件映射到编辑器，通过 egui 平台输出统一设置画布与文本控件的 IME 状态。选区和光标使用前景层绘制，按光标位置调整滚动。

`RichDocument::to_markup` 的可表达范围沿用追加式标签语法。首段非默认段落覆盖无法写回，继承的字体族、描边与阴影也无法局部移除，此时记录警告并保留可表达部分。行内代码背景与文字的独立描边/阴影同样受此限制。开发构建暂用 `../tiqian-rs` path patch，发布前需更新到包含 editing 的 tiqian 版本并移除 patch。

## 核心数据与来源映射

主数据流：

```text
Vec<Segment>
  → parse / parse_with
  → Vec<Element>
  → ParsedText { paragraphs }
  → ParsedParagraph { nodes, paragraph_style }
  → LayoutInput + HuoziSourceMap
  → tiqian LayoutResult
  → glyph-id SDF atlas
  → RichTextLayoutOutput { glyphs, segment_glyph_spans, interactions, truncated, ellipses, width, height }
```

来源映射链：

```text
Segment.id
  → Element::Text.segment_id
  → TextRun.source_range.segment_id
  → HuoziSourceMap
  → SegmentGlyphSpan.segment_id
```

`SegmentGlyphSpan` 的精度是 `SegmentId → UnitVertices` 连续下标范围。它用于用户按输入分片关联渲染结果，不提供逐 byte、逐 scalar 或逐 shaping cluster 的公开命中映射；范围覆盖该 segment 产生的全部绘制元素，包括文字、背景、线条、装饰与对象。同一个 `SegmentId` 在主序列中不连续时使用多个 span。

显示文本范围和原始范围使用相同的 Unicode scalar 单位，但原点不同：前者指向拼接后的 tiqian 输入，后者指向单个、含标签的原始 `Segment.content`。两种范围不能直接互换。

## 公开 API 设计

### 初始化、图集与低层 glyph 查询

| API                                      | 用途                                                           |
| ---------------------------------------- | -------------------------------------------------------------- |
| `FontSource::new(bytes)`                 | 创建无别名字体来源。                                           |
| `FontSource::with_alias(bytes, alias)`   | 创建带稳定可读别名的字体来源。                                 |
| `FontSource::with_kind(kind)`            | 为字体来源声明 CJK 或 Western 候选优先用途。                   |
| `Huozi::new(font_sources)`               | 建立字体目录、布局引擎和空 SDF 图集。                          |
| `Huozi::get_glyph_by_id(face, glyph_id)` | 按已注册字体身份查询或生成 SDF glyph。通常由布局输出路径使用。 |
| `Huozi::texture_pixels()`                | 读取 atlas 尺寸和 RGBA 像素。                                  |
| `Huozi::image_version()`                 | 获取 atlas 内容版本，用于决定是否上传纹理。                    |

`get_glyph_by_id` 的 `FontFaceId` 必须来自该 `Huozi` 实例注册的字体目录。常规用户集成使用布局入口获得全部顶点；该查询接口用于需要自行管理已注册 glyph identity 的低层接入。

### 文本解析与布局入口

| API                        | 输入语义                              | 结果                                   |
| -------------------------- | ------------------------------------- | -------------------------------------- |
| `Huozi::parse_text`        | 解析默认标签符号的 `Vec<Segment>`。   | `Result<ParsedText, String>`           |
| `Huozi::parse_text_with`   | 解析自定义开闭标签符号。              | `Result<ParsedText, String>`           |
| `Huozi::layout_parse`      | 解析默认富文本并布局。                | `Result<RichTextLayoutOutput, String>` |
| `Huozi::layout_parse_with` | 解析自定义符号富文本并布局。          | `Result<RichTextLayoutOutput, String>` |
| `Huozi::layout_plain`      | 不解释标签，将每个 segment 原样布局。 | `Result<RichTextLayoutOutput, String>` |
| `Huozi::layout`            | 直接布局已有 `TextSpan`。             | `RichTextLayoutOutput`                 |

```text
RichTextLayoutOutput { glyphs, segment_glyph_spans, interactions, truncated, ellipses, width, height }
```

`glyphs` 是按逐字显示顺序排列的绘制元素序列，`segment_glyph_spans` 是 `SegmentId` 到 `glyphs` 连续下标范围的映射，`interactions` 是链接和行内对象的命中区域。解析入口返回字符串错误；`layout` 本身接收已结构化的文本，不再进行解析。

静态布局中，行内正文被截短、行数或高度不足时，`truncated` 为真。`ellipses` 按文档行号记录实际采用的标记。块标记放不下时，文档可能已截断但列表为空。成功应用空字符串时，列表保留零宽记录。编辑器渲染只裁剪视口，返回 `truncated = false` 和空列表。

每条 `EllipsisPlacement` 包含从 0 开始的文档行号 `row`、方向 `direction`（`Inline` 或 `Block`）、占用框 `rect` 和布局像素偏移 `offset`。`rect` 来自平移到文档坐标的 `ellipsis_bounds()`，不含标记前的自动间距或行尾预留区。负偏移可让标记超出容器。

### 输入、样式与输出类型

| 类型                              | 主要字段或语义                            |
| --------------------------------- | ----------------------------------------- |
| `Segment` / `SegmentId`           | 输入文本分片及用户身份。                  |
| `ParsedText` / `ParsedParagraph` | 标签解析后的段落和行内节点。             |
| `TextSpan` / `SpanId` / `TextRun` | 直接布局文本、样式运行与来源范围。       |
| `SourceRange` / `ScalarOffset`    | 原始 segment 内的 scalar 半开范围。       |
| `TextStyle`                       | 字号、填充、描边、阴影。                  |
| `StrokeStyle` / `ShadowStyle`     | 描边与阴影参数。                          |
| `LayoutStyle`                     | 段落宽高、行高倍率、缩进、对齐、空白与换行、行长量化、注音与净空等整次布局默认值。 |
| `ColorSpace`                      | 顶点颜色为线性或 sRGB 数值。              |
| `UnitVertices` / `ShapeVertices` / `Vertex` | 一条平铺的绘制元素序列、图形顶点组与顶点格式。 |
| `TextRole`                        | 正文、合成行尾标记、拼音注音与注音符号。 |
| `EllipsisPlacement` / `EllipsisDirection` | 行尾标记的文档几何与省略方向。 |
| `DecorationShape` / `DecorationWave` | 装饰片段的几何与波浪参数。           |
| `RichTextLayoutOutput`            | 四个布局入口的统一返回类型。              |
| `Interaction` / `InteractionArea` | 链接与行内对象的命中区域及 `row`、`col`。  |
| `SegmentGlyphSpan`                | `SegmentId` 到连续下标范围的映射。        |
| `Glyph` / `TextureAtlas`          | 图集项元数据与 RGBA 像素。                |

`Vertex::desc()` 仅在启用 `wgpu` feature 时可用。非文字图形的颜色、描边与阴影参数（内部类型 `ShapePaint`）在生成顶点时就换算进顶点字段，不再出现在公开结果里；`sdf` 模块与形状模板都是内部实现。

`[br /]` 在 `ParsedText` 中保留逻辑段落及后续段落样式。两个富文本入口按文档限额取连续前缀。连续 `[br /]` 形成的空段占一行，可单独显示块标记。

多段组合时，背景、线条、装饰、注音与行内对象的纵向坐标都会加上当前段落的文档 `y` 偏移，与正文 glyph 的文档坐标保持一致。

### 编辑入口（默认开启、可关闭的 `editing` feature）

| API | 用途 |
| --- | --- |
| `editing::PlainEditor::new(text_style)` | 创建空纯文本编辑器，默认 `LayoutStyle`。 |
| `PlainEditor::set_text_style` / `set_layout_style` / `set_width` | 更新文字样式、布局样式或宽度并标记布局待更新。 |
| `PlainEditor::set_text` / `insert_or_replace_selection` / `delete*` / `set_compose` 等 | 纯状态编辑、删除与 IME 组合，不需要 `Huozi`。 |
| `PlainEditor::move_*` / `select_*` / `extend_selection_to_point` 等 | 接收 `&mut Huozi`，内部刷新布局后执行光标移动与选区操作。 |
| `PlainEditor::layout(&mut Huozi)` | 按需刷新后返回只读 `EditorLayout`。 |
| `EditorLayout` | 提供 `result`、`interaction_index`、选区/光标几何、IME 候选区、复制文本与文本视图。 |
| `EditorLayout::render(&mut Huozi, ColorSpace)` | 通过输出适配器生成当前视图的 `RichTextLayoutOutput`。 |
| `RichDocument` / `RichParagraph` | 扁平富文本文档模型：显示文本、段落样式覆盖、`RichStyleRun`、`RichSpan`、`RichInlineObject`。 |
| `RichDocument::from_parsed_text` | 把 `ParsedText` 展开为显示文本坐标的扁平模型。 |
| `RichDocument::to_markup` | 将扁平模型规范序列化为默认 `[` `]` 标记文本，保持语义往返与布局等价。 |
| `RichDocument::update_text_style_range` / `clear_text_style_*` | 按选区或折叠光标目标变换、清除文字样式字段并恢复继承样式。 |
| `RichDocument::clear_scope_range` / `has_local_formatting` | 清除范围内全部范围语义并裁剪保留跨出选区的片段；判断目标范围是否存在局部样式或范围语义。 |
| `RichDocument::set_scope_range` / `remove_scope_range` | 添加、替换或移除范围语义，维护层状嵌套与文档级范围顺序。 |
| `RichDocument::text_style_*_state` / `scope_*_state` | 查询选区或折叠光标目标的开关状态与属性值状态。 |
| `TextStyleField` / `ScopeKey` / `StyleState` / `StyleValueState<T>` | 样式命令字段、范围类别与工具栏状态类型。 |
| `RichParagraph::replace_range` / `split_at` / `append` | 范围替换、段落拆分与合并，并映射样式、范围与行内对象。 |
| `RichTextEditor::new` / `from_paragraph` / `from_document` | 创建单段或多段富文本编辑器，支持文档级跨段交互。 |
| `RichTextEditor::set_document` / `document_revision` | 替换文档并保留布局样式、约束选区；读取文档修改代号。 |
| `RichTextEditor::set_layout_style` / `set_paragraph_style` | 更新布局样式或活动段落样式并标记对应段落待更新。 |
| `RichTextEditor::update_text_style` / `clear_text_style*` / `clear_local_formatting` / `set_scope` / `remove_scope` / `toggle_scope` | 在当前选区或折叠光标目标上调用样式命令，只刷新受影响段落；`clear_local_formatting` 同时清除局部文字样式与范围语义。 |
| `RichTextEditor::text_style_*_state` / `scope_*_state` | 查询当前选区或折叠光标目标的工具栏状态与属性值。 |
| `DocumentCursor` / `DocumentSelection` | 文档级光标与选区：文档 scalar offset、`Affinity`、粒度、锚点范围与 `h_pos`。 |
| `RichTextEditor::move_*` / `select_*` / `extend_selection_to_point` | 文档级移动、选择与扩展，支持跨段落；组合期间禁用。 |
| `RichTextEditor::insert_or_replace_selection` / `delete*` | 编辑文本与行内对象，支持跨段替换与合并，自动继承样式与范围并刷新布局。 |
| `RichTextEditor::insert_paragraph_break` | 拆分当前段落并继承段落样式覆盖。 |
| `RichTextEditor::set_compose` / `clear_compose` / `finish_compose` | IME preedit overlay 更新、取消与提交。 |
| `RichTextEditor::layout(&mut Huozi)` | 刷新脏段落并返回只读 `RichEditorLayout`。 |
| `RichEditorLayout` | 提供按段落布局/位置、文档级选区/光标几何、IME 候选区、复制投影与活动段落宽高。 |
| `RichEditorLayout::render(&mut Huozi, ColorSpace)` | 从缓存段落布局生成带文档级行列、y 偏移与可见行裁剪的 `RichTextLayoutOutput`。 |

## 用户接入约定

典型用户流程如下：

1. 将首选字体和 fallback 字体按优先级构造为 `Vec<FontSource>`；需要角色优先级时，为来源设置 `FontSourceKind`，再创建一个 `Huozi`。
2. 使用 `layout_parse`、`layout_plain` 或 `layout` 获得 `RichTextLayoutOutput`：绘制元素序列、来源映射、交互区域、截断状态、标记列表和布局尺寸。
3. 比较 `image_version()`；版本改变时将 `texture_pixels().pixels()` 上传为 RGBA atlas。
4. 按固定绘制层顺序把可见元素的顶点拼成一份缓冲：背景的阴影、描边、填充，文字的阴影、描边、填充，然后是装饰与对象。
5. 在 shader 中按 `Vertex.page` 选择 atlas 通道，并使用顶点携带的 SDF 参数计算 coverage。
6. 需要交互时用 `interactions` 中的 `InteractionArea.rect` 做点击命中；需要逐字显示时取 `glyphs[..end]`，库保证这个前缀就是完整可见状态。

同一个 `Huozi` 实例可用于多次布局，以复用字体目录、段落引擎、图集缓存与形状模板。图集使用 LRU 淘汰，因此用户不能假定早期输出的 UV 永久有效：atlas 版本变化后，应以当前 atlas 内容配合当前要绘制的顶点重新提交渲染数据。形状模板常驻，不参与淘汰。

## 代码组织

| 目录或文件                | 职责                                                             |
| ------------------------- | ---------------------------------------------------------------- |
| `src/lib.rs`              | crate 模块声明与根级重导出。                                     |
| `src/editing/`            | 纯文本编辑器与只读视图、富文本文档模型/投影/标记序列化/样式命令/多段编辑核心、渲染接入与 tiqian 编辑类型重导出。 |
| `src/huozi.rs`            | `Huozi` 生命周期、SDF atlas、LRU 缓存、形状模板与共享的图集写入入口。 |
| `src/layout.rs`           | `Huozi` 的解析与布局公开入口、多段组合与空段占行。               |
| `src/layout/`             | tiqian 输入输出适配、公开布局结果与交互区域、布局样式、顶点、颜色和来源映射。 |
| `src/parser/`             | 标签头解析、显式栈恢复、元素到结构化段落的 lowering、来源范围模型。 |
| `src/font_backend.rs`     | 字体目录、fallback、HarfRust shaping 与 SkRifa metrics/outline。 |
| `src/glyph_rasterizer.rs` | 字体轮廓到 alpha bitmap 的 CPU 栅格化。                          |
| `src/sdf.rs`              | 带符号距离场及距离变换实现。                                     |
| `src/glyph_vertices.rs`   | 绘制元素 enum、文字顶点与图形顶点组。                           |
| `src/shape/`              | 形状模板生成与缓存、图形定形与切段、图元构造。                   |
| `examples/render/`        | WGPU、egui、winit 的渲染接入示例：可见前缀、顶点组装、纹理上传、调试面板、富文本双视图与工具栏、纯文本编辑模式。 |
| `examples/texture.rs`     | atlas 导出和冷缓存性能测量示例。                                 |

## 验证边界

库测试主要验证 Huozi 自己的输入转换、字体候选选择、glyph-id 图集、SDF 四边形生成、paint 传递、来源映射、逐字编号与显示顺序、多段与空段坐标、高度截断、注音跟随基文、装饰几何、图形模板与顶点几何、交互区域和行尾连字符重放。tiqian 的 CLREQ、断行与行调整规则由 tiqian 自身测试负责，活字不维护第二套同规则预期。

修改以下边界时，应至少运行相关库测试：

| 修改范围                           | 应验证的重点                                            |
| ---------------------------------- | ------------------------------------------------------- |
| parser、`TextStyle`、`LayoutStyle` | 标签解析、source range、输入适配和公开布局入口。        |
| 字体后端、fallback                 | 字体候选顺序、glyph replay identity、缺字降级。         |
| SDF、atlas、顶点计算               | 图集缓存与淘汰、多格 glyph、字形 SDF 顶点、形状模板与图形顶点几何。 |
| 输出适配                           | 来源映射、逐字编号与显示顺序、多段坐标、交互区域、可见行截断、连字符与注音重放、图形分段正确性。 |
| WGPU shader 或示例                 | 库测试、`cargo check --example render` 和人工渲染检查。 |

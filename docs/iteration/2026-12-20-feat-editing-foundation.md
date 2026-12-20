# 2026-12-20 huozi 编辑能力阶段 0：前置与基础设施

> 状态：已完成
>
> 分类：feat
>
> 关联设计：[文本编辑与光标能力 roadmap](../roadmap/text-editing.md)、
> [任务清单](../roadmap/text-editing-tasks.md)

## 目标

完成 roadmap 阶段 0：补齐 tiqian 空输入/空段落几何前置能力，在 huozi 建立 `editing` feature 与模块入口，
并让输出适配器支持可选的来源映射与缓存 `LayoutResult` 消费，同时保持现有布局输出与 fixture/golden 不变。

## 设计

| 文件 | 改动 |
| --- | --- |
| `Cargo.toml` | 新增默认开启的 `editing` feature 并转发到 `tiqian/editing`；tiqian 依赖改为显式 `std` feature 组合；开发期用 path patch 指向本地 tiqian |
| `Cargo.lock` | 更新 path patch 后的 tiqian 解析与 `smallvec` 版本 |
| `src/lib.rs` | 在 `editing` feature 下声明 `editing` 模块 |
| `src/editing/mod.rs` | 重导出 tiqian 的 `Affinity`、`Cursor`、`Selection`、`SelectionGranularity` |
| `src/layout/tiqian_output.rs` | 输出适配器的来源映射参数改为可选；缺失时不输出来源 segment 映射，其余输出不变 |
| `src/layout.rs` | 现有分段布局路径向适配器传入 `Some(&source_map)`，继续复用同一实现 |
| `src/huozi.rs` | 新增可缺省来源映射与指定 `row_offset`/`y_offset` 的适配器测试 |

tiqian 前置能力（详见 tiqian 仓库
`docs/iteration/2026-12-20-feat-empty-paragraph-geometry.md` 与 ADR R0016）：

- `LayoutOutput.empty_line` 保留空输入段落的行盒几何，不进入 `LayoutResult.lines`；
- 新增 `empty_line_box` 查询，可变宽度光标、交互索引与 `Cursor::geometry` 在空结果上使用该几何；
- `PlainEditor` 空输入获得非零光标几何与有效 IME 候选区；新增 2 项 tiqian 单元测试覆盖行高、缩进、
  末行对齐与 `PlainEditor` 空输入行为。

### 开发期依赖

tiqian 的 editing 能力尚未发布到 crates.io；当前 `Cargo.toml` 使用 `[patch.crates-io]` 指向
`../tiqian-rs` 以便在 huozi 中启用 `tiqian/editing`。tiqian 发布包含 editing 的版本后移除该 patch 并更新
版本要求。

## 兼容性

- 现有 `layout_parse`、`layout_parse_with`、`layout_plain`、`layout` 的公开签名与输出不变；
- 输出适配器只在内部改为接收可选来源映射；现有路径仍提供来源映射，`segment_glyph_spans` 与逐字编号不变；
- 新增默认开启的 `editing` feature，可通过关闭默认 feature 并只启用所需 feature 来关闭编辑能力；
- 新增公开模块 `huozi::editing`，当前只重导出 tiqian 编辑类型；
- 回滚方式：关闭或移除 `editing` feature 与模块、还原适配器参数与测试、移除 tiqian path patch；
  回退 tiqian 侧对应改动与文档。

## 验证

1. `cargo test`：huozi 主库单元测试 77 项、集成测试与文档测试全部通过（1 项 doc-test 忽略）。
2. `cargo check --no-default-features --features "wgpu,charsets"`：关闭 `editing` 时通过。
3. `cargo check --no-default-features --features "editing"`：只启用 `editing` 时通过。
4. tiqian 侧 `cargo test --all-targets`、no-std 主库/集成测试、关闭 `editing` 测试矩阵、
   `layout_fixture_golden_test` 与 `git diff --check` 通过。
5. huozi `git diff --check`：通过。

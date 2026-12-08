# 字体后端冷路径缓存与 R0009 批量 CJK Shaping 适配

## 目标与范围

对齐 `tiqian-rs` 近期的冷路径优化与 ADR R0009（连续同样式 CJK 批量 shaping），消除 `huozi-rs` 字体后端（`src/font_backend.rs`）冷路径中的重复编译、重复排序与高频小分配，保持所有既有排版、回退、合成与渲染行为不变：

1. **P0 — 缓存 `HarfRustFont` 变体实例与 `ShapePlan`，并适配 R0009 多标量 `CjkText` 拆分**：
   - 静态/默认变体直接复用 `face.shaper_font`，变体实例按 `FontVariationInstance` 缓存；
   - 按 `(variation, direction, script, locale, features)` 缓存编译后的 `harfrust::ShapePlan` 并通过 `ShapeOptions::plan` 复用；
   - `shape_one_face` 对多标量 `CjkText` 请求按 HarfRust 返回的标量 cluster 偏移拆分为逐字 `Cluster`（以整数 `pen_x` 差值计算局部 `glyph.x`），承接 `tiqian` R0009 批量 shaping。
2. **P1 — 缓存 `candidates()` 候选列表与预格式化候选标签**：
   - 按 `(font_families, requested_weight, italic, font_synthesis, role)` 缓存候选排序结果、`FontFaceId` 及 `"source-{}#{}@{}"` 标签，消除每次 `shape()` 的字符串小写化、分桶排序与 `format!` 堆分配。
3. **P2 — `raw_metrics` 静态/默认变体短路与 `ink_bounds_cache` 查表优化**：
   - `raw_metrics` 在 `variation_instance().settings().is_empty()` 时直接用预存 `hhea`/`os2` 表值乘 `scale` 返回，跳过 `SkrifaFontRef` 解码与两次 `font.metrics()` 调用；
   - `add_ink_bounds` 将 `face_for_id(id)` 提到循环外只查一次，并将 `INK_BOUNDS_CACHE_CAPACITY` 提升至 `4096` 以减少多页中文 LRU 抖动。

## 验证

每阶段执行：

- 单元测试：`cargo test --lib`（含新增的 R0009 多字 CJK 拆分与降级测试）。
- 冷路径基准（release）：`cargo test --release --lib bench_cold_layout_path -- --ignored --nocapture`（20 段中英混排/加粗样张，672px）。
- 全部完成后运行 `cargo test --all-targets` 与 `git diff --check`。

## 性能记录

| 阶段 | cold layout min (ms) | cold layout median (ms) | cold layout mean (ms) | 相对基线 |
| --- | ---: | ---: | ---: | ---: |
| 原始基线 | 3.052 | 3.135 | 3.153 | — |
| P0. `ShapePlan` / 变体实例缓存 + R0009 CJK 拆分 | 1.254 | 1.320 | 1.331 | -58.9% |
| P1. `candidates` 与候选标签缓存 | 1.093 | 1.171 | 1.178 | -64.2% |
| P2. `raw_metrics` 短路 + `ink_bounds` 优化 | 1.077 | 1.135 | 1.143 | -64.7%（median -63.8%） |

> 注：本基准样张为 20 段（唯一字形数 < 1024），P2 的 `INK_BOUNDS_CACHE_CAPACITY` 扩容（`1024 → 4096`）主要收益体现在多页中文长文场景避免 LRU 抖动，同时 `raw_metrics` 短路消除了默认/静态字体的重复 SkRifa 解码。

## 回滚

所有改动均局限于 `src/font_backend.rs` 内部缓存与多 cluster 拆分，不修改公开 API；撤销对应改动即可恢复原有行为。

## 状态

实施与验证完成（`cargo test --all-targets`、新增 R0009 逐字拆分单元测试 `splits_batched_cjk_text_into_per_scalar_clusters` 与 `git diff --check` 全部通过）。

1. **P0**：`FontFaceRecord` 缓存变体 `HarfRustFont` 与 `ShapePlan`（默认变体零构建），`shape_one_face` 适配 `tiqian` R0009 多标量 `CjkText` 逐字拆分与整数 `pen_x` 局部坐标，冷路径 20 段耗时从 `3.052 ms` 降至 `1.254 ms`（-58.9%）。
2. **P1**：`HuoziFontManager` 按 `(font_families, requested_weight, italic, font_synthesis, role)` 缓存候选排序、`FontFaceId` 与预格式化候选标签，耗时进一步降至 `1.093 ms`（累计 -64.2%）。
3. **P2**：`raw_metrics` 默认/静态字体直接复用加载期表度量，`add_ink_bounds` 将 `face_for_id` 外提到循环外，`INK_BOUNDS_CACHE_CAPACITY` 扩容至 `4096`。

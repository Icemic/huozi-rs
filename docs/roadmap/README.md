# Roadmap 文档目录

本目录用于存放跨多次会话、需要持续跟踪状态的开发路线与设计基线，不替代现有的持续维护文档与迭代记录：

- `docs/roadmap/*`：进行中的较大需求的临时设计基线、已确认决策与任务状态，随讨论和实施更新；
- `docs/architecture.md`：已经实现的稳定架构与对外边界；
- `docs/iteration/*`：具体实施阶段结束后记录的目标、范围、验证与回滚。

实现开始后，按 `AGENTS.md` 流程创建对应迭代文档；稳定下来的设计结论同步到
`docs/architecture.md`、README 或必要的历史记录。

新路线使用 `YYYY-MM-DD-<topic>.md` 与 `YYYY-MM-DD-<topic>-tasks.md` 配对记录设计和任务。
跨仓库路线在此跟踪活字的接入进度，提椠的长期决策由其 ADR 维护，涉及上游同步时才更新提椠的 `docs/tracking*`。

## 当前路线

| 文档 | 主题 | 状态 |
| --- | --- | --- |
| [2026-12-26-ellipsis.md](2026-12-26-ellipsis.md) | 文档行数限制、跨段省略与标记绘制设计基线 | P5 本地回归、人工验收与性能核查通过，待正式依赖切换及复验 |
| [2026-12-26-ellipsis-tasks.md](2026-12-26-ellipsis-tasks.md) | 提椠扩展与活字接入的阶段任务、验证矩阵和回退范围 | P5 本地回归、人工验收与性能核查通过，待正式依赖切换及复验 |
| [text-editing.md](text-editing.md) | 基于 tiqian editing 的 huozi 富文本/纯文本编辑能力设计基线 | 代码与自动化验证完成，手工验收待完成 |
| [text-editing-tasks.md](text-editing-tasks.md) | 上述能力的阶段拆分、任务与验证跟踪 | 代码与自动化验证完成，手工验收待完成 |
| [markup-and-toolbar.md](markup-and-toolbar.md) | 富文本标记双向同步与工具栏设计基线 | 已审查，待提交，手工验收待完成 |
| [markup-and-toolbar-tasks.md](markup-and-toolbar-tasks.md) | 上述能力的阶段任务与验证跟踪 | 已审查，待提交，手工验收待完成 |

编辑与工具栏的合并实施记录见 [2026-12-20-feat-markup-and-toolbar.md](../iteration/2026-12-20-feat-markup-and-toolbar.md)。
当前提椠依赖以 [Cargo.toml](../../Cargo.toml) 和 [Cargo.lock](../../Cargo.lock) 为准。

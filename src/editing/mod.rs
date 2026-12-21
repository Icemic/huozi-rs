//! 基于 tiqian editing 的编辑能力入口。
//!
//! 提供纯文本 `PlainEditor` 及其只读视图、富文本文档模型与投影、规范标记序列化、样式命令与选区
//! 状态查询、多段富文本编辑器与渲染接入。

mod markup;
mod plain;
mod rich_document;
mod rich_editor;
mod rich_projection;
mod rich_selection;
mod rich_style;

pub use plain::{EditorLayout, PlainEditor};
pub use rich_document::{RichDocument, RichInlineObject, RichParagraph, RichSpan, RichStyleRun};
pub use rich_editor::{RichEditorLayout, RichTextEditor};
pub use rich_selection::{DocumentCursor, DocumentSelection, DocumentSelectionGranularity};
pub use rich_style::{ScopeKey, StyleState, StyleValueState, TextStyleField};
pub use tiqian::core::geometry::{ScalarOffset, TextRange};
pub use tiqian::editing::{
    Affinity, Cursor, Generation, Selection, SelectionGranularity, SplitText,
};

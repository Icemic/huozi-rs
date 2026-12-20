//! 基于 tiqian editing 的编辑能力入口。
//!
//! 当前提供纯文本 `PlainEditor` 及其只读视图与渲染接入；富文本文档与编辑器在后续阶段接入。

mod plain;
mod rich_document;
mod rich_editor;
mod rich_projection;
mod rich_selection;

pub use plain::{EditorLayout, PlainEditor};
pub use rich_document::{RichDocument, RichInlineObject, RichParagraph, RichSpan, RichStyleRun};
pub use rich_editor::{RichEditorLayout, RichTextEditor};
pub use rich_selection::{DocumentCursor, DocumentSelection, DocumentSelectionGranularity};
pub use tiqian::editing::{
    Affinity, Cursor, Generation, Selection, SelectionGranularity, SplitText,
};

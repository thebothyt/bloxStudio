mod builder;
mod output;
mod state;
mod text_buffer;

/// Temporary widget ID whose insertion caret is drawn by a native text responder.
pub const STUDBENCH_NATIVE_CARET_OWNER_KEY: &str = "studbench_native_caret_owner";

pub use {
    crate::text_selection::TextCursorState,
    builder::{
        STUDBENCH_FOCUSED_TEXT_SNAPSHOT_KEY, STUDBENCH_NATIVE_TEXT_CMDS_KEY,
        StudbenchFocusedTextRow, StudbenchFocusedTextSnapshot, StudbenchNativeTextCommand, TextEdit,
        build_studbench_text_snapshot_from_galley,
    },
    output::TextEditOutput,
    state::TextEditState,
    text_buffer::TextBuffer,
};

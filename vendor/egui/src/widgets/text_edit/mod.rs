mod builder;
mod output;
mod state;
mod text_buffer;

/// Temporary widget ID whose insertion caret is drawn by a native text responder.
pub const BLOXSTUDIO_NATIVE_CARET_OWNER_KEY: &str = "bloxstudio_native_caret_owner";

pub use {
    crate::text_selection::TextCursorState,
    builder::{
        BLOXSTUDIO_FOCUSED_TEXT_SNAPSHOT_KEY, BLOXSTUDIO_NATIVE_TEXT_CMDS_KEY,
        BloxStudioFocusedTextRow, BloxStudioFocusedTextSnapshot, BloxStudioNativeTextCommand, TextEdit,
        build_bloxstudio_text_snapshot_from_galley,
    },
    output::TextEditOutput,
    state::TextEditState,
    text_buffer::TextBuffer,
};

//! Injectable system-clipboard snapshot used by desktop paste routing.

/// Every clipboard flavor relevant to Cmd/Ctrl+V.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ClipboardPayload {
    pub(crate) text: Option<String>,
    pub(crate) html: Option<String>,
    pub(crate) image: Option<crate::clipboard::ClipboardImage>,
    /// Native OP Studio node payload from the private pasteboard UTI.
    pub(crate) nodes: Option<Vec<jian_ops_schema::node::PenNode>>,
}

impl ClipboardPayload {
    pub(super) fn read_text_system() -> Self {
        Self {
            text: crate::clipboard::read_text_paste(),
            ..Self::default()
        }
    }

    pub(super) fn read_chat_system() -> Self {
        let (text, image) = crate::clipboard::read_chat_paste();
        Self {
            text,
            image,
            ..Self::default()
        }
    }

    pub(super) fn read_canvas_system() -> Self {
        #[cfg(target_os = "macos")]
        if let Some(nodes) = crate::clipboard_macos::read_nodes() {
            return Self {
                nodes: Some(nodes),
                ..Self::default()
            };
        }
        let (html, image) = crate::clipboard::read_canvas_paste();
        Self {
            html,
            image,
            ..Self::default()
        }
    }
}

//! Build and publish canvas copy flavors from the live selection.

use crate::DesktopApp;
use jian_ops_schema::node::PenNode;

/// Captured canvas clipboard payload, built while the copied nodes still
/// exist in the scene (cut deletes them after this snapshot).
pub(crate) struct CanvasClipboard {
    pub nodes_json: Vec<u8>,
    pub png: Option<Vec<u8>>,
    pub svg: Option<String>,
}

impl DesktopApp {
    /// Snapshot the current canvas selection for system-clipboard publish.
    pub(crate) fn capture_canvas_clipboard(&mut self) -> Option<CanvasClipboard> {
        let nodes = self.host.editor_state().clipboard.clone();
        if nodes.is_empty() {
            return None;
        }
        let nodes_json = serde_json::to_vec(&nodes).ok()?;
        let ids: Vec<String> = self
            .host
            .editor_state()
            .selection
            .set
            .iter()
            .map(|id| id.as_str().to_string())
            .collect();
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let scale = self.dpi.max(1.0);
        let scene = self.host.layout_scene();
        let svg = op_editor_ui::svg_export::serialize_selection_svg(scene, &id_refs).ok();
        let png = op_host_services::export::render_selection_raster_bytes(
            scene,
            &id_refs,
            op_host_services::export::RasterFormat::Png,
            scale,
        )
        .ok();
        Some(CanvasClipboard {
            nodes_json,
            png,
            svg,
        })
    }

    /// Write a captured canvas payload to the system pasteboard.
    pub(crate) fn publish_canvas_clipboard(&self, payload: &CanvasClipboard) {
        #[cfg(target_os = "macos")]
        crate::clipboard_macos::write_canvas_copy(crate::clipboard_macos::CanvasPasteboardWrite {
            nodes_json: &payload.nodes_json,
            png: payload.png.as_deref(),
            svg: payload.svg.as_deref(),
        });
        #[cfg(not(target_os = "macos"))]
        {
            if let Some(svg) = payload.svg.as_deref() {
                crate::clipboard::set_text(svg);
            } else if let Ok(text) = std::str::from_utf8(&payload.nodes_json) {
                crate::clipboard::set_text(text);
            }
        }
    }

    /// Restore native nodes from an OP Studio pasteboard payload.
    pub(crate) fn paste_op_nodes(&mut self, nodes: Vec<PenNode>) -> bool {
        if nodes.is_empty() {
            return false;
        }
        self.host.editor_state_mut().clipboard = nodes;
        self.host.apply_paste()
    }
}

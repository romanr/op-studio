//! macOS NSPasteboard read/write for canvas copy and paste.
//!
//! Canvas copy publishes several flavors in one `clearContents` write so
//! OP Studio, Preview, and Sketch/Figma each receive the representation
//! they understand. `arboard` cannot write a custom UTI alongside PNG,
//! TIFF, and SVG in that same transaction.

#![cfg(target_os = "macos")]

use jian_ops_schema::node::PenNode;
use objc2::ClassType;
use objc2_app_kit::{
    NSImage, NSPasteboard, NSPasteboardTypePNG, NSPasteboardTypeString, NSPasteboardTypeTIFF,
};
use objc2_foundation::{NSData, NSString};

/// Private UTI carrying cloned `PenNode` JSON for OP Studio paste.
pub(crate) const NODES_UTI: &str = "com.zseven-w.openpencil.nodes";
/// SVG pasteboard type (`UTType.svg`).
const SVG_UTI: &str = "public.svg-image";

/// Flavors written by a canvas copy or cut.
pub(crate) struct CanvasPasteboardWrite<'a> {
    pub nodes_json: &'a [u8],
    pub png: Option<&'a [u8]>,
    pub svg: Option<&'a str>,
}

/// Publish canvas flavors on the general pasteboard. Best-effort.
pub(crate) fn write_canvas_copy(payload: CanvasPasteboardWrite<'_>) {
    unsafe {
        let pasteboard = NSPasteboard::generalPasteboard();
        pasteboard.clearContents();
        let nodes_type = NSString::from_str(NODES_UTI);
        let nodes_data = NSData::with_bytes(payload.nodes_json);
        let _ = pasteboard.setData_forType(Some(&nodes_data), &nodes_type);
        if let Some(png) = payload.png {
            let png_data = NSData::with_bytes(png);
            let _ = pasteboard.setData_forType(Some(&png_data), NSPasteboardTypePNG);
            if let Some(image) = NSImage::initWithData(NSImage::alloc(), &png_data) {
                if let Some(tiff) = image.TIFFRepresentation() {
                    let _ = pasteboard.setData_forType(Some(&tiff), NSPasteboardTypeTIFF);
                }
            }
        }
        if let Some(svg) = payload.svg {
            let svg_text = NSString::from_str(svg);
            let svg_type = NSString::from_str(SVG_UTI);
            let _ = pasteboard.setString_forType(&svg_text, &svg_type);
            let _ = pasteboard.setString_forType(&svg_text, NSPasteboardTypeString);
        }
    }
}

/// Read the private OP Studio node payload, if present.
pub(crate) fn read_nodes() -> Option<Vec<PenNode>> {
    unsafe {
        let pasteboard = NSPasteboard::generalPasteboard();
        let nodes_type = NSString::from_str(NODES_UTI);
        if let Some(data) = pasteboard.dataForType(&nodes_type) {
            if let Ok(nodes) = serde_json::from_slice::<Vec<PenNode>>(data.bytes()) {
                return Some(nodes);
            }
        }
        let json = pasteboard.stringForType(&nodes_type)?.to_string();
        serde_json::from_str(&json).ok()
    }
}

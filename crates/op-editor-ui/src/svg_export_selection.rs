//! Multi-node SVG serialization for clipboard and selection export.

use super::transform::find_node_with_ancestor_context;
use super::{collect_bounds, emit_defs, emit_node, serialize_node_svg, SvgExportError};
use crate::layout_scene::{LayoutScene, SceneNode, ScenePage};
use crate::scene_bounds::BoundsAcc;
use crate::Rect;
use std::collections::HashSet;
use std::fmt::Write as _;

use super::transform::{
    apply_ancestor_clip_bounds, close_ancestor_clip_groups, emit_affine_group_start,
    emit_ancestor_clip_groups_start, AncestorClip,
};

/// Serialize the selected active-page nodes, tightly cropped to their union.
///
/// Descendants of another selected node are omitted so a parent+child
/// selection is not painted twice. A single remaining root reuses
/// [`serialize_node_svg`].
pub fn serialize_selection_svg(
    scene: &LayoutScene,
    node_ids: &[&str],
) -> Result<String, SvgExportError> {
    let page = scene.active_page().ok_or(SvgExportError::NoActivePage)?;
    let roots = selection_roots(page, node_ids);
    if roots.is_empty() {
        return Err(SvgExportError::NothingToExport);
    }
    if roots.len() == 1 {
        return serialize_node_svg(scene, roots[0]);
    }

    let mut acc = BoundsAcc::new();
    let mut resolved: Vec<(&SceneNode, glam::Affine2, Vec<AncestorClip>)> =
        Vec::with_capacity(roots.len());
    for id in &roots {
        let (node, ancestor_xform, ancestor_clips) =
            find_node_with_ancestor_context(&page.children, id)
                .ok_or_else(|| SvgExportError::NodeNotFound((*id).to_string()))?;
        let mut node_acc = BoundsAcc::new();
        collect_bounds(node, ancestor_xform, &mut node_acc);
        let painted = node_acc
            .into_rect()
            .ok_or_else(|| SvgExportError::NodePaintsNothing((*id).to_string()))?;
        let bounds = apply_ancestor_clip_bounds(painted, &ancestor_clips)
            .ok_or_else(|| SvgExportError::NodePaintsNothing((*id).to_string()))?;
        acc.add(
            bounds.origin.x,
            bounds.origin.y,
            bounds.origin.x + bounds.size.x,
            bounds.origin.y + bounds.size.y,
        );
        resolved.push((node, ancestor_xform, ancestor_clips));
    }
    let bounds = acc.into_rect().ok_or(SvgExportError::NothingToExport)?;
    serialize_resolved_selection(&resolved, bounds)
}

pub fn selection_roots<'id>(page: &ScenePage, node_ids: &[&'id str]) -> Vec<&'id str> {
    let selected: HashSet<&str> = node_ids.iter().copied().collect();
    node_ids
        .iter()
        .copied()
        .filter(|id| page.find(id).is_some())
        .filter(|id| !has_selected_ancestor(&page.children, id, &selected))
        .collect()
}

fn has_selected_ancestor(nodes: &[SceneNode], target: &str, selected: &HashSet<&str>) -> bool {
    fn walk(
        nodes: &[SceneNode],
        target: &str,
        selected: &HashSet<&str>,
        ancestor_selected: bool,
    ) -> Option<bool> {
        for node in nodes {
            let selected_here = ancestor_selected || selected.contains(node.id.as_str());
            if node.id == target {
                return Some(ancestor_selected);
            }
            if let Some(found) = walk(&node.children, target, selected, selected_here) {
                return Some(found);
            }
        }
        None
    }
    walk(nodes, target, selected, false).unwrap_or(false)
}

fn serialize_resolved_selection(
    nodes: &[(&SceneNode, glam::Affine2, Vec<AncestorClip>)],
    bounds: Rect,
) -> Result<String, SvgExportError> {
    if bounds.size.x <= 0.0 || bounds.size.y <= 0.0 {
        return Err(SvgExportError::NothingToExport);
    }
    let mut svg = String::with_capacity(4096);
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="{}" height="{}">"#,
        bounds.origin.x,
        bounds.origin.y,
        bounds.size.x,
        bounds.size.y,
        bounds.size.x,
        bounds.size.y
    );
    let scene_nodes: Vec<SceneNode> = nodes.iter().map(|(node, _, _)| (*node).clone()).collect();
    let mut clips = Vec::new();
    for (_, _, ancestor_clips) in nodes {
        clips.extend(ancestor_clips.iter().cloned());
    }
    emit_defs(&mut svg, &scene_nodes, &clips);
    // Scene children are stored front-to-back; SVG paints in document order.
    for (node, ancestor_xform, ancestor_clips) in nodes.iter().rev() {
        emit_ancestor_clip_groups_start(&mut svg, ancestor_clips);
        let wraps_root = *ancestor_xform != glam::Affine2::IDENTITY;
        if wraps_root {
            emit_affine_group_start(&mut svg, *ancestor_xform);
        }
        emit_node(&mut svg, node);
        if wraps_root {
            svg.push_str("</g>");
        }
        close_ancestor_clip_groups(&mut svg, ancestor_clips);
    }
    svg.push_str("</svg>");
    Ok(svg)
}

#[cfg(test)]
#[path = "svg_export_selection_tests.rs"]
mod tests;

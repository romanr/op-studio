use super::*;
use crate::layout_scene::{LayoutScene, NodeKind, SceneNode, ScenePage};
use crate::svg_export::serialize_node_svg;
use crate::{Color, Rect};

fn scene_with(children: Vec<SceneNode>) -> LayoutScene {
    LayoutScene {
        pages: vec![ScenePage {
            id: "p1".into(),
            name: "Page 1".into(),
            children,
        }],
        active_page_index: 0,
    }
}

fn filled_rect(id: &str, x: f32, y: f32, w: f32, h: f32, fill: Color) -> SceneNode {
    let mut n = SceneNode::leaf(id, NodeKind::Rect);
    n.bounds = Rect::xywh(x, y, w, h);
    n.fill = Some(fill);
    n
}

fn view_box(svg: &str) -> [f32; 4] {
    let value = svg
        .split_once("viewBox=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value)
        .expect("viewBox attribute");
    let values = value
        .split_whitespace()
        .map(|part| part.parse::<f32>().expect("viewBox number"))
        .collect::<Vec<_>>();
    values.try_into().expect("four viewBox numbers")
}

#[test]
fn selection_svg_drops_descendants_of_a_selected_parent() {
    let child = filled_rect("child", 10.0, 10.0, 20.0, 20.0, Color::BLACK);
    let mut parent = filled_rect("parent", 0.0, 0.0, 40.0, 40.0, Color::WHITE);
    parent.children = vec![child];
    let scene = scene_with(vec![parent]);

    let svg = serialize_selection_svg(&scene, &["parent", "child"]).expect("svg");
    assert_eq!(svg, serialize_node_svg(&scene, "parent").expect("node svg"));
    assert!(svg.contains(r#"id="parent""#));
    assert!(svg.contains(r#"id="child""#));
}

#[test]
fn selection_svg_crops_to_the_union_and_omits_unselected_siblings() {
    let left = filled_rect("left", 0.0, 0.0, 10.0, 10.0, Color::BLACK);
    let right = filled_rect("right", 30.0, 20.0, 10.0, 10.0, Color::WHITE);
    let skipped = filled_rect("skipped", 80.0, 80.0, 10.0, 10.0, Color::BLACK);
    let scene = scene_with(vec![left, right, skipped]);

    let svg = serialize_selection_svg(&scene, &["left", "right"]).expect("svg");
    assert!(svg.contains(r#"id="left""#));
    assert!(svg.contains(r#"id="right""#));
    assert!(!svg.contains(r#"id="skipped""#));
    assert_eq!(view_box(&svg), [0.0, 0.0, 40.0, 30.0]);
}

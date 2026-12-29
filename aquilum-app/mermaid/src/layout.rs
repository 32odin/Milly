//! Deterministic layered layout for the neutral Mermaid scene.
//! Pure geometry: callers supply text measurement and paint the result.

use std::collections::{BTreeMap, HashMap, VecDeque};

use crate::{
    CynefinDomain, Direction, EdgeStyle, End, Scene, Shape, WardleyLinkKind, WardleyNodeKind,
};

pub type Measure<'a> = &'a mut dyn FnMut(&str, f64) -> (f64, f64);
type Bounds = (f64, f64, f64, f64);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedNode {
    pub id: String,
    pub label: String,
    pub shape: Shape,
    pub metadata: BTreeMap<String, String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl PlacedNode {
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RoutedEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
    pub start: End,
    pub end: End,
    pub points: Vec<Point>,
    pub label_at: Option<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGroup {
    pub id: String,
    pub label: String,
    pub parent: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub lane: bool,
    pub package: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreeLink {
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedTreeItem {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub directory: bool,
    pub highlight: bool,
    pub depth: usize,
    pub parent: Option<usize>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub icon_x: Option<f64>,
    pub icon_size: f64,
    pub label_x: f64,
    pub label_w: f64,
    pub description_x: Option<f64>,
    pub description_w: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreeLayout {
    pub items: Vec<PlacedTreeItem>,
    pub links: Vec<TreeLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FishboneKind {
    Event,
    Category,
    Cause,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FishboneItem {
    pub label: String,
    pub kind: FishboneKind,
    pub level: usize,
    pub branch: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FishboneLink {
    pub points: Vec<Point>,
    pub branch: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FishboneLayout {
    pub items: Vec<FishboneItem>,
    pub links: Vec<FishboneLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VennItemKind {
    SetLabel,
    UnionLabel,
    SetText,
    UnionText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VennCircle {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub hue: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VennItem {
    pub label: String,
    pub kind: VennItemKind,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VennLayout {
    pub circles: Vec<VennCircle>,
    pub items: Vec<VennItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyStage {
    pub label: String,
    pub dual: Option<String>,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyNode {
    pub name: String,
    pub kind: WardleyNodeKind,
    pub x: f64,
    pub y: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub w: f64,
    pub h: f64,
    pub decorators: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyLink {
    pub from: String,
    pub to: String,
    pub kind: WardleyLinkKind,
    pub points: Vec<Point>,
    pub label: Option<String>,
    pub label_at: Option<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyPipelineItem {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyPipeline {
    pub y: f64,
    pub x1: f64,
    pub x2: f64,
    pub items: Vec<LaidWardleyPipelineItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyEvolution {
    pub points: [Point; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyNote {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyAnnotationMarker {
    pub number: u32,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyAnnotationEntry {
    pub number: u32,
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyAnnotationBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub entries: Vec<LaidWardleyAnnotationEntry>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidWardleyForce {
    pub label: String,
    pub accelerator: bool,
    pub x: f64,
    pub y: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyLayout {
    pub map_x: f64,
    pub map_y: f64,
    pub map_w: f64,
    pub map_h: f64,
    pub stages: Vec<LaidWardleyStage>,
    pub nodes: Vec<LaidWardleyNode>,
    pub links: Vec<LaidWardleyLink>,
    pub pipelines: Vec<LaidWardleyPipeline>,
    pub evolutions: Vec<LaidWardleyEvolution>,
    pub notes: Vec<LaidWardleyNote>,
    pub annotations: Vec<LaidWardleyAnnotationMarker>,
    pub annotation_box: Option<LaidWardleyAnnotationBox>,
    pub forces: Vec<LaidWardleyForce>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidCynefinDomain {
    pub domain: CynefinDomain,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub ellipse: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidCynefinItem {
    pub domain: CynefinDomain,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidCynefinBoundary {
    pub points: Vec<Point>,
    pub cliff: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidCynefinTransition {
    pub from: CynefinDomain,
    pub to: CynefinDomain,
    pub label: Option<String>,
    pub points: Vec<Point>,
    pub label_at: Option<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CynefinLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub domains: Vec<LaidCynefinDomain>,
    pub items: Vec<LaidCynefinItem>,
    pub boundaries: Vec<LaidCynefinBoundary>,
    pub transitions: Vec<LaidCynefinTransition>,
    pub show_descriptions: bool,
    pub boundary_amplitude: f64,
    pub inner_pad: f64,
    pub header: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<PlacedNode>,
    pub edges: Vec<RoutedEdge>,
    pub groups: Vec<LaidGroup>,
    pub tree: Option<TreeLayout>,
    pub fishbone: Option<FishboneLayout>,
    pub venn: Option<VennLayout>,
    pub wardley: Option<WardleyLayout>,
    pub cynefin: Option<CynefinLayout>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub font_size: f64,
    pub node_pad_x: f64,
    pub node_pad_y: f64,
    pub min_node_width: f64,
    pub node_gap: f64,
    pub rank_gap: f64,
    pub group_pad: f64,
    pub margin: f64,
    pub tree_indent: f64,
    pub tree_row_pad_y: f64,
    pub tree_icon_size: f64,
    pub tree_icon_gap: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            node_pad_x: 16.0,
            node_pad_y: 10.0,
            min_node_width: 112.0,
            node_gap: 56.0,
            rank_gap: 72.0,
            group_pad: 16.0,
            margin: 24.0,
            tree_indent: 20.0,
            tree_row_pad_y: 6.0,
            tree_icon_size: 16.0,
            tree_icon_gap: 6.0,
        }
    }
}

pub fn approx_measure(text: &str, size: f64) -> (f64, f64) {
    let lines: Vec<&str> = text.lines().collect();
    let count = lines.len().max(1);
    let width = lines
        .iter()
        .map(|line| line.chars().count() as f64 * size * 0.58)
        .fold(0.0, f64::max);
    (width.max(size), count as f64 * size * 1.4)
}

pub fn layout(scene: &Scene, measure: Measure<'_>, options: Options) -> Layout {
    if let Some(cynefin) = &scene.cynefin {
        return layout_cynefin(cynefin, measure, options);
    }
    if let Some(wardley) = &scene.wardley {
        return layout_wardley(wardley, measure, options);
    }
    if let Some(venn) = &scene.venn {
        return layout_venn(venn, measure, options);
    }
    if let Some(fishbone) = &scene.fishbone {
        return layout_fishbone(fishbone, measure, options);
    }
    if let Some(tree) = &scene.tree {
        return layout_tree(tree, measure, options);
    }
    if scene.nodes.is_empty() {
        return Layout {
            width: 0.0,
            height: 0.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            groups: Vec::new(),
            tree: None,
            fishbone: None,
            venn: None,
            wardley: None,
            cynefin: None,
        };
    }
    let index: HashMap<&str, usize> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    let count = scene.nodes.len();
    let rank = compute_ranks(scene, &index, count);
    let rank_count = rank.iter().copied().max().unwrap_or(0) + 1;
    let sizes = node_sizes(scene, measure, options);
    let vertical = matches!(scene.direction, Direction::TopDown | Direction::BottomTop);
    if scene.family == "swimlane" {
        return layout_swimlane(scene, rank_count, &rank, &sizes, vertical, measure, options);
    }

    // Initial order preserves source order; barycenter passes reduce crossings.
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); rank_count];
    for (node, &r) in rank.iter().enumerate() {
        layers[r].push(node);
    }
    let mut position = vec![0.0f64; count];
    for layer in &layers {
        for (slot, &node) in layer.iter().enumerate() {
            position[node] = slot as f64;
        }
    }
    for pass in 0..4 {
        let direction: Vec<usize> = if pass % 2 == 0 {
            (0..rank_count).collect()
        } else {
            (0..rank_count).rev().collect()
        };
        for r in direction {
            let barycenter = |node: usize| {
                let mut sum = 0.0;
                let mut weight = 0.0;
                for edge in &scene.edges {
                    let other = if index.get(edge.from.as_str()) == Some(&node) {
                        index.get(edge.to.as_str()).copied()
                    } else if index.get(edge.to.as_str()) == Some(&node) {
                        index.get(edge.from.as_str()).copied()
                    } else {
                        None
                    };
                    if let Some(other) = other
                        && other != node
                    {
                        sum += position[other];
                        weight += 1.0;
                    }
                }
                if weight > 0.0 {
                    sum / weight
                } else {
                    position[node]
                }
            };
            layers[r].sort_by(|&a, &b| barycenter(a).total_cmp(&barycenter(b)));
            for (slot, &node) in layers[r].iter().enumerate() {
                position[node] = slot as f64;
            }
        }
    }

    let mut primary_extent = vec![0.0f64; rank_count];
    let mut cross_extent = vec![0.0f64; rank_count];
    for (r, layer) in layers.iter().enumerate() {
        for &node in layer {
            let (w, h) = sizes[node];
            let (primary, cross) = if vertical { (h, w) } else { (w, h) };
            primary_extent[r] = primary_extent[r].max(primary);
            cross_extent[r] += cross;
        }
        cross_extent[r] += options.node_gap * layer.len().saturating_sub(1) as f64;
    }
    let max_cross = cross_extent.iter().copied().fold(0.0, f64::max);
    let primary_total =
        primary_extent.iter().sum::<f64>() + options.rank_gap * rank_count.saturating_sub(1) as f64;

    let mut centers = vec![Point::new(0.0, 0.0); count];
    let mut primary_cursor = 0.0;
    for (r, layer) in layers.iter().enumerate() {
        let mut cross = (max_cross - cross_extent[r]) / 2.0;
        for &node in layer {
            let (w, h) = sizes[node];
            let node_cross = if vertical { w } else { h };
            let cross_center = cross + node_cross / 2.0;
            let primary_center = primary_cursor + primary_extent[r] / 2.0;
            centers[node] = if vertical {
                Point::new(cross_center, primary_center)
            } else {
                Point::new(primary_center, cross_center)
            };
            cross += node_cross + options.node_gap;
        }
        primary_cursor += primary_extent[r] + options.rank_gap;
    }
    if matches!(scene.direction, Direction::BottomTop)
        || matches!(scene.direction, Direction::RightLeft)
    {
        for center in &mut centers {
            if vertical {
                center.y = primary_total - center.y;
            } else {
                center.x = primary_total - center.x;
            }
        }
    }

    let mut placed: Vec<PlacedNode> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let (w, h) = sizes[i];
            let center = centers[i];
            let x = center.x - w / 2.0 + options.margin;
            let y = center.y - h / 2.0 + options.margin;
            PlacedNode {
                id: node.id.clone(),
                label: node.label.clone(),
                shape: node.shape,
                metadata: node.metadata.clone(),
                x,
                y,
                w,
                h,
            }
        })
        .collect();
    let width = if vertical { max_cross } else { primary_total } + options.margin * 2.0;
    let height = if vertical { primary_total } else { max_cross } + options.margin * 2.0;
    let by_id: HashMap<&str, usize> = placed
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();

    let (mut groups, _) = layout_groups(scene, &placed, &by_id, options, &HashMap::new());
    let mut edges = route_edges(scene, &placed, &by_id, &rank, vertical);
    // Keep group frames inside the canvas.
    if let Some(min_x) = groups
        .iter()
        .map(|g| g.x)
        .reduce(f64::min)
        .filter(|&x| x < 0.0)
    {
        let shift = -min_x + 2.0;
        for node in &mut placed {
            node.x += shift;
        }
        for group in &mut groups {
            group.x += shift;
        }
        for edge in &mut edges {
            for point in &mut edge.points {
                point.x += shift;
            }
            if let Some(point) = &mut edge.label_at {
                point.x += shift;
            }
        }
        return Layout {
            width: width + shift,
            height: height.max(groups.iter().map(|g| g.y + g.h + 8.0).fold(0.0, f64::max)),
            nodes: placed,
            edges,
            groups,
            tree: None,
            fishbone: None,
            venn: None,
            wardley: None,
            cynefin: None,
        };
    }
    Layout {
        width,
        height: height.max(groups.iter().map(|g| g.y + g.h + 8.0).fold(0.0, f64::max)),
        nodes: placed,
        edges,
        groups,
        tree: None,
        fishbone: None,
        venn: None,
        wardley: None,
        cynefin: None,
    }
}

fn layout_wardley(map: &crate::Wardley, measure: Measure<'_>, options: Options) -> Layout {
    let requested = map.size.unwrap_or((1100.0, 600.0));
    let (requested_w, requested_h) = if requested.0 > 0.0 && requested.1 > 0.0 {
        requested
    } else {
        (1100.0, 600.0)
    };
    let scale = (540.0 / requested_w)
        .min(430.0 / requested_h)
        .clamp(0.1, 1.0);
    let (map_w, map_h) = (requested_w * scale, requested_h * scale);
    let stages: Vec<LaidWardleyStage> = if map.stages.is_empty() {
        ["Genesis", "Custom", "Product", "Commodity"]
            .iter()
            .enumerate()
            .map(|(index, label)| LaidWardleyStage {
                label: (*label).to_owned(),
                dual: None,
                start: index as f64 / 4.0,
                end: (index + 1) as f64 / 4.0,
            })
            .collect()
    } else {
        let count = map.stages.len();
        let mut out = Vec::new();
        let mut start = 0.0f64;
        for (index, stage) in map.stages.iter().enumerate() {
            let default_end = (index + 1) as f64 / count as f64;
            let mut end = stage.boundary.unwrap_or(default_end);
            if end <= start + 0.005 {
                end = start + 0.01;
            }
            end = end.clamp(0.0, 1.0);
            out.push(LaidWardleyStage {
                label: stage.label.clone(),
                dual: stage.dual.clone(),
                start,
                end,
            });
            start = end;
        }
        out
    };
    let any_dual = stages.iter().any(|stage| stage.dual.is_some());
    let map_x = options.margin + options.font_size * 2.2;
    let map_y = options.margin + options.font_size * if any_dual { 3.4 } else { 1.9 };
    let width = map_x + map_w + options.margin;
    let height = map_y + map_h + options.margin + options.font_size * 1.2;
    let point = |visibility: f64, evolution: f64| {
        Point::new(
            map_x + evolution.clamp(0.0, 1.0) * map_w,
            map_y + (1.0 - visibility.clamp(0.0, 1.0)) * map_h,
        )
    };
    let label_h = options.font_size * 1.4;
    let mut nodes = Vec::new();
    for node in &map.nodes {
        let point = point(node.visibility, node.evolution);
        let (tw, _) = measure(&node.name, options.font_size);
        let (dx, dy) = node
            .label_offset
            .unwrap_or((options.font_size * 0.7, -options.font_size * 0.9));
        let label_x = (point.x + dx).clamp(map_x, (width - options.margin - tw).max(map_x));
        let label_y = (point.y + dy).clamp(map_y + label_h / 2.0, map_y + map_h - label_h / 2.0);
        nodes.push(LaidWardleyNode {
            name: node.name.clone(),
            kind: node.kind,
            x: point.x,
            y: point.y,
            label_x,
            label_y,
            w: tw,
            h: label_h,
            decorators: node.decorators.clone(),
        });
    }
    let mut pipelines = Vec::new();
    for node in &map.nodes {
        if node.pipeline.is_empty() {
            continue;
        }
        let y = point(node.visibility, node.evolution).y;
        let mut items = Vec::new();
        let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
        for (index, item) in node.pipeline.iter().enumerate() {
            let item_point = point(node.visibility, item.evolution);
            let (tw, _) = measure(&item.name, options.font_size);
            let label_x =
                (item_point.x - tw / 2.0).clamp(map_x, (width - options.margin - tw).max(map_x));
            let label_y = if index % 2 == 0 {
                (item_point.y - options.font_size * 0.9).max(map_y + label_h / 2.0)
            } else {
                (item_point.y + options.font_size * 0.9).min(map_y + map_h - label_h / 2.0)
            };
            min_x = min_x.min(item_point.x);
            max_x = max_x.max(item_point.x);
            items.push(LaidWardleyPipelineItem {
                name: item.name.clone(),
                x: item_point.x,
                y: item_point.y,
                label_x,
                label_y,
                w: tw,
                h: label_h,
            });
        }
        if min_x < max_x {
            pipelines.push(LaidWardleyPipeline {
                y,
                x1: min_x,
                x2: max_x,
                items,
            });
        }
    }
    let by_name: HashMap<&str, Point> = nodes
        .iter()
        .map(|node| (node.name.as_str(), Point::new(node.x, node.y)))
        .collect();
    let mut links = Vec::new();
    for link in &map.links {
        let (Some(&from), Some(&to)) = (
            by_name.get(link.from.as_str()),
            by_name.get(link.to.as_str()),
        ) else {
            continue;
        };
        let points = vec![from, to];
        let label_at = link.label.as_ref().map(|_| midpoint(&points));
        links.push(LaidWardleyLink {
            from: link.from.clone(),
            to: link.to.clone(),
            kind: link.kind,
            points,
            label: link.label.clone(),
            label_at,
        });
    }
    let evolutions = map
        .nodes
        .iter()
        .filter_map(|node| {
            node.evolved_to.map(|target| LaidWardleyEvolution {
                points: [
                    point(node.visibility, node.evolution),
                    point(node.visibility, target),
                ],
            })
        })
        .collect();
    let mut notes = Vec::new();
    for note in &map.notes {
        let (tw, th) = measure(&note.text, options.font_size);
        let w = (tw + options.node_pad_x * 1.5).max(70.0);
        let h = (th + options.node_pad_y).max(30.0);
        let note_point = point(note.visibility, note.evolution);
        let x =
            (note_point.x - w / 2.0).clamp(map_x + 4.0, (map_x + map_w - w - 4.0).max(map_x + 4.0));
        let y =
            (note_point.y - h / 2.0).clamp(map_y + 4.0, (map_y + map_h - h - 4.0).max(map_y + 4.0));
        notes.push(LaidWardleyNote {
            text: note.text.clone(),
            x,
            y,
            w,
            h,
        });
    }
    let mut forces = Vec::new();
    for force in &map.forces {
        let force_point = point(force.visibility, force.evolution);
        let (tw, _) = measure(&force.label, options.font_size);
        let label_x = (force_point.x + options.font_size * 1.2)
            .clamp(map_x, (width - options.margin - tw).max(map_x));
        let label_y = (force_point.y - options.font_size * 0.9)
            .clamp(map_y + label_h / 2.0, map_y + map_h - label_h / 2.0);
        forces.push(LaidWardleyForce {
            label: force.label.clone(),
            accelerator: force.accelerator,
            x: force_point.x,
            y: force_point.y,
            label_x,
            label_y,
            w: tw,
            h: label_h,
        });
    }
    let annotations = map
        .annotations
        .iter()
        .map(|annotation| {
            let marker = point(annotation.visibility, annotation.evolution);
            LaidWardleyAnnotationMarker {
                number: annotation.number,
                x: marker.x,
                y: marker.y,
            }
        })
        .collect();
    let annotation_box = if map.annotations.is_empty() {
        None
    } else {
        let row_h = options.font_size * 1.5;
        let pad = options.font_size * 0.65;
        let number_w = options.font_size * 1.5;
        let rows: Vec<(u32, String, f64)> = map
            .annotations
            .iter()
            .map(|annotation| {
                (
                    annotation.number,
                    annotation.text.clone(),
                    measure(&annotation.text, options.font_size).0,
                )
            })
            .collect();
        let max_text = rows.iter().map(|row| row.2).fold(0.0, f64::max);
        let box_w = max_text + number_w + pad * 2.0 + 8.0;
        let box_h = rows.len() as f64 * row_h + pad * 2.0;
        let (base_x, base_y) = map.annotation_box.map_or(
            (map_x + 8.0, map_y + map_h - box_h - 8.0),
            |(visibility, evolution)| {
                let anchor = point(visibility, evolution);
                (anchor.x, anchor.y)
            },
        );
        let bx = base_x.clamp(map_x + 4.0, (map_x + map_w - box_w - 4.0).max(map_x + 4.0));
        let by = base_y.clamp(map_y + 4.0, (map_y + map_h - box_h - 4.0).max(map_y + 4.0));
        let entries = rows
            .into_iter()
            .enumerate()
            .map(|(index, (number, text, tw))| LaidWardleyAnnotationEntry {
                number,
                text,
                x: bx + pad + number_w,
                y: by + pad + row_h * (index as f64 + 0.5),
                w: tw,
            })
            .collect();
        Some(LaidWardleyAnnotationBox {
            x: bx,
            y: by,
            w: box_w,
            h: box_h,
            entries,
        })
    };
    Layout {
        width,
        height,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        tree: None,
        fishbone: None,
        venn: None,
        wardley: Some(WardleyLayout {
            map_x,
            map_y,
            map_w,
            map_h,
            stages,
            nodes,
            links,
            pipelines,
            evolutions,
            notes,
            annotations,
            annotation_box,
            forces,
        }),
        cynefin: None,
    }
}

fn layout_cynefin(cynefin: &crate::Cynefin, measure: Measure<'_>, options: Options) -> Layout {
    let requested_w = cynefin.width.filter(|value| *value > 0.0).unwrap_or(800.0);
    let requested_h = cynefin.height.filter(|value| *value > 0.0).unwrap_or(600.0);
    let scale = (540.0 / requested_w)
        .min(390.0 / requested_h)
        .clamp(0.1, 1.0);
    let (w, h) = (requested_w * scale, requested_h * scale);
    let x = options.margin;
    let y = options.margin;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    // Keep a clean corridor between quadrants so the wavy boundary and the
    // cliff read as their own lines instead of sitting on top of panel borders.
    let amplitude = cynefin.boundary_amplitude * scale;
    let corridor = (amplitude.abs() * 2.6).max(options.font_size * 1.5);
    let panel_w = ((w - corridor) / 2.0).max(1.0);
    let panel_h = ((h - corridor) / 2.0).max(1.0);
    let left_x = x;
    let right_x = cx + corridor / 2.0;
    let top_y = y;
    let bottom_y = cy + corridor / 2.0;
    let rx = (w * 0.16).clamp(64.0, w * 0.23);
    let ry = (h * 0.18).clamp(54.0, h * 0.26);
    let domains = vec![
        LaidCynefinDomain {
            domain: CynefinDomain::Complex,
            x: left_x,
            y: top_y,
            w: panel_w,
            h: panel_h,
            ellipse: false,
        },
        LaidCynefinDomain {
            domain: CynefinDomain::Complicated,
            x: right_x,
            y: top_y,
            w: panel_w,
            h: panel_h,
            ellipse: false,
        },
        LaidCynefinDomain {
            domain: CynefinDomain::Clear,
            x: right_x,
            y: bottom_y,
            w: panel_w,
            h: panel_h,
            ellipse: false,
        },
        LaidCynefinDomain {
            domain: CynefinDomain::Chaotic,
            x: left_x,
            y: bottom_y,
            w: panel_w,
            h: panel_h,
            ellipse: false,
        },
        LaidCynefinDomain {
            domain: CynefinDomain::Confusion,
            x: cx - rx,
            y: cy - ry,
            w: rx * 2.0,
            h: ry * 2.0,
            ellipse: true,
        },
    ];
    let item_h = options.font_size * 1.45;
    let item_gap = options.font_size * 0.45;
    let pad_x = options.font_size * 0.75;
    let step = item_h + item_gap;
    let inner = (cynefin.padding.unwrap_or(40.0) * scale).max(options.font_size * 0.8);
    let header = if cynefin.show_descriptions {
        options.font_size * 4.2
    } else {
        options.font_size * 2.0
    };
    let mut items = Vec::new();
    for domain in [
        CynefinDomain::Complex,
        CynefinDomain::Complicated,
        CynefinDomain::Clear,
        CynefinDomain::Chaotic,
    ] {
        let labels = cynefin.items.get(&domain).map(Vec::as_slice).unwrap_or(&[]);
        let area = domains.iter().find(|entry| entry.domain == domain).unwrap();
        let area_w = area.w - inner * 2.0;
        let start_y = area.y + inner + header;
        for (index, label) in labels.iter().enumerate() {
            let (tw, _) = measure(label, options.font_size);
            let badge_w = (tw + pad_x * 2.0).min(area_w.max(40.0));
            items.push(LaidCynefinItem {
                domain,
                label: label.clone(),
                x: area.x + inner,
                y: start_y + index as f64 * step,
                w: badge_w,
                h: item_h,
            });
        }
    }
    let mut confusion_labels: Vec<String> = cynefin
        .items
        .get(&CynefinDomain::Confusion)
        .cloned()
        .unwrap_or_default();
    if confusion_labels.len() > 3 {
        let hidden = confusion_labels.len() - 3;
        confusion_labels.truncate(3);
        confusion_labels.push(format!("+{hidden} more"));
    }
    if !confusion_labels.is_empty() {
        let max_w = (rx * 2.0 - inner).max(40.0);
        let top = cy - ry + options.font_size * 1.9;
        let available = (cy + ry - inner * 0.6 - top).max(step);
        let row_step = step.min(available / confusion_labels.len() as f64);
        for (index, label) in confusion_labels.iter().enumerate() {
            let (tw, _) = measure(label, options.font_size);
            let badge_w = (tw + pad_x * 2.0).min(max_w);
            items.push(LaidCynefinItem {
                domain: CynefinDomain::Confusion,
                label: label.clone(),
                x: cx - badge_w / 2.0,
                y: top + index as f64 * row_step,
                w: badge_w,
                h: item_h.min(row_step.max(options.font_size * 1.15)),
            });
        }
    }
    let mut boundaries = Vec::new();
    let steps = 24;
    let wave = (0..=steps)
        .map(|index| {
            let t = index as f64 / steps as f64;
            Point::new(
                cx + (t * std::f64::consts::TAU * 2.0).sin() * amplitude,
                top_y + (cy - top_y) * t,
            )
        })
        .collect();
    boundaries.push(LaidCynefinBoundary {
        points: wave,
        cliff: false,
    });
    let cliff_steps = 14;
    let cliff_amp = amplitude * 1.25;
    let cliff = (0..=cliff_steps)
        .map(|index| {
            let t = index as f64 / cliff_steps as f64;
            let dx = if index == 0 || index == cliff_steps {
                0.0
            } else if index % 2 == 0 {
                -cliff_amp
            } else {
                cliff_amp
            };
            Point::new(cx + dx, cy + (y + h - cy) * t)
        })
        .collect();
    boundaries.push(LaidCynefinBoundary {
        points: cliff,
        cliff: true,
    });
    let mut occupied: Vec<Bounds> = items
        .iter()
        .map(|item| {
            (
                item.x - 2.0,
                item.y - 2.0,
                item.x + item.w + 2.0,
                item.y + item.h + 2.0,
            )
        })
        .collect();
    let mut transitions = Vec::new();
    for transition in &cynefin.transitions {
        let Some(from) = domains.iter().find(|entry| entry.domain == transition.from) else {
            continue;
        };
        let Some(to) = domains.iter().find(|entry| entry.domain == transition.to) else {
            continue;
        };
        let (fcx, fcy) = (from.x + from.w / 2.0, from.y + from.h / 2.0);
        let (tcx, tcy) = (to.x + to.w / 2.0, to.y + to.h / 2.0);
        let (dx, dy) = (tcx - fcx, tcy - fcy);
        if dx.hypot(dy) < 0.01 {
            continue;
        }
        let start = Point::new(fcx, fcy);
        let end = Point::new(tcx, tcy);
        let points = vec![start, end];
        let label_at = transition.label.as_ref().map(|label| {
            let (tw, _) = measure(label, options.font_size);
            let pad = options.font_size * 0.65;
            let w = tw + pad * 2.0;
            let h = options.font_size * 1.4;
            let base = midpoint(&points);
            let mut chosen = None;
            'candidates: for offset in [1.5, -1.5, 2.4, 0.0] {
                for fraction in [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74] {
                    let candidate = Point::new(
                        start.x + (end.x - start.x) * fraction,
                        start.y + (end.y - start.y) * fraction + options.font_size * offset,
                    );
                    let rect = (
                        candidate.x - w / 2.0 - 2.0,
                        candidate.y - h / 2.0 - 2.0,
                        candidate.x + w / 2.0 + 2.0,
                        candidate.y + h / 2.0 + 2.0,
                    );
                    let collides = occupied.iter().any(|&(x0, y0, x1, y1)| {
                        rect.2 > x0 && rect.0 < x1 && rect.3 > y0 && rect.1 < y1
                    });
                    if !collides {
                        chosen = Some(candidate);
                        occupied.push(rect);
                        break 'candidates;
                    }
                }
            }
            chosen.unwrap_or_else(|| Point::new(base.x, base.y + options.font_size * 1.5))
        });
        transitions.push(LaidCynefinTransition {
            from: transition.from,
            to: transition.to,
            label: transition.label.clone(),
            points,
            label_at,
        });
    }
    Layout {
        width: x + w + options.margin,
        height: y + h + options.margin,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        tree: None,
        fishbone: None,
        venn: None,
        wardley: None,
        cynefin: Some(CynefinLayout {
            x,
            y,
            w,
            h,
            domains,
            items,
            boundaries,
            transitions,
            show_descriptions: cynefin.show_descriptions,
            boundary_amplitude: amplitude,
            inner_pad: inner,
            header,
        }),
    }
}

fn venn_region_point(
    circles: &[VennCircle],
    members: &[usize],
    exclude: &[usize],
    block: (f64, f64),
    occupied: &[Bounds],
) -> Option<Point> {
    let mut bounds: Option<(f64, f64, f64, f64)> = None;
    for &index in members {
        let circle = &circles[index];
        let next = (
            circle.x - circle.r,
            circle.y - circle.r,
            circle.x + circle.r,
            circle.y + circle.r,
        );
        bounds = Some(bounds.map_or(next, |(x0, y0, x1, y1)| {
            (
                x0.min(next.0),
                y0.min(next.1),
                x1.max(next.2),
                y1.max(next.3),
            )
        }));
    }
    let (x0, y0, x1, y1) = bounds?;
    let step = 4.0;
    let mut best: Option<(f64, Point)> = None;
    let mut x = x0;
    while x <= x1 {
        let mut y = y0;
        while y <= y1 {
            let point = Point::new(x, y);
            let mut min_clear = f64::INFINITY;
            let mut inside = true;
            for &index in members {
                let circle = &circles[index];
                let clear = circle.r - (point.x - circle.x).hypot(point.y - circle.y);
                if clear < 1.0 {
                    inside = false;
                    break;
                }
                min_clear = min_clear.min(clear);
            }
            if inside {
                let mut in_excluded = false;
                let mut exclusion_clear = f64::INFINITY;
                for &index in exclude {
                    let circle = &circles[index];
                    let gap = (point.x - circle.x).hypot(point.y - circle.y) - circle.r;
                    if gap <= 1.0 {
                        in_excluded = true;
                        break;
                    }
                    exclusion_clear = exclusion_clear.min(gap);
                }
                let base = if in_excluded {
                    min_clear * 0.05
                } else {
                    10_000.0 + min_clear + exclusion_clear.min(50.0)
                };
                let (block_w, block_h) = block;
                let pad = 4.0;
                let box_ = (
                    point.x - block_w / 2.0 - pad,
                    point.y - block_h / 2.0 - pad,
                    point.x + block_w / 2.0 + pad,
                    point.y + block_h / 2.0 + pad,
                );
                let mut overlap = 0.0;
                for &(x0, y0, x1, y1) in occupied {
                    let width = (x1.min(box_.2) - x0.max(box_.0)).max(0.0);
                    let height = (y1.min(box_.3) - y0.max(box_.1)).max(0.0);
                    overlap += width * height;
                }
                let score = base - overlap * 1000.0;
                if best.as_ref().is_none_or(|(current, _)| score > *current) {
                    best = Some((score, point));
                }
            }
            y += step;
        }
        x += step;
    }
    best.map(|(_, point)| point)
}

fn layout_venn(venn: &crate::Venn, measure: Measure<'_>, options: Options) -> Layout {
    let n = venn.sets.len();
    if n == 0 {
        return Layout {
            width: 0.0,
            height: 0.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            groups: Vec::new(),
            tree: None,
            fishbone: None,
            venn: Some(VennLayout {
                circles: Vec::new(),
                items: Vec::new(),
            }),
            wardley: None,
            cynefin: None,
        };
    }
    let mut block_widths = vec![0.0f64; n];
    let mut extra_width = 0.0f64;
    for (index, set) in venn.sets.iter().enumerate() {
        let (label_w, _) = measure(&set.label, options.font_size);
        let mut widest = label_w;
        for text in &set.texts {
            widest = widest.max(measure(&text.label, options.font_size).0);
        }
        block_widths[index] = widest;
    }
    for union in &venn.unions {
        extra_width = extra_width.max(measure(&union.label, options.font_size).0);
        for text in &union.texts {
            extra_width = extra_width.max(measure(&text.label, options.font_size).0);
        }
    }
    let sizes: Vec<Option<f64>> = venn.sets.iter().map(|set| set.size).collect();
    let reference = sizes
        .iter()
        .flatten()
        .copied()
        .filter(|value| *value > 0.0)
        .fold(0.0, f64::max);
    let extra_radius = extra_width * 0.55 + 20.0;
    let mut radii = Vec::with_capacity(n);
    for width in &block_widths {
        let base = (width * 0.65 + 26.0).max(82.0).max(extra_radius).min(150.0);
        radii.push(base);
    }
    for (index, size) in sizes.iter().enumerate() {
        if let Some(size) = size.filter(|value| *value > 0.0)
            && reference > 0.0
        {
            let factor = (size / reference).sqrt().clamp(0.78, 1.25);
            radii[index] *= factor;
        }
    }
    let average = radii.iter().sum::<f64>() / n as f64;
    let mut centers = vec![(0.0f64, 0.0f64); n];
    match n {
        1 => {}
        2 => {
            let distance = radii[0].min(radii[1]) * 0.95;
            centers[0] = (-distance / 2.0, 0.0);
            centers[1] = (distance / 2.0, 0.0);
        }
        3 => {
            centers[0] = (0.0, -0.55 * average);
            centers[1] = (-0.48 * average, 0.30 * average);
            centers[2] = (0.48 * average, 0.30 * average);
        }
        _ => {
            let ring = average * 0.55;
            for (index, center) in centers.iter_mut().enumerate() {
                let angle =
                    -std::f64::consts::FRAC_PI_2 + index as f64 * std::f64::consts::TAU / n as f64;
                *center = (ring * angle.cos(), ring * angle.sin());
            }
        }
    }
    let min_x = centers
        .iter()
        .zip(&radii)
        .map(|((x, _), radius)| x - radius)
        .fold(f64::INFINITY, f64::min);
    let min_y = centers
        .iter()
        .zip(&radii)
        .map(|((_, y), radius)| y - radius)
        .fold(f64::INFINITY, f64::min);
    let max_x = centers
        .iter()
        .zip(&radii)
        .map(|((x, _), radius)| x + radius)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_y = centers
        .iter()
        .zip(&radii)
        .map(|((_, y), radius)| y + radius)
        .fold(f64::NEG_INFINITY, f64::max);
    let offset_x = options.margin - min_x;
    let offset_y = options.margin - min_y;
    let width = max_x - min_x + options.margin * 2.0;
    let height = max_y - min_y + options.margin * 2.0;
    let circles: Vec<VennCircle> = venn
        .sets
        .iter()
        .enumerate()
        .map(|(index, set)| VennCircle {
            id: set.id.clone(),
            label: set.label.clone(),
            x: centers[index].0 + offset_x,
            y: centers[index].1 + offset_y,
            r: radii[index],
            hue: index,
        })
        .collect();
    let row_h = options.font_size * 1.5;
    let mut items: Vec<VennItem> = Vec::new();
    let mut occupied: Vec<Bounds> = Vec::new();
    for (index, set) in venn.sets.iter().enumerate() {
        let exclude: Vec<usize> = (0..n).filter(|&other| other != index).collect();
        let mut rows = vec![(set.label.clone(), VennItemKind::SetLabel)];
        rows.extend(
            set.texts
                .iter()
                .map(|text| (text.label.clone(), VennItemKind::SetText)),
        );
        let widths: Vec<f64> = rows
            .iter()
            .map(|(label, _)| measure(label, options.font_size).0)
            .collect();
        let block_w = widths.iter().copied().fold(0.0, f64::max);
        let total_h = rows.len() as f64 * row_h;
        let anchor = venn_region_point(&circles, &[index], &exclude, (block_w, total_h), &occupied)
            .unwrap_or_else(|| Point::new(circles[index].x, circles[index].y));
        let top = anchor.y - total_h / 2.0;
        occupied.push((
            anchor.x - block_w / 2.0,
            top,
            anchor.x + block_w / 2.0,
            top + total_h,
        ));
        for (row, ((label, kind), width)) in rows.into_iter().zip(widths).enumerate() {
            items.push(VennItem {
                label,
                kind,
                hue: index,
                x: anchor.x,
                y: top + row_h * (row as f64 + 0.5),
                w: width,
                h: row_h,
            });
        }
    }
    for union in &venn.unions {
        let members: Vec<usize> = union
            .members
            .iter()
            .filter_map(|id| venn.sets.iter().position(|set| &set.id == id))
            .collect();
        if members.len() < 2 {
            continue;
        }
        let exclude: Vec<usize> = (0..n).filter(|index| !members.contains(index)).collect();
        let hue = members[0];
        let mut rows = vec![(union.label.clone(), VennItemKind::UnionLabel)];
        rows.extend(
            union
                .texts
                .iter()
                .map(|text| (text.label.clone(), VennItemKind::UnionText)),
        );
        let widths: Vec<f64> = rows
            .iter()
            .map(|(label, _)| measure(label, options.font_size).0)
            .collect();
        let block_w = widths.iter().copied().fold(0.0, f64::max);
        let total_h = rows.len() as f64 * row_h;
        let anchor = venn_region_point(&circles, &members, &exclude, (block_w, total_h), &occupied)
            .unwrap_or_else(|| {
                let x = members.iter().map(|&index| circles[index].x).sum::<f64>()
                    / members.len() as f64;
                let y = members.iter().map(|&index| circles[index].y).sum::<f64>()
                    / members.len() as f64;
                Point::new(x, y)
            });
        let top = anchor.y - total_h / 2.0;
        occupied.push((
            anchor.x - block_w / 2.0,
            top,
            anchor.x + block_w / 2.0,
            top + total_h,
        ));
        for (row, ((label, kind), width)) in rows.into_iter().zip(widths).enumerate() {
            items.push(VennItem {
                label,
                kind,
                hue,
                x: anchor.x,
                y: top + row_h * (row as f64 + 0.5),
                w: width,
                h: row_h,
            });
        }
    }
    Layout {
        width,
        height,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        tree: None,
        fishbone: None,
        venn: Some(VennLayout { circles, items }),
        wardley: None,
        cynefin: None,
    }
}

fn flatten_causes(node: &crate::FishboneNode, level: usize, out: &mut Vec<(usize, String)>) {
    for child in &node.children {
        out.push((level, child.label.clone()));
        flatten_causes(child, level + 1, out);
    }
}

fn layout_fishbone(fishbone: &crate::Fishbone, measure: Measure<'_>, options: Options) -> Layout {
    let gap = options.font_size * 0.75;
    let bone_dx = options.font_size * 3.0;
    let row_h = options.font_size * 1.55;
    let category_h = options.font_size * 1.5;
    let min_bone = options.font_size * 4.0;
    let indent_step = options.font_size * 1.2;
    let (event_w, event_h) = measure(&fishbone.event, options.font_size);
    let head_w = (event_w + options.node_pad_x * 2.0).max(112.0);
    let head_h = (event_h + options.node_pad_y * 2.0).max(44.0);
    struct BranchSpec {
        label: String,
        rows: Vec<(usize, String, f64, f64)>,
        label_w: f64,
        col_w: f64,
        bone_h: f64,
        block_h: f64,
        side_up: bool,
    }
    let mut specs = Vec::new();
    for (index, branch) in fishbone.branches.iter().enumerate() {
        let (label_w, _) = measure(&branch.label, options.font_size);
        let mut rows = Vec::new();
        flatten_causes(branch, 0, &mut rows);
        let mut measured_rows = Vec::new();
        let mut max_row_w = 0.0f64;
        for (level, label) in rows {
            let (tw, _) = measure(&label, options.font_size);
            let indent = level as f64 * indent_step;
            max_row_w = max_row_w.max(tw + indent);
            measured_rows.push((level, label, tw, indent));
        }
        let block_h = measured_rows.len() as f64 * row_h;
        let col_w = (label_w + gap * 2.0)
            .max(label_w / 2.0 + bone_dx + gap)
            .max(max_row_w + bone_dx + gap * 3.0);
        let bone_h = (block_h + gap * 2.0).max(min_bone);
        specs.push(BranchSpec {
            label: branch.label.clone(),
            rows: measured_rows,
            label_w,
            col_w,
            bone_h,
            block_h,
            side_up: index % 2 == 0,
        });
    }
    let top_h = specs
        .iter()
        .filter(|spec| spec.side_up)
        .map(|spec| spec.bone_h + category_h + gap * 0.5)
        .fold(0.0, f64::max);
    let bottom_h = specs
        .iter()
        .filter(|spec| !spec.side_up)
        .map(|spec| spec.bone_h + category_h + gap * 0.5)
        .fold(0.0, f64::max);
    let spine_y = options.margin + top_h.max(head_h / 2.0 + gap) + gap;
    let head_x = options.margin + specs.iter().map(|spec| spec.col_w).sum::<f64>() + gap * 1.5;
    let width = head_x + head_w + options.margin;
    let height = spine_y + bottom_h.max(head_h / 2.0 + gap) + options.margin;
    let mut links = vec![FishboneLink {
        points: vec![
            Point::new(options.margin, spine_y),
            Point::new(head_x, spine_y),
        ],
        branch: None,
    }];
    let mut items = vec![FishboneItem {
        label: fishbone.event.clone(),
        kind: FishboneKind::Event,
        level: 0,
        branch: 0,
        x: head_x,
        y: spine_y - head_h / 2.0,
        w: head_w,
        h: head_h,
    }];
    let mut cursor = options.margin;
    for (index, spec) in specs.iter().enumerate() {
        let anchor_x = cursor + spec.col_w - gap;
        let tip_x = anchor_x - bone_dx;
        let sign = if spec.side_up { -1.0 } else { 1.0 };
        let tip_y = spine_y + sign * spec.bone_h;
        links.push(FishboneLink {
            points: vec![Point::new(anchor_x, spine_y), Point::new(tip_x, tip_y)],
            branch: Some(index),
        });
        items.push(FishboneItem {
            label: spec.label.clone(),
            kind: FishboneKind::Category,
            level: 1,
            branch: index,
            x: tip_x - spec.label_w / 2.0,
            y: if spec.side_up {
                tip_y - category_h / 2.0 - gap * 0.4
            } else {
                tip_y + category_h / 2.0 + gap * 0.4
            },
            w: spec.label_w,
            h: category_h,
        });
        let area_top = if spec.side_up {
            tip_y + gap * 0.5
        } else {
            tip_y - gap * 0.5 - spec.block_h
        };
        for (row_index, (level, label, text_w, indent)) in spec.rows.iter().enumerate() {
            let y = area_top + row_index as f64 * row_h + row_h / 2.0;
            let t = ((y - spine_y) / (tip_y - spine_y)).abs().clamp(0.0, 1.0);
            let bone_x = anchor_x + (tip_x - anchor_x) * t;
            let row_right = bone_x - gap;
            let row_left = row_right - (*indent + *text_w);
            items.push(FishboneItem {
                label: label.clone(),
                kind: FishboneKind::Cause,
                level: level + 2,
                branch: index,
                x: row_left + *indent,
                y,
                w: *text_w,
                h: row_h,
            });
            if *level == 0 {
                links.push(FishboneLink {
                    points: vec![Point::new(bone_x, y), Point::new(row_right, y)],
                    branch: Some(index),
                });
            } else {
                let dash_left = row_left + *indent - gap * 0.7;
                links.push(FishboneLink {
                    points: vec![
                        Point::new(dash_left, y),
                        Point::new(dash_left + gap * 0.45, y),
                    ],
                    branch: Some(index),
                });
            }
        }
        cursor += spec.col_w;
    }
    Layout {
        width,
        height,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        tree: None,
        fishbone: Some(FishboneLayout { items, links }),
        venn: None,
        wardley: None,
        cynefin: None,
    }
}

fn layout_tree(tree: &crate::Tree, measure: Measure<'_>, options: Options) -> Layout {
    if tree.items.is_empty() {
        return Layout {
            width: 0.0,
            height: 0.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            groups: Vec::new(),
            tree: Some(TreeLayout {
                items: Vec::new(),
                links: Vec::new(),
            }),
            fishbone: None,
            venn: None,
            wardley: None,
            cynefin: None,
        };
    }
    let gap = options.font_size;
    let mut measured = Vec::with_capacity(tree.items.len());
    let mut row_h = options.font_size * 1.4;
    for item in &tree.items {
        let (label_w, label_h) = measure(&item.label, options.font_size);
        let (description_w, description_h) = item
            .description
            .as_ref()
            .map_or((0.0, 0.0), |text| measure(text, options.font_size));
        row_h = row_h.max(label_h.max(description_h));
        measured.push((label_w, description_w));
    }
    row_h = row_h.max(if tree.items.iter().any(|item| item.icon.is_some()) {
        options.tree_icon_size
    } else {
        0.0
    }) + options.tree_row_pad_y * 2.0;
    let mut parents = Vec::with_capacity(tree.items.len());
    let mut stack: Vec<usize> = Vec::new();
    for (index, item) in tree.items.iter().enumerate() {
        let depth = item.depth.min(stack.len());
        let parent = if depth > 0 {
            stack.get(depth - 1).copied()
        } else {
            None
        };
        stack.truncate(depth);
        stack.push(index);
        parents.push((depth, parent));
    }
    let mut items = Vec::with_capacity(tree.items.len());
    let mut max_width = 0.0f64;
    for (index, item) in tree.items.iter().enumerate() {
        let (depth, parent) = parents[index];
        let x = options.margin + depth as f64 * options.tree_indent;
        let y = options.margin + index as f64 * row_h;
        let (icon_x, label_x) = if item.icon.is_some() {
            (Some(x), x + options.tree_icon_size + options.tree_icon_gap)
        } else {
            (None, x)
        };
        let (label_w, description_w) = measured[index];
        let description_x = item.description.as_ref().map(|_| label_x + label_w + gap);
        let end = description_x.map_or(label_x + label_w, |description_x| {
            description_x + description_w
        });
        max_width = max_width.max(end);
        items.push(PlacedTreeItem {
            id: item.id.clone(),
            label: item.label.clone(),
            description: item.description.clone(),
            icon: item.icon.clone(),
            directory: item.directory,
            highlight: item.classes.iter().any(|class| class == "highlight"),
            depth,
            parent,
            x,
            y,
            w: end - x,
            h: row_h,
            icon_x,
            icon_size: options.tree_icon_size,
            label_x,
            label_w,
            description_x,
            description_w,
        });
    }
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    for (index, item) in items.iter().enumerate() {
        if let Some(parent) = item.parent {
            children[parent].push(index);
        }
    }
    let mut links = Vec::new();
    for (parent, kids) in children.iter().enumerate() {
        let Some(&last) = kids.last() else { continue };
        let parent_y = items[parent].y + items[parent].h / 2.0;
        let last_y = items[last].y + items[last].h / 2.0;
        let spine_x = items[parent].x + options.tree_indent / 2.0;
        links.push(TreeLink {
            points: vec![Point::new(spine_x, parent_y), Point::new(spine_x, last_y)],
        });
        for &child in kids {
            let child_y = items[child].y + items[child].h / 2.0;
            links.push(TreeLink {
                points: vec![
                    Point::new(spine_x, child_y),
                    Point::new(items[child].x, child_y),
                ],
            });
        }
    }
    Layout {
        width: max_width + options.margin,
        height: row_h * items.len() as f64 + options.margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        tree: Some(TreeLayout { items, links }),
        fishbone: None,
        venn: None,
        wardley: None,
        cynefin: None,
    }
}

fn compute_ranks(scene: &Scene, index: &HashMap<&str, usize>, count: usize) -> Vec<usize> {
    let mut rank = vec![0usize; count];
    let mut adjacency = vec![Vec::new(); count];
    let mut indegree = vec![0usize; count];
    for edge in &scene.edges {
        let (Some(&from), Some(&to)) = (index.get(edge.from.as_str()), index.get(edge.to.as_str()))
        else {
            continue;
        };
        if from == to {
            continue;
        }
        adjacency[from].push(to);
        indegree[to] += 1;
    }
    let mut queue: VecDeque<usize> = (0..count).filter(|&i| indegree[i] == 0).collect();
    let mut processed = vec![false; count];
    while let Some(from) = queue.pop_front() {
        processed[from] = true;
        for &to in &adjacency[from] {
            rank[to] = rank[to].max(rank[from] + 1);
            indegree[to] -= 1;
            if indegree[to] == 0 {
                queue.push_back(to);
            }
        }
    }
    let base = rank.iter().copied().max().unwrap_or(0) + 1;
    let remaining: Vec<usize> = (0..count).filter(|&i| !processed[i]).collect();
    for (offset, &node) in remaining.iter().enumerate() {
        rank[node] = base + offset;
    }
    rank
}

fn node_sizes(scene: &Scene, measure: Measure<'_>, options: Options) -> Vec<(f64, f64)> {
    scene
        .nodes
        .iter()
        .map(|node| {
            let (tw, th) = measure(&node.label, options.font_size);
            if let Some(kind) = node.metadata.get("uc_kind") {
                let stereotype = node.metadata.get("uc_stereotype");
                let stereotype_h = if stereotype.is_some() {
                    options.font_size * 1.2
                } else {
                    0.0
                };
                match kind.as_str() {
                    "actor" => {
                        let label_h = options.font_size * 1.4 + stereotype_h;
                        let glyph_h = options.font_size * 3.5;
                        let w = (tw + options.node_pad_x * 2.0)
                            .max((options.min_node_width * 0.75).max(64.0));
                        return (w, glyph_h + label_h + options.node_pad_y * 0.4);
                    }
                    "note" => {
                        return (
                            (tw + options.node_pad_x * 2.0).max(120.0),
                            (th + options.node_pad_y * 2.0).max(40.0),
                        );
                    }
                    "json" => {
                        let row_h = options.font_size * 1.5;
                        let rows: Vec<&str> = node
                            .metadata
                            .get("uc_rows")
                            .map_or("", String::as_str)
                            .lines()
                            .collect();
                        let mut widest = tw;
                        for row in &rows {
                            let (key, value) = row.split_once('\t').unwrap_or((row, ""));
                            let (kw, _) = measure(key, options.font_size);
                            let (vw, _) = measure(value, options.font_size);
                            widest = widest.max(kw + options.font_size + vw);
                        }
                        return (
                            (widest + options.node_pad_x * 2.0).max(180.0),
                            row_h * (rows.len().max(1) + 1) as f64 + options.node_pad_y * 2.0,
                        );
                    }
                    _ => {
                        let mut widest = tw;
                        let mut text_h = th;
                        if let Some(text) = stereotype {
                            let (sw, sh) = measure(&format!("<<{text}>>"), options.font_size * 0.9);
                            widest = widest.max(sw);
                            text_h = sh + options.font_size * 1.2;
                        }
                        return (
                            (widest + options.node_pad_x * 2.0).max(120.0),
                            (text_h + options.node_pad_y * 2.0).max(44.0),
                        );
                    }
                }
            }
            let mut w = (tw + options.node_pad_x * 2.0).max(options.min_node_width);
            let mut h =
                (th + options.node_pad_y * 2.0).max(options.font_size * 2.0 + options.node_pad_y);
            match node.shape {
                Shape::Circle | Shape::DoubleCircle => {
                    let d = w.max(h).max(56.0);
                    w = d;
                    h = d;
                }
                Shape::Diamond => {
                    w += options.node_pad_x;
                    h += options.node_pad_y;
                }
                _ => {}
            }
            (w, h)
        })
        .collect()
}

fn route_edges(
    scene: &Scene,
    placed: &[PlacedNode],
    by_id: &HashMap<&str, usize>,
    rank: &[usize],
    vertical: bool,
) -> Vec<RoutedEdge> {
    let mut edges = Vec::new();
    for edge in &scene.edges {
        let (Some(&from), Some(&to)) = (by_id.get(edge.from.as_str()), by_id.get(edge.to.as_str()))
        else {
            continue;
        };
        let (a, b) = (&placed[from], &placed[to]);
        let order = rank[from].cmp(&rank[to]);
        let (mut points, mut label_at) = route(a, b, vertical, order);
        if order != std::cmp::Ordering::Equal
            && path_hits_node(&points, a, b, placed)
            && let Some(detour) = route_detour(a, b, vertical, order, placed)
        {
            label_at = Some(midpoint(&detour));
            points = detour;
        }
        edges.push(RoutedEdge {
            from: edge.from.clone(),
            to: edge.to.clone(),
            label: edge.label.clone(),
            style: edge.style,
            start: edge.start,
            end: edge.end,
            points,
            label_at: edge.label.as_ref().and(label_at),
        });
    }
    edges
}

fn layout_groups(
    scene: &Scene,
    placed: &[PlacedNode],
    by_id: &HashMap<&str, usize>,
    options: Options,
    base: &HashMap<usize, Bounds>,
) -> (Vec<LaidGroup>, HashMap<usize, Bounds>) {
    let group_index: HashMap<&str, usize> = scene
        .groups
        .iter()
        .enumerate()
        .map(|(i, group)| (group.id.as_str(), i))
        .collect();
    let mut groups = Vec::new();
    let mut group_boxes: HashMap<usize, Bounds> = HashMap::new();
    let depth = |group: &crate::Group| {
        let mut depth = 0;
        let mut parent = group.parent.as_deref();
        while let Some(id) = parent {
            depth += 1;
            parent = group_index
                .get(id)
                .and_then(|&i| scene.groups[i].parent.as_deref());
        }
        depth
    };
    let mut order: Vec<usize> = (0..scene.groups.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(depth(&scene.groups[i])));
    for &g in &order {
        let group = &scene.groups[g];
        let (box_, lane) = if let Some(&frame) = base.get(&g) {
            (frame, group.parent.is_none())
        } else {
            let mut bounds: Option<Bounds> = None;
            let mut include = |b: Bounds| {
                bounds = Some(bounds.map_or(b, |(x0, y0, x1, y1)| {
                    (x0.min(b.0), y0.min(b.1), x1.max(b.2), y1.max(b.3))
                }));
            };
            for member in &group.members {
                if let Some(&i) = by_id.get(member.as_str()) {
                    let n = &placed[i];
                    include((n.x, n.y, n.right(), n.bottom()));
                }
            }
            for (child, &child_index) in &group_index {
                if scene.groups[child_index].parent.as_deref() == Some(group.id.as_str())
                    && let Some(&b) = group_boxes.get(&child_index)
                {
                    let _ = child;
                    include(b);
                }
            }
            let Some((x0, y0, x1, y1)) = bounds else {
                continue;
            };
            let pad = options.group_pad;
            let title = options.font_size + 8.0;
            ((x0 - pad, y0 - pad - title, x1 + pad, y1 + pad), false)
        };
        group_boxes.insert(g, box_);
        groups.push(LaidGroup {
            id: group.id.clone(),
            label: group.label.clone(),
            parent: group.parent.clone(),
            x: box_.0,
            y: box_.1,
            w: box_.2 - box_.0,
            h: box_.3 - box_.1,
            lane,
            package: group
                .metadata
                .get("type")
                .is_some_and(|kind| kind == "package"),
        });
    }
    groups.sort_by_key(|group| {
        group_index
            .get(group.id.as_str())
            .copied()
            .unwrap_or(usize::MAX)
    });
    (groups, group_boxes)
}

fn group_root(scene: &Scene, mut index: usize) -> usize {
    for _ in 0..scene.groups.len() {
        let Some(parent) = scene.groups[index].parent.as_deref() else {
            break;
        };
        let Some(parent_index) = scene.groups.iter().position(|group| group.id == parent) else {
            break;
        };
        if parent_index == index {
            break;
        }
        index = parent_index;
    }
    index
}

fn layout_swimlane(
    scene: &Scene,
    rank_count: usize,
    rank: &[usize],
    sizes: &[(f64, f64)],
    vertical: bool,
    measure: Measure<'_>,
    options: Options,
) -> Layout {
    let count = scene.nodes.len();
    let top_lanes: Vec<usize> = scene
        .groups
        .iter()
        .enumerate()
        .filter_map(|(index, group)| group.parent.is_none().then_some(index))
        .collect();
    let lane_of_node: Vec<Option<usize>> = scene
        .nodes
        .iter()
        .map(|node| {
            top_lanes
                .iter()
                .position(|&group| scene.groups[group].members.contains(&node.id))
        })
        .collect();
    let has_unassigned = lane_of_node.iter().any(Option::is_none);
    let band_count = top_lanes.len() + usize::from(has_unassigned);
    let mut band_nodes: Vec<Vec<usize>> = vec![Vec::new(); band_count];
    for (node, lane) in lane_of_node.iter().enumerate() {
        band_nodes[lane.unwrap_or(top_lanes.len())].push(node);
    }
    let has_nested = (0..scene.groups.len()).any(|index| {
        let root = group_root(scene, index);
        scene.groups[index].parent.is_some() && top_lanes.contains(&root)
    });
    let pad = options.group_pad;
    let title_h = options.font_size + 10.0;
    let extra_top = if has_nested {
        pad + options.font_size + 8.0
    } else {
        0.0
    };
    let inset_x = pad + if has_nested { pad } else { 0.0 };
    let lane_gap = 12.0;
    let title_widths: Vec<f64> = top_lanes
        .iter()
        .map(|&group| measure(&scene.groups[group].label, options.font_size).0 + 4.0)
        .collect();
    let max_title = title_widths.iter().copied().fold(0.0, f64::max);

    let mut rank_size = vec![0.0f64; rank_count];
    for (node, &(w, h)) in sizes.iter().enumerate() {
        let primary = if vertical { h } else { w };
        rank_size[rank[node]] = rank_size[rank[node]].max(primary);
    }
    let mut primary_centers = vec![0.0f64; rank_count];
    let mut cursor = 0.0;
    for r in 0..rank_count {
        primary_centers[r] = cursor + rank_size[r] / 2.0;
        cursor += rank_size[r] + options.rank_gap;
    }
    let primary_total = if rank_count > 0 {
        cursor - options.rank_gap
    } else {
        0.0
    };
    if matches!(scene.direction, Direction::BottomTop | Direction::RightLeft) {
        for center in &mut primary_centers {
            *center = primary_total - *center;
        }
    }

    let mut stack_extents: Vec<Vec<f64>> = vec![vec![0.0; rank_count]; band_count];
    let mut stack_max = vec![0.0f64; band_count];
    for band in 0..band_count {
        let mut max_extent = 0.0f64;
        for (r, slot) in stack_extents[band].iter_mut().enumerate() {
            let nodes: Vec<usize> = band_nodes[band]
                .iter()
                .copied()
                .filter(|&node| rank[node] == r)
                .collect();
            let extent = nodes
                .iter()
                .map(|&node| {
                    if vertical {
                        sizes[node].0
                    } else {
                        sizes[node].1
                    }
                })
                .sum::<f64>()
                + options.node_gap * nodes.len().saturating_sub(1) as f64;
            *slot = extent;
            max_extent = max_extent.max(extent);
        }
        stack_max[band] = max_extent;
    }
    let title_of = |band: usize| if band < top_lanes.len() { title_h } else { 0.0 };
    let mut frames = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64); band_count];
    let (width, height);
    if vertical {
        let mut x = options.margin;
        let mut max_height = 0.0f64;
        for band in 0..band_count {
            let content_w = stack_max[band].max(if band < title_widths.len() {
                title_widths[band]
            } else {
                0.0
            });
            let w = content_w + inset_x * 2.0;
            let h = title_of(band) + pad + extra_top + primary_total + pad;
            frames[band] = (x, options.margin, w, h);
            max_height = max_height.max(h);
            x += w + lane_gap;
        }
        width = x - lane_gap + options.margin;
        height = max_height + options.margin * 2.0;
    } else {
        let global_w = primary_total.max(max_title) + inset_x * 2.0;
        let mut y = options.margin;
        for band in 0..band_count {
            let h = title_of(band) + pad + extra_top + stack_max[band] + pad;
            frames[band] = (options.margin, y, global_w, h);
            y += h + lane_gap;
        }
        width = options.margin * 2.0 + global_w;
        height = y - lane_gap + options.margin;
    }

    let mut centers = vec![Point::new(0.0, 0.0); count];
    for band in 0..band_count {
        let (bx, by, bw, bh) = frames[band];
        let content_x = bx + inset_x;
        let content_y = by + title_of(band) + pad + extra_top;
        if vertical {
            let content_w = bw - inset_x * 2.0;
            for (r, &extent) in stack_extents[band].iter().enumerate() {
                let nodes: Vec<usize> = band_nodes[band]
                    .iter()
                    .copied()
                    .filter(|&node| rank[node] == r)
                    .collect();
                if nodes.is_empty() {
                    continue;
                }
                let mut x = content_x + (content_w - extent) / 2.0;
                for node in nodes {
                    let w = sizes[node].0;
                    centers[node] = Point::new(x + w / 2.0, content_y + primary_centers[r]);
                    x += w + options.node_gap;
                }
            }
        } else {
            let content_h = bh - title_of(band) - pad - extra_top - pad;
            for (r, &extent) in stack_extents[band].iter().enumerate() {
                let nodes: Vec<usize> = band_nodes[band]
                    .iter()
                    .copied()
                    .filter(|&node| rank[node] == r)
                    .collect();
                if nodes.is_empty() {
                    continue;
                }
                let mut y = content_y + (content_h - extent) / 2.0;
                for node in nodes {
                    let h = sizes[node].1;
                    centers[node] = Point::new(content_x + primary_centers[r], y + h / 2.0);
                    y += h + options.node_gap;
                }
            }
        }
    }
    let placed: Vec<PlacedNode> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(node, model)| {
            let (w, h) = sizes[node];
            let center = centers[node];
            PlacedNode {
                id: model.id.clone(),
                label: model.label.clone(),
                shape: model.shape,
                metadata: model.metadata.clone(),
                x: center.x - w / 2.0,
                y: center.y - h / 2.0,
                w,
                h,
            }
        })
        .collect();
    let by_id: HashMap<&str, usize> = placed
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    let mut base = HashMap::new();
    for (band, &group) in top_lanes.iter().enumerate() {
        let (x, y, w, h) = frames[band];
        base.insert(group, (x, y, x + w, y + h));
    }
    let (groups, _) = layout_groups(scene, &placed, &by_id, options, &base);
    let edges = route_edges(scene, &placed, &by_id, rank, vertical);
    Layout {
        width,
        height,
        nodes: placed,
        edges,
        groups,
        tree: None,
        fishbone: None,
        venn: None,
        wardley: None,
        cynefin: None,
    }
}

fn route(
    a: &PlacedNode,
    b: &PlacedNode,
    vertical: bool,
    order: std::cmp::Ordering,
) -> (Vec<Point>, Option<Point>) {
    if a.id == b.id {
        let x = a.right();
        let y = a.y + a.h * 0.25;
        let points = vec![
            Point::new(x, y),
            Point::new(x + 28.0, y),
            Point::new(x + 28.0, y + 22.0),
            Point::new(x, y + 22.0),
        ];
        return (points, Some(Point::new(x + 36.0, y + 11.0)));
    }
    let (ac, bc) = (a.center(), b.center());
    let mut points;
    if vertical {
        if order == std::cmp::Ordering::Equal {
            let left_to_right = bc.x >= ac.x;
            let (start, end) = if left_to_right {
                (Point::new(a.right(), ac.y), Point::new(b.x, bc.y))
            } else {
                (Point::new(a.x, ac.y), Point::new(b.right(), bc.y))
            };
            let bend = if left_to_right { 18.0 } else { -18.0 };
            points = vec![
                start,
                Point::new(start.x + bend, start.y),
                Point::new(end.x - bend, end.y),
                end,
            ];
        } else {
            let down = order == std::cmp::Ordering::Less;
            let (start, end) = if down {
                (Point::new(ac.x, a.bottom()), Point::new(bc.x, b.y))
            } else {
                (Point::new(ac.x, a.y), Point::new(bc.x, b.bottom()))
            };
            if (start.x - end.x).abs() < 1.0 {
                points = vec![start, end];
            } else {
                let mid = (start.y + end.y) / 2.0;
                points = vec![start, Point::new(start.x, mid), Point::new(end.x, mid), end];
            }
        }
    } else if order == std::cmp::Ordering::Equal {
        let top_to_bottom = bc.y >= ac.y;
        let (start, end) = if top_to_bottom {
            (Point::new(ac.x, a.bottom()), Point::new(bc.x, b.y))
        } else {
            (Point::new(ac.x, a.y), Point::new(bc.x, b.bottom()))
        };
        let bend = if top_to_bottom { 18.0 } else { -18.0 };
        points = vec![
            start,
            Point::new(start.x, start.y + bend),
            Point::new(end.x, end.y - bend),
            end,
        ];
    } else {
        let right = order == std::cmp::Ordering::Less;
        let (start, end) = if right {
            (Point::new(a.right(), ac.y), Point::new(b.x, bc.y))
        } else {
            (Point::new(a.x, ac.y), Point::new(b.right(), bc.y))
        };
        if (start.y - end.y).abs() < 1.0 {
            points = vec![start, end];
        } else {
            let mid = (start.x + end.x) / 2.0;
            points = vec![start, Point::new(mid, start.y), Point::new(mid, end.y), end];
        }
    }
    let label_at = midpoint(&points);
    (std::mem::take(&mut points), Some(label_at))
}

fn segment_hits_node(a: Point, b: Point, node: &PlacedNode) -> bool {
    let (x0, y0, x1, y1) = (
        node.x - 4.0,
        node.y - 4.0,
        node.right() + 4.0,
        node.bottom() + 4.0,
    );
    if (a.y - b.y).abs() < 0.01 {
        let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
        a.y >= y0 && a.y <= y1 && hi > x0 && lo < x1
    } else if (a.x - b.x).abs() < 0.01 {
        let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
        a.x >= x0 && a.x <= x1 && hi > y0 && lo < y1
    } else {
        a.x.max(b.x) > x0 && a.x.min(b.x) < x1 && a.y.max(b.y) > y0 && a.y.min(b.y) < y1
    }
}

fn path_hits_node(points: &[Point], a: &PlacedNode, b: &PlacedNode, placed: &[PlacedNode]) -> bool {
    points.windows(2).any(|pair| {
        placed.iter().any(|node| {
            node.id != a.id && node.id != b.id && segment_hits_node(pair[0], pair[1], node)
        })
    })
}

fn route_detour(
    a: &PlacedNode,
    b: &PlacedNode,
    vertical: bool,
    order: std::cmp::Ordering,
    placed: &[PlacedNode],
) -> Option<Vec<Point>> {
    let (ac, bc) = (a.center(), b.center());
    let gap = 18.0;
    let stub = 12.0;
    if vertical {
        let down = order == std::cmp::Ordering::Less;
        let (start, end) = if down {
            (Point::new(ac.x, a.bottom()), Point::new(bc.x, b.y))
        } else {
            (Point::new(ac.x, a.y), Point::new(bc.x, b.bottom()))
        };
        let (lo, hi) = (start.y.min(end.y), start.y.max(end.y));
        let (cross_lo, cross_hi) = (a.x.min(b.x) - gap, a.right().max(b.right()) + gap);
        let obstacles: Vec<&PlacedNode> = placed
            .iter()
            .filter(|node| {
                node.id != a.id
                    && node.id != b.id
                    && node.bottom() > lo
                    && node.y < hi
                    && node.right() > cross_lo
                    && node.x < cross_hi
            })
            .collect();
        if obstacles.is_empty() {
            return None;
        }
        let (left, right) = obstacles.iter().fold(
            (a.x.min(b.x), a.right().max(b.right())),
            |(left, right), node| (left.min(node.x), right.max(node.right())),
        );
        let left_channel = left - gap;
        let right_channel = right + gap;
        let left_extra = (ac.x - left_channel).abs() + (bc.x - left_channel).abs();
        let right_extra = (right_channel - ac.x).abs() + (right_channel - bc.x).abs();
        let channel = if left_extra <= right_extra {
            left_channel
        } else {
            right_channel
        };
        let sy = if down { start.y + stub } else { start.y - stub };
        let ey = if down { end.y - stub } else { end.y + stub };
        return Some(vec![
            start,
            Point::new(start.x, sy),
            Point::new(channel, sy),
            Point::new(channel, ey),
            Point::new(end.x, ey),
            end,
        ]);
    }
    let right = order == std::cmp::Ordering::Less;
    let (start, end) = if right {
        (Point::new(a.right(), ac.y), Point::new(b.x, bc.y))
    } else {
        (Point::new(a.x, ac.y), Point::new(b.right(), bc.y))
    };
    let (lo, hi) = (start.x.min(end.x), start.x.max(end.x));
    let (cross_lo, cross_hi) = (a.y.min(b.y) - gap, a.bottom().max(b.bottom()) + gap);
    let obstacles: Vec<&PlacedNode> = placed
        .iter()
        .filter(|node| {
            node.id != a.id
                && node.id != b.id
                && node.right() > lo
                && node.x < hi
                && node.bottom() > cross_lo
                && node.y < cross_hi
        })
        .collect();
    if obstacles.is_empty() {
        return None;
    }
    let (top, bottom) = obstacles.iter().fold(
        (a.y.min(b.y), a.bottom().max(b.bottom())),
        |(top, bottom), node| (top.min(node.y), bottom.max(node.bottom())),
    );
    let above = top - gap;
    let below = bottom + gap;
    let above_extra = (ac.y - above).abs() + (bc.y - above).abs();
    let below_extra = (below - ac.y).abs() + (below - bc.y).abs();
    let channel = if above_extra <= below_extra {
        above
    } else {
        below
    };
    let sx = if right {
        start.x + stub
    } else {
        start.x - stub
    };
    let ex = if right { end.x - stub } else { end.x + stub };
    Some(vec![
        start,
        Point::new(sx, start.y),
        Point::new(sx, channel),
        Point::new(ex, channel),
        Point::new(ex, end.y),
        end,
    ])
}

fn midpoint(points: &[Point]) -> Point {
    if points.len() < 2 {
        return points.first().copied().unwrap_or(Point::new(0.0, 0.0));
    }
    let mut total = 0.0;
    let mut lengths = Vec::new();
    for pair in points.windows(2) {
        let length = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        lengths.push(length);
        total += length;
    }
    let mut remaining = total / 2.0;
    for (i, length) in lengths.into_iter().enumerate() {
        if remaining <= length || i + 1 == points.len() - 1 {
            let t = if length > 0.0 {
                (remaining / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let a = points[i];
            let b = points[i + 1];
            return Point::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        }
        remaining -= length;
    }
    points[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn flow(source: &str) -> Layout {
        let scene = parse(source).expect("flowchart");
        layout(&scene, &mut approx_measure, Options::default())
    }

    #[test]
    fn ranks_flow_top_down_and_horizontal_directions() {
        let down = flow("flowchart TD\n    A --> B\n    B --> C\n    A --> C");
        assert_eq!(down.nodes.len(), 3);
        assert!(
            down.nodes.iter().find(|n| n.id == "C").unwrap().y
                > down.nodes.iter().find(|n| n.id == "B").unwrap().y
        );
        assert!(
            down.edges.iter().all(
                |edge| edge.points.len() >= 2 && edge.points.last().unwrap() != &edge.points[0]
            )
        );
        let right = flow("flowchart LR\n    A --> B --> C");
        assert!(
            right.nodes.iter().find(|n| n.id == "C").unwrap().x
                > right.nodes.iter().find(|n| n.id == "B").unwrap().x
        );
        assert!(right.width > right.height);
    }

    #[test]
    fn nodes_do_not_overlap_and_groups_contain_members() {
        let layout = flow(
            "flowchart TD\n    subgraph outer[\"Outer\"]\n        A[\"One\"] --> B[\"Two\"]\n    end\n    A --> C[\"Three\"]",
        );
        for (i, a) in layout.nodes.iter().enumerate() {
            for b in layout.nodes.iter().skip(i + 1) {
                let overlap = (a.right().min(b.right()) - a.x.max(b.x)).max(0.0)
                    * (a.bottom().min(b.bottom()) - a.y.max(b.y)).max(0.0);
                assert_eq!(overlap, 0.0, "nodes {} and {} overlap", a.id, b.id);
            }
        }
        let outer = layout.groups.iter().find(|g| g.id == "outer").unwrap();
        assert!(!outer.lane, "flowchart subgraphs are plain groups");
        for id in ["A", "B"] {
            let node = layout.nodes.iter().find(|n| n.id == id).unwrap();
            assert!(
                node.x >= outer.x
                    && node.right() <= outer.x + outer.w
                    && node.y >= outer.y
                    && node.bottom() <= outer.y + outer.h
            );
        }
    }

    #[test]
    fn swimlane_lanes_align_as_bands_and_contain_nodes_and_nested_groups() {
        let horizontal = flow(
            "swimlane LR\n  subgraph Customer\n    request[Request] --> receive[Receive]\n  end\n  subgraph Support\n    subgraph Team\n      triage[Triage]\n    end\n    triage --> answer[Answer]\n  end\n  receive --> answer",
        );
        let customer = horizontal
            .groups
            .iter()
            .find(|g| g.id == "Customer")
            .unwrap();
        let support = horizontal
            .groups
            .iter()
            .find(|g| g.id == "Support")
            .unwrap();
        let team = horizontal.groups.iter().find(|g| g.id == "Team").unwrap();
        assert!(customer.lane && support.lane && !team.lane);
        assert!(
            (customer.x - support.x).abs() < 0.01,
            "LR lanes share the same left edge"
        );
        assert!(
            customer.y + customer.h <= support.y,
            "LR lanes stack vertically without overlapping"
        );
        assert!(
            team.x >= support.x
                && team.y >= support.y
                && team.x + team.w <= support.x + support.w
                && team.y + team.h <= support.y + support.h
        );
        for node in &horizontal.nodes {
            let lane = if customer.y <= node.y && node.y <= customer.y + customer.h {
                customer
            } else {
                support
            };
            assert!(
                node.x >= lane.x
                    && node.x + node.w <= lane.x + lane.w
                    && node.y >= lane.y
                    && node.y + node.h <= lane.y + lane.h,
                "{} leaves its lane",
                node.id
            );
        }
        let vertical = flow(
            "swimlane TB\n  subgraph Intake\n    collect[Collect] --> validate[Validate]\n  end\n  subgraph Review\n    review[Review]\n  end\n  validate --> review",
        );
        let intake = vertical.groups.iter().find(|g| g.id == "Intake").unwrap();
        let review = vertical.groups.iter().find(|g| g.id == "Review").unwrap();
        assert!(intake.x + intake.w <= review.x, "TB lanes sit side by side");
        assert!((intake.y - review.y).abs() < 0.01);
        let validate = vertical.nodes.iter().find(|n| n.id == "validate").unwrap();
        let review_node = vertical.nodes.iter().find(|n| n.id == "review").unwrap();
        assert!(validate.x < review_node.x && validate.y < review_node.y);
    }

    #[test]
    fn swimlane_svg_renders_lane_labels_and_edges() {
        let scene = parse("swimlane LR\n  subgraph Customer\n    request[Request]\n  end\n  subgraph Support\n    answer[Answer]\n  end\n  request -->|Handoff| answer").unwrap();
        let laid = layout(&scene, &mut approx_measure, Options::default());
        let svg = crate::svg::to_svg(&scene, &laid, &crate::svg::SvgTheme::default());
        for expected in ["Customer", "Support", "Request", "Answer", "Handoff"] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("marker-end=\"url(#arrow)\""), "{svg}");
    }

    #[test]
    fn skip_rank_edges_route_around_intermediate_nodes() {
        let horizontal = flow(
            "flowchart LR\n    Start([Start]) --> Check{Ready?}\n    Check -.->|Later| Wait([Wait])\n    Check ==>|Now| Done((Done))\n    Wait --> Done",
        );
        let check = horizontal
            .nodes
            .iter()
            .find(|node| node.id == "Check")
            .unwrap();
        let done = horizontal
            .nodes
            .iter()
            .find(|node| node.id == "Done")
            .unwrap();
        let skip = horizontal
            .edges
            .iter()
            .find(|edge| edge.from == "Check" && edge.to == "Done")
            .unwrap();
        assert!(
            !path_hits_node(&skip.points, check, done, &horizontal.nodes),
            "skip edge crosses an intermediate node: {:?}",
            skip.points
        );
        let wait = horizontal
            .nodes
            .iter()
            .find(|node| node.id == "Wait")
            .unwrap();
        let label = skip.label_at.unwrap();
        assert!(
            label.y < wait.y || label.x < wait.x || label.x > wait.right(),
            "edge label lands on Wait: {label:?}"
        );

        let vertical = flow("flowchart TD\n    A --> B --> C\n    A --> C");
        let a = vertical.nodes.iter().find(|node| node.id == "A").unwrap();
        let c = vertical.nodes.iter().find(|node| node.id == "C").unwrap();
        let skip = vertical
            .edges
            .iter()
            .find(|edge| edge.from == "A" && edge.to == "C")
            .unwrap();
        assert!(
            !path_hits_node(&skip.points, a, c, &vertical.nodes),
            "vertical skip edge crosses B: {:?}",
            skip.points
        );
    }

    #[test]
    fn labels_get_edge_anchors_and_self_loops_route() {
        let layout = flow("flowchart LR\n    A -->|yes| B\n    A --> A");
        assert_eq!(layout.edges.len(), 2);
        let labeled = &layout.edges[0];
        assert_eq!(labeled.label.as_deref(), Some("yes"));
        assert!(labeled.label_at.is_some());
        assert!(
            labeled.points[0].x
                <= layout.nodes.iter().find(|n| n.id == "A").unwrap().right() + 0.01
        );
        let loop_edge = &layout.edges[1];
        assert!(loop_edge.points.len() >= 4);
    }
}

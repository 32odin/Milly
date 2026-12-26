//! Renders a parsed JSON Canvas into the neutral [`Scene`] display list.

use milly_api::{
    Brush, Color, FieldValue, HitRegion, NoteEntry, PathSegment, Point, Rect, Scene, SceneItem,
    Stroke, TextMeasure, TextSpan,
};

use milly_formats::canvas::{Canvas, Edge, End, Node, NodeKind, Side};

const PADDING: f64 = 12.0;
const IMAGE_PADDING: f64 = 8.0;
const EDGE_BEND: f64 = 48.0;
const ARROW_SIZE: f64 = 9.0;

pub fn render_scene(
    canvas: &Canvas,
    width: f64,
    font_size: f32,
    measure: &dyn TextMeasure,
) -> Scene {
    render_scene_with_notes(canvas, &[], width, font_size, measure)
}

pub fn render_scene_with_notes(
    canvas: &Canvas,
    notes: &[NoteEntry],
    width: f64,
    font_size: f32,
    measure: &dyn TextMeasure,
) -> Scene {
    let mut scene = Scene::new();
    let mut groups: Vec<&Node> = Vec::new();
    let mut nodes: Vec<&Node> = Vec::new();
    for node in &canvas.nodes {
        if matches!(node.kind, NodeKind::Group { .. }) {
            groups.push(node);
        } else {
            nodes.push(node);
        }
    }
    for group in groups {
        render_group(group, &mut scene, font_size, measure);
    }
    for edge in &canvas.edges {
        if let (Some(from), Some(to)) = (
            canvas.nodes.iter().find(|node| node.id == edge.from_node),
            canvas.nodes.iter().find(|node| node.id == edge.to_node),
        ) {
            render_edge(edge, from, to, &mut scene, font_size);
        }
    }
    for node in nodes {
        render_node(node, &mut scene, notes, font_size, measure);
    }
    append_toolbar(&mut scene, canvas, font_size, measure);
    let _ = width;
    scene
}

fn render_group(node: &Node, scene: &mut Scene, font_size: f32, measure: &dyn TextMeasure) {
    let color = node.color.as_deref().and_then(parse_color);
    let fill = color.map_or(Brush::Token("surface".into()), |color| {
        Brush::Color(Color::rgba(color.r, color.g, color.b, 28))
    });
    let stroke = color.map_or(Brush::Token("border-subtle".into()), Brush::Color);
    scene.push(SceneItem::Rect {
        rect: node_rect(node),
        radius: 12.0,
        fill: Some(fill),
        stroke: Some(Stroke::new(1.0, stroke)),
    });
    if let NodeKind::Group {
        label, background, ..
    } = &node.kind
    {
        if let Some(background) = background {
            let rect = Rect::new(
                node.x + IMAGE_PADDING,
                node.y + IMAGE_PADDING,
                (node.width - IMAGE_PADDING * 2.0).max(0.0),
                (node.height - IMAGE_PADDING * 2.0).max(0.0),
            );
            scene.push(SceneItem::Image {
                source: format!("vault:{background}"),
                rect,
            });
        }
        if let Some(label) = label.as_deref().filter(|label| !label.trim().is_empty()) {
            push_text(
                scene,
                label,
                node.x + PADDING,
                node.y + PADDING,
                node.width - PADDING * 2.0,
                font_size.max(13.0),
                Brush::Token("text-muted".into()),
                measure,
            );
        }
    }
    scene.hits.push(HitRegion {
        id: format!("canvas:{}|select", node.id),
        rect: node_rect(node),
    });
}

fn render_node(
    node: &Node,
    scene: &mut Scene,
    notes: &[NoteEntry],
    font_size: f32,
    measure: &dyn TextMeasure,
) {
    let palette = node.color.as_deref().and_then(parse_color);
    let fill = palette.map_or(Brush::Token("surface".into()), |color| {
        Brush::Color(Color::rgba(color.r, color.g, color.b, 44))
    });
    let stroke = palette.map_or(Brush::Token("border".into()), Brush::Color);
    let rect = node_rect(node);
    scene.push(SceneItem::Rect {
        rect,
        radius: 10.0,
        fill: Some(fill),
        stroke: Some(Stroke::new(1.2, stroke)),
    });
    let content_width = (node.width - PADDING * 2.0).max(20.0);
    let content_height = (node.height - PADDING * 2.0).max(20.0);
    match &node.kind {
        NodeKind::Text { text } => {
            let text = if text.trim().is_empty() {
                "(empty)"
            } else {
                text.as_str()
            };
            let size = font_size.max(13.0);
            let size_f = f64::from(size);
            let first_line_y = node.y + PADDING + size_f * 0.9;
            let max_lines = ((content_height / (size_f * 1.35)).floor() as usize).max(1);
            let lines = wrap(text, content_width, size, measure);
            let mut y = first_line_y;
            for line in lines.iter().take(max_lines) {
                push_line(
                    scene,
                    line,
                    node.x + PADDING,
                    y,
                    size,
                    Brush::Token("text".into()),
                );
                y += size_f * 1.35;
            }
            scene.hits.push(HitRegion {
                id: format!("canvas:{}|select", node.id),
                rect,
            });
        }
        NodeKind::File { file } => {
            if is_image(file) {
                scene.push(SceneItem::Image {
                    source: format!("vault:{file}"),
                    rect: Rect::new(
                        node.x + IMAGE_PADDING,
                        node.y + IMAGE_PADDING,
                        (node.width - IMAGE_PADDING * 2.0).max(0.0),
                        (node.height - IMAGE_PADDING * 2.0).max(0.0),
                    ),
                });
            } else if let Some(note) = find_note(file, notes) {
                let size = font_size.max(13.0);
                let size_f = f64::from(size);
                let mut y = node.y + PADDING + size_f * 0.9;
                let title_size = size + 2.0;
                push_line(
                    scene,
                    &note.title,
                    node.x + PADDING,
                    y,
                    title_size,
                    Brush::Token("text".into()),
                );
                y += f64::from(title_size) * 1.35;
                let status = note.fields.iter().find_map(|field| {
                    field
                        .key
                        .eq_ignore_ascii_case("status")
                        .then(|| field_text(&field.value))
                        .flatten()
                });
                let bottom = node.y + node.height - PADDING;
                if let Some(status) = status.filter(|_| y < bottom) {
                    push_line(
                        scene,
                        &format!("status: {status}"),
                        node.x + PADDING,
                        y,
                        size,
                        Brush::Token("accent".into()),
                    );
                    y += size_f * 1.35;
                }
                let tags = note.fields.iter().find_map(|field| {
                    field
                        .key
                        .eq_ignore_ascii_case("tags")
                        .then(|| field_tags(&field.value))
                        .flatten()
                });
                if let Some(tags) = tags.filter(|_| y < bottom) {
                    let line = tags
                        .into_iter()
                        .map(|tag| format!("#{}", tag.trim_start_matches('#')))
                        .collect::<Vec<_>>()
                        .join(" ");
                    push_line(
                        scene,
                        &line,
                        node.x + PADDING,
                        y,
                        (size * 0.9).max(10.0),
                        Brush::Token("text-muted".into()),
                    );
                    y += size_f * 1.35;
                }
                if y < bottom {
                    push_line(
                        scene,
                        file,
                        node.x + PADDING,
                        node.y + node.height - PADDING,
                        (size * 0.75).max(10.0),
                        Brush::Token("text-muted".into()),
                    );
                }
            } else {
                let label = file
                    .rsplit(['/', '\\'])
                    .next()
                    .filter(|name| !name.is_empty())
                    .unwrap_or(file);
                let size = font_size.max(13.0);
                push_lines(
                    scene,
                    label,
                    node.x + PADDING,
                    node.y + PADDING,
                    content_width,
                    size,
                    Brush::Token("text".into()),
                    measure,
                    3,
                );
                push_line(
                    scene,
                    file,
                    node.x + PADDING,
                    node.y + node.height - PADDING,
                    (size * 0.8).max(10.0),
                    Brush::Token("text-muted".into()),
                );
            }
            scene.hits.push(HitRegion {
                id: format!("canvas:{}|open:{file}", node.id),
                rect,
            });
        }
        NodeKind::Link { url } => {
            let size = font_size.max(13.0);
            let label = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://"))
                .unwrap_or(url);
            push_lines(
                scene,
                label,
                node.x + PADDING,
                node.y + PADDING,
                content_width,
                size,
                Brush::Token("link".into()),
                measure,
                3,
            );
            scene.hits.push(HitRegion {
                id: format!("canvas:{}|url:{url}", node.id),
                rect,
            });
        }
        NodeKind::Group { .. } => {}
    }
}

fn find_note<'a>(file: &str, notes: &'a [NoteEntry]) -> Option<&'a NoteEntry> {
    let wanted = file
        .trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_owned();
    notes
        .iter()
        .find(|note| note.path.replace('\\', "/").trim_start_matches('/') == wanted)
}

fn field_text(value: &FieldValue) -> Option<String> {
    match value {
        FieldValue::Text(text) if !text.trim().is_empty() => Some(text.clone()),
        FieldValue::Number(number) => Some(number.to_string()),
        FieldValue::Bool(value) => Some(value.to_string()),
        FieldValue::List(items) if !items.is_empty() => Some(items.join(", ")),
        _ => None,
    }
}

fn field_tags(value: &FieldValue) -> Option<Vec<String>> {
    match value {
        FieldValue::List(items) if !items.is_empty() => Some(items.clone()),
        FieldValue::Text(text) if !text.trim().is_empty() => Some(
            text.split([' ', ','])
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(str::to_owned)
                .collect(),
        ),
        _ => None,
    }
}

fn append_toolbar(scene: &mut Scene, canvas: &Canvas, font_size: f32, measure: &dyn TextMeasure) {
    let bottom = canvas
        .nodes
        .iter()
        .map(|node| node.y + node.height)
        .fold(0.0, f64::max);
    let y = bottom + 28.0;
    let size = font_size.clamp(11.0, 13.0);
    let actions = [
        ("+ Text", "add-text"),
        ("+ Note", "add-note"),
        ("+ Link", "add-link"),
        ("Edge", "add-edge"),
        ("Delete", "delete"),
        ("Undo", "undo"),
        ("Redo", "redo"),
    ];
    let height = f64::from(size) * 1.6;
    let fill = Brush::Token("surface".into());
    let frame = Stroke::new(1.0, Brush::Token("border-subtle".into()));
    let mut x = 0.0;
    for (label, action) in actions {
        let width = measure.measure_text(label, size, None).width + 16.0;
        let rect = Rect::new(x, y, width, height);
        scene.push(SceneItem::Rect {
            rect,
            radius: 6.0,
            fill: Some(fill.clone()),
            stroke: Some(frame.clone()),
        });
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(label.to_owned())],
            at: Point::new(x + 8.0, y + f64::from(size)),
            size,
            brush: Brush::Token("text-muted".into()),
        });
        scene.hits.push(HitRegion {
            id: format!("canvas:action:{action}"),
            rect: Rect::new(x, y, width, height),
        });
        x += width + 6.0;
    }
}

fn render_edge(edge: &Edge, from: &Node, to: &Node, scene: &mut Scene, font_size: f32) {
    let start = anchor(from, edge.from_side);
    let end = anchor(to, edge.to_side);
    let (c1, c2) = controls(start, edge.from_side, end, edge.to_side);
    let color = edge
        .color
        .as_deref()
        .and_then(parse_color)
        .map_or(Brush::Token("border".into()), Brush::Color);
    let mut segments = vec![
        PathSegment::MoveTo(Point::new(start.x, start.y)),
        PathSegment::CubicTo(
            Point::new(c1.x, c1.y),
            Point::new(c2.x, c2.y),
            Point::new(end.x, end.y),
        ),
    ];
    if edge.from_end == End::Arrow {
        arrow(&mut segments, start, c1);
    }
    if edge.to_end == End::Arrow {
        arrow(&mut segments, end, c2);
    }
    scene.push(SceneItem::Path {
        segments,
        fill: None,
        stroke: Some(Stroke::new(1.6, color)),
    });
    scene.hits.push(HitRegion {
        id: format!("canvas:edge:{}|select", edge.id),
        rect: Rect::new(
            (start.x + end.x) / 2.0 - 14.0,
            (start.y + end.y) / 2.0 - 10.0,
            28.0,
            20.0,
        ),
    });
    if let Some(label) = edge
        .label
        .as_deref()
        .filter(|label| !label.trim().is_empty())
    {
        let at = Point::new((start.x + end.x) / 2.0, (start.y + end.y) / 2.0 - 6.0);
        push_line(
            scene,
            label,
            at.x,
            at.y,
            (font_size * 0.8).max(10.0),
            Brush::Token("text-muted".into()),
        );
    }
}

fn arrow(segments: &mut Vec<PathSegment>, tip: Point, toward: Point) {
    let dx = toward.x - tip.x;
    let dy = toward.y - tip.y;
    let length = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let (px, py) = (-uy, ux);
    let back = Point::new(tip.x + ux * ARROW_SIZE, tip.y + uy * ARROW_SIZE);
    let left = Point::new(
        back.x + px * ARROW_SIZE * 0.55,
        back.y + py * ARROW_SIZE * 0.55,
    );
    let right = Point::new(
        back.x - px * ARROW_SIZE * 0.55,
        back.y - py * ARROW_SIZE * 0.55,
    );
    segments.push(PathSegment::MoveTo(left));
    segments.push(PathSegment::LineTo(tip));
    segments.push(PathSegment::LineTo(right));
    segments.push(PathSegment::Close);
}

fn controls(start: Point, from: Side, end: Point, to: Side) -> (Point, Point) {
    let push = |point: Point, side: Side| match side {
        Side::Left => Point::new(point.x - EDGE_BEND, point.y),
        Side::Right => Point::new(point.x + EDGE_BEND, point.y),
        Side::Top => Point::new(point.x, point.y - EDGE_BEND),
        Side::Bottom => Point::new(point.x, point.y + EDGE_BEND),
    };
    (push(start, from), push(end, to))
}

fn anchor(node: &Node, side: Side) -> Point {
    match side {
        Side::Top => Point::new(node.x + node.width / 2.0, node.y),
        Side::Right => Point::new(node.x + node.width, node.y + node.height / 2.0),
        Side::Bottom => Point::new(node.x + node.width / 2.0, node.y + node.height),
        Side::Left => Point::new(node.x, node.y + node.height / 2.0),
    }
}

fn node_rect(node: &Node) -> Rect {
    Rect::new(node.x, node.y, node.width, node.height)
}

#[allow(clippy::too_many_arguments)]
fn push_lines(
    scene: &mut Scene,
    text: &str,
    x: f64,
    y: f64,
    width: f64,
    size: f32,
    brush: Brush,
    measure: &dyn TextMeasure,
    max_lines: usize,
) {
    let line_height = f64::from(size) * 1.35;
    let mut line_y = y + f64::from(size) * 0.9;
    for line in wrap(text, width, size, measure).iter().take(max_lines) {
        push_line(scene, line, x, line_y, size, brush.clone());
        line_y += line_height;
    }
}

fn push_line(scene: &mut Scene, text: &str, x: f64, y: f64, size: f32, brush: Brush) {
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(text.to_owned())],
        at: Point::new(x, y),
        size,
        brush,
    });
}

#[allow(clippy::too_many_arguments)]
fn push_text(
    scene: &mut Scene,
    text: &str,
    x: f64,
    y: f64,
    width: f64,
    size: f32,
    brush: Brush,
    measure: &dyn TextMeasure,
) {
    let size_f = f64::from(size);
    let mut line_y = y + size_f * 0.9;
    for line in wrap(text, width, size, measure) {
        push_line(scene, &line, x, line_y, size, brush.clone());
        line_y += size_f * 1.35;
    }
}

fn wrap(text: &str, width: f64, size: f32, measure: &dyn TextMeasure) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && measure.measure_text(&candidate, size, Some(width)).width > width
            {
                lines.push(std::mem::take(&mut line));
                line = word.to_owned();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

pub fn error_scene(message: &str, width: f64, font_size: f32, measure: &dyn TextMeasure) -> Scene {
    let mut scene = Scene::new();
    let width = width.max(240.0);
    let size = font_size.max(13.0);
    let size_f = f64::from(size);
    let lines = wrap(message, width - PADDING * 2.0, size, measure);
    let height = (lines.len() as f64 * size_f * 1.4 + PADDING * 2.0).max(56.0);
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, height),
        radius: 10.0,
        fill: Some(Brush::Token("surface".into())),
        stroke: Some(Stroke::new(1.2, Brush::Token("danger".into()))),
    });
    let mut y = PADDING + size_f * 0.9;
    for line in lines {
        push_line(
            &mut scene,
            &line,
            PADDING,
            y,
            size,
            Brush::Token("text".into()),
        );
        y += size_f * 1.4;
    }
    scene
}

fn is_image(path: &str) -> bool {
    let extension = path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_formats::canvas::parse;
    use milly_api::{Approximate, SceneItem};

    const CANVAS: &str = r##"{
      "nodes": [
        {"id":"g","type":"group","x":-20,"y":-20,"width":500,"height":300,"label":"Group","color":"4"},
        {"id":"t","type":"text","x":10,"y":20,"width":180,"height":90,"text":"Hello canvas","color":"#e05a2b"},
        {"id":"f","type":"file","x":220,"y":20,"width":200,"height":120,"file":"Files/pic.png"},
        {"id":"n","type":"file","x":220,"y":160,"width":160,"height":60,"file":"Notes/Plan.md"},
        {"id":"l","type":"link","x":10,"y":140,"width":180,"height":50,"url":"https://example.com/docs"}
      ],
      "edges": [
        {"id":"e","fromNode":"t","fromSide":"right","toNode":"f","toSide":"left","label":"next"}
      ]
    }"##;

    #[test]
    fn canvas_nodes_edges_groups_colors_and_coordinates_become_scene_items() {
        let canvas = parse(CANVAS).unwrap();
        let scene = render_scene(&canvas, 900.0, 14.0, &Approximate);

        let rects: Vec<&Rect> = scene
            .items
            .iter()
            .filter_map(|item| match item {
                SceneItem::Rect { rect, .. } => Some(rect),
                _ => None,
            })
            .collect();
        assert!(rects.iter().any(|rect| rect.x == -20.0
            && rect.y == -20.0
            && rect.width == 500.0
            && rect.height == 300.0));
        assert!(rects.iter().any(|rect| rect.x == 10.0
            && rect.y == 20.0
            && rect.width == 180.0
            && rect.height == 90.0));

        let group = scene.items.iter().find_map(|item| match item {
            SceneItem::Rect {
                rect,
                fill: Some(Brush::Color(color)),
                ..
            } if rect.x == -20.0 => Some(*color),
            _ => None,
        });
        assert_eq!(
            group.map(|color| (color.r, color.g, color.b)),
            Some((0x08, 0xb9, 0x4e)),
            "color preset 4 is green"
        );
        let text_fill = scene.items.iter().find_map(|item| match item {
            SceneItem::Rect {
                rect,
                fill: Some(Brush::Color(color)),
                ..
            } if rect.x == 10.0 && rect.y == 20.0 => Some(*color),
            _ => None,
        });
        assert_eq!(
            text_fill.map(|color| (color.r, color.g, color.b)),
            Some((0xe0, 0x5a, 0x2b)),
            "hex colors are parsed"
        );

        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Path {
                stroke: Some(_),
                ..
            }
        )));
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "Hello canvas")
        )));
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "next")
        )));
        let hits: Vec<&str> = scene.hits.iter().map(|hit| hit.id.as_str()).collect();
        assert!(hits.contains(&"canvas:g|select"));
        assert!(hits.contains(&"canvas:f|open:Files/pic.png"));
        assert!(hits.contains(&"canvas:n|open:Notes/Plan.md"));
        assert!(hits.contains(&"canvas:l|url:https://example.com/docs"));
        assert!(hits.contains(&"canvas:t|select"));
        assert!(hits.contains(&"canvas:edge:e|select"));
        assert!(hits.contains(&"canvas:action:add-text"));
        assert!(hits.contains(&"canvas:action:undo"));
    }

    #[test]
    fn image_file_nodes_request_a_vault_preview_inside_the_node() {
        let canvas = parse(r#"{"nodes":[{"id":"img","type":"file","x":100,"y":50,"width":240,"height":160,"file":"Files/photo.png"}],"edges":[]}"#).unwrap();
        let scene = render_scene(&canvas, 800.0, 14.0, &Approximate);
        let preview = scene.items.iter().find_map(|item| match item {
            SceneItem::Image { source, rect } => Some((source.as_str(), *rect)),
            _ => None,
        });
        let (source, rect) = preview.expect("image file node has a preview");
        assert_eq!(source, "vault:Files/photo.png");
        assert_eq!((rect.x, rect.y), (108.0, 58.0));
        assert_eq!((rect.width, rect.height), (224.0, 144.0));
        let open = scene
            .hits
            .iter()
            .find(|hit| hit.id == "canvas:img|open:Files/photo.png")
            .expect("whole image card is draggable and clickable");
        assert_eq!((open.rect.x, open.rect.y), (100.0, 50.0));
        assert_eq!((open.rect.width, open.rect.height), (240.0, 160.0));
    }

    #[test]
    fn note_file_cards_show_live_title_tags_and_status() {
        use milly_api::{FieldValue, NoteEntry, NoteField};
        let note = NoteEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            fields: vec![
                NoteField {
                    key: "status".into(),
                    value: FieldValue::Text("active".into()),
                },
                NoteField {
                    key: "tags".into(),
                    value: FieldValue::List(vec!["work".into(), "urgent".into()]),
                },
            ],
            modified_ms: 0,
        };
        let canvas = parse(r#"{"nodes":[{"id":"n","type":"file","x":0,"y":0,"width":220,"height":140,"file":"Notes/Plan.md"}],"edges":[]}"#).unwrap();
        let scene = render_scene_with_notes(
            &canvas,
            std::slice::from_ref(&note),
            800.0,
            14.0,
            &Approximate,
        );
        let texts: Vec<String> = scene
            .items
            .iter()
            .filter_map(|item| match item {
                SceneItem::Text { spans, .. } => {
                    Some(spans.iter().map(|span| span.text.clone()).collect())
                }
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|text| text == "Plan"));
        assert!(texts.iter().any(|text| text == "status: active"));
        assert!(texts.iter().any(|text| text == "#work #urgent"));
    }

    #[test]
    fn arrow_ends_and_empty_text_are_handled() {
        let canvas = parse(r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":100,"height":50},{"id":"b","type":"text","x":200,"y":0,"width":100,"height":50,"text":"B"}],"edges":[{"id":"e","fromNode":"a","toNode":"b","fromEnd":"arrow","toEnd":"none"}]}"#).unwrap();
        assert_eq!(canvas.edges[0].from_end, End::Arrow);
        assert_eq!(canvas.edges[0].to_end, End::None);
        let scene = render_scene(&canvas, 800.0, 14.0, &Approximate);
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "(empty)")
        )));
        assert!(scene
            .items
            .iter()
            .any(|item| matches!(item, SceneItem::Path { .. })));
    }

    #[test]
    fn color_values_cover_presets_hex_and_invalid_values() {
        assert_eq!(
            parse_color("1").map(|color| (color.r, color.g, color.b)),
            Some((0xe9, 0x31, 0x47))
        );
        assert_eq!(
            parse_color("#0f0").map(|color| (color.r, color.g, color.b)),
            Some((0x00, 0xff, 0x00))
        );
        assert_eq!(
            parse_color("#112233").map(|color| (color.r, color.g, color.b)),
            Some((0x11, 0x22, 0x33))
        );
        assert_eq!(parse_color("#11223380").map(|color| color.a), Some(0x80));
        assert_eq!(parse_color("not-a-color"), None);
    }

    #[test]
    fn neutral_canvas_chrome_uses_host_tokens() {
        let canvas = parse(CANVAS).unwrap();
        let scene = render_scene(&canvas, 900.0, 14.0, &Approximate);
        let rect_token = |wanted: &str| {
            scene.items.iter().any(|item| matches!(
                item,
                SceneItem::Rect { fill: Some(Brush::Token(token)), .. } if token == wanted
            ))
        };
        let stroke_token = |wanted: &str| {
            scene.items.iter().any(|item| matches!(
                item,
                SceneItem::Rect { stroke: Some(stroke), .. } | SceneItem::Path { stroke: Some(stroke), .. }
                    if matches!(&stroke.brush, Brush::Token(token) if token == wanted)
            ))
        };
        assert!(rect_token("surface"), "toolbar buttons use the theme surface token");
        assert!(stroke_token("border-subtle"), "toolbar borders use the subtle border token");
        assert!(stroke_token("border"), "neutral canvas frames and edges use the border token");
        assert!(
            scene.hits.iter().any(|hit| {
                hit.id == "canvas:action:add-text"
                    && scene.items.iter().any(|item| matches!(
                        item,
                        SceneItem::Rect { rect, .. }
                            if rect.width == hit.rect.width && rect.height == hit.rect.height
                    ))
            }),
            "toolbar hit regions match the drawn pills"
        );
    }

    #[test]
    fn error_scene_wraps_the_message() {
        let scene = error_scene(
            "Invalid JSON Canvas: expected value at line 1 column 2",
            300.0,
            14.0,
            &Approximate,
        );
        assert!(scene
            .items
            .iter()
            .any(|item| matches!(item, SceneItem::Rect { .. })));
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text.contains("Invalid JSON Canvas"))
        )));
    }
}

/// JSON Canvas colour presets (1-6) and `#rgb`/`#rrggbb`/`#rrggbbaa` values.
fn parse_color(raw: &str) -> Option<Color> {
    let value = raw.trim();
    let hex = match value {
        "1" => "e93147",
        "2" => "ec7500",
        "3" => "e0ac00",
        "4" => "08b94e",
        "5" => "00bfbc",
        "6" => "7852ee",
        _ => value.strip_prefix('#')?,
    };
    match hex.len() {
        3 => {
            let (r, g, b) = expanded_rgb(hex)?;
            Some(Color::rgba(r, g, b, 255))
        }
        6 | 8 => {
            let (r, g, b) = paired_rgb(hex)?;
            let alpha = if hex.len() == 8 {
                hex_pair(hex, 6)?
            } else {
                255
            };
            Some(Color::rgba(r, g, b, alpha))
        }
        _ => None,
    }
}

fn hex_byte(text: &str) -> Option<u8> {
    u8::from_str_radix(text, 16).ok()
}

fn hex_pair(hex: &str, at: usize) -> Option<u8> {
    hex_byte(hex.get(at..at + 2)?)
}

fn expanded_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    Some((
        hex_byte(&hex.get(0..1)?.repeat(2))?,
        hex_byte(&hex.get(1..2)?.repeat(2))?,
        hex_byte(&hex.get(2..3)?.repeat(2))?,
    ))
}

fn paired_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    Some((hex_pair(hex, 0)?, hex_pair(hex, 2)?, hex_pair(hex, 4)?))
}

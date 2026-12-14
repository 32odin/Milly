//! Template for a compile-time Milly plugin.
//!
//! A plugin crate depends only on `milly-api`, declares a manifest and
//! registers its commands in `activate`. Copy this crate, change the id/title and
//! add one registration line in `native/src/plugins.rs`.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use milly_api::{
    BaseViewRequest, Brush, CommandResult, CommandSpec, Error, Host, Manifest, PathSegment,
    Placement, Plugin, PluginId, Point, Rect, RenderRequest, Scene, SceneItem, SettingSpec,
    SettingValue, Slot, Stroke, TextSpan, View, ViewBody,
};

pub const MANIFEST: &str = r#"
id = "milly.hello"
name = "Hello"
version = "0.1.0"
api_version = 1
description = "Example plugin with two commands"

[[commands]]
id = "hello.say"
title = "Hello: say hi"

[[commands]]
id = "hello.card"
title = "Hello: show card"

[[commands]]
id = "hello.insert"
title = "Hello: insert greeting"
"#;

pub struct Hello;

impl Plugin for Hello {
    fn id(&self) -> PluginId {
        PluginId::from("milly.hello")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let settings = host
            .settings()
            .ok_or_else(|| Error::Activation("host has no settings".into()))?;
        settings.register(SettingSpec {
            key: "hello.last".into(),
            title: "Hello: last run".into(),
            default: SettingValue::Text("never".into()),
        });
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block("hello".into(), Arc::new(render_hello));
        // Demo a plugin-provided Bases view (`views: [{ type: hello }]`).
        if let Some(base_views) = host.base_views() {
            base_views.register_base_view("hello".into(), Arc::new(render_base_view));
        }
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec {
                id: "hello.say".into(),
                title: "Hello: say hi".into(),
            },
            Box::new(run_hello),
        );
        commands.register(
            CommandSpec {
                id: "hello.card".into(),
                title: "Hello: show card".into(),
            },
            Box::new(run_card),
        );
        commands.register(
            CommandSpec {
                id: "hello.insert".into(),
                title: "Hello: insert greeting".into(),
            },
            Box::new(run_insert),
        );
        // Demo a declarative view in the status bar (ADR-0020).
        if let Some(views) = host.views() {
            let _ = views.register(View {
                id: "hello.status".into(),
                slot: Slot::Statusbar,
                placement: Placement::End,
                body: ViewBody::Row(vec![
                    ViewBody::Text("Hello plugin".into()),
                    ViewBody::Button {
                        id: "hello.status.poke".into(),
                        label: "Poke".into(),
                    },
                ]),
            });
        }
        Ok(())
    }
}

fn run_hello(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let settings = host
        .settings()
        .ok_or_else(|| Error::Settings("host has no settings".into()))?;
    let last = match settings.get("hello.last") {
        Some(SettingValue::Text(text)) => text,
        _ => "never".into(),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    settings.set("hello.last", SettingValue::Text(now.to_string()))?;
    host.log().info("hello.say ran");
    Ok(CommandResult::message(format!(
        "Hello from a plugin (last run: {last})"
    )))
}

fn run_card(_host: &mut dyn Host) -> Result<CommandResult, Error> {
    let accent = Brush::Token("accent".into());
    let mut scene = Scene::new();
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, 320.0, 140.0),
        radius: 12.0,
        fill: Some(Brush::Token("surface".into())),
        stroke: Some(Stroke::new(1.0, accent.clone())),
    });
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 16.0, 6.0, 108.0),
        radius: 3.0,
        fill: Some(accent.clone()),
        stroke: None,
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new("Scenes from a plugin")],
        at: Point::new(24.0, 24.0),
        size: 20.0,
        brush: Brush::Token("text".into()),
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new("Commands may return a neutral display list.")],
        at: Point::new(24.0, 54.0),
        size: 14.0,
        brush: Brush::Token("text-muted".into()),
    });
    scene.push(SceneItem::Path {
        segments: vec![
            PathSegment::MoveTo(Point::new(26.0, 100.0)),
            PathSegment::LineTo(Point::new(36.0, 110.0)),
            PathSegment::LineTo(Point::new(56.0, 86.0)),
        ],
        fill: None,
        stroke: Some(Stroke::new(3.0, accent)),
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new("rendered by the host, not Masonry")],
        at: Point::new(68.0, 92.0),
        size: 13.0,
        brush: Brush::Token("text-secondary".into()),
    });
    Ok(CommandResult::scene(scene))
}

fn render_hello(request: &RenderRequest<'_>) -> Option<Scene> {
    let lines: Vec<&str> = request
        .body
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let title = lines.first().copied().unwrap_or("Hello");
    let width = request.width().clamp(160.0, 640.0);
    let mut scene = Scene::new();
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, 64.0),
        radius: 10.0,
        fill: Some(Brush::Token("surface".into())),
        stroke: Some(Stroke::new(1.0, Brush::Token("accent".into()))),
    });
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 10.0, 5.0, 44.0),
        radius: 2.5,
        fill: Some(Brush::Token("accent".into())),
        stroke: None,
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(title)],
        at: Point::new(18.0, 10.0),
        size: request.font_size().max(12.0),
        brush: Brush::Token("text".into()),
    });
    if let Some(note) = lines.get(1) {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(*note)],
            at: Point::new(18.0, 36.0),
            size: 13.0,
            brush: Brush::Token("text-muted".into()),
        });
    }
    Some(scene)
}

fn render_base_view(request: &BaseViewRequest<'_>) -> Option<Scene> {
    let message = format!("Hello base view: {}", request.kind);
    let mut scene = Scene::new();
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(message)],
        at: Point::new(0.0, 0.0),
        size: request.font_size().max(12.0),
        brush: Brush::Token("text".into()),
    });
    Some(scene)
}

fn run_insert(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let editor = host
        .editor()
        .ok_or_else(|| Error::Editor("host has no editor".into()))?;
    editor.insert_text("Hello from a plugin");
    Ok(CommandResult::message("inserted"))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("hello manifest")
}

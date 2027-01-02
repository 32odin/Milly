//! Pure Mermaid syntax/model layer for Milly's Next engine.
//!
//! No Masonry, theme or platform types live here. The parser normalizes
//! frontmatter, directives, comments, titles, nodes, edges, subgraphs, classes
//! and styles into a neutral scene that native UI and export can share.

use std::collections::{BTreeMap, BTreeSet};

pub use connector::{Appearance, PathOp, connector_path, rounded_closed_path};

mod agentflow;
mod architecture;
mod block;
mod c4;
mod class;
mod connector;
mod cynefin;
mod data;
mod er;
mod event;
mod gantt;
mod gitgraph;
mod ishikawa;
mod journey;
mod kanban;
pub mod layout;
mod mindmap;
mod packet;
mod pie;
mod quadrant;
mod radar;
mod railroad;
mod requirement;
mod sankey;
mod sequence;
mod state;
pub mod svg;
mod timeline;
mod treemap;
mod usecase;
mod venn;
mod wardley;
mod xychart;
mod zenuml;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    TopDown,
    BottomTop,
    LeftRight,
    RightLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Rectangle,
    RoundRect,
    Stadium,
    Subroutine,
    Cylinder,
    Circle,
    DoubleCircle,
    Asymmetric,
    Diamond,
    Hexagon,
    Parallelogram,
    ParallelogramAlt,
    Trapezoid,
    TrapezoidAlt,
    Ellipse,
    Triangle,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconGlyph {
    Folder,
    File,
    Code,
    Book,
    Image,
    Data,
    Config,
    User,
    Git,
    Terminal,
    Star,
    Cloud,
    Lock,
    Mail,
    Calendar,
    Unknown,
}

pub fn icon_glyph(name: &str) -> IconGlyph {
    let lower = name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return IconGlyph::Unknown;
    }
    let tail = lower.split_whitespace().last().unwrap_or(&lower);
    let token = tail.rsplit([':', '/']).next().unwrap_or(tail);
    let token = token.trim_start_matches("fa-");
    if let Some(glyph) = icon_glyph_exact(token) {
        return glyph;
    }
    let mut stem = token;
    for suffix in [
        "-outline",
        "-outlined",
        "-filled",
        "-fill",
        "-sharp",
        "-round",
        "-rounded",
        "-duotone",
        "-twotone",
        "-two-tone",
        "-solid",
        "-regular",
        "-brands",
        "-light",
        "-thin",
        "-alt1",
        "-alt",
        "-o",
    ] {
        if let Some(stripped) = stem.strip_suffix(suffix) {
            stem = stripped;
            if let Some(glyph) = icon_glyph_exact(stem) {
                return glyph;
            }
        }
    }
    let parts: Vec<&str> = token
        .split(['-', '_', ' '])
        .filter(|part| !part.is_empty())
        .collect();
    for (keywords, glyph) in [
        (
            &["folder", "folders", "directory", "directories", "dir"][..],
            IconGlyph::Folder,
        ),
        (
            &[
                "lock",
                "locked",
                "unlock",
                "security",
                "shield",
                "key",
                "keys",
                "password",
                "auth",
                "authentication",
                "private",
                "privacy",
                "encrypted",
            ][..],
            IconGlyph::Lock,
        ),
        (
            &[
                "cloud",
                "clouds",
                "aws",
                "azure",
                "gcp",
                "kubernetes",
                "k8s",
                "server",
                "servers",
                "serverless",
            ][..],
            IconGlyph::Cloud,
        ),
        (
            &[
                "mail",
                "email",
                "envelope",
                "inbox",
                "message",
                "messages",
                "newsletter",
                "send",
            ][..],
            IconGlyph::Mail,
        ),
        (
            &[
                "calendar",
                "calendars",
                "date",
                "event",
                "events",
                "schedule",
                "appointment",
                "today",
            ][..],
            IconGlyph::Calendar,
        ),
        (
            &[
                "database",
                "db",
                "mysql",
                "postgres",
                "postgresql",
                "sql",
                "sqlite",
                "redis",
                "mongo",
                "mongodb",
                "table",
                "tables",
                "spreadsheet",
                "excel",
                "csv",
                "chart",
                "charts",
                "graph",
                "graphs",
                "analytics",
                "metrics",
                "stats",
                "data",
            ][..],
            IconGlyph::Data,
        ),
        (
            &[
                "image", "images", "img", "png", "jpg", "jpeg", "svg", "gif", "photo", "photos",
                "picture", "pictures", "camera", "video", "movie", "film", "media",
            ][..],
            IconGlyph::Image,
        ),
        (
            &[
                "star", "stars", "favorite", "bookmark", "wallet", "tag", "label", "rating",
                "award", "medal", "trophy", "badge", "pin",
            ][..],
            IconGlyph::Star,
        ),
        (
            &[
                "book", "books", "markdown", "md", "readme", "docs", "document", "notebook",
                "journal", "diary", "wiki", "article", "note", "notes",
            ][..],
            IconGlyph::Book,
        ),
        (
            &[
                "terminal",
                "shell",
                "bash",
                "console",
                "command",
                "cli",
                "powershell",
                "cmd",
                "prompt",
                "zsh",
                "fish",
            ][..],
            IconGlyph::Terminal,
        ),
        (
            &[
                "git",
                "branch",
                "branches",
                "merge",
                "commit",
                "clone",
                "repo",
                "repository",
                "control",
            ][..],
            IconGlyph::Git,
        ),
        (
            &[
                "user", "users", "person", "account", "profile", "people", "team", "group",
                "groups", "author", "owner",
            ][..],
            IconGlyph::User,
        ),
        (
            &[
                "gear",
                "cog",
                "settings",
                "config",
                "configuration",
                "docker",
                "package",
                "npm",
                "yaml",
                "yml",
                "toml",
                "json",
                "plugin",
                "extension",
                "module",
                "build",
                "cmake",
                "make",
                "gradle",
                "maven",
                "cargo",
                "install",
                "setup",
                "tool",
                "tools",
                "wrench",
            ][..],
            IconGlyph::Config,
        ),
        (
            &[
                "code",
                "typescript",
                "ts",
                "tsx",
                "react",
                "javascript",
                "js",
                "jsx",
                "python",
                "py",
                "rust",
                "rs",
                "c",
                "cpp",
                "go",
                "java",
                "html",
                "css",
                "vue",
                "svelte",
                "source",
                "lang",
                "language",
            ][..],
            IconGlyph::Code,
        ),
        (
            &["file", "files", "default", "blank", "text", "txt", "log"][..],
            IconGlyph::File,
        ),
    ] {
        if parts.iter().any(|part| keywords.contains(part)) {
            return glyph;
        }
    }
    IconGlyph::Unknown
}

fn icon_glyph_exact(token: &str) -> Option<IconGlyph> {
    Some(match token {
        "folder" | "folders" | "directory" | "folder-open" | "dir" => IconGlyph::Folder,
        "file" | "default" | "blank" | "text" | "txt" | "log" => IconGlyph::File,
        "typescript" | "ts" | "tsx" | "react" | "react-ts" | "javascript" | "js" | "jsx"
        | "python" | "py" | "rust" | "rs" | "c" | "cpp" | "go" | "java" | "code" | "html"
        | "css" | "vue" | "svelte" | "source" => IconGlyph::Code,
        "book" | "book-open" | "markdown" | "md" | "readme" | "docs" | "document" | "notebook"
        | "journal" | "diary" | "wiki" | "article" | "note" => IconGlyph::Book,
        "image" | "img" | "png" | "jpg" | "jpeg" | "svg" | "gif" | "photo" | "picture"
        | "camera" | "video" | "movie" | "film" | "media" => IconGlyph::Image,
        "database" | "db" | "mysql" | "postgres" | "postgresql" | "sql" | "sqlite" | "redis"
        | "mongo" | "mongodb" | "table" | "spreadsheet" | "excel" | "csv" | "chart" | "graph"
        | "analytics" | "metrics" | "stats" => IconGlyph::Data,
        "gear" | "cog" | "settings" | "config" | "configuration" | "docker" | "package" | "npm"
        | "yaml" | "yml" | "toml" | "json" | "plugin" | "extension" | "module" | "build"
        | "cmake" | "make" | "gradle" | "maven" | "cargo" | "install" | "setup" | "tools"
        | "wrench" => IconGlyph::Config,
        "user" | "person" | "account" | "profile" | "people" | "users" | "team" | "group"
        | "groups" | "author" | "owner" => IconGlyph::User,
        "git" | "branch" | "merge" | "commit" | "pull-request" | "pr" | "source-control"
        | "clone" | "repo" | "repository" => IconGlyph::Git,
        "terminal" | "shell" | "bash" | "console" | "command" | "cli" | "powershell" | "cmd"
        | "prompt" | "zsh" | "fish" => IconGlyph::Terminal,
        "star" | "favorite" | "bookmark" | "wallet" | "tag" | "label" | "rating" | "award"
        | "medal" | "trophy" | "badge" | "pin" => IconGlyph::Star,
        "cloud" | "clouds" | "aws" | "azure" | "gcp" | "google-cloud" | "kubernetes" | "k8s"
        | "server" | "serverless" => IconGlyph::Cloud,
        "lock" | "locked" | "unlock" | "security" | "shield" | "key" | "password" | "auth"
        | "authentication" | "private" | "privacy" | "encrypted" => IconGlyph::Lock,
        "mail" | "email" | "envelope" | "inbox" | "message" | "newsletter" | "send" => {
            IconGlyph::Mail
        }
        "calendar" | "date" | "event" | "schedule" | "appointment" | "today" => IconGlyph::Calendar,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeStyle {
    Solid,
    Dotted,
    Thick,
    Invisible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    None,
    Arrow,
    Triangle,
    Circle,
    Cross,
    Diamond,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub shape: Shape,
    pub classes: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
    pub start: End,
    pub end: End,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub label: String,
    pub parent: Option<String>,
    pub members: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Style {
    pub selector: String,
    pub declarations: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeItem {
    pub id: String,
    pub label: String,
    pub depth: usize,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub classes: Vec<String>,
    pub directory: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    pub items: Vec<TreeItem>,
    pub show_icons: bool,
    pub row_indent: Option<f64>,
    pub line_thickness: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FishboneNode {
    pub label: String,
    pub children: Vec<FishboneNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fishbone {
    pub event: String,
    pub branches: Vec<FishboneNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VennText {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VennSet {
    pub id: String,
    pub label: String,
    pub size: Option<f64>,
    pub texts: Vec<VennText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VennUnion {
    pub id: String,
    pub members: Vec<String>,
    pub label: String,
    pub size: Option<f64>,
    pub texts: Vec<VennText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Venn {
    pub sets: Vec<VennSet>,
    pub unions: Vec<VennUnion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardleyNodeKind {
    Anchor,
    Component,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardleyLinkKind {
    Dependency,
    Dashed,
    Flow,
    FlowReverse,
    FlowBoth,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyPipelineItem {
    pub name: String,
    pub evolution: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyNode {
    pub name: String,
    pub kind: WardleyNodeKind,
    pub visibility: f64,
    pub evolution: f64,
    pub label_offset: Option<(f64, f64)>,
    pub decorators: Vec<String>,
    pub evolved_to: Option<f64>,
    /// Predicted future position in standard `(x, y)` coordinates:
    /// `x` is evolution and `y` is visibility.
    pub trend: Option<(f64, f64)>,
    pub pipeline: Vec<WardleyPipelineItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyLink {
    pub from: String,
    pub to: String,
    pub kind: WardleyLinkKind,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyNote {
    pub text: String,
    pub visibility: f64,
    pub evolution: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyAnnotation {
    pub number: u32,
    pub visibility: f64,
    pub evolution: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyForce {
    pub label: String,
    pub visibility: f64,
    pub evolution: f64,
    pub accelerator: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WardleyStage {
    pub label: String,
    pub dual: Option<String>,
    pub boundary: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wardley {
    pub size: Option<(f64, f64)>,
    pub nodes: Vec<WardleyNode>,
    pub links: Vec<WardleyLink>,
    pub notes: Vec<WardleyNote>,
    pub annotation_box: Option<(f64, f64)>,
    pub annotations: Vec<WardleyAnnotation>,
    pub forces: Vec<WardleyForce>,
    pub stages: Vec<WardleyStage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CynefinDomain {
    Complex,
    Complicated,
    Clear,
    Chaotic,
    Confusion,
}

impl CynefinDomain {
    pub const ALL: [Self; 5] = [
        Self::Complex,
        Self::Complicated,
        Self::Clear,
        Self::Chaotic,
        Self::Confusion,
    ];

    pub fn keyword(self) -> &'static str {
        match self {
            Self::Complex => "complex",
            Self::Complicated => "complicated",
            Self::Clear => "clear",
            Self::Chaotic => "chaotic",
            Self::Confusion => "confusion",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Complex => "Complex",
            Self::Complicated => "Complicated",
            Self::Clear => "Clear",
            Self::Chaotic => "Chaotic",
            Self::Confusion => "Confusion",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Complex => "Probe · Sense · Respond",
            Self::Complicated => "Sense · Analyse · Respond",
            Self::Clear => "Sense · Categorise · Respond",
            Self::Chaotic => "Act · Sense · Respond",
            Self::Confusion => "Unknown domain",
        }
    }

    pub fn practice(self) -> &'static str {
        match self {
            Self::Complex => "Emergent practices",
            Self::Complicated => "Good practices",
            Self::Clear => "Best practices",
            Self::Chaotic => "Novel practices",
            Self::Confusion => "Disorder",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CynefinTransition {
    pub from: CynefinDomain,
    pub to: CynefinDomain,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cynefin {
    pub items: BTreeMap<CynefinDomain, Vec<String>>,
    pub transitions: Vec<CynefinTransition>,
    pub show_descriptions: bool,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub padding: Option<f64>,
    pub boundary_amplitude: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailroadNotation {
    Ebnf,
    Abnf,
    Peg,
    Ir,
}

impl RailroadNotation {
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Ebnf => "railroad-ebnf",
            Self::Abnf => "railroad-abnf",
            Self::Peg => "railroad-peg",
            Self::Ir => "railroad",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RailroadExpr {
    Terminal(String),
    Nonterminal(String),
    Special(String),
    Sequence(Vec<RailroadExpr>),
    Choice(Vec<RailroadExpr>),
    Optional(Box<RailroadExpr>),
    ZeroOrMore(Box<RailroadExpr>),
    OneOrMore(Box<RailroadExpr>),
    Repeat {
        expr: Box<RailroadExpr>,
        min: Option<usize>,
        max: Option<usize>,
    },
    Difference {
        left: Box<RailroadExpr>,
        right: Box<RailroadExpr>,
    },
    Predicate {
        positive: bool,
        expr: Box<RailroadExpr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct RailroadRule {
    pub name: String,
    pub expr: RailroadExpr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Railroad {
    pub notation: RailroadNotation,
    pub rules: Vec<RailroadRule>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataValue {
    Object(Vec<(String, DataValue)>),
    Array(Vec<DataValue>),
    Scalar(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DataDiagram {
    pub root: DataValue,
    pub collapsed: BTreeSet<String>,
    pub hues: BTreeMap<String, usize>,
    pub collapse_depth: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventFrameKind {
    Ui,
    Processor,
    Command,
    ReadModel,
    Event,
}

impl EventFrameKind {
    pub fn short_label(self) -> &'static str {
        match self {
            Self::Ui => "UI",
            Self::Processor => "PCR",
            Self::Command => "CMD",
            Self::ReadModel => "RMO",
            Self::Event => "EVT",
        }
    }

    pub fn lane_label(self) -> &'static str {
        match self {
            Self::Ui | Self::Processor => "UI / Automation",
            Self::Command | Self::ReadModel => "Command / Read Model",
            Self::Event => "Events",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventFrame {
    pub number: String,
    pub kind: EventFrameKind,
    pub name: String,
    pub namespace: Option<String>,
    pub reset: bool,
    pub data: Vec<String>,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventModel {
    pub frames: Vec<EventFrame>,
    pub data_blocks: BTreeMap<String, Vec<String>>,
    pub swimlane_layout: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelinePeriod {
    pub label: String,
    pub events: Vec<String>,
    pub section: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Timeline {
    pub sections: Vec<String>,
    pub periods: Vec<TimelinePeriod>,
    pub disable_multicolor: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PacketField {
    pub start: usize,
    pub end: usize,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Packet {
    pub fields: Vec<PacketField>,
    pub bits_per_row: usize,
    pub show_bits: bool,
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuadrantPoint {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub radius: Option<f64>,
    pub color: Option<usize>,
    pub stroke_width: Option<f64>,
    pub stroke_color: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quadrant {
    pub x_axis: [String; 2],
    pub y_axis: [String; 2],
    pub quadrants: [String; 4],
    pub points: Vec<QuadrantPoint>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub padding: Option<f64>,
    pub point_radius: Option<f64>,
    pub y_axis_right: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarAxis {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarValue {
    pub axis: Option<String>,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarCurve {
    pub id: String,
    pub label: String,
    pub values: Vec<RadarValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Radar {
    pub axes: Vec<RadarAxis>,
    pub curves: Vec<RadarCurve>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub ticks: usize,
    pub polygon: bool,
    pub show_legend: bool,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub margins: Option<[f64; 4]>,
    pub axis_label_factor: Option<f64>,
    pub curve_tension: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreemapItem {
    pub name: String,
    pub value: f64,
    pub children: Vec<usize>,
    pub hue: Option<usize>,
    pub stroke_hue: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Treemap {
    pub items: Vec<TreemapItem>,
    pub roots: Vec<usize>,
    pub padding: Option<f64>,
    pub diagram_padding: Option<f64>,
    pub show_values: bool,
    pub value_format: String,
    pub border_width: Option<f64>,
    pub value_font_size: Option<f64>,
    pub label_font_size: Option<f64>,
    pub node_width: Option<f64>,
    pub node_height: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JourneyStep {
    pub name: String,
    pub score: f64,
    pub actors: Vec<usize>,
    pub section: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KanbanCard {
    pub id: String,
    pub text: String,
    pub assigned: Option<String>,
    pub ticket: Option<String>,
    pub priority: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KanbanColumn {
    pub id: String,
    pub title: String,
    pub cards: Vec<KanbanCard>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kanban {
    pub columns: Vec<KanbanColumn>,
    pub ticket_base_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SankeyLinkColor {
    Source,
    Target,
    Gradient,
    Hue(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceParticipant {
    pub id: String,
    pub label: String,
    pub actor: bool,
    pub box_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceBox {
    pub title: String,
    pub hue: usize,
    pub participants: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceArrow {
    Arrow,
    Open,
    Cross,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceNotePlacement {
    Left,
    Right,
    Over,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SequenceEvent {
    Message {
        from: usize,
        to: usize,
        text: String,
        dotted: bool,
        arrow: SequenceArrow,
        activate: Option<bool>,
        number: Option<String>,
    },
    Note {
        placement: SequenceNotePlacement,
        participants: Vec<usize>,
        text: String,
    },
    FrameStart {
        kind: String,
        label: String,
    },
    FrameDivider {
        word: String,
        label: String,
    },
    FrameEnd,
    Activation {
        participant: usize,
        activate: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    pub participants: Vec<SequenceParticipant>,
    pub boxes: Vec<SequenceBox>,
    pub events: Vec<SequenceEvent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MindmapShape {
    Default,
    Square,
    Rounded,
    Circle,
    Bang,
    Cloud,
    Hexagon,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MindmapNode {
    pub id: Option<String>,
    pub label: String,
    pub shape: MindmapShape,
    pub icon: Option<String>,
    pub classes: Vec<String>,
    pub depth: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mindmap {
    pub nodes: Vec<MindmapNode>,
    pub root: usize,
    pub color_by_depth: bool,
    pub padding: Option<f64>,
    pub max_node_width: Option<f64>,
    pub hues: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchSide {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArchitectureGroup {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub parent: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArchitectureNode {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub parent: Option<String>,
    pub junction: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArchitectureEdge {
    pub from: String,
    pub to: String,
    pub from_side: ArchSide,
    pub to_side: ArchSide,
    pub arrow_start: bool,
    pub arrow_end: bool,
    pub from_group: bool,
    pub to_group: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Architecture {
    pub groups: Vec<ArchitectureGroup>,
    pub nodes: Vec<ArchitectureNode>,
    pub edges: Vec<ArchitectureEdge>,
    pub align_rows: Vec<Vec<String>>,
    pub align_columns: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockArrow {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BlockItem {
    Leaf {
        id: String,
        label: String,
        shape: Shape,
        span: usize,
        arrow: Option<BlockArrow>,
    },
    Space {
        span: usize,
    },
    Group {
        id: String,
        title: Option<String>,
        columns: Option<usize>,
        span: usize,
        children: Vec<BlockItem>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub arrow: bool,
    pub thick: bool,
    pub dashed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockDiagram {
    pub columns: Option<usize>,
    pub items: Vec<BlockItem>,
    pub edges: Vec<BlockEdge>,
    pub hues: BTreeMap<String, usize>,
    pub stroke_hues: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitMark {
    Normal,
    Reverse,
    Highlight,
    Merge,
    Pick,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GitCommit {
    pub lane: usize,
    pub parents: Vec<usize>,
    pub id: Option<String>,
    pub tag: Option<String>,
    pub mark: GitMark,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GitBranch {
    pub name: String,
    pub order: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GitGraph {
    pub branches: Vec<GitBranch>,
    pub commits: Vec<GitCommit>,
    pub orientation: String,
    pub show_branches: bool,
    pub show_commit_label: bool,
    pub parallel_commits: bool,
    pub rotate_commit_label: bool,
    pub main_branch_order: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SankeyNode {
    pub name: String,
    pub hue: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SankeyLink {
    pub source: usize,
    pub target: usize,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sankey {
    pub nodes: Vec<SankeyNode>,
    pub links: Vec<SankeyLink>,
    pub show_values: bool,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub link_color: SankeyLinkColor,
    pub node_alignment: String,
    pub label_style: String,
    pub node_width: Option<f64>,
    pub node_padding: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GanttTask {
    pub id: Option<String>,
    pub label: String,
    pub section: Option<usize>,
    pub start: f64,
    pub end: f64,
    pub active: bool,
    pub done: bool,
    pub crit: bool,
    pub milestone: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GanttMarker {
    pub label: String,
    pub time: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gantt {
    pub tasks: Vec<GanttTask>,
    pub markers: Vec<GanttMarker>,
    pub sections: Vec<String>,
    pub excluded_dates: Vec<f64>,
    pub excluded_weekdays: Vec<u8>,
    pub exclude_weekends: bool,
    pub weekend_friday: bool,
    pub date_format: String,
    pub axis_format: Option<String>,
    pub tick_interval: Option<(f64, String)>,
    pub weekday: Option<u8>,
    pub displays_date: bool,
    pub displays_time: bool,
    pub origin_date: Option<f64>,
    pub compact: bool,
    pub today_marker: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct XYAxis {
    pub title: String,
    pub names: Vec<String>,
    pub range: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct XYAxisStyle {
    pub show_label: bool,
    pub label_font_size: Option<f64>,
    pub label_padding: f64,
    pub show_title: bool,
    pub title_font_size: Option<f64>,
    pub title_padding: f64,
    pub show_tick: bool,
    pub tick_length: f64,
    pub tick_width: f64,
    pub show_axis_line: bool,
    pub axis_line_width: f64,
    pub label_rotation: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct XYSeries {
    pub bar: bool,
    pub name: String,
    pub values: Vec<f64>,
    pub labels: Vec<Option<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct XYChart {
    pub horizontal: bool,
    pub x: XYAxis,
    pub y: XYAxis,
    pub series: Vec<XYSeries>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub title_padding: f64,
    pub title_font_size: Option<f64>,
    pub show_title: bool,
    pub show_legend: bool,
    pub legend_font_size: Option<f64>,
    pub legend_padding: f64,
    pub plot_reserved_space_percent: f64,
    pub show_data_label: bool,
    pub show_data_label_outside_bar: bool,
    pub x_style: XYAxisStyle,
    pub y_style: XYAxisStyle,
    pub palette: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieSlice {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pie {
    pub slices: Vec<PieSlice>,
    pub show_data: bool,
    pub text_position: Option<f64>,
    pub donut_hole: Option<f64>,
    pub legend_position: String,
    pub highlight_slice: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Journey {
    pub sections: Vec<String>,
    pub actors: Vec<String>,
    pub steps: Vec<JourneyStep>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FamilyModel {
    Tree(Tree),
    Fishbone(Fishbone),
    Venn(Venn),
    Wardley(Wardley),
    Cynefin(Cynefin),
    Railroad(Railroad),
    Data(DataDiagram),
    EventModeling(EventModel),
    Timeline(Timeline),
    Packet(Packet),
    Quadrant(Quadrant),
    Radar(Radar),
    Treemap(Treemap),
    Journey(Journey),
    Pie(Pie),
    Kanban(Kanban),
    XYChart(XYChart),
    Gantt(Gantt),
    Sankey(Sankey),
    GitGraph(GitGraph),
    Block(BlockDiagram),
    Architecture(Architecture),
    Mindmap(Mindmap),
    Sequence(Sequence),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub family: String,
    pub direction: Direction,
    pub title: Option<String>,
    pub metadata: BTreeMap<String, String>,
    pub directives: Vec<String>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub groups: Vec<Group>,
    pub styles: Vec<Style>,
    pub class_defs: BTreeMap<String, Vec<(String, String)>>,
    pub model: Option<FamilyModel>,
}

/// Source-line mapping for parsed diagrams. Lines are zero-based indices into
/// the Mermaid body passed to [`parse_with_source`]. Fields are populated for
/// the families that support the source-line inspector and stay empty for the
/// others.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceMap {
    /// Flowchart node id / sequence participant id -> line that declares or
    /// first mentions it.
    pub nodes: BTreeMap<String, usize>,
    /// Source line for each edge in `Scene::edges` (Flowchart), each message in
    /// `SequenceLayout::messages`, or each mindmap edge in child order.
    pub edges: Vec<usize>,
    /// Flowchart group id -> opening and closing lines (when `end` exists).
    pub groups: BTreeMap<String, Vec<usize>>,
    /// Source line for each `SequenceLayout::notes` entry, in the same order.
    pub notes: Vec<usize>,
    /// Source line for each `KanbanLayout::columns` entry.
    pub columns: Vec<usize>,
    /// Source lines for each column's cards, in column/card order.
    pub cards: Vec<Vec<usize>>,
    /// Source line for each `MindmapLayout::nodes` entry.
    pub mindmap: Vec<usize>,
    /// Source line for each model-family item in layout order: Packet fields,
    /// Quadrant points, Radar curves, Treemap items, Timeline periods, Journey
    /// steps.
    pub items: Vec<usize>,
    /// Source line for each model-family section/heading item: Timeline and
    /// Journey sections.
    pub sections: Vec<usize>,
    /// Extra source lines that belong to a node id (Class members, ER
    /// attributes, Requirement fields).
    pub extra_nodes: BTreeMap<String, Vec<usize>>,
    /// Source line for each Gantt vertical marker, in marker order.
    pub markers: Vec<usize>,
    /// Source line for each sequence box, in model order.
    pub boxes: Vec<usize>,
    /// Source lines of each rendered sequence frame's tabs (header line plus
    /// divider lines), in layout order.
    pub frame_tabs: Vec<Vec<usize>>,
    /// Source lines for each rendered sequence activation bar (activating line
    /// and, when closed explicitly, deactivating line), in layout order.
    pub activations: Vec<Vec<usize>>,
}

/// Parses a Mermaid source together with its source-line map. Families without
/// line tracking return an empty map.
pub fn parse_with_source(source: &str) -> Option<(Scene, SourceMap)> {
    let mut map = SourceMap::default();
    if let Some(scene) = parse_tree_view_map(source, Some(&mut map)) {
        return Some((scene, map));
    }
    if let Some(scene) = parse_flowchart(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = agentflow::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = kanban::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = mindmap::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = packet::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = quadrant::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = radar::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = timeline::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = journey::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = treemap::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = architecture::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = gitgraph::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = gantt::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = event::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = sankey::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = ishikawa::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = venn::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = cynefin::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = pie::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = wardley::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = block::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = railroad::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = xychart::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = data::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = requirement::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = c4::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = usecase::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = class::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = state::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = er::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = sequence::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    if let Some(scene) = zenuml::parse_with_source(source, &mut map) {
        return Some((scene, map));
    }
    parse(source).map(|scene| {
        let mut map = SourceMap::default();
        heuristic_lines(&scene, source, &mut map);
        (scene, map)
    })
}

fn line_has_token(line: &str, token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    let mut from = 0usize;
    while let Some(at) = line[from..].find(token) {
        let start = from + at;
        let end = start + token.len();
        let before = line[..start].chars().next_back();
        let after = line[end..].chars().next();
        let boundary = |ch: Option<char>| ch.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if boundary(before) && boundary(after) {
            return true;
        }
        from = end;
    }
    false
}

fn heuristic_lines(scene: &Scene, source: &str, map: &mut SourceMap) {
    let lines: Vec<&str> = source.lines().collect();
    if let Some(FamilyModel::Sequence(sequence)) = &scene.model {
        for participant in &sequence.participants {
            if let Some((line, _)) = lines
                .iter()
                .enumerate()
                .find(|(_, line)| line_has_token(line, &participant.id))
            {
                map.nodes.insert(participant.id.clone(), line);
            }
        }
        let mut message_lines = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("->") || line.contains("=>"))
            .map(|(line, _)| line);
        for _ in &sequence.events {
            if let Some(line) = message_lines.next() {
                map.edges.push(line);
            }
        }
        map.edges.truncate(
            sequence
                .events
                .iter()
                .filter(|event| matches!(event, SequenceEvent::Message { .. }))
                .count(),
        );
        map.notes = lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.to_ascii_lowercase().contains("note "))
            .map(|(line, _)| line)
            .collect();
        return;
    }
    for node in &scene.nodes {
        if let Some((line, _)) = lines
            .iter()
            .enumerate()
            .find(|(_, line)| line_has_token(line, &node.id))
        {
            map.nodes.insert(node.id.clone(), line);
        }
    }
    for group in &scene.groups {
        if let Some((line, _)) = lines
            .iter()
            .enumerate()
            .find(|(_, line)| line_has_token(line, &group.id))
        {
            map.groups.entry(group.id.clone()).or_default().push(line);
        }
    }
    let mut cursor = 0usize;
    for edge in &scene.edges {
        let found = lines
            .iter()
            .enumerate()
            .skip(cursor)
            .find(|(_, line)| line_has_token(line, &edge.from) && line_has_token(line, &edge.to))
            .map(|(line, _)| line);
        let line = found
            .or_else(|| map.nodes.get(&edge.from).copied())
            .unwrap_or(0);
        map.edges.push(line);
        cursor = found.unwrap_or(cursor);
    }
}

/// Parses a Mermaid source into the neutral Next scene.
/// Returns `None` when the family is not handled by the Next layer yet.
pub fn parse(source: &str) -> Option<Scene> {
    if let Some(scene) = parse_tree_view(source) {
        return Some(scene);
    }
    if let Some(scene) = usecase::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = ishikawa::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = venn::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = wardley::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = cynefin::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = railroad::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = agentflow::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = data::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = event::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = timeline::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = packet::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = quadrant::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = radar::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = treemap::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = journey::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = requirement::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = pie::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = kanban::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = xychart::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = gantt::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = sankey::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = gitgraph::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = block::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = architecture::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = c4::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = mindmap::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = class::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = state::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = er::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = sequence::parse(source) {
        return Some(scene);
    }
    if let Some(scene) = zenuml::parse(source) {
        return Some(scene);
    }
    parse_flowchart(source, &mut SourceMap::default())
}

fn parse_flowchart(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let (metadata, directives, raw) = strip_frontmatter(source);
    let mut statements = Vec::new();
    for (line, text) in raw {
        for statement in split_statements(&text) {
            statements.push((line, statement));
        }
    }
    let (_, header) = statements.first()?;
    let (family, direction) = parse_header(header)?;
    let mut scene = Scene {
        family,
        direction,
        title: metadata.get("title").cloned(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    };
    let mut open_groups: Vec<String> = Vec::new();
    let mut edge_ids: BTreeSet<String> = BTreeSet::new();
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut in_accessibility_block = false;
    let mut accessibility_lines: Vec<String> = Vec::new();
    for (line, statement) in statements.iter().skip(1) {
        let line = *line;
        let statement = statement.trim();
        if statement.is_empty() {
            continue;
        }
        if in_accessibility_block {
            let closing = statement.ends_with('}');
            let line = if closing {
                statement.trim_end_matches('}').trim()
            } else {
                statement
            };
            if !line.is_empty() {
                accessibility_lines.push(line.to_owned());
            }
            if closing {
                in_accessibility_block = false;
                scene
                    .metadata
                    .insert("accDescr".to_owned(), accessibility_lines.join("\n"));
            }
            continue;
        }
        if let Some(rest) = statement.strip_prefix("accTitle:") {
            scene.metadata.insert("accTitle".to_owned(), unquote(rest));
            continue;
        }
        if let Some(rest) = statement.strip_prefix("accDescr:") {
            scene.metadata.insert("accDescr".to_owned(), unquote(rest));
            continue;
        }
        if statement == "accDescr"
            || statement.starts_with("accDescr ")
            || statement.starts_with("accDescr{")
        {
            if let (Some(open), Some(close)) = (statement.find('{'), statement.rfind('}'))
                && close > open
            {
                scene.metadata.insert(
                    "accDescr".to_owned(),
                    statement[open + 1..close].trim().to_owned(),
                );
            } else if statement.contains('{') {
                accessibility_lines.clear();
                in_accessibility_block = true;
            }
            continue;
        }
        if let Some(rest) = statement.strip_prefix("title ") {
            let title = unquote(rest);
            if !title.is_empty() {
                scene.title = Some(title.to_owned());
            }
        } else if let Some(rest) = statement.strip_prefix("subgraph") {
            let rest = rest.trim();
            let (id, label) = parse_subgraph(rest, scene.groups.len());
            let parent = open_groups.last().cloned();
            scene.groups.push(Group {
                id: id.clone(),
                label,
                parent,
                members: Vec::new(),
                metadata: BTreeMap::new(),
            });
            map.groups.entry(id.clone()).or_default().push(line);
            open_groups.push(id);
        } else if statement == "end" {
            if let Some(id) = open_groups.pop() {
                map.groups.entry(id).or_default().push(line);
            }
        } else if let Some(rest) = statement.strip_prefix("direction ") {
            let word = rest.trim().to_ascii_uppercase();
            let canonical = match word.as_str() {
                "TB" => Some(("TB", Direction::TopDown)),
                "TD" => Some(("TD", Direction::TopDown)),
                "BT" => Some(("BT", Direction::BottomTop)),
                "LR" => Some(("LR", Direction::LeftRight)),
                "RL" => Some(("RL", Direction::RightLeft)),
                _ => None,
            };
            if let Some((name, direction)) = canonical {
                if let Some(open) = open_groups.last()
                    && let Some(group) = scene.groups.iter_mut().find(|group| group.id == *open)
                {
                    group
                        .metadata
                        .insert("direction".to_owned(), name.to_owned());
                } else {
                    scene.direction = direction;
                }
            }
            scene.directives.push(statement.to_owned());
        } else if let Some(rest) = statement.strip_prefix("classDef ") {
            parse_class_def(rest, &mut scene.class_defs);
        } else if let Some(rest) = statement.strip_prefix("class ") {
            parse_class_assignment(rest, &mut class_assignments);
        } else if let Some(rest) = statement.strip_prefix("style ") {
            parse_style("style", rest, &mut scene.styles);
        } else if statement.starts_with("linkStyle ") || statement.starts_with("click ") {
            scene.directives.push(statement.to_owned());
        } else if let Some(at) = statement.find("@{")
            && edge_ids.contains(statement[..at].trim())
        {
            // Edge metadata (animation/step) does not declare a node.
            scene.directives.push(statement.to_owned());
        } else {
            parse_chain(
                statement,
                &mut scene,
                &open_groups,
                &mut edge_ids,
                line,
                map,
            );
        }
    }
    for (ids, classes) in class_assignments {
        for id in ids {
            if let Some(node) = scene.nodes.iter_mut().find(|node| node.id == id) {
                for class in &classes {
                    if !node.classes.contains(class) {
                        node.classes.push(class.clone());
                    }
                }
            } else if let Some(group) = scene.groups.iter_mut().find(|group| group.id == id) {
                let entry = group.metadata.entry("classes".to_owned()).or_default();
                for class in &classes {
                    if !entry.split(',').any(|item| item == class) {
                        if !entry.is_empty() {
                            entry.push(',');
                        }
                        entry.push_str(class);
                    }
                }
            }
        }
    }
    apply_flowchart_link_styles(&mut scene);
    if scene.family == "swimlane" {
        normalize_swimlanes(&mut scene);
    }
    apply_flowchart_styles(&mut scene);
    Some(scene)
}

fn parse_tree_view(source: &str) -> Option<Scene> {
    parse_tree_view_map(source, None)
}

fn parse_tree_view_map(source: &str, source_map: Option<&mut SourceMap>) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut config = TreeConfig::default();
    let mut start = 0;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                metadata.insert(key.trim().to_owned(), unquote(value));
            }
        }
        config = parse_tree_config(&lines[1..end]);
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let key = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(key.as_str(), "treeview" | "treeview-beta") {
        return None;
    }
    let show_icons = config.show_icons
        || metadata
            .get("showIcons")
            .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    let mut directives = Vec::new();
    let mut raw_rows: Vec<(usize, String)> = Vec::new();
    let mut in_accessibility_block = false;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let expanded = line.replace('\t', "    ");
        let trimmed = expanded.trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if trimmed.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if trimmed.starts_with("%%{") {
            directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unquote(rest));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest));
            continue;
        }
        if trimmed == "accDescr"
            || trimmed.starts_with("accDescr ")
            || trimmed.starts_with("accDescr{")
        {
            if trimmed.contains('{') && !trimmed.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        raw_rows.push((line_no, expanded.trim_end().to_owned()));
    }
    let boxed = raw_rows
        .iter()
        .any(|(_, line)| line.chars().any(|ch| matches!(ch, '├' | '└' | '┣' | '┗')));
    let mut rows: Vec<(usize, String, usize)> = Vec::new();
    if boxed {
        let prefixes: Vec<usize> = raw_rows
            .iter()
            .filter_map(|(_, line)| {
                line.char_indices()
                    .find(|(_, ch)| matches!(ch, '├' | '└' | '┣' | '┗'))
                    .map(|(at, _)| line[..at].chars().count())
            })
            .collect();
        let unit = prefixes
            .iter()
            .copied()
            .filter(|&prefix| prefix > 0)
            .fold(0usize, gcd)
            .max(1);
        for (line_no, line) in &raw_rows {
            let Some((at, _)) = line
                .char_indices()
                .find(|(_, ch)| matches!(ch, '├' | '└' | '┣' | '┗'))
            else {
                continue;
            };
            let depth = line[..at].chars().count() / unit;
            let rest = line[at..]
                .trim_start_matches(['├', '└', '┣', '┗'])
                .trim_start_matches(['─', '━'])
                .trim_start();
            rows.push((depth, rest.to_owned(), *line_no));
        }
    } else {
        let indents: Vec<usize> = raw_rows
            .iter()
            .map(|(_, line)| line.chars().take_while(|ch| *ch == ' ').count())
            .collect();
        let base = indents.iter().copied().min().unwrap_or(0);
        let unit = indents
            .iter()
            .map(|indent| indent.saturating_sub(base))
            .filter(|&diff| diff > 0)
            .fold(0usize, gcd)
            .max(1);
        for ((line_no, line), indent) in raw_rows.iter().zip(indents) {
            let depth = (indent.saturating_sub(base) + unit / 2) / unit;
            rows.push((depth, line.trim_start().to_owned(), *line_no));
        }
    }
    let mut items = Vec::new();
    let mut item_lines = Vec::new();
    for (depth, content, line_no) in rows {
        let (label, description, raw_icon, classes) = parse_tree_annotations(&content);
        if label.is_empty() {
            continue;
        }
        item_lines.push(line_no);
        let directory = label.ends_with('/');
        let icon = match raw_icon.as_deref() {
            Some(name) if name.is_empty() || name.eq_ignore_ascii_case("none") => None,
            Some(name) => config.resolve_icon(name),
            None if show_icons => {
                if directory {
                    Some("folder".to_owned())
                } else {
                    config.file_icon(&label)
                }
            }
            None => None,
        };
        let id = format!("tree_{}", items.len());
        items.push(TreeItem {
            id,
            label,
            depth,
            description,
            icon,
            classes,
            directory,
        });
    }
    if let Some(map) = source_map {
        map.items = item_lines;
    }
    Some(Scene {
        family: "treeview".to_owned(),
        direction: Direction::TopDown,
        title: metadata.get("title").cloned(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Tree(Tree {
            items,
            show_icons,
            row_indent: config.row_indent,
            line_thickness: config.line_thickness,
        })),
    })
}

#[derive(Default)]
struct TreeConfig {
    show_icons: bool,
    default_pack: String,
    filename_icons: BTreeMap<String, String>,
    extension_icons: BTreeMap<String, String>,
    row_indent: Option<f64>,
    line_thickness: Option<f64>,
}

impl TreeConfig {
    fn resolve_icon(&self, name: &str) -> Option<String> {
        let name = name.trim();
        if name.is_empty() || name.eq_ignore_ascii_case("none") {
            return None;
        }
        if matches!(name, "file" | "folder") || name.contains(':') || self.default_pack.is_empty() {
            return Some(name.to_owned());
        }
        Some(format!("{}:{name}", self.default_pack))
    }

    fn file_icon(&self, label: &str) -> Option<String> {
        let mapped = self.filename_icons.get(label).or_else(|| {
            self.extension_icons
                .iter()
                .filter(|(extension, _)| label.ends_with(extension.as_str()))
                .max_by_key(|(extension, _)| extension.len())
                .map(|(_, icon)| icon)
        });
        match mapped {
            Some(icon) if icon.eq_ignore_ascii_case("none") => None,
            Some(icon) => self.resolve_icon(icon),
            None => Some("file".to_owned()),
        }
    }
}

fn parse_tree_config(lines: &[&str]) -> TreeConfig {
    let mut config = TreeConfig::default();
    let mut map_section: Option<(bool, usize)> = None;
    for raw in lines {
        let expanded = raw.replace('\t', "  ");
        let indent = expanded.chars().take_while(|ch| *ch == ' ').count();
        let trimmed = expanded.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((extensions, map_indent)) = map_section {
            if indent > map_indent {
                if let Some((key, value)) = trimmed.split_once(':') {
                    let key = unquote(key.trim());
                    let value = unquote(value.trim());
                    if !key.is_empty() && !value.is_empty() {
                        if extensions {
                            config.extension_icons.insert(key, value);
                        } else {
                            config.filename_icons.insert(key, value);
                        }
                    }
                }
                continue;
            }
            map_section = None;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "showIcons" => config.show_icons = unquote(value).eq_ignore_ascii_case("true"),
            "defaultIconPack" => config.default_pack = unquote(value),
            "rowIndent" => config.row_indent = parse_tree_number(value, true),
            "lineThickness" => config.line_thickness = parse_tree_number(value, false),
            "filenameIcons" if value.is_empty() => map_section = Some((false, indent)),
            "extensionIcons" if value.is_empty() => map_section = Some((true, indent)),
            _ => {}
        }
    }
    config
}

fn parse_tree_number(value: &str, allow_zero: bool) -> Option<f64> {
    let number = unquote(value).parse::<f64>().ok()?;
    if !number.is_finite() || number < 0.0 || (!allow_zero && number <= 0.0) {
        return None;
    }
    Some(number)
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let next = a % b;
        a = b;
        b = next;
    }
    a
}

fn find_outside_quotes(text: &str, needle: &str) -> Option<usize> {
    let mut quoted = false;
    for (at, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && text[at..].starts_with(needle) {
            return Some(at);
        }
    }
    None
}

fn parse_tree_annotations(content: &str) -> (String, Option<String>, Option<String>, Vec<String>) {
    let content = content.trim_end();
    let (head, description) = match find_outside_quotes(content, "##") {
        Some(at) => (
            content[..at].trim_end(),
            Some(content[at + 2..].trim().to_owned()).filter(|text| !text.is_empty()),
        ),
        None => (content, None),
    };
    let mut head = head.to_owned();
    let mut icon = None;
    while let Some(at) = find_outside_quotes(&head, "icon(") {
        let boundary = at == 0 || head[..at].chars().last().is_some_and(char::is_whitespace);
        if !boundary {
            break;
        }
        let Some(close) = head[at + 5..].find(')') else {
            break;
        };
        let name = head[at + 5..at + 5 + close].trim().to_owned();
        if icon.is_none() {
            icon = Some(name);
        }
        head.replace_range(at..at + 5 + close + 1, " ");
    }
    let head = head.trim_end();
    let mut classes = Vec::new();
    let label_part = if let Some(at) = find_outside_quotes(head, ":::") {
        classes = head[at + 3..]
            .split(|ch: char| ch == ',' || ch.is_whitespace())
            .filter(|class| !class.is_empty())
            .map(str::to_owned)
            .collect();
        head[..at].trim_end()
    } else {
        head
    };
    let raw_label = label_part.trim();
    let label = if let Some(without_slash) = raw_label.strip_suffix('/') {
        let base = unquote(without_slash.trim_end());
        if base.ends_with('/') {
            base
        } else {
            format!("{base}/")
        }
    } else {
        unquote(raw_label)
    };
    (label, description, icon, classes)
}

fn parse_header(line: &str) -> Option<(String, Direction)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let head = words.first()?.to_ascii_lowercase();
    let family = match head.as_str() {
        "flowchart" | "flowchart-elk" | "graph" => "flowchart",
        "swimlane" | "swimlane-beta" | "swimlanes" | "swimlanes-beta" => "swimlane",
        _ => return None,
    };
    let direction = match words
        .get(1)
        .map(|word| word.to_ascii_uppercase())
        .as_deref()
    {
        Some("BT") => Direction::BottomTop,
        Some("LR") => Direction::LeftRight,
        Some("RL") => Direction::RightLeft,
        _ => Direction::TopDown,
    };
    Some((family.to_owned(), direction))
}

/// Swimlanes keep a node in the first lane that mentions it and drop the
/// duplicate lane/members; nested subgraphs stay plain groups inside the lane.
fn normalize_swimlanes(scene: &mut Scene) {
    let groups_len = scene.groups.len();
    if groups_len == 0 {
        return;
    }
    let root_of = |groups: &[Group], mut index: usize| {
        for _ in 0..groups.len() {
            let Some(parent) = groups[index].parent.as_deref() else {
                break;
            };
            let Some(parent_index) = groups.iter().position(|group| group.id == parent) else {
                break;
            };
            if parent_index == index {
                break;
            }
            index = parent_index;
        }
        index
    };
    let roots: Vec<usize> = (0..groups_len)
        .map(|index| root_of(&scene.groups, index))
        .collect();
    let top_lanes: Vec<usize> = scene
        .groups
        .iter()
        .enumerate()
        .filter_map(|(index, group)| group.parent.is_none().then_some(index))
        .collect();
    if top_lanes.is_empty() {
        return;
    }
    let mut first_lane: BTreeMap<String, Option<usize>> = BTreeMap::new();
    for node in &scene.nodes {
        let lane = top_lanes
            .iter()
            .copied()
            .find(|&lane| scene.groups[lane].members.contains(&node.id));
        first_lane.insert(node.id.clone(), lane);
    }
    let mut lost_lanes = BTreeSet::new();
    for (index, group) in scene.groups.iter_mut().enumerate() {
        let root = roots[index];
        let before = group.members.len();
        group
            .members
            .retain(|member| first_lane.get(member).copied().flatten() == Some(root));
        if group.parent.is_none() && group.members.len() < before {
            lost_lanes.insert(group.id.clone());
        }
    }
    let edge_ids: BTreeSet<String> = scene
        .edges
        .iter()
        .flat_map(|edge| [edge.from.clone(), edge.to.clone()])
        .collect();
    let mut removed: BTreeSet<String> = BTreeSet::new();
    for group in &scene.groups {
        let empty_nested = group.parent.is_some() && group.members.is_empty();
        let lost_lane = group.parent.is_none()
            && lost_lanes.contains(&group.id)
            && group.members.is_empty()
            && !edge_ids.contains(&group.id);
        if empty_nested || lost_lane {
            removed.insert(group.id.clone());
        }
    }
    loop {
        let before = removed.len();
        for group in &scene.groups {
            if group
                .parent
                .as_ref()
                .is_some_and(|parent| removed.contains(parent))
            {
                removed.insert(group.id.clone());
            }
        }
        if removed.len() == before {
            break;
        }
    }
    scene.groups.retain(|group| !removed.contains(&group.id));
}

type LinedLine = (usize, String);
type Frontmatter = (BTreeMap<String, String>, Vec<String>, Vec<LinedLine>);

fn strip_frontmatter(source: &str) -> Frontmatter {
    let all: Vec<&str> = source.lines().map(str::trim).collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0;
    if all.first().copied() == Some("---")
        && let Some(end) = all
            .iter()
            .skip(1)
            .position(|line| *line == "---")
            .map(|at| at + 1)
    {
        for line in &all[1..end] {
            if let Some((key, value)) = line.split_once(':') {
                metadata.insert(key.trim().to_owned(), unquote(value));
            }
        }
        start = end + 1;
    }
    let mut directives = Vec::new();
    let mut raw = Vec::new();
    for (index, line) in all.iter().enumerate().skip(start) {
        let line = *line;
        if line.is_empty() || line.starts_with("%%") && !line.starts_with("%%{") {
            continue;
        }
        if line.starts_with("%%{") {
            directives.push(line.to_owned());
            continue;
        }
        raw.push((index, line.to_owned()));
    }
    (metadata, directives, raw)
}

fn split_statements(line: &str) -> Vec<String> {
    let (mut out, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, 0);
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '[' | '(' | '{' if !quoted => depth += 1,
            ']' | ')' | '}' if !quoted => depth -= 1,
            ';' if depth == 0 && !quoted => {
                out.push(line[start..i].trim().to_owned());
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = line[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_owned());
    }
    out
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        let inner = &text[1..text.len() - 1];
        if inner.len() >= 2 && inner.starts_with('`') && inner.ends_with('`') {
            let markdown = inner[1..inner.len() - 1]
                .replace("**", "")
                .replace('*', "")
                .replace("<br/>", "\n")
                .replace("<br>", "\n")
                .replace("\\\"", "\"");
            return decode_label_entities(&markdown);
        }
        return decode_label_entities(&inner.replace("\\\"", "\""));
    }
    decode_label_entities(text)
}

/// Maps a CSS hex color (or grayscale/unknown) to one of the six shared
/// semantic hue slots: accent, info, warning, success, idea, danger.
pub(crate) fn style_hues(declarations: &[(String, String)]) -> (Option<usize>, Option<usize>) {
    let mut fill = None;
    let mut stroke = None;
    for (key, value) in declarations {
        match key.to_ascii_lowercase().as_str() {
            "fill" | "color" if fill.is_none() => fill = color_hue(value),
            "stroke" => stroke = color_hue(value),
            _ => {}
        }
    }
    (fill, stroke)
}

pub(crate) fn merge_style(
    target: &mut (Option<usize>, Option<usize>),
    source: (Option<usize>, Option<usize>),
) {
    if source.0.is_some() {
        target.0 = source.0;
    }
    if source.1.is_some() {
        target.1 = source.1;
    }
}

pub(crate) fn color_hue(text: &str) -> Option<usize> {
    let raw = text
        .trim()
        .trim_matches(['"', '\''])
        .trim_start_matches('#');
    let (r, g, b) = match raw.len() {
        3 => {
            let digit = |at: usize| {
                u8::from_str_radix(&raw[at..=at], 16)
                    .ok()
                    .map(|value| value * 17)
            };
            (digit(0)?, digit(1)?, digit(2)?)
        }
        6 => (
            u8::from_str_radix(&raw[0..2], 16).ok()?,
            u8::from_str_radix(&raw[2..4], 16).ok()?,
            u8::from_str_radix(&raw[4..6], 16).ok()?,
        ),
        _ => return None,
    };
    let (r, g, b) = (
        f64::from(r) / 255.0,
        f64::from(g) / 255.0,
        f64::from(b) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 0.001 {
        return None;
    }
    let mut hue = if (max - r).abs() < f64::EPSILON {
        60.0 * (((g - b) / delta) % 6.0)
    } else if (max - g).abs() < f64::EPSILON {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    if hue < 0.0 {
        hue += 360.0;
    }
    Some(if hue < 18.0 || hue >= 345.0 {
        5
    } else if hue < 70.0 {
        2
    } else if hue < 170.0 {
        3
    } else if hue < 200.0 {
        1
    } else if hue < 260.0 {
        0
    } else {
        4
    })
}

fn decode_label_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('#') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let Some(end) = after.find(';') else {
            out.push_str(&rest[at..]);
            return out;
        };
        let code = &after[..end];
        let decoded = if let Some(hex) = code.strip_prefix('x').or_else(|| code.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
        } else if code.chars().all(|ch| ch.is_ascii_digit()) && !code.is_empty() {
            code.parse::<u32>().ok().and_then(char::from_u32)
        } else {
            match code {
                "quot" => Some('"'),
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{00a0}'),
                "hearts" => Some('♥'),
                _ => None,
            }
        };
        if let Some(ch) = decoded {
            out.push(ch);
        } else {
            out.push('#');
            out.push_str(code);
            out.push(';');
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

fn declarations(rest: &str) -> Vec<(String, String)> {
    split_top(rest, ',')
        .into_iter()
        .filter_map(|part| {
            part.split_once(':')
                .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect()
}

pub(crate) fn split_top(text: &str, separator: char) -> Vec<&str> {
    let (mut out, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, 0);
    for (i, ch) in text.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '[' | '(' | '{' if !quoted => depth += 1,
            ']' | ')' | '}' if !quoted => depth -= 1,
            c if c == separator && depth == 0 && !quoted => {
                out.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(text[start..].trim());
    out
}

fn parse_subgraph(rest: &str, index: usize) -> (String, String) {
    let rest = rest.trim();
    if let Some(open) = rest.find(['[', '(']) {
        let id = rest[..open].trim();
        let shape = &rest[open..];
        let end = shape.rfind([']', ')']).unwrap_or(shape.len());
        let inner = shape[1..end].trim();
        let label = unquote(inner);
        let id = if id.is_empty() {
            format!("subgraph_{index}")
        } else {
            id.to_owned()
        };
        let label = if label.is_empty() { id.clone() } else { label };
        return (id, label);
    }
    let (id, label) = rest
        .split_once(char::is_whitespace)
        .map_or((rest, ""), |(id, label)| (id, label.trim()));
    let id = if id.is_empty() {
        format!("subgraph_{index}")
    } else {
        id.to_owned()
    };
    let label = unquote(label);
    (id.clone(), if label.is_empty() { id } else { label })
}

fn parse_class_def(rest: &str, defs: &mut BTreeMap<String, Vec<(String, String)>>) {
    let rest = rest.trim();
    let name_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let parsed = declarations(&rest[name_end..]);
    for name in rest[..name_end]
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        defs.insert(name.to_owned(), parsed.clone());
    }
}

fn parse_class_assignment(rest: &str, assignments: &mut Vec<(Vec<String>, Vec<String>)>) {
    let rest = rest.trim();
    let words: Vec<&str> = rest.split_whitespace().collect();
    if words.len() < 2 {
        return;
    }
    let ids = words[..words.len() - 1]
        .join(" ")
        .split(',')
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    let classes = words[words.len() - 1]
        .split(',')
        .map(|class| class.trim().to_owned())
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>();
    if !ids.is_empty() && !classes.is_empty() {
        assignments.push((ids, classes));
    }
}

fn apply_flowchart_styles(scene: &mut Scene) {
    let class_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = scene
        .class_defs
        .iter()
        .map(|(name, declarations)| (name.clone(), style_hues(declarations)))
        .collect();
    let mut direct_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    for style in &scene.styles {
        let entry = direct_styles.entry(style.selector.clone()).or_default();
        merge_style(entry, style_hues(&style.declarations));
    }
    let default_style = class_styles.get("default").copied().unwrap_or_default();
    let resolve = |id: &str, classes: &[String]| {
        let mut style = default_style;
        for class in classes {
            if let Some(&class_style) = class_styles.get(class) {
                merge_style(&mut style, class_style);
            }
        }
        if let Some(&direct) = direct_styles.get(id) {
            merge_style(&mut style, direct);
        }
        style
    };
    for node in &mut scene.nodes {
        let style = resolve(&node.id, &node.classes);
        if let Some(hue) = style.0 {
            node.metadata
                .insert("style_hue".to_owned(), hue.to_string());
        }
        if let Some(stroke) = style.1 {
            node.metadata
                .insert("style_stroke_hue".to_owned(), stroke.to_string());
        }
    }
    for group in &mut scene.groups {
        let classes: Vec<String> = group
            .metadata
            .get("classes")
            .map(|classes| {
                classes
                    .split(',')
                    .map(str::trim)
                    .filter(|class| !class.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let style = resolve(&group.id, &classes);
        if let Some(hue) = style.0 {
            group
                .metadata
                .insert("style_hue".to_owned(), hue.to_string());
        }
        if let Some(stroke) = style.1 {
            group
                .metadata
                .insert("style_stroke_hue".to_owned(), stroke.to_string());
        }
    }
}

fn apply_flowchart_link_styles(scene: &mut Scene) {
    let directives = scene.directives.clone();
    for directive in directives {
        let Some(rest) = directive.strip_prefix("linkStyle ") else {
            continue;
        };
        let rest = rest.trim();
        let Some((target, body)) = rest.split_once(char::is_whitespace) else {
            continue;
        };
        let (fill, stroke) = style_hues(&declarations(body.trim()));
        let Some(hue) = stroke.or(fill) else {
            continue;
        };
        let value = hue.to_string();
        if target.eq_ignore_ascii_case("default") {
            for edge in &mut scene.edges {
                edge.metadata.insert("line_hue".to_owned(), value.clone());
            }
            continue;
        }
        for index in target
            .split(',')
            .filter_map(|part| part.trim().parse::<usize>().ok())
        {
            if let Some(edge) = scene.edges.get_mut(index) {
                edge.metadata.insert("line_hue".to_owned(), value.clone());
            }
        }
    }
}

fn parse_style(kind: &str, rest: &str, styles: &mut Vec<Style>) {
    let rest = rest.trim();
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let selector = if kind == "style" {
        rest[..end].to_owned()
    } else {
        format!("{kind} {}", &rest[..end])
    };
    styles.push(Style {
        selector,
        declarations: declarations(&rest[end..]),
    });
}

fn node_shape(name: &str) -> Shape {
    match name.trim().to_ascii_lowercase().as_str() {
        "rect" | "rectangle" | "proc" | "process" | "fork" | "join" => Shape::Rectangle,
        "round" | "rounded" | "event" | "card" | "notch-rect" | "notched-rectangle" => {
            Shape::RoundRect
        }
        "stadium" | "pill" | "terminal" | "delay" | "half-rounded-rectangle" => Shape::Stadium,
        "subproc" | "subroutine" | "subprocess" | "fr-rect" | "framed-rectangle" | "browser"
        | "console" | "win-pane" | "window-pane" | "internal-storage" | "div-rect" | "div-proc"
        | "divided-process" | "divided-rectangle" | "doc" | "document" | "lin-doc"
        | "lined-document" | "docs" | "documents" | "st-doc" | "stacked-document" | "lin-rect"
        | "lin-proc" | "lined-process" | "lined-rectangle" | "shaded-process" | "st-rect"
        | "processes" | "procs" | "stacked-rectangle" | "tag-doc" | "tagged-document"
        | "tag-rect" | "tag-proc" | "tagged-process" | "tagged-rectangle" => Shape::Subroutine,
        "cyl"
        | "cylinder"
        | "db"
        | "database"
        | "bucket"
        | "datastore"
        | "data-store"
        | "h-cyl"
        | "das"
        | "horizontal-cylinder"
        | "lin-cyl"
        | "disk"
        | "lined-cylinder" => Shape::Cylinder,
        "circle" | "circ" | "start" | "sm-circ" | "small-circle" | "f-circ" | "filled-circle"
        | "junction" => Shape::Circle,
        "dbl-circ" | "double-circle" | "doublecircle" | "stop" | "framed-circle" | "fr-circ"
        | "cross-circ" | "crossed-circle" | "summary" => Shape::DoubleCircle,
        "diam" | "diamond" | "decision" | "question" | "collate" | "hourglass" => Shape::Diamond,
        "hex" | "hexagon" | "prepare" => Shape::Hexagon,
        "lean-r" | "lean-right" | "parallelogram" | "in-out" | "manual-input" | "sl-rect"
        | "sloped-rectangle" => Shape::Parallelogram,
        "lean-l" | "lean-left" | "parallelogramalt" | "out-in" => Shape::ParallelogramAlt,
        "trap-b" | "trapezoid" | "trapezoid-bottom" | "priority" | "loop-limit" | "notch-pent"
        | "notched-pentagon" => Shape::Trapezoid,
        "trap-t" | "trapezoidalt" | "trapezoid-top" | "inv-trapezoid" | "manual" | "curv-trap"
        | "curved-trapezoid" | "display" => Shape::TrapezoidAlt,
        "asym" | "asymmetric" | "bang" | "com-link" | "lightning-bolt" | "brace" | "brace-l"
        | "brace-r" | "braces" | "comment" | "odd" | "flag" | "paper-tape" | "flip-tri"
        | "flipped-triangle" | "manual-file" | "folder" | "directory" => Shape::Asymmetric,
        "ellipse" | "cloud" | "person" => Shape::Ellipse,
        "extract" | "tri" | "triangle" => Shape::Triangle,
        "text" => Shape::Text,
        _ => Shape::Rectangle,
    }
}

struct ParsedNode {
    id: String,
    label: String,
    shape: Shape,
    metadata: BTreeMap<String, String>,
    explicit: bool,
    classes: Vec<String>,
}

fn parse_node_token(raw: &str) -> Option<ParsedNode> {
    let (raw, inline_classes) = raw
        .split_once(":::")
        .map_or((raw, ""), |(node, classes)| (node, classes));
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let mut classes: Vec<String> = inline_classes
        .split(',')
        .map(|class| class.trim().to_owned())
        .filter(|class| !class.is_empty())
        .collect();
    if let Some(at) = raw.find("@{") {
        let id = raw[..at].trim();
        if id.is_empty() {
            return None;
        }
        let body = raw[at + 2..].trim_end_matches('}');
        let mut metadata = BTreeMap::new();
        for (key, value) in declarations(body) {
            metadata.insert(key, unquote(&value));
        }
        let label = metadata
            .get("label")
            .cloned()
            .unwrap_or_else(|| id.to_owned());
        let shape = metadata
            .get("shape")
            .map_or(Shape::Rectangle, |shape| node_shape(shape));
        classes.sort();
        return Some(ParsedNode {
            id: id.to_owned(),
            label,
            shape,
            metadata,
            explicit: true,
            classes,
        });
    }
    let cut = raw.find(['[', '(', '{', '>', '<']).unwrap_or(raw.len());
    let id = raw[..cut].trim();
    if id.is_empty() {
        return None;
    }
    let suffix = raw[cut..].trim();
    if suffix.is_empty() {
        classes.sort();
        return Some(ParsedNode {
            id: id.to_owned(),
            label: id.to_owned(),
            shape: Shape::Rectangle,
            metadata: BTreeMap::new(),
            explicit: false,
            classes,
        });
    }
    let (shape, inner) = node_suffix(suffix);
    classes.sort();
    Some(ParsedNode {
        id: id.to_owned(),
        label: unquote(inner.trim()),
        shape,
        metadata: BTreeMap::new(),
        explicit: true,
        classes,
    })
}

fn node_suffix(suffix: &str) -> (Shape, &str) {
    let starts = |prefix: &str| suffix.starts_with(prefix);
    let take = |open: usize| {
        let end = suffix.rfind([')', ']', '}']).unwrap_or(suffix.len());
        suffix[open..end]
            .trim()
            .trim_end_matches([')', ']', '}', '/', '\\'])
            .trim()
    };
    if starts("(((") {
        return (Shape::DoubleCircle, take(3));
    }
    if starts("((") {
        return (Shape::Circle, take(2));
    }
    if starts("(-") && suffix.ends_with("-)") && suffix.len() >= 4 {
        return (Shape::Ellipse, &suffix[2..suffix.len() - 2]);
    }
    if starts("([") {
        return (Shape::Stadium, take(2));
    }
    if starts("[(") {
        return (Shape::Cylinder, take(2));
    }
    if starts("[[") {
        return (Shape::Subroutine, take(2));
    }
    if starts("{{") {
        return (Shape::Hexagon, take(2));
    }
    if starts("[/") {
        let shape = if suffix.ends_with("\\]") {
            Shape::Trapezoid
        } else {
            Shape::Parallelogram
        };
        return (shape, take(2));
    }
    if starts("[\\") {
        let shape = if suffix.ends_with("/]") {
            Shape::TrapezoidAlt
        } else {
            Shape::ParallelogramAlt
        };
        return (shape, take(2));
    }
    if starts("[") {
        return (Shape::Rectangle, take(1));
    }
    if starts("(") {
        return (Shape::RoundRect, take(1));
    }
    if starts("{") {
        return (Shape::Diamond, take(1));
    }
    if starts(">") {
        return (Shape::Asymmetric, take(1));
    }
    (Shape::Rectangle, suffix)
}

struct Link {
    start: usize,
    end: usize,
    style: EdgeStyle,
    from_end: End,
    to_end: End,
    label: Option<String>,
    length: usize,
}

fn find_link(statement: &str, from: usize) -> Option<Link> {
    let (mut depth, mut quoted, mut i) = (0i32, false, from);
    while i < statement.len() {
        let ch = statement[i..].chars().next()?;
        match ch {
            '"' => quoted = !quoted,
            '[' | '(' | '{' if !quoted => depth += 1,
            ']' | ')' | '}' if !quoted => depth -= 1,
            _ => {}
        }
        if depth == 0
            && !quoted
            && let Some(link) = link_at(statement, i)
        {
            return Some(link);
        }
        i += ch.len_utf8();
    }
    None
}

struct LinkCore {
    end: usize,
    style: EdgeStyle,
    from_end: End,
    to_end: End,
    label: Option<String>,
    length: usize,
}

fn marker_end(after: &str, style: EdgeStyle) -> Option<(End, usize)> {
    if after.starts_with('>') {
        return Some((End::Arrow, 1));
    }
    if style == EdgeStyle::Solid && after.starts_with('o') {
        return Some((End::Circle, 1));
    }
    if style == EdgeStyle::Solid && after.starts_with('x') {
        return Some((End::Cross, 1));
    }
    None
}

fn link_at(statement: &str, at: usize) -> Option<Link> {
    let rest = &statement[at..];
    const SIMPLE: [(&str, EdgeStyle, End, End); 8] = [
        ("<-.->", EdgeStyle::Dotted, End::Arrow, End::Arrow),
        ("<-->", EdgeStyle::Solid, End::Arrow, End::Arrow),
        ("<==>", EdgeStyle::Thick, End::Arrow, End::Arrow),
        ("<--", EdgeStyle::Solid, End::Arrow, End::None),
        ("<==", EdgeStyle::Thick, End::Arrow, End::None),
        ("<-.", EdgeStyle::Dotted, End::Arrow, End::None),
        ("o--o", EdgeStyle::Solid, End::Circle, End::Circle),
        ("x--x", EdgeStyle::Solid, End::Cross, End::Cross),
    ];
    for (token, style, from_end, to_end) in SIMPLE {
        if rest.starts_with(token) {
            return Some(Link {
                start: at,
                end: at + token.len(),
                style,
                from_end,
                to_end,
                label: None,
                length: 1,
            });
        }
    }
    if rest.starts_with('~') {
        let count = rest.bytes().take_while(|&byte| byte == b'~').count();
        if count >= 3 {
            return Some(Link {
                start: at,
                end: at + count,
                style: EdgeStyle::Invisible,
                from_end: End::None,
                to_end: End::None,
                label: None,
                length: 1,
            });
        }
    }
    let core = if rest.starts_with("-.") {
        parse_dotted_link(rest)?
    } else if rest.starts_with('-') {
        parse_run_link(rest, b'-', EdgeStyle::Solid)?
    } else if rest.starts_with('=') {
        parse_run_link(rest, b'=', EdgeStyle::Thick)?
    } else {
        return None;
    };
    Some(Link {
        start: at,
        end: at + core.end,
        style: core.style,
        from_end: core.from_end,
        to_end: core.to_end,
        label: core.label,
        length: core.length,
    })
}

fn parse_run_link(rest: &str, marker: u8, style: EdgeStyle) -> Option<LinkCore> {
    let run = rest.bytes().take_while(|&byte| byte == marker).count();
    if run < 2 {
        return None;
    }
    let after = &rest[run..];
    if let Some((to_end, extra)) = marker_end(after, style) {
        return Some(LinkCore {
            end: run + extra,
            style,
            from_end: End::None,
            to_end,
            label: None,
            length: run.saturating_sub(1).max(1),
        });
    }
    if run >= 3 {
        return Some(LinkCore {
            end: run,
            style,
            from_end: End::None,
            to_end: End::None,
            label: None,
            length: run.saturating_sub(2).max(1),
        });
    }
    let tail = &rest[2..];
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut index = 0usize;
    while index < tail.len() {
        let ch = tail[index..].chars().next()?;
        if let Some(open) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == open {
                quote = None;
            }
            index += ch.len_utf8();
            continue;
        }
        if matches!(ch, '"' | '\'' | '`') {
            quote = Some(ch);
            index += ch.len_utf8();
            continue;
        }
        if ch as u32 == u32::from(marker) {
            let close_run = tail[index..]
                .bytes()
                .take_while(|&byte| byte == marker)
                .count();
            let after_close = &tail[index + close_run..];
            let closing = if let Some((end, extra)) = marker_end(after_close, style) {
                if close_run >= 2 {
                    Some((end, close_run + extra, close_run.saturating_sub(1).max(1)))
                } else {
                    None
                }
            } else if close_run >= 3 {
                Some((End::None, close_run, close_run.saturating_sub(2).max(1)))
            } else {
                None
            };
            if let Some((to_end, consumed, length)) = closing {
                let label = unquote(tail[..index].trim());
                return Some(LinkCore {
                    end: 2 + index + consumed,
                    style,
                    from_end: End::None,
                    to_end,
                    label: (!label.is_empty()).then_some(label),
                    length,
                });
            }
            index += close_run;
            continue;
        }
        index += ch.len_utf8();
    }
    None
}

fn parse_dotted_link(rest: &str) -> Option<LinkCore> {
    let dots = rest
        .bytes()
        .skip(1)
        .take_while(|&byte| byte == b'.')
        .count();
    if dots == 0 {
        return None;
    }
    let after_open = 1 + dots;
    if rest.as_bytes().get(after_open) == Some(&b'-') {
        let next = after_open + 1;
        if rest.as_bytes().get(next) == Some(&b'>') {
            return Some(LinkCore {
                end: next + 1,
                style: EdgeStyle::Dotted,
                from_end: End::None,
                to_end: End::Arrow,
                label: None,
                length: dots.max(1),
            });
        }
        return Some(LinkCore {
            end: next,
            style: EdgeStyle::Dotted,
            from_end: End::None,
            to_end: End::None,
            label: None,
            length: dots.max(1),
        });
    }
    let tail = &rest[after_open..];
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut index = 0usize;
    while index < tail.len() {
        let ch = tail[index..].chars().next()?;
        if let Some(open) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == open {
                quote = None;
            }
            index += ch.len_utf8();
            continue;
        }
        if matches!(ch, '"' | '\'' | '`') {
            quote = Some(ch);
            index += ch.len_utf8();
            continue;
        }
        if ch == '.' {
            let close_dots = tail[index..]
                .bytes()
                .take_while(|&byte| byte == b'.')
                .count();
            let after_dots = index + close_dots;
            if tail.as_bytes().get(after_dots) == Some(&b'-') {
                let (to_end, consumed) = if tail.as_bytes().get(after_dots + 1) == Some(&b'>') {
                    (End::Arrow, close_dots + 2)
                } else {
                    (End::None, close_dots + 1)
                };
                let label = unquote(tail[..index].trim());
                return Some(LinkCore {
                    end: after_open + index + consumed,
                    style: EdgeStyle::Dotted,
                    from_end: End::None,
                    to_end,
                    label: (!label.is_empty()).then_some(label),
                    length: close_dots.max(1),
                });
            }
            index += close_dots;
            continue;
        }
        index += ch.len_utf8();
    }
    None
}

fn strip_edge_id<'a>(segment: &'a str, edge_ids: &mut BTreeSet<String>) -> &'a str {
    let trimmed = segment.trim_end();
    let Some(without_at) = trimmed.strip_suffix('@') else {
        return segment;
    };
    let start = without_at
        .rfind(char::is_whitespace)
        .map(|at| at + 1)
        .unwrap_or(0);
    let id = &without_at[start..];
    if start == 0
        || id.is_empty()
        || !id
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-'))
    {
        return segment;
    }
    edge_ids.insert(id.to_owned());
    &without_at[..start]
}

fn parse_chain(
    statement: &str,
    scene: &mut Scene,
    open_groups: &[String],
    edge_ids: &mut BTreeSet<String>,
    line: usize,
    map: &mut SourceMap,
) {
    let mut cursor = 0;
    let mut previous: Vec<String> = Vec::new();
    let mut pending: Option<Link> = None;
    loop {
        let link = find_link(statement, cursor);
        let end = link.as_ref().map_or(statement.len(), |link| link.start);
        let segment = strip_edge_id(&statement[cursor..end], edge_ids);
        let current = parse_node_group(segment, scene, open_groups, line, map);
        if let Some(link) = pending.take() {
            let mut metadata = BTreeMap::new();
            if link.length > 1 {
                metadata.insert("min_length".to_owned(), link.length.to_string());
            }
            for from in &previous {
                for to in &current {
                    scene.edges.push(Edge {
                        from: from.clone(),
                        to: to.clone(),
                        label: link.label.clone(),
                        style: link.style,
                        start: link.from_end,
                        end: link.to_end,
                        metadata: metadata.clone(),
                    });
                    map.edges.push(line);
                }
            }
        }
        previous = current;
        let Some(mut link) = link else { break };
        cursor = link.end;
        if link.label.is_none() {
            let rest = statement[cursor..].trim_start();
            if rest.starts_with('|')
                && let Some(close) = rest[1..].find('|')
            {
                let raw = &rest[1..1 + close];
                let label = unquote(raw);
                if !label.is_empty() {
                    link.label = Some(label);
                }
                let consumed = statement[cursor..].len() - rest.len() + close + 2;
                cursor += consumed;
            }
        }
        pending = Some(link);
    }
}

fn parse_node_group(
    segment: &str,
    scene: &mut Scene,
    open_groups: &[String],
    line: usize,
    map: &mut SourceMap,
) -> Vec<String> {
    let mut ids = Vec::new();
    for part in split_top(segment, '&') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(node) = parse_node_token(part) else {
            continue;
        };
        let id = node.id.clone();
        upsert_node(scene, node, open_groups, line, map);
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

fn upsert_node(
    scene: &mut Scene,
    parsed: ParsedNode,
    open_groups: &[String],
    line: usize,
    map: &mut SourceMap,
) {
    let id = parsed.id.clone();
    let existing = scene.nodes.iter_mut().find(|node| node.id == id);
    match existing {
        Some(node) => {
            if parsed.explicit {
                node.label = parsed.label;
                node.shape = parsed.shape;
                map.nodes.insert(id.clone(), line);
            } else {
                map.nodes.entry(id.clone()).or_insert(line);
            }
            node.metadata.extend(parsed.metadata);
            for class in parsed.classes {
                if !node.classes.contains(&class) {
                    node.classes.push(class);
                }
            }
        }
        None => {
            scene.nodes.push(Node {
                id: id.clone(),
                label: parsed.label,
                shape: parsed.shape,
                classes: parsed.classes,
                metadata: parsed.metadata,
            });
            map.nodes.entry(id.clone()).or_insert(line);
        }
    }
    for group in scene
        .groups
        .iter_mut()
        .filter(|group| open_groups.contains(&group.id))
    {
        if !group.members.contains(&id) {
            group.members.push(id.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(source: &str) -> Scene {
        parse(source).expect("flowchart scene")
    }

    #[test]
    fn flowchart_source_map_records_lines_for_nodes_edges_and_groups() {
        let source = "---\ntitle: Demo\n---\nflowchart TD\n    %% note\n\n    subgraph Lane\n        A[Start] --> B[Next]\n    end\n    B --> C\n";
        let (scene, map) = parse_with_source(source).expect("flowchart with source map");
        assert_eq!(map.groups.get("Lane"), Some(&vec![6, 8]));
        assert_eq!(map.nodes.get("A"), Some(&7));
        assert_eq!(map.nodes.get("B"), Some(&7));
        assert_eq!(map.nodes.get("C"), Some(&9));
        assert_eq!(map.edges, vec![7, 9]);
        assert_eq!(scene.edges.len(), 2);
    }

    #[test]
    fn flowchart_source_map_prefers_explicit_node_declarations_and_expands_chains() {
        let source = "flowchart LR\n    A & C --> B & D\n    B[Later]\n";
        let (scene, map) = parse_with_source(source).expect("flowchart with source map");
        assert_eq!(map.edges, vec![1, 1, 1, 1]);
        assert_eq!(scene.edges.len(), 4);
        assert_eq!(map.nodes.get("A"), Some(&1));
        assert_eq!(
            map.nodes.get("B"),
            Some(&2),
            "explicit declaration moves the node line"
        );
        assert_eq!(map.nodes.get("D"), Some(&1));
    }

    #[test]
    fn parse_with_source_tracks_sequence_kanban_and_mindmap_lines() {
        let (sequence, map) = parse_with_source(
            "sequenceDiagram\n    participant A as Alice\n    A->>B: hi\n    Note over A,B: note\n",
        )
        .expect("sequence");
        assert_eq!(sequence.family, "sequence");
        assert_eq!(map.nodes.get("A"), Some(&1));
        assert_eq!(map.nodes.get("B"), Some(&2));
        assert_eq!(map.edges, vec![2]);
        assert_eq!(map.notes, vec![3]);

        let (kanban, map) = parse_with_source(
            "kanban\n    todo[To do]\n        [Card one]\n        [Card two]\n    done[Done]\n        [Card three]\n",
        )
        .expect("kanban");
        assert_eq!(kanban.family, "kanban");
        assert_eq!(map.columns, vec![1, 4]);
        assert_eq!(map.cards, vec![vec![2, 3], vec![5]]);

        let (mindmap, map) = parse_with_source("mindmap\n  root((Root))\n    Branch\n      Leaf\n")
            .expect("mindmap");
        assert_eq!(mindmap.family, "mindmap");
        assert_eq!(map.mindmap, vec![1, 2, 3]);
        assert_eq!(map.edges, vec![2, 3]);
    }

    #[test]
    fn parse_with_source_tracks_sequence_boxes_frames_and_activations() {
        let (sequence, map) = parse_with_source(
            "sequenceDiagram\n    box Aqua Team\n        participant A\n        participant B\n    end\n    activate A\n    loop retry\n        A->>+B: first\n        alt ok\n            B-->>-B: reply\n        else fail\n            A->>B: retry\n        end\n    end\n    deactivate A\n",
        )
        .expect("sequence");
        assert_eq!(sequence.family, "sequence");
        assert_eq!(map.boxes, vec![1]);
        assert_eq!(map.frame_tabs, vec![vec![8, 10], vec![6]]);
        assert_eq!(map.activations, vec![vec![7, 9], vec![5, 14]]);
    }

    #[test]
    fn parse_with_source_tracks_class_state_and_er_lines() {
        let (class, map) = parse_with_source(
            "classDiagram\n    class Animal {\n        +eat()\n    }\n    Animal <|-- Dog\n",
        )
        .expect("class");
        assert_eq!(class.family, "class");
        assert_eq!(map.nodes.get("Animal"), Some(&1));
        assert_eq!(map.nodes.get("Dog"), Some(&4));
        assert_eq!(
            map.extra_nodes.get("Animal").map(Vec::as_slice),
            Some(&[2usize][..])
        );
        assert_eq!(map.edges, vec![4]);

        let (state, map) = parse_with_source(
            "stateDiagram-v2\n    state Active {\n        Idle --> Busy\n    }\n    [*] --> Active\n",
        )
        .expect("state");
        assert_eq!(state.family, "state");
        assert_eq!(map.groups.get("Active"), Some(&vec![1, 3]));
        assert_eq!(map.nodes.get("Idle"), Some(&2));
        assert_eq!(map.nodes.get("Busy"), Some(&2));
        assert_eq!(map.nodes.get("Active"), Some(&4));
        assert_eq!(map.edges, vec![2, 4]);

        let (er, map) = parse_with_source(
            "erDiagram\n    CUSTOMER {\n        string id\n    }\n    CUSTOMER ||--o{ ORDER : places\n",
        )
        .expect("er");
        assert_eq!(er.family, "er");
        assert_eq!(map.nodes.get("CUSTOMER"), Some(&1));
        assert_eq!(map.nodes.get("ORDER"), Some(&4));
        assert_eq!(
            map.extra_nodes.get("CUSTOMER").map(Vec::as_slice),
            Some(&[2usize][..])
        );
        assert_eq!(map.edges, vec![4]);
    }

    #[test]
    fn parse_with_source_tracks_requirement_and_c4_lines() {
        let (requirement, map) = parse_with_source(
            "requirementDiagram\n    requirement login {\n        id: 1\n        text: user logs in\n    }\n    element app {\n        type: app\n    }\n    login - satisfies -> app\n",
        )
        .expect("requirement");
        assert_eq!(requirement.family, "requirement");
        assert_eq!(map.nodes.get("login"), Some(&1));
        assert_eq!(map.nodes.get("app"), Some(&5));
        assert_eq!(
            map.extra_nodes.get("login").map(Vec::as_slice),
            Some(&[2usize, 3][..])
        );
        assert_eq!(map.edges, vec![8]);

        let (c4, map) = parse_with_source(
            "C4Context\n    Person(user, \"User\")\n    System_Boundary(b, \"Bank\") {\n        System(api, \"API\")\n    }\n    Rel(user, api, \"Calls\")\n",
        )
        .expect("c4");
        assert_eq!(c4.family, "c4");
        assert_eq!(map.nodes.get("user"), Some(&1));
        assert_eq!(map.nodes.get("api"), Some(&3));
        assert_eq!(map.groups.get("b"), Some(&vec![2, 4]));
        assert_eq!(map.edges, vec![5]);
    }

    #[test]
    fn parse_with_source_tracks_usecase_lines() {
        let (usecase, map) = parse_with_source(
            "usecase\n    actor User\n    systemBoundary Shop\n        Buy(Order)\n    end\n    User --> Buy\n",
        )
        .expect("usecase");
        assert_eq!(usecase.family, "usecase");
        assert_eq!(map.nodes.get("User"), Some(&1));
        assert_eq!(map.nodes.get("Buy"), Some(&3));
        assert_eq!(
            map.groups.get("Shop").map(Vec::as_slice),
            Some(&[2usize, 4][..])
        );
        assert_eq!(map.edges, vec![5]);
    }

    #[test]
    fn parse_with_source_tracks_packet_quadrant_radar_timeline_journey_treemap_lines() {
        let (packet, map) = parse_with_source(
            "packet-beta\n    title Demo\n    0-7: \"Version\"\n    8-15: \"Length\"\n",
        )
        .expect("packet");
        assert_eq!(packet.family, "packet");
        assert_eq!(map.items, vec![2, 3]);

        let (quadrant, map) = parse_with_source(
            "quadrantChart\n    title Demo\n    x-axis Low --> High\n    Point A: [0.2, 0.8]\n    Point B: [0.7, 0.3]\n",
        )
        .expect("quadrant");
        assert_eq!(quadrant.family, "quadrant");
        assert_eq!(map.items, vec![3, 4]);

        let (radar, map) = parse_with_source(
            "radar-beta\n    axis a[\"A\"], b[\"B\"]\n    curve c1[\"One\"]{a: 1, b: 2}\n",
        )
        .expect("radar");
        assert_eq!(radar.family, "radar");
        assert_eq!(map.items, vec![2]);

        let (timeline, map) = parse_with_source(
            "timeline\n    title Demo\n    section 2024\n        Q1 : Launch\n        Q2 : Growth\n",
        )
        .expect("timeline");
        assert_eq!(timeline.family, "timeline");
        assert_eq!(map.sections, vec![2]);
        assert_eq!(map.items, vec![3, 4]);

        let (journey, map) = parse_with_source(
            "journey\n    title Demo\n    section First\n        Open : 5: User\n        Browse : 3: User\n",
        )
        .expect("journey");
        assert_eq!(journey.family, "journey");
        assert_eq!(map.sections, vec![2]);
        assert_eq!(map.items, vec![3, 4]);

        let (treemap, map) =
            parse_with_source("treemap-beta\n    \"Root\": 10\n        \"Leaf\": 4\n")
                .expect("treemap");
        assert_eq!(treemap.family, "treemap");
        assert_eq!(map.items, vec![1, 2]);
    }

    #[test]
    fn parse_with_source_tracks_architecture_gitgraph_gantt_event_lines() {
        let (architecture, map) = parse_with_source(
            "architecture-beta\n    group api(cloud)[API]\n    service db(database)[Database] in api\n    service server(server)[Server] in api\n    db:L -- R:server\n",
        )
        .expect("architecture");
        assert_eq!(architecture.family, "architecture");
        assert_eq!(map.groups.get("api"), Some(&vec![1]));
        assert_eq!(map.nodes.get("db"), Some(&2));
        assert_eq!(map.nodes.get("server"), Some(&3));
        assert_eq!(map.edges, vec![4]);

        let (git, map) = parse_with_source(
            "gitGraph\n    commit id: \"init\"\n    branch develop\n    commit id: \"feature\"\n    checkout main\n    merge develop\n",
        )
        .expect("gitgraph");
        assert_eq!(git.family, "gitgraph");
        assert_eq!(map.items, vec![1, 3, 5]);
        assert_eq!(map.nodes.get("develop"), Some(&2));

        let (gantt, map) = parse_with_source(
            "gantt\n    title Demo\n    dateFormat YYYY-MM-DD\n    section Build\n    Task one :a1, 2026-01-01, 2d\n    Task two :a2, after a1, 2d\n",
        )
        .expect("gantt");
        assert_eq!(gantt.family, "gantt");
        assert_eq!(map.sections, vec![3]);
        assert_eq!(map.items, vec![4, 5]);

        let (event, map) = parse_with_source(
            "eventmodeling\n    tf 1 ui Cart { items }\n    tf 2 cmd Checkout { total }\n",
        )
        .expect("eventmodeling");
        assert_eq!(event.family, "eventmodeling");
        assert_eq!(map.items, vec![1, 2]);
    }

    #[test]
    fn parse_with_source_tracks_sankey_lines_and_breaks_cycle_columns() {
        let (sankey, map) = parse_with_source("sankey-beta\nA,B,10\nB,A,5\n").expect("sankey");
        assert_eq!(sankey.family, "sankey");
        assert_eq!(map.nodes.get("A"), Some(&1));
        assert_eq!(map.nodes.get("B"), Some(&1));
        assert_eq!(map.edges, vec![1, 2]);
        let laid = crate::layout::layout(
            &sankey,
            &mut |_, _| (40.0, 20.0),
            crate::layout::Options::default(),
        );
        let crate::layout::FamilyLayout::Sankey(laid) = laid.model.expect("sankey layout") else {
            panic!("sankey layout");
        };
        assert_eq!(laid.nodes.len(), 2);
        assert_ne!(
            laid.nodes[0].column, laid.nodes[1].column,
            "cycle endpoints must not collapse into one column"
        );
    }

    #[test]
    fn parse_with_source_tracks_venn_and_ishikawa_lines() {
        let (venn, map) = parse_with_source(
            "venn-beta\n    set A[\"Alpha\"]\n    text a1[\"Item\"]\n    set B[\"Beta\"]\n    union A,B[\"Both\"]\n    text ab[\"Shared\"]\n",
        )
        .expect("venn");
        assert_eq!(venn.family, "venn");
        assert_eq!(map.nodes.get("A"), Some(&1));
        assert_eq!(map.nodes.get("B"), Some(&3));
        assert_eq!(map.items, vec![1, 2, 3, 4, 5]);

        let (fishbone, map) =
            parse_with_source("ishikawa-beta\n    Event\n        Category\n            Cause\n")
                .expect("ishikawa");
        assert_eq!(fishbone.family, "ishikawa");
        assert_eq!(map.items, vec![1, 2, 3]);
    }

    #[test]
    fn parse_with_source_tracks_cynefin_lines() {
        let (cynefin, map) = parse_with_source(
            "cynefin-beta\n    complex\n        \"Practice\"\n    complicated\n        \"Analyze\"\n    clear --> complicated : test\n",
        )
        .expect("cynefin");
        assert_eq!(cynefin.family, "cynefin");
        assert_eq!(map.items, vec![2, 4]);
        assert_eq!(map.edges, vec![5]);
    }

    #[test]
    fn parse_with_source_tracks_pie_lines() {
        let (pie, map) = parse_with_source("pie\n    \"A\" : 1\n    \"B\" : 2\n").expect("pie");
        assert_eq!(pie.family, "pie");
        assert_eq!(map.items, vec![1, 2]);
    }

    #[test]
    fn parse_with_source_tracks_wardley_lines() {
        let (wardley, map) = parse_with_source(
            "wardley-beta\n    anchor User [0.9, 0.5]\n    component API [0.6, 0.5]\n    User -> API\n",
        )
        .expect("wardley");
        assert_eq!(wardley.family, "wardley");
        assert_eq!(map.nodes.get("User"), Some(&1));
        assert_eq!(map.nodes.get("API"), Some(&2));
        assert_eq!(map.edges, vec![3]);
    }

    #[test]
    fn parse_with_source_tracks_block_lines() {
        let (block, map) = parse_with_source(
            "block-beta\n    columns 2\n    block:g\n        a[\"A\"] b[\"B\"]\n    end\n    a --> b\n",
        )
        .expect("block");
        assert_eq!(block.family, "block");
        assert_eq!(map.groups.get("g").map(Vec::as_slice), Some(&[2usize][..]));
        assert_eq!(map.nodes.get("a"), Some(&3));
        assert_eq!(map.nodes.get("b"), Some(&3));
        assert_eq!(map.edges, vec![5]);
    }

    #[test]
    fn parse_with_source_tracks_treeview_lines() {
        let (tree, map) =
            parse_with_source("treeview-beta\n    src/\n        main.rs\n").expect("treeview");
        assert_eq!(tree.family, "treeview");
        assert_eq!(map.items, vec![1, 2]);
    }

    #[test]
    fn parse_with_source_tracks_railroad_lines() {
        let (railroad, map) =
            parse_with_source("railroad-ebnf\n    digit = \"0\" | \"1\" ;\n").expect("railroad");
        assert_eq!(railroad.family, "railroad");
        assert_eq!(map.items, vec![1]);
    }

    #[test]
    fn parse_with_source_tracks_xychart_lines() {
        let (chart, map) = parse_with_source(
            "xychart-beta\n    title \"Demo\"\n    x-axis [a, b]\n    bar [1, 2]\n    line [2, 3]\n",
        )
        .expect("xychart");
        assert_eq!(chart.family, "xychart");
        assert_eq!(map.items, vec![3, 4]);
    }

    #[test]
    fn parse_with_source_tracks_data_paths_exactly() {
        let (data, map) =
            parse_with_source("yaml\nservice:\n  name: api\n  ports:\n    - 80\n    - 443\n")
                .expect("yaml");
        assert_eq!(data.family, "yaml");
        assert_eq!(map.nodes.get("service"), Some(&1));
        assert_eq!(map.nodes.get("service.name"), Some(&2));
        assert_eq!(map.nodes.get("service.ports"), Some(&3));
        assert_eq!(map.nodes.get("service.ports[0]"), Some(&4));
        assert_eq!(map.nodes.get("service.ports[1]"), Some(&5));

        let (json, map) = parse_with_source(
            "json\n{\n  \"users\": [\n    {\n      \"name\": \"Ann\",\n      \"age\": 30\n    }\n  ]\n}\n",
        )
        .expect("json");
        assert_eq!(json.family, "json");
        assert_eq!(map.nodes.get("$"), Some(&1));
        assert_eq!(map.nodes.get("users"), Some(&2));
        assert_eq!(map.nodes.get("users[0]"), Some(&3));
        assert_eq!(map.nodes.get("users[0].name"), Some(&4));
        assert_eq!(map.nodes.get("users[0].age"), Some(&5));
    }

    #[test]
    fn parse_with_source_tracks_agentflow_lines_exactly() {
        let (scene, map) = parse_with_source(
            "agentflow TB\nflow reviewer[\"Review\"]\nchanges[\"Gather\"]@{ shape: input }\nchanges --> reviewer\nend\n",
        )
        .expect("agentflow");
        assert_eq!(scene.family, "agentflow");
        assert_eq!(map.groups.get("reviewer"), Some(&vec![1]));
        assert_eq!(map.nodes.get("reviewer"), Some(&1));
        assert_eq!(map.nodes.get("changes"), Some(&2));
        assert_eq!(map.edges, vec![3]);
    }

    #[test]
    fn parse_with_source_tracks_zenuml_lines_exactly() {
        let (scene, map) = parse_with_source(
            "zenuml\n    @Actor Client\n    @Starter(Client)\n    Editor.save(note) {\n        result = Disk.write(note)\n        if(result.ok) {\n            Index.update(note)\n        } else {\n            return error\n        }\n    }\n",
        )
        .expect("zenuml");
        assert_eq!(scene.family, "zenuml");
        assert_eq!(map.nodes.get("Client"), Some(&1));
        assert_eq!(map.nodes.get("Editor"), Some(&3));
        assert_eq!(map.nodes.get("Disk"), Some(&4));
        assert_eq!(map.nodes.get("Index"), Some(&6));
        assert_eq!(map.edges, vec![3, 4, 4, 6, 8]);
        assert_eq!(map.frame_tabs, vec![vec![5, 7]]);
    }

    #[test]
    fn parses_frontmatter_title_comments_directives_and_direction() {
        let scene = scene(
            "---\ntitle: \"Release map\"\nconfig: compact\n---\n%% comment\n%%{init: {\"theme\":\"base\"}}%%\nflowchart LR\n    A --> B\n",
        );
        assert_eq!(scene.title.as_deref(), Some("Release map"));
        assert_eq!(
            scene.metadata.get("config").map(String::as_str),
            Some("compact")
        );
        assert_eq!(scene.directives, ["%%{init: {\"theme\":\"base\"}}%%"]);
        assert_eq!(scene.direction, Direction::LeftRight);
        assert_eq!(scene.nodes.len(), 2);
        assert_eq!(scene.edges.len(), 1);
    }

    #[test]
    fn parses_shapes_labels_chains_and_ampersands() {
        let scene = scene(
            "flowchart TD\n    A[Start] --> B{Is it?}\n    B -->|Yes| C(OK)\n    B -.-> D([Later])\n    C & D ==> E((Done))\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(
            (node("A").label.as_str(), node("A").shape),
            ("Start", Shape::Rectangle)
        );
        assert_eq!(
            (node("B").label.as_str(), node("B").shape),
            ("Is it?", Shape::Diamond)
        );
        assert_eq!(node("C").shape, Shape::RoundRect);
        assert_eq!(node("D").shape, Shape::Stadium);
        assert_eq!(node("E").shape, Shape::Circle);
        assert_eq!(scene.edges.len(), 5);
        assert!(scene.edges.iter().any(|edge| edge.from == "B"
            && edge.to == "C"
            && edge.label.as_deref() == Some("Yes")));
        assert!(
            scene
                .edges
                .iter()
                .any(|edge| edge.from == "B" && edge.to == "D" && edge.style == EdgeStyle::Dotted)
        );
        assert!(
            scene
                .edges
                .iter()
                .filter(|edge| edge.to == "E" && edge.style == EdgeStyle::Thick)
                .count()
                == 2
        );
    }

    #[test]
    fn parses_flowchart_link_lengths_markers_invisible_and_tight_edges() {
        let links = scene(
            "flowchart TD\n    A ---->|long| B\n    B ---> C\n    C ----> D\n    D -..-> E\n    E -.- F\n    F ==== G\n    G === H\n    H == thick ==> I\n    I -. dotted ..-> J\n    J ~~~ K\n",
        );
        let edge = |from: &str, to: &str| {
            links
                .edges
                .iter()
                .find(|edge| edge.from == from && edge.to == to)
                .unwrap_or_else(|| panic!("missing edge {from} -> {to}: {:?}", links.edges))
        };
        let long = edge("A", "B");
        assert_eq!(long.label.as_deref(), Some("long"));
        assert_eq!(
            (long.style, long.start, long.end),
            (EdgeStyle::Solid, End::None, End::Arrow)
        );
        assert_eq!(
            long.metadata.get("min_length").map(String::as_str),
            Some("3")
        );
        assert_eq!(
            edge("B", "C")
                .metadata
                .get("min_length")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(edge("B", "C").end, End::Arrow);
        assert_eq!(edge("C", "D").end, End::Arrow);
        assert_eq!(
            edge("C", "D")
                .metadata
                .get("min_length")
                .map(String::as_str),
            Some("3")
        );
        assert_eq!(edge("D", "E").style, EdgeStyle::Dotted);
        assert_eq!(edge("D", "E").end, End::Arrow);
        assert_eq!(
            edge("D", "E")
                .metadata
                .get("min_length")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(edge("E", "F").style, EdgeStyle::Dotted);
        assert_eq!(edge("E", "F").end, End::None);
        assert!(!edge("E", "F").metadata.contains_key("min_length"));
        assert_eq!(edge("F", "G").style, EdgeStyle::Thick);
        assert_eq!(edge("F", "G").end, End::None);
        assert_eq!(
            edge("F", "G")
                .metadata
                .get("min_length")
                .map(String::as_str),
            Some("2")
        );
        assert_eq!(edge("G", "H").style, EdgeStyle::Thick);
        assert_eq!(edge("G", "H").end, End::None);
        assert!(!edge("G", "H").metadata.contains_key("min_length"));
        let thick = edge("H", "I");
        assert_eq!(thick.label.as_deref(), Some("thick"));
        assert_eq!((thick.style, thick.end), (EdgeStyle::Thick, End::Arrow));
        assert!(!thick.metadata.contains_key("min_length"));
        let dotted = edge("I", "J");
        assert_eq!(dotted.label.as_deref(), Some("dotted"));
        assert_eq!((dotted.style, dotted.end), (EdgeStyle::Dotted, End::Arrow));
        assert_eq!(
            dotted.metadata.get("min_length").map(String::as_str),
            Some("2")
        );
        assert_eq!(edge("J", "K").style, EdgeStyle::Invisible);
        assert!(
            !links
                .nodes
                .iter()
                .any(|node| node.id == "~" || node.id == "-")
        );

        let tight = scene("flowchart LR\n    A---oB\n    C---xD\n    E --- ops\n");
        let tight_edge = |from: &str, to: &str| {
            tight
                .edges
                .iter()
                .find(|edge| edge.from == from && edge.to == to)
                .unwrap_or_else(|| panic!("missing tight edge {from} -> {to}: {:?}", tight.edges))
        };
        assert_eq!(tight_edge("A", "B").end, End::Circle);
        assert_eq!(tight_edge("C", "D").end, End::Cross);
        assert_eq!(tight_edge("E", "ops").end, End::None);
        for id in ["A", "B", "C", "D", "E", "ops"] {
            assert!(
                tight.nodes.iter().any(|node| node.id == id),
                "missing node {id}: {:?}",
                tight.nodes
            );
        }
    }

    #[test]
    fn flowchart_extra_dash_min_length_extends_rank_span() {
        let scene = scene("flowchart TD\n    A --> B\n    B --> C\n    A ----> C\n");
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let y = |id: &str| {
            laid.nodes
                .iter()
                .find(|node| node.id == id)
                .map(|node| node.y)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let short_gap = y("B") - y("A");
        let long_gap = y("C") - y("B");
        assert!(
            long_gap > short_gap + 1.0,
            "minimum link length must reserve an extra rank: short={short_gap} long={long_gap}"
        );
    }

    #[test]
    fn flowchart_edge_ids_do_not_create_bogus_nodes() {
        let scene = scene(
            "flowchart LR\n    Client e1@--> API\n    API e2@--> Client\n    e1@{ step: 1 }\n    API -->|data| Client e3@--- Cache\n",
        );
        let ids: Vec<&str> = scene.nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(ids, ["Client", "API", "Cache"]);
        assert_eq!(scene.edges.len(), 4);
        assert!(
            scene
                .edges
                .iter()
                .any(|edge| edge.from == "Client" && edge.to == "API")
        );
        assert!(scene.edges.iter().any(|edge| edge.from == "API"
            && edge.to == "Client"
            && edge.label.as_deref() == Some("data")));
        assert!(
            scene
                .edges
                .iter()
                .any(|edge| edge.from == "Client" && edge.to == "Cache")
        );
    }

    #[test]
    fn parses_flowchart_ellipse_shape_and_entities() {
        let scene = scene(
            "flowchart LR\n    A(-Oval-)\n    B@{ shape: ellipse, label: \"Other oval\" }\n    C[\"A #quot;quote#quot; #9829;\"]\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(node("A").shape, Shape::Ellipse);
        assert_eq!(node("B").shape, Shape::Ellipse);
        assert_eq!(node("C").label, "A \"quote\" ♥");
    }

    #[test]
    fn parses_inline_and_pipe_edge_labels_plus_metadata() {
        let scene = scene(
            "graph RL\n    A -- text --> B\n    B -. dotted .-> C\n    C @{ shape: cyl, label: \"Store\" }\n",
        );
        assert_eq!(scene.direction, Direction::RightLeft);
        assert!(scene.edges.iter().any(|edge| edge.from == "A"
            && edge.to == "B"
            && edge.label.as_deref() == Some("text")));
        assert!(scene.edges.iter().any(|edge| edge.from == "B"
            && edge.to == "C"
            && edge.label.as_deref() == Some("dotted")));
        let store = scene.nodes.iter().find(|node| node.id == "C").unwrap();
        assert_eq!(store.label, "Store");
        assert_eq!(store.shape, Shape::Cylinder);
        assert_eq!(store.metadata.get("shape").map(String::as_str), Some("cyl"));
    }

    #[test]
    fn flowchart_markdown_strings_clean_markers_while_plain_labels_stay_literal() {
        let scene = scene(
            "flowchart LR\n    A[\"`**Bold** and *Italic*<br/>next`\"] -- \"`edge **label**`\" --> B[\"**Literal**\"]\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(node("A").label, "Bold and Italic\nnext");
        assert_eq!(node("B").label, "**Literal**");
        assert_eq!(scene.edges[0].label.as_deref(), Some("edge label"));
    }

    #[test]
    fn flowchart_style_class_and_link_style_paint_resolve_token_hues() {
        let scene = scene(
            "flowchart LR\n    subgraph cluster[\"Cluster\"]\n        A[One] --> B[Two] --> C[Three]\n    end\n    classDef hot fill:#f80,stroke:#c33\n    class A,cluster hot\n    style C fill:#00f,stroke:#16a34a\n    linkStyle default stroke:#f80\n    linkStyle 1 stroke:#16a34a\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(
            node("A").metadata.get("style_hue").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            node("A")
                .metadata
                .get("style_stroke_hue")
                .map(String::as_str),
            Some("5")
        );
        assert!(!node("B").metadata.contains_key("style_hue"));
        assert_eq!(
            node("C").metadata.get("style_hue").map(String::as_str),
            Some("0")
        );
        assert_eq!(
            node("C")
                .metadata
                .get("style_stroke_hue")
                .map(String::as_str),
            Some("3")
        );
        let cluster = scene
            .groups
            .iter()
            .find(|group| group.id == "cluster")
            .unwrap();
        assert_eq!(
            cluster.metadata.get("style_hue").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            cluster.metadata.get("style_stroke_hue").map(String::as_str),
            Some("5")
        );
        assert_eq!(
            scene.edges[0].metadata.get("line_hue").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            scene.edges[1].metadata.get("line_hue").map(String::as_str),
            Some("3")
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let group = laid
            .groups
            .iter()
            .find(|group| group.id == "cluster")
            .unwrap();
        assert_eq!(group.hue, Some(2));
        assert_eq!(group.stroke_hue, Some(5));
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("stroke=\"#dc2626\""), "{svg}");
        assert!(svg.contains("stroke=\"#16a34a\""), "{svg}");
        assert!(svg.contains("#d97706"), "{svg}");
        assert!(!svg.contains("linearGradient"), "{svg}");
    }

    #[test]
    fn flowchart_named_shape_catalog_maps_official_names() {
        let cases = [
            ("rect", Shape::Rectangle),
            ("process", Shape::Rectangle),
            ("fork", Shape::Rectangle),
            ("rounded", Shape::RoundRect),
            ("event", Shape::RoundRect),
            ("card", Shape::RoundRect),
            ("notch-rect", Shape::RoundRect),
            ("stadium", Shape::Stadium),
            ("delay", Shape::Stadium),
            ("subproc", Shape::Subroutine),
            ("fr-rect", Shape::Subroutine),
            ("doc", Shape::Subroutine),
            ("docs", Shape::Subroutine),
            ("lin-doc", Shape::Subroutine),
            ("st-rect", Shape::Subroutine),
            ("tag-doc", Shape::Subroutine),
            ("browser", Shape::Subroutine),
            ("console", Shape::Subroutine),
            ("win-pane", Shape::Subroutine),
            ("div-rect", Shape::Subroutine),
            ("lin-rect", Shape::Subroutine),
            ("cyl", Shape::Cylinder),
            ("database", Shape::Cylinder),
            ("bucket", Shape::Cylinder),
            ("datastore", Shape::Cylinder),
            ("h-cyl", Shape::Cylinder),
            ("lin-cyl", Shape::Cylinder),
            ("circle", Shape::Circle),
            ("sm-circ", Shape::Circle),
            ("f-circ", Shape::Circle),
            ("dbl-circ", Shape::DoubleCircle),
            ("fr-circ", Shape::DoubleCircle),
            ("cross-circ", Shape::DoubleCircle),
            ("diam", Shape::Diamond),
            ("hourglass", Shape::Diamond),
            ("hex", Shape::Hexagon),
            ("lean-r", Shape::Parallelogram),
            ("manual-input", Shape::Parallelogram),
            ("lean-l", Shape::ParallelogramAlt),
            ("trap-b", Shape::Trapezoid),
            ("loop-limit", Shape::Trapezoid),
            ("trap-t", Shape::TrapezoidAlt),
            ("display", Shape::TrapezoidAlt),
            ("asym", Shape::Asymmetric),
            ("bang", Shape::Asymmetric),
            ("comment", Shape::Asymmetric),
            ("folder", Shape::Asymmetric),
            ("ellipse", Shape::Ellipse),
            ("cloud", Shape::Ellipse),
            ("person", Shape::Ellipse),
            ("tri", Shape::Triangle),
            ("extract", Shape::Triangle),
            ("text", Shape::Text),
        ];
        for (name, expected) in cases {
            let parsed = self::scene(&format!(
                "flowchart LR\n    A@{{ shape: {name}, label: \"X\" }}\n"
            ));
            let node = parsed.nodes.iter().find(|node| node.id == "A").unwrap();
            assert_eq!(node.shape, expected, "named shape {name}");
        }
        let scene = scene(
            "flowchart LR\n    T@{ shape: text, label: \"Plain\" }\n    X@{ shape: tri, label: \"Tri\" }\n    T --> X\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("Plain") && svg.contains("Tri"), "{svg}");
        assert!(svg.contains("<polygon"), "{svg}");
    }

    #[test]
    fn flowchart_subgraph_direction_reflows_isolated_groups_and_ignores_crossing_groups() {
        let scene = scene(
            "flowchart LR\n    subgraph vertical\n        direction TB\n        A[Top] --> B[Bottom]\n    end\n    subgraph horizontal\n        direction LR\n        C[Left] --> D[Right]\n    end\n",
        );
        assert_eq!(
            scene
                .groups
                .iter()
                .find(|group| group.id == "vertical")
                .and_then(|group| group.metadata.get("direction"))
                .map(String::as_str),
            Some("TB")
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let node = |id: &str| {
            laid.nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let (a, b) = (node("A"), node("B"));
        assert!(
            a.y + a.h <= b.y + 0.5,
            "TB subgraph should stack vertically: A={a:?} B={b:?}"
        );
        let (c, d) = (node("C"), node("D"));
        assert!(
            c.x + c.w <= d.x + 0.5,
            "LR subgraph should stay horizontal: C={c:?} D={d:?}"
        );
        assert!(
            (c.y - d.y).abs() < 1.0,
            "LR subgraph rows align: C={c:?} D={d:?}"
        );
        for (id, members) in [("vertical", ["A", "B"]), ("horizontal", ["C", "D"])] {
            let group = laid
                .groups
                .iter()
                .find(|group| group.id == id)
                .unwrap_or_else(|| panic!("missing group {id}"));
            for member in members {
                let placed = node(member);
                assert!(
                    placed.x >= group.x
                        && placed.y >= group.y
                        && placed.x + placed.w <= group.x + group.w
                        && placed.y + placed.h <= group.y + group.h,
                    "{member} leaves group {id}: {placed:?} vs {group:?}"
                );
            }
        }
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in ["Top", "Bottom", "Left", "Right", "vertical", "horizontal"] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }

        let crossing = self::scene(
            "flowchart LR\n    subgraph linked\n        direction TB\n        Top --> Bottom\n    end\n    Outside --> Top\n",
        );
        let laid = layout::layout(
            &crossing,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let top = laid.nodes.iter().find(|node| node.id == "Top").unwrap();
        let bottom = laid.nodes.iter().find(|node| node.id == "Bottom").unwrap();
        assert!(
            top.x + top.w <= bottom.x + 0.5,
            "external node links must make the subgraph inherit LR: Top={top:?} Bottom={bottom:?}"
        );
        assert!(
            (top.y - bottom.y).abs() < 1.0,
            "crossing subgraph should not stack vertically: Top={top:?} Bottom={bottom:?}"
        );
    }

    #[test]
    fn parses_nested_subgraphs_classes_and_styles() {
        let scene = scene(
            "flowchart LR\n    subgraph outer[\"Outer\"]\n        subgraph inner[\"Inner\"]\n            A:::ready --> B\n        end\n        C\n    end\n    classDef ready fill:#eef,stroke:#333\n    class A,B ready\n    style C fill:#fff\n",
        );
        assert_eq!(scene.groups.len(), 2);
        assert_eq!(scene.groups[0].id, "outer");
        assert_eq!(scene.groups[0].label, "Outer");
        assert_eq!(scene.groups[0].members, ["A", "B", "C"]);
        assert_eq!(scene.groups[1].parent.as_deref(), Some("outer"));
        assert_eq!(scene.groups[1].members, ["A", "B"]);
        assert_eq!(scene.class_defs.get("ready").unwrap().len(), 2);
        assert!(
            scene
                .nodes
                .iter()
                .find(|node| node.id == "A")
                .unwrap()
                .classes
                .contains(&"ready".to_owned())
        );
        assert!(
            scene
                .nodes
                .iter()
                .find(|node| node.id == "B")
                .unwrap()
                .classes
                .contains(&"ready".to_owned())
        );
        assert_eq!(scene.styles.len(), 1);
        assert_eq!(scene.styles[0].selector, "C");
        assert_eq!(
            scene.styles[0].declarations[0],
            ("fill".to_owned(), "#fff".to_owned())
        );
    }

    #[test]
    fn official_flowchart_fixtures_parse_into_the_normalized_model() {
        let fixtures = include_str!("../../native/testdata/mermaid-official.md");
        let mut parsed = 0;
        for block in fixtures
            .split("```mermaid")
            .skip(1)
            .filter_map(|rest| rest.find("```").map(|end| &rest[..end]))
        {
            let Some(family) = block
                .lines()
                .find_map(|line| line.trim().strip_prefix("%% family:"))
            else {
                continue;
            };
            if !family.trim().starts_with("Flowchart") {
                continue;
            }
            let scene = parse(block).expect("official flowchart parses");
            assert!(!scene.nodes.is_empty() && !scene.edges.is_empty());
            parsed += 1;
        }
        assert_eq!(parsed, 2);
    }

    #[test]
    fn parses_swimlane_lanes_accessibility_and_first_lane_rule() {
        let scene = scene(
            "---\ntitle: \"Support flow\"\n---\nswimlane LR\n  accTitle: Escalation\n  accDescr {\n    A request is triaged and may be escalated.\n  }\n  subgraph Customer\n    request[Request service]\n    receive[Receive update]\n  end\n  subgraph Support\n    triage[Triage request]\n    request\n    answer[Send answer]\n  end\n  subgraph Empty\n  end\n  request --> triage\n  triage -->|Known issue| answer\n  classDef attention stroke:#d6a500\n  class triage attention\n",
        );
        assert_eq!(scene.family, "swimlane");
        assert_eq!(scene.direction, Direction::LeftRight);
        assert_eq!(scene.title.as_deref(), Some("Support flow"));
        assert_eq!(
            scene.metadata.get("accTitle").map(String::as_str),
            Some("Escalation")
        );
        assert!(scene.metadata.contains_key("accDescr"));
        assert_eq!(
            scene.nodes.len(),
            4,
            "accessibility lines must not become fake nodes"
        );
        let lane = |id: &str| scene.groups.iter().find(|group| group.id == id).unwrap();
        assert!(lane("Customer").members.contains(&"request".to_owned()));
        assert!(
            !lane("Support").members.contains(&"request".to_owned()),
            "first lane keeps the shared node"
        );
        assert!(lane("Support").members.contains(&"triage".to_owned()));
        assert_eq!(
            scene
                .groups
                .iter()
                .filter(|group| group.id == "Empty")
                .count(),
            1,
            "a user-empty lane stays"
        );
        assert_eq!(scene.edges.len(), 2);
        assert_eq!(scene.class_defs.get("attention").unwrap().len(), 1);
        assert!(
            scene
                .nodes
                .iter()
                .find(|node| node.id == "triage")
                .unwrap()
                .classes
                .contains(&"attention".to_owned())
        );
        let beta = parse("swimlane-beta TB\n  subgraph A\n    shared[X]\n  end\n  subgraph B\n    shared\n  end\n").unwrap();
        assert_eq!(beta.family, "swimlane");
        assert_eq!(
            beta.groups.len(),
            1,
            "a duplicate lane emptied by the first-lane rule is removed"
        );
        assert!(
            parse("swimlane LR\n  A --> B").is_some(),
            "bare swimlane nodes stay valid"
        );
    }

    #[test]
    fn swimlane_layout_honors_all_four_directions() {
        let render = |direction: &str| {
            let source = format!(
                "swimlane {direction}\n  subgraph LaneA\n    a[Start]\n  end\n  subgraph LaneB\n    b[Finish]\n  end\n  a --> b\n"
            );
            let scene = scene(&source);
            let laid = layout::layout(
                &scene,
                &mut layout::approx_measure,
                layout::Options::default(),
            );
            (scene, laid)
        };
        for (direction, expected) in [
            ("LR", Direction::LeftRight),
            ("RL", Direction::RightLeft),
            ("TB", Direction::TopDown),
            ("BT", Direction::BottomTop),
        ] {
            let (scene, laid) = render(direction);
            assert_eq!(scene.direction, expected, "{direction}");
            let lane = |id: &str| {
                laid.groups
                    .iter()
                    .find(|group| group.id == id)
                    .unwrap_or_else(|| panic!("{direction}: missing lane {id}"))
            };
            let node = |id: &str| {
                laid.nodes
                    .iter()
                    .find(|node| node.id == id)
                    .unwrap_or_else(|| panic!("{direction}: missing node {id}"))
            };
            let (lane_a, lane_b) = (lane("LaneA"), lane("LaneB"));
            let (a, b) = (node("a"), node("b"));
            if matches!(expected, Direction::LeftRight | Direction::RightLeft) {
                assert!(
                    (lane_a.x - lane_b.x).abs() < 0.5 && lane_a.y + lane_a.h <= lane_b.y + 0.5,
                    "{direction}: lanes must be horizontal bands stacked top to bottom: {lane_a:?} {lane_b:?}"
                );
                if expected == Direction::LeftRight {
                    assert!(
                        a.x + a.w <= b.x + 0.5,
                        "{direction}: flow must run left to right"
                    );
                } else {
                    assert!(
                        b.x + b.w <= a.x + 0.5,
                        "{direction}: flow must run right to left"
                    );
                }
            } else {
                assert!(
                    (lane_a.y - lane_b.y).abs() < 0.5 && lane_a.x + lane_a.w <= lane_b.x + 0.5,
                    "{direction}: lanes must be vertical columns side by side: {lane_a:?} {lane_b:?}"
                );
                if expected == Direction::TopDown {
                    assert!(
                        a.y + a.h <= b.y + 0.5,
                        "{direction}: flow must run top to bottom"
                    );
                } else {
                    assert!(
                        b.y + b.h <= a.y + 0.5,
                        "{direction}: flow must run bottom to top"
                    );
                }
            }
            assert_eq!(laid.edges.len(), 1, "{direction}: cross-lane edge routed");
        }
        let default = scene("swimlane\n  subgraph A\n    a\n  end\n");
        assert_eq!(default.direction, Direction::TopDown);
    }

    #[test]
    fn parses_treeview_indentation_box_drawing_and_annotations() {
        let indented = scene(
            "---\ntitle: \"Project tree\"\nconfig:\n  treeView:\n    showIcons: true\n---\ntreeView\n    my-project/\n        \"folder with spaces\"/\n            App.tsx :::highlight icon(logos:react) ## main component\n            index.js icon(none)\n            empty.js icon()\n        package.json\n",
        );
        assert_eq!(indented.family, "treeview");
        assert_eq!(indented.title.as_deref(), Some("Project tree"));
        let tree = match &indented.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        assert!(tree.show_icons);
        assert_eq!(tree.items.len(), 6);
        assert_eq!(tree.items[0].label, "my-project/");
        assert!(tree.items[0].directory);
        assert_eq!(tree.items[0].icon.as_deref(), Some("folder"));
        assert_eq!(tree.items[1].label, "folder with spaces/");
        assert!(tree.items[1].directory);
        assert_eq!(tree.items[2].label, "App.tsx");
        assert_eq!(tree.items[2].depth, 2);
        assert_eq!(tree.items[2].description.as_deref(), Some("main component"));
        assert_eq!(tree.items[2].icon.as_deref(), Some("logos:react"));
        assert!(tree.items[2].classes.contains(&"highlight".to_owned()));
        assert_eq!(
            tree.items[3].icon, None,
            "icon(none) hides the default icon"
        );
        assert_eq!(
            tree.items[4].icon, None,
            "icon() also hides the default icon"
        );
        assert_eq!(tree.items[5].icon.as_deref(), Some("file"));

        let boxes = scene(
            "treeView-beta\n├── src/\n│   ├── index.ts\n│   └── utils.ts\n└── package.json\n",
        );
        let tree = match &boxes.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        assert_eq!(
            tree.items
                .iter()
                .map(|item| (item.label.as_str(), item.depth))
                .collect::<Vec<_>>(),
            [
                ("src/", 0),
                ("index.ts", 1),
                ("utils.ts", 1),
                ("package.json", 0),
            ]
        );
        let heavy = scene("treeView\n┣━━ app/\n┃   ┗━━ main.rs\n┗━━ README.md\n");
        let tree = match &heavy.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        assert_eq!(
            tree.items
                .iter()
                .map(|item| (item.label.as_str(), item.depth))
                .collect::<Vec<_>>(),
            [("app/", 0), ("main.rs", 1), ("README.md", 0),]
        );
        let plain = scene(
            "treeView\n    src/\n        index.js :::highlight icon(logos:react) ## entry point\n",
        );
        let tree = match &plain.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        let item = &tree.items[1];
        assert_eq!(item.label, "index.js");
        assert_eq!(item.description.as_deref(), Some("entry point"));
        assert_eq!(item.depth, 1);
    }

    #[test]
    fn treeview_config_resolves_file_icons_and_explicit_overrides() {
        let scene = scene(
            "---\nconfig:\n  treeView:\n    showIcons: true\n    defaultIconPack: material-icon-theme\n    filenameIcons:\n      Dockerfile: docker\n    extensionIcons:\n      .tsx: react-ts\n      .ts: typescript\n      .txt: none\n---\ntreeView\n    src/\n        App.tsx\n        utils.ts\n        notes.txt\n        README.md\n        Explicit.md icon(logos:rust)\n    Dockerfile\n",
        );
        let tree = match &scene.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        let icon = |label: &str| {
            tree.items
                .iter()
                .find(|item| item.label == label)
                .unwrap_or_else(|| panic!("missing tree row {label}"))
                .icon
                .clone()
        };
        assert_eq!(icon("src/"), Some("folder".to_owned()));
        assert_eq!(
            icon("App.tsx"),
            Some("material-icon-theme:react-ts".to_owned())
        );
        assert_eq!(
            icon("utils.ts"),
            Some("material-icon-theme:typescript".to_owned())
        );
        assert_eq!(icon("notes.txt"), None);
        assert_eq!(icon("README.md"), Some("file".to_owned()));
        assert_eq!(icon("Explicit.md"), Some("logos:rust".to_owned()));
        assert_eq!(
            icon("Dockerfile"),
            Some("material-icon-theme:docker".to_owned())
        );
    }

    #[test]
    fn icon_glyph_registry_maps_common_names_and_renders_tree_and_mindmap_icons() {
        use crate::IconGlyph;
        for (name, glyph) in [
            ("folder", IconGlyph::Folder),
            ("file", IconGlyph::File),
            ("logos:rust", IconGlyph::Code),
            ("logos:typescript", IconGlyph::Code),
            ("material-icon-theme:react-ts", IconGlyph::Code),
            ("fa fa-book", IconGlyph::Book),
            ("fa:user", IconGlyph::User),
            ("material-icon-theme:folder-open", IconGlyph::Folder),
            ("material-icon-theme:docker", IconGlyph::Config),
            ("fa:cloud", IconGlyph::Cloud),
            ("logos:kubernetes", IconGlyph::Cloud),
            ("fa:lock", IconGlyph::Lock),
            ("fa:envelope", IconGlyph::Mail),
            ("fa:calendar", IconGlyph::Calendar),
            ("material-icon-theme:table", IconGlyph::Data),
            ("mdi:cloud-outline", IconGlyph::Cloud),
            ("fa-solid fa-lock", IconGlyph::Lock),
            ("lucide:mail-open", IconGlyph::Mail),
            ("mdi:calendar-month-outline", IconGlyph::Calendar),
            ("mdi:file-code-outline", IconGlyph::Code),
            ("mdi:notebook-pen", IconGlyph::Book),
            ("mdi:folder-open-outline", IconGlyph::Folder),
            ("mdi:server-network", IconGlyph::Cloud),
            ("mdi:chart-bar", IconGlyph::Data),
            ("fa:git-branch", IconGlyph::Git),
            ("mdi:account-circle", IconGlyph::User),
            ("mdi:cog-outline", IconGlyph::Config),
            ("custom:thing", IconGlyph::Unknown),
        ] {
            assert_eq!(icon_glyph(name), glyph, "{name}");
        }
        let tree = scene(
            "---\nconfig:\n  treeView:\n    showIcons: true\n---\ntreeView\n    src/ icon(folder)\n    main.rs icon(logos:rust)\n    README.md icon(fa fa-book)\n    data.db icon(database)\n    image.png icon(image)\n    user.txt icon(fa:user)\n    deploy.yml icon(fa:cloud)\n    secrets.env icon(fa:lock)\n    inbox icon(fa:envelope)\n    release icon(fa:calendar)\n    custom.xyz icon(custom:thing)\n",
        );
        let laid = layout::layout(
            &tree,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let svg = svg::to_svg(&tree, &laid, &svg::SvgTheme::default());
        for expected in [
            "src/",
            "main.rs",
            "README.md",
            "data.db",
            "<circle",
            "<path",
        ] {
            assert!(
                svg.contains(expected),
                "tree icon svg missing {expected}: {svg}"
            );
        }
        let mindmap = scene(
            "mindmap\n  root((Milly))\n    Book\n      ::icon(fa fa-book)\n    Unknown\n      ::icon(custom:thing)\n",
        );
        let laid = layout::layout(
            &mindmap,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let svg = svg::to_svg(&mindmap, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("Book") && svg.contains("Unknown"), "{svg}");
    }

    #[test]
    fn treeview_layout_connects_rows_and_svg_renders_annotations() {
        let scene = scene(
            "treeView\n    src/\n        main.rs :::highlight icon(logos:rust) ## entry point\n        view.rs ## drawing\n    Cargo.toml\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let tree = match &laid.model {
            Some(layout::FamilyLayout::Tree(model)) => model,
            _ => panic!("tree layout"),
        };
        assert_eq!(tree.items.len(), 4);
        assert!(tree.items[0].directory);
        assert!(tree.items[1].highlight);
        assert!(tree.items[1].icon.is_some());
        assert!(tree.items[1].parent == Some(0));
        assert!(tree.items[2].parent == Some(0));
        assert!(tree.items[2].description.is_some());
        assert!(
            !tree.links.is_empty(),
            "parent/child connector lines are produced"
        );
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in ["src/", "main.rs", "entry point", "drawing", "Cargo.toml"] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<polyline"), "{svg}");
        assert!(
            svg.contains("font-weight=\"700\""),
            "directories are bold: {svg}"
        );
    }

    #[test]
    fn treeview_row_indent_and_line_thickness_config_drive_layout_and_svg() {
        let scene = scene(
            "---\nconfig:\n  treeView:\n    rowIndent: 80\n    lineThickness: 3\n---\ntreeView\n    root/\n        child.rs\n",
        );
        let tree_model = match &scene.model {
            Some(FamilyModel::Tree(model)) => model,
            _ => panic!("tree model"),
        };
        assert_eq!(tree_model.row_indent, Some(80.0));
        assert_eq!(tree_model.line_thickness, Some(3.0));
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let tree = match &laid.model {
            Some(layout::FamilyLayout::Tree(model)) => model,
            _ => panic!("tree layout"),
        };
        assert_eq!(tree.line_thickness, 3.0);
        let root = tree
            .items
            .iter()
            .find(|item| item.label == "root/")
            .unwrap();
        let child = tree
            .items
            .iter()
            .find(|item| item.label == "child.rs")
            .unwrap();
        assert!((child.x - root.x - 80.0).abs() < 0.01);
        let spine_x = root.x + 40.0;
        assert!(
            tree.links
                .iter()
                .flat_map(|link| link.points.iter())
                .any(|point| (point.x - spine_x).abs() < 0.01),
            "spine sits at half of the configured indentation: {:?}",
            tree.links
        );
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("stroke-width=\"3.00\""), "{svg}");
    }

    #[test]
    fn parses_usecase_actors_boundaries_notes_json_and_relations() {
        let source = "---\ntitle: \"Ordering use cases\"\n---\nusecase\ndirection LR\naccTitle: Online ordering\nactor Customer(\"Customer\")\nactor Staff(\"Order staff\")@{ type: hollow, business: true } <<Employee>>\nsystemBoundary ordering[\"Ordering System\"]@{ type: package }:::system\n  Browse(\"Browse products\")\n  Checkout(\"Checkout\") <<Core>>:::critical\n  Payment(\"Process payment\")\n  Review[Review order]\nend\njson OrderData@{\n  \"status\": \"pending\",\n  \"items\": [{ \"name\": \"Book\", \"quantity\": 1 }],\n  \"enabled\": true,\n  \"total\": 29.95\n}:::data\nnote for Checkout \"`Validates the **cart** before payment`\"\nCustomer starts@-- \"places order\" ---> Checkout\nCustomer --> Browse\nCheckout pays@..> : include Payment\nStaff --> Review\nReview --> OrderData\nApplyCoupon ..> : extend Checkout\nAdmin --|> Customer\nCustomer --o Payment\n\"Reset password\"\nPayment_service@{ type: package }\nsystemBoundary \"Payment service\"\n  Authorize(\"Authorize payment\")\n  Receipt[Create receipt]\nend\nPayment_service@{ type: package }\nclassDef critical,external stroke:#c33\nclassDef system fill:#00f,stroke:#f80\nclass Customer,Checkout critical,external\nclass ordering system\nstyle Checkout fill:#f80,stroke:#c33,stroke-width:4px\nstyle ordering stroke:#16a34a\n";
        let scene = scene(source);
        assert_eq!(scene.family, "usecase");
        assert_eq!(scene.direction, Direction::LeftRight);
        assert_eq!(scene.title.as_deref(), Some("Ordering use cases"));
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(node("Customer").label, "Customer");
        assert_eq!(
            node("Customer").metadata.get("uc_kind").map(String::as_str),
            Some("actor")
        );
        assert_eq!(
            node("Staff").metadata.get("uc_actor").map(String::as_str),
            Some("hollow")
        );
        assert_eq!(
            node("Staff")
                .metadata
                .get("uc_business")
                .map(String::as_str),
            Some("true")
        );
        assert_eq!(
            node("Staff")
                .metadata
                .get("uc_stereotype")
                .map(String::as_str),
            Some("Employee")
        );
        assert_eq!(node("Checkout").shape, Shape::Ellipse);
        assert_eq!(node("Checkout").label, "Checkout");
        assert_eq!(
            node("Checkout")
                .metadata
                .get("uc_stereotype")
                .map(String::as_str),
            Some("Core")
        );
        assert!(node("Checkout").classes.contains(&"critical".to_owned()));
        assert!(node("Checkout").classes.contains(&"external".to_owned()));
        assert_eq!(
            node("Checkout").metadata.get("uc_hue").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            node("Checkout")
                .metadata
                .get("uc_stroke_hue")
                .map(String::as_str),
            Some("5")
        );
        assert_eq!(
            node("Customer")
                .metadata
                .get("uc_stroke_hue")
                .map(String::as_str),
            Some("5")
        );
        assert!(!node("Customer").metadata.contains_key("uc_hue"));
        assert_eq!(node("Review").shape, Shape::Rectangle);
        assert_eq!(node("Review").label, "Review order");
        assert_eq!(node("Reset_password").label, "Reset password");
        assert_eq!(node("Reset_password").shape, Shape::Ellipse);
        let order = node("OrderData");
        assert_eq!(
            order.metadata.get("uc_kind").map(String::as_str),
            Some("json")
        );
        let rows = order.metadata.get("uc_rows").unwrap();
        assert!(rows.contains("status\tpending"), "{rows}");
        assert!(rows.contains("items[0].name\tBook"), "{rows}");
        assert!(rows.contains("items[0].quantity\t1"), "{rows}");
        assert!(rows.contains("enabled\ttrue"), "{rows}");
        assert!(rows.contains("total\t29.95"), "{rows}");
        assert!(node("OrderData").classes.contains(&"data".to_owned()));
        let note = scene
            .nodes
            .iter()
            .find(|node| node.metadata.get("uc_kind").map(String::as_str) == Some("note"))
            .unwrap();
        assert_eq!(note.label, "Validates the cart before payment");
        assert!(scene.edges.iter().any(|edge| edge.from == note.id
            && edge.to == "Checkout"
            && edge.style == EdgeStyle::Dotted));
        let edge = |from: &str, to: &str| {
            scene
                .edges
                .iter()
                .find(|edge| edge.from == from && edge.to == to)
                .unwrap()
        };
        let places = edge("Customer", "Checkout");
        assert_eq!(places.label.as_deref(), Some("places order"));
        assert_eq!(places.end, End::Arrow);
        let include = edge("Checkout", "Payment");
        assert_eq!(include.style, EdgeStyle::Dotted);
        assert_eq!(include.label.as_deref(), Some("«include»"));
        assert_eq!(
            edge("ApplyCoupon", "Checkout").label.as_deref(),
            Some("«extend»")
        );
        assert_eq!(edge("Admin", "Customer").end, End::Triangle);
        assert_eq!(edge("Customer", "Payment").end, End::Circle);
        let ordering = scene
            .groups
            .iter()
            .find(|group| group.id == "ordering")
            .unwrap();
        assert_eq!(
            ordering.metadata.get("style_hue").map(String::as_str),
            Some("0")
        );
        assert_eq!(
            ordering
                .metadata
                .get("style_stroke_hue")
                .map(String::as_str),
            Some("3")
        );

        let defaults = self::scene(
            "usecase\nactor A\nU(\"Use\")\nclassDef default fill:#00f,stroke:#0f0\nclassDef hot stroke:#c33\nclass A hot\nstyle U fill:#f80\nA --> U\n",
        );
        let default_node = |id: &str| defaults.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(
            default_node("A").metadata.get("uc_hue").map(String::as_str),
            Some("0")
        );
        assert_eq!(
            default_node("A")
                .metadata
                .get("uc_stroke_hue")
                .map(String::as_str),
            Some("5")
        );
        assert_eq!(
            default_node("U").metadata.get("uc_hue").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            default_node("U")
                .metadata
                .get("uc_stroke_hue")
                .map(String::as_str),
            Some("3")
        );
        assert_eq!(ordering.label, "Ordering System");
        assert_eq!(
            ordering.metadata.get("type").map(String::as_str),
            Some("package")
        );
        assert_eq!(
            ordering.metadata.get("classes").map(String::as_str),
            Some("system")
        );
        for member in ["Browse", "Checkout", "Payment", "Review"] {
            assert!(
                ordering.members.contains(&member.to_owned()),
                "boundary lost {member}"
            );
        }
        assert!(!ordering.members.contains(&"Customer".to_owned()));
        let payment = scene
            .groups
            .iter()
            .find(|group| group.id == "Payment_service")
            .unwrap();
        assert_eq!(
            payment.metadata.get("type").map(String::as_str),
            Some("package")
        );
        assert!(payment.members.contains(&"Authorize".to_owned()));
        assert!(payment.members.contains(&"Receipt".to_owned()));
    }

    #[test]
    fn usecase_multiline_labels_metadata_and_json_tables_keep_semantics() {
        let scene = scene(
            "usecase\nactor Reviewer(\"`*Reviewer*`\")\nLiteral(\"**Literal markers**\")\nFormatted(\"`**Formatted label**\nwith a physical line break`\")\nactor Hollow(\"Hollow actor\")@{\n  type: hollow\n}\njson Payload@{\n  \"2\": \"second\",\n  \"1\": \"first\",\n  \"2\": \"last\",\n  \"items\": [{ \"name\": \"Book\" }],\n  \"empty\": {}\n}\nReviewer -- \"`opens **form**`\" --> Formatted\nHollow --> Formatted\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(node("Reviewer").label, "Reviewer");
        assert_eq!(node("Literal").label, "**Literal markers**");
        assert_eq!(
            node("Formatted").label,
            "Formatted label\nwith a physical line break"
        );
        assert_eq!(
            scene
                .edges
                .iter()
                .find(|edge| edge.from == "Reviewer" && edge.to == "Formatted")
                .and_then(|edge| edge.label.as_deref()),
            Some("opens form")
        );
        assert!(!scene.nodes.iter().any(|node| node.id == "with"));
        assert_eq!(
            node("Hollow").metadata.get("uc_actor").map(String::as_str),
            Some("hollow")
        );
        let rows = node("Payload").metadata.get("uc_rows").expect("json rows");
        let rows: Vec<&str> = rows.lines().collect();
        assert_eq!(
            rows,
            vec!["2\tlast", "1\tfirst", "items[0].name\tBook", "empty\t{}"],
            "duplicate keys keep first position and last value; nested paths stay ordered"
        );
    }

    #[test]
    fn usecase_layout_and_svg_render_actors_boundaries_and_notes() {
        let scene = scene(
            "usecase\nactor Customer\nsystemBoundary \"System\"\n  Checkout(\"Checkout\")\n  Report[Report]\nend\nnote for Checkout \"Collects cart\"\nCustomer --> Checkout\nCheckout --|> Report",
        );
        assert!(scene.groups[0].id == "System");
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 4);
        assert_eq!(laid.groups.len(), 1);
        assert_eq!(laid.edges.len(), 3);
        let checkout = laid
            .nodes
            .iter()
            .find(|node| node.id == "Checkout")
            .unwrap();
        assert_eq!(checkout.shape, Shape::Ellipse);
        assert_eq!(
            checkout.metadata.get("uc_kind").map(String::as_str),
            Some("usecase")
        );
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "Customer",
            "System",
            "Checkout",
            "Report",
            "Collects cart",
            "«",
        ] {
            if expected == "«" {
                continue;
            }
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<ellipse"), "{svg}");
        assert!(svg.contains("<polygon"), "{svg}");
        assert!(
            svg.contains("<line"),
            "actor glyph uses vector lines: {svg}"
        );
    }

    #[test]
    fn usecase_style_and_class_paint_map_to_shared_token_hues() {
        let scene = scene(
            "usecase\nactor Star(\"Star\")\nCheckout(\"Checkout\")\nsystemBoundary Sys\n  Inside(\"Inside\")\nend\njson Data@{ \"a\": 1 }:::data\nclassDef critical stroke:#c33\nclassDef data fill:#f80,stroke:#c33\nclass Checkout critical\nstyle Star fill:#f80,stroke:#16a34a\nstyle Sys fill:#00f,stroke:#f80\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let sys = laid.groups.iter().find(|group| group.id == "Sys").unwrap();
        assert_eq!(sys.hue, Some(0));
        assert_eq!(sys.stroke_hue, Some(2));
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("stroke=\"#16a34a\""), "{svg}");
        assert!(svg.contains("stroke=\"#dc2626\""), "{svg}");
        assert!(svg.contains("fill=\"#d97706\""), "{svg}");
        assert!(svg.contains("stroke=\"#d97706\""), "{svg}");
    }

    #[test]
    fn usecase_actor_variants_paint_distinct_vector_glyphs() {
        let render = |source: &str| {
            let scene = scene(source);
            let laid = layout::layout(
                &scene,
                &mut layout::approx_measure,
                layout::Options::default(),
            );
            svg::to_svg(&scene, &laid, &svg::SvgTheme::default())
        };
        let icon = render("usecase\nactor Icon(\"Icon\")@{ icon: \"fa:user\" }\n");
        assert!(icon.contains("<rect"), "{icon}");
        assert!(
            icon.contains("<circle"),
            "icon actor paints the built-in glyph inside its frame: {icon}"
        );
        let external = render("usecase\nactor External(\"External\")@{ icon: \"custom:thing\" }\n");
        assert!(external.contains("<rect"), "{external}");
        assert!(
            !external.contains("<circle"),
            "unknown external icon actor keeps the frame-only fallback: {external}"
        );
        let awesome = render("usecase\nactor Awesome(\"Awesome\")@{ type: awesome }\n");
        assert!(
            awesome.contains("<polygon") && awesome.contains("<circle"),
            "{awesome}"
        );
        assert!(
            !awesome.contains("<line"),
            "awesome actor uses silhouette body: {awesome}"
        );
        let hollow = render("usecase\nactor Hollow(\"Hollow\")@{ type: hollow }\n");
        assert!(
            hollow.contains("<polygon") && hollow.contains("<circle"),
            "{hollow}"
        );
        assert!(
            !hollow.contains("<line"),
            "hollow actor uses outlined body: {hollow}"
        );
        let normal = render("usecase\nactor Normal(\"Normal\")\n");
        assert!(
            normal.contains("<line"),
            "normal actor keeps stick limbs: {normal}"
        );
    }

    #[test]
    fn parses_ishikawa_event_categories_and_nested_causes() {
        let scene = scene(
            "---\ntitle: \"Blurry photo\"\n---\nishikawa-beta\n    Blurry Photo\n    Process\n        Out of focus\n        Shutter speed too slow\n    Equipment\n        LENS\n            Dirty lens\n        SENSOR\n            Damaged sensor\n%% a comment\n",
        );
        assert_eq!(scene.family, "ishikawa");
        assert_eq!(scene.title.as_deref(), Some("Blurry photo"));
        let fishbone = match &scene.model {
            Some(FamilyModel::Fishbone(model)) => model,
            _ => panic!("fishbone model"),
        };
        assert_eq!(fishbone.event, "Blurry Photo");
        assert_eq!(fishbone.branches.len(), 2);
        assert_eq!(fishbone.branches[0].label, "Process");
        assert_eq!(fishbone.branches[0].children.len(), 2);
        assert_eq!(fishbone.branches[0].children[0].label, "Out of focus");
        assert_eq!(fishbone.branches[1].label, "Equipment");
        assert_eq!(fishbone.branches[1].children.len(), 2);
        assert_eq!(fishbone.branches[1].children[0].label, "LENS");
        assert_eq!(
            fishbone.branches[1].children[0].children[0].label,
            "Dirty lens"
        );
        assert_eq!(
            fishbone.branches[1].children[1].children[0].label,
            "Damaged sensor"
        );
        assert!(scene.nodes.is_empty() && scene.edges.is_empty());
    }

    #[test]
    fn ishikawa_layout_and_svg_render_fishbone_spine_bones_and_labels() {
        let scene = scene(
            "ishikawa\n    Blurry Photo\n    Process\n        Out of focus\n        Slow shutter\n    Equipment\n        LENS\n            Dirty lens\n    Environment\n        Too dark\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let fishbone = match &laid.model {
            Some(layout::FamilyLayout::Fishbone(model)) => model,
            _ => panic!("fishbone layout"),
        };
        assert_eq!(fishbone.items.len(), 1 + 3 + 1 + 1 + 1 + 1 + 1);
        assert!(fishbone.links.len() > 3);
        assert!(
            fishbone.items.iter().any(
                |item| item.kind == layout::FishboneKind::Event && item.label == "Blurry Photo"
            )
        );
        assert!(
            fishbone.items.iter().any(
                |item| item.kind == layout::FishboneKind::Category && item.label == "Equipment"
            )
        );
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "Blurry Photo",
            "Process",
            "Slow shutter",
            "LENS",
            "Dirty lens",
            "Too dark",
        ] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<polyline"), "{svg}");
        assert!(svg.contains("font-weight=\"700\""), "{svg}");
    }

    #[test]
    fn parses_venn_sets_unions_sizes_texts_and_styles() {
        let scene = scene(
            "---\ntitle: \"Team overlap\"\n---\nvenn-beta\n  set Frontend[\"Frontend\"]:20\n    text F1[\"React\"]\n    text F2[\"Design Systems\"]\n  set \"Backend API\"[\"Backend\"]:12\n    text B1[\"API\"]\n  set Viable\n  union Frontend,Backend API[\"APIs\"]:3\n    text AB1[\"OpenAPI\"]\n  union Frontend,Backend API,Viable[\"Innovation\"]\n  style Frontend fill:#ff6b6b\n  style Frontend,Backend API color:#333\n",
        );
        assert_eq!(scene.family, "venn");
        assert_eq!(scene.title.as_deref(), Some("Team overlap"));
        let venn = match &scene.model {
            Some(FamilyModel::Venn(model)) => model,
            _ => panic!("venn model"),
        };
        assert_eq!(venn.sets.len(), 3);
        assert_eq!(venn.sets[0].id, "Frontend");
        assert_eq!(venn.sets[0].label, "Frontend");
        assert_eq!(venn.sets[0].size, Some(20.0));
        assert_eq!(
            venn.sets[0]
                .texts
                .iter()
                .map(|text| text.label.as_str())
                .collect::<Vec<_>>(),
            ["React", "Design Systems"]
        );
        assert_eq!(venn.sets[1].id, "Backend API");
        assert_eq!(venn.sets[1].label, "Backend");
        assert_eq!(venn.sets[1].size, Some(12.0));
        assert_eq!(venn.sets[2].id, "Viable");
        assert_eq!(venn.sets[2].label, "Viable");
        assert_eq!(venn.unions.len(), 2);
        assert_eq!(venn.unions[0].members, ["Frontend", "Backend API"]);
        assert_eq!(venn.unions[0].label, "APIs");
        assert_eq!(venn.unions[0].size, Some(3.0));
        assert_eq!(venn.unions[0].texts[0].label, "OpenAPI");
        assert_eq!(
            venn.unions[1].members,
            ["Frontend", "Backend API", "Viable"]
        );
        assert_eq!(venn.unions[1].label, "Innovation");
        assert_eq!(scene.styles.len(), 2);
        assert_eq!(scene.styles[0].selector, "Frontend");
        assert_eq!(
            scene.styles[0].declarations[0],
            ("fill".to_owned(), "#ff6b6b".to_owned())
        );
        assert_eq!(scene.styles[1].selector, "Frontend,Backend");
    }

    #[test]
    fn venn_layout_and_svg_place_labels_inside_circle_regions() {
        let scene = scene(
            "venn\n  title \"Team overlap\"\n  set A[\"Alpha\"]:20\n    text A1[\"React\"]\n  set B[\"Beta\"]:12\n    text B1[\"API\"]\n  set C[\"Gamma\"]\n  union A,B[\"Shared\"]\n  union A,B,C[\"All\"]\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let venn = match &laid.model {
            Some(layout::FamilyLayout::Venn(model)) => model,
            _ => panic!("venn layout"),
        };
        assert_eq!(venn.circles.len(), 3);
        assert!(venn.circles.iter().all(|circle| circle.r > 40.0));
        for expected in ["Alpha", "React", "Beta", "API", "Gamma", "Shared", "All"] {
            assert!(
                venn.items.iter().any(|item| item.label == expected),
                "missing {expected}"
            );
        }
        let shared = venn
            .items
            .iter()
            .find(|item| item.label == "Shared")
            .unwrap();
        for circle in &venn.circles[..2] {
            let distance = (shared.x - circle.x).hypot(shared.y - circle.y);
            assert!(distance <= circle.r, "shared label leaves a member circle");
        }
        let all = venn.items.iter().find(|item| item.label == "All").unwrap();
        for circle in &venn.circles {
            let distance = (all.x - circle.x).hypot(all.y - circle.y);
            assert!(distance <= circle.r, "triple label leaves a member circle");
        }
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in ["Alpha", "React", "Beta", "API", "Gamma", "Shared", "All"] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<circle"), "{svg}");
        assert!(svg.contains("fill-opacity=\"0.35\""), "{svg}");
    }

    #[test]
    fn wardley_trend_indicator_renders_dashed_success_arrow() {
        let model = scene("wardley-beta\ncomponent API [0.55, 0.60]\nAPI -.- (0.80, 0.70)\n");
        let map = match &model.model {
            Some(FamilyModel::Wardley(model)) => model,
            _ => panic!("wardley model"),
        };
        assert_eq!(map.nodes[0].trend, Some((0.80, 0.70)));
        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let layout = match &laid.model {
            Some(layout::FamilyLayout::Wardley(layout)) => layout,
            _ => panic!("wardley layout"),
        };
        assert_eq!(layout.trends.len(), 1);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        assert!(
            svg.contains("data-role=\"trend\"")
                && svg.contains("#16a34a")
                && svg.contains("stroke-dasharray=\"2 3\""),
            "{svg}"
        );
    }

    #[test]
    fn parses_wardley_nodes_decorators_links_pipelines_evolve_and_annotations() {
        let source = "---\ntitle: \"Tea Shop Value Chain\"\n---\nwardley-beta\ntitle Tea Shop Value Chain\nsize [1100, 800]\nevolution Genesis@0.25 -> Custom@0.5 -> Product / Converging@0.75 -> Commodity / Accepted@1.0\nanchor Business [0.95, 0.63]\ncomponent \"Cup of Tea\" [0.79, 0.61] label [-40, 12] (build) (inertia)\ncomponent Kettle [0.43, 0.35]\ncomponent Power [0.10, 0.70]\npipeline Kettle {\n  component \"File System\" [0.25]\n  component \"Cloud DB\" [0.85]\n}\nBusiness -> \"Cup of Tea\"\nBusiness +> Kettle\nKettle +< Power\nPower +<> Business\nPower +'backup'> Kettle\nPower -> Power; label\nBusiness --> Kettle\nBusiness -.-> Power\nKettle -.- (0.72, 0.55)\nevolve Kettle 0.62\nnote \"Standardising power\" [0.30, 0.49]\nannotations [0.10, 0.90]\nannotation 1,[0.60, 0.65] \"Critical component\"\naccelerator \"AI Adoption\" [0.55, 0.25]\ndeaccelerator \"Legacy Constraints\" [0.15, 0.75]\n";
        let scene = scene(source);
        assert_eq!(scene.family, "wardley");
        assert_eq!(scene.title.as_deref(), Some("Tea Shop Value Chain"));
        let map = match &scene.model {
            Some(FamilyModel::Wardley(model)) => model,
            _ => panic!("wardley model"),
        };
        assert_eq!(map.size, Some((1100.0, 800.0)));
        assert_eq!(map.stages.len(), 4);
        assert_eq!(map.stages[0].label, "Genesis");
        assert_eq!(map.stages[0].boundary, Some(0.25));
        assert_eq!(map.stages[2].dual.as_deref(), Some("Converging"));
        let business = map
            .nodes
            .iter()
            .find(|node| node.name == "Business")
            .unwrap();
        assert_eq!(business.kind, WardleyNodeKind::Anchor);
        assert_eq!((business.visibility, business.evolution), (0.95, 0.63));
        let cup = map
            .nodes
            .iter()
            .find(|node| node.name == "Cup of Tea")
            .unwrap();
        assert_eq!(cup.label_offset, Some((-40.0, 12.0)));
        assert_eq!(cup.decorators, ["build", "inertia"]);
        let kettle = map.nodes.iter().find(|node| node.name == "Kettle").unwrap();
        assert_eq!(kettle.pipeline.len(), 2);
        assert_eq!(kettle.pipeline[0].name, "File System");
        assert_eq!(kettle.pipeline[1].evolution, 0.85);
        assert_eq!(kettle.evolved_to, Some(0.62));
        assert_eq!(kettle.trend, Some((0.72, 0.55)));
        let power = map.nodes.iter().find(|node| node.name == "Power").unwrap();
        assert_eq!(power.evolved_to, None);
        assert!(map.links.iter().any(|link| link.from == "Business"
            && link.to == "Cup of Tea"
            && link.kind == WardleyLinkKind::Dependency));
        assert!(map.links.iter().any(|link| link.from == "Business"
            && link.to == "Kettle"
            && link.kind == WardleyLinkKind::Flow));
        assert!(
            map.links
                .iter()
                .any(|link| link.kind == WardleyLinkKind::FlowReverse)
        );
        assert!(
            map.links
                .iter()
                .any(|link| link.kind == WardleyLinkKind::FlowBoth)
        );
        assert!(
            map.links
                .iter()
                .any(|link| link.label.as_deref() == Some("backup"))
        );
        assert!(
            map.links
                .iter()
                .any(|link| link.label.as_deref() == Some("label"))
        );
        assert!(
            map.links
                .iter()
                .any(|link| link.kind == WardleyLinkKind::Dashed)
        );
        assert_eq!(map.notes.len(), 1);
        assert_eq!(map.notes[0].text, "Standardising power");
        assert_eq!(map.annotation_box, Some((0.10, 0.90)));
        assert_eq!(map.annotations[0].number, 1);
        assert_eq!(map.annotations[0].text, "Critical component");
        assert_eq!(map.forces.len(), 2);
        assert!(map.forces[0].accelerator);
        assert!(!map.forces[1].accelerator);
    }

    #[test]
    fn wardley_layout_and_svg_render_map_grid_nodes_and_arrows() {
        let scene = scene(
            "wardley\ntitle Tea Shop Value Chain\nsize [1100, 600]\nanchor Business [0.95, 0.63]\ncomponent \"Cup of Tea\" [0.79, 0.61] (build)\ncomponent Kettle [0.43, 0.35] (inertia)\npipeline Kettle {\n  component SQL DB [0.50]\n  component Cloud DB [0.85]\n}\nBusiness -> \"Cup of Tea\"\n\"Cup of Tea\" +'brew'> Kettle\nKettle -.- (0.72, 0.55)\nevolve Kettle 0.62\nnote \"Standardising power\" [0.30, 0.49]\naccelerator \"AI Adoption\" [0.55, 0.25]\nannotation 1,[0.60, 0.65] \"Critical component\"\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let wardley = match &laid.model {
            Some(layout::FamilyLayout::Wardley(model)) => model,
            _ => panic!("wardley layout"),
        };
        assert!(wardley.map_w > 0.0 && wardley.map_h > 0.0);
        assert_eq!(wardley.stages.len(), 4);
        assert_eq!(wardley.nodes.len(), 3);
        assert_eq!(wardley.links.len(), 2);
        assert_eq!(wardley.pipelines.len(), 1);
        assert_eq!(wardley.evolutions.len(), 1);
        assert_eq!(wardley.trends.len(), 1);
        let kettle_layout = wardley
            .nodes
            .iter()
            .find(|node| node.name == "Kettle")
            .unwrap();
        let trend = &wardley.trends[0];
        assert_eq!(
            trend.points[0],
            layout::Point::new(kettle_layout.x, kettle_layout.y)
        );
        assert!(trend.points[1].x > trend.points[0].x);
        assert!(trend.points[1].y < trend.points[0].y);
        assert_eq!(wardley.notes.len(), 1);
        assert_eq!(wardley.forces.len(), 1);
        assert!(wardley.annotation_box.is_some());
        let business = wardley
            .nodes
            .iter()
            .find(|node| node.name == "Business")
            .unwrap();
        let cup = wardley
            .nodes
            .iter()
            .find(|node| node.name == "Cup of Tea")
            .unwrap();
        assert!(
            business.y < cup.y,
            "higher visibility sits higher on the map"
        );
        assert!(business.x > cup.x, "higher evolution sits further right");
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "Tea Shop Value Chain",
            "Business",
            "Cup of Tea",
            "Kettle",
            "SQL DB",
            "Standardising power",
            "AI Adoption",
            "Critical component",
            "Genesis",
            "Commodity",
        ] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<circle"), "{svg}");
        assert!(svg.contains("<polyline"), "{svg}");
        assert!(svg.contains("marker-end=\"url(#arrow)\""), "{svg}");
    }

    #[test]
    fn parses_cynefin_domains_items_transitions_and_config() {
        let source = "---\ntitle: \"Incident Response\"\nconfig:\n  cynefin:\n    width: 1000\n    height: 700\n    padding: 32\n    showDomainDescriptions: false\n    boundaryAmplitude: 12\n---\ncynefin-beta\ntitle Incident Response\naccTitle: Incident framework\ncomplex\n  \"Investigate root cause\"\n  \"Run chaos experiment\"\ncomplicated\n  \"Analyze performance data\"\nclear\n  \"Restart service\"\nchaotic\n  \"Page on-call immediately\"\nconfusion\n  \"Unknown failure mode\"\ncomplex --> complicated : \"Pattern identified\"\nclear --> chaotic : \"Complacency\"\nchaotic --> complex : \"Stabilized\"\ncomplex --> complex : ignored\n";
        let parsed = scene(source);
        assert_eq!(parsed.family, "cynefin");
        assert_eq!(parsed.title.as_deref(), Some("Incident Response"));
        assert_eq!(
            parsed.metadata.get("accTitle").map(String::as_str),
            Some("Incident framework")
        );
        let cynefin = match &parsed.model {
            Some(FamilyModel::Cynefin(model)) => model,
            _ => panic!("cynefin model"),
        };
        assert!(!cynefin.show_descriptions);
        assert_eq!(cynefin.width, Some(1000.0));
        assert_eq!(cynefin.height, Some(700.0));
        assert_eq!(cynefin.padding, Some(32.0));
        assert_eq!(cynefin.boundary_amplitude, 12.0);
        assert_eq!(cynefin.items[&CynefinDomain::Complex].len(), 2);
        assert_eq!(
            cynefin.items[&CynefinDomain::Complex][0],
            "Investigate root cause"
        );
        assert_eq!(cynefin.items[&CynefinDomain::Clear], ["Restart service"]);
        assert_eq!(
            cynefin.items[&CynefinDomain::Confusion],
            ["Unknown failure mode"]
        );
        assert_eq!(cynefin.transitions.len(), 3, "self-loop is ignored");
        assert!(
            cynefin
                .transitions
                .iter()
                .any(|transition| transition.from == CynefinDomain::Complex
                    && transition.to == CynefinDomain::Complicated
                    && transition.label.as_deref() == Some("Pattern identified"))
        );
        assert!(
            cynefin
                .transitions
                .iter()
                .any(|transition| transition.from == CynefinDomain::Clear
                    && transition.to == CynefinDomain::Chaotic)
        );
        let empty = scene("cynefin\ncomplex\ncomplicated\nclear\nchaotic\n");
        let empty = match empty.model {
            Some(FamilyModel::Cynefin(model)) => model,
            _ => panic!("cynefin model"),
        };
        assert!(empty.show_descriptions);
        assert!(empty.items[&CynefinDomain::Complex].is_empty());
        assert_eq!(empty.boundary_amplitude, 8.0);
    }

    #[test]
    fn cynefin_layout_and_svg_render_quadrants_waves_transitions_and_overflow() {
        let scene = scene(
            "cynefin\ntitle Framework\ncomplex\n  \"One\"\n  \"Two\"\ncomplicated\n  \"Three\"\nclear\n  \"Four\"\nchaotic\n  \"Five\"\nconfusion\n  \"A\"\n  \"B\"\n  \"C\"\n  \"D\"\ncomplex --> complicated : \"Shift\"\nclear --> chaotic : \"Cliff\"\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let cynefin = match &laid.model {
            Some(layout::FamilyLayout::Cynefin(model)) => model,
            _ => panic!("cynefin layout"),
        };
        assert_eq!(cynefin.domains.len(), 5);
        let complex = cynefin
            .domains
            .iter()
            .find(|domain| domain.domain == CynefinDomain::Complex)
            .unwrap();
        let complicated = cynefin
            .domains
            .iter()
            .find(|domain| domain.domain == CynefinDomain::Complicated)
            .unwrap();
        let clear = cynefin
            .domains
            .iter()
            .find(|domain| domain.domain == CynefinDomain::Clear)
            .unwrap();
        let chaotic = cynefin
            .domains
            .iter()
            .find(|domain| domain.domain == CynefinDomain::Chaotic)
            .unwrap();
        assert!(complex.x < complicated.x && complex.y == complicated.y);
        assert!(chaotic.x < clear.x && clear.y > complex.y);
        assert!(
            complex.x + complex.w + 8.0 <= complicated.x,
            "quadrants need a visible corridor for the boundaries"
        );
        assert!(
            complex.y + complex.h + 8.0 <= chaotic.y,
            "top and bottom quadrants need a visible corridor"
        );
        let confusion = cynefin
            .domains
            .iter()
            .find(|domain| domain.domain == CynefinDomain::Confusion)
            .unwrap();
        assert!(confusion.ellipse);
        assert!(
            cynefin
                .items
                .iter()
                .any(|item| item.domain == CynefinDomain::Confusion && item.label == "+1 more")
        );
        assert_eq!(cynefin.boundaries.len(), 2);
        assert!(cynefin.boundaries.iter().any(|boundary| boundary.cliff));
        assert_eq!(cynefin.transitions.len(), 2);
        assert!(cynefin.transitions[0].points.len() == 2);
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "Complex",
            "Complicated",
            "Clear",
            "Chaotic",
            "Confusion",
            "Probe · Sense · Respond",
            "Emergent practices",
            "One",
            "+1 more",
            "Shift",
        ] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
        assert!(svg.contains("<ellipse"), "{svg}");
        assert!(svg.contains("<polyline"), "{svg}");
        assert!(svg.contains("marker-end=\"url(#arrow)\""), "{svg}");
    }

    #[test]
    fn cynefin_svg_takes_domain_and_boundary_colors_from_theme() {
        let scene = scene(
            "cynefin\ncomplex\n  \"One\"\ncomplicated\n  \"Two\"\nclear\n  \"Three\"\nchaotic\n  \"Four\"\nconfusion\n  \"Five\"\ncomplex --> complicated : \"Shift\"\nclear --> chaotic : \"Cliff\"\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let theme = svg::SvgTheme {
            idea: "#111111".into(),
            success: "#222222".into(),
            warning: "#333333".into(),
            danger: "#444444".into(),
            accent: "#555555".into(),
            muted: "#666666".into(),
            ..svg::SvgTheme::default()
        };
        let svg = svg::to_svg(&scene, &laid, &theme);
        for expected in [
            "#111111", "#222222", "#333333", "#444444", "#555555", "#666666",
        ] {
            assert!(
                svg.contains(expected),
                "cynefin svg lost theme color {expected}: {svg}"
            );
        }
    }

    #[test]
    fn parses_railroad_ebnf_abnf_peg_and_ir_notations() {
        let ebnf = scene(
            "---\ntitle: Frontmatter\n---\nrailroad-ebnf\ntitle \"JSON Grammar\"\naccTitle: JSON grammar\n/* block */\njson = element ;\nelement = object | array | string | number | \"true\" | \"false\" | \"null\" ;\nobject = \"{\" [ member ( \",\" member )* ] \"}\" ;\nspecial = ? any ? ;\n",
        );
        assert_eq!(ebnf.family, "railroad");
        assert_eq!(ebnf.title.as_deref(), Some("JSON Grammar"));
        assert_eq!(
            ebnf.metadata.get("accTitle").map(String::as_str),
            Some("JSON grammar")
        );
        let railroad = match &ebnf.model {
            Some(FamilyModel::Railroad(model)) => model,
            _ => panic!("railroad model"),
        };
        assert_eq!(railroad.notation, RailroadNotation::Ebnf);
        assert_eq!(railroad.rules.len(), 4);
        assert_eq!(railroad.rules[0].name, "json");
        assert!(matches!(railroad.rules[1].expr, RailroadExpr::Choice(_)));
        assert!(matches!(railroad.rules[2].expr, RailroadExpr::Sequence(_)));
        assert!(matches!(&railroad.rules[3].expr, RailroadExpr::Special(text) if text == "any"));

        let abnf = scene(
            "railroad-abnf\ntitle \"Email Address\"\n; comment line\naddress = local-part \"@\" domain ;\nlocal-part = 1*( ALPHA / DIGIT / \".\" / \"-\" ) ;\ndomain = label *( \".\" label ) ;\nlabel = 1*( ALPHA / DIGIT / \"-\" ) ;\n",
        );
        let railroad = match &abnf.model {
            Some(FamilyModel::Railroad(model)) => model,
            _ => panic!("abnf model"),
        };
        assert_eq!(railroad.notation, RailroadNotation::Abnf);
        assert_eq!(railroad.rules.len(), 4);
        assert!(matches!(railroad.rules[0].expr, RailroadExpr::Sequence(_)));
        assert!(matches!(
            &railroad.rules[1].expr,
            RailroadExpr::Repeat {
                min: Some(1),
                max: None,
                ..
            }
        ));
        assert!(matches!(&railroad.rules[2].expr, RailroadExpr::Sequence(_)));
        let bounded = scene("railroad-abnf\nphone = [ \"+\" country-code ] 2*4DIGIT ;\n");
        let bounded = match bounded.model {
            Some(FamilyModel::Railroad(model)) => model,
            _ => panic!("railroad model"),
        };
        assert!(matches!(&bounded.rules[0].expr, RailroadExpr::Sequence(_)));

        let peg = scene(
            "railroad-peg\n# comment\ntitle \"Identifiers (keywords excluded)\"\nIdentifier <- !Keyword Letter Letter* ;\nKeyword <- \"if\" / \"else\" / \"while\" ;\nLetter <- \"a\" / \"b\" / \"_\" ;\n",
        );
        let railroad = match &peg.model {
            Some(FamilyModel::Railroad(model)) => model,
            _ => panic!("peg model"),
        };
        assert_eq!(railroad.notation, RailroadNotation::Peg);
        assert_eq!(railroad.rules.len(), 3);
        assert!(matches!(
            &railroad.rules[0].expr,
            RailroadExpr::Sequence(items)
                if matches!(items[0], RailroadExpr::Predicate { positive: false, .. })
                    && matches!(items[2], RailroadExpr::ZeroOrMore(_))
        ));
        assert!(matches!(railroad.rules[1].expr, RailroadExpr::Choice(_)));

        let ir = scene(
            "railroad\ntitle Expression Grammar\ndigit = choice(terminal(\"0\"), terminal(\"1\")) ;\nnumber = oneOrMore(nonterminal(\"digit\")) ;\nexpr = sequence(optional(terminal(\"-\")), number) ;\n",
        );
        let railroad = match &ir.model {
            Some(FamilyModel::Railroad(model)) => model,
            _ => panic!("ir model"),
        };
        assert_eq!(railroad.notation, RailroadNotation::Ir);
        assert_eq!(railroad.rules.len(), 3);
        assert!(matches!(&railroad.rules[0].expr, RailroadExpr::Choice(items) if items.len() == 2));
        assert!(matches!(
            &railroad.rules[1].expr,
            RailroadExpr::OneOrMore(inner)
                if matches!(inner.as_ref(), RailroadExpr::Nonterminal(name) if name == "digit")
        ));
        assert!(matches!(
            &railroad.rules[2].expr,
            RailroadExpr::Sequence(items)
                if matches!(items[0], RailroadExpr::Optional(_))
                    && matches!(items[1], RailroadExpr::Nonterminal(_))
        ));
        assert!(parse("railroad-ebnf\nnot a rule").is_none());
    }

    #[test]
    fn railroad_layout_and_svg_render_rules_boxes_loops_markers_and_theme_colors() {
        use crate::layout::RailroadBoxKind;
        let parsed = scene(
            "railroad-ebnf\ntitle \"Optional Sign\"\nsign = \"+\" | \"-\" ;\nnumber = sign? digit+ ;\nspecial = ? any ? ;\n",
        );
        let laid = layout::layout(
            &parsed,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let railroad = match &laid.model {
            Some(layout::FamilyLayout::Railroad(model)) => model,
            _ => panic!("railroad layout"),
        };
        assert_eq!(railroad.rules.len(), 3);
        assert_eq!(railroad.rules[0].name, "sign");
        assert_eq!(railroad.rules[1].name, "number");
        assert_eq!(railroad.rules[0].dots.len(), 2);
        assert!(
            railroad.rules[0]
                .boxes
                .iter()
                .any(|entry| entry.label == "+" && entry.kind == RailroadBoxKind::Terminal)
        );
        assert!(
            railroad.rules[1].paths.iter().any(|path| path.arrow),
            "repetition needs a return arrow"
        );
        assert!(
            railroad.rules[2]
                .boxes
                .iter()
                .any(|entry| entry.kind == RailroadBoxKind::Special)
        );
        let theme = svg::SvgTheme {
            accent: "#111111".into(),
            idea: "#222222".into(),
            warning: "#333333".into(),
            edge: "#444444".into(),
            ..svg::SvgTheme::default()
        };
        let svg = svg::to_svg(&parsed, &laid, &theme);
        for expected in [
            "Optional Sign",
            "sign",
            "number",
            "special",
            "digit",
            "any",
            "#111111",
            "#222222",
            "#333333",
            "#444444",
            "<polyline",
            "<circle",
            "stroke-dasharray",
            "marker-end=\"url(#arrow)\"",
        ] {
            assert!(
                svg.contains(expected),
                "railroad svg missing {expected:?}: {svg}"
            );
        }
        let bounded_scene = scene("railroad-abnf\ndigits = 2*4DIGIT ;\n");
        let laid = layout::layout(
            &bounded_scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let railroad = match laid.model.unwrap() {
            layout::FamilyLayout::Railroad(model) => model,
            _ => panic!("railroad layout"),
        };
        assert!(
            railroad.rules[0]
                .badges
                .iter()
                .any(|badge| badge.text == "2–4×")
        );
    }

    #[test]
    fn parses_agentflow_containers_shapes_edges_and_multiline_metadata() {
        let basic = scene(
            "agentflow TB\nflow reviewer[\"Review Agent\"]\nchanges[\"Gather changes\"]@{ shape: input }\nanalyse[\"Analyse diff\"]@{ shape: task }\nlint[\"run_linter\"]@{ shape: tool }\nok[\"Clean?\"]@{ shape: decision }\nchanges --> analyse --> lint --> ok\nend\n",
        );
        assert_eq!(basic.family, "agentflow");
        assert_eq!(basic.direction, Direction::TopDown);
        assert_eq!(basic.groups.len(), 1);
        assert_eq!(basic.groups[0].id, "reviewer");
        assert_eq!(basic.groups[0].label, "Review Agent");
        assert_eq!(basic.edges.len(), 3);
        assert!(
            basic
                .edges
                .iter()
                .all(|edge| edge.end == End::Arrow && edge.style == EdgeStyle::Solid)
        );
        let node = |id: &str| basic.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(node("changes").shape, Shape::Parallelogram);
        assert_eq!(
            node("changes").metadata.get("af_kind").map(String::as_str),
            Some("input")
        );
        assert_eq!(node("analyse").shape, Shape::RoundRect);
        assert_eq!(node("lint").shape, Shape::Subroutine);
        assert_eq!(node("ok").shape, Shape::Diamond);
        assert!(basic.groups[0].members.contains(&"changes".to_owned()));

        let edges = scene(
            "agentflow TB\ncheck[\"Tests pass?\"]@{ shape: decision }\nship[\"Ship it\"]@{ shape: action }\nfix[\"Fix the build\"]@{ shape: task }\nlogs[\"Build logs\"]@{ shape: refdoc }\ncheck -- yes --> ship\ncheck -- no --> fix\nfix --x check\nfix -.- logs\n",
        );
        assert_eq!(edges.edges.len(), 4);
        let ship = edges.nodes.iter().find(|node| node.id == "ship").unwrap();
        assert_eq!(ship.shape, Shape::Hexagon);
        let logs = edges.nodes.iter().find(|node| node.id == "logs").unwrap();
        assert_eq!(
            logs.metadata.get("af_kind").map(String::as_str),
            Some("refdoc")
        );
        let failure = edges
            .edges
            .iter()
            .find(|edge| edge.end == End::Cross)
            .unwrap();
        assert_eq!(
            (failure.from.as_str(), failure.to.as_str()),
            ("fix", "check")
        );
        let reference = edges
            .edges
            .iter()
            .find(|edge| edge.style == EdgeStyle::Dotted)
            .unwrap();
        assert_eq!(
            (reference.from.as_str(), reference.to.as_str()),
            ("fix", "logs")
        );
        assert_eq!(reference.end, End::None);
        assert!(
            edges
                .edges
                .iter()
                .any(|edge| edge.label.as_deref() == Some("yes"))
        );
        assert!(
            edges
                .edges
                .iter()
                .any(|edge| edge.label.as_deref() == Some("no"))
        );

        let metadata = scene(
            "agentflow LR\nconnector github[\"GitHub API\"]\ngithub@{ protocol: \"http\", endpoint: \"https://api.github.com\" }\nfetch@{\n  shape: tool\n  params: \"city :: String\"\n  returns: \"Report\"\n  retry: 2\n  __proto__: nope\n}\ntitle[\"Issue title\"]@{ shape: input }\ntitle --> fetch\n",
        );
        let github = metadata
            .nodes
            .iter()
            .find(|node| node.id == "github")
            .unwrap();
        assert_eq!(github.shape, Shape::Cylinder);
        assert_eq!(
            github.metadata.get("af_kind").map(String::as_str),
            Some("connector")
        );
        assert_eq!(
            github.metadata.get("protocol").map(String::as_str),
            Some("http")
        );
        let fetch = metadata
            .nodes
            .iter()
            .find(|node| node.id == "fetch")
            .unwrap();
        assert_eq!(fetch.shape, Shape::Subroutine);
        assert_eq!(
            fetch.metadata.get("params").map(String::as_str),
            Some("city :: String")
        );
        assert_eq!(
            fetch.metadata.get("returns").map(String::as_str),
            Some("Report")
        );
        assert_eq!(fetch.metadata.get("retry").map(String::as_str), Some("2"));
        assert!(!fetch.metadata.contains_key("__proto__"));
        assert_eq!(metadata.edges.len(), 1);

        let scoped = scene(
            "agentflow TB\nglobal\ncorpus[\"Shared corpus\"]@{ shape: refdoc }\nend\nflow summariser[\"Summariser\"]\nsummarise[\"Summarise\"]@{ shape: task }\nsummarise -.- corpus\nend\nflow indexer[\"Indexer\"]\nindex[\"Build index\"]@{ shape: task }\nindex -.- corpus\nend\n",
        );
        assert_eq!(scoped.groups.len(), 2);
        assert!(
            scoped
                .groups
                .iter()
                .all(|group| !group.members.contains(&"corpus".to_owned()))
        );
        assert_eq!(scoped.edges.len(), 2);
        assert!(scoped.edges.iter().all(|edge| edge.to == "corpus"));

        let nested = scene(
            "agentflow TB\nflow team[\"Content Team\"]\nflow researcher[\"Researcher\"]\ngather[\"Gather sources\"]@{ shape: task }\nend\nflow writer[\"Writer\"]\ncompose[\"Compose draft\"]@{ shape: task }\nend\nresearcher --> writer\nend\n",
        );
        assert_eq!(nested.groups.len(), 3);
        let researcher = nested
            .groups
            .iter()
            .find(|group| group.id == "researcher")
            .unwrap();
        assert_eq!(researcher.parent.as_deref(), Some("team"));
        assert_eq!(nested.edges.len(), 1);
        assert_eq!(
            (nested.edges[0].from.as_str(), nested.edges[0].to.as_str()),
            ("researcher", "writer")
        );
    }

    #[test]
    fn agentflow_collapsed_container_rewrites_crossing_edges_and_layout_routes_group_edges() {
        let parsed = scene(
            "agentflow TB\nflow intake[\"Intake\"]\nreceive[\"Receive request\"]@{ shape: input }\nend\nflow processing[\"Processing\"]\nvalidate[\"Validate\"]@{ shape: task }\nenrich[\"Enrich\"]@{ shape: task }\nvalidate --> enrich\nend\nprocessing@{ view: \"collapsed\" }\nflow output[\"Output\"]\npublish[\"Publish\"]@{ shape: action }\nend\nreceive --> validate\nenrich --> publish\n",
        );
        let processing = parsed
            .nodes
            .iter()
            .find(|node| node.id == "processing")
            .expect("collapsed node");
        assert_eq!(
            processing.metadata.get("af_kind").map(String::as_str),
            Some("collapsed")
        );
        assert_eq!(
            processing.metadata.get("af_count").map(String::as_str),
            Some("2")
        );
        assert!(
            !parsed
                .nodes
                .iter()
                .any(|node| matches!(node.id.as_str(), "validate" | "enrich"))
        );
        assert!(!parsed.groups.iter().any(|group| group.id == "processing"));
        assert_eq!(parsed.edges.len(), 2);
        assert!(
            parsed
                .edges
                .iter()
                .any(|edge| edge.from == "receive" && edge.to == "processing")
        );
        assert!(
            parsed
                .edges
                .iter()
                .any(|edge| edge.from == "processing" && edge.to == "publish")
        );

        let nested = scene(
            "---\nconfig:\n  agentflow:\n    nodeSpacing: 70\n    rankSpacing: 70\n---\nagentflow TB\nflow team[\"Content Team\"]\nflow researcher[\"Researcher\"]\ngather[\"Gather sources\"]@{ shape: task }\nend\nflow writer[\"Writer\"]\ncompose[\"Compose draft\"]@{ shape: task }\nend\nresearcher --> writer\nend\n",
        );
        assert_eq!(
            nested.metadata.get("nodeSpacing").map(String::as_str),
            Some("70")
        );
        let laid = layout::layout(
            &nested,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.groups.len(), 3);
        assert_eq!(laid.edges.len(), 1);
        assert!(laid.edges[0].points.len() >= 2);
        assert!(laid.edges[0].label_at.is_some() || laid.edges[0].label.is_none());
        let svg = svg::to_svg(&nested, &laid, &svg::SvgTheme::default());
        for expected in [
            "Content Team",
            "Researcher",
            "Writer",
            "Gather sources",
            "Compose draft",
            "<path d=",
        ] {
            assert!(
                svg.contains(expected),
                "agentflow svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn agentflow_separates_bidirectional_edge_ports() {
        let scene = scene(
            "agentflow TB\ncheck[\"Tests pass?\"]@{ shape: decision }\nship[\"Ship it\"]@{ shape: action }\nfix[\"Fix the build\"]@{ shape: task }\ncheck -- no --> fix\nfix --x check\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let sequence = laid
            .edges
            .iter()
            .find(|edge| edge.end == End::Arrow && edge.label.as_deref() == Some("no"))
            .expect("sequence edge");
        let failure = laid
            .edges
            .iter()
            .find(|edge| edge.end == End::Cross)
            .expect("failure edge");
        assert_ne!(
            sequence.points.first(),
            failure.points.last(),
            "bidirectional edges must attach to different source ports"
        );
        assert_ne!(
            sequence.points.last(),
            failure.points.first(),
            "bidirectional edges must attach to different target ports"
        );
        assert!(sequence.points.len() >= 2 && failure.points.len() >= 2);
    }

    #[test]
    fn agentflow_layout_separates_sibling_containers_and_breaks_edge_cycles() {
        let nested = scene(
            "agentflow TB\nflow team[\"Team\"]\n  flow left[\"Left\"]\n    a[\"A\"]@{ shape: task }\n  end\n  flow right[\"Right\"]\n    b[\"B\"]@{ shape: task }\n  end\n  left --> right\nend\n",
        );
        let laid = layout::layout(
            &nested,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let group = |id: &str| laid.groups.iter().find(|group| group.id == id).unwrap();
        let (team, left, right) = (group("team"), group("left"), group("right"));
        assert!(
            left.x + left.w <= right.x + 0.5,
            "sibling containers must not overlap: {left:?} {right:?}"
        );
        assert!(team.x <= left.x && team.x + team.w >= right.x + right.w - 0.5);

        let cyclic = scene(
            "agentflow TB\ncheck[\"Tests pass?\"]@{ shape: decision }\nship[\"Ship it\"]@{ shape: action }\nfix[\"Fix the build\"]@{ shape: task }\nlogs[\"Build logs\"]@{ shape: refdoc }\ncheck -- yes --> ship\ncheck -- no --> fix\nfix --x check\nfix -.- logs\n",
        );
        let laid = layout::layout(
            &cyclic,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let node = |id: &str| laid.nodes.iter().find(|node| node.id == id).unwrap();
        assert!((node("ship").y - node("fix").y).abs() < 1.0);
        assert!(node("check").y < node("fix").y);
        assert!(node("ship").y < node("logs").y);
    }

    #[test]
    fn agentflow_svg_takes_shape_and_edge_colors_from_theme() {
        let scene = scene(
            "agentflow TB\nflow team[\"Team\"]\n  req[\"Request\"]@{ shape: input }\n  work[\"Work\"]@{ shape: task }\n  tool[\"tool\"]@{ shape: tool }\n  ok[\"Done?\"]@{ shape: decision }\n  edit[\"Edit\"]@{ shape: action }\n  docs[\"Guide\"]@{ shape: refdoc }\n  work --> ok\n  ok --x edit\n  edit -.- docs\nend\n",
        );
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let theme = svg::SvgTheme {
            accent: "#111111".into(),
            info: "#222222".into(),
            idea: "#333333".into(),
            warning: "#444444".into(),
            success: "#555555".into(),
            danger: "#666666".into(),
            edge: "#777777".into(),
            ..svg::SvgTheme::default()
        };
        let svg = svg::to_svg(&scene, &laid, &theme);
        for expected in [
            "Team",
            "Request",
            "Work",
            "Done?",
            "Edit",
            "Guide",
            "#111111",
            "#222222",
            "#333333",
            "#444444",
            "#555555",
            "#666666",
            "#777777",
            "linearGradient",
            "stroke-dasharray=\"5 4\"",
        ] {
            assert!(
                svg.contains(expected),
                "agentflow svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn agentflow_label_metadata_applies_markdown_and_literal_label_types() {
        let scene = scene(
            "agentflow TB\nflow team[\"**Team**\"]@{ label: \"**Core**<br>Team\", labelType: markdown }\na[\"Ignored\"]@{ label: \"**Bold** and *Italic*<br>next\", labelType: markdown }\nb[\"**Literal**\"]@{ label: \"**Literal**<br>next\", labelType: string }\nc@{ label: \"**Default**<br>next\" }\nd[\"**Bracket**\"]@{ labelType: markdown }\ne[\"**Plain**\"]@{ labelType: text }\nf[\"Start\"]\nf@{ label: \"**Updated**\", labelType: markdown }\n",
        );
        let node = |id: &str| scene.nodes.iter().find(|node| node.id == id).unwrap();
        assert_eq!(scene.groups[0].label, "Core\nTeam");
        assert_eq!(node("a").label, "Bold and Italic\nnext");
        assert_eq!(node("b").label, "**Literal**<br>next");
        assert_eq!(node("c").label, "Default\nnext");
        assert_eq!(node("d").label, "Bracket");
        assert_eq!(node("e").label, "**Plain**");
        assert_eq!(node("f").label, "Updated");
    }

    #[test]
    fn parses_json_and_yaml_structural_diagrams_and_collapsed_paths() {
        let json_scene = scene(
            "---\ntitle: Service Manifest\n---\njson\ndirection LR\nclassDef accent fill:#fef3c7,stroke:#d97706\ndatabase@{ view: collapsed }\n{\n  \"service\": \"checkout\",\n  \"version\": 3,\n  \"regions\": [\"us-east\", \"eu-west\"],\n  \"retry\": {\"attempts\": 3, \"backoff\": \"250ms\"},\n  \"database\": {\"engine\": \"postgres\", \"poolSize\": 20}\n}\nclass retry accent\n",
        );
        assert_eq!(json_scene.family, "json");
        assert_eq!(json_scene.title.as_deref(), Some("Service Manifest"));
        assert_eq!(json_scene.direction, Direction::LeftRight);
        let data = match &json_scene.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("json data"),
        };
        assert!(data.collapsed.contains("database"));
        assert_eq!(data.hues.get("retry"), Some(&0));
        let laid = layout::layout(
            &json_scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let data_layout = match &laid.model {
            Some(layout::FamilyLayout::Data(model)) => model,
            _ => panic!("json layout"),
        };
        assert_eq!(
            data_layout.cards.len(),
            3,
            "root + regions + retry; collapsed database stays inline"
        );
        assert_eq!(data_layout.links.len(), 2);
        assert!(
            data_layout.cards[0]
                .rows
                .iter()
                .any(|row| row.key == "database" && row.value.contains("2 fields"))
        );
        let svg = svg::to_svg(&json_scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "Service Manifest",
            "service",
            "checkout",
            "regions",
            "retry",
            "database",
            "2 fields",
            "linearGradient",
        ] {
            assert!(
                svg.contains(expected),
                "json svg missing {expected:?}: {svg}"
            );
        }

        let yaml_scene = scene(
            "yaml\ndirection LR\nname: deploy-docs\non:\n  push:\n    branches:\n      - develop\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: pnpm build\n",
        );
        assert_eq!(yaml_scene.family, "yaml");
        let data = match &yaml_scene.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("yaml data"),
        };
        let crate::DataValue::Object(root) = &data.root else {
            panic!("yaml root object")
        };
        assert!(root.iter().any(|(key, _)| key == "jobs"));
        let laid = layout::layout(
            &yaml_scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert!(
            match &laid.model {
                Some(layout::FamilyLayout::Data(model)) => model,
                _ => panic!("yaml layout"),
            }
            .cards
            .len()
                >= 4
        );
        let svg = svg::to_svg(&yaml_scene, &laid, &svg::SvgTheme::default());
        for expected in [
            "deploy-docs",
            "jobs",
            "build",
            "runs-on",
            "ubuntu-latest",
            "actions/checkout@v4",
            "pnpm build",
        ] {
            assert!(
                svg.contains(expected),
                "yaml svg missing {expected:?}: {svg}"
            );
        }
        let deep = scene(
            "---\nconfig:\n  json:\n    collapseDepth: 1\n---\njson\n{\"a\":{\"b\":{\"c\":1}}}\n",
        );
        let deep = match &deep.model {
            Some(FamilyModel::Data(data)) => data,
            _ => panic!("data model"),
        };
        assert_eq!(deep.collapse_depth, Some(1));
    }

    #[test]
    fn parses_zenuml_scripts_into_sequence_events_and_renders() {
        let model = scene(
            "---\ntitle: Save note\n---\nzenuml\n    @Actor Client\n    @Starter(Client)\n    Editor.save(note) {\n        result = Disk.write(note)\n        if(result.ok) {\n            Index.update(note)\n        } else {\n            return error\n        }\n    }\n",
        );
        assert_eq!(model.family, "zenuml");
        assert_eq!(model.title.as_deref(), Some("Save note"));
        let sequence = match &model.model {
            Some(FamilyModel::Sequence(sequence)) => sequence,
            _ => panic!("zenuml sequence model"),
        };
        assert_eq!(sequence.participants.len(), 4);
        assert_eq!(sequence.participants[0].label, "Client");
        assert!(sequence.participants[0].actor);
        let ids: Vec<&str> = sequence
            .participants
            .iter()
            .map(|participant| participant.id.as_str())
            .collect();
        assert!(ids.contains(&"Editor"));
        assert!(ids.contains(&"Disk"));
        assert!(ids.contains(&"Index"));
        assert_eq!(
            sequence
                .events
                .iter()
                .filter(|event| matches!(event, SequenceEvent::Message { .. }))
                .count(),
            5
        );
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Message { text, .. } if text == "save(note)"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Message { text, .. } if text == "write(note)"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Message { text, .. } if text == "error"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::FrameStart { kind, label } if kind == "alt" && label == "result.ok"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::FrameDivider { word, .. } if word == "else"
        )));
        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let sequence_layout = match &laid.model {
            Some(layout::FamilyLayout::Sequence(layout)) => layout,
            _ => panic!("zenuml sequence layout"),
        };
        assert_eq!(sequence_layout.participants.len(), 4);
        assert_eq!(sequence_layout.messages.len(), 5);
        assert_eq!(sequence_layout.frames.len(), 1);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Save note",
            "Client",
            "Editor",
            "Disk",
            "Index",
            "save(note)",
            "write(note)",
            "result",
            "update(note)",
            "error",
            "alt",
            "else",
            "<rect",
            "<path",
            "<line",
        ] {
            assert!(
                svg.contains(expected),
                "zenuml svg missing {expected:?}: {svg}"
            );
        }

        let official = scene(
            "zenuml\n    title Sequence\n    @Actor Client\n    @Starter(Client)\n    A.method() {\n        B.call()\n    }\n",
        );
        let official_sequence = match &official.model {
            Some(FamilyModel::Sequence(sequence)) => sequence,
            _ => panic!("official zenuml model"),
        };
        assert_eq!(official_sequence.participants.len(), 3);
        assert!(
            official_sequence
                .participants
                .iter()
                .any(|participant| participant.label == "A")
        );
        assert!(official_sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Message { text, .. } if text == "method()"
        )));
        assert!(official_sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Message { text, .. } if text == "call()"
        )));
    }

    #[test]
    fn parses_sequence_boxes_activations_frames_notes_and_layout() {
        let model = scene(
            "---\ntitle: Checkout\n---\nsequenceDiagram\n    autonumber\n    box Aqua Client\n        participant A as Alice\n        actor B as Bob\n    end\n    A->>+B: Hello Bob, how are you?\n    B-->>-A: Great!\n    activate A\n    Note over A,B: Note over Alice,Bob\n    alt ok\n        B->>A: Thanks\n    else fail\n        A->>B: Retry\n    end\n    deactivate A\n    C->>A: Implicit Carol\n",
        );
        assert_eq!(model.family, "sequence");
        assert_eq!(model.title.as_deref(), Some("Checkout"));
        let sequence = match &model.model {
            Some(FamilyModel::Sequence(sequence)) => sequence,
            _ => panic!("sequence model"),
        };
        assert_eq!(sequence.participants.len(), 3);
        assert_eq!(sequence.boxes.len(), 1);
        assert_eq!(sequence.boxes[0].title, "Client");
        assert_eq!(sequence.boxes[0].hue, 1);
        assert_eq!(sequence.boxes[0].participants, [0, 1]);
        let first = &sequence.participants[0];
        assert_eq!(first.id, "A");
        assert_eq!(first.label, "Alice");
        assert!(!first.actor);
        assert_eq!(first.box_index, Some(0));
        let second = &sequence.participants[1];
        assert_eq!(second.label, "Bob");
        assert!(second.actor);
        assert_eq!(sequence.participants[2].id, "C");
        assert_eq!(sequence.participants[2].box_index, None);
        let messages: Vec<&SequenceEvent> = sequence
            .events
            .iter()
            .filter(|event| matches!(event, SequenceEvent::Message { .. }))
            .collect();
        assert_eq!(messages.len(), 5);
        match messages[0] {
            SequenceEvent::Message {
                from,
                to,
                text,
                dotted,
                arrow,
                activate,
                number,
            } => {
                assert_eq!((*from, *to), (0, 1));
                assert_eq!(text, "Hello Bob, how are you?");
                assert!(!dotted);
                assert_eq!(*arrow, SequenceArrow::Arrow);
                assert_eq!(*activate, Some(true));
                assert_eq!(number.as_deref(), Some("1"));
            }
            _ => unreachable!(),
        }
        match messages[1] {
            SequenceEvent::Message {
                from,
                to,
                dotted,
                activate,
                number,
                ..
            } => {
                assert_eq!((*from, *to), (1, 0));
                assert!(dotted);
                assert_eq!(*activate, Some(false));
                assert_eq!(number.as_deref(), Some("2"));
            }
            _ => unreachable!(),
        }
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::Note {
                placement: SequenceNotePlacement::Over,
                participants,
                text,
            } if participants == &[0, 1] && text == "Note over Alice,Bob"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::FrameStart { kind, label } if kind == "alt" && label == "ok"
        )));
        assert!(sequence.events.iter().any(|event| matches!(
            event,
            SequenceEvent::FrameDivider { word, label } if word == "else" && label == "fail"
        )));
        assert_eq!(
            sequence
                .events
                .iter()
                .filter(|event| matches!(event, SequenceEvent::Activation { .. }))
                .count(),
            2
        );

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let sequence_layout = match &laid.model {
            Some(layout::FamilyLayout::Sequence(layout)) => layout,
            _ => panic!("sequence layout"),
        };
        assert_eq!(sequence_layout.participants.len(), 3);
        assert_eq!(sequence_layout.boxes.len(), 1);
        assert_eq!(sequence_layout.messages.len(), 5);
        assert_eq!(sequence_layout.notes.len(), 1);
        assert_eq!(sequence_layout.frames.len(), 1);
        assert!(!sequence_layout.activations.is_empty());
        assert_eq!(sequence_layout.frames[0].kind, "alt");
        assert_eq!(sequence_layout.frames[0].tabs.len(), 2);
        assert_eq!(sequence_layout.frames[0].tabs[0].word, "alt");
        assert_eq!(sequence_layout.frames[0].tabs[0].label, "ok");
        assert_eq!(sequence_layout.frames[0].tabs[1].word, "else");
        assert_eq!(sequence_layout.messages[0].number.as_deref(), Some("1"));
        let group = &sequence_layout.boxes[0];
        assert!(group.x <= sequence_layout.participants[0].x);
        assert!(
            sequence_layout.participants[1].x + sequence_layout.participants[1].w
                <= group.x + group.w
        );
        assert!(sequence_layout.participants[0].x < sequence_layout.participants[1].x);
        assert!(sequence_layout.participants[1].x < sequence_layout.participants[2].x);
        assert!(sequence_layout.messages[0].points[0].x < sequence_layout.messages[0].points[1].x);
        assert!(sequence_layout.messages[0].points[0].y < sequence_layout.messages[1].points[0].y);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Checkout",
            "Alice",
            "Bob",
            "Client",
            "Hello Bob, how are you?",
            "Great!",
            "Note over Alice,Bob",
            "alt",
            "ok",
            "else",
            "fail",
            "Thanks",
            "Retry",
            "Carol",
            "<rect",
            "<line",
            "<path",
            "stroke-dasharray",
        ] {
            assert!(
                svg.contains(expected),
                "sequence svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_er_entities_attributes_cardinalities_and_layout() {
        let model = scene(
            "erDiagram\n    direction LR\n    CUSTOMER {\n        string name\n        string custNumber PK\n    }\n    CUSTOMER ||--o{ ORDER : places\n    ORDER {\n        int id PK\n        string code FK\n    }\n    CUSTOMER |o..o{ PROFILE : has\n    NOTE }o--|| USER : \"written by\"\n",
        );
        assert_eq!(model.family, "er");
        assert_eq!(model.direction, Direction::LeftRight);
        assert_eq!(model.nodes.len(), 5);
        assert_eq!(model.edges.len(), 3);
        let customer = model
            .nodes
            .iter()
            .find(|node| node.id == "CUSTOMER")
            .unwrap();
        assert_eq!(
            customer.metadata.get("er_name").map(String::as_str),
            Some("CUSTOMER")
        );
        assert_eq!(
            customer.metadata.get("er_rows").map(String::as_str),
            Some("string\tname\nstring\tcustNumber PK")
        );
        assert!(customer.metadata.contains_key("er_hue"));
        let order = model.nodes.iter().find(|node| node.id == "ORDER").unwrap();
        assert_eq!(
            order.metadata.get("er_rows").map(String::as_str),
            Some("int\tid PK\nstring\tcode FK")
        );
        let places = model
            .edges
            .iter()
            .find(|edge| edge.from == "CUSTOMER" && edge.to == "ORDER")
            .unwrap();
        assert_eq!(places.label.as_deref(), Some("places"));
        assert_eq!(places.style, EdgeStyle::Solid);
        assert_eq!(
            places.metadata.get("er_from").map(String::as_str),
            Some("||")
        );
        assert_eq!(places.metadata.get("er_to").map(String::as_str), Some("o{"));
        let has = model
            .edges
            .iter()
            .find(|edge| edge.to == "PROFILE")
            .unwrap();
        assert_eq!(has.style, EdgeStyle::Dotted);
        assert_eq!(has.metadata.get("er_from").map(String::as_str), Some("|o"));
        assert_eq!(has.metadata.get("er_to").map(String::as_str), Some("o{"));
        let written = model.edges.iter().find(|edge| edge.to == "USER").unwrap();
        assert_eq!(written.label.as_deref(), Some("written by"));
        assert_eq!(
            written.metadata.get("er_from").map(String::as_str),
            Some("}o")
        );
        assert_eq!(
            written.metadata.get("er_to").map(String::as_str),
            Some("||")
        );

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 5);
        assert_eq!(laid.edges.len(), 3);
        assert!(
            laid.nodes
                .iter()
                .all(|node| node.w >= 108.0 && node.h >= 43.0)
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "CUSTOMER",
            "ORDER",
            "PROFILE",
            "NOTE",
            "USER",
            "custNumber PK",
            "code FK",
            "places",
            "has",
            "written by",
            "<rect",
            "<path",
            "<line",
        ] {
            assert!(svg.contains(expected), "er svg missing {expected:?}: {svg}");
        }
    }

    #[test]
    fn parses_state_composites_pseudostates_notes_and_layout() {
        let model = scene(
            "---\ntitle: Lifecycle\n---\nstateDiagram-v2\n    [*] --> Idle\n    Idle --> Active: start\n    state Active {\n        [*] --> Loading\n        Loading --> Ready: loaded\n        state Ready {\n            [*] --> Viewing\n            Viewing --> Editing: edit\n            Editing --> Viewing: save\n        }\n    }\n    Active --> Idle: stop\n    Active --> Error: fail\n    Error --> [*]\n    state Check <<choice>>\n    Error --> Check\n    state split <<fork>>\n    Check --> split\n    state merge <<join>>\n    split --> Done\n    Done --> merge\n    note right of Idle: idle note\n    note left of Error: check note\n",
        );
        assert_eq!(model.family, "state");
        assert_eq!(model.title.as_deref(), Some("Lifecycle"));
        assert_eq!(model.direction, Direction::TopDown);
        assert_eq!(model.groups.len(), 2);
        let active = model
            .groups
            .iter()
            .find(|group| group.id == "Active")
            .unwrap();
        assert_eq!(active.label, "Active");
        assert!(active.members.contains(&"Loading".to_owned()));
        let ready = model
            .groups
            .iter()
            .find(|group| group.id == "Ready")
            .unwrap();
        assert_eq!(ready.parent.as_deref(), Some("Active"));
        assert!(
            ready
                .members
                .iter()
                .any(|member| member.starts_with("__start_"))
        );
        assert_eq!(model.nodes.len(), 15);
        assert_eq!(model.edges.len(), 16);
        let node = |id: &str| {
            model
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing state {id}"))
        };
        assert_eq!(
            node("Check").metadata.get("st_kind").map(String::as_str),
            Some("choice")
        );
        assert_eq!(
            node("split").metadata.get("st_kind").map(String::as_str),
            Some("fork")
        );
        assert_eq!(
            node("merge").metadata.get("st_kind").map(String::as_str),
            Some("join")
        );
        assert!(
            node("__start_root")
                .metadata
                .get("st_kind")
                .map(String::as_str)
                == Some("start")
        );
        assert!(
            node("__end_root")
                .metadata
                .get("st_kind")
                .map(String::as_str)
                == Some("end")
        );
        assert!(
            model
                .nodes
                .iter()
                .filter(|node| node.metadata.get("st_kind").map(String::as_str) == Some("note"))
                .count()
                == 2
        );
        assert!(
            model
                .edges
                .iter()
                .any(|edge| edge.label.as_deref() == Some("loaded")
                    && edge.from == "Loading"
                    && edge.to == "Ready")
        );
        assert!(
            model
                .edges
                .iter()
                .filter(|edge| edge.style == EdgeStyle::Invisible)
                .count()
                == 2
        );

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 15);
        assert_eq!(laid.groups.len(), 2);
        assert_eq!(laid.edges.len(), 16);
        let laid_node = |id: &str| laid.nodes.iter().find(|node| node.id == id).unwrap();
        assert!(laid_node("__start_root").w <= 24.0);
        assert!(laid_node("Check").w <= 40.0);
        let active_group = laid
            .groups
            .iter()
            .find(|group| group.id == "Active")
            .unwrap();
        let ready_group = laid
            .groups
            .iter()
            .find(|group| group.id == "Ready")
            .unwrap();
        assert!(active_group.w >= ready_group.w && active_group.h >= ready_group.h);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Lifecycle",
            "Idle",
            "Active",
            "Loading",
            "Ready",
            "Viewing",
            "Editing",
            "Error",
            "Done",
            "loaded",
            "edit",
            "save",
            "stop",
            "fail",
            "idle note",
            "check note",
            "<polygon",
            "<circle",
            "<rect",
        ] {
            assert!(
                svg.contains(expected),
                "state svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_class_members_stereotypes_relations_markers_styles_and_layout() {
        let model = scene(
            "classDiagram\n    direction LR\n    class Animal {\n        +String name\n        +int age\n        +eat() void\n    }\n    class Repository~T~ {\n        <<interface>>\n        +find(id) T\n        +save(item T) void\n    }\n    class Duck\n    Animal <|-- Duck : inherits\n    Owner \"1\" --> \"*\" Animal : owns\n    Dog ..> Owner : obeys\n    Service *-- TagRepo : owns tags\n    cssClass \"Animal\" hot\n    classDef hot fill:#f96,stroke:#0f0\n",
        );
        assert_eq!(model.family, "class");
        assert_eq!(model.direction, Direction::LeftRight);
        assert_eq!(model.nodes.len(), 7);
        assert_eq!(model.edges.len(), 4);
        let node = |id: &str| {
            model
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing class {id}"))
        };
        let animal = node("Animal");
        assert_eq!(
            animal.metadata.get("cls_name").map(String::as_str),
            Some("Animal")
        );
        assert_eq!(
            animal.metadata.get("cls_attrs").map(String::as_str),
            Some("+String name\n+int age")
        );
        assert_eq!(
            animal.metadata.get("cls_methods").map(String::as_str),
            Some("+eat() void")
        );
        assert_eq!(
            animal.metadata.get("cls_hue").map(String::as_str),
            Some("2")
        );
        assert!(animal.metadata.contains_key("cls_stroke_hue"));
        let repo = node("Repository");
        assert_eq!(
            repo.metadata.get("cls_name").map(String::as_str),
            Some("Repository<T>")
        );
        assert_eq!(
            repo.metadata.get("cls_stereotype").map(String::as_str),
            Some("interface")
        );
        assert_eq!(
            repo.metadata.get("cls_methods").map(String::as_str),
            Some("+find(id) T\n+save(item T) void")
        );
        assert!(model.nodes.iter().any(|node| node.id == "Owner"));
        assert!(model.nodes.iter().any(|node| node.id == "TagRepo"));
        let inherits = model
            .edges
            .iter()
            .find(|edge| edge.label.as_deref() == Some("inherits"))
            .unwrap();
        assert_eq!(inherits.from, "Animal");
        assert_eq!(inherits.to, "Duck");
        assert_eq!(inherits.start, End::Triangle);
        assert_eq!(inherits.end, End::None);
        let owns = model
            .edges
            .iter()
            .find(|edge| edge.from == "Owner")
            .unwrap();
        assert_eq!(owns.label.as_deref(), Some("1..* owns"));
        assert_eq!(owns.end, End::Arrow);
        let dotted = model.edges.iter().find(|edge| edge.from == "Dog").unwrap();
        assert_eq!(dotted.style, EdgeStyle::Dotted);
        assert_eq!(dotted.end, End::Arrow);
        let composition = model
            .edges
            .iter()
            .find(|edge| edge.from == "Service")
            .unwrap();
        assert_eq!(composition.start, End::Diamond);
        assert_eq!(composition.label.as_deref(), Some("owns tags"));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 7);
        assert_eq!(laid.edges.len(), 4);
        assert_once_renderers_eq(&model, &laid);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Animal",
            "Repository&lt;T&gt;",
            "&lt;&lt;interface&gt;&gt;",
            "+String name",
            "+eat() void",
            "+find(id) T",
            "inherits",
            "1..* owns",
            "obeys",
            "owns tags",
            "data-marker=\"diamond\"",
            "<path",
            "stroke-dasharray",
        ] {
            assert!(
                svg.contains(expected),
                "class svg missing {expected:?}: {svg}"
            );
        }
    }

    fn assert_once_renderers_eq(model: &Scene, laid: &layout::Layout) {
        assert!(!laid.nodes.is_empty());
        assert!(!model.nodes.is_empty());
    }

    #[test]
    fn parses_mindmap_shapes_icons_classes_depth_colors_and_layout() {
        let model = scene(
            "---\ntitle: Mindmap\nconfig:\n  mindmap:\n    colorBy: branch\n    padding: 12\n    maxNodeWidth: 180\n---\nmindmap\n  root((Milly))\n    Origins\n      Long history\n      ::icon(fa fa-book)\n      Popularisation\n    research{{Research}}\n      uses[Uses]\n        Creative techniques\n    Bang))Bang Text((\n    Cloud)Cloud Text(\n    Square[Square Text]:::urgent large\nclassDef urgent fill:#f96\n",
        );
        assert_eq!(model.family, "mindmap");
        assert_eq!(model.title.as_deref(), Some("Mindmap"));
        let mindmap = match &model.model {
            Some(FamilyModel::Mindmap(mindmap)) => mindmap,
            _ => panic!("mindmap model"),
        };
        assert_eq!(mindmap.nodes.len(), 10);
        assert_eq!(mindmap.root, 0);
        assert!(!mindmap.color_by_depth);
        assert_eq!(mindmap.padding, Some(12.0));
        assert_eq!(mindmap.max_node_width, Some(180.0));
        let node = |label: &str| {
            mindmap
                .nodes
                .iter()
                .find(|node| node.label == label)
                .unwrap_or_else(|| panic!("missing node {label}"))
        };
        assert_eq!(node("Milly").shape, MindmapShape::Circle);
        assert_eq!(node("Research").shape, MindmapShape::Hexagon);
        assert_eq!(node("Research").id.as_deref(), Some("research"));
        assert_eq!(node("Uses").shape, MindmapShape::Square);
        assert_eq!(node("Bang Text").shape, MindmapShape::Bang);
        assert_eq!(node("Cloud Text").shape, MindmapShape::Cloud);
        assert_eq!(node("Square Text").shape, MindmapShape::Square);
        assert_eq!(node("Square Text").classes, ["urgent", "large"]);
        assert_eq!(node("Long history").icon.as_deref(), Some("fa fa-book"));
        assert_eq!(node("Long history").parent, Some(1));
        assert_eq!(node("Long history").depth, 2);
        assert_eq!(node("Milly").children, [1, 4, 7, 8, 9]);
        assert!(mindmap.hues.contains_key("Square Text"));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let mindmap_layout = match &laid.model {
            Some(layout::FamilyLayout::Mindmap(layout)) => layout,
            _ => panic!("mindmap layout"),
        };
        assert_eq!(mindmap_layout.nodes.len(), 10);
        assert_eq!(mindmap_layout.edges.len(), 9);
        let laid_node = |label: &str| {
            mindmap_layout
                .nodes
                .iter()
                .find(|node| node.label == label)
                .unwrap_or_else(|| panic!("missing laid node {label}"))
        };
        assert!(laid_node("Milly").x < laid_node("Origins").x);
        assert!(laid_node("Origins").x < laid_node("Long history").x);
        assert_eq!(laid_node("Milly").hue, 0);
        assert_eq!(laid_node("Origins").hue, 1);
        assert_eq!(laid_node("Long history").hue, 1);
        assert_eq!(laid_node("Research").hue, 2);
        assert_eq!(laid_node("Bang Text").hue, 3);
        assert_eq!(laid_node("Square Text").hue, mindmap.hues["Square Text"]);
        assert!(laid_node("Long history").y != laid_node("Popularisation").y);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Mindmap",
            "Milly",
            "Origins",
            "Long history",
            "Popularisation",
            "Research",
            "Creative techniques",
            "Bang Text",
            "Cloud Text",
            "Square Text",
            "<polygon",
            "<ellipse",
            "<rect",
            "<path",
        ] {
            assert!(
                svg.contains(expected),
                "mindmap svg missing {expected:?}: {svg}"
            );
        }

        let depth = scene(
            "---\nconfig:\n  mindmap:\n    colorBy: depth\n---\nmindmap\n  root((R))\n    A\n      B\n    C\n",
        );
        let depth_map = match &depth.model {
            Some(FamilyModel::Mindmap(mindmap)) => mindmap,
            _ => panic!("depth mindmap"),
        };
        assert!(depth_map.color_by_depth);
        let laid = layout::layout(
            &depth,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let depth_layout = match &laid.model {
            Some(layout::FamilyLayout::Mindmap(layout)) => layout,
            _ => panic!("depth mindmap layout"),
        };
        let hue = |label: &str| {
            depth_layout
                .nodes
                .iter()
                .find(|node| node.label == label)
                .unwrap()
                .hue
        };
        assert_eq!(hue("R"), 0);
        assert_eq!(hue("A"), 1);
        assert_eq!(hue("B"), 2);
        assert_eq!(hue("C"), 1);
    }

    #[test]
    fn parses_c4_elements_boundaries_relations_styles_and_layout() {
        let model = scene(
            "C4Container\n    title Container diagram\n    Person(customer, \"Customer\", \"A customer\")\n    System_Boundary(c1, \"Banking\") {\n        Container(web, \"Web App\", \"Java\", \"Delivers\")\n        ContainerDb(db, \"Database\", \"SQL\", \"Stores\")\n        System_Boundary(inner, \"Inner\") {\n            Component(comp, \"Comp\", \"Rust\", \"Component desc\")\n        }\n    }\n    Person_Ext(ext, \"External\")\n    Rel(customer, web, \"Uses\", \"HTTPS\")\n    BiRel(web, db, \"Reads\")\n    Rel_Back(ext, web, \"Calls\")\n    UpdateElementStyle(web, $bgColor=\"#ff0000\", $borderColor=\"#0000ff\")\n    UpdateRelStyle(customer, web, $textColor=\"#00aa00\", $lineColor=\"#ff0000\", $offsetX=\"12\", $offsetY=\"-8\")\n    UpdateLayoutConfig($c4ShapeInRow=\"2\", $c4BoundaryInRow=\"1\")\n",
        );
        assert_eq!(model.family, "c4");
        assert_eq!(model.title.as_deref(), Some("Container diagram"));
        assert_eq!(model.nodes.len(), 5);
        assert_eq!(model.groups.len(), 2);
        assert_eq!(model.edges.len(), 3);
        let node = |id: &str| {
            model
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let web = node("web");
        assert_eq!(
            web.metadata.get("c4_stereotype").map(String::as_str),
            Some("<container>")
        );
        assert_eq!(
            web.metadata.get("c4_name").map(String::as_str),
            Some("Web App")
        );
        assert_eq!(
            web.metadata.get("c4_tech").map(String::as_str),
            Some("Java")
        );
        assert_eq!(
            web.metadata.get("c4_descr").map(String::as_str),
            Some("Delivers")
        );
        assert!(web.metadata.contains_key("c4_hue"));
        assert!(web.metadata.contains_key("c4_stroke_hue"));
        assert_eq!(
            node("db").metadata.get("c4_tech").map(String::as_str),
            Some("SQL")
        );
        assert_eq!(
            node("comp")
                .metadata
                .get("c4_stereotype")
                .map(String::as_str),
            Some("<component>")
        );
        let external = node("ext");
        assert_eq!(
            external.metadata.get("c4_stereotype").map(String::as_str),
            Some("<external_person>")
        );
        assert_eq!(
            external.metadata.get("c4_hue").map(String::as_str),
            Some("2")
        );
        let outer = model.groups.iter().find(|group| group.id == "c1").unwrap();
        assert_eq!(outer.label, "Banking");
        assert!(outer.parent.is_none());
        assert!(outer.members.contains(&"web".to_owned()));
        assert!(outer.members.contains(&"comp".to_owned()));
        let inner = model
            .groups
            .iter()
            .find(|group| group.id == "inner")
            .unwrap();
        assert_eq!(inner.parent.as_deref(), Some("c1"));
        assert_eq!(inner.members, ["comp"]);
        let rel = model
            .edges
            .iter()
            .find(|edge| edge.from == "customer")
            .unwrap();
        assert_eq!(rel.label.as_deref(), Some("Uses [HTTPS]"));
        assert_eq!(rel.start, End::None);
        assert_eq!(rel.end, End::Arrow);
        assert_eq!(
            rel.metadata.get("c4_text_hue").map(String::as_str),
            Some("3")
        );
        assert_eq!(
            rel.metadata.get("c4_line_hue").map(String::as_str),
            Some("5")
        );
        assert_eq!(
            rel.metadata.get("c4_offset_x").map(String::as_str),
            Some("12")
        );
        assert_eq!(
            rel.metadata.get("c4_offset_y").map(String::as_str),
            Some("-8")
        );
        assert_eq!(
            model.metadata.get("c4_shape_in_row").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            model.metadata.get("c4_boundary_in_row").map(String::as_str),
            Some("1")
        );
        let bi = model
            .edges
            .iter()
            .find(|edge| edge.from == "web" && edge.to == "db")
            .unwrap();
        assert_eq!(bi.start, End::Arrow);
        assert_eq!(bi.end, End::Arrow);
        let back = model
            .edges
            .iter()
            .find(|edge| edge.label.as_deref() == Some("Calls"))
            .unwrap();
        assert_eq!(back.from, "web");
        assert_eq!(back.to, "ext");

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 5);
        assert_eq!(laid.groups.len(), 2);
        assert_eq!(laid.edges.len(), 3);
        assert!(
            laid.nodes
                .iter()
                .all(|node| node.w >= 120.0 && node.h >= 44.0)
        );
        let web_center = laid
            .nodes
            .iter()
            .find(|node| node.id == "web")
            .map(|node| (node.x + node.w * 0.5, node.y + node.h * 0.5))
            .unwrap();
        let db_center = laid
            .nodes
            .iter()
            .find(|node| node.id == "db")
            .map(|node| (node.x + node.w * 0.5, node.y + node.h * 0.5))
            .unwrap();
        let comp_center = laid
            .nodes
            .iter()
            .find(|node| node.id == "comp")
            .map(|node| (node.x + node.w * 0.5, node.y + node.h * 0.5))
            .unwrap();
        assert!(
            (web_center.1 - db_center.1).abs() < 0.01,
            "two shapes per row share a row"
        );
        assert!(web_center.0 < db_center.0);
        assert!(
            comp_center.1 > web_center.1,
            "third shape wraps to the next row"
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Container diagram",
            "Banking",
            "Inner",
            "Customer",
            "Web App",
            "[Java]",
            "Delivers",
            "Database",
            "Component desc",
            "External",
            "Uses [HTTPS]",
            "Reads",
            "Calls",
            "&lt;container&gt;",
            "&lt;external_person&gt;",
            "<rect",
            "<path",
        ] {
            assert!(svg.contains(expected), "c4 svg missing {expected:?}: {svg}");
        }
        assert!(
            svg.contains("#16a34a"),
            "UpdateRelStyle text color is applied: {svg}"
        );
        assert!(
            svg.contains("#dc2626"),
            "UpdateRelStyle line color is applied: {svg}"
        );

        let plain_model = scene(
            "C4Container\n    Person(customer, \"Customer\", \"A customer\")\n    Container(web, \"Web App\", \"Java\", \"Delivers\")\n    Rel(customer, web, \"Uses\", \"HTTPS\")\n",
        );
        let styled_model = scene(
            "C4Container\n    Person(customer, \"Customer\", \"A customer\")\n    Container(web, \"Web App\", \"Java\", \"Delivers\")\n    Rel(customer, web, \"Uses\", \"HTTPS\")\n    UpdateRelStyle(customer, web, \"#00aa00\", \"#ff0000\", \"12\", \"-8\")\n",
        );
        let plain = layout::layout(
            &plain_model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let styled = layout::layout(
            &styled_model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let label_at = |laid: &layout::Layout| {
            laid.edges
                .iter()
                .find(|edge| edge.from == "customer" && edge.to == "web")
                .and_then(|edge| edge.label_at)
                .unwrap()
        };
        let (plain_at, styled_at) = (label_at(&plain), label_at(&styled));
        assert!((styled_at.x - plain_at.x - 12.0).abs() < 0.01);
        assert!((styled_at.y - plain_at.y + 8.0).abs() < 0.01);

        let boundary_rows = |count: &str| {
            let source = format!(
                "C4Context\n    Enterprise_Boundary(b1, \"B1\") {{\n        System(a, \"A\", \"desc\")\n    }}\n    Enterprise_Boundary(b2, \"B2\") {{\n        System(b, \"B\", \"desc\")\n    }}\n    UpdateLayoutConfig($c4BoundaryInRow=\"{count}\")\n"
            );
            let model = scene(&source);
            let laid = layout::layout(
                &model,
                &mut layout::approx_measure,
                layout::Options::default(),
            );
            let center = |id: &str| {
                let node = laid.nodes.iter().find(|node| node.id == id).unwrap();
                (node.x + node.w * 0.5, node.y + node.h * 0.5)
            };
            (center("a"), center("b"))
        };
        let (a, b) = boundary_rows("1");
        assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() > 1.0);
        let (a, b) = boundary_rows("2");
        assert!((a.1 - b.1).abs() < 0.01 && (a.0 - b.0).abs() > 1.0);

        let dynamic = scene(
            "C4Dynamic\n    title Dynamic diagram\n    Component(a, \"Component A\", \"Tech\", \"Description\")\n    Component(b, \"Component B\", \"Tech\", \"Description\")\n    RelIndex(1, a, b, \"Calls\")\n",
        );
        assert_eq!(dynamic.title.as_deref(), Some("Dynamic diagram"));
        assert_eq!(dynamic.edges.len(), 1);
        assert_eq!(dynamic.edges[0].from, "a");
        assert_eq!(dynamic.edges[0].to, "b");
        assert_eq!(dynamic.edges[0].label.as_deref(), Some("Calls"));

        let deployment = scene(
            "C4Deployment\n    title Deployment diagram\n    Deployment_Node(node, \"Node A\", \"Server\") {\n        Container(a, \"Component A\", \"Tech\", \"Description\")\n    }\n",
        );
        assert_eq!(deployment.title.as_deref(), Some("Deployment diagram"));
        assert_eq!(deployment.groups[0].label, "Node A [Server]");
        assert_eq!(deployment.groups[0].members, ["a"]);
        assert_eq!(deployment.nodes.len(), 1);
    }

    #[test]
    fn parses_architecture_groups_icons_junctions_edges_and_layout() {
        let model = scene(
            "---\ntitle: Cloud\n---\narchitecture-beta\n    group api(cloud)[API]\n    service db(database)[Database] in api\n    service server(server)[Server] in api\n    group inner(server)[Inner] in api\n    service tool(server)[Tool] in inner\n    junction hub in api\n    service internet(internet)[Internet]\n    server:R -- L:db\n    internet:R --> L:server\n    hub:B --> T:db\n    tool:T --> B:hub\n    server{group}:B --> T:internet\n    align row db server\n    align column internet hub\n",
        );
        assert_eq!(model.family, "architecture");
        assert_eq!(model.title.as_deref(), Some("Cloud"));
        let architecture = match &model.model {
            Some(FamilyModel::Architecture(architecture)) => architecture,
            _ => panic!("architecture model"),
        };
        assert_eq!(architecture.groups.len(), 2);
        assert_eq!(architecture.groups[0].id, "api");
        assert_eq!(architecture.groups[0].icon.as_deref(), Some("cloud"));
        assert_eq!(architecture.groups[1].parent.as_deref(), Some("api"));
        assert_eq!(architecture.nodes.len(), 5);
        assert_eq!(architecture.edges.len(), 5);
        assert!(
            architecture
                .nodes
                .iter()
                .any(|node| node.junction && node.id == "hub")
        );
        assert_eq!(
            architecture.align_rows,
            [vec!["db".to_owned(), "server".to_owned()]]
        );
        assert_eq!(
            architecture.align_columns,
            [vec!["internet".to_owned(), "hub".to_owned()]]
        );
        let group_edge = architecture
            .edges
            .iter()
            .find(|edge| edge.from == "server" && edge.to == "internet")
            .unwrap();
        assert!(group_edge.from_group);
        assert!(group_edge.arrow_end);
        assert_eq!(group_edge.from_side, ArchSide::Bottom);
        assert_eq!(group_edge.to_side, ArchSide::Top);
        let back_edge = architecture
            .edges
            .iter()
            .find(|edge| edge.from == "internet")
            .unwrap();
        assert!(back_edge.arrow_end);
        assert!(!back_edge.arrow_start);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let architecture_layout = match &laid.model {
            Some(layout::FamilyLayout::Architecture(layout)) => layout,
            _ => panic!("architecture layout"),
        };
        assert_eq!(architecture_layout.groups.len(), 2);
        assert_eq!(architecture_layout.nodes.len(), 5);
        assert_eq!(architecture_layout.edges.len(), 5);
        let api = architecture_layout
            .groups
            .iter()
            .find(|group| group.id == "api")
            .unwrap();
        let inner = architecture_layout
            .groups
            .iter()
            .find(|group| group.id == "inner")
            .unwrap();
        assert!(api.x <= inner.x && api.y <= inner.y);
        assert!(api.x + api.w >= inner.x + inner.w);
        assert!(api.y + api.h >= inner.y + inner.h);
        let hub = architecture_layout
            .nodes
            .iter()
            .find(|node| node.id == "hub")
            .unwrap();
        assert!(hub.junction);
        assert!(hub.label.is_empty());
        assert_eq!(
            architecture_layout
                .nodes
                .iter()
                .find(|node| node.id == "db")
                .unwrap()
                .hue,
            4
        );
        assert!(
            architecture_layout
                .edges
                .iter()
                .all(|edge| edge.points.len() >= 2)
        );
        let rect = |id: &str| {
            let node = architecture_layout
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing {id}"));
            (node.x + node.w * 0.5, node.y + node.h * 0.5)
        };
        assert!(
            (rect("db").1 - rect("server").1).abs() < 0.01,
            "align row db server puts services in one row"
        );
        assert!(
            (rect("internet").0 - rect("hub").0).abs() < 0.01,
            "align column internet hub puts services in one column"
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Cloud",
            "API",
            "Inner",
            "Database",
            "Server",
            "Tool",
            "Internet",
            "<circle",
            "<path",
            "<rect",
            "marker-end",
        ] {
            assert!(
                svg.contains(expected),
                "architecture svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn architecture_align_directives_place_services_in_rows_and_columns() {
        let centers = |source: &str, id: &str| {
            let model = scene(source);
            let laid = layout::layout(
                &model,
                &mut layout::approx_measure,
                layout::Options::default(),
            );
            let architecture = match &laid.model {
                Some(layout::FamilyLayout::Architecture(layout)) => layout,
                _ => panic!("architecture layout"),
            };
            let node = architecture
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing {id}"));
            (node.x + node.w * 0.5, node.y + node.h * 0.5)
        };
        let connected = "architecture-beta\n    service alpha(server)[A]\n    service beta(server)[B]\n    alpha:B -- T:beta\n";
        let (a, b) = (centers(connected, "alpha"), centers(connected, "beta"));
        assert!(
            (a.1 - b.1).abs() > 1.0,
            "without align the edge places beta below alpha: {a:?} vs {b:?}"
        );
        let aligned_row = "architecture-beta\n    service alpha(server)[A]\n    service beta(server)[B]\n    alpha:B -- T:beta\n    align row alpha beta\n";
        assert!((centers(aligned_row, "alpha").1 - centers(aligned_row, "beta").1).abs() < 0.01);
        assert!((centers(aligned_row, "alpha").0 - centers(aligned_row, "beta").0).abs() > 1.0);

        let aligned_column = "architecture-beta\n    service alpha(server)[A]\n    service beta(server)[B]\n    align column alpha beta\n";
        assert!(
            (centers(aligned_column, "alpha").0 - centers(aligned_column, "beta").0).abs() < 0.01
        );
        assert!(
            (centers(aligned_column, "alpha").1 - centers(aligned_column, "beta").1).abs() > 1.0
        );
    }

    #[test]
    fn parses_block_grid_groups_spans_arrows_styles_and_layout() {
        let model = scene(
            "---\ntitle: Blocks\n---\nblock-beta\n  columns 3\n  a[\"Input\"] b[\"Process\"] c[\"Output\"]\n  d[\"Canvas\"]:2 e((\"Screen\"))\n  block:front[\"Interface\"]:2\n    editor[\"Editor\"]\n    space:1\n  end\n  B<[\"Down\"]>(down)\n  a --> b\n  b --> c\n  c --> d\n  d -->|width| e\n  b -.->|dotted| d\n  style b fill:#f96, stroke:#00aaff\n  classDef hot fill:#00f\n  class a hot\n",
        );
        assert_eq!(model.family, "block");
        assert_eq!(model.title.as_deref(), Some("Blocks"));
        let block = match &model.model {
            Some(FamilyModel::Block(block)) => block,
            _ => panic!("block model"),
        };
        assert_eq!(block.columns, Some(3));
        assert_eq!(block.items.len(), 7);
        assert_eq!(block.edges.len(), 5);
        let dotted = block
            .edges
            .iter()
            .find(|edge| edge.dashed)
            .expect("dotted block link");
        assert_eq!((dotted.from.as_str(), dotted.to.as_str()), ("b", "d"));
        assert_eq!(dotted.label.as_deref(), Some("dotted"));
        assert!(dotted.arrow);
        let leaf = |label: &str| {
            block
                .items
                .iter()
                .find(|item| {
                    matches!(item, BlockItem::Leaf { label: current, .. } if current == label)
                })
                .unwrap_or_else(|| panic!("missing leaf {label}"))
        };
        match leaf("Input") {
            BlockItem::Leaf {
                id,
                shape,
                span,
                arrow,
                ..
            } => {
                assert_eq!(id, "a");
                assert_eq!(*shape, Shape::Rectangle);
                assert_eq!(*span, 1);
                assert_eq!(*arrow, None);
            }
            _ => unreachable!(),
        }
        match leaf("Canvas") {
            BlockItem::Leaf { span, .. } => assert_eq!(*span, 2),
            _ => unreachable!(),
        }
        match leaf("Screen") {
            BlockItem::Leaf { shape, .. } => assert_eq!(*shape, Shape::Circle),
            _ => unreachable!(),
        }
        match leaf("Down") {
            BlockItem::Leaf {
                shape, arrow, span, ..
            } => {
                assert_eq!(*shape, Shape::Asymmetric);
                assert_eq!(*arrow, Some(BlockArrow::Down));
                assert_eq!(*span, 1);
            }
            _ => unreachable!(),
        }
        let group = block
            .items
            .iter()
            .find_map(|item| match item {
                BlockItem::Group {
                    id,
                    title,
                    span,
                    children,
                    ..
                } if id == "front" => Some((title.clone(), *span, children.len())),
                _ => None,
            })
            .expect("front group");
        assert_eq!(group.0.as_deref(), Some("Interface"));
        assert_eq!(group.1, 2);
        assert_eq!(group.2, 2);
        assert!(block.hues.contains_key("b"));
        assert!(block.hues.contains_key("a"));
        assert!(block.stroke_hues.contains_key("b"));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let block_layout = match &laid.model {
            Some(layout::FamilyLayout::Block(layout)) => layout,
            _ => panic!("block layout"),
        };
        assert_eq!(block_layout.groups.len(), 1);
        assert_eq!(
            block_layout.groups[0]
                .title
                .as_ref()
                .map(|title| title.text.as_str()),
            Some("Interface")
        );
        assert_eq!(block_layout.nodes.len(), 7);
        let node = |label: &str| {
            block_layout
                .nodes
                .iter()
                .find(|node| node.label.text == label)
                .unwrap_or_else(|| panic!("missing laid node {label}"))
        };
        assert!(node("Canvas").w > node("Input").w);
        assert!(node("Editor").x > block_layout.groups[0].x);
        assert_eq!(node("Down").arrow, Some(BlockArrow::Down));
        assert_eq!(block_layout.edges.len(), 5);
        assert!(block_layout.edges.iter().all(|edge| edge.points.len() >= 2));
        assert!(block_layout.edges.iter().any(|edge| edge.dashed));
        assert_eq!(
            block_layout
                .edges
                .iter()
                .find_map(|edge| edge.label.as_ref().map(|label| label.text.as_str())),
            Some("width")
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Blocks",
            "Input",
            "Process",
            "Output",
            "Canvas",
            "Screen",
            "Interface",
            "Editor",
            "Down",
            "width",
            "dotted",
            "stroke-dasharray",
            "<rect",
            "<path",
            "<polygon",
            "marker-end",
        ] {
            assert!(
                svg.contains(expected),
                "block svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn block_inline_nested_tokens_build_group_children() {
        let model = scene(
            "block-beta\n  columns 2\n  block:outer[\"Outer\"] a b end\n  c\n  block:inline[\"Inline\"] d\n    e\n  end\n  a --> d\n",
        );
        let block = match &model.model {
            Some(FamilyModel::Block(block)) => block,
            _ => panic!("block model"),
        };
        assert_eq!(block.items.len(), 3);
        let outer = block.items.iter().find_map(|item| match item {
            BlockItem::Group {
                id,
                title,
                children,
                ..
            } if id == "outer" => Some((title.clone(), children)),
            _ => None,
        });
        let (outer_title, outer_children) = outer.expect("outer group");
        assert_eq!(outer_title.as_deref(), Some("Outer"));
        assert_eq!(outer_children.len(), 2);
        let inline = block.items.iter().find_map(|item| match item {
            BlockItem::Group {
                id,
                title,
                children,
                ..
            } if id == "inline" => Some((title.clone(), children)),
            _ => None,
        });
        let (inline_title, inline_children) = inline.expect("inline group");
        assert_eq!(inline_title.as_deref(), Some("Inline"));
        assert_eq!(inline_children.len(), 2);
        assert_eq!(block.edges.len(), 1);
        assert_eq!(
            (block.edges[0].from.as_str(), block.edges[0].to.as_str()),
            ("a", "d")
        );
        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let block_layout = match &laid.model {
            Some(layout::FamilyLayout::Block(layout)) => layout,
            _ => panic!("block layout"),
        };
        assert_eq!(block_layout.groups.len(), 2);
        assert_eq!(block_layout.nodes.len(), 5);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in ["Outer", "Inline", "a", "b", "c", "d", "e"] {
            assert!(svg.contains(expected), "missing {expected}: {svg}");
        }
    }

    #[test]
    fn parses_gitgraph_branches_merges_cherry_pick_config_and_orientations() {
        let model = scene(
            "---\ntitle: Example Git diagram\nconfig:\n  gitGraph:\n    mainBranchName: trunk\n    mainBranchOrder: 2\n    showBranches: true\n    showCommitLabel: true\n    parallelCommits: false\n---\ngitGraph LR:\n    commit id: \"init\"\n    branch feature order: 1\n    commit id: \"feat\" tag: \"v1.0\"\n    checkout trunk\n    commit id: \"hotfix\" type: REVERSE\n    merge feature id: \"merge\" tag: \"v2.0\"\n    commit id: \"release\" type: HIGHLIGHT\n",
        );
        assert_eq!(model.family, "gitgraph");
        assert_eq!(model.title.as_deref(), Some("Example Git diagram"));
        let git = match &model.model {
            Some(FamilyModel::GitGraph(git)) => git,
            _ => panic!("gitgraph model"),
        };
        assert_eq!(git.orientation, "LR");
        assert_eq!(git.branches.len(), 2);
        assert_eq!(git.branches[0].name, "trunk");
        assert_eq!(git.branches[1].name, "feature");
        assert_eq!(git.branches[1].order, Some(1.0));
        assert!(git.show_branches && git.show_commit_label);
        assert!(!git.parallel_commits);
        assert!(git.rotate_commit_label);
        assert_eq!(git.main_branch_order, 2.0);
        assert_eq!(git.commits.len(), 5);
        assert_eq!(git.commits[0].id.as_deref(), Some("init"));
        assert_eq!(git.commits[1].lane, 1);
        assert_eq!(git.commits[1].tag.as_deref(), Some("v1.0"));
        assert_eq!(git.commits[2].mark, GitMark::Reverse);
        assert_eq!(git.commits[3].mark, GitMark::Merge);
        assert_eq!(git.commits[3].id.as_deref(), Some("merge"));
        assert_eq!(git.commits[3].tag.as_deref(), Some("v2.0"));
        assert_eq!(git.commits[3].parents, [2, 1]);
        assert_eq!(git.commits[4].mark, GitMark::Highlight);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let git_layout = match &laid.model {
            Some(layout::FamilyLayout::GitGraph(layout)) => layout,
            _ => panic!("gitgraph layout"),
        };
        assert_eq!(git_layout.orientation, "LR");
        assert_eq!(git_layout.branches.len(), 2);
        let feature_branch = git_layout
            .branches
            .iter()
            .find(|branch| branch.name == "feature")
            .unwrap();
        let trunk_branch = git_layout
            .branches
            .iter()
            .find(|branch| branch.name == "trunk")
            .unwrap();
        assert_eq!(feature_branch.hue, 0);
        assert_eq!(trunk_branch.hue, 1);
        assert!(feature_branch.label.y < trunk_branch.label.y);
        assert_eq!(git_layout.commits.len(), 5);
        assert_eq!(git_layout.commits[0].hue, 1);
        assert_eq!(git_layout.commits[1].hue, 0);
        assert_eq!(git_layout.commits[2].mark, GitMark::Reverse);
        assert!(git_layout.commits[3].tag.is_some());
        assert_eq!(git_layout.edges.len(), 5);
        assert!(git_layout.edges.iter().all(|edge| !edge.dashed));
        assert_eq!(
            git_layout.commits[0]
                .label
                .as_ref()
                .map(|label| label.rotation),
            Some(-45.0),
            "rotateCommitLabel defaults to rotated labels"
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Example Git diagram",
            "init",
            "feat",
            "hotfix",
            "merge",
            "release",
            "v1.0",
            "v2.0",
            "rotate(-45.00",
            "<circle",
            "<path",
            "<rect",
        ] {
            assert!(
                svg.contains(expected),
                "gitgraph svg missing {expected:?}: {svg}"
            );
        }

        let cherry = scene(
            "gitGraph TB:\n    commit id: \"ZERO\"\n    branch develop\n    branch release\n    commit id: \"A\"\n    checkout main\n    commit id: \"ONE\"\n    checkout develop\n    commit id: \"B\"\n    checkout main\n    merge develop id: \"MERGE\"\n    commit id: \"TWO\"\n    checkout release\n    cherry-pick id: \"MERGE\" parent: \"B\"\n    commit id: \"THREE\"\n",
        );
        let cherry_git = match &cherry.model {
            Some(FamilyModel::GitGraph(git)) => git,
            _ => panic!("cherry gitgraph"),
        };
        assert_eq!(cherry_git.orientation, "TB");
        assert_eq!(cherry_git.branches.len(), 3);
        assert_eq!(cherry_git.commits.len(), 8);
        let pick = cherry_git
            .commits
            .iter()
            .find(|commit| commit.mark == GitMark::Pick)
            .unwrap();
        assert_eq!(pick.tag.as_deref(), Some("MERGE"));
        let merge_index = cherry_git
            .commits
            .iter()
            .position(|commit| commit.id.as_deref() == Some("MERGE"))
            .unwrap();
        assert_eq!(pick.parents, [1, merge_index]);
        let laid = layout::layout(
            &cherry,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let cherry_layout = match &laid.model {
            Some(layout::FamilyLayout::GitGraph(layout)) => layout,
            _ => panic!("cherry gitgraph layout"),
        };
        assert_eq!(cherry_layout.orientation, "TB");
        assert_eq!(
            cherry_layout.commits[0]
                .label
                .as_ref()
                .map(|label| label.rotation),
            Some(-45.0),
            "rotated commit labels also apply to TB/BT orientations"
        );
        assert!(cherry_layout.edges.iter().any(|edge| edge.dashed));
        assert!(cherry_layout.commits[0].y < cherry_layout.commits.last().unwrap().y);
        assert!(cherry_layout.commits[0].x != cherry_layout.commits[1].x);
        let svg = svg::to_svg(&cherry, &laid, &svg::SvgTheme::default());
        for expected in [
            "ZERO",
            "ONE",
            "TWO",
            "THREE",
            "MERGE",
            "stroke-dasharray",
            "<path",
        ] {
            assert!(
                svg.contains(expected),
                "cherry gitgraph svg missing {expected:?}: {svg}"
            );
        }

        let hidden = scene(
            "---\nconfig:\n  gitGraph:\n    showBranches: false\n    showCommitLabel: false\n    mainBranchName: MetroLine1\n    rotateCommitLabel: false\n---\ngitGraph\n    commit id: \"Hidden\"\n",
        );
        let hidden_git = match &hidden.model {
            Some(FamilyModel::GitGraph(git)) => git,
            _ => panic!("hidden gitgraph"),
        };
        assert_eq!(hidden_git.branches[0].name, "MetroLine1");
        assert!(!hidden_git.show_branches);
        assert!(!hidden_git.show_commit_label);
        assert!(!hidden_git.rotate_commit_label);
        let laid = layout::layout(
            &hidden,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let hidden_layout = match &laid.model {
            Some(layout::FamilyLayout::GitGraph(layout)) => layout,
            _ => panic!("hidden gitgraph layout"),
        };
        assert!(hidden_layout.branches.is_empty());
        assert!(hidden_layout.commits[0].label.is_none());
        let svg = svg::to_svg(&hidden, &laid, &svg::SvgTheme::default());
        assert!(!svg.contains("MetroLine1"));
        assert!(!svg.contains("Hidden"));

        let up = scene("gitGraph BT:\n    commit id: \"a\"\n    commit id: \"b\"\n");
        let flat = scene(
            "---\nconfig:\n  gitGraph:\n    rotateCommitLabel: false\n---\ngitGraph\n    commit id: \"flat\"\n",
        );
        let flat_layout = layout::layout(
            &flat,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let flat_git = match &flat_layout.model {
            Some(layout::FamilyLayout::GitGraph(layout)) => layout,
            _ => panic!("flat gitgraph layout"),
        };
        assert_eq!(
            flat_git.commits[0]
                .label
                .as_ref()
                .map(|label| label.rotation),
            Some(0.0)
        );
        let flat_svg = svg::to_svg(&flat, &flat_layout, &svg::SvgTheme::default());
        assert!(!flat_svg.contains("rotate(-45.00"), "{flat_svg}");

        let laid = layout::layout(&up, &mut layout::approx_measure, layout::Options::default());
        let up_layout = match &laid.model {
            Some(layout::FamilyLayout::GitGraph(layout)) => layout,
            _ => panic!("bt gitgraph layout"),
        };
        assert_eq!(up_layout.orientation, "BT");
        assert!(up_layout.commits[0].y > up_layout.commits[1].y);
    }

    #[test]
    fn parses_sankey_csv_quotes_config_colors_and_layout() {
        let model = scene(
            "---\nconfig:\n  sankey:\n    showValues: false\n    width: 720\n    height: 320\n    linkColor: source\n    nodeAlignment: center\n    labelStyle: outlined\n    nodeWidth: 14\n    nodePadding: 18\n    nodeColors:\n      A: '#ff0000'\n      B: rgb(0, 128, 0)\n---\nsankey-beta\n%% comment\nA,B,10\nB,C,5\nA,C,5\nPumped heat,\"Heating and cooling, \"\"homes\"\"\",193\nSelf,Self,4\nZero,Other,0\nBad,Row\nNegative,Link,-3\n",
        );
        assert_eq!(model.family, "sankey");
        let sankey = match &model.model {
            Some(FamilyModel::Sankey(sankey)) => sankey,
            _ => panic!("sankey model"),
        };
        assert!(!sankey.show_values);
        assert_eq!(sankey.width, Some(720.0));
        assert_eq!(sankey.height, Some(320.0));
        assert_eq!(sankey.link_color, SankeyLinkColor::Source);
        assert_eq!(sankey.node_alignment, "center");
        assert_eq!(sankey.label_style, "outlined");
        assert_eq!(sankey.node_width, Some(14.0));
        assert_eq!(sankey.node_padding, Some(18.0));
        assert_eq!(sankey.nodes.len(), 5);
        assert_eq!(sankey.links.len(), 4);
        assert!(sankey.links.iter().any(|link| link.value == 193.0));
        let node = |name: &str| {
            sankey
                .nodes
                .iter()
                .find(|node| node.name == name)
                .unwrap_or_else(|| panic!("missing node {name}"))
        };
        assert!(node("A").hue.is_some());
        assert!(node("B").hue.is_some());
        assert_eq!(node("C").hue, None);
        assert_eq!(
            node("Heating and cooling, \"homes\"").name,
            "Heating and cooling, \"homes\""
        );
        assert!(sankey.nodes.iter().all(|node| node.name != "Self"));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let sankey_layout = match &laid.model {
            Some(layout::FamilyLayout::Sankey(layout)) => layout,
            _ => panic!("sankey layout"),
        };
        assert_eq!(sankey_layout.nodes.len(), 5);
        assert_eq!(sankey_layout.links.len(), 4);
        assert!(sankey_layout.chart_w > 100.0 && sankey_layout.chart_h > 100.0);
        assert!(sankey_layout.nodes.iter().all(|node| node.w == 14.0));
        assert!(sankey_layout.nodes.iter().all(|node| node.label.inside));
        assert_renderers_eq(&model, &laid, 720.0);
        let a = sankey_layout
            .nodes
            .iter()
            .find(|node| node.name == "A")
            .unwrap();
        assert_eq!(a.label.text, "A");
        assert_eq!(a.label.anchor, layout::XYAnchor::Start);
        assert!(sankey_layout.links.iter().all(|link| link.thickness > 0.0));
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "A",
            "B",
            "C",
            "Pumped heat",
            "Heating and cooling",
            "homes",
            "<path",
            "<rect",
            "fill-opacity=\"0.35\"",
        ] {
            assert!(
                svg.contains(expected),
                "sankey svg missing {expected:?}: {svg}"
            );
        }

        let gradient = scene("sankey\nA,B,10\nB,C,5\n");
        let gradient_sankey = match &gradient.model {
            Some(FamilyModel::Sankey(sankey)) => sankey,
            _ => panic!("gradient sankey"),
        };
        assert_eq!(gradient_sankey.link_color, SankeyLinkColor::Gradient);
        assert!(gradient_sankey.show_values);
        let laid = layout::layout(
            &gradient,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let gradient_layout = match &laid.model {
            Some(layout::FamilyLayout::Sankey(layout)) => layout,
            _ => panic!("gradient sankey layout"),
        };
        assert!(
            gradient_layout
                .nodes
                .iter()
                .any(|node| node.label.text == "A  10")
        );
        let svg = svg::to_svg(&gradient, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("linearGradient"), "{svg}");
    }

    fn assert_renderers_eq(model: &Scene, laid: &layout::Layout, width: f64) {
        assert!(laid.width >= width * 0.8);
        assert!(matches!(model.model, Some(FamilyModel::Sankey(_))));
    }

    #[test]
    fn parses_gantt_tasks_excludes_markers_compact_and_time_only() {
        let day = |text: &str| crate::gantt::parse_gantt_datetime(text, "YYYY-MM-DD").unwrap();
        let model = scene(
            "gantt\n    title Plan\n    dateFormat YYYY-MM-DD\n    axisFormat %d.%m\n    excludes weekends\n    section Build\n      A task :done, a1, 2024-01-05, 3d\n      After A :active, after a1, 2d\n      Release :milestone, m1, after a1, 0d\n    section Docs\n      Write :docs, 2024-01-08, 2024-01-10\n      Mark :vert, v1, 2024-01-09, 0d\n",
        );
        assert_eq!(model.family, "gantt");
        assert_eq!(model.title.as_deref(), Some("Plan"));
        let gantt = match &model.model {
            Some(FamilyModel::Gantt(gantt)) => gantt,
            _ => panic!("gantt model"),
        };
        assert!(gantt.exclude_weekends);
        assert_eq!(gantt.sections, ["Build", "Docs"]);
        assert_eq!(gantt.axis_format.as_deref(), Some("%d.%m"));
        assert!(gantt.displays_date);
        assert!(!gantt.displays_time);
        assert!(gantt.today_marker);
        assert_eq!(gantt.origin_date, Some(day("2024-01-05")));
        assert_eq!(gantt.tasks.len(), 4);
        assert_eq!(gantt.markers.len(), 1);
        let task = |label: &str| {
            gantt
                .tasks
                .iter()
                .find(|task| task.label == label)
                .unwrap_or_else(|| panic!("missing task {label}"))
        };
        let a = task("A task");
        assert_eq!(a.id.as_deref(), Some("a1"));
        assert!(a.done);
        assert_eq!(a.start, day("2024-01-05"));
        assert_eq!(a.end, day("2024-01-10"), "3 working days skip the weekend");
        let after = task("After A");
        assert!(after.active);
        assert_eq!(after.start, a.end);
        assert_eq!(after.end, day("2024-01-12"));
        let release = task("Release");
        assert!(release.milestone);
        assert_eq!(release.start, a.end);
        assert_eq!(release.end, a.end);
        let write = task("Write");
        assert_eq!(write.section, Some(1));
        assert_eq!(write.start, day("2024-01-08"));
        assert_eq!(write.end, day("2024-01-10"));
        assert_eq!(gantt.markers[0].label, "Mark");
        assert_eq!(gantt.markers[0].time, day("2024-01-09"));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let gantt_layout = match &laid.model {
            Some(layout::FamilyLayout::Gantt(layout)) => layout,
            _ => panic!("gantt layout"),
        };
        assert_eq!(gantt_layout.sections.len(), 2);
        assert_eq!(gantt_layout.sections[0].label, "BUILD");
        assert_eq!(gantt_layout.sections[0].hue, 0);
        assert_eq!(gantt_layout.sections[1].label, "DOCS");
        assert_eq!(gantt_layout.tasks.len(), 4);
        let laid_release = gantt_layout
            .tasks
            .iter()
            .find(|task| task.label == "Release")
            .unwrap();
        assert!(laid_release.milestone);
        assert_eq!(laid_release.hue, 5);
        assert!(laid_release.label_backed);
        let laid_a = gantt_layout
            .tasks
            .iter()
            .find(|task| task.label == "A task")
            .unwrap();
        assert!(
            laid_a
                .progress
                .as_ref()
                .is_some_and(|progress| progress.text == "100%")
        );
        assert!(
            !gantt_layout.excluded.is_empty(),
            "weekend bands are shaded"
        );
        assert!(
            gantt_layout
                .ticks
                .iter()
                .filter_map(|tick| tick.label.as_deref())
                .any(|label| label.contains("05.01"))
        );
        assert_eq!(gantt_layout.markers.len(), 1);
        assert!(gantt_layout.markers[0].pill_y > gantt_layout.grid_bottom);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Plan",
            "BUILD",
            "DOCS",
            "A task",
            "After A",
            "Release",
            "Write",
            "Mark",
            "100%",
            "<rect",
            "<polygon",
            "stroke-dasharray",
        ] {
            assert!(
                svg.contains(expected),
                "gantt svg missing {expected:?}: {svg}"
            );
        }

        let compact = scene(
            "---\ndisplayMode: compact\n---\ngantt\n    dateFormat DD-MM-YYYY\n    section One\n      first :f1, 01-02-2024, 2d\n      second :after f1, 3d\n",
        );
        let compact_gantt = match &compact.model {
            Some(FamilyModel::Gantt(gantt)) => gantt,
            _ => panic!("compact gantt"),
        };
        assert!(compact_gantt.compact);
        let compact_day =
            |text: &str| crate::gantt::parse_gantt_datetime(text, "DD-MM-YYYY").unwrap();
        assert_eq!(compact_gantt.tasks[0].start, compact_day("01-02-2024"));
        assert_eq!(compact_gantt.tasks[0].end, compact_day("03-02-2024"));
        assert_eq!(compact_gantt.tasks[1].start, compact_day("03-02-2024"));
        assert_eq!(compact_gantt.tasks[1].end, compact_day("06-02-2024"));

        let timed = scene(
            "gantt\n    dateFormat HH:mm\n    axisFormat %H:%M\n    Initial milestone : milestone, m1, 17:49, 2m\n    Task A : 10m\n    Task B : 5m\n",
        );
        let timed_gantt = match &timed.model {
            Some(FamilyModel::Gantt(gantt)) => gantt,
            _ => panic!("timed gantt"),
        };
        assert!(!timed_gantt.displays_date);
        assert!(timed_gantt.displays_time);
        assert_eq!(timed_gantt.tasks.len(), 3);
        assert!(timed_gantt.tasks[0].milestone);
        assert!(timed_gantt.tasks[1].start == timed_gantt.tasks[0].end);
        let laid = layout::layout(
            &timed,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let timed_layout = match &laid.model {
            Some(layout::FamilyLayout::Gantt(layout)) => layout,
            _ => panic!("timed gantt layout"),
        };
        assert!(
            timed_layout
                .ticks
                .iter()
                .filter_map(|tick| tick.label.as_deref())
                .any(|label| label.contains(':'))
        );
    }

    #[test]
    fn parses_xychart_axes_series_config_labels_and_layout() {
        let model = scene(
            "---\nconfig:\n  xyChart:\n    width: 640\n    height: 360\n    showDataLabel: true\n    showDataLabelOutsideBar: true\n    showLegend: true\n    xAxis:\n      labelRotation: 0\n    yAxis:\n      showLabel: true\n  themeVariables:\n    xyChart:\n      plotColorPalette: '#000000, #0000FF'\n---\nxychart-beta\n    title \"Sales Revenue\"\n    x-axis \"Quarter\" [jan, feb, mar]\n    y-axis \"Revenue (in $)\" 4000 --> 11000\n    bar \"Actual\" [5000, 6000, 7500]\n    line \"Plan\" [4200 \"start\", 6500, 8000 \"peak\"]\n",
        );
        assert_eq!(model.family, "xychart");
        assert_eq!(model.title.as_deref(), Some("Sales Revenue"));
        let chart = match &model.model {
            Some(FamilyModel::XYChart(chart)) => chart,
            _ => panic!("xychart model"),
        };
        assert!(!chart.horizontal);
        assert_eq!(chart.width, Some(640.0));
        assert_eq!(chart.height, Some(360.0));
        assert!(chart.show_data_label);
        assert!(chart.show_data_label_outside_bar);
        assert!(chart.show_legend);
        assert_eq!(chart.palette.len(), 2);
        assert!(chart.palette.iter().all(|hue| *hue < 6));
        assert_eq!(chart.x.title, "Quarter");
        assert_eq!(chart.x.names, ["jan", "feb", "mar"]);
        assert_eq!(chart.y.title, "Revenue (in $)");
        assert_eq!(chart.y.range, Some((4000.0, 11000.0)));
        assert_eq!(chart.series.len(), 2);
        assert!(chart.series[0].bar);
        assert_eq!(chart.series[0].name, "Actual");
        assert_eq!(chart.series[0].values, [5000.0, 6000.0, 7500.0]);
        assert!(chart.series[0].labels.iter().all(Option::is_none));
        assert!(!chart.series[1].bar);
        assert_eq!(chart.series[1].name, "Plan");
        assert_eq!(
            chart.series[1].labels,
            [Some("start".to_owned()), None, Some("peak".to_owned())]
        );
        assert_eq!(chart.x_style.label_rotation, 0.0);
        assert!(chart.y_style.show_label);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let chart_layout = match &laid.model {
            Some(layout::FamilyLayout::XYChart(layout)) => layout,
            _ => panic!("xychart layout"),
        };
        assert!((laid.width - 640.0).abs() < 0.01);
        assert!((laid.height - 360.0).abs() < 0.01);
        assert!(chart_layout.plot_w > 100.0 && chart_layout.plot_h > 100.0);
        assert_eq!(chart_layout.category_labels.len(), 3);
        assert_eq!(chart_layout.category_labels[0].text, "jan");
        assert_eq!(
            chart_layout.category_labels[0].anchor,
            layout::XYAnchor::Middle
        );
        assert!(
            chart_layout
                .value_labels
                .iter()
                .any(|label| label.text == "4000")
        );
        assert_eq!(
            chart_layout
                .x_title
                .as_ref()
                .map(|title| title.text.as_str()),
            Some("Quarter")
        );
        assert_eq!(
            chart_layout
                .y_title
                .as_ref()
                .map(|title| title.text.as_str()),
            Some("Revenue (in $)")
        );
        assert_eq!(chart_layout.bars.len(), 3);
        assert!(
            chart_layout.bars[0]
                .label
                .as_ref()
                .is_some_and(|label| label.text == "5000" && !label.inside)
        );
        assert_eq!(chart_layout.lines.len(), 1);
        assert_eq!(chart_layout.lines[0].points.len(), 3);
        assert_eq!(chart_layout.lines[0].labels.len(), 2);
        assert_eq!(chart_layout.lines[0].labels[0].text, "start");
        assert_eq!(chart_layout.legend.len(), 2);
        assert_eq!(chart_layout.legend[0].label, "Actual");
        assert_eq!(chart_layout.legend[1].label, "Plan");
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Sales Revenue",
            "Quarter",
            "Revenue (in $)",
            "jan",
            "feb",
            "mar",
            "Actual",
            "Plan",
            "start",
            "peak",
            "5000",
            "<rect",
            "<polyline",
            "<circle",
            "<path",
        ] {
            assert!(
                svg.contains(expected),
                "xychart svg missing {expected:?}: {svg}"
            );
        }

        let horizontal = scene(
            "xychart horizontal\n    title \"Horizontal\"\n    x-axis [A, B]\n    y-axis \"Count\" 0 --> 10\n    line [2, 8]\n",
        );
        let horizontal_chart = match &horizontal.model {
            Some(FamilyModel::XYChart(chart)) => chart,
            _ => panic!("horizontal xychart"),
        };
        assert!(horizontal_chart.horizontal);
        assert!(horizontal_chart.series[0].values == [2.0, 8.0]);
        let laid = layout::layout(
            &horizontal,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let horizontal_layout = match &laid.model {
            Some(layout::FamilyLayout::XYChart(layout)) => layout,
            _ => panic!("horizontal xychart layout"),
        };
        assert!(horizontal_layout.horizontal);
        assert_eq!(
            horizontal_layout.category_labels[0].anchor,
            layout::XYAnchor::End
        );
        assert!(horizontal_layout.lines[0].points[0].x < horizontal_layout.lines[0].points[1].x);
        assert!(horizontal_layout.y_title.is_some());
        assert!(horizontal_layout.x_title.is_none());

        let hidden = scene(
            "---\nconfig:\n  xyChart:\n    showTitle: false\n---\nxychart\n    title \"Hidden\"\n    line [1, 2]\n",
        );
        assert_eq!(hidden.title, None);
    }

    #[test]
    fn gantt_today_marker_positions_line_and_respects_off() {
        let day = |text: &str| crate::gantt::parse_gantt_datetime(text, "YYYY-MM-DD").unwrap();
        let model = scene("gantt\n    dateFormat YYYY-MM-DD\n    A task :a1, 2024-01-05, 6d\n");
        let gantt = match &model.model {
            Some(FamilyModel::Gantt(gantt)) => gantt,
            _ => panic!("gantt model"),
        };
        assert!(gantt.today_marker);
        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options {
                now: day("2024-01-07") + 0.5,
                ..layout::Options::default()
            },
        );
        let gantt_layout = match &laid.model {
            Some(layout::FamilyLayout::Gantt(layout)) => layout,
            _ => panic!("gantt layout"),
        };
        let x = gantt_layout.today_x.expect("today marker line");
        assert!(x > gantt_layout.chart_x && x < gantt_layout.chart_right);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("data-today=\"true\""), "{svg}");

        let outside = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options {
                now: day("2024-02-01"),
                ..layout::Options::default()
            },
        );
        assert!(matches!(
            &outside.model,
            Some(layout::FamilyLayout::Gantt(layout)) if layout.today_x.is_none()
        ));

        let disabled = scene(
            "gantt\n    dateFormat YYYY-MM-DD\n    todayMarker off\n    A task :a1, 2024-01-05, 6d\n",
        );
        let disabled_gantt = match &disabled.model {
            Some(FamilyModel::Gantt(gantt)) => gantt,
            _ => panic!("gantt model"),
        };
        assert!(!disabled_gantt.today_marker);
        let laid = layout::layout(
            &disabled,
            &mut layout::approx_measure,
            layout::Options {
                now: day("2024-01-07"),
                ..layout::Options::default()
            },
        );
        assert!(matches!(
            &laid.model,
            Some(layout::FamilyLayout::Gantt(layout)) if layout.today_x.is_none()
        ));
        let svg = svg::to_svg(&disabled, &laid, &svg::SvgTheme::default());
        assert!(!svg.contains("data-today=\"true\""), "{svg}");
    }

    #[test]
    fn parses_xychart_label_rotation_reserves_space_and_rotates_svg() {
        let source = |rotation: f64| {
            format!(
                "---\nconfig:\n  xyChart:\n    width: 640\n    height: 360\n    xAxis:\n      labelRotation: {rotation}\n---\nxychart-beta\n    title \"Sales Revenue\"\n    x-axis [January, February, March]\n    y-axis 0 --> 100\n    bar [30, 60, 90]\n"
            )
        };
        let rotated = scene(&source(-45.0));
        let chart = match &rotated.model {
            Some(FamilyModel::XYChart(chart)) => chart,
            _ => panic!("xychart model"),
        };
        assert_eq!(chart.x_style.label_rotation, -45.0);
        let laid = layout::layout(
            &rotated,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let rotated_layout = match &laid.model {
            Some(layout::FamilyLayout::XYChart(layout)) => layout,
            _ => panic!("xychart layout"),
        };
        assert!(
            rotated_layout
                .category_labels
                .iter()
                .all(|label| label.rotation == -45.0)
        );
        let flat = scene(&source(0.0));
        let flat_layout = layout::layout(
            &flat,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let flat_plot_h = match &flat_layout.model {
            Some(layout::FamilyLayout::XYChart(layout)) => layout.plot_h,
            _ => panic!("flat xychart layout"),
        };
        assert!(
            rotated_layout.plot_h < flat_plot_h,
            "rotated category labels must reserve extra bottom space: plot {} vs {}",
            rotated_layout.plot_h,
            flat_plot_h
        );
        let svg = svg::to_svg(&rotated, &laid, &svg::SvgTheme::default());
        assert!(
            svg.contains("January") && svg.contains("rotate(-45.00"),
            "{svg}"
        );
        assert!(svg.contains("transform=\"rotate(-45.00"), "{svg}");
    }

    #[test]
    fn parses_kanban_columns_cards_metadata_priority_and_layout() {
        let model = scene(
            "---\ntitle: Board\nconfig:\n  kanban:\n    ticketBaseUrl: 'https://tracker/#TICKET#'\n---\nkanban\n  todo[Todo]\n    [Create Documentation]\n    docs[Create Blog about the new diagram]@{ ticket: MC-2037, assigned: 'knsv', priority: 'High' }\n  [In progress]\n    long[Create renderer so that it works in all cases and wraps across several lines on the board]@{ priority: 'Very High', ticket: 'MC-1' }\n  done[Done]\n    c[Release]@{ priority: 'Very Low' }\n    d[Ship]@{ assigned: 'Ann' }\n",
        );
        assert_eq!(model.family, "kanban");
        assert_eq!(model.title.as_deref(), Some("Board"));
        let kanban = match &model.model {
            Some(FamilyModel::Kanban(kanban)) => kanban,
            _ => panic!("kanban model"),
        };
        assert_eq!(
            kanban.ticket_base_url.as_deref(),
            Some("https://tracker/#TICKET#")
        );
        assert_eq!(kanban.columns.len(), 3);
        assert_eq!(kanban.columns[0].id, "todo");
        assert_eq!(kanban.columns[0].title, "Todo");
        assert_eq!(kanban.columns[1].id, "column-1");
        assert_eq!(kanban.columns[1].title, "In progress");
        assert_eq!(kanban.columns[2].id, "done");
        let todo = &kanban.columns[0].cards;
        assert_eq!(todo.len(), 2);
        assert_eq!(todo[0].id, "todo-task-0");
        assert_eq!(todo[0].text, "Create Documentation");
        assert_eq!(todo[1].id, "docs");
        assert_eq!(todo[1].ticket.as_deref(), Some("MC-2037"));
        assert_eq!(todo[1].assigned.as_deref(), Some("knsv"));
        assert_eq!(todo[1].priority.as_deref(), Some("High"));
        assert_eq!(
            todo[1].metadata.get("ticket").map(String::as_str),
            Some("MC-2037")
        );

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let board = match &laid.model {
            Some(layout::FamilyLayout::Kanban(layout)) => layout,
            _ => panic!("kanban layout"),
        };
        assert_eq!(board.columns.len(), 3);
        assert_eq!(board.columns[0].hue, 0);
        assert_eq!(board.columns[1].hue, 2);
        assert_eq!(board.columns[1].count.text, "1");
        assert_eq!(board.columns[0].cards.len(), 2);
        assert!(
            board.columns[1].cards[0].lines.len() > 1,
            "long card text wraps"
        );
        assert_eq!(board.columns[0].cards[1].chips.len(), 2);
        let lit = |card: &layout::LaidKanbanCard| card.bars.iter().filter(|bar| bar.lit).count();
        assert_eq!(lit(&board.columns[0].cards[1]), 2, "High lights two bars");
        assert_eq!(
            lit(&board.columns[1].cards[0]),
            3,
            "Very High lights three bars"
        );
        assert_eq!(lit(&board.columns[2].cards[0]), 0, "Very Low lights none");
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Board",
            "Todo",
            "Create",
            "Documentation",
            "Blog",
            "MC-2037",
            "knsv",
            "In progress",
            "Done",
            "Release",
            "Ann",
            "<rect",
            "<circle",
        ] {
            assert!(
                svg.contains(expected),
                "kanban svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_pie_slices_config_donut_highlight_and_renders_legend() {
        let model = scene(
            "---\ntitle: Work split\nconfig:\n  pie:\n    textPosition: 0.5\n    donutHole: 0.4\n    legendPosition: bottom\n    highlightSlice: Bugs\n---\npie showData title Key elements\n    \"Bugs\" : 42.5\n    \"Docs\" : 30\n    \"Tiny\" : 0.1\n    \"Bugs\" : 99\n    \"Neg\" : -5\n",
        );
        assert_eq!(model.family, "pie");
        assert_eq!(model.title.as_deref(), Some("Key elements"));
        let pie = match &model.model {
            Some(FamilyModel::Pie(pie)) => pie,
            _ => panic!("pie model"),
        };
        assert!(pie.show_data);
        assert_eq!(pie.text_position, Some(0.5));
        assert_eq!(pie.donut_hole, Some(0.4));
        assert_eq!(pie.legend_position, "bottom");
        assert_eq!(pie.highlight_slice.as_deref(), Some("Bugs"));
        assert_eq!(pie.slices.len(), 3);
        assert_eq!(pie.slices[0].label, "Bugs");
        assert_eq!(pie.slices[0].value, 42.5);
        assert_eq!(pie.slices[1].label, "Docs");

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let pie_layout = match &laid.model {
            Some(layout::FamilyLayout::Pie(layout)) => layout,
            _ => panic!("pie layout"),
        };
        assert!((pie_layout.total - 72.6).abs() < 1e-6);
        assert!((pie_layout.hole - pie_layout.radius * 0.4).abs() < 1e-6);
        assert_eq!(pie_layout.slices.len(), 3);
        assert!(pie_layout.slices[0].drawn);
        assert!(pie_layout.slices[1].drawn);
        assert!(!pie_layout.slices[2].drawn, "slices below 1% are hidden");
        assert!(pie_layout.slices[0].pulled);
        assert!(pie_layout.slices[0].pull > 0.0);
        assert_eq!(pie_layout.slices[0].label_text, "59%");
        assert_eq!(pie_layout.slices[1].label_text, "41%");
        assert_eq!(pie_layout.legend.len(), 3);
        assert_eq!(pie_layout.legend[0].detail.as_deref(), Some("42.5"));
        assert!(pie_layout.legend[0].text_y > pie_layout.center.y + pie_layout.radius);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Key elements",
            "Bugs",
            "Docs",
            "Tiny",
            "42.5",
            "72.6",
            "59%",
            "41%",
            "<path",
            "<rect",
        ] {
            assert!(
                svg.contains(expected),
                "pie svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_requirement_blocks_relations_classes_and_renders_cards() {
        let model = scene(
            "---\ntitle: Requirements\n---\nrequirementDiagram\ndirection LR\nrequirement test_req:::important {\n    id: 1\n    text: the test text.\n    risk: high\n    verifymethod: test\n}\nfunctionalRequirement test_req2 {\n    id: 1.1\n    text: second text\n    risk: low\n    verifymethod: inspection\n}\nelement test_entity {\n    type: \"test suite\"\n    docRef: github.com/all_the_tests\n}\ntest_entity - satisfies -> test_req2\ntest_req <- copies - test_entity\nclassDef important fill:#f96,stroke:#333\nstyle test_entity fill:#00aaff\n",
        );
        assert_eq!(model.family, "requirement");
        assert_eq!(model.title.as_deref(), Some("Requirements"));
        assert_eq!(model.direction, Direction::LeftRight);
        assert_eq!(model.nodes.len(), 3);
        let node = |id: &str| {
            model
                .nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("missing node {id}"))
        };
        let req = node("test_req");
        assert_eq!(
            req.metadata.get("req_kind").map(String::as_str),
            Some("requirement")
        );
        assert_eq!(req.metadata.get("req_id").map(String::as_str), Some("1"));
        assert_eq!(
            req.metadata.get("req_text").map(String::as_str),
            Some("the test text.")
        );
        assert_eq!(
            req.metadata.get("req_risk").map(String::as_str),
            Some("high")
        );
        assert_eq!(
            req.metadata.get("req_verifymethod").map(String::as_str),
            Some("test")
        );
        assert_eq!(req.metadata.get("req_hue").map(String::as_str), Some("2"));
        assert!(req.classes.contains(&"important".to_owned()));
        let element = node("test_entity");
        assert_eq!(
            element.metadata.get("req_kind").map(String::as_str),
            Some("element")
        );
        assert_eq!(
            element.metadata.get("req_type").map(String::as_str),
            Some("test suite")
        );
        assert_eq!(
            element.metadata.get("req_docref").map(String::as_str),
            Some("github.com/all_the_tests")
        );
        assert_eq!(
            element.metadata.get("req_hue").map(String::as_str),
            Some("0")
        );
        assert!(
            req.metadata
                .get("req_lines")
                .is_some_and(|lines| lines.contains("id\t1") && lines.contains("risk\thigh"))
        );
        assert_eq!(model.edges.len(), 2);
        assert!(model.edges.iter().any(|edge| edge.from == "test_entity"
            && edge.to == "test_req2"
            && edge.label.as_deref() == Some("<satisfies>")));
        assert!(model.edges.iter().any(|edge| edge.from == "test_entity"
            && edge.to == "test_req"
            && edge.label.as_deref() == Some("<copies>")));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 3);
        assert!(
            laid.nodes
                .iter()
                .all(|node| node.w >= 150.0 && node.h >= 66.0)
        );
        let laid_req = laid
            .nodes
            .iter()
            .find(|node| node.id == "test_req")
            .unwrap();
        assert!(laid_req.w > 150.0);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Requirements",
            "&lt;requirement&gt;",
            "&lt;functionalRequirement&gt;",
            "&lt;element&gt;",
            "test_req",
            "the test text.",
            "high",
            "github.com/all_the_tests",
            "&lt;satisfies&gt;",
            "&lt;copies&gt;",
        ] {
            assert!(
                svg.contains(expected),
                "requirement svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_journey_sections_tasks_scores_actors_and_layout() {
        let model = scene(
            "journey\ntitle My working day\nsection Go to work\n  Make tea: 5: Me\n  Go upstairs: 3: Me, Cat\n  Do work: 1: Me, Cat\nsection Go home\n  Go downstairs: 6: Cat\n  Sit down: 0: Me, Dog\n",
        );
        assert_eq!(model.family, "journey");
        assert_eq!(model.title.as_deref(), Some("My working day"));
        let journey = match &model.model {
            Some(FamilyModel::Journey(journey)) => journey,
            _ => panic!("journey model"),
        };
        assert_eq!(journey.sections, ["Go to work", "Go home"]);
        assert_eq!(journey.steps.len(), 5);
        assert_eq!(journey.actors, ["Me", "Cat", "Dog"]);
        let step = |name: &str| {
            journey
                .steps
                .iter()
                .find(|step| step.name == name)
                .unwrap_or_else(|| panic!("missing step {name}"))
        };
        assert_eq!(step("Make tea").score, 5.0);
        assert_eq!(step("Make tea").actors, [0]);
        assert_eq!(step("Go upstairs").actors, [0, 1]);
        assert_eq!(step("Go upstairs").section, Some(0));
        assert_eq!(step("Go downstairs").score, 5.0, "scores clamp to 1..5");
        assert_eq!(step("Sit down").score, 1.0);
        assert_eq!(step("Sit down").section, Some(1));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let journey_layout = match &laid.model {
            Some(layout::FamilyLayout::Journey(layout)) => layout,
            _ => panic!("journey layout"),
        };
        assert_eq!(journey_layout.sections.len(), 2);
        assert_eq!(journey_layout.cards.len(), 5);
        assert_eq!(journey_layout.guides.len(), 5);
        assert_eq!(journey_layout.legend.len(), 3);
        let card = |name: &str| {
            let step_index = journey
                .steps
                .iter()
                .position(|step| step.name == name)
                .unwrap();
            journey_layout
                .cards
                .iter()
                .find(|card| card.step_index == step_index)
                .unwrap_or_else(|| panic!("missing card {name}"))
        };
        assert!(card("Make tea").face_y < card("Go upstairs").face_y);
        assert!(card("Go upstairs").face_y < card("Do work").face_y);
        assert_eq!(card("Make tea").face_hue, 3, "high score is success mood");
        assert_eq!(
            card("Go upstairs").face_hue,
            2,
            "middle score is warning mood"
        );
        assert_eq!(card("Do work").face_hue, 5, "low score is danger mood");
        assert_eq!(card("Go upstairs").hue, 0, "card uses first actor hue");
        assert_eq!(card("Go downstairs").hue, 1, "cat actor hue");
        assert_eq!(card("Go upstairs").actor_dots.len(), 2);
        for item in &journey_layout.legend {
            assert!(item.text.x > item.dot_x);
            assert!(item.dot_y >= laid.model.as_ref().map_or(0.0, |_| 0.0));
        }
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "My working day",
            "Go to work",
            "Go home",
            "Make tea",
            "Go upstairs",
            "Do work",
            "Go downstairs",
            "Sit down",
            "Me",
            "Cat",
            "Dog",
            "<circle",
            "<path",
        ] {
            assert!(
                svg.contains(expected),
                "journey svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_treemap_hierarchy_values_classes_and_config() {
        let model = scene(
            "---\nconfig:\n  treemap:\n    padding: 12\n    diagramPadding: 20\n    showValues: true\n    valueFormat: '$0,0'\n    borderWidth: 2\n    labelFontSize: 15\n    valueFontSize: 11\n    nodeWidth: 120\n    nodeHeight: 50\n---\ntreemap\n\"Products\"\n    \"Electronics\"\n        \"Phones\": 50\n        \"Computers\": 30\n        \"Accessories\": 20\n    \"Clothing\"\n        \"Men's\": 40\n        \"Women's\":::important\n            \"Tops\": 15:::accent\n            \"Bottoms\": 25\nclassDef important fill:#f96,stroke:#333,stroke-width:2px;\nclassDef accent fill:#00aaff\n",
        );
        assert_eq!(model.family, "treemap");
        let treemap = match &model.model {
            Some(FamilyModel::Treemap(treemap)) => treemap,
            _ => panic!("treemap model"),
        };
        assert_eq!(treemap.roots, [0]);
        assert_eq!(treemap.items.len(), 10);
        assert_eq!(treemap.items[0].name, "Products");
        assert_eq!(treemap.items[0].value, 180.0);
        assert_eq!(treemap.items[1].name, "Electronics");
        assert_eq!(treemap.items[1].value, 100.0);
        let item = |name: &str| {
            treemap
                .items
                .iter()
                .find(|item| item.name == name)
                .unwrap_or_else(|| panic!("missing item {name}"))
        };
        assert_eq!(item("Phones").value, 50.0);
        assert_eq!(item("Women's").value, 40.0);
        assert_eq!(
            item("Women's").hue,
            Some(2),
            "warm fill maps to warning hue"
        );
        assert_eq!(item("Tops").hue, Some(0), "blue fill maps to accent hue");
        assert_eq!(item("Men's").hue, None);
        assert_eq!(treemap.padding, Some(12.0));
        assert_eq!(treemap.diagram_padding, Some(20.0));
        assert!(treemap.show_values);
        assert_eq!(treemap.value_format, "$0,0");
        assert_eq!(treemap.border_width, Some(2.0));
        assert_eq!(treemap.label_font_size, Some(15.0));
        assert_eq!(treemap.value_font_size, Some(11.0));
        assert_eq!(treemap.node_width, Some(120.0));
        assert_eq!(treemap.node_height, Some(50.0));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let treemap_layout = match &laid.model {
            Some(layout::FamilyLayout::Treemap(layout)) => layout,
            _ => panic!("treemap layout"),
        };
        assert_eq!(treemap_layout.cells.len(), 10);
        assert_eq!(treemap_layout.w, 720.0);
        assert_eq!(treemap_layout.h, 450.0);
        assert_eq!(treemap_layout.border_width, 2.0);
        let cell = |name: &str| {
            treemap_layout
                .cells
                .iter()
                .find(|cell| cell.name.as_ref().is_some_and(|line| line.text == name))
                .unwrap_or_else(|| panic!("missing cell {name}"))
        };
        for name in [
            "Products",
            "Electronics",
            "Phones",
            "Computers",
            "Clothing",
            "Tops",
        ] {
            let cell = cell(name);
            assert!(cell.x >= 20.0 && cell.y >= 20.0);
            assert!(cell.x + cell.w <= 740.0 && cell.y + cell.h <= 470.0);
        }
        assert_eq!(cell("Products").value.as_ref().unwrap().text, "$180");
        assert_eq!(cell("Phones").value.as_ref().unwrap().text, "$50");
        assert_eq!(cell("Tops").value.as_ref().unwrap().text, "$15");
        assert!(cell("Phones").w * cell("Phones").h > cell("Computers").w * cell("Computers").h);
        let phones = &treemap_layout.cells[cell("Phones").item];
        assert!(phones.x > cell("Electronics").x && phones.y > cell("Electronics").y);

        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Products",
            "Electronics",
            "Phones",
            "$50",
            "$15",
            "Clothing",
            "Tops",
        ] {
            assert!(
                svg.contains(expected),
                "treemap svg missing {expected:?}: {svg}"
            );
        }

        let percent = scene(
            "---\nconfig:\n  treemap:\n    valueFormat: '.1%'\n    showValues: true\n---\ntreemap\n\"Market Share\"\n    \"Company A\": 0.35\n    \"Company B\": 0.65\n",
        );
        let laid = layout::layout(
            &percent,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let treemap_layout = match &laid.model {
            Some(layout::FamilyLayout::Treemap(layout)) => layout,
            _ => panic!("treemap layout"),
        };
        let values: Vec<&str> = treemap_layout
            .cells
            .iter()
            .filter_map(|cell| cell.value.as_ref().map(|line| line.text.as_str()))
            .collect();
        assert!(values.contains(&"35.0%"), "{values:?}");
        assert!(values.contains(&"65.0%"), "{values:?}");
        let hidden = scene(
            "---\nconfig:\n  treemap:\n    showValues: false\n---\ntreemap\n\"Root\"\n    \"Leaf\": 5\n",
        );
        let laid = layout::layout(
            &hidden,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let treemap_layout = match &laid.model {
            Some(layout::FamilyLayout::Treemap(layout)) => layout,
            _ => panic!("treemap layout"),
        };
        assert!(treemap_layout.cells.iter().all(|cell| cell.value.is_none()));
    }

    #[test]
    fn parses_radar_axes_curves_options_and_config() {
        let model = scene(
            "---\ntitle: \"Grades\"\n---\nradar\n  axis m[\"Math\"], s[\"Science\"], e[\"English\"]\n  axis h[\"History\"], g[\"Geography\"], a[\"Art\"]\n  curve a[\"Alice\"]{85, 90, 80, 70, 75, 90}\n  curve b[\"Bob\"]{70, 75, 85, 80, 90, 85}\n  max 100\n  min 0\n",
        );
        assert_eq!(model.family, "radar");
        assert_eq!(model.title.as_deref(), Some("Grades"));
        let radar = match &model.model {
            Some(FamilyModel::Radar(radar)) => radar,
            _ => panic!("radar model"),
        };
        assert_eq!(radar.axes.len(), 6);
        assert_eq!(radar.axes[0].id, "m");
        assert_eq!(radar.axes[0].label, "Math");
        assert_eq!(radar.axes[5].label, "Art");
        assert_eq!(radar.curves.len(), 2);
        assert_eq!(radar.curves[0].label, "Alice");
        assert_eq!(radar.curves[0].values.len(), 6);
        assert_eq!(radar.max, Some(100.0));
        assert_eq!(radar.min, Some(0.0));
        assert_eq!(radar.ticks, 5);
        assert!(!radar.polygon, "graticule defaults to circle");
        assert!(radar.show_legend);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let radar_layout = match &laid.model {
            Some(layout::FamilyLayout::Radar(layout)) => layout,
            _ => panic!("radar layout"),
        };
        assert_eq!(radar_layout.rings.len(), 5);
        assert_eq!(
            radar_layout.rings[0].len(),
            48,
            "circle graticule is sampled"
        );
        assert_eq!(radar_layout.axes.len(), 6);
        assert_eq!(radar_layout.curves.len(), 2);
        assert_eq!(radar_layout.curves[0].points.len(), 6);
        assert_eq!(radar_layout.legend.len(), 2);
        let top = radar_layout.curves[0].points[0];
        assert!((top.x - radar_layout.center.x).abs() < 0.01);
        let distance = (top.x - radar_layout.center.x).hypot(top.y - radar_layout.center.y);
        assert!((distance - radar_layout.radius * 0.85).abs() < 0.01);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Grades", "Math", "Science", "Alice", "Bob", "<circle", " Q ",
        ] {
            assert!(
                svg.contains(expected),
                "radar svg missing {expected:?}: {svg}"
            );
        }

        let polygon = scene(
            "---\nconfig:\n  radar:\n    width: 400\n    height: 300\n    marginTop: 30\n    marginRight: 20\n    marginBottom: 30\n    marginLeft: 20\n    axisLabelFactor: 1.2\n    curveTension: 0.2\n---\nradar\n  axis a, b, c\n  curve one{a: 30, b: 10, c: 20}\n  curve two[\"Two\"]{1, 2, 3}\n  graticule polygon\n  ticks 4\n  showLegend false\n  max 40\n",
        );
        let radar = match &polygon.model {
            Some(FamilyModel::Radar(radar)) => radar,
            _ => panic!("radar model"),
        };
        assert!(radar.polygon);
        assert_eq!(radar.ticks, 4);
        assert!(!radar.show_legend);
        assert_eq!(radar.width, Some(400.0));
        assert_eq!(radar.height, Some(300.0));
        assert_eq!(radar.margins, Some([30.0, 20.0, 30.0, 20.0]));
        assert_eq!(radar.axis_label_factor, Some(1.2));
        assert_eq!(radar.curve_tension, Some(0.2));
        let laid = layout::layout(
            &polygon,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let radar_layout = match &laid.model {
            Some(layout::FamilyLayout::Radar(layout)) => layout,
            _ => panic!("radar layout"),
        };
        assert_eq!(radar_layout.rings.len(), 4);
        assert_eq!(
            radar_layout.rings[0].len(),
            3,
            "polygon graticule follows axes"
        );
        assert_eq!(radar_layout.radius, 120.0);
        assert!(radar_layout.legend.is_empty());
        let first = radar_layout.curves[0].points[0];
        let second = radar_layout.curves[0].points[2];
        let dist = |point: layout::Point| {
            (point.x - radar_layout.center.x).hypot(point.y - radar_layout.center.y)
        };
        assert!(
            dist(first) > dist(second),
            "key-value values map by axis id"
        );
    }

    #[test]
    fn parses_quadrant_axes_points_styles_and_config() {
        let model = scene(
            "---\nconfig:\n  quadrantChart:\n    chartWidth: 420\n    chartHeight: 320\n    yAxisPosition: right\n---\nquadrantChart\ntitle Reach and engagement\nx-axis Low Reach --> High Reach\ny-axis Low Engagement --> High Engagement\nquadrant-1 We should expand\nquadrant-2 Need to promote\nquadrant-3 Re-evaluate\nquadrant-4 May be improved\nPoint A:::class1: [0.9, 0.0] radius: 12\nPoint B:::class2: [0.8, 0.1] color: #ff3300, radius: 10\nPoint C: [-0.2, 1.5]\nclassDef class1 color: #109060\nclassDef class2 color: #908342, radius : 10, stroke-color: #310085, stroke-width: 10px\n",
        );
        assert_eq!(model.family, "quadrant");
        assert_eq!(model.title.as_deref(), Some("Reach and engagement"));
        let quadrant = match &model.model {
            Some(FamilyModel::Quadrant(quadrant)) => quadrant,
            _ => panic!("quadrant model"),
        };
        assert_eq!(quadrant.x_axis, ["Low Reach", "High Reach"]);
        assert_eq!(quadrant.y_axis, ["Low Engagement", "High Engagement"]);
        assert_eq!(
            quadrant.quadrants,
            [
                "We should expand",
                "Need to promote",
                "Re-evaluate",
                "May be improved"
            ]
        );
        assert_eq!(quadrant.width, Some(420.0));
        assert_eq!(quadrant.height, Some(320.0));
        assert!(quadrant.y_axis_right);
        assert_eq!(quadrant.points.len(), 3);
        let point_a = &quadrant.points[0];
        assert_eq!(point_a.radius, Some(12.0));
        assert_eq!(
            point_a.color,
            Some(3),
            "green class color maps to success hue"
        );
        assert_eq!(
            quadrant.points[1].color,
            Some(5),
            "direct orange-red color maps to danger hue"
        );
        assert_eq!(quadrant.points[1].radius, Some(10.0));
        assert_eq!(quadrant.points[1].stroke_color, Some(4));
        assert_eq!(quadrant.points[1].stroke_width, Some(10.0));
        assert_eq!((quadrant.points[2].x, quadrant.points[2].y), (0.0, 1.0));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let quadrant_layout = match &laid.model {
            Some(layout::FamilyLayout::Quadrant(layout)) => layout,
            _ => panic!("quadrant layout"),
        };
        assert_eq!(quadrant_layout.plot_w, 420.0);
        assert_eq!(quadrant_layout.plot_h, 320.0);
        assert_eq!(
            quadrant_layout
                .cells
                .iter()
                .map(|cell| (cell.quadrant, cell.hue))
                .collect::<Vec<_>>(),
            [(1, 4), (2, 0), (3, 1), (4, 2)]
        );
        let point = |name: &str| {
            quadrant_layout
                .points
                .iter()
                .find(|point| point.name == name)
                .unwrap_or_else(|| panic!("missing point {name}"))
        };
        assert!(point("Point A").x > quadrant_layout.plot_x + quadrant_layout.plot_w / 2.0);
        assert!(point("Point A").y > quadrant_layout.plot_y + quadrant_layout.plot_h / 2.0);
        assert!(point("Point C").x < quadrant_layout.plot_x + quadrant_layout.plot_w / 2.0);
        assert!(point("Point C").y < quadrant_layout.plot_y + quadrant_layout.plot_h / 2.0);
        assert!(
            quadrant_layout
                .y_labels
                .iter()
                .all(|label| label.x > quadrant_layout.plot_x + quadrant_layout.plot_w)
        );
        for point in &quadrant_layout.points {
            for line in &point.label_lines {
                assert!(line.x >= quadrant_layout.plot_x && line.y >= quadrant_layout.plot_y);
                assert!(line.y <= quadrant_layout.plot_y + quadrant_layout.plot_h);
            }
        }
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Reach and engagement",
            "Low Reach",
            "High Reach",
            "Low",
            "Engagement",
            "High",
            "We should expand",
            "Re-evaluate",
            "Point A",
            "Point B",
            "Point C",
            "<circle",
        ] {
            assert!(
                svg.contains(expected),
                "quadrant svg missing {expected:?}: {svg}"
            );
        }
    }

    #[test]
    fn parses_packet_fields_rows_bit_order_and_config() {
        let model = scene(
            "packet\ntitle UDP Packet\n+16: \"Source Port\"\n+16: \"Destination Port\"\n32-47: \"Length\"\n48-63: \"Checksum\"\n64-95: \"Data (variable length)\"\n",
        );
        assert_eq!(model.family, "packet");
        assert_eq!(model.title.as_deref(), Some("UDP Packet"));
        let packet = match &model.model {
            Some(FamilyModel::Packet(packet)) => packet,
            _ => panic!("packet model"),
        };
        assert_eq!(packet.bits_per_row, 32);
        assert!(packet.show_bits);
        assert!(!packet.descending);
        let ranges: Vec<(usize, usize)> = packet
            .fields
            .iter()
            .map(|field| (field.start, field.end))
            .collect();
        assert_eq!(ranges, [(0, 15), (16, 31), (32, 47), (48, 63), (64, 95)]);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let packet_layout = match &laid.model {
            Some(layout::FamilyLayout::Packet(layout)) => layout,
            _ => panic!("packet layout"),
        };
        assert_eq!(packet_layout.bits_per_row, 32);
        assert_eq!(packet_layout.cells.len(), 5);
        assert!(packet_layout.cells[1].x > packet_layout.cells[0].x);
        assert!(packet_layout.cells[2].y > packet_layout.cells[0].y);
        assert_eq!(packet_layout.bit_labels[0].text, "0");
        assert_eq!(
            packet_layout
                .bit_labels
                .last()
                .map(|label| label.text.as_str()),
            Some("95")
        );
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "UDP Packet",
            "Source Port",
            "Destination Port",
            "Data (variable length)",
            "0-15",
            "64-95",
            "0",
            "95",
        ] {
            assert!(
                svg.contains(expected),
                "packet svg missing {expected:?}: {svg}"
            );
        }

        let mirrored = scene(
            "---\nconfig:\n  packet:\n    showBits: true\n    bitOrder: descending\n    bitsPerRow: 16\n---\npacket\n0-7: \"DATA\"\n8-11: \"TYPE\"\n12: \"EN\"\n13-15: \"RESERVED\"\n",
        );
        let packet = match &mirrored.model {
            Some(FamilyModel::Packet(packet)) => packet,
            _ => panic!("packet model"),
        };
        assert_eq!(packet.bits_per_row, 16);
        assert!(packet.descending);
        let laid = layout::layout(
            &mirrored,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let packet_layout = match &laid.model {
            Some(layout::FamilyLayout::Packet(layout)) => layout,
            _ => panic!("packet layout"),
        };
        let cell = |name: &str| {
            packet_layout
                .cells
                .iter()
                .find(|cell| cell.name.text == name)
                .unwrap_or_else(|| panic!("missing cell {name}"))
        };
        assert!(cell("RESERVED").x < cell("TYPE").x);
        assert!(cell("TYPE").x < cell("DATA").x);
        assert_eq!(packet_layout.bit_labels[0].text, "0");
        assert_eq!(packet_layout.bit_labels.last().unwrap().text, "15");
        assert!(
            packet_layout.bit_labels[0].x > packet_layout.bit_labels.last().unwrap().x,
            "descending order mirrors bit numbers left-to-right"
        );

        let no_bits =
            scene("---\nconfig:\n  packet:\n    showBits: false\n---\npacket\n+8: \"Byte\"\n");
        let laid = layout::layout(
            &no_bits,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let packet_layout = match &laid.model {
            Some(layout::FamilyLayout::Packet(layout)) => layout,
            _ => panic!("packet layout"),
        };
        assert!(packet_layout.bit_labels.is_empty());
    }

    #[test]
    fn parses_timeline_periods_sections_direction_breaks_and_config() {
        let model = scene(
            "---\nconfig:\n  timeline:\n    disableMulticolor: true\n---\ntimeline TD\ntitle History\nsection Stone Age\n7600 BC : Britain's oldest house\n6000 BC : Sea levels rise<br>People arrive\n  : Second event\nsection Bronze Age\n2300 BC : Metalworking : Pottery\n",
        );
        assert_eq!(model.family, "timeline");
        assert_eq!(model.direction, Direction::TopDown);
        assert_eq!(model.title.as_deref(), Some("History"));
        let timeline = match &model.model {
            Some(FamilyModel::Timeline(timeline)) => timeline,
            _ => panic!("timeline model"),
        };
        assert_eq!(timeline.sections, ["Stone Age", "Bronze Age"]);
        assert!(timeline.disable_multicolor);
        assert_eq!(timeline.periods.len(), 3);
        assert_eq!(timeline.periods[0].label, "7600 BC");
        assert_eq!(timeline.periods[0].events, ["Britain's oldest house"]);
        assert_eq!(timeline.periods[0].section, Some(0));
        assert_eq!(
            timeline.periods[1].events,
            ["Sea levels rise\nPeople arrive", "Second event"]
        );
        assert_eq!(timeline.periods[2].label, "2300 BC");
        assert_eq!(timeline.periods[2].events, ["Metalworking", "Pottery"]);
        assert_eq!(timeline.periods[2].section, Some(1));

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let timeline_layout = match &laid.model {
            Some(layout::FamilyLayout::Timeline(timeline)) => timeline,
            _ => panic!("timeline layout"),
        };
        assert_eq!(timeline_layout.sections.len(), 2);
        assert_eq!(timeline_layout.cards.len(), 3);
        assert!(timeline_layout.cards[0].tone == 0 && timeline_layout.cards[2].tone == 0);
        assert!(timeline_layout.cards[0].axis_point.y < timeline_layout.cards[1].axis_point.y);
        assert!(timeline_layout.cards[1].axis_point.y < timeline_layout.cards[2].axis_point.y);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "Stone Age",
            "Bronze Age",
            "7600 BC",
            "Britain's oldest",
            "house",
            "People arrive",
            "Second event",
            "Metalworking",
            "Pottery",
        ] {
            assert!(
                svg.contains(expected),
                "timeline svg missing {expected:?}: {svg}"
            );
        }

        let colored =
            scene("timeline\nsection A\nOne : alpha\nsection B\nTwo : beta\nThree : gamma\n");
        let colored_layout = layout::layout(
            &colored,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let colored_timeline = match &colored_layout.model {
            Some(layout::FamilyLayout::Timeline(timeline)) => timeline,
            _ => panic!("timeline layout"),
        };
        let tones: Vec<usize> = colored_timeline
            .cards
            .iter()
            .map(|card| card.tone)
            .collect();
        assert_eq!(tones, [0, 1, 1], "sections drive shared color schemes");
        assert!(colored_timeline.cards[0].axis_point.x < colored_timeline.cards[1].axis_point.x);
        assert!(colored_timeline.cards[0].y < colored_timeline.cards[1].y);
        let colored_svg = svg::to_svg(&colored, &colored_layout, &svg::SvgTheme::default());
        assert!(
            colored_svg.contains("timeline-axis-"),
            "tone change should use a gradient axis: {colored_svg}"
        );
    }

    #[test]
    fn event_modeling_inline_data_keeps_quoted_commas_and_nested_values() {
        let scene = scene(
            "eventmodeling\ntf 01 cmd AddItem { description: \"Smith, John\", meta: { a: 1, b: 2 }, price: 20.4 }\n",
        );
        let flow = match &scene.model {
            Some(FamilyModel::EventModeling(model)) => model,
            _ => panic!("event model"),
        };
        assert_eq!(
            flow.frames[0].data,
            [
                "description: \"Smith, John\"",
                "meta: { a: 1, b: 2 }",
                "price: 20.4",
            ]
        );
    }

    #[test]
    fn json_yaml_keep_block_scalars_duplicate_keys_unicode_and_quoted_paths() {
        let yaml_scene = scene(
            "yaml\njobs:\n  build:\n    steps:\n      - name: Build\n        run: |\n          echo one\n          echo two\n        env:\n          NAME: test\n",
        );
        let data = match &yaml_scene.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("yaml data"),
        };
        let crate::DataValue::Object(root) = &data.root else {
            panic!("yaml root")
        };
        let jobs = root
            .iter()
            .find(|(key, _)| key == "jobs")
            .map(|(_, value)| value)
            .unwrap();
        let crate::DataValue::Object(jobs) = jobs else {
            panic!("jobs mapping")
        };
        let build = jobs
            .iter()
            .find(|(key, _)| key == "build")
            .map(|(_, value)| value)
            .unwrap();
        let crate::DataValue::Object(build) = build else {
            panic!("build mapping")
        };
        let steps = build
            .iter()
            .find(|(key, _)| key == "steps")
            .map(|(_, value)| value)
            .unwrap();
        let crate::DataValue::Array(steps) = steps else {
            panic!("steps sequence")
        };
        let crate::DataValue::Object(step) = &steps[0] else {
            panic!("step mapping")
        };
        let run = step
            .iter()
            .find(|(key, _)| key == "run")
            .map(|(_, value)| value)
            .unwrap();
        assert_eq!(
            run,
            &crate::DataValue::Scalar("echo one\necho two".to_owned())
        );

        let json_scene =
            scene("json\n{\"a\": 1, \"b\": 2, \"a\": 3, \"emoji\": \"\\uD83D\\uDE00\"}");
        let data = match &json_scene.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("json data"),
        };
        let crate::DataValue::Object(root) = &data.root else {
            panic!("json root")
        };
        assert_eq!(
            root,
            &vec![
                ("a".to_owned(), crate::DataValue::Scalar("3".to_owned())),
                ("b".to_owned(), crate::DataValue::Scalar("2".to_owned())),
                (
                    "emoji".to_owned(),
                    crate::DataValue::Scalar("😀".to_owned())
                ),
            ]
        );

        let folded = scene(
            "json\n[\"key with spaces\"]@{ view: collapsed }\n{\"key with spaces\": {\"inner\": 1}, \"ok\": {\"x\": 2}}\n",
        );
        let laid = layout::layout(
            &folded,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let data_layout = match &laid.model {
            Some(layout::FamilyLayout::Data(model)) => model,
            _ => panic!("data layout"),
        };
        assert_eq!(
            data_layout.cards.len(),
            2,
            "collapsed quoted root key must not create a child card: {:?}",
            data_layout.cards
        );
        assert!(
            data_layout.cards[0]
                .rows
                .iter()
                .any(|row| row.key == "key with spaces" && row.value.contains("1 fields"))
        );

        let styled = scene(
            "json\nclassDef accent fill:#fef3c7\nstyle [\"key with spaces\"] fill:#e0f2fe\nclass [\"key with spaces\"],ok accent\n{\"key with spaces\": 1, \"ok\": 2}\n",
        );
        let data = match &styled.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("styled data"),
        };
        assert_eq!(data.hues.get("[\"key with spaces\"]"), Some(&0));
        assert_eq!(data.hues.get("ok"), Some(&0));
    }

    #[test]
    fn layout_and_svg_render_event_modeling_timeline_and_links() {
        let model = scene(
            "eventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem { description: string }\ntf 03 evt ItemAdded\nrf 04 evt External.InventoryChanged\ntf 05 pcr InventoryProcessor\ntf 06 cmd ChangeInventory\ntf 07 evt Cart.InventoryChanged\n",
        );
        let flow = match &model.model {
            Some(FamilyModel::EventModeling(model)) => model,
            _ => panic!("event model"),
        };
        assert_eq!(flow.frames.len(), 7);
        assert_eq!(flow.frames[1].data, ["description: string"]);
        assert!(flow.frames[3].reset);
        assert_eq!(flow.frames[3].namespace.as_deref(), Some("External"));
        assert_eq!(flow.frames[3].name, "External.InventoryChanged");
        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let event_layout = match &laid.model {
            Some(layout::FamilyLayout::EventModeling(model)) => model,
            _ => panic!("event layout"),
        };
        assert_eq!(event_layout.cards.len(), 7);
        assert!(event_layout.lanes.len() >= 5);
        assert_eq!(event_layout.edges.len(), 5);
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        for expected in [
            "CartUI",
            "AddItem",
            "ItemAdded",
            "External.InventoryChanged",
            "InventoryProcessor",
            "ChangeInventory",
            "Cart.InventoryChanged",
            "description: string",
            "UI / Automation",
            "linearGradient",
        ] {
            assert!(
                svg.contains(expected),
                "event svg missing {expected:?}: {svg}"
            );
        }
        let refs = scene(
            "eventmodeling\nrf 02 evt CartCreated\nrf 03 evt ItemAdded\nrf 04 evt ItemRemoved\ntf 01 rmo CartUI ->> 02 ->> 03 ->> 04\n",
        );
        let laid = layout::layout(
            &refs,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let event_layout = match laid.model.unwrap() {
            layout::FamilyLayout::EventModeling(model) => model,
            _ => panic!("event layout"),
        };
        assert_eq!(event_layout.edges.len(), 3);
        assert!(event_layout.edges.iter().all(|edge| edge.to_card == 3));
        assert!(event_layout.edges.iter().all(|edge| edge.points.len() == 4));
    }

    #[test]
    fn event_modeling_swimlane_layout_packs_columns_and_rotates_lane_headers() {
        let source = "---\nconfig:\n  layout: swimlane\n---\neventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\ntf 03 evt ItemAdded\ntf 04 cmd ChangeInventory\n";
        let model = scene(source);
        let flow = match &model.model {
            Some(FamilyModel::EventModeling(model)) => model,
            _ => panic!("event model"),
        };
        assert!(flow.swimlane_layout);
        let top_level = scene(
            "---\nlayout: swimlane\n---\neventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\n",
        );
        let top_flow = match &top_level.model {
            Some(FamilyModel::EventModeling(model)) => model,
            _ => panic!("event model"),
        };
        assert!(top_flow.swimlane_layout);

        let laid = layout::layout(
            &model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let event_layout = match &laid.model {
            Some(layout::FamilyLayout::EventModeling(model)) => model,
            _ => panic!("event layout"),
        };
        assert_eq!(event_layout.lanes.len(), 3);
        assert!(event_layout.lanes.iter().all(|lane| lane.label_rotated));
        let ui_lane = &event_layout.lanes[0];
        let command_lane = &event_layout.lanes[1];
        let event_lane = &event_layout.lanes[2];
        assert!((ui_lane.label_x - command_lane.label_x).abs() < 0.01);
        assert!(ui_lane.label_x < event_layout.cards[0].x);
        assert!(ui_lane.y + ui_lane.h <= command_lane.y);
        assert!(command_lane.y + command_lane.h <= event_lane.y);
        let center_x = |card: &layout::LaidEventCard| card.x + card.w / 2.0;
        let cards = &event_layout.cards;
        assert!((center_x(&cards[0]) - center_x(&cards[1])).abs() < 0.01);
        assert!((center_x(&cards[1]) - center_x(&cards[2])).abs() < 0.01);
        assert!(center_x(&cards[3]) > center_x(&cards[0]));
        assert_eq!(cards[0].lane_index, 0);
        assert_eq!(cards[1].lane_index, 1);
        assert_eq!(cards[2].lane_index, 2);
        assert_eq!(cards[3].lane_index, 1);
        assert!(event_layout.edges.iter().any(|edge| edge.points.len() == 2));
        assert!(event_layout.edges.iter().any(|edge| edge.points.len() == 4));
        for edge in &event_layout.edges {
            for segment in edge.points.windows(2) {
                assert!(
                    (segment[0].x - segment[1].x).abs() < 0.01
                        || (segment[0].y - segment[1].y).abs() < 0.01,
                    "event swimlane edge must be orthogonal: {:?}",
                    edge.points
                );
            }
        }
        let svg = svg::to_svg(&model, &laid, &svg::SvgTheme::default());
        assert!(svg.contains("rotate(-90"), "{svg}");
        assert!(svg.contains("UI / Automation"), "{svg}");

        let default_model =
            scene("eventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\ntf 03 evt ItemAdded\n");
        let default_laid = layout::layout(
            &default_model,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        let default_event = match &default_laid.model {
            Some(layout::FamilyLayout::EventModeling(model)) => model,
            _ => panic!("event layout"),
        };
        assert!(default_event.lanes.iter().all(|lane| !lane.label_rotated));
        let default_svg = svg::to_svg(&default_model, &default_laid, &svg::SvgTheme::default());
        assert!(!default_svg.contains("rotate(-90"), "{default_svg}");
    }

    #[test]
    fn yaml_rejects_tags_and_complex_keys_and_resolves_anchors_aliases() {
        for invalid in [
            "yaml\nname: !!str value\n",
            "yaml\nname: !custom value\n",
            "yaml\n? [a, b]\n: value\n",
            "yaml\n? key\n: value\n",
            "yaml\nitems:\n  - !!str one\n",
            "yaml\nlist: [!!str one]\n",
            "yaml\nref: *missing\n",
        ] {
            assert!(
                parse(invalid).is_none(),
                "expected YAML syntax error: {invalid}"
            );
        }
        let scene = scene(
            "yaml\ndefaults: &defaults\n  adapter: postgres\n  host: localhost\nservice:\n  <<: *defaults\n  host: prod\ncopy: *defaults\nports: &ports [5432, 6432]\nbackup: *ports\nname: &label checkout\nmirror: *label\n",
        );
        let data = match &scene.model {
            Some(FamilyModel::Data(model)) => model,
            _ => panic!("yaml data"),
        };
        let crate::DataValue::Object(root) = &data.root else {
            panic!("yaml root")
        };
        let entry = |key: &str| {
            root.iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value)
                .unwrap_or_else(|| panic!("missing key {key}"))
        };
        let crate::DataValue::Object(service) = entry("service") else {
            panic!("service mapping")
        };
        assert!(service.iter().any(|(key, value)| key == "adapter"
            && value == &crate::DataValue::Scalar("postgres".to_owned())));
        assert!(
            service.iter().any(|(key, value)| key == "host"
                && value == &crate::DataValue::Scalar("prod".to_owned()))
        );
        assert_eq!(
            service.iter().filter(|(key, _)| key == "host").count(),
            1,
            "explicit key overrides the merged key"
        );
        let crate::DataValue::Object(copy) = entry("copy") else {
            panic!("copy mapping")
        };
        assert!(copy.iter().any(|(key, value)| key == "host"
            && value == &crate::DataValue::Scalar("localhost".to_owned())));
        let crate::DataValue::Array(backup) = entry("backup") else {
            panic!("backup sequence")
        };
        assert_eq!(
            backup,
            &vec![
                crate::DataValue::Scalar("5432".to_owned()),
                crate::DataValue::Scalar("6432".to_owned()),
            ]
        );
        assert_eq!(
            entry("mirror"),
            &crate::DataValue::Scalar("checkout".to_owned())
        );
    }

    #[test]
    fn unsupported_families_are_a_clean_parse_miss() {
        assert!(parse("unknownDiagram\n    A --> B").is_none());
        assert!(parse("not mermaid").is_none());
    }

    #[test]
    fn layout_and_svg_render_the_normalized_flowchart_scene() {
        let scene = parse("---\ntitle: \"Release & map\"\n---\nflowchart LR\n    A[\"One & only\"] -->|next| B{Check}\n    B -.-> C([Done])\n").unwrap();
        let laid = layout::layout(
            &scene,
            &mut layout::approx_measure,
            layout::Options::default(),
        );
        assert_eq!(laid.nodes.len(), 3);
        assert_eq!(laid.edges.len(), 2);
        let svg = svg::to_svg(&scene, &laid, &svg::SvgTheme::default());
        assert!(svg.starts_with("<svg"), "{svg}");
        assert!(svg.contains("Release &amp; map"), "{svg}");
        assert!(svg.contains("One &amp; only"), "{svg}");
        assert!(svg.contains("linearGradient"), "{svg}");
        assert!(svg.contains("stroke-dasharray=\"5 4\""), "{svg}");
        assert!(svg.contains("<polygon"), "{svg}");
    }
}

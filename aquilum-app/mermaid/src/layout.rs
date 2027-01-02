//! Deterministic layered layout for the neutral Mermaid scene.
//! Pure geometry: callers supply text measurement and paint the result.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f64::consts::{FRAC_PI_2, TAU};

use crate::{
    CynefinDomain, Direction, EdgeStyle, End, FamilyModel, GitMark, SankeyLinkColor, Scene, Shape,
    WardleyLinkKind, WardleyNodeKind,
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
    pub metadata: BTreeMap<String, String>,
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
    pub hue: Option<usize>,
    pub stroke_hue: Option<usize>,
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
    pub line_thickness: f64,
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
pub struct LaidWardleyTrend {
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
    pub trends: Vec<LaidWardleyTrend>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailroadBoxKind {
    Terminal,
    Nonterminal,
    Special,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRailroadBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub label: String,
    pub kind: RailroadBoxKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRailroadPath {
    pub points: Vec<Point>,
    pub arrow: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRailroadDot {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRailroadBadge {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRailroadRule {
    pub name: String,
    pub name_at: Point,
    pub boxes: Vec<LaidRailroadBox>,
    pub paths: Vec<LaidRailroadPath>,
    pub dots: Vec<LaidRailroadDot>,
    pub badges: Vec<LaidRailroadBadge>,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RailroadLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub rules: Vec<LaidRailroadRule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidDataRow {
    pub key: String,
    pub value: String,
    pub path: String,
    pub key_x: f64,
    pub value_x: f64,
    pub y: f64,
    pub h: f64,
    pub child: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidDataCard {
    pub title: String,
    pub path: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub hue: usize,
    pub header_h: f64,
    pub rows: Vec<LaidDataRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidDataLink {
    pub from_card: usize,
    pub to_card: usize,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DataLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub cards: Vec<LaidDataCard>,
    pub links: Vec<LaidDataLink>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidEventLane {
    pub key: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub label_rotated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidEventCard {
    pub frame_index: usize,
    pub lane_index: usize,
    pub number: String,
    pub kind: crate::EventFrameKind,
    pub name: String,
    pub reset: bool,
    pub data: Vec<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub pad: f64,
    pub caption_h: f64,
    pub title_h: f64,
    pub data_h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidEventEdge {
    pub from_card: usize,
    pub to_card: usize,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventModelLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub lanes: Vec<LaidEventLane>,
    pub cards: Vec<LaidEventCard>,
    pub edges: Vec<LaidEventEdge>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTimelineText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTimelineChip {
    pub label: String,
    pub tone: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text_x: f64,
    pub text_y: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTimelineCard {
    pub tone: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub period_lines: Vec<LaidTimelineText>,
    pub event_lines: Vec<LaidTimelineText>,
    pub axis_point: Point,
    pub stem_end: Point,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTimelineAxisSegment {
    pub from: Point,
    pub to: Point,
    pub from_tone: usize,
    pub to_tone: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimelineLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub sections: Vec<LaidTimelineChip>,
    pub cards: Vec<LaidTimelineCard>,
    pub axis: Vec<LaidTimelineAxisSegment>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPacketText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPacketCell {
    pub field_index: usize,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub name: LaidPacketText,
    pub range: LaidPacketText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPacketBitLabel {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PacketLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub bits_per_row: usize,
    pub show_bits: bool,
    pub descending: bool,
    pub cells: Vec<LaidPacketCell>,
    pub bit_labels: Vec<LaidPacketBitLabel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidQuadrantText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub centered: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidQuadrantCell {
    pub quadrant: usize,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub label_lines: Vec<LaidQuadrantText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidQuadrantPoint {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub hue: usize,
    pub custom_fill: bool,
    pub stroke_width: f64,
    pub stroke_hue: Option<usize>,
    pub label_lines: Vec<LaidQuadrantText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuadrantLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub plot_x: f64,
    pub plot_y: f64,
    pub plot_w: f64,
    pub plot_h: f64,
    pub cells: Vec<LaidQuadrantCell>,
    pub points: Vec<LaidQuadrantPoint>,
    pub x_labels: Vec<LaidQuadrantText>,
    pub y_labels: Vec<LaidQuadrantText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRadarText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRadarAxis {
    pub label_lines: Vec<LaidRadarText>,
    pub end: Point,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRadarCurve {
    pub label: String,
    pub hue: usize,
    pub points: Vec<Point>,
    pub tension: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidRadarLegendItem {
    pub label: String,
    pub hue: usize,
    pub dot_x: f64,
    pub dot_y: f64,
    pub dot_radius: f64,
    pub text: LaidRadarText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub center: Point,
    pub radius: f64,
    pub polygon: bool,
    pub ticks: usize,
    pub rings: Vec<Vec<Point>>,
    pub axes: Vec<LaidRadarAxis>,
    pub curves: Vec<LaidRadarCurve>,
    pub legend: Vec<LaidRadarLegendItem>,
    pub show_legend: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTreemapText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidTreemapCell {
    pub item: usize,
    pub depth: usize,
    pub hue: usize,
    pub stroke_hue: Option<usize>,
    pub has_children: bool,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub name: Option<LaidTreemapText>,
    pub value: Option<LaidTreemapText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreemapLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub border_width: f64,
    pub cells: Vec<LaidTreemapCell>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneyText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneyDot {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub hue: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneySection {
    pub label: LaidJourneyText,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneyCard {
    pub step_index: usize,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub name_lines: Vec<LaidJourneyText>,
    pub actor_dots: Vec<LaidJourneyDot>,
    pub face_x: f64,
    pub face_y: f64,
    pub face_radius: f64,
    pub face_hue: usize,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneyGuide {
    pub x1: f64,
    pub x2: f64,
    pub y: f64,
    pub label: LaidJourneyText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidJourneyLegendItem {
    pub actor: String,
    pub hue: usize,
    pub dot_x: f64,
    pub dot_y: f64,
    pub dot_radius: f64,
    pub text: LaidJourneyText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JourneyLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub sections: Vec<LaidJourneySection>,
    pub cards: Vec<LaidJourneyCard>,
    pub guides: Vec<LaidJourneyGuide>,
    pub legend: Vec<LaidJourneyLegendItem>,
    pub axis_start: Point,
    pub axis_end: Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XYAnchor {
    Start,
    Middle,
    End,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidXYText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub anchor: XYAnchor,
    pub hue: Option<usize>,
    pub inside: bool,
    /// Clockwise rotation in degrees around the anchor point.
    pub rotation: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidXYSegment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidXYBar {
    pub series: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub hue: usize,
    pub emphasized: bool,
    pub label: Option<LaidXYText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidXYLine {
    pub series: usize,
    pub hue: usize,
    pub points: Vec<Point>,
    pub emphasized: bool,
    pub dot_radius: f64,
    pub labels: Vec<LaidXYText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidXYLegendItem {
    pub label: String,
    pub hue: usize,
    pub marker_x: f64,
    pub marker_y: f64,
    pub marker_radius: f64,
    pub text_x: f64,
    pub text_y: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct XYChartLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub plot_x: f64,
    pub plot_y: f64,
    pub plot_w: f64,
    pub plot_h: f64,
    pub horizontal: bool,
    pub value_baseline: f64,
    pub grid: Vec<LaidXYSegment>,
    pub axis_lines: Vec<LaidXYSegment>,
    pub tick_marks: Vec<LaidXYSegment>,
    pub value_labels: Vec<LaidXYText>,
    pub category_labels: Vec<LaidXYText>,
    pub x_title: Option<LaidXYText>,
    pub y_title: Option<LaidXYText>,
    pub bars: Vec<LaidXYBar>,
    pub lines: Vec<LaidXYLine>,
    pub legend: Vec<LaidXYLegendItem>,
    pub grid_width: f64,
    pub tick_width: f64,
    pub axis_width: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub anchor: XYAnchor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceParticipant {
    pub id: String,
    pub label: String,
    pub actor: bool,
    pub hue: usize,
    pub box_index: Option<usize>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub center_x: f64,
    pub lifeline_top: f64,
    pub lifeline_bottom: f64,
    pub lines: Vec<LaidSequenceText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceBox {
    pub box_index: usize,
    pub title: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub title_x: f64,
    pub title_y: f64,
    pub title_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceMessage {
    pub points: Vec<Point>,
    pub dotted: bool,
    pub arrow: crate::SequenceArrow,
    pub from_hue: usize,
    pub to_hue: usize,
    pub label: Vec<LaidSequenceText>,
    pub number: Option<String>,
    pub number_x: f64,
    pub number_y: f64,
    pub number_radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceNote {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub hue: usize,
    pub lines: Vec<LaidSequenceText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceTab {
    pub word: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub word_x: f64,
    pub label_x: f64,
    pub word_size: f64,
    pub label_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceFrame {
    pub kind: String,
    pub label: String,
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub tabs: Vec<LaidSequenceTab>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSequenceActivation {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub hue: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SequenceLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub participants: Vec<LaidSequenceParticipant>,
    pub boxes: Vec<LaidSequenceBox>,
    pub messages: Vec<LaidSequenceMessage>,
    pub notes: Vec<LaidSequenceNote>,
    pub frames: Vec<LaidSequenceFrame>,
    pub activations: Vec<LaidSequenceActivation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidMindmapText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidMindmapNode {
    pub id: Option<String>,
    pub label: String,
    pub shape: crate::MindmapShape,
    pub hue: usize,
    pub icon: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub lines: Vec<LaidMindmapText>,
    pub icon_x: f64,
    pub icon_y: f64,
    pub icon_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidMindmapEdge {
    pub points: Vec<Point>,
    pub hue: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MindmapLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub nodes: Vec<LaidMindmapNode>,
    pub edges: Vec<LaidMindmapEdge>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidArchitectureNode {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub junction: bool,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub label_x: f64,
    pub label_y: f64,
    pub label_size: f64,
    pub icon_x: f64,
    pub icon_y: f64,
    pub icon_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidArchitectureGroup {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub title_x: f64,
    pub title_y: f64,
    pub title_size: f64,
    pub icon_x: f64,
    pub icon_y: f64,
    pub icon_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidArchitectureEdge {
    pub points: Vec<Point>,
    pub from_hue: usize,
    pub to_hue: usize,
    pub arrow_start: bool,
    pub arrow_end: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArchitectureLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub groups: Vec<LaidArchitectureGroup>,
    pub nodes: Vec<LaidArchitectureNode>,
    pub edges: Vec<LaidArchitectureEdge>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidBlockText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidBlockNode {
    pub id: String,
    pub hue: usize,
    pub stroke_hue: Option<usize>,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub shape: Shape,
    pub arrow: Option<crate::BlockArrow>,
    pub label: LaidBlockText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidBlockGroup {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub title: Option<LaidBlockText>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidBlockEdge {
    pub points: Vec<Point>,
    pub label: Option<LaidBlockText>,
    pub from_hue: usize,
    pub to_hue: usize,
    pub arrow: bool,
    pub thick: bool,
    pub dashed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub groups: Vec<LaidBlockGroup>,
    pub nodes: Vec<LaidBlockNode>,
    pub edges: Vec<LaidBlockEdge>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGitLabel {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub anchor: XYAnchor,
    pub hue: Option<usize>,
    pub backed: bool,
    pub bold: bool,
    /// Clockwise rotation in degrees around the anchor point.
    pub rotation: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGitTag {
    pub text: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text_x: f64,
    pub text_y: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGitCommit {
    pub lane: usize,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub mark: GitMark,
    pub label: Option<LaidGitLabel>,
    pub tag: Option<LaidGitTag>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGitEdge {
    pub from: Point,
    pub c1: Point,
    pub c2: Point,
    pub to: Point,
    pub hue: usize,
    pub dashed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGitBranch {
    pub name: String,
    pub hue: usize,
    pub line_from: Point,
    pub line_to: Point,
    pub label: LaidGitLabel,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GitGraphLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub orientation: String,
    pub branches: Vec<LaidGitBranch>,
    pub edges: Vec<LaidGitEdge>,
    pub commits: Vec<LaidGitCommit>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSankeyNode {
    pub name: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub column: usize,
    pub label: LaidXYText,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidSankeyLink {
    pub source: usize,
    pub target: usize,
    pub index: usize,
    pub from_x: f64,
    pub to_x: f64,
    pub from_y: f64,
    pub to_y: f64,
    pub thickness: f64,
    pub source_hue: usize,
    pub target_hue: usize,
    pub color: SankeyLinkColor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SankeyLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub chart_x: f64,
    pub chart_y: f64,
    pub chart_w: f64,
    pub chart_h: f64,
    pub nodes: Vec<LaidSankeyNode>,
    pub links: Vec<LaidSankeyLink>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttProgress {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttTask {
    pub label: String,
    pub hue: usize,
    pub x0: f64,
    pub x1: f64,
    pub y: f64,
    pub h: f64,
    pub marker_half: f64,
    pub milestone: bool,
    pub active: bool,
    pub done: bool,
    pub crit: bool,
    pub label_x: f64,
    pub label_y: f64,
    pub label_size: f64,
    pub label_backed: bool,
    pub progress: Option<LaidGanttProgress>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttSection {
    pub label: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttTick {
    pub x: f64,
    pub label: Option<String>,
    pub label_x: f64,
    pub label_y: f64,
    pub label_size: f64,
    pub grid_top: f64,
    pub grid_bottom: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttExcluded {
    pub x0: f64,
    pub x1: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidGanttMarker {
    pub label: String,
    pub hue: usize,
    pub x: f64,
    pub y_top: f64,
    pub y_bottom: f64,
    pub pill_x: f64,
    pub pill_y: f64,
    pub pill_w: f64,
    pub pill_h: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GanttLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub chart_x: f64,
    pub chart_right: f64,
    pub grid_top: f64,
    pub grid_bottom: f64,
    pub sections: Vec<LaidGanttSection>,
    pub tasks: Vec<LaidGanttTask>,
    pub ticks: Vec<LaidGanttTick>,
    pub excluded: Vec<LaidGanttExcluded>,
    pub markers: Vec<LaidGanttMarker>,
    pub today_x: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidKanbanText {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidKanbanChip {
    pub text: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text_x: f64,
    pub text_y: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidKanbanBar {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub lit: bool,
    pub hue: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidKanbanCard {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub hue: usize,
    pub lines: Vec<LaidKanbanText>,
    pub chips: Vec<LaidKanbanChip>,
    pub bars: Vec<LaidKanbanBar>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidKanbanColumn {
    pub id: String,
    pub title: String,
    pub hue: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub dot_x: f64,
    pub dot_y: f64,
    pub dot_radius: f64,
    pub title_x: f64,
    pub title_y: f64,
    pub title_size: f64,
    pub count: LaidKanbanChip,
    pub cards: Vec<LaidKanbanCard>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KanbanLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub columns: Vec<LaidKanbanColumn>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPieSlice {
    pub label: String,
    pub value: f64,
    pub percent: f64,
    pub hue: usize,
    pub start: f64,
    pub end: f64,
    pub mid: f64,
    pub drawn: bool,
    pub pulled: bool,
    pub pull: f64,
    pub label_text: String,
    pub label_x: f64,
    pub label_y: f64,
    pub label_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaidPieLegendItem {
    pub label: String,
    pub detail: Option<String>,
    pub hue: usize,
    pub marker_x: f64,
    pub marker_y: f64,
    pub marker_size: f64,
    pub text_x: f64,
    pub text_y: f64,
    pub detail_x: f64,
    pub text_size: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieLayout {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub center: Point,
    pub radius: f64,
    pub hole: f64,
    pub total: f64,
    pub slices: Vec<LaidPieSlice>,
    pub legend: Vec<LaidPieLegendItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FamilyLayout {
    Tree(TreeLayout),
    Fishbone(FishboneLayout),
    Venn(VennLayout),
    Wardley(WardleyLayout),
    Cynefin(CynefinLayout),
    Railroad(RailroadLayout),
    Data(DataLayout),
    EventModeling(EventModelLayout),
    Timeline(TimelineLayout),
    Packet(PacketLayout),
    Quadrant(QuadrantLayout),
    Radar(RadarLayout),
    Treemap(TreemapLayout),
    Journey(JourneyLayout),
    Pie(PieLayout),
    Kanban(KanbanLayout),
    XYChart(XYChartLayout),
    Gantt(GanttLayout),
    Sankey(SankeyLayout),
    GitGraph(GitGraphLayout),
    Block(BlockLayout),
    Architecture(ArchitectureLayout),
    Mindmap(MindmapLayout),
    Sequence(SequenceLayout),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<PlacedNode>,
    pub edges: Vec<RoutedEdge>,
    pub groups: Vec<LaidGroup>,
    pub model: Option<FamilyLayout>,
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
    /// Current time as days since the Unix epoch; used by Gantt progress/today.
    pub now: f64,
}

pub fn now_days() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64() / 86_400.0)
        .unwrap_or(0.0)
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
            now: now_days(),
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

type C4GridItem = (bool, Vec<usize>, Vec<Point>, f64, f64);

fn c4_grid_centers(
    scene: &Scene,
    sizes: &[(f64, f64)],
    options: Options,
) -> (Vec<Point>, f64, f64) {
    let shape_in_row = scene
        .metadata
        .get("c4_shape_in_row")
        .and_then(|value| value.parse::<f64>().ok())
        .map_or(4usize, |value| value.round().max(1.0) as usize);
    let boundary_in_row = scene
        .metadata
        .get("c4_boundary_in_row")
        .and_then(|value| value.parse::<f64>().ok())
        .map_or(2usize, |value| value.round().max(1.0) as usize);
    let count = scene.nodes.len();
    let node_index: HashMap<&str, usize> = scene
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    let mut top_group: Vec<Option<&str>> = vec![None; count];
    for group in scene.groups.iter().filter(|group| group.parent.is_none()) {
        for member in &group.members {
            if let Some(&index) = node_index.get(member.as_str())
                && top_group[index].is_none()
            {
                top_group[index] = Some(group.id.as_str());
            }
        }
    }
    let mut items: Vec<C4GridItem> = Vec::new();
    for group in scene.groups.iter().filter(|group| group.parent.is_none()) {
        let nodes: Vec<usize> = (0..count)
            .filter(|&index| top_group[index] == Some(group.id.as_str()))
            .collect();
        if nodes.is_empty() {
            continue;
        }
        let mut local = Vec::with_capacity(nodes.len());
        let mut row_y = 0.0;
        let mut max_w = 0.0_f64;
        for chunk in nodes.chunks(shape_in_row) {
            let row_h = chunk
                .iter()
                .map(|&index| sizes[index].1)
                .fold(0.0, f64::max);
            let mut x = 0.0;
            for &index in chunk {
                local.push(Point::new(x + sizes[index].0 * 0.5, row_y + row_h * 0.5));
                x += sizes[index].0 + options.node_gap;
            }
            max_w = max_w.max(x - options.node_gap);
            row_y += row_h + options.rank_gap;
        }
        items.push((
            true,
            nodes,
            local,
            max_w,
            (row_y - options.rank_gap).max(0.0),
        ));
    }
    for index in 0..count {
        if top_group[index].is_none() {
            items.push((
                false,
                vec![index],
                vec![Point::new(sizes[index].0 * 0.5, sizes[index].1 * 0.5)],
                sizes[index].0,
                sizes[index].1,
            ));
        }
    }
    items.sort_by_key(|item| item.1.first().copied().unwrap_or(usize::MAX));
    let mut centers = vec![Point::new(0.0, 0.0); count];
    let mut y = 0.0;
    let mut max_w = 0.0_f64;
    let mut cursor = 0usize;
    while cursor < items.len() {
        let start = cursor;
        let (mut boundaries, mut shapes) = (0usize, 0usize);
        while cursor < items.len() {
            if items[cursor].0 {
                if boundaries >= boundary_in_row {
                    break;
                }
                boundaries += 1;
            } else {
                if shapes >= shape_in_row {
                    break;
                }
                shapes += 1;
            }
            cursor += 1;
        }
        let row = &items[start..cursor];
        let row_h = row.iter().map(|item| item.4).fold(0.0_f64, f64::max);
        let mut x = 0.0;
        for (_, nodes, local, width, _) in row {
            for (slot, &node) in nodes.iter().enumerate() {
                centers[node] = Point::new(x + local[slot].x, y + local[slot].y);
            }
            x += width + options.node_gap;
        }
        max_w = max_w.max(x - options.node_gap);
        y += row_h + options.rank_gap;
    }
    let content_h = (y - options.rank_gap).max(0.0);
    (
        centers,
        max_w + options.margin * 2.0,
        content_h + options.margin * 2.0,
    )
}

pub fn layout(scene: &Scene, measure: Measure<'_>, mut options: Options) -> Layout {
    if scene.family == "agentflow" {
        if let Some(value) = scene
            .metadata
            .get("nodeSpacing")
            .and_then(|value| value.parse::<f64>().ok())
        {
            options.node_gap = value.max(8.0);
        }
        if let Some(value) = scene
            .metadata
            .get("rankSpacing")
            .and_then(|value| value.parse::<f64>().ok())
        {
            options.rank_gap = value.max(8.0);
        }
        if let Some(value) = scene
            .metadata
            .get("diagramPadding")
            .and_then(|value| value.parse::<f64>().ok())
        {
            options.margin = value.max(4.0);
        }
    }
    match &scene.model {
        Some(FamilyModel::EventModeling(model)) => {
            return layout_event_modeling(model, measure, options);
        }
        Some(FamilyModel::Data(data)) => {
            return layout_data(scene, data, measure, options);
        }
        Some(FamilyModel::Railroad(railroad)) => {
            return layout_railroad(railroad, measure, options);
        }
        Some(FamilyModel::Cynefin(cynefin)) => {
            return layout_cynefin(cynefin, measure, options);
        }
        Some(FamilyModel::Wardley(wardley)) => {
            return layout_wardley(wardley, measure, options);
        }
        Some(FamilyModel::Venn(venn)) => {
            return layout_venn(venn, measure, options);
        }
        Some(FamilyModel::Fishbone(fishbone)) => {
            return layout_fishbone(fishbone, measure, options);
        }
        Some(FamilyModel::Tree(tree)) => {
            return layout_tree(tree, measure, options);
        }
        Some(FamilyModel::Timeline(timeline)) => {
            return layout_timeline(timeline, scene, measure, options);
        }
        Some(FamilyModel::Packet(packet)) => {
            return layout_packet(packet, measure, options);
        }
        Some(FamilyModel::Quadrant(quadrant)) => {
            return layout_quadrant(quadrant, measure, options);
        }
        Some(FamilyModel::Radar(radar)) => {
            return layout_radar(radar, measure, options);
        }
        Some(FamilyModel::Treemap(treemap)) => {
            return layout_treemap(treemap, measure, options);
        }
        Some(FamilyModel::Journey(journey)) => {
            return layout_journey(journey, measure, options);
        }
        Some(FamilyModel::Pie(pie)) => {
            return layout_pie(pie, measure, options);
        }
        Some(FamilyModel::Kanban(kanban)) => {
            return layout_kanban(kanban, measure, options);
        }
        Some(FamilyModel::XYChart(chart)) => {
            return layout_xychart(chart, measure, options);
        }
        Some(FamilyModel::Gantt(gantt)) => {
            return layout_gantt(gantt, measure, options);
        }
        Some(FamilyModel::Sankey(sankey)) => {
            return layout_sankey(sankey, measure, options);
        }
        Some(FamilyModel::GitGraph(git)) => {
            return layout_gitgraph(git, measure, options);
        }
        Some(FamilyModel::Block(block)) => {
            return layout_block(block, measure, options);
        }
        Some(FamilyModel::Architecture(architecture)) => {
            return layout_architecture(architecture, measure, options);
        }
        Some(FamilyModel::Mindmap(mindmap)) => {
            return layout_mindmap(mindmap, measure, options);
        }
        Some(FamilyModel::Sequence(sequence)) => {
            return layout_sequence(sequence, measure, options);
        }
        None => {}
    }
    if scene.nodes.is_empty() {
        return Layout {
            width: 0.0,
            height: 0.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            groups: Vec::new(),
            model: None,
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
    let c4_grid = (scene.family == "c4"
        && (scene.metadata.contains_key("c4_shape_in_row")
            || scene.metadata.contains_key("c4_boundary_in_row")))
    .then(|| c4_grid_centers(scene, &sizes, options));
    if let Some((grid_centers, _, _)) = &c4_grid {
        centers = grid_centers.clone();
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
    let mut width = if vertical { max_cross } else { primary_total } + options.margin * 2.0;
    let mut height = if vertical { primary_total } else { max_cross } + options.margin * 2.0;
    if let Some((_, grid_w, grid_h)) = &c4_grid {
        width = *grid_w;
        height = *grid_h;
    }
    let mut groups = {
        let by_id: HashMap<&str, usize> = placed
            .iter()
            .enumerate()
            .map(|(i, node)| (node.id.as_str(), i))
            .collect();
        layout_groups(scene, &placed, &by_id, options, &HashMap::new()).0
    };
    if scene.family == "agentflow" {
        for _ in 0..8 {
            if !shift_agentflow_sibling_groups(scene, &mut placed, &groups, options) {
                break;
            }
            groups = {
                let by_id: HashMap<&str, usize> = placed
                    .iter()
                    .enumerate()
                    .map(|(i, node)| (node.id.as_str(), i))
                    .collect();
                layout_groups(scene, &placed, &by_id, options, &HashMap::new()).0
            };
        }
        separate_agentflow_clusters(scene, &mut placed, &groups, options);
        let max_x = placed
            .iter()
            .map(|node| node.right())
            .chain(groups.iter().map(|group| group.x + group.w))
            .fold(0.0, f64::max);
        let max_y = placed
            .iter()
            .map(|node| node.bottom())
            .chain(groups.iter().map(|group| group.y + group.h))
            .fold(0.0, f64::max);
        width = width.max(max_x + options.margin);
        height = height.max(max_y + options.margin);
    }
    let by_id: HashMap<&str, usize> = placed
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    let mut edges = route_edges(scene, &placed, &by_id, &rank, vertical);
    if matches!(scene.family.as_str(), "agentflow" | "state") {
        edges.extend(route_group_edges(
            scene, &placed, &by_id, &groups, &rank, vertical,
        ));
    }
    if scene.family == "agentflow" {
        separate_agentflow_edges(
            &mut edges,
            &placed,
            &by_id,
            vertical,
            options.font_size * 2.0,
        );
    }
    if matches!(scene.family.as_str(), "c4" | "class" | "state") {
        avoid_edge_label_overlaps(&mut edges, &placed, options.font_size);
    }
    if scene.family == "c4" {
        for edge in &mut edges {
            let offset_x = edge
                .metadata
                .get("c4_offset_x")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0);
            let offset_y = edge
                .metadata
                .get("c4_offset_y")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0);
            if let Some(at) = edge.label_at {
                let moved = Point::new(at.x + offset_x, at.y + offset_y);
                edge.label_at = Some(moved);
                if let Some(label) = &edge.label {
                    let label_w = label.chars().count() as f64 * options.font_size * 0.62;
                    width = width.max(moved.x + label_w * 0.5 + options.margin);
                    height = height.max(moved.y + options.font_size * 2.0 + options.margin);
                }
            }
        }
    }
    let mut dimensions = (width, height);
    apply_subgraph_directions(
        scene,
        &mut placed,
        &mut edges,
        &mut groups,
        &mut dimensions,
        measure,
        options,
    );
    width = dimensions.0;
    height = dimensions.1;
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
            model: None,
        };
    }
    Layout {
        width,
        height: height.max(groups.iter().map(|g| g.y + g.h + 8.0).fold(0.0, f64::max)),
        nodes: placed,
        edges,
        groups,
        model: None,
    }
}

fn parse_layout_direction(value: &str) -> Option<Direction> {
    match value.trim().to_ascii_uppercase().as_str() {
        "TB" | "TD" => Some(Direction::TopDown),
        "BT" => Some(Direction::BottomTop),
        "LR" => Some(Direction::LeftRight),
        "RL" => Some(Direction::RightLeft),
        _ => None,
    }
}

fn apply_subgraph_directions(
    scene: &Scene,
    placed: &mut [PlacedNode],
    edges: &mut [RoutedEdge],
    groups: &mut [LaidGroup],
    dimensions: &mut (f64, f64),
    measure: Measure<'_>,
    options: Options,
) {
    let candidates: Vec<(usize, Direction)> = scene
        .groups
        .iter()
        .enumerate()
        .filter(|(_, group)| group.parent.is_none())
        .filter_map(|(index, group)| {
            let target = group
                .metadata
                .get("direction")
                .and_then(|value| parse_layout_direction(value))?;
            (target != scene.direction).then_some((index, target))
        })
        .collect();
    if candidates.is_empty() {
        return;
    }
    let node_ids: HashSet<&str> = scene.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut moved_any = false;
    for (group_index, target) in candidates {
        let group = &scene.groups[group_index];
        let members: HashSet<String> = group.members.iter().cloned().collect();
        if members.is_empty() {
            continue;
        }
        let crossing = scene.edges.iter().any(|edge| {
            if !node_ids.contains(edge.from.as_str()) || !node_ids.contains(edge.to.as_str()) {
                return false;
            }
            members.contains(&edge.from) != members.contains(&edge.to)
        });
        if crossing {
            continue;
        }
        let group_id = group.id.as_str();
        let mut temp_groups = Vec::new();
        for (index, candidate) in scene.groups.iter().enumerate() {
            let mut ancestor = candidate.parent.as_deref();
            let mut inside = index == group_index;
            while let Some(parent) = ancestor {
                if parent == group_id {
                    inside = true;
                    break;
                }
                ancestor = scene
                    .groups
                    .iter()
                    .find(|group| group.id == parent)
                    .and_then(|group| group.parent.as_deref());
            }
            if inside {
                let mut cloned = candidate.clone();
                if index == group_index {
                    cloned.metadata.remove("direction");
                }
                temp_groups.push(cloned);
            }
        }
        let temp_scene = Scene {
            family: "flowchart".to_owned(),
            direction: target,
            title: None,
            metadata: BTreeMap::new(),
            directives: Vec::new(),
            nodes: scene
                .nodes
                .iter()
                .filter(|node| members.contains(&node.id))
                .cloned()
                .collect(),
            edges: scene
                .edges
                .iter()
                .filter(|edge| members.contains(&edge.from) && members.contains(&edge.to))
                .cloned()
                .collect(),
            groups: temp_groups,
            styles: Vec::new(),
            class_defs: BTreeMap::new(),
            model: None,
        };
        let local = layout(&temp_scene, &mut *measure, options);
        let mut local_min_x = f64::INFINITY;
        let mut local_min_y = f64::INFINITY;
        let mut local_max_x = f64::NEG_INFINITY;
        let mut local_max_y = f64::NEG_INFINITY;
        let mut include = |x: f64, y: f64| {
            local_min_x = local_min_x.min(x);
            local_min_y = local_min_y.min(y);
            local_max_x = local_max_x.max(x);
            local_max_y = local_max_y.max(y);
        };
        for node in &local.nodes {
            include(node.x, node.y);
            include(node.x + node.w, node.y + node.h);
        }
        for group in &local.groups {
            include(group.x, group.y);
            include(group.x + group.w, group.y + group.h);
        }
        for edge in &local.edges {
            for point in &edge.points {
                include(point.x, point.y);
            }
            if let Some(point) = edge.label_at {
                include(point.x, point.y);
            }
        }
        if !local_min_x.is_finite() {
            continue;
        }
        let mut current_bottom = 0.0f64;
        for node in placed.iter() {
            current_bottom = current_bottom.max(node.y + node.h);
        }
        for group in groups.iter() {
            current_bottom = current_bottom.max(group.y + group.h);
        }
        for edge in edges.iter() {
            for point in &edge.points {
                current_bottom = current_bottom.max(point.y);
            }
        }
        let gap = options.rank_gap * 0.5 + options.group_pad * 2.0;
        let dx = options.margin - local_min_x;
        let dy = current_bottom + gap - local_min_y;
        for local_node in &local.nodes {
            if let Some(node) = placed.iter_mut().find(|node| node.id == local_node.id) {
                node.x = local_node.x + dx;
                node.y = local_node.y + dy;
            }
        }
        for local_group in &local.groups {
            if let Some(group) = groups.iter_mut().find(|group| group.id == local_group.id) {
                group.x = local_group.x + dx;
                group.y = local_group.y + dy;
                group.w = local_group.w;
                group.h = local_group.h;
            }
        }
        let internal: Vec<usize> = edges
            .iter()
            .enumerate()
            .filter(|(_, edge)| members.contains(&edge.from) && members.contains(&edge.to))
            .map(|(index, _)| index)
            .collect();
        for (index, local_edge) in internal.into_iter().zip(local.edges.iter()) {
            let edge = &mut edges[index];
            edge.points = local_edge
                .points
                .iter()
                .map(|point| Point::new(point.x + dx, point.y + dy))
                .collect();
            edge.label_at = local_edge
                .label_at
                .map(|point| Point::new(point.x + dx, point.y + dy));
        }
        moved_any = true;
    }
    if !moved_any {
        return;
    }
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut include = |x: f64, y: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    };
    for node in placed.iter() {
        include(node.x, node.y);
        include(node.x + node.w, node.y + node.h);
    }
    for group in groups.iter() {
        include(group.x, group.y);
        include(group.x + group.w, group.y + group.h);
    }
    for edge in edges.iter() {
        for point in &edge.points {
            include(point.x, point.y);
        }
        if let Some(point) = edge.label_at {
            include(point.x, point.y);
        }
    }
    let shift_x = options.margin - min_x;
    let shift_y = options.margin - min_y;
    for node in placed.iter_mut() {
        node.x += shift_x;
        node.y += shift_y;
    }
    for group in groups.iter_mut() {
        group.x += shift_x;
        group.y += shift_y;
    }
    for edge in edges.iter_mut() {
        for point in &mut edge.points {
            point.x += shift_x;
            point.y += shift_y;
        }
        if let Some(point) = &mut edge.label_at {
            point.x += shift_x;
            point.y += shift_y;
        }
    }
    dimensions.0 = max_x + shift_x + options.margin;
    dimensions.1 = max_y + shift_y + options.margin;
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
    let trends = map
        .nodes
        .iter()
        .filter_map(|node| {
            node.trend.map(|(x, y)| LaidWardleyTrend {
                points: [point(node.visibility, node.evolution), point(y, x)],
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
        model: Some(FamilyLayout::Wardley(WardleyLayout {
            map_x,
            map_y,
            map_w,
            map_h,
            stages,
            nodes,
            links,
            pipelines,
            evolutions,
            trends,
            notes,
            annotations,
            annotation_box,
            forces,
        })),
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
        model: Some(FamilyLayout::Cynefin(CynefinLayout {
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
        })),
    }
}

struct RailroadFrag {
    w: f64,
    h: f64,
    boxes: Vec<LaidRailroadBox>,
    paths: Vec<LaidRailroadPath>,
    dots: Vec<LaidRailroadDot>,
    badges: Vec<LaidRailroadBadge>,
}

impl RailroadFrag {
    fn new(w: f64, h: f64) -> Self {
        Self {
            w,
            h,
            boxes: Vec::new(),
            paths: Vec::new(),
            dots: Vec::new(),
            badges: Vec::new(),
        }
    }

    fn shift(&mut self, dx: f64, dy: f64) {
        for entry in &mut self.boxes {
            entry.x += dx;
            entry.y += dy;
        }
        for path in &mut self.paths {
            for point in &mut path.points {
                point.x += dx;
                point.y += dy;
            }
        }
        for dot in &mut self.dots {
            dot.x += dx;
            dot.y += dy;
        }
        for badge in &mut self.badges {
            badge.x += dx;
            badge.y += dy;
        }
    }

    fn push(&mut self, mut other: Self) {
        self.boxes.append(&mut other.boxes);
        self.paths.append(&mut other.paths);
        self.dots.append(&mut other.dots);
        self.badges.append(&mut other.badges);
    }
}

fn railroad_box_frag(
    label: &str,
    kind: RailroadBoxKind,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    options: Options,
) -> RailroadFrag {
    let (text_w, _) = measure(label, options.font_size);
    let pad_x = options.font_size * 0.85;
    let w = (text_w + pad_x * 2.0).max(options.font_size * 2.4);
    let h = options.font_size + options.node_pad_y * 2.0;
    let mut frag = RailroadFrag::new(w, h);
    frag.boxes.push(LaidRailroadBox {
        x: 0.0,
        y: 0.0,
        w,
        h,
        label: label.to_owned(),
        kind,
    });
    frag
}

fn railroad_sequence(frags: Vec<RailroadFrag>, options: Options) -> RailroadFrag {
    if frags.is_empty() {
        let h = options.font_size + options.node_pad_y * 2.0;
        let w = options.font_size * 1.2;
        let mut frag = RailroadFrag::new(w, h);
        frag.paths.push(LaidRailroadPath {
            points: vec![Point::new(0.0, h / 2.0), Point::new(w, h / 2.0)],
            arrow: false,
        });
        return frag;
    }
    let max_h = frags.iter().map(|frag| frag.h).fold(0.0, f64::max);
    let gap = options.font_size * 0.85;
    let baseline = max_h / 2.0;
    let mut out = RailroadFrag::new(0.0, max_h);
    let mut x = 0.0;
    for (index, mut frag) in frags.into_iter().enumerate() {
        if index > 0 {
            out.paths.push(LaidRailroadPath {
                points: vec![Point::new(x, baseline), Point::new(x + gap, baseline)],
                arrow: false,
            });
            x += gap;
        }
        let y_off = (max_h - frag.h) / 2.0;
        frag.shift(x, y_off);
        x += frag.w;
        out.push(frag);
    }
    out.w = x;
    out
}

fn railroad_choice(frags: Vec<RailroadFrag>, options: Options) -> RailroadFrag {
    if frags.is_empty() {
        return railroad_sequence(Vec::new(), options);
    }
    if frags.len() == 1 {
        return frags.into_iter().next().unwrap();
    }
    let max_w = frags.iter().map(|frag| frag.w).fold(0.0, f64::max);
    let v_gap = options.font_size * 1.1;
    let branch_pad = options.font_size * 1.15;
    // Branch trunks stay outside the child boxes; otherwise the boxes cover
    // the fork and alternatives look like stacked cards without connectors.
    let trunk_x = branch_pad * 0.5;
    let total_h = frags.iter().map(|frag| frag.h).sum::<f64>() + v_gap * (frags.len() - 1) as f64;
    let baseline = total_h / 2.0;
    let total_w = max_w + branch_pad * 2.0;
    let mut out = RailroadFrag::new(total_w, total_h);
    let mut y = 0.0;
    for mut frag in frags {
        let child_h = frag.h;
        let child_x = branch_pad + (max_w - frag.w) / 2.0;
        let child_cy = y + child_h / 2.0;
        out.paths.push(LaidRailroadPath {
            points: vec![
                Point::new(0.0, baseline),
                Point::new(trunk_x, baseline),
                Point::new(trunk_x, child_cy),
                Point::new(child_x, child_cy),
            ],
            arrow: false,
        });
        out.paths.push(LaidRailroadPath {
            points: vec![
                Point::new(child_x + frag.w, child_cy),
                Point::new(total_w - trunk_x, child_cy),
                Point::new(total_w - trunk_x, baseline),
                Point::new(total_w, baseline),
            ],
            arrow: false,
        });
        frag.shift(child_x, y);
        out.push(frag);
        y += child_h + v_gap;
    }
    out
}

fn railroad_wrap(
    mut child: RailroadFrag,
    skip: bool,
    loop_back: bool,
    badge: Option<String>,
    options: Options,
) -> RailroadFrag {
    let pad = options.font_size * 0.65;
    let lane = options.font_size * 1.1;
    let total_w = child.w + pad * 2.0;
    let total_h = child.h + lane * 2.0;
    let baseline = total_h / 2.0;
    let child_right = pad + child.w;
    child.shift(pad, lane);
    let mut out = RailroadFrag::new(total_w, total_h);
    out.push(child);
    out.paths.push(LaidRailroadPath {
        points: vec![Point::new(0.0, baseline), Point::new(pad, baseline)],
        arrow: false,
    });
    out.paths.push(LaidRailroadPath {
        points: vec![
            Point::new(child_right, baseline),
            Point::new(total_w, baseline),
        ],
        arrow: false,
    });
    let trunk_left = pad * 0.5;
    let trunk_right = total_w - pad * 0.5;
    if skip {
        out.paths.push(LaidRailroadPath {
            points: vec![
                Point::new(trunk_left, baseline),
                Point::new(trunk_left, 0.0),
                Point::new(trunk_right, 0.0),
                Point::new(trunk_right, baseline),
            ],
            arrow: false,
        });
    }
    if loop_back {
        out.paths.push(LaidRailroadPath {
            points: vec![
                Point::new(trunk_right, baseline),
                Point::new(trunk_right, total_h),
                Point::new(trunk_left, total_h),
                Point::new(trunk_left, baseline),
            ],
            arrow: true,
        });
    }
    if let Some(text) = badge {
        out.badges.push(LaidRailroadBadge {
            x: total_w / 2.0,
            y: total_h - lane * 0.5,
            text,
        });
    }
    out
}

fn railroad_repeat_badge(min: usize, max: Option<usize>) -> String {
    match max {
        Some(max) if min == max => format!("×{min}"),
        Some(max) => format!("{min}–{max}×"),
        None if min == 0 => "0+×".to_owned(),
        None => format!("{min}+×"),
    }
}

fn railroad_frag(
    expr: &crate::RailroadExpr,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    options: Options,
) -> RailroadFrag {
    use crate::RailroadExpr;
    match expr {
        RailroadExpr::Terminal(text) => railroad_box_frag(
            if text.is_empty() { "\"\"" } else { text },
            RailroadBoxKind::Terminal,
            measure,
            options,
        ),
        RailroadExpr::Nonterminal(name) => {
            railroad_box_frag(name, RailroadBoxKind::Nonterminal, measure, options)
        }
        RailroadExpr::Special(text) => railroad_box_frag(
            if text.is_empty() { "?" } else { text },
            RailroadBoxKind::Special,
            measure,
            options,
        ),
        RailroadExpr::Sequence(items) => {
            let mut frags = Vec::new();
            for item in items {
                frags.push(railroad_frag(item, measure, options));
            }
            railroad_sequence(frags, options)
        }
        RailroadExpr::Choice(items) => {
            let mut frags = Vec::new();
            for item in items {
                frags.push(railroad_frag(item, measure, options));
            }
            railroad_choice(frags, options)
        }
        RailroadExpr::Optional(inner) => {
            let child = railroad_frag(inner, measure, options);
            railroad_wrap(child, true, false, None, options)
        }
        RailroadExpr::ZeroOrMore(inner) => {
            let child = railroad_frag(inner, measure, options);
            railroad_wrap(child, true, true, None, options)
        }
        RailroadExpr::OneOrMore(inner) => {
            let child = railroad_frag(inner, measure, options);
            railroad_wrap(child, false, true, None, options)
        }
        RailroadExpr::Repeat { expr, min, max } => {
            let child = railroad_frag(expr, measure, options);
            let min_value = min.unwrap_or(0);
            if min_value == 1 && max.is_none() {
                return railroad_wrap(child, false, true, None, options);
            }
            if min_value == 0 && max.is_none() {
                return railroad_wrap(child, true, true, None, options);
            }
            if min_value == 1 && *max == Some(1) {
                return child;
            }
            let skip = min_value == 0;
            let badge = railroad_repeat_badge(min_value, *max);
            railroad_wrap(child, skip, true, Some(badge), options)
        }
        RailroadExpr::Difference { left, right } => {
            let left = railroad_frag(left, measure, options);
            let right = railroad_frag(right, measure, options);
            let minus = railroad_box_frag("−", RailroadBoxKind::Special, measure, options);
            railroad_sequence(vec![left, minus, right], options)
        }
        RailroadExpr::Predicate { positive, expr } => {
            let marker = railroad_box_frag(
                if *positive { "&" } else { "!" },
                RailroadBoxKind::Special,
                measure,
                options,
            );
            let child = railroad_frag(expr, measure, options);
            railroad_sequence(vec![marker, child], options)
        }
    }
}

fn timeline_wrap(
    text: &str,
    max_width: f64,
    size: f64,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if !current.is_empty() && measure(&candidate, size).0 > max_width {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
            } else {
                current = candidate;
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn layout_journey(journey: &crate::Journey, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Journey(JourneyLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            sections: Vec::new(),
            cards: Vec::new(),
            guides: Vec::new(),
            legend: Vec::new(),
            axis_start: Point::new(margin, margin),
            axis_end: Point::new(margin, margin),
        })),
    };
    if journey.steps.is_empty() {
        return empty();
    }
    let name_size = (font * 0.9).max(10.0);
    let name_lh = name_size * 1.45;
    let section_size = (font * 0.88).max(9.5);
    let legend_size = (font * 0.86).max(9.5);
    let legend_lh = legend_size * 1.7;
    let score_size = (font * 0.78).max(9.0);
    let face_radius = (font * 0.85).max(9.0);
    let dot_radius = (font * 0.28).max(3.0);
    let dot_gap = (font * 0.35).max(2.0);
    let gap = (font * 0.9).max(8.0);
    let pad = (font * 0.65).max(6.0);
    let card_max = font * 12.0;
    let card_min = (font * 6.5).max(72.0);
    let raw_max = journey
        .steps
        .iter()
        .map(|step| measure(&step.name, name_size).0 + pad * 2.0)
        .fold(card_min, f64::max);
    let card_w = raw_max.min(card_max.max(card_min)).max(card_min);
    let wrap_width = (card_w - pad * 2.0).max(1.0);
    let per_row =
        (((card_w - pad * 2.0 + dot_gap) / (dot_radius * 2.0 + dot_gap)).floor() as usize).max(1);
    let name_blocks: Vec<Vec<String>> = journey
        .steps
        .iter()
        .map(|step| timeline_wrap(&step.name, wrap_width, name_size, &mut measure))
        .collect();
    let max_lines = name_blocks.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let max_dot_rows = journey
        .steps
        .iter()
        .map(|step| {
            if step.actors.is_empty() {
                0
            } else {
                step.actors.len().div_ceil(per_row)
            }
        })
        .max()
        .unwrap_or(0);
    let dot_row_h = dot_radius * 2.0 + dot_gap;
    let actor_area = if max_dot_rows > 0 {
        max_dot_rows as f64 * dot_row_h + gap * 0.4
    } else {
        0.0
    };
    let card_h = (pad * 2.0 + actor_area + max_lines as f64 * name_lh).max(font * 3.6);
    let band_header = (section_size * 1.9).max(font * 1.6);
    let band_pad = pad * 0.7;
    let card_y = margin + band_header;
    let step_count = journey.steps.len();
    let task_w = step_count as f64 * card_w + step_count.saturating_sub(1) as f64 * gap;
    let max_actor_w = journey
        .actors
        .iter()
        .map(|actor| measure(actor, legend_size).0)
        .fold(0.0, f64::max);
    let legend_w = if journey.actors.is_empty() {
        0.0
    } else {
        dot_radius * 2.0 + font * 0.4 + max_actor_w
    };
    let score_w = score_size * 1.7;
    let task_x = margin + legend_w + if legend_w > 0.0 { gap * 0.8 } else { 0.0 } + score_w;
    let task_right = task_x + task_w;
    let mut legend = Vec::new();
    let mut legend_bottom = margin;
    if !journey.actors.is_empty() {
        let mut y = margin + legend_size * 0.7;
        for (index, actor) in journey.actors.iter().enumerate() {
            let dot_x = margin + dot_radius;
            let text_x = margin + dot_radius * 2.0 + font * 0.4;
            legend.push(LaidJourneyLegendItem {
                actor: actor.clone(),
                hue: index % 5,
                dot_x,
                dot_y: y,
                dot_radius,
                text: LaidJourneyText {
                    text: actor.clone(),
                    x: text_x,
                    y,
                    size: legend_size,
                },
            });
            legend_bottom = y + legend_size * 0.55;
            y += legend_lh;
        }
    }
    let mut section_ranges = vec![(f64::INFINITY, f64::NEG_INFINITY); journey.sections.len()];
    for (index, step) in journey.steps.iter().enumerate() {
        if let Some(section) = step.section
            && let Some(range) = section_ranges.get_mut(section)
        {
            let x = task_x + index as f64 * (card_w + gap);
            range.0 = range.0.min(x);
            range.1 = range.1.max(x + card_w);
        }
    }
    let mut sections = Vec::new();
    for (index, label) in journey.sections.iter().enumerate() {
        let (x0, x1) = section_ranges[index];
        if !x0.is_finite() || x1 <= x0 {
            continue;
        }
        let x = x0 - band_pad;
        let w = (x1 + band_pad) - x;
        let y = margin;
        let h = band_header + card_h + band_pad;
        let size = fit_font_size(
            label,
            (w - band_pad * 2.0).max(1.0),
            section_size,
            &mut measure,
        );
        let (label_w, _) = measure(label, size);
        sections.push(LaidJourneySection {
            label: LaidJourneyText {
                text: label.clone(),
                x: x + (w - label_w) / 2.0,
                y: y + band_header * 0.5,
                size,
            },
            hue: index % 5,
            x,
            y,
            w,
            h,
        });
    }
    let band_bottom = margin + band_header + card_h + band_pad;
    let axis_y = band_bottom + font * 1.1;
    let face_offset = font * 2.0;
    let level_gap = font * 2.4;
    let mut guides = Vec::new();
    for score in (1..=5usize).rev() {
        let y = axis_y + face_offset + (5 - score) as f64 * level_gap;
        let text = score.to_string();
        let (label_w, _) = measure(&text, score_size);
        guides.push(LaidJourneyGuide {
            x1: task_x - gap * 0.3,
            x2: task_right,
            y,
            label: LaidJourneyText {
                text,
                x: task_x - score_w + (score_w - label_w) / 2.0,
                y,
                size: score_size,
            },
        });
    }
    let mut cards = Vec::new();
    for (index, step) in journey.steps.iter().enumerate() {
        let x = task_x + index as f64 * (card_w + gap);
        let center = x + card_w / 2.0;
        let hue = step.actors.first().map_or(index % 5, |actor| actor % 5);
        let mut actor_dots = Vec::new();
        for (position, actor) in step.actors.iter().enumerate() {
            let row = position / per_row;
            let col = position % per_row;
            let count_in_row = (step.actors.len() - row * per_row).min(per_row);
            let row_w = count_in_row as f64 * dot_radius * 2.0
                + count_in_row.saturating_sub(1) as f64 * dot_gap;
            let start_x = x + (card_w - row_w) / 2.0 + dot_radius;
            actor_dots.push(LaidJourneyDot {
                x: start_x + col as f64 * (dot_radius * 2.0 + dot_gap),
                y: card_y + pad + dot_radius + row as f64 * dot_row_h,
                radius: dot_radius,
                hue: actor % 5,
            });
        }
        let lines = &name_blocks[index];
        let block_h = lines.len() as f64 * name_lh;
        let start_y = card_y + pad + actor_area + (max_lines as f64 * name_lh - block_h) / 2.0;
        let name_lines = lines
            .iter()
            .enumerate()
            .map(|(line_index, line)| {
                let (line_w, _) = measure(line, name_size);
                LaidJourneyText {
                    text: line.clone(),
                    x: x + (card_w - line_w) / 2.0,
                    y: start_y + name_lh * (line_index as f64 + 0.5),
                    size: name_size,
                }
            })
            .collect();
        let score = step.score.clamp(1.0, 5.0);
        let face_x = center;
        let face_y = axis_y + face_offset + (5.0 - score) * level_gap;
        let face_hue = if score >= 4.0 {
            3
        } else if score >= 3.0 {
            2
        } else {
            5
        };
        cards.push(LaidJourneyCard {
            step_index: index,
            hue,
            x,
            y: card_y,
            w: card_w,
            h: card_h,
            name_lines,
            actor_dots,
            face_x,
            face_y,
            face_radius,
            face_hue,
            score,
        });
    }
    let axis_start = Point::new(task_x - gap * 0.4, axis_y);
    let axis_end = Point::new(task_right + font * 1.4, axis_y);
    let total_w = task_right + font * 2.0 + margin;
    let bottom = axis_y + face_offset + 4.0 * level_gap + face_radius + margin;
    let total_h = bottom.max(legend_bottom + margin);
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Journey(JourneyLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            sections,
            cards,
            guides,
            legend,
            axis_start,
            axis_end,
        })),
    }
}

fn treemap_format(value: f64, format: &str) -> String {
    let mut spec = format.trim();
    let mut prefix = "";
    let mut suffix = "";
    let mut percent = false;
    if let Some(rest) = spec.strip_prefix('$') {
        prefix = "$";
        spec = rest;
    }
    if let Some(rest) = spec.strip_suffix('%') {
        percent = true;
        suffix = "%";
        spec = rest;
    }
    let grouping = spec.contains(',');
    let precision = spec
        .find('.')
        .and_then(|dot| spec[dot + 1..].chars().next())
        .and_then(|ch| ch.to_digit(10));
    let integer_spec = spec.contains('0') && !spec.contains('.');
    let scaled = if percent { value * 100.0 } else { value };
    let decimals = if let Some(precision) = precision {
        Some(precision as usize)
    } else if integer_spec {
        Some(0)
    } else {
        None
    };
    let mut number = match decimals {
        Some(decimals) => format!("{scaled:.decimals$}"),
        None => format!("{scaled}"),
    };
    if grouping {
        let rebuilt = {
            let (integer, fraction) = number
                .split_once('.')
                .map_or((number.as_str(), None), |(integer, fraction)| {
                    (integer, Some(fraction))
                });
            let (sign, digits) = integer
                .strip_prefix('-')
                .map_or(("", integer), |digits| ("-", digits));
            let mut grouped = String::new();
            for (index, ch) in digits.chars().enumerate() {
                if index > 0 && (digits.len() - index) % 3 == 0 {
                    grouped.push(',');
                }
                grouped.push(ch);
            }
            let mut text = format!("{sign}{grouped}");
            if let Some(fraction) = fraction {
                text.push('.');
                text.push_str(fraction);
            }
            text
        };
        number = rebuilt;
    }
    format!("{prefix}{number}{suffix}")
}

fn treemap_worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    let (lo, hi) = row.iter().fold((f64::MAX, 0.0f64), |(lo, hi), &value| {
        (lo.min(value), hi.max(value))
    });
    (side * side * hi / (sum * sum)).max(sum * sum / (side * side * lo))
}

fn treemap_squarify(values: &[f64], rect: (f64, f64, f64, f64)) -> Vec<(f64, f64, f64, f64)> {
    let total: f64 = values.iter().sum();
    let area = (rect.2 - rect.0).max(0.0) * (rect.3 - rect.1).max(0.0);
    if total <= 0.0 || area <= 0.0 {
        return vec![rect; values.len()];
    }
    let scale = area / total;
    let areas: Vec<f64> = values.iter().map(|value| value * scale).collect();
    let mut out = Vec::with_capacity(areas.len());
    let mut index = 0usize;
    let (mut x0, mut y0, x1, y1) = rect;
    while index < areas.len() {
        let side = (x1 - x0).min(y1 - y0);
        let mut end = index + 1;
        while end < areas.len()
            && treemap_worst(&areas[index..=end], side) <= treemap_worst(&areas[index..end], side)
        {
            end += 1;
        }
        let sum: f64 = areas[index..end].iter().sum();
        let across = x1 - x0 >= y1 - y0;
        let thickness = sum / if across { y1 - y0 } else { x1 - x0 };
        let mut at = if across { y0 } else { x0 };
        for value in &areas[index..end] {
            let length = value / thickness;
            out.push(if across {
                (x0, at, x0 + thickness, at + length)
            } else {
                (at, y0, at + length, y0 + thickness)
            });
            at += length;
        }
        if across {
            x0 += thickness;
        } else {
            y0 += thickness;
        }
        index = end;
    }
    out
}

struct TreemapPlaced {
    item: usize,
    depth: usize,
    rect: (f64, f64, f64, f64),
    hue: usize,
}

#[allow(clippy::too_many_arguments)]
fn treemap_place_children(
    items: &[crate::TreemapItem],
    children: &[usize],
    area: (f64, f64, f64, f64),
    depth: usize,
    root_hue: usize,
    gap: f64,
    header_h: f64,
    inner_pad: f64,
    placed: &mut Vec<TreemapPlaced>,
) {
    let mut kids: Vec<usize> = children
        .iter()
        .copied()
        .filter(|&index| items[index].value > 0.0)
        .collect();
    kids.sort_by(|a, b| items[*b].value.total_cmp(&items[*a].value));
    if kids.is_empty() || area.2 - area.0 < 1.0 || area.3 - area.1 < 1.0 {
        return;
    }
    let values: Vec<f64> = kids.iter().map(|&index| items[index].value).collect();
    let raw = treemap_squarify(&values, area);
    for (&item_index, rect) in kids.iter().zip(raw) {
        let visual = (
            rect.0 + gap / 2.0,
            rect.1 + gap / 2.0,
            rect.2 - gap / 2.0,
            rect.3 - gap / 2.0,
        );
        if visual.2 <= visual.0 || visual.3 <= visual.1 {
            continue;
        }
        let hue = items[item_index].hue.unwrap_or(root_hue);
        placed.push(TreemapPlaced {
            item: item_index,
            depth,
            rect: visual,
            hue,
        });
        if !items[item_index].children.is_empty() {
            let child_area = (
                visual.0 + inner_pad,
                visual.1 + header_h,
                visual.2 - inner_pad,
                visual.3 - inner_pad,
            );
            treemap_place_children(
                items,
                &items[item_index].children,
                child_area,
                depth + 1,
                root_hue,
                gap,
                header_h,
                inner_pad,
                placed,
            );
        }
    }
}

fn layout_treemap(treemap: &crate::Treemap, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let node_width = treemap.node_width.unwrap_or(100.0).max(20.0);
    let node_height = treemap.node_height.unwrap_or(40.0).max(12.0);
    let canvas_w = node_width * 6.0;
    let canvas_h = node_height * 9.0;
    let diagram_pad = treemap.diagram_padding.unwrap_or(8.0).clamp(0.0, 320.0);
    let gap = treemap.padding.unwrap_or(10.0).clamp(0.0, 40.0);
    let label_size = treemap.label_font_size.unwrap_or((font * 1.05).max(10.0));
    let value_size = treemap.value_font_size.unwrap_or((font * 0.86).max(9.0));
    let header_h = (label_size * 1.9).max(font * 1.8);
    let inner_pad = (gap * 0.5).max(2.0);
    let mut placed = Vec::new();
    let mut roots: Vec<(usize, usize)> = treemap
        .roots
        .iter()
        .enumerate()
        .map(|(order, &item)| (item, order % 5))
        .collect();
    roots.sort_by(|a, b| {
        treemap.items[b.0]
            .value
            .total_cmp(&treemap.items[a.0].value)
    });
    if !roots.is_empty() {
        let values: Vec<f64> = roots
            .iter()
            .map(|(item, _)| treemap.items[*item].value)
            .collect();
        let raw = treemap_squarify(
            &values,
            (
                diagram_pad,
                diagram_pad,
                diagram_pad + canvas_w,
                diagram_pad + canvas_h,
            ),
        );
        for ((item_index, root_hue), rect) in roots.into_iter().zip(raw) {
            let visual = (
                rect.0 + gap / 2.0,
                rect.1 + gap / 2.0,
                rect.2 - gap / 2.0,
                rect.3 - gap / 2.0,
            );
            if visual.2 <= visual.0 || visual.3 <= visual.1 {
                continue;
            }
            let hue = treemap.items[item_index].hue.unwrap_or(root_hue);
            placed.push(TreemapPlaced {
                item: item_index,
                depth: 0,
                rect: visual,
                hue,
            });
            if !treemap.items[item_index].children.is_empty() {
                let child_area = (
                    visual.0 + inner_pad,
                    visual.1 + header_h,
                    visual.2 - inner_pad,
                    visual.3 - inner_pad,
                );
                treemap_place_children(
                    &treemap.items,
                    &treemap.items[item_index].children,
                    child_area,
                    1,
                    root_hue,
                    gap,
                    header_h,
                    inner_pad,
                    &mut placed,
                );
            }
        }
    }
    let mut cells = Vec::new();
    for placed in placed {
        let item = &treemap.items[placed.item];
        let (x0, y0, x1, y1) = placed.rect;
        let w = x1 - x0;
        let h = y1 - y0;
        let has_children = !item.children.is_empty();
        let inset = (gap * 0.5).max(font * 0.45).min(w.min(h) * 0.25);
        let avail_w = (w - inset * 2.0).max(0.0);
        let value_label = if treemap.show_values {
            let formatted = treemap_format(item.value, &treemap.value_format);
            (!formatted.is_empty()).then_some(formatted)
        } else {
            None
        };
        let mut name_text = None;
        let mut value_text = None;
        if avail_w > 1.0 && h - inset * 2.0 > 1.0 {
            if has_children {
                let center_y = y0 + (header_h.min(h) * 0.5);
                let mut value_slot = None;
                let mut name_avail = avail_w;
                if let Some(text) = &value_label {
                    let value_w = measure(text, value_size).0;
                    if value_w <= avail_w * 0.45 {
                        name_avail = (avail_w - value_w - gap * 0.5).max(0.0);
                        value_slot = Some((text.clone(), value_w));
                    }
                }
                if name_avail < label_size * 1.2 && value_slot.is_some() {
                    value_slot = None;
                    name_avail = avail_w;
                }
                if name_avail > 1.0 {
                    let size = fit_font_size(&item.name, name_avail, label_size, &mut measure);
                    let width = measure(&item.name, size).0;
                    if size >= 6.0 && width <= name_avail + 0.5 {
                        name_text = Some(LaidTreemapText {
                            text: item.name.clone(),
                            x: x0 + inset,
                            y: center_y,
                            size,
                        });
                    }
                }
                if let Some((text, width)) = value_slot
                    && (name_text.is_some() || name_avail <= 1.0)
                {
                    value_text = Some(LaidTreemapText {
                        text,
                        x: x0 + w - inset - width,
                        y: center_y,
                        size: value_size,
                    });
                }
            } else {
                let name_size = fit_font_size(&item.name, avail_w, label_size, &mut measure);
                let name_width = measure(&item.name, name_size).0;
                let name_fits = name_size >= 6.0 && name_width <= avail_w + 0.5;
                let mut value_slot = value_label.and_then(|text| {
                    let size = fit_font_size(&text, avail_w, value_size, &mut measure);
                    let width = measure(&text, size).0;
                    (size >= 6.0 && width <= avail_w + 0.5).then_some((text, size, width))
                });
                let name_lh = name_size * 1.5;
                let value_lh = value_slot.as_ref().map_or(0.0, |(_, size, _)| size * 1.5);
                let avail_h = h - inset * 2.0;
                if name_fits && value_slot.is_some() && avail_h < name_lh + value_lh + 1.0 {
                    value_slot = None;
                }
                if name_fits {
                    let name_y = y0 + inset + name_lh / 2.0;
                    name_text = Some(LaidTreemapText {
                        text: item.name.clone(),
                        x: x0 + inset,
                        y: name_y,
                        size: name_size,
                    });
                    if let Some((text, size, _width)) = value_slot {
                        let value_y = if avail_h >= name_lh + value_lh + font * 1.6 {
                            y1 - inset - value_lh / 2.0
                        } else {
                            name_y + name_lh / 2.0 + value_lh / 2.0
                        };
                        value_text = Some(LaidTreemapText {
                            text,
                            x: x0 + inset,
                            y: value_y,
                            size,
                        });
                    }
                } else if avail_h >= value_lh
                    && let Some((text, size, _)) = value_slot
                {
                    value_text = Some(LaidTreemapText {
                        text,
                        x: x0 + inset,
                        y: y0 + inset + value_lh / 2.0,
                        size,
                    });
                }
            }
        }
        cells.push(LaidTreemapCell {
            item: placed.item,
            depth: placed.depth,
            hue: placed.hue,
            stroke_hue: item.stroke_hue,
            has_children,
            x: x0,
            y: y0,
            w,
            h,
            name: name_text,
            value: value_text,
        });
    }
    Layout {
        width: (canvas_w + diagram_pad * 2.0).max(1.0),
        height: (canvas_h + diagram_pad * 2.0).max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Treemap(TreemapLayout {
            x: diagram_pad,
            y: diagram_pad,
            w: canvas_w,
            h: canvas_h,
            border_width: treemap.border_width.unwrap_or(1.0).clamp(0.0, 8.0),
            cells,
        })),
    }
}

fn layout_radar(radar: &crate::Radar, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let axis_size = (font * 0.86).max(9.0);
    let axis_line_h = axis_size * 1.42;
    let legend_size = (font * 0.86).max(9.5);
    let legend_dot = (font * 0.26).max(2.5);
    let (ml, mt, mr, mb) = radar
        .margins
        .map(|[top, right, bottom, left]| (left, top, right, bottom))
        .unwrap_or((
            options.margin,
            options.margin,
            options.margin,
            options.margin,
        ));
    let empty = || Layout {
        width: (ml + mr).max(1.0),
        height: (mt + mb).max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Radar(RadarLayout {
            x: ml,
            y: mt,
            w: 1.0,
            h: 1.0,
            center: Point::new(ml, mt),
            radius: 0.0,
            polygon: radar.polygon,
            ticks: radar.ticks,
            rings: Vec::new(),
            axes: Vec::new(),
            curves: Vec::new(),
            legend: Vec::new(),
            show_legend: radar.show_legend,
        })),
    };
    if radar.axes.len() < 3 {
        return empty();
    }
    let radius = if let (Some(width), Some(height)) = (radar.width, radar.height) {
        ((width - ml - mr).min(height - mt - mb) / 2.0).max(font * 4.0)
    } else {
        (font * 10.5).max(110.0)
    };
    let n = radar.axes.len();
    let direction = |index: usize| {
        let angle = -FRAC_PI_2 + TAU * index as f64 / n as f64;
        (angle.cos(), angle.sin())
    };
    let low = radar.min.unwrap_or(0.0);
    let data_high = radar
        .curves
        .iter()
        .flat_map(|curve| curve.values.iter())
        .map(|value| value.value)
        .fold(f64::NEG_INFINITY, f64::max);
    let mut high = radar.max.unwrap_or(if data_high.is_finite() {
        data_high
    } else {
        low + 1.0
    });
    if high <= low {
        high = low + 1.0;
    }
    let scale = |value: f64| ((value - low) / (high - low)).clamp(0.0, 1.0);
    let ring_at = |ring_radius: f64| -> Vec<Point> {
        if radar.polygon {
            (0..n)
                .map(|index| {
                    let (dx, dy) = direction(index);
                    Point::new(dx * ring_radius, dy * ring_radius)
                })
                .collect()
        } else {
            (0..48)
                .map(|index| {
                    let angle = TAU * index as f64 / 48.0;
                    Point::new(angle.cos() * ring_radius, angle.sin() * ring_radius)
                })
                .collect()
        }
    };
    let ticks = radar.ticks.max(1);
    let rings: Vec<Vec<Point>> = (1..=ticks)
        .map(|tick| ring_at(radius * tick as f64 / ticks as f64))
        .collect();
    let mut min_x = -radius;
    let mut max_x = radius;
    let mut min_y = -radius;
    let mut max_y = radius;
    let label_factor = radar.axis_label_factor.unwrap_or(1.05);
    let label_distance = radius * label_factor + axis_size * 0.6;
    let axis_wrap = (font * 4.5).max(font * 3.0);
    let mut axes = Vec::new();
    for (index, axis) in radar.axes.iter().enumerate() {
        let (dx, dy) = direction(index);
        let anchor_x = dx * label_distance;
        let anchor_y = dy * label_distance;
        let lines = timeline_wrap(&axis.label, axis_wrap, axis_size, &mut measure);
        let total_h = lines.len() as f64 * axis_line_h;
        let mut label_lines = Vec::new();
        for (line_index, line) in lines.iter().enumerate() {
            let (width, _) = measure(line, axis_size);
            let x = if dx > 0.25 {
                anchor_x
            } else if dx < -0.25 {
                anchor_x - width
            } else {
                anchor_x - width / 2.0
            };
            let y = anchor_y - total_h / 2.0 + axis_line_h * (line_index as f64 + 0.5);
            min_x = min_x.min(x);
            max_x = max_x.max(x + width);
            min_y = min_y.min(y - axis_line_h / 2.0);
            max_y = max_y.max(y + axis_line_h / 2.0);
            label_lines.push(LaidRadarText {
                text: line.clone(),
                x,
                y,
                size: axis_size,
            });
        }
        axes.push(LaidRadarAxis {
            label_lines,
            end: Point::new(dx * radius, dy * radius),
        });
    }
    let tension = radar.curve_tension.unwrap_or(0.17);
    let mut curves = Vec::new();
    for (index, curve) in radar.curves.iter().enumerate() {
        let points = (0..n)
            .map(|axis_index| {
                let value = curve
                    .values
                    .iter()
                    .find(|value| value.axis.as_deref() == Some(radar.axes[axis_index].id.as_str()))
                    .or_else(|| {
                        curve
                            .values
                            .get(axis_index)
                            .filter(|value| value.axis.is_none())
                    })
                    .map_or(0.0, |value| value.value);
                let (dx, dy) = direction(axis_index);
                let distance = radius * scale(value);
                Point::new(dx * distance, dy * distance)
            })
            .collect();
        curves.push(LaidRadarCurve {
            label: curve.label.clone(),
            hue: index,
            points,
            tension,
        });
    }
    let mut legend = Vec::new();
    if radar.show_legend && !radar.curves.is_empty() {
        let gap = font * 0.4;
        let item_gap = font * 1.2;
        let row_h = legend_size * 1.7;
        let max_row = radius * 2.2;
        let mut rows: Vec<Vec<(usize, f64)>> = Vec::new();
        let mut current: Vec<(usize, f64)> = Vec::new();
        let mut current_w = 0.0f64;
        for (index, curve) in radar.curves.iter().enumerate() {
            let (text_w, _) = measure(&curve.label, legend_size);
            let item_w = legend_dot * 2.0 + gap + text_w;
            if !current.is_empty() && current_w + item_gap + item_w > max_row {
                rows.push(std::mem::take(&mut current));
                current_w = 0.0;
            }
            if !current.is_empty() {
                current_w += item_gap;
            }
            current_w += item_w;
            current.push((index, item_w));
        }
        if !current.is_empty() {
            rows.push(current);
        }
        let total_legend_h = rows.len() as f64 * row_h;
        let top = max_y + font * 1.1;
        for (row_index, row) in rows.iter().enumerate() {
            let row_w: f64 = row.iter().map(|(_, width)| *width).sum::<f64>()
                + item_gap * row.len().saturating_sub(1) as f64;
            let mut cursor = -row_w / 2.0;
            let y = top + row_h * (row_index as f64 + 0.5);
            for (curve_index, item_w) in row {
                let curve = &radar.curves[*curve_index];
                let dot_x = cursor + legend_dot;
                let text_x = cursor + legend_dot * 2.0 + gap;
                let (text_w, _) = measure(&curve.label, legend_size);
                legend.push(LaidRadarLegendItem {
                    label: curve.label.clone(),
                    hue: *curve_index,
                    dot_x,
                    dot_y: y,
                    dot_radius: legend_dot,
                    text: LaidRadarText {
                        text: curve.label.clone(),
                        x: text_x,
                        y,
                        size: legend_size,
                    },
                });
                cursor += item_w + item_gap;
                min_x = min_x.min(dot_x - legend_dot);
                max_x = max_x.max(text_x + text_w);
            }
        }
        max_y = max_y.max(top + total_legend_h);
    }
    let dx = ml - min_x;
    let dy = mt - min_y;
    let shift = |point: Point| Point::new(point.x + dx, point.y + dy);
    let rings: Vec<Vec<Point>> = rings
        .into_iter()
        .map(|ring| ring.into_iter().map(shift).collect())
        .collect();
    let axes: Vec<LaidRadarAxis> = axes
        .into_iter()
        .map(|axis| LaidRadarAxis {
            label_lines: axis
                .label_lines
                .into_iter()
                .map(|line| LaidRadarText {
                    x: line.x + dx,
                    y: line.y + dy,
                    ..line
                })
                .collect(),
            end: shift(axis.end),
        })
        .collect();
    let curves: Vec<LaidRadarCurve> = curves
        .into_iter()
        .map(|curve| LaidRadarCurve {
            points: curve.points.into_iter().map(shift).collect(),
            ..curve
        })
        .collect();
    let legend: Vec<LaidRadarLegendItem> = legend
        .into_iter()
        .map(|item| LaidRadarLegendItem {
            dot_x: item.dot_x + dx,
            dot_y: item.dot_y + dy,
            text: LaidRadarText {
                x: item.text.x + dx,
                y: item.text.y + dy,
                ..item.text
            },
            ..item
        })
        .collect();
    let content_w = (max_x - min_x).max(1.0);
    let content_h = (max_y - min_y).max(1.0);
    let total_w = content_w + ml + mr;
    let total_h = content_h + mt + mb;
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Radar(RadarLayout {
            x: ml,
            y: mt,
            w: content_w,
            h: content_h,
            center: Point::new(dx, dy),
            radius,
            polygon: radar.polygon,
            ticks,
            rings,
            axes,
            curves,
            legend,
            show_legend: radar.show_legend,
        })),
    }
}

fn layout_quadrant(
    quadrant: &crate::Quadrant,
    mut measure: Measure<'_>,
    options: Options,
) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let chart_w = quadrant.width.unwrap_or((font * 27.0).max(340.0));
    let chart_h = quadrant.height.unwrap_or((font * 27.0).max(340.0));
    let axis_size = (font * 0.86).max(9.0);
    let point_size = (font * 0.78).max(9.0);
    let quad_size = (font * 0.92).max(10.0);
    let gap = font * 0.55;
    let pad = font * 0.75;
    let line_h = |size: f64| size * 1.42;
    let x_wrap = (chart_w / 2.0 - pad * 2.0).max(font * 3.0);
    let x_blocks: Vec<Vec<String>> = quadrant
        .x_axis
        .iter()
        .map(|text| timeline_wrap(text, x_wrap, axis_size, &mut measure))
        .collect();
    let x_has_labels = quadrant.x_axis.iter().any(|text| !text.is_empty());
    let x_line_h = line_h(axis_size);
    let x_height = x_blocks
        .iter()
        .map(|lines| lines.len() as f64 * x_line_h)
        .fold(0.0, f64::max);
    let y_wrap = font * 7.0;
    let y_blocks: Vec<Vec<String>> = quadrant
        .y_axis
        .iter()
        .map(|text| timeline_wrap(text, y_wrap, axis_size, &mut measure))
        .collect();
    let y_has_labels = quadrant.y_axis.iter().any(|text| !text.is_empty());
    let y_line_h = line_h(axis_size);
    let y_col_w = if y_has_labels {
        y_blocks
            .iter()
            .flat_map(|lines| lines.iter())
            .map(|line| measure(line, axis_size).0)
            .fold(0.0, f64::max)
    } else {
        0.0
    };
    let left_col = if !quadrant.y_axis_right && y_col_w > 0.0 {
        y_col_w + gap
    } else {
        0.0
    };
    let right_col = if quadrant.y_axis_right && y_col_w > 0.0 {
        y_col_w + gap
    } else {
        0.0
    };
    let plot_x = margin + left_col;
    let plot_y = margin;
    let plot_w = chart_w;
    let plot_h = chart_h;
    let total_w = margin * 2.0 + left_col + plot_w + right_col;
    let total_h = margin * 2.0 + plot_h + if x_has_labels { gap + x_height } else { 0.0 };
    let seam = quadrant
        .padding
        .map(|padding| padding.clamp(0.0, 24.0))
        .unwrap_or((font * 0.32).max(3.0));
    let half_w = plot_w / 2.0;
    let half_h = plot_h / 2.0;
    let bases = [
        (plot_x + half_w, plot_y),
        (plot_x, plot_y),
        (plot_x, plot_y + half_h),
        (plot_x + half_w, plot_y + half_h),
    ];
    let cell_hues = [4usize, 0, 1, 2];
    let mut cells = Vec::new();
    let mut occupied: Vec<(f64, f64, f64, f64)> = Vec::new();
    for quadrant_index in 0..4 {
        let (base_x, base_y) = bases[quadrant_index];
        let x = base_x + seam;
        let y = base_y + seam;
        let w = (half_w - seam * 2.0).max(1.0);
        let h = (half_h - seam * 2.0).max(1.0);
        let max_width = (w - pad * 2.0).max(font * 2.0);
        let lines = timeline_wrap(
            &quadrant.quadrants[quadrant_index],
            max_width,
            quad_size,
            &mut measure,
        );
        let q_line_h = line_h(quad_size);
        let mut label_lines = Vec::new();
        let mut label_width = 0.0f64;
        for (index, line) in lines.iter().enumerate() {
            let width = measure(line, quad_size).0;
            label_width = label_width.max(width);
            label_lines.push(LaidQuadrantText {
                text: line.clone(),
                x: x + pad,
                y: y + pad + q_line_h * (index as f64 + 0.5),
                size: quad_size,
                centered: false,
            });
        }
        occupied.push((
            x + pad - 2.0,
            y + pad - 2.0,
            x + pad + label_width + 2.0,
            y + pad + lines.len() as f64 * q_line_h + 2.0,
        ));
        cells.push(LaidQuadrantCell {
            quadrant: quadrant_index + 1,
            hue: cell_hues[quadrant_index],
            x,
            y,
            w,
            h,
            label_lines,
        });
    }
    let default_radius = quadrant
        .point_radius
        .unwrap_or(font * 0.36)
        .clamp(2.0, 28.0);
    let label_gap = font * 0.35;
    let max_label_w = (plot_w * 0.5).max(font * 5.0);
    let point_line_h = line_h(point_size);
    for point in &quadrant.points {
        let radius = point.radius.unwrap_or(default_radius).clamp(1.0, 32.0);
        let px = plot_x + point.x.clamp(0.0, 1.0) * plot_w;
        let py = plot_y + (1.0 - point.y.clamp(0.0, 1.0)) * plot_h;
        occupied.push((
            px - radius - 1.0,
            py - radius - 1.0,
            px + radius + 1.0,
            py + radius + 1.0,
        ));
    }
    let mut points = Vec::new();
    for point in &quadrant.points {
        let cell = match (point.x < 0.5, point.y < 0.5) {
            (false, false) => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        };
        let hue = point.color.unwrap_or(cell_hues[cell]);
        let radius = point.radius.unwrap_or(default_radius).clamp(1.0, 32.0);
        let stroke_width = point
            .stroke_width
            .unwrap_or(if point.stroke_color.is_some() {
                1.0
            } else {
                0.0
            })
            .clamp(0.0, 12.0);
        let stroke_hue = if stroke_width > 0.0 {
            Some(point.stroke_color.unwrap_or(hue))
        } else {
            None
        };
        let px = plot_x + point.x.clamp(0.0, 1.0) * plot_w;
        let py = plot_y + (1.0 - point.y.clamp(0.0, 1.0)) * plot_h;
        let lines = timeline_wrap(&point.name, max_label_w, point_size, &mut measure);
        let block_w = lines
            .iter()
            .map(|line| measure(line, point_size).0)
            .fold(0.0, f64::max);
        let block_h = lines.len() as f64 * point_line_h;
        let reach = radius + label_gap;
        let mut candidates = Vec::new();
        for step in 0..=12 {
            for sign in [0.0, 1.0, -1.0] {
                if step == 0 && sign < 0.0 {
                    continue;
                }
                let offset = point_line_h * step as f64 * sign;
                candidates.push((px + reach, py - block_h / 2.0 + offset));
                candidates.push((px - reach - block_w, py - block_h / 2.0 + offset));
            }
        }
        candidates.push((px - block_w / 2.0, py - radius - label_gap - block_h));
        candidates.push((px - block_w / 2.0, py + radius + label_gap));
        let inside = |x: f64, y: f64| {
            x >= plot_x + 2.0
                && x + block_w <= plot_x + plot_w - 2.0
                && y >= plot_y + 2.0
                && y + block_h <= plot_y + plot_h - 2.0
        };
        let collides = |x: f64, y: f64| {
            occupied.iter().any(|&(x0, y0, x1, y1)| {
                x + block_w + 2.0 > x0 && x - 2.0 < x1 && y + block_h + 2.0 > y0 && y - 2.0 < y1
            })
        };
        let mut chosen = None;
        for (x, y) in &candidates {
            if inside(*x, *y) && !collides(*x, *y) {
                chosen = Some((*x, *y));
                break;
            }
        }
        let (block_x, block_y) = chosen.unwrap_or_else(|| {
            let x = (px + reach)
                .min(plot_x + plot_w - block_w - 2.0)
                .max(plot_x + 2.0);
            let y = (py - block_h / 2.0)
                .min(plot_y + plot_h - block_h - 2.0)
                .max(plot_y + 2.0);
            (x, y)
        });
        occupied.push((block_x, block_y, block_x + block_w, block_y + block_h));
        let label_lines = lines
            .into_iter()
            .enumerate()
            .map(|(index, line)| LaidQuadrantText {
                text: line,
                x: block_x,
                y: block_y + point_line_h * (index as f64 + 0.5),
                size: point_size,
                centered: false,
            })
            .collect();
        points.push(LaidQuadrantPoint {
            name: point.name.clone(),
            x: px,
            y: py,
            radius,
            hue,
            custom_fill: point.color.is_some(),
            stroke_width,
            stroke_hue,
            label_lines,
        });
    }
    let mut x_labels = Vec::new();
    if x_has_labels {
        for (index, lines) in x_blocks.iter().enumerate() {
            let center_x = plot_x + (index as f64 + 0.5) * plot_w / 2.0;
            for (line_index, line) in lines.iter().enumerate() {
                x_labels.push(LaidQuadrantText {
                    text: line.clone(),
                    x: center_x,
                    y: plot_y + plot_h + gap + x_line_h * (line_index as f64 + 0.5),
                    size: axis_size,
                    centered: true,
                });
            }
        }
    }
    let mut y_labels = Vec::new();
    if y_has_labels {
        let column_x = if quadrant.y_axis_right {
            plot_x + plot_w + gap
        } else {
            margin
        };
        for (index, lines) in y_blocks.iter().enumerate() {
            let center_y = plot_y
                + if index == 0 {
                    plot_h * 0.75
                } else {
                    plot_h * 0.25
                };
            let block_h = lines.len() as f64 * y_line_h;
            let start_y = center_y - block_h / 2.0;
            for (line_index, line) in lines.iter().enumerate() {
                y_labels.push(LaidQuadrantText {
                    text: line.clone(),
                    x: column_x,
                    y: start_y + y_line_h * (line_index as f64 + 0.5),
                    size: axis_size,
                    centered: false,
                });
            }
        }
    }
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Quadrant(QuadrantLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            plot_x,
            plot_y,
            plot_w,
            plot_h,
            cells,
            points,
            x_labels,
            y_labels,
        })),
    }
}

fn layout_packet(packet: &crate::Packet, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let bits_per_row = packet.bits_per_row.max(1);
    let cell_w = (font * 1.28).max(15.0);
    let cell_gap = (font * 0.28).max(2.0);
    let row_h = (font * 3.7).max(46.0);
    let row_gap = (font * 0.55).max(4.0);
    let bit_size = (font * 0.78).max(9.0);
    let bit_h = if packet.show_bits {
        bit_size * 1.6
    } else {
        0.0
    };
    let row_stride = bit_h + row_h + row_gap;
    let max_end = packet.fields.iter().map(|field| field.end).max();
    let rows = max_end.map(|end| end / bits_per_row + 1).unwrap_or(0);
    let total_w = if rows == 0 {
        margin * 2.0
    } else {
        margin * 2.0 + bits_per_row as f64 * cell_w - cell_gap
    };
    let total_h = if rows == 0 {
        margin * 2.0
    } else {
        margin * 2.0 + rows as f64 * row_stride - row_gap
    };
    let mut cells = Vec::new();
    let mut bit_labels = Vec::new();
    if rows > 0 {
        if packet.show_bits {
            let max_bits = max_end.unwrap_or_default() + 1;
            for row in 0..rows {
                let row_start = row * bits_per_row;
                let row_bits = max_bits.saturating_sub(row_start).min(bits_per_row);
                if row_bits == 0 {
                    continue;
                }
                let mut locals: Vec<usize> = (0..row_bits).step_by(4).collect();
                let last = row_bits - 1;
                if locals.last().copied() != Some(last) {
                    locals.push(last);
                }
                for local in locals {
                    let bit = row_start + local;
                    let col = if packet.descending {
                        bits_per_row - 1 - local
                    } else {
                        local
                    };
                    bit_labels.push(LaidPacketBitLabel {
                        text: bit.to_string(),
                        x: margin + col as f64 * cell_w + cell_w / 2.0,
                        y: margin + row as f64 * row_stride + bit_h / 2.0,
                        size: bit_size,
                    });
                }
            }
        }
        let inset_x = (font * 0.42).max(4.0);
        let preferred_name = font * 0.92;
        let preferred_range = font * 0.74;
        for (field_index, field) in packet.fields.iter().enumerate() {
            let mut bit = field.start;
            while bit <= field.end {
                let row = bit / bits_per_row;
                let row_start = row * bits_per_row;
                let segment_end = field.end.min(row_start + bits_per_row - 1);
                let first_local = bit - row_start;
                let last_local = segment_end - row_start;
                let (col_start, col_end) = if packet.descending {
                    (
                        bits_per_row - 1 - last_local,
                        bits_per_row - 1 - first_local,
                    )
                } else {
                    (first_local, last_local)
                };
                let x = margin + col_start as f64 * cell_w;
                let w = (col_end - col_start + 1) as f64 * cell_w - cell_gap;
                let y = margin + row as f64 * row_stride + bit_h;
                let h = row_h;
                let available = (w - inset_x * 2.0).max(1.0);
                let name_size = fit_font_size(&field.name, available, preferred_name, &mut measure);
                let range_text = if bit == segment_end {
                    bit.to_string()
                } else {
                    format!("{bit}-{segment_end}")
                };
                let range_size =
                    fit_font_size(&range_text, available, preferred_range, &mut measure);
                cells.push(LaidPacketCell {
                    field_index,
                    hue: field_index,
                    x,
                    y,
                    w,
                    h,
                    name: LaidPacketText {
                        text: field.name.clone(),
                        x: x + inset_x,
                        y: y + h * 0.36,
                        size: name_size,
                    },
                    range: LaidPacketText {
                        text: range_text,
                        x: x + inset_x,
                        y: y + h * 0.74,
                        size: range_size,
                    },
                });
                bit = segment_end + 1;
            }
        }
    }
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Packet(PacketLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            bits_per_row,
            show_bits: packet.show_bits,
            descending: packet.descending,
            cells,
            bit_labels,
        })),
    }
}

fn fit_font_size(
    text: &str,
    available: f64,
    preferred: f64,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
) -> f64 {
    let width = measure(text, preferred).0;
    if width <= available || width <= 0.0 {
        preferred
    } else {
        (preferred * available / width).max(6.5)
    }
}

struct TimelineCardBuild {
    tone: usize,
    w: f64,
    h: f64,
    period: Vec<(String, f64, f64)>,
    events: Vec<(String, f64, f64)>,
}

fn layout_timeline(
    timeline: &crate::Timeline,
    scene: &Scene,
    mut measure: Measure<'_>,
    options: Options,
) -> Layout {
    let font = options.font_size;
    let label_font = font * 0.86;
    let pad = options.node_pad_x.max(font * 0.8);
    let label_line_h = label_font * 1.45;
    let body_line_h = font * 1.5;
    let event_gap = font * 0.55;
    let between_lines = font * 0.32;
    let max_text = font * 11.0;
    let mut sections = Vec::new();
    let chip_size = label_font.max(10.0);
    let chip_pad_x = font * 0.7;
    let chip_h = chip_size * 1.55;
    let chip_gap = font * 0.6;
    let mut chip_x = options.margin;
    let chip_y = options.margin;
    let mut chip_right = options.margin;
    for (index, label) in timeline.sections.iter().enumerate() {
        let label = label.replace('\n', " ");
        let (text_w, _) = measure(&label, chip_size);
        let w = text_w + chip_pad_x * 2.0;
        sections.push(LaidTimelineChip {
            label,
            tone: if timeline.disable_multicolor {
                0
            } else {
                index
            },
            x: chip_x,
            y: chip_y,
            w,
            h: chip_h,
            text_x: chip_x + chip_pad_x,
            text_y: chip_y + chip_h / 2.0,
            text_size: chip_size,
        });
        chip_x += w + chip_gap;
        chip_right = chip_x - chip_gap;
    }
    let content_top = if sections.is_empty() {
        options.margin
    } else {
        chip_y + chip_h + font * 0.9
    };
    let mut builds = Vec::new();
    for (index, period) in timeline.periods.iter().enumerate() {
        let tone = if timeline.disable_multicolor {
            0
        } else {
            period.section.unwrap_or(index)
        };
        let period_lines = timeline_wrap(&period.label, max_text, label_font, &mut measure);
        let event_blocks: Vec<Vec<String>> = period
            .events
            .iter()
            .map(|event| timeline_wrap(event, max_text, font, &mut measure))
            .collect();
        let mut rel = pad;
        let mut period_items = Vec::new();
        for line in &period_lines {
            period_items.push((line.clone(), label_font, rel + label_line_h / 2.0));
            rel += label_line_h;
        }
        let mut event_items = Vec::new();
        for (event_index, block) in event_blocks.iter().enumerate() {
            rel += if event_index == 0 {
                event_gap
            } else {
                between_lines
            };
            for line in block {
                event_items.push((line.clone(), font, rel + body_line_h / 2.0));
                rel += body_line_h;
            }
        }
        let mut width = 0.0f64;
        for line in &period_lines {
            width = width.max(measure(line, label_font).0);
        }
        for block in &event_blocks {
            for line in block {
                width = width.max(measure(line, font).0);
            }
        }
        builds.push(TimelineCardBuild {
            tone,
            w: (width + pad * 2.0).max(options.min_node_width),
            h: rel + pad,
            period: period_items,
            events: event_items,
        });
    }
    let vertical = matches!(scene.direction, Direction::TopDown | Direction::BottomTop);
    let stem_gap = font * 1.8;
    let lead = font * 2.2;
    let gap = options.node_gap * 0.75;
    let mut cards = Vec::new();
    let mut axis = Vec::new();
    let mut total_w = (chip_right + options.margin).max(options.margin * 2.0);
    let mut total_h = content_top + options.margin;
    if !builds.is_empty() {
        if vertical {
            let mut centers_y = Vec::with_capacity(builds.len());
            let mut cursor_y = content_top;
            for build in &builds {
                centers_y.push(cursor_y + build.h / 2.0);
                cursor_y += build.h + gap;
            }
            let max_left = builds
                .iter()
                .enumerate()
                .filter(|(index, _)| index % 2 == 1)
                .map(|(_, build)| build.w)
                .fold(0.0, f64::max);
            let max_right = builds
                .iter()
                .enumerate()
                .filter(|(index, _)| index % 2 == 0)
                .map(|(_, build)| build.w)
                .fold(0.0, f64::max);
            let axis_x = options.margin + max_left + if max_left > 0.0 { stem_gap } else { 0.0 };
            total_w = total_w.max(
                axis_x
                    + if max_right > 0.0 {
                        stem_gap + max_right
                    } else {
                        0.0
                    }
                    + options.margin,
            );
            total_h = total_h.max(cursor_y - gap + options.margin);
            for (index, build) in builds.into_iter().enumerate() {
                let center_y = centers_y[index];
                let (x, stem_end) = if index % 2 == 0 {
                    let x = axis_x + stem_gap;
                    (x, Point::new(x, center_y))
                } else {
                    let x = axis_x - stem_gap - build.w;
                    (x, Point::new(x + build.w, center_y))
                };
                let y = center_y - build.h / 2.0;
                let axis_point = Point::new(axis_x, center_y);
                let period_lines = build
                    .period
                    .into_iter()
                    .map(|(text, size, rel_y)| LaidTimelineText {
                        text,
                        x: x + pad,
                        y: y + rel_y,
                        size,
                    })
                    .collect();
                let event_lines = build
                    .events
                    .into_iter()
                    .map(|(text, size, rel_y)| LaidTimelineText {
                        text,
                        x: x + pad,
                        y: y + rel_y,
                        size,
                    })
                    .collect();
                cards.push(LaidTimelineCard {
                    tone: build.tone,
                    x,
                    y,
                    w: build.w,
                    h: build.h,
                    period_lines,
                    event_lines,
                    axis_point,
                    stem_end,
                });
            }
            let tones: Vec<usize> = cards.iter().map(|card| card.tone).collect();
            let start_y = centers_y[0] - lead;
            let end_y = *centers_y.last().unwrap() + lead;
            axis.push(LaidTimelineAxisSegment {
                from: Point::new(axis_x, start_y),
                to: Point::new(axis_x, centers_y[0]),
                from_tone: tones[0],
                to_tone: tones[0],
            });
            for index in 0..centers_y.len().saturating_sub(1) {
                axis.push(LaidTimelineAxisSegment {
                    from: Point::new(axis_x, centers_y[index]),
                    to: Point::new(axis_x, centers_y[index + 1]),
                    from_tone: tones[index],
                    to_tone: tones[index + 1],
                });
            }
            let last = tones.len() - 1;
            axis.push(LaidTimelineAxisSegment {
                from: Point::new(axis_x, *centers_y.last().unwrap()),
                to: Point::new(axis_x, end_y),
                from_tone: tones[last],
                to_tone: tones[last],
            });
        } else {
            let mut centers_x = Vec::with_capacity(builds.len());
            let mut cursor_x = options.margin;
            for build in &builds {
                centers_x.push(cursor_x + build.w / 2.0);
                cursor_x += build.w + gap;
            }
            let max_above = builds
                .iter()
                .enumerate()
                .filter(|(index, _)| index % 2 == 0)
                .map(|(_, build)| build.h)
                .fold(0.0, f64::max);
            let max_below = builds
                .iter()
                .enumerate()
                .filter(|(index, _)| index % 2 == 1)
                .map(|(_, build)| build.h)
                .fold(0.0, f64::max);
            let axis_y = content_top + max_above + if max_above > 0.0 { stem_gap } else { 0.0 };
            total_w = total_w.max(cursor_x - gap + options.margin);
            total_h = total_h.max(
                axis_y
                    + if max_below > 0.0 {
                        stem_gap + max_below
                    } else {
                        0.0
                    }
                    + options.margin,
            );
            for (index, build) in builds.into_iter().enumerate() {
                let center_x = centers_x[index];
                let (y, stem_end) = if index % 2 == 0 {
                    let y = axis_y - stem_gap - build.h;
                    (y, Point::new(center_x, y + build.h))
                } else {
                    let y = axis_y + stem_gap;
                    (y, Point::new(center_x, y))
                };
                let x = center_x - build.w / 2.0;
                let axis_point = Point::new(center_x, axis_y);
                let period_lines = build
                    .period
                    .into_iter()
                    .map(|(text, size, rel_y)| LaidTimelineText {
                        text,
                        x: x + pad,
                        y: y + rel_y,
                        size,
                    })
                    .collect();
                let event_lines = build
                    .events
                    .into_iter()
                    .map(|(text, size, rel_y)| LaidTimelineText {
                        text,
                        x: x + pad,
                        y: y + rel_y,
                        size,
                    })
                    .collect();
                cards.push(LaidTimelineCard {
                    tone: build.tone,
                    x,
                    y,
                    w: build.w,
                    h: build.h,
                    period_lines,
                    event_lines,
                    axis_point,
                    stem_end,
                });
            }
            let tones: Vec<usize> = cards.iter().map(|card| card.tone).collect();
            let start_x = centers_x[0] - lead;
            let end_x = *centers_x.last().unwrap() + lead;
            axis.push(LaidTimelineAxisSegment {
                from: Point::new(start_x, axis_y),
                to: Point::new(centers_x[0], axis_y),
                from_tone: tones[0],
                to_tone: tones[0],
            });
            for index in 0..centers_x.len().saturating_sub(1) {
                axis.push(LaidTimelineAxisSegment {
                    from: Point::new(centers_x[index], axis_y),
                    to: Point::new(centers_x[index + 1], axis_y),
                    from_tone: tones[index],
                    to_tone: tones[index + 1],
                });
            }
            let last = tones.len() - 1;
            axis.push(LaidTimelineAxisSegment {
                from: Point::new(*centers_x.last().unwrap(), axis_y),
                to: Point::new(end_x, axis_y),
                from_tone: tones[last],
                to_tone: tones[last],
            });
        }
    }
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Timeline(TimelineLayout {
            x: options.margin,
            y: options.margin,
            w: (total_w - options.margin * 2.0).max(1.0),
            h: (total_h - options.margin * 2.0).max(1.0),
            sections,
            cards,
            axis,
        })),
    }
}

fn layout_event_modeling(
    model: &crate::EventModel,
    measure: Measure<'_>,
    options: Options,
) -> Layout {
    let font = options.font_size;
    let pad = font * 0.8;
    let caption_h = font * 1.35;
    let title_h = font * 1.5;
    let data_row_h = font * 1.35;
    let mut lanes: Vec<LaidEventLane> = Vec::new();
    let mut lane_keys: Vec<String> = Vec::new();
    let mut lane_of = Vec::with_capacity(model.frames.len());
    for frame in &model.frames {
        let key = format!(
            "{}|{}",
            frame.namespace.as_deref().unwrap_or(""),
            frame.kind.lane_label()
        );
        let index = lane_keys
            .iter()
            .position(|existing| existing == &key)
            .unwrap_or_else(|| {
                lane_keys.push(key.clone());
                let label = match &frame.namespace {
                    Some(namespace) => format!("{namespace} · {}", frame.kind.lane_label()),
                    None => frame.kind.lane_label().to_owned(),
                };
                lanes.push(LaidEventLane {
                    key,
                    label,
                    x: 0.0,
                    y: 0.0,
                    w: 0.0,
                    h: 0.0,
                    label_x: 0.0,
                    label_y: 0.0,
                    label_rotated: false,
                });
                lanes.len() - 1
            });
        lane_of.push(index);
    }
    let mut cards: Vec<LaidEventCard> = Vec::with_capacity(model.frames.len());
    for (frame_index, frame) in model.frames.iter().enumerate() {
        let caption = format!("{} · {}", frame.number, frame.kind.short_label());
        let mut width = measure(&frame.name, font * 1.05).0;
        width = width.max(measure(&caption, font * 0.8).0);
        for line in &frame.data {
            width = width.max(measure(line, font * 0.9).0);
        }
        let width = (width + pad * 2.0).max(font * 8.5);
        let data_h = frame.data.len() as f64 * data_row_h;
        let height = pad + caption_h + title_h + data_h + pad * 0.7;
        cards.push(LaidEventCard {
            frame_index,
            lane_index: lane_of[frame_index],
            number: frame.number.clone(),
            kind: frame.kind,
            name: frame.name.clone(),
            reset: frame.reset,
            data: frame.data.clone(),
            x: 0.0,
            y: 0.0,
            w: width,
            h: height,
            pad,
            caption_h,
            title_h,
            data_h,
        });
    }
    let lane_label_w = lanes
        .iter()
        .map(|lane| measure(&lane.label, font).0)
        .fold(0.0, f64::max)
        + pad * 2.5;
    let column_gap = options.node_gap * 0.65;
    let swimlane = model.swimlane_layout;
    let header_w = font * 1.9;
    let mut card_layers = vec![0usize; cards.len()];
    let mut col_w: Vec<f64> = Vec::with_capacity(cards.len());
    if swimlane {
        if !cards.is_empty() {
            let mut next_free = vec![0usize; lanes.len()];
            let mut previous = 0usize;
            let mut max_layer = 0usize;
            for (index, card) in cards.iter().enumerate() {
                let lane = card.lane_index;
                let layer = previous.max(next_free[lane]);
                card_layers[index] = layer;
                next_free[lane] = layer + 1;
                previous = layer;
                max_layer = max_layer.max(layer);
            }
            col_w.resize(max_layer + 1, 0.0);
            for (index, card) in cards.iter().enumerate() {
                let width = &mut col_w[card_layers[index]];
                *width = (*width).max(card.w);
            }
        }
    } else {
        col_w = cards.iter().map(|card| card.w).collect();
    }
    let mut col_x = Vec::with_capacity(col_w.len());
    let mut cursor_x = if swimlane {
        options.margin + header_w + pad * 0.5
    } else {
        options.margin + lane_label_w
    };
    for width in &col_w {
        col_x.push(cursor_x);
        cursor_x += width + column_gap;
    }
    let total_w = cursor_x - column_gap + options.margin;
    let mut lane_h: Vec<f64> = lanes
        .iter()
        .map(|lane| {
            let fit = if swimlane {
                measure(&lane.label, font).0 + pad * 2.4
            } else {
                0.0
            };
            (font * 4.2).max(fit)
        })
        .collect();
    for card in &cards {
        lane_h[card.lane_index] = lane_h[card.lane_index].max(card.h + pad * 1.2);
    }
    let lane_gap = options.rank_gap * 0.3;
    let mut cursor_y = options.margin;
    for (index, lane) in lanes.iter_mut().enumerate() {
        lane.x = options.margin;
        lane.y = cursor_y;
        lane.w = total_w - options.margin * 2.0;
        lane.h = lane_h[index];
        if swimlane {
            lane.label_x = lane.x + header_w / 2.0;
            lane.label_y = lane.y + lane.h / 2.0;
            lane.label_rotated = true;
        } else {
            lane.label_x = lane.x + pad;
            lane.label_y = lane.y + lane.h / 2.0;
            lane.label_rotated = false;
        }
        cursor_y += lane.h + lane_gap;
    }
    let total_h = cursor_y - lane_gap + options.margin;
    for (index, card) in cards.iter_mut().enumerate() {
        let column = if swimlane { card_layers[index] } else { index };
        let lane = &lanes[card.lane_index];
        card.x = col_x[column] + (col_w[column] - card.w) / 2.0;
        card.y = lane.y + (lane.h - card.h) / 2.0;
    }
    let mut links: Vec<(usize, usize)> = Vec::new();
    let find_frame = |number: &str| {
        model
            .frames
            .iter()
            .position(|frame| frame.number.parse::<u64>().ok() == number.parse::<u64>().ok())
    };
    for (index, frame) in model.frames.iter().enumerate() {
        if !frame.reset && index > 0 {
            links.push((index - 1, index));
        }
        for reference in &frame.refs {
            if let Some(source) = find_frame(reference)
                && source != index
            {
                links.push((source, index));
            }
        }
    }
    links.sort_unstable();
    links.dedup();
    let mut edges = Vec::new();
    for (source, target) in links {
        let from = &cards[source];
        let to = &cards[target];
        let points = if swimlane {
            event_swimlane_edge(from, to, card_layers[source] == card_layers[target])
        } else {
            let (start, end) = if to.x >= from.x {
                (
                    Point::new(from.x + from.w, from.y + from.h / 2.0),
                    Point::new(to.x, to.y + to.h / 2.0),
                )
            } else {
                (
                    Point::new(from.x, from.y + from.h / 2.0),
                    Point::new(to.x + to.w, to.y + to.h / 2.0),
                )
            };
            let mid_x = (start.x + end.x) / 2.0;
            vec![
                start,
                Point::new(mid_x, start.y),
                Point::new(mid_x, end.y),
                end,
            ]
        };
        edges.push(LaidEventEdge {
            from_card: source,
            to_card: target,
            points,
        });
    }
    Layout {
        width: total_w,
        height: total_h,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::EventModeling(EventModelLayout {
            x: options.margin,
            y: options.margin,
            w: total_w - options.margin * 2.0,
            h: total_h - options.margin * 2.0,
            lanes,
            cards,
            edges,
        })),
    }
}

fn event_swimlane_edge(from: &LaidEventCard, to: &LaidEventCard, same_column: bool) -> Vec<Point> {
    let from_center_y = from.y + from.h / 2.0;
    let to_center_y = to.y + to.h / 2.0;
    if same_column {
        let from_center_x = from.x + from.w / 2.0;
        let to_center_x = to.x + to.w / 2.0;
        let downward = to_center_y >= from_center_y;
        let start = Point::new(
            from_center_x,
            if downward { from.y + from.h } else { from.y },
        );
        let end = Point::new(to_center_x, if downward { to.y } else { to.y + to.h });
        if (start.x - end.x).abs() < 0.5 {
            vec![start, end]
        } else {
            let mid_y = (start.y + end.y) / 2.0;
            vec![
                start,
                Point::new(start.x, mid_y),
                Point::new(end.x, mid_y),
                end,
            ]
        }
    } else {
        let to_right = to.x + to.w / 2.0 >= from.x + from.w / 2.0;
        let start = Point::new(
            if to_right { from.x + from.w } else { from.x },
            from_center_y,
        );
        let end = Point::new(if to_right { to.x } else { to.x + to.w }, to_center_y);
        if (start.y - end.y).abs() < 0.5 {
            vec![start, end]
        } else {
            let mid_x = (start.x + end.x) / 2.0;
            vec![
                start,
                Point::new(mid_x, start.y),
                Point::new(mid_x, end.y),
                end,
            ]
        }
    }
}

struct DataCardBuild {
    title: String,
    path: String,
    hue: usize,
    depth: usize,
    w: f64,
    h: f64,
    header_h: f64,
    row_h: f64,
    pad: f64,
    key_col: f64,
    value_col: f64,
    rows: Vec<(String, String, String, Option<usize>)>,
}

impl DataCardBuild {
    fn row_value_x(&self, x: f64) -> f64 {
        x + self.pad + self.key_col + self.pad * 0.7
    }
}

fn data_summary(value: &crate::DataValue) -> String {
    match value {
        crate::DataValue::Object(entries) => format!("{{…}} {} fields", entries.len()),
        crate::DataValue::Array(items) => format!("[…] {} items", items.len()),
        crate::DataValue::Scalar(text) => text.clone(),
    }
}

fn data_key_is_bare(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '$'))
}

fn data_quoted_key(key: &str) -> String {
    format!("[\"{}\"]", key.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(crate) fn data_child_path(parent: &str, key: &str) -> String {
    let segment = if data_key_is_bare(key) {
        key.to_owned()
    } else {
        data_quoted_key(key)
    };
    if parent == "$" {
        segment
    } else if data_key_is_bare(key) {
        format!("{parent}.{key}")
    } else {
        format!("{parent}{segment}")
    }
}

pub(crate) fn data_index_path(parent: &str, index: usize) -> String {
    if parent == "$" {
        format!("$[{index}]")
    } else {
        format!("{parent}[{index}]")
    }
}

fn data_node_hue(data: &crate::DataDiagram, path: &str, depth: usize) -> usize {
    if let Some(hue) = data.hues.get(path) {
        return *hue;
    }
    let mut ancestor = path;
    while let Some(at) = ancestor.rfind(['.', '[']) {
        ancestor = &ancestor[..at];
        if let Some(hue) = data.hues.get(ancestor) {
            return *hue;
        }
    }
    depth
}

#[allow(clippy::too_many_arguments)]
fn build_data_card(
    value: &crate::DataValue,
    path: &str,
    title: &str,
    depth: usize,
    data: &crate::DataDiagram,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    options: Options,
    cards: &mut Vec<DataCardBuild>,
) -> usize {
    let font = options.font_size;
    let pad = font * 0.85;
    let row_h = font * 1.65;
    let header_h = font * 1.85;
    let hue = data_node_hue(data, path, depth);
    let own = cards.len();
    cards.push(DataCardBuild {
        title: title.to_owned(),
        path: path.to_owned(),
        hue,
        depth,
        w: 0.0,
        h: 0.0,
        header_h,
        row_h,
        pad,
        key_col: 0.0,
        value_col: 0.0,
        rows: Vec::new(),
    });
    let skip_children = |child_path: &str, child_depth: usize| {
        data.collapsed.contains(child_path)
            || data
                .collapse_depth
                .is_some_and(|limit| child_depth >= limit)
    };
    let mut rows = Vec::new();
    match value {
        crate::DataValue::Object(entries) => {
            for (key, child_value) in entries {
                let child_path = data_child_path(path, key);
                let child = match child_value {
                    crate::DataValue::Scalar(text) => {
                        rows.push((key.clone(), text.clone(), child_path, None));
                        continue;
                    }
                    _ => {
                        if skip_children(&child_path, depth + 1) {
                            rows.push((key.clone(), data_summary(child_value), child_path, None));
                            continue;
                        }
                        let child_index = build_data_card(
                            child_value,
                            &child_path,
                            key,
                            depth + 1,
                            data,
                            measure,
                            options,
                            cards,
                        );
                        (
                            key.clone(),
                            data_summary(child_value),
                            child_path,
                            Some(child_index),
                        )
                    }
                };
                rows.push(child);
            }
        }
        crate::DataValue::Array(items) => {
            for (index, child_value) in items.iter().enumerate() {
                let key = format!("[{index}]");
                let child_path = data_index_path(path, index);
                if let crate::DataValue::Scalar(text) = child_value {
                    rows.push((key, text.clone(), child_path, None));
                    continue;
                }
                if skip_children(&child_path, depth + 1) {
                    rows.push((key, data_summary(child_value), child_path, None));
                    continue;
                }
                let child_index = build_data_card(
                    child_value,
                    &child_path,
                    &key,
                    depth + 1,
                    data,
                    measure,
                    options,
                    cards,
                );
                rows.push((
                    key,
                    data_summary(child_value),
                    child_path,
                    Some(child_index),
                ));
            }
        }
        crate::DataValue::Scalar(text) => {
            rows.push(("$".to_owned(), text.clone(), path.to_owned(), None));
        }
    }
    if rows.is_empty() {
        rows.push((
            if matches!(value, crate::DataValue::Array(_)) {
                "[]".to_owned()
            } else {
                "{}".to_owned()
            },
            String::new(),
            path.to_owned(),
            None,
        ));
    }
    let mut key_col = measure(&cards[own].title, font * 0.92).0;
    let mut value_col = 0.0_f64;
    for (key, val, _, _) in &rows {
        key_col = key_col.max(measure(key, font * 0.92).0);
        value_col = value_col.max(measure(val, font * 0.92).0);
    }
    let gap = pad * 0.7;
    let width = (pad * 2.0 + key_col + gap + value_col).max(font * 8.0);
    let height = header_h + rows.len() as f64 * row_h + pad * 0.35;
    let card = &mut cards[own];
    card.w = width;
    card.h = height;
    card.key_col = key_col;
    card.value_col = value_col;
    card.rows = rows;
    own
}

fn layout_data(
    scene: &Scene,
    data: &crate::DataDiagram,
    measure: Measure<'_>,
    options: Options,
) -> Layout {
    let mut cards = Vec::new();
    build_data_card(&data.root, "$", "$", 0, data, measure, options, &mut cards);
    let max_depth = cards.iter().map(|card| card.depth).max().unwrap_or(0);
    let vertical = matches!(scene.direction, Direction::TopDown | Direction::BottomTop);
    let gap = options.node_gap * 0.75;
    let mut positions = vec![(0.0, 0.0); cards.len()];
    let mut total_w = 0.0_f64;
    let mut total_h = 0.0_f64;
    if vertical {
        let mut row_heights = vec![0.0f64; max_depth + 1];
        for card in &cards {
            row_heights[card.depth] = row_heights[card.depth].max(card.h);
        }
        let mut row_y = vec![0.0f64; max_depth + 1];
        let mut cursor = options.margin;
        for depth in 0..=max_depth {
            row_y[depth] = cursor;
            cursor += row_heights[depth] + options.rank_gap * 0.75;
        }
        total_h = cursor - options.rank_gap * 0.75 + options.margin;
        let mut row_x = vec![options.margin; max_depth + 1];
        for depth in 0..=max_depth {
            for (index, card) in cards.iter().enumerate() {
                if card.depth != depth {
                    continue;
                }
                positions[index] = (row_x[depth], row_y[depth]);
                row_x[depth] += card.w + gap;
                total_w = total_w.max(row_x[depth]);
            }
        }
        total_w = total_w - gap + options.margin;
        if matches!(scene.direction, Direction::BottomTop) {
            for (index, card) in cards.iter().enumerate() {
                positions[index].1 = total_h - positions[index].1 - card.h;
            }
        }
    } else {
        let mut col_widths = vec![0.0f64; max_depth + 1];
        for card in &cards {
            col_widths[card.depth] = col_widths[card.depth].max(card.w);
        }
        let mut col_x = vec![0.0f64; max_depth + 1];
        let mut cursor = options.margin;
        for depth in 0..=max_depth {
            col_x[depth] = cursor;
            cursor += col_widths[depth] + options.rank_gap * 0.65;
        }
        total_w = cursor - options.rank_gap * 0.65 + options.margin;
        let mut col_y = vec![options.margin; max_depth + 1];
        for depth in 0..=max_depth {
            for (index, card) in cards.iter().enumerate() {
                if card.depth != depth {
                    continue;
                }
                positions[index] = (col_x[depth], col_y[depth]);
                col_y[depth] += card.h + gap;
                total_h = total_h.max(col_y[depth]);
            }
        }
        total_h = total_h - gap + options.margin;
        if matches!(scene.direction, Direction::RightLeft) {
            for (index, card) in cards.iter().enumerate() {
                positions[index].0 = total_w - positions[index].0 - card.w;
            }
        }
    }
    let mut laid_cards = Vec::with_capacity(cards.len());
    for (index, build) in cards.iter().enumerate() {
        let (x, y) = positions[index];
        let mut rows = Vec::with_capacity(build.rows.len());
        for (row_index, (key, value, path, child)) in build.rows.iter().enumerate() {
            rows.push(LaidDataRow {
                key: key.clone(),
                value: value.clone(),
                path: path.clone(),
                key_x: x + build.pad,
                value_x: build.row_value_x(x),
                y: y + build.header_h + row_index as f64 * build.row_h,
                h: build.row_h,
                child: *child,
            });
        }
        laid_cards.push(LaidDataCard {
            title: build.title.clone(),
            path: build.path.clone(),
            x,
            y,
            w: build.w,
            h: build.h,
            hue: build.hue,
            header_h: build.header_h,
            rows,
        });
    }
    let mut links = Vec::new();
    for (index, card) in laid_cards.iter().enumerate() {
        for (row_index, row) in card.rows.iter().enumerate() {
            let Some(child_index) = row.child else {
                continue;
            };
            let child = &laid_cards[child_index];
            let row_mid_y = card.y + card.header_h + (row_index as f64 + 0.5) * cards[index].row_h;
            let (points, from_card, to_card) = if vertical {
                let start = Point::new(card.x + card.w / 2.0, row_mid_y);
                let end = Point::new(child.x + child.w / 2.0, child.y);
                let mid_y = (start.y + end.y) / 2.0;
                (
                    vec![
                        start,
                        Point::new(start.x, mid_y),
                        Point::new(end.x, mid_y),
                        end,
                    ],
                    index,
                    child_index,
                )
            } else {
                let start = Point::new(card.x + card.w, row_mid_y);
                let end = Point::new(child.x, child.y + child.h / 2.0);
                let mid_x = (start.x + end.x) / 2.0;
                (
                    vec![
                        start,
                        Point::new(mid_x, start.y),
                        Point::new(mid_x, end.y),
                        end,
                    ],
                    index,
                    child_index,
                )
            };
            links.push(LaidDataLink {
                from_card,
                to_card,
                points,
            });
        }
    }
    Layout {
        width: total_w.max(1.0),
        height: total_h.max(1.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Data(DataLayout {
            x: options.margin,
            y: options.margin,
            w: total_w - options.margin * 2.0,
            h: total_h - options.margin * 2.0,
            cards: laid_cards,
            links,
        })),
    }
}

fn layout_railroad(railroad: &crate::Railroad, measure: Measure<'_>, options: Options) -> Layout {
    let margin = options.margin;
    let label_space = options.font_size * 1.65;
    let rule_gap = options.font_size * 1.65;
    let dot_r = options.font_size * 0.28;
    let dot_gap = options.font_size * 0.85;
    let mut rules = Vec::new();
    let mut y = margin;
    let mut max_w = 0.0_f64;
    for rule in &railroad.rules {
        let mut frag = railroad_frag(&rule.expr, measure, options);
        let total_h = frag.h.max(dot_r * 2.0);
        let frag_y = (total_h - frag.h) / 2.0;
        let expr_x = dot_r * 2.0 + dot_gap;
        let total_w = expr_x + frag.w + dot_gap + dot_r * 2.0;
        let baseline = total_h / 2.0;
        frag.shift(expr_x, frag_y);
        let mut boxes = frag.boxes;
        let mut paths = frag.paths;
        let mut badges = frag.badges;
        paths.push(LaidRailroadPath {
            points: vec![
                Point::new(dot_r * 2.0, baseline),
                Point::new(expr_x, baseline),
            ],
            arrow: false,
        });
        paths.push(LaidRailroadPath {
            points: vec![
                Point::new(expr_x + frag.w, baseline),
                Point::new(total_w - dot_r * 2.0, baseline),
            ],
            arrow: false,
        });
        let dots = vec![
            LaidRailroadDot {
                x: dot_r,
                y: baseline,
                r: dot_r,
            },
            LaidRailroadDot {
                x: total_w - dot_r,
                y: baseline,
                r: dot_r,
            },
        ];
        let name_y = y + options.font_size;
        let diagram_y = y + label_space;
        for point in paths.iter_mut().flat_map(|path| path.points.iter_mut()) {
            point.y += diagram_y;
        }
        for entry in &mut boxes {
            entry.y += diagram_y;
        }
        for badge in &mut badges {
            badge.y += diagram_y;
        }
        let dots = dots
            .into_iter()
            .map(|mut dot| {
                dot.y += diagram_y;
                dot
            })
            .collect();
        let rule_height = label_space + total_h;
        max_w = max_w.max(total_w);
        rules.push(LaidRailroadRule {
            name: rule.name.clone(),
            name_at: Point::new(margin, name_y),
            boxes,
            paths,
            dots,
            badges,
            w: total_w,
            h: rule_height,
        });
        y += rule_height + rule_gap;
    }
    let content_h = if rules.is_empty() {
        0.0
    } else {
        y - rule_gap - margin
    };
    Layout {
        width: if rules.is_empty() {
            margin * 2.0
        } else {
            max_w + margin * 2.0
        },
        height: if rules.is_empty() {
            margin * 2.0
        } else {
            content_h + margin * 2.0
        },
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Railroad(RailroadLayout {
            x: margin,
            y: margin,
            w: max_w,
            h: content_h,
            rules,
        })),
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
            model: Some(FamilyLayout::Venn(VennLayout {
                circles: Vec::new(),
                items: Vec::new(),
            })),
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
        model: Some(FamilyLayout::Venn(VennLayout { circles, items })),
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
        model: Some(FamilyLayout::Fishbone(FishboneLayout { items, links })),
    }
}

fn layout_tree(tree: &crate::Tree, measure: Measure<'_>, options: Options) -> Layout {
    let line_thickness = tree.line_thickness.unwrap_or(1.0);
    if tree.items.is_empty() {
        return Layout {
            width: 0.0,
            height: 0.0,
            nodes: Vec::new(),
            edges: Vec::new(),
            groups: Vec::new(),
            model: Some(FamilyLayout::Tree(TreeLayout {
                items: Vec::new(),
                links: Vec::new(),
                line_thickness,
            })),
        };
    }
    let indent = tree.row_indent.unwrap_or(options.tree_indent);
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
        let x = options.margin + depth as f64 * indent;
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
        let spine_x = items[parent].x + indent / 2.0;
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
        model: Some(FamilyLayout::Tree(TreeLayout {
            items,
            links,
            line_thickness,
        })),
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
        let span = edge
            .metadata
            .get("min_length")
            .and_then(|length| length.parse::<usize>().ok())
            .unwrap_or(1)
            .max(1);
        adjacency[from].push((to, span));
        indegree[to] += 1;
    }
    let mut queue: VecDeque<usize> = (0..count).filter(|&i| indegree[i] == 0).collect();
    let mut processed = vec![false; count];
    while let Some(from) = queue.pop_front() {
        processed[from] = true;
        for &(to, span) in &adjacency[from] {
            rank[to] = rank[to].max(rank[from] + span);
            indegree[to] -= 1;
            if indegree[to] == 0 {
                queue.push_back(to);
            }
        }
    }
    let remaining: Vec<usize> = (0..count).filter(|&i| !processed[i]).collect();
    if !remaining.is_empty() {
        for &to in &remaining {
            for (from, next) in adjacency.iter().enumerate() {
                if processed[from] {
                    for &(target, span) in next {
                        if target == to {
                            rank[to] = rank[to].max(rank[from] + span);
                        }
                    }
                }
            }
        }
        let mut color = vec![0u8; count];
        let mut finish = Vec::new();
        for &node in &remaining {
            if color[node] == 0 {
                rank_dfs(node, &adjacency, &processed, &mut color, &mut finish);
            }
        }
        finish.reverse();
        let mut order = vec![usize::MAX; count];
        for (position, &node) in finish.iter().enumerate() {
            order[node] = position;
        }
        for &node in &finish {
            for &(to, span) in &adjacency[node] {
                if !processed[to] && order[to] > order[node] {
                    rank[to] = rank[to].max(rank[node] + span);
                }
            }
        }
    }
    rank
}

fn rank_dfs(
    node: usize,
    adjacency: &[Vec<(usize, usize)>],
    processed: &[bool],
    color: &mut [u8],
    finish: &mut Vec<usize>,
) {
    color[node] = 1;
    for &(next, _) in &adjacency[node] {
        if processed[next] {
            continue;
        }
        if color[next] == 0 {
            rank_dfs(next, adjacency, processed, color, finish);
        }
    }
    color[node] = 2;
    finish.push(node);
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
            if node.metadata.contains_key("er_kind") {
                let font = options.font_size;
                let pad_x = font * 0.85;
                let pad_y = font * 0.7;
                let name_size = font * 1.05;
                let row_size = font * 0.82;
                let line_h = font * 1.35;
                let name = node
                    .metadata
                    .get("er_name")
                    .map_or(node.label.as_str(), String::as_str);
                let rows: Vec<(&str, &str)> = node
                    .metadata
                    .get("er_rows")
                    .map_or("", String::as_str)
                    .lines()
                    .filter(|line| !line.is_empty())
                    .map(|line| line.split_once('\t').unwrap_or((line, "")))
                    .collect();
                let mut widest = measure(name, name_size).0;
                let mut max_kind = 0.0f64;
                let mut max_attr = 0.0f64;
                for (kind, attr) in &rows {
                    max_kind = max_kind.max(measure(kind, row_size).0);
                    max_attr = max_attr.max(measure(attr, row_size).0);
                }
                if !rows.is_empty() {
                    widest = widest.max(max_kind + font * 0.5 + max_attr);
                }
                let height = pad_y * 2.0
                    + name_size * 1.35
                    + if rows.is_empty() {
                        0.0
                    } else {
                        font * 0.45 + rows.len() as f64 * line_h + pad_y * 0.5
                    };
                return (
                    (widest + pad_x * 2.0).max(font * 9.0),
                    height.max(font * 3.6),
                );
            }
            if let Some(kind) = node.metadata.get("st_kind") {
                let font = options.font_size;
                let side = font * 1.4;
                match kind.as_str() {
                    "start" | "end" => return (side, side),
                    "choice" => return (font * 2.4, font * 2.4),
                    "fork" | "join" => {
                        let horizontal =
                            matches!(scene.direction, Direction::TopDown | Direction::BottomTop);
                        return if horizontal {
                            (font * 3.6, font * 0.5)
                        } else {
                            (font * 0.5, font * 3.6)
                        };
                    }
                    "note" => {
                        let (tw, th) = measure(&node.label, font * 0.92);
                        return (
                            (tw + font * 1.6).max(font * 5.0),
                            (th + font * 1.2).max(font * 2.2),
                        );
                    }
                    _ => {
                        let (tw, th) = measure(&node.label, font);
                        return (
                            (tw + font * 1.6).max(font * 4.8),
                            (th + font * 1.3).max(font * 2.6),
                        );
                    }
                }
            }
            if node.metadata.contains_key("cls_kind") {
                let font = options.font_size;
                let pad_x = font * 0.85;
                let pad_y = font * 0.7;
                let name_size = font * 1.05;
                let kind_size = font * 0.75;
                let row_size = font * 0.82;
                let line_h = font * 1.35;
                let name = node
                    .metadata
                    .get("cls_name")
                    .map_or(node.label.as_str(), String::as_str);
                let stereotype = node.metadata.get("cls_stereotype");
                let attrs = node.metadata.get("cls_attrs").map_or("", String::as_str);
                let methods = node.metadata.get("cls_methods").map_or("", String::as_str);
                let mut widest = measure(name, name_size).0;
                if let Some(stereotype) = stereotype {
                    widest = widest.max(measure(&format!("<<{stereotype}>>"), kind_size).0);
                }
                let mut height = pad_y * 2.0 + name_size * 1.35;
                if stereotype.is_some() {
                    height += kind_size * 1.35;
                }
                for text in [attrs, methods] {
                    let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
                    if !lines.is_empty() {
                        widest = widest.max(
                            lines
                                .iter()
                                .map(|line| measure(line, row_size).0)
                                .fold(0.0, f64::max),
                        );
                        height += font * 0.45 + lines.len() as f64 * line_h + pad_y * 0.5;
                    }
                }
                return (
                    (widest + pad_x * 2.0).max(font * 11.0),
                    height.max(font * 4.4),
                );
            }
            if let Some(stereotype) = node.metadata.get("c4_stereotype") {
                let font = options.font_size;
                let pad_x = font * 0.85;
                let pad_y = font * 0.7;
                let stereo_size = font * 0.72;
                let name_size = font * 1.05;
                let meta_size = font * 0.82;
                let name = node
                    .metadata
                    .get("c4_name")
                    .map_or(node.label.as_str(), String::as_str);
                let mut widest = measure(stereotype, stereo_size)
                    .0
                    .max(measure(name, name_size).0);
                let mut height = pad_y * 2.0 + stereo_size * 1.45 + name_size * 1.35;
                if let Some(tech) = node.metadata.get("c4_tech") {
                    let text = format!("[{tech}]");
                    widest = widest.max(measure(&text, meta_size).0);
                    height += font * 0.28 + meta_size * 1.25;
                }
                if let Some(descr) = node.metadata.get("c4_descr") {
                    widest = widest.max(measure(descr, meta_size).0);
                    height += font * 0.35 + font * 0.35 + meta_size * 1.3;
                }
                return (
                    (widest + pad_x * 2.0).max(font * 10.5),
                    height.max(font * 4.6),
                );
            }
            if let Some(kind) = node.metadata.get("req_kind") {
                let font = options.font_size;
                let kind_size = font * 0.78;
                let field_size = font * 0.82;
                let pad_x = font * 0.8;
                let pad_y = font * 0.65;
                let header_h = kind_size * 1.45;
                let name_h = font * 1.35;
                let line_h = font * 1.25;
                let fields = node.metadata.get("req_lines").map_or("", String::as_str);
                let count = fields.lines().filter(|line| !line.is_empty()).count();
                let mut widest = measure(&format!("<{kind}>"), kind_size).0;
                widest = widest.max(tw);
                let mut key_w = 0.0f64;
                let mut value_w = 0.0f64;
                for line in fields.lines().filter(|line| !line.is_empty()) {
                    let (key, value) = line.split_once('\t').unwrap_or((line, ""));
                    key_w = key_w.max(measure(key, field_size).0);
                    value_w = value_w.max(measure(value, field_size).0);
                }
                if count > 0 {
                    widest = widest.max(key_w + font * 0.5 + value_w);
                }
                let height = pad_y * 2.0
                    + header_h
                    + name_h
                    + if count > 0 {
                        font * 0.45 + count as f64 * line_h
                    } else {
                        0.0
                    };
                return (
                    (widest + pad_x * 2.0)
                        .max(options.min_node_width * 1.35)
                        .max(150.0),
                    height.max(66.0),
                );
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
            metadata: edge.metadata.clone(),
        });
    }
    edges
}

fn shift_agentflow_sibling_groups(
    scene: &Scene,
    placed: &mut [PlacedNode],
    groups: &[LaidGroup],
    options: Options,
) -> bool {
    let gap = options.group_pad + options.font_size * 0.75;
    let mut parents: Vec<Option<&str>> =
        groups.iter().map(|group| group.parent.as_deref()).collect();
    parents.sort();
    parents.dedup();
    for parent in parents {
        let mut siblings: Vec<&LaidGroup> = groups
            .iter()
            .filter(|group| group.parent.as_deref() == parent)
            .collect();
        siblings.sort_by(|a, b| a.x.total_cmp(&b.x));
        for pair in siblings.windows(2) {
            let overlap = pair[0].x + pair[0].w + gap - pair[1].x;
            if overlap <= 0.5 {
                continue;
            }
            let root = pair[1].id.as_str();
            let mut group_ids = vec![root.to_owned()];
            loop {
                let mut added = false;
                for group in &scene.groups {
                    if let Some(parent) = &group.parent
                        && group_ids.contains(parent)
                        && !group_ids.contains(&group.id)
                    {
                        group_ids.push(group.id.clone());
                        added = true;
                    }
                }
                if !added {
                    break;
                }
            }
            let members: std::collections::BTreeSet<&str> = scene
                .groups
                .iter()
                .filter(|group| group_ids.contains(&group.id))
                .flat_map(|group| group.members.iter().map(String::as_str))
                .collect();
            for node in placed.iter_mut() {
                if members.contains(node.id.as_str()) {
                    node.x += overlap;
                }
            }
            return true;
        }
    }
    false
}

fn separate_agentflow_clusters(
    scene: &Scene,
    placed: &mut [PlacedNode],
    groups: &[LaidGroup],
    options: Options,
) {
    let top_groups: Vec<&LaidGroup> = groups
        .iter()
        .filter(|group| group.parent.is_none())
        .collect();
    if top_groups.is_empty() {
        return;
    }
    let grouped: std::collections::BTreeSet<&str> = scene
        .groups
        .iter()
        .flat_map(|group| group.members.iter().map(String::as_str))
        .collect();
    let free: Vec<usize> = placed
        .iter()
        .enumerate()
        .filter(|(_, node)| !grouped.contains(node.id.as_str()))
        .map(|(index, _)| index)
        .collect();
    if free.is_empty() {
        return;
    }
    let gap = options.group_pad + options.font_size * 0.75;
    let overlaps = free.iter().any(|&index| {
        let node = &placed[index];
        top_groups.iter().any(|group| {
            node.x - gap < group.x + group.w
                && node.right() + gap > group.x
                && node.y - gap < group.y + group.h
                && node.bottom() + gap > group.y
        })
    });
    if !overlaps {
        return;
    }
    let bottom = top_groups
        .iter()
        .map(|group| group.y + group.h)
        .fold(f64::MIN, f64::max);
    let top = free
        .iter()
        .map(|&index| placed[index].y)
        .fold(f64::INFINITY, f64::min);
    let delta = bottom + gap - top;
    if delta > 0.0 {
        for index in free {
            placed[index].y += delta;
        }
    }
}

fn separate_agentflow_edges(
    edges: &mut [RoutedEdge],
    placed: &[PlacedNode],
    by_id: &HashMap<&str, usize>,
    vertical: bool,
    offset: f64,
) {
    let mut pairs: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (index, edge) in edges.iter().enumerate() {
        if edge.points.len() < 2 {
            continue;
        }
        let key = if edge.from <= edge.to {
            (edge.from.clone(), edge.to.clone())
        } else {
            (edge.to.clone(), edge.from.clone())
        };
        pairs.entry(key).or_default().push(index);
    }
    for indices in pairs.values() {
        if indices.len() < 2 {
            continue;
        }
        let count = indices.len();
        for (slot, &index) in indices.iter().enumerate() {
            let edge = &mut edges[index];
            let shift = (slot as f64 - (count - 1) as f64 / 2.0) * offset;
            let mut points = edge.points.clone();
            if vertical {
                for point in &mut points {
                    point.x += shift;
                }
            } else {
                for point in &mut points {
                    point.y += shift;
                }
            }
            if let (Some(&from), Some(&to)) =
                (by_id.get(edge.from.as_str()), by_id.get(edge.to.as_str()))
            {
                let source = &placed[from];
                let target = &placed[to];
                if vertical {
                    points[0].y = edge_boundary_y(source, points[0].x, points[0].y);
                    let last = points.len() - 1;
                    points[last].y = edge_boundary_y(target, points[last].x, points[last].y);
                } else {
                    points[0].x = edge_boundary_x(source, points[0].x, points[0].y);
                    let last = points.len() - 1;
                    points[last].x = edge_boundary_x(target, points[last].x, points[last].y);
                }
            }
            edge.points = points;
            if edge.label.is_some() {
                edge.label_at = Some(midpoint(&edge.points));
            }
        }
    }
}

fn edge_boundary_y(node: &PlacedNode, x: f64, current_y: f64) -> f64 {
    if node.shape != Shape::Diamond {
        return current_y;
    }
    let half_w = (node.w / 2.0).max(0.001);
    let dx = (x - node.center().x).abs().min(half_w * 0.92);
    let inset = node.h / 2.0 * (dx / half_w);
    let center = node.center().y;
    if current_y >= center {
        center + node.h / 2.0 - inset
    } else {
        center - node.h / 2.0 + inset
    }
}

fn edge_boundary_x(node: &PlacedNode, current_x: f64, y: f64) -> f64 {
    if node.shape != Shape::Diamond {
        return current_x;
    }
    let half_h = (node.h / 2.0).max(0.001);
    let dy = (y - node.center().y).abs().min(half_h * 0.92);
    let inset = node.w / 2.0 * (dy / half_h);
    let center = node.center().x;
    if current_x >= center {
        center + node.w / 2.0 - inset
    } else {
        center - node.w / 2.0 + inset
    }
}

fn route_group_edges(
    scene: &Scene,
    placed: &[PlacedNode],
    by_id: &HashMap<&str, usize>,
    groups: &[LaidGroup],
    rank: &[usize],
    vertical: bool,
) -> Vec<RoutedEdge> {
    let mut edges = Vec::new();
    for edge in &scene.edges {
        if by_id.contains_key(edge.from.as_str()) && by_id.contains_key(edge.to.as_str()) {
            continue;
        }
        let endpoint = |id: &str| -> Option<PlacedNode> {
            if let Some(&index) = by_id.get(id) {
                return Some(placed[index].clone());
            }
            groups
                .iter()
                .find(|group| group.id == id)
                .map(|group| PlacedNode {
                    id: group.id.clone(),
                    label: group.label.clone(),
                    shape: Shape::Rectangle,
                    metadata: BTreeMap::new(),
                    x: group.x,
                    y: group.y,
                    w: group.w,
                    h: group.h,
                })
        };
        let (Some(a), Some(b)) = (endpoint(&edge.from), endpoint(&edge.to)) else {
            continue;
        };
        if a.id == b.id {
            continue;
        }
        let (points, label_at) = match (by_id.get(edge.from.as_str()), by_id.get(edge.to.as_str()))
        {
            (Some(&from), Some(&to)) => route(&a, &b, vertical, rank[from].cmp(&rank[to])),
            _ => {
                let (ac, bc) = (a.center(), b.center());
                if (ac.x - bc.x).abs() > (ac.y - bc.y).abs() {
                    route(&a, &b, false, ac.x.total_cmp(&bc.x))
                } else {
                    route(&a, &b, true, ac.y.total_cmp(&bc.y))
                }
            }
        };
        edges.push(RoutedEdge {
            from: edge.from.clone(),
            to: edge.to.clone(),
            label: edge.label.clone(),
            style: edge.style,
            start: edge.start,
            end: edge.end,
            points,
            label_at: edge.label.as_ref().and(label_at),
            metadata: edge.metadata.clone(),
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
            hue: group
                .metadata
                .get("style_hue")
                .and_then(|hue| hue.parse::<usize>().ok()),
            stroke_hue: group
                .metadata
                .get("style_stroke_hue")
                .and_then(|hue| hue.parse::<usize>().ok()),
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
        model: None,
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

fn avoid_edge_label_overlaps(edges: &mut [RoutedEdge], placed: &[PlacedNode], font: f64) {
    let mut occupied: Vec<(f64, f64, f64, f64)> = placed
        .iter()
        .map(|node| {
            let center = node.center();
            let half_w = node.label.chars().count() as f64 * font * 0.34 + 4.0;
            let half_h = font * 0.72;
            (
                center.x - half_w,
                center.y - half_h,
                center.x + half_w,
                center.y + half_h,
            )
        })
        .collect();
    for edge in edges {
        let (Some(label), Some(at)) = (edge.label.as_ref(), edge.label_at) else {
            continue;
        };
        let half_w = label.chars().count() as f64 * font * 0.62 + 6.0;
        let half_h = font * 0.75;
        let mut chosen = at;
        'search: for step in 0..=18 {
            let offsets: Vec<f64> = if step == 0 {
                vec![0.0]
            } else {
                vec![step as f64, -(step as f64)]
            };
            for offset in offsets {
                let y = at.y + offset * half_h * 2.2;
                let rect = (at.x - half_w, y - half_h, at.x + half_w, y + half_h);
                if !occupied.iter().any(|other| {
                    rect.0 < other.2 && rect.2 > other.0 && rect.1 < other.3 && rect.3 > other.1
                }) {
                    chosen = Point::new(at.x, y);
                    occupied.push(rect);
                    break 'search;
                }
            }
        }
        edge.label_at = Some(chosen);
    }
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

pub(crate) fn pie_number(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

struct PieLegendStyle {
    key_size: f64,
    marker: f64,
    row: f64,
    gap: f64,
    margin: f64,
}

fn pie_legend_layout(
    pie: &crate::Pie,
    radius: f64,
    style: &PieLegendStyle,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
) -> (Vec<LaidPieLegendItem>, f64, f64) {
    let PieLegendStyle {
        key_size,
        marker,
        row,
        gap,
        margin,
    } = *style;
    let mut item_width = |label: &str, detail: Option<&str>| {
        let label_w = measure(label, key_size).0;
        let detail_w = detail.map_or(0.0, |detail| measure(detail, key_size).0 + gap * 0.5);
        marker + gap * 0.6 + label_w + detail_w
    };
    let rows: Vec<(&str, Option<String>, usize, f64)> = pie
        .slices
        .iter()
        .enumerate()
        .map(|(index, slice)| {
            let detail = pie.show_data.then(|| pie_number(slice.value));
            let width = item_width(&slice.label, detail.as_deref());
            (slice.label.as_str(), detail, index % 6, width)
        })
        .collect();
    let vertical = matches!(pie.legend_position.as_str(), "left" | "right");
    if vertical {
        let col_w = rows.iter().map(|row| row.3).fold(0.0, f64::max);
        let (legend_x, legend_top) = if pie.legend_position == "left" {
            (margin, margin + radius - rows.len() as f64 * row / 2.0)
        } else {
            (
                margin + radius * 2.0 + gap,
                margin + radius - rows.len() as f64 * row / 2.0,
            )
        };
        let items = rows
            .into_iter()
            .enumerate()
            .map(|(index, (label, detail, hue, _width))| {
                let y = legend_top + index as f64 * row;
                let detail_x =
                    legend_x + marker + gap * 0.6 + measure(label, key_size).0 + gap * 0.5;
                LaidPieLegendItem {
                    label: label.to_owned(),
                    detail,
                    hue,
                    marker_x: legend_x,
                    marker_y: y - marker / 2.0,
                    marker_size: marker,
                    text_x: legend_x + marker + gap * 0.6,
                    text_y: y,
                    detail_x,
                    text_size: key_size,
                }
            })
            .collect::<Vec<_>>();
        let count = items.len();
        (items, col_w, count as f64 * row)
    } else {
        let max_row_w = radius * 2.0;
        let mut lines: Vec<Vec<(usize, f64)>> = vec![Vec::new()];
        let mut line_w = 0.0;
        for (index, row_item) in rows.iter().enumerate() {
            let width = row_item.3;
            if !lines.last().unwrap().is_empty() && line_w + width + gap * 0.8 > max_row_w {
                lines.push(Vec::new());
                line_w = 0.0;
            }
            if !lines.last().unwrap().is_empty() {
                line_w += gap * 0.8;
            }
            line_w += width;
            lines.last_mut().unwrap().push((index, width));
        }
        let grid_w = lines
            .iter()
            .map(|line| {
                line.iter().map(|item| item.1).sum::<f64>()
                    + gap * 0.8 * (line.len().saturating_sub(1)) as f64
            })
            .fold(0.0, f64::max);
        let grid_h = lines.len() as f64 * row;
        let top = if pie.legend_position == "top" {
            margin
        } else {
            margin + radius * 2.0 + gap
        };
        let left = margin + (radius * 2.0 - grid_w).max(0.0) / 2.0;
        let mut items = Vec::new();
        for (row_index, line) in lines.iter().enumerate() {
            let y = top + row_index as f64 * row + row / 2.0;
            let mut x = left
                + ((radius * 2.0
                    - line.iter().map(|item| item.1).sum::<f64>()
                    - gap * 0.8 * (line.len().saturating_sub(1)) as f64)
                    .max(0.0))
                    / 2.0;
            for &(index, width) in line {
                let (label, detail, hue, _) = &rows[index];
                let detail_x = x + marker + gap * 0.6 + measure(label, key_size).0 + gap * 0.5;
                items.push(LaidPieLegendItem {
                    label: (*label).to_owned(),
                    detail: detail.clone(),
                    hue: *hue,
                    marker_x: x,
                    marker_y: y - marker / 2.0,
                    marker_size: marker,
                    text_x: x + marker + gap * 0.6,
                    text_y: y,
                    detail_x,
                    text_size: key_size,
                });
                x += width + gap * 0.8;
            }
        }
        (items, grid_w, grid_h)
    }
}

fn layout_pie(pie: &crate::Pie, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let radius = font * 7.3;
    let gap = font * 2.0;
    let key_size = font * 1.08;
    let marker = font * 0.83;
    let row = font * 2.33;
    let total: f64 = pie.slices.iter().map(|slice| slice.value).sum();
    let hole_ratio = pie.donut_hole.unwrap_or(0.0).clamp(0.0, 0.9);
    let hole = radius * hole_ratio;
    let text_position = pie.text_position.unwrap_or(0.75).clamp(0.0, 1.0);
    let legend_style = PieLegendStyle {
        key_size,
        marker,
        row,
        gap,
        margin,
    };
    let (legend, legend_w, legend_h) = pie_legend_layout(pie, radius, &legend_style, &mut measure);
    let (center, width, height) = match pie.legend_position.as_str() {
        "left" => (
            Point::new(margin + legend_w + gap + radius, margin + radius),
            margin * 2.0 + legend_w + gap + radius * 2.0,
            margin * 2.0 + radius * 2.0,
        ),
        "right" => (
            Point::new(margin + radius, margin + radius),
            margin * 2.0 + radius * 2.0 + gap + legend_w,
            margin * 2.0 + radius * 2.0,
        ),
        "top" => (
            Point::new(margin + radius, margin + legend_h + gap + radius),
            margin * 2.0 + radius * 2.0,
            margin * 2.0 + legend_h + gap + radius * 2.0,
        ),
        "bottom" | "center" => (
            Point::new(margin + radius, margin + radius),
            margin * 2.0 + radius * 2.0,
            margin * 2.0 + radius * 2.0 + gap + legend_h,
        ),
        _ => (
            Point::new(margin + radius, margin + radius),
            margin * 2.0 + radius * 2.0 + gap + legend_w,
            margin * 2.0 + radius * 2.0,
        ),
    };
    let mut slices = Vec::new();
    let mut angle = -FRAC_PI_2;
    for (index, slice) in pie.slices.iter().enumerate() {
        let sweep = if total > 0.0 {
            slice.value / total * TAU
        } else {
            0.0
        };
        let start = angle;
        let end = angle + sweep;
        let mid = start + sweep / 2.0;
        let percent = if total > 0.0 {
            slice.value / total * 100.0
        } else {
            0.0
        };
        let pulled = pie
            .highlight_slice
            .as_deref()
            .is_some_and(|label| label == slice.label);
        let pull = if pulled { font * 0.7 } else { 0.0 };
        let label_radius = radius * text_position;
        let label_x = center.x + mid.cos() * (label_radius + pull);
        let label_y = center.y + mid.sin() * (label_radius + pull);
        slices.push(LaidPieSlice {
            label: slice.label.clone(),
            value: slice.value,
            percent,
            hue: index % 6,
            start,
            end,
            mid,
            drawn: percent >= 1.0 && sweep > 0.0,
            pulled,
            pull,
            label_text: format!("{:.0}%", percent),
            label_x,
            label_y,
            label_size: key_size,
        });
        angle = end;
    }
    Layout {
        width: width.max(margin * 2.0),
        height: height.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Pie(PieLayout {
            x: margin,
            y: margin,
            w: (width - margin * 2.0).max(1.0),
            h: (height - margin * 2.0).max(1.0),
            center,
            radius,
            hole,
            total,
            slices,
            legend,
        })),
    }
}

fn kanban_priority(priority: &str) -> Option<(usize, usize)> {
    Some(match priority.trim().to_ascii_lowercase().as_str() {
        "very high" => (3, 5),
        "high" | "medium" => (2, 2),
        "low" => (1, 2),
        "very low" => (0, 2),
        _ => return None,
    })
}

fn layout_kanban(kanban: &crate::Kanban, mut measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let column_w = font * 14.2;
    let gap = font * 1.25;
    let pad = font * 0.85;
    let inset_x = font * 0.83;
    let inset_y = font * 0.75;
    let head = font * 1.33;
    let caption = font * 0.86;
    let dot = font * 0.33;
    let tag_h = font * 1.33;
    let bar_w = font * 0.33;
    let bars = [font * 0.33, font * 0.58, font * 0.83];
    let gap_md = font * 0.67;
    let chip_pad = font * 0.67;
    let line_h = font * 1.45;
    let mut tag_list: Vec<String> = Vec::new();
    for card in kanban.columns.iter().flat_map(|column| &column.cards) {
        for tag in [card.ticket.as_ref(), card.assigned.as_ref()]
            .into_iter()
            .flatten()
        {
            if !tag_list.contains(tag) {
                tag_list.push(tag.clone());
            }
        }
    }
    let tag_palette = [4usize, 1, 0, 3];
    let tag_hue = |tag: &str| {
        let index = tag_list.iter().position(|known| known == tag).unwrap_or(0);
        tag_palette[index % tag_palette.len()]
    };
    let wrap_width = (column_w - pad * 2.0 - inset_x * 2.0).max(1.0);
    let wrapped: Vec<Vec<Vec<String>>> = kanban
        .columns
        .iter()
        .map(|column| {
            column
                .cards
                .iter()
                .map(|card| timeline_wrap(&card.text, wrap_width, font, &mut measure))
                .collect()
        })
        .collect();
    let card_height = |card: &crate::KanbanCard, lines: usize| {
        let marked = card.ticket.is_some()
            || card.assigned.is_some()
            || card
                .priority
                .as_deref()
                .is_some_and(|priority| kanban_priority(priority).is_some());
        inset_y * 2.0 + lines.max(1) as f64 * line_h + if marked { gap_md + tag_h } else { 0.0 }
    };
    let column_heights: Vec<f64> = kanban
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let mut height = pad + head + pad;
            for (card_index, card) in column.cards.iter().enumerate() {
                let lines = wrapped[index][card_index].len();
                height += card_height(card, lines) + pad;
            }
            height
        })
        .collect();
    let count = kanban.columns.len() as f64;
    let width = margin * 2.0 + count * column_w + (count - 1.0).max(0.0) * gap;
    let height = margin * 2.0 + column_heights.iter().copied().fold(0.0, f64::max);
    let column_palette = [0usize, 2, 3, 4, 1];
    let mut columns = Vec::new();
    for (column_index, column) in kanban.columns.iter().enumerate() {
        let hue = column_palette[column_index % column_palette.len()];
        let x = margin + column_index as f64 * (column_w + gap);
        let y = margin;
        let h = column_heights[column_index];
        let dot_x = x + pad + dot;
        let dot_y = y + pad + head / 2.0;
        let title_x = dot_x + dot + gap_md;
        let title_y = dot_y;
        let count_text = column.cards.len().to_string();
        let count_w = measure(&count_text, caption).0 * 1.08 + chip_pad * 2.0;
        let count_h = caption * 1.4;
        let count_x = title_x + measure(&column.title, font).0 * 1.08 + gap_md;
        let count = LaidKanbanChip {
            text: count_text,
            hue,
            x: count_x,
            y: title_y - count_h / 2.0,
            w: count_w,
            h: count_h,
            text_x: count_x + count_w / 2.0,
            text_y: title_y,
            text_size: caption,
        };
        let mut cards = Vec::new();
        let mut card_y = y + pad + head + pad;
        for (card_index, card) in column.cards.iter().enumerate() {
            let lines = &wrapped[column_index][card_index];
            let card_w = column_w - pad * 2.0;
            let card_h = card_height(card, lines.len());
            let card_x = x + pad;
            let mut line_items = Vec::new();
            for (line_index, line) in lines.iter().enumerate() {
                line_items.push(LaidKanbanText {
                    text: line.clone(),
                    x: card_x + inset_x,
                    y: card_y + inset_y + line_h * (line_index as f64 + 0.5),
                    size: font,
                });
            }
            let tags: Vec<&String> = [card.ticket.as_ref(), card.assigned.as_ref()]
                .into_iter()
                .flatten()
                .collect();
            let priority = card.priority.as_deref().and_then(kanban_priority);
            let marked = !tags.is_empty() || priority.is_some();
            let mut chips = Vec::new();
            let mut bars_out = Vec::new();
            if marked {
                let center_y = card_y + card_h - inset_y - tag_h / 2.0;
                let mut cursor = card_x + inset_x;
                for tag in &tags {
                    let tag_w = measure(tag, caption).0 * 1.08 + (gap_md + 1.0) * 2.0;
                    chips.push(LaidKanbanChip {
                        text: (*tag).clone(),
                        hue: tag_hue(tag),
                        x: cursor,
                        y: center_y - tag_h / 2.0,
                        w: tag_w,
                        h: tag_h,
                        text_x: cursor + tag_w / 2.0,
                        text_y: center_y,
                        text_size: caption,
                    });
                    cursor += tag_w + gap_md;
                }
                if let Some((lit, bar_hue)) = priority {
                    for (index, bar_h) in bars.iter().enumerate() {
                        bars_out.push(LaidKanbanBar {
                            x: cursor,
                            y: center_y - bar_h / 2.0,
                            w: bar_w,
                            h: *bar_h,
                            lit: index < lit,
                            hue: bar_hue,
                        });
                        cursor += bar_w + gap_md;
                    }
                }
            }
            cards.push(LaidKanbanCard {
                x: card_x,
                y: card_y,
                w: card_w,
                h: card_h,
                hue,
                lines: line_items,
                chips,
                bars: bars_out,
            });
            card_y += card_h + pad;
        }
        columns.push(LaidKanbanColumn {
            id: column.id.clone(),
            title: column.title.clone(),
            hue,
            x,
            y,
            w: column_w,
            h,
            dot_x,
            dot_y,
            dot_radius: dot,
            title_x,
            title_y,
            title_size: font,
            count,
            cards,
        });
    }
    Layout {
        width: width.max(margin * 2.0),
        height: height.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Kanban(KanbanLayout {
            x: margin,
            y: margin,
            w: (width - margin * 2.0).max(1.0),
            h: (height - margin * 2.0).max(1.0),
            columns,
        })),
    }
}

fn xy_number(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn xy_step(span: f64) -> f64 {
    let rough = span / 5.0;
    let power = 10f64.powf(rough.log10().floor());
    [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|multiplier| multiplier * power)
        .find(|step| *step >= rough)
        .unwrap_or(rough)
}

fn xy_rotated_extent(width: f64, height: f64, degrees: f64) -> (f64, f64) {
    let radians = degrees.to_radians();
    let (sin, cos) = (radians.sin().abs(), radians.cos().abs());
    (width * cos + height * sin, width * sin + height * cos)
}

fn layout_xychart(chart: &crate::XYChart, measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let unit = font / 14.0;
    let wanted_w = chart.width.unwrap_or(700.0).max(220.0);
    let wanted_h = chart.height.unwrap_or(500.0).max(160.0);
    let x_style = &chart.x_style;
    let y_style = &chart.y_style;
    let x_label_size = x_style.label_font_size.unwrap_or(14.0) * unit;
    let y_label_size = y_style.label_font_size.unwrap_or(14.0) * unit;
    let x_title_size = x_style.title_font_size.unwrap_or(16.0) * unit;
    let y_title_size = y_style.title_font_size.unwrap_or(16.0) * unit;
    let legend_size = chart.legend_font_size.unwrap_or(14.0) * unit;
    let data_size = 12.0 * unit;
    let count = chart
        .series
        .iter()
        .map(|series| series.values.len())
        .max()
        .unwrap_or(0);
    let palette_hue = |index: usize| chart.palette.get(index).copied().unwrap_or(index % 6);
    let mut legend = Vec::new();
    let mut legend_h = 0.0;
    if chart.show_legend {
        let named: Vec<(usize, &str)> = chart
            .series
            .iter()
            .enumerate()
            .filter(|(_, series)| !series.name.trim().is_empty())
            .map(|(index, series)| (index, series.name.trim()))
            .collect();
        if !named.is_empty() {
            let row_h = legend_size * 1.8;
            let marker_radius = legend_size * 0.28;
            let gap = legend_size * 0.55;
            let max_w = (wanted_w - margin * 2.0).max(40.0);
            let mut row = 0usize;
            let mut x = margin;
            for (index, label) in named {
                let width = marker_radius * 2.0 + gap + measure(label, legend_size).0;
                if x > margin && x + width > margin + max_w {
                    row += 1;
                    x = margin;
                }
                let y = margin + legend_size * 0.75 + row as f64 * row_h;
                legend.push(LaidXYLegendItem {
                    label: label.to_owned(),
                    hue: palette_hue(index),
                    marker_x: x + marker_radius,
                    marker_y: y,
                    marker_radius,
                    text_x: x + marker_radius * 2.0 + gap,
                    text_y: y,
                    text_size: legend_size,
                });
                x += width + legend_size * 1.2;
            }
            legend_h = (row + 1) as f64 * row_h;
        }
    }
    let values: Vec<f64> = chart
        .series
        .iter()
        .flat_map(|series| series.values.iter().copied())
        .collect();
    let (raw_low, raw_high) = if let Some(range) = chart.y.range {
        range
    } else if values.is_empty() {
        (0.0, 1.0)
    } else {
        let low = values.iter().copied().fold(f64::INFINITY, f64::min);
        let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (low, high)
    };
    let raw_low = if raw_low.is_finite() { raw_low } else { 0.0 };
    let raw_high = if raw_high.is_finite() {
        raw_high
    } else {
        raw_low + 1.0
    };
    let tick = xy_step((raw_high - raw_low).abs().max(1e-9));
    let low = (raw_low / tick).floor() * tick;
    let mut high = (raw_high / tick).ceil() * tick;
    if high <= low {
        high = low + tick;
    }
    let span = (high - low).max(1e-9);
    let mut ticks = Vec::new();
    let mut tick_value = low;
    for _ in 0..64 {
        if tick_value > high + tick * 0.5 {
            break;
        }
        ticks.push(tick_value);
        tick_value += tick;
    }
    if ticks.is_empty() {
        ticks.push(low);
    }
    let names: Vec<String> = if !chart.x.names.is_empty() {
        (0..count)
            .map(|index| {
                chart
                    .x
                    .names
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| (index + 1).to_string())
            })
            .collect()
    } else if let Some((lo, hi)) = chart.x.range {
        let divisor = count.max(2).saturating_sub(1) as f64;
        (0..count)
            .map(|index| xy_number(lo + (hi - lo) * index as f64 / divisor))
            .collect()
    } else {
        (1..=count).map(|index| index.to_string()).collect()
    };
    let x_show_title = x_style.show_title && !chart.x.title.trim().is_empty();
    let y_show_title = y_style.show_title && !chart.y.title.trim().is_empty();
    let x_tick = if x_style.show_tick {
        x_style.tick_length * unit
    } else {
        0.0
    };
    let y_tick = if y_style.show_tick {
        y_style.tick_length * unit
    } else {
        0.0
    };
    let x_label_pad = x_style.label_padding * unit;
    let y_label_pad = y_style.label_padding * unit;
    let x_title_pad = x_style.title_padding * unit;
    let y_title_pad = y_style.title_padding * unit;
    let tick_texts: Vec<String> = ticks.iter().map(|value| xy_number(*value)).collect();
    let x_rotation = x_style.label_rotation;
    let y_rotation = y_style.label_rotation;
    let (value_label_w, value_label_h) = tick_texts
        .iter()
        .map(|text| xy_rotated_extent(measure(text, y_label_size).0, y_label_size, y_rotation))
        .fold((0.0_f64, 0.0_f64), |(w, h), (tw, th)| {
            (w.max(tw), h.max(th))
        });
    let value_label_h = value_label_h.max(y_label_size);
    let (category_label_w, category_label_h) = names
        .iter()
        .map(|name| xy_rotated_extent(measure(name, x_label_size).0, x_label_size, x_rotation))
        .fold((0.0_f64, 0.0_f64), |(w, h), (tw, th)| {
            (w.max(tw), h.max(th))
        });
    let category_label_h = category_label_h.max(x_label_size);
    let mut left = margin;
    let mut right = margin;
    let mut top = margin;
    let mut bottom = margin;
    if !legend.is_empty() {
        top += legend_h + legend_size * 0.4;
    }
    if chart.horizontal {
        if x_style.show_label {
            left += category_label_w + x_label_pad;
        }
        left += x_tick;
        if x_show_title {
            top += x_title_size + x_title_pad;
        }
        if y_style.show_label {
            bottom += value_label_h + y_label_pad;
        }
        bottom += y_tick;
        if y_show_title {
            bottom += y_title_size + y_title_pad;
        }
    } else {
        if y_style.show_label {
            left += value_label_w + y_label_pad;
        }
        left += y_tick;
        if y_show_title {
            top += y_title_size + y_title_pad;
        }
        if x_style.show_label {
            bottom += category_label_h + x_label_pad;
        }
        bottom += x_tick;
        if x_show_title {
            bottom += x_title_size + x_title_pad;
        }
        if x_style.show_label
            && let Some(last) = names.last()
        {
            let (last_w, _) =
                xy_rotated_extent(measure(last, x_label_size).0, x_label_size, x_rotation);
            right = right.max(last_w * 0.5 + margin * 0.25);
        }
    }
    let reserved = chart.plot_reserved_space_percent.clamp(0.0, 100.0) / 100.0;
    let plot_w = (wanted_w - left - right).max(wanted_w * reserved).max(40.0);
    let plot_h = (wanted_h - top - bottom).max(wanted_h * reserved).max(40.0);
    let width = left + plot_w + right;
    let height = top + plot_h + bottom;
    let plot_x = left;
    let plot_y = top;
    let horizontal = chart.horizontal;
    let value_frac = |value: f64| ((value.clamp(low, high) - low) / span).clamp(0.0, 1.0);
    let value_coord = |value: f64| {
        if horizontal {
            plot_x + plot_w * value_frac(value)
        } else {
            plot_y + plot_h * (1.0 - value_frac(value))
        }
    };
    let baseline = value_coord(low);
    let bars_count = chart.series.iter().filter(|series| series.bar).count();
    let category_frac = |index: usize| {
        if count == 0 {
            0.5
        } else if bars_count == 0 && count > 1 {
            index as f64 / (count - 1) as f64
        } else {
            (index as f64 + 0.5) / count as f64
        }
    };
    let category_coord = |index: usize| {
        if horizontal {
            plot_y + plot_h * category_frac(index)
        } else {
            plot_x + plot_w * category_frac(index)
        }
    };
    let mut grid = Vec::new();
    let mut axis_lines = Vec::new();
    let mut tick_marks = Vec::new();
    let mut value_labels = Vec::new();
    let mut category_labels = Vec::new();
    for (index, value) in ticks.iter().enumerate() {
        let coord = value_coord(*value);
        let text = tick_texts[index].clone();
        if horizontal {
            grid.push(LaidXYSegment {
                x1: coord,
                y1: plot_y,
                x2: coord,
                y2: plot_y + plot_h,
            });
            if y_style.show_tick {
                tick_marks.push(LaidXYSegment {
                    x1: coord,
                    y1: plot_y + plot_h,
                    x2: coord,
                    y2: plot_y + plot_h + y_tick,
                });
            }
            if y_style.show_label {
                value_labels.push(LaidXYText {
                    text,
                    x: coord,
                    y: plot_y + plot_h + y_tick + y_label_pad + y_label_size * 0.5,
                    size: y_label_size,
                    anchor: XYAnchor::Middle,
                    hue: None,
                    inside: false,
                    rotation: y_rotation,
                });
            }
        } else {
            grid.push(LaidXYSegment {
                x1: plot_x,
                y1: coord,
                x2: plot_x + plot_w,
                y2: coord,
            });
            if y_style.show_tick {
                tick_marks.push(LaidXYSegment {
                    x1: plot_x - y_tick,
                    y1: coord,
                    x2: plot_x,
                    y2: coord,
                });
            }
            if y_style.show_label {
                value_labels.push(LaidXYText {
                    text,
                    x: plot_x - y_tick - y_label_pad,
                    y: coord,
                    size: y_label_size,
                    anchor: XYAnchor::End,
                    hue: None,
                    inside: false,
                    rotation: y_rotation,
                });
            }
        }
    }
    for (index, name) in names.iter().enumerate() {
        if horizontal {
            let coord = category_coord(index);
            if x_style.show_tick {
                tick_marks.push(LaidXYSegment {
                    x1: plot_x - x_tick,
                    y1: coord,
                    x2: plot_x,
                    y2: coord,
                });
            }
            if x_style.show_label {
                category_labels.push(LaidXYText {
                    text: name.clone(),
                    x: plot_x - x_tick - x_label_pad,
                    y: coord,
                    size: x_label_size,
                    anchor: XYAnchor::End,
                    hue: None,
                    inside: false,
                    rotation: x_rotation,
                });
            }
        } else {
            let coord = category_coord(index);
            if x_style.show_tick {
                tick_marks.push(LaidXYSegment {
                    x1: coord,
                    y1: plot_y + plot_h,
                    x2: coord,
                    y2: plot_y + plot_h + x_tick,
                });
            }
            if x_style.show_label {
                category_labels.push(LaidXYText {
                    text: name.clone(),
                    x: coord,
                    y: plot_y + plot_h + x_tick + x_label_pad + x_label_size * 0.5,
                    size: x_label_size,
                    anchor: XYAnchor::Middle,
                    hue: None,
                    inside: false,
                    rotation: x_rotation,
                });
            }
        }
    }
    if chart.horizontal {
        if y_style.show_axis_line {
            axis_lines.push(LaidXYSegment {
                x1: plot_x,
                y1: plot_y + plot_h,
                x2: plot_x + plot_w,
                y2: plot_y + plot_h,
            });
        }
        if x_style.show_axis_line {
            axis_lines.push(LaidXYSegment {
                x1: plot_x,
                y1: plot_y,
                x2: plot_x,
                y2: plot_y + plot_h,
            });
        }
    } else {
        if y_style.show_axis_line {
            axis_lines.push(LaidXYSegment {
                x1: plot_x,
                y1: plot_y,
                x2: plot_x,
                y2: plot_y + plot_h,
            });
        }
        if x_style.show_axis_line {
            axis_lines.push(LaidXYSegment {
                x1: plot_x,
                y1: plot_y + plot_h,
                x2: plot_x + plot_w,
                y2: plot_y + plot_h,
            });
        }
    }
    let x_title = x_show_title.then(|| {
        if horizontal {
            LaidXYText {
                text: chart.x.title.clone(),
                x: plot_x,
                y: plot_y - x_title_pad - x_title_size * 0.5,
                size: x_title_size,
                anchor: XYAnchor::Start,
                hue: None,
                inside: false,
                rotation: 0.0,
            }
        } else {
            LaidXYText {
                text: chart.x.title.clone(),
                x: plot_x + plot_w * 0.5,
                y: plot_y
                    + plot_h
                    + x_tick
                    + if x_style.show_label {
                        category_label_h + x_label_pad
                    } else {
                        0.0
                    }
                    + x_title_pad
                    + x_title_size * 0.5,
                size: x_title_size,
                anchor: XYAnchor::Middle,
                hue: None,
                inside: false,
                rotation: 0.0,
            }
        }
    });
    let y_title = y_show_title.then(|| {
        if horizontal {
            LaidXYText {
                text: chart.y.title.clone(),
                x: plot_x + plot_w * 0.5,
                y: plot_y
                    + plot_h
                    + y_tick
                    + if y_style.show_label {
                        value_label_h + y_label_pad
                    } else {
                        0.0
                    }
                    + y_title_pad
                    + y_title_size * 0.5,
                size: y_title_size,
                anchor: XYAnchor::Middle,
                hue: None,
                inside: false,
                rotation: 0.0,
            }
        } else {
            LaidXYText {
                text: chart.y.title.clone(),
                x: plot_x,
                y: plot_y - y_title_pad - y_title_size * 0.5,
                size: y_title_size,
                anchor: XYAnchor::Start,
                hue: None,
                inside: false,
                rotation: 0.0,
            }
        }
    });
    let band = if horizontal { plot_h } else { plot_w } / count.max(1) as f64;
    let thick = band * 0.6 / bars_count.max(1) as f64;
    let bar_span = (thick - 2.0).max(1.0);
    let mut bars = Vec::new();
    let mut bar_ordinal = 0usize;
    for (series_index, series) in chart.series.iter().enumerate() {
        if !series.bar {
            continue;
        }
        let hue = palette_hue(series_index);
        let peak = series
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        for (index, &value) in series.values.iter().enumerate() {
            if index >= count {
                break;
            }
            let u0 = band * index as f64 + band * (1.0 - 0.6) * 0.5 + thick * bar_ordinal as f64;
            let category_start = (if horizontal { plot_y } else { plot_x }) + u0;
            let coord = value_coord(value);
            let (x, y, w, h) = if horizontal {
                (
                    baseline.min(coord),
                    category_start,
                    (coord - baseline).abs(),
                    bar_span,
                )
            } else {
                (
                    category_start,
                    baseline.min(coord),
                    bar_span,
                    (coord - baseline).abs(),
                )
            };
            let emphasized = bars_count > 1 || value == peak;
            let label = chart.show_data_label.then(|| {
                let inside = !chart.show_data_label_outside_bar;
                let text = xy_number(value);
                let (x, y, anchor) = if inside {
                    (x + w * 0.5, y + h * 0.5, XYAnchor::Middle)
                } else if horizontal {
                    if value >= low {
                        (x + w + data_size * 0.45, y + h * 0.5, XYAnchor::Start)
                    } else {
                        (x - data_size * 0.45, y + h * 0.5, XYAnchor::End)
                    }
                } else if value >= low {
                    (x + w * 0.5, y - data_size * 0.55, XYAnchor::Middle)
                } else {
                    (x + w * 0.5, y + h + data_size * 0.55, XYAnchor::Middle)
                };
                LaidXYText {
                    text,
                    x,
                    y,
                    size: data_size,
                    anchor,
                    hue: Some(hue),
                    inside,
                    rotation: 0.0,
                }
            });
            bars.push(LaidXYBar {
                series: series_index,
                x,
                y,
                w,
                h,
                hue,
                emphasized,
                label,
            });
        }
        bar_ordinal += 1;
    }
    let mut lines = Vec::new();
    let mut line_ordinal = 0usize;
    for (series_index, series) in chart.series.iter().enumerate() {
        if series.bar {
            continue;
        }
        let hue = palette_hue(series_index);
        let mut points = Vec::new();
        for (index, &value) in series.values.iter().enumerate() {
            if index >= count {
                break;
            }
            let category = category_coord(index);
            let value_axis = value_coord(value);
            points.push(if horizontal {
                Point::new(value_axis, category)
            } else {
                Point::new(category, value_axis)
            });
        }
        let mut labels = Vec::new();
        for (index, point) in points.iter().enumerate() {
            let Some(Some(label)) = series.labels.get(index) else {
                continue;
            };
            if label.trim().is_empty() {
                continue;
            }
            let (x, y, anchor) = if horizontal {
                (point.x + data_size * 0.5, point.y, XYAnchor::Start)
            } else {
                (point.x, point.y - data_size * 0.65, XYAnchor::Middle)
            };
            labels.push(LaidXYText {
                text: label.clone(),
                x,
                y,
                size: data_size,
                anchor,
                hue: Some(hue),
                inside: false,
                rotation: 0.0,
            });
        }
        lines.push(LaidXYLine {
            series: series_index,
            hue,
            points,
            emphasized: line_ordinal == 0,
            dot_radius: font * 0.28,
            labels,
        });
        line_ordinal += 1;
    }
    Layout {
        width: width.max(margin * 2.0),
        height: height.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::XYChart(XYChartLayout {
            x: margin,
            y: margin,
            w: (width - margin * 2.0).max(1.0),
            h: (height - margin * 2.0).max(1.0),
            plot_x,
            plot_y,
            plot_w,
            plot_h,
            horizontal,
            value_baseline: baseline,
            grid,
            axis_lines,
            tick_marks,
            value_labels,
            category_labels,
            x_title,
            y_title,
            bars,
            lines,
            legend,
            grid_width: 1.0 * unit,
            tick_width: chart.y_style.tick_width.min(chart.x_style.tick_width) * unit,
            axis_width: chart
                .y_style
                .axis_line_width
                .min(chart.x_style.axis_line_width)
                * unit,
        })),
    }
}

fn layout_gantt(gantt: &crate::Gantt, measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let caption_size = font * 0.83;
    let task_label_size = font * 0.92;
    let tick_size = font * 0.92;
    let progress_size = caption_size;
    let row_h = font * 2.5;
    let bar_h = font * 1.67;
    let header_h = font * 1.33;
    let marker_half = font * 0.5;
    let gap_xs = font * 0.42;
    let gap_md = font * 0.67;
    let gap_lg = font * 0.83;
    let inset = font * 0.83;
    let pill_h = font * 1.5;
    let chart_w = font * 34.0;
    let pill_pad = font * 0.83;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Gantt(GanttLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            chart_x: margin,
            chart_right: margin + chart_w,
            grid_top: margin,
            grid_bottom: margin,
            sections: Vec::new(),
            tasks: Vec::new(),
            ticks: Vec::new(),
            excluded: Vec::new(),
            markers: Vec::new(),
            today_x: None,
        })),
    };
    if gantt.tasks.is_empty() && gantt.markers.is_empty() {
        return empty();
    }
    let first = gantt
        .tasks
        .iter()
        .map(|task| task.start)
        .chain(gantt.markers.iter().map(|marker| marker.time))
        .fold(f64::INFINITY, f64::min);
    let mut last = gantt
        .tasks
        .iter()
        .map(|task| task.end)
        .chain(gantt.markers.iter().map(|marker| marker.time))
        .fold(f64::NEG_INFINITY, f64::max);
    if !first.is_finite() || !last.is_finite() {
        return empty();
    }
    if last <= first {
        last = first
            + if gantt.displays_time && !gantt.displays_date {
                1.0 / 24.0
            } else {
                1.0
            };
    }
    let mut left_w = 0.0f64;
    for task in &gantt.tasks {
        if !gantt.compact && !task.milestone {
            left_w = left_w.max(measure(&task.label, task_label_size).0);
        }
    }
    for section in &gantt.sections {
        left_w = left_w.max(measure(&section.to_uppercase(), caption_size).0);
    }
    if left_w > 0.0 {
        left_w += gap_lg;
    }
    let chart_x = margin + left_w;
    let chart_right = chart_x + chart_w;
    let scale = chart_w / (last - first);
    let x_at = |time: f64| chart_x + (time - first) * scale;
    let tick_row_y = margin + tick_size * 0.5;
    let grid_top = margin + tick_size * 1.2;
    let mut sections_out = Vec::new();
    let mut row_info: Vec<Option<(f64, usize)>> = vec![None; gantt.tasks.len()];
    let mut y_cursor = grid_top;
    let mut last_section: Option<Option<usize>> = None;
    let mut lanes: Vec<(f64, f64)> = Vec::new();
    for (index, task) in gantt.tasks.iter().enumerate() {
        if last_section != Some(task.section) {
            last_section = Some(task.section);
            lanes.clear();
            if let Some(section_index) = task.section {
                let label = gantt
                    .sections
                    .get(section_index)
                    .cloned()
                    .unwrap_or_default()
                    .to_uppercase();
                sections_out.push(LaidGanttSection {
                    label,
                    hue: section_index % 6,
                    x: margin,
                    y: y_cursor + header_h * 0.55,
                    size: caption_size,
                });
                y_cursor += header_h;
            }
        }
        let hue = if task.crit || task.milestone {
            5
        } else {
            task.section.map_or(0, |section| section % 6)
        };
        let center_y = if gantt.compact {
            if let Some((lane_y, lane_end)) = lanes.iter_mut().find(|(_, end)| task.start >= *end) {
                *lane_end = task.end;
                *lane_y
            } else {
                let y = y_cursor + row_h * 0.5;
                lanes.push((y, task.end));
                y_cursor += row_h;
                y
            }
        } else {
            let y = y_cursor + row_h * 0.5;
            y_cursor += row_h;
            y
        };
        row_info[index] = Some((center_y, hue));
    }
    let grid_bottom = y_cursor.max(grid_top + row_h * 0.5);
    let excludes_active = gantt.displays_date
        && (gantt.exclude_weekends
            || !gantt.excluded_weekdays.is_empty()
            || !gantt.excluded_dates.is_empty());
    let mut excluded: Vec<LaidGanttExcluded> = Vec::new();
    if excludes_active {
        let first_day = first.floor() as i64;
        let last_day = last.floor() as i64;
        let mut day = first_day;
        while day <= last_day && day - first_day < 40_000 {
            if crate::gantt::is_excluded_day(
                day as f64,
                &gantt.excluded_dates,
                &gantt.excluded_weekdays,
                gantt.exclude_weekends,
                gantt.weekend_friday,
            ) {
                let mut end_day = day + 1;
                while end_day <= last_day
                    && crate::gantt::is_excluded_day(
                        end_day as f64,
                        &gantt.excluded_dates,
                        &gantt.excluded_weekdays,
                        gantt.exclude_weekends,
                        gantt.weekend_friday,
                    )
                {
                    end_day += 1;
                }
                let start = (day as f64).max(first);
                let end = (end_day as f64).min(last);
                if end > start {
                    let x0 = x_at(start);
                    let x1 = x_at(end);
                    if let Some(last_band) = excluded.last_mut()
                        && (last_band.x1 - x0).abs() < 0.01
                    {
                        last_band.x1 = x1;
                    } else {
                        excluded.push(LaidGanttExcluded { x0, x1 });
                    }
                }
                day = end_day;
            } else {
                day += 1;
            }
        }
    }
    let min_gap = font * 4.6;
    let candidates = [
        1.0 / 1440.0,
        5.0 / 1440.0,
        15.0 / 1440.0,
        1.0 / 24.0,
        3.0 / 24.0,
        6.0 / 24.0,
        12.0 / 24.0,
        1.0,
        2.0,
        7.0,
        14.0,
        30.0,
        91.0,
        182.0,
        365.0,
        730.0,
        1825.0,
    ];
    let mut step = candidates
        .iter()
        .copied()
        .find(|step| step * scale >= min_gap)
        .unwrap_or(1825.0);
    let mut tick_start = first;
    let mut tick_unit: Option<String> = None;
    if let Some((count, unit)) = &gantt.tick_interval
        && let Some(custom) = crate::gantt::gantt_step_days(*count, unit)
    {
        step = custom;
        tick_unit = Some(unit.to_ascii_lowercase());
    }
    if let Some(unit) = &tick_unit
        && matches!(unit.as_str(), "week" | "weeks" | "w")
        && let Some(target) = gantt.weekday
    {
        let current = i64::from(crate::gantt::gantt_weekday(first));
        let delta = (i64::from(target) - current).rem_euclid(7) as f64;
        tick_start = first.floor() + delta;
        while tick_start < first - 1e-9 {
            tick_start += 7.0;
        }
    }
    let rule = gantt.axis_format.clone().unwrap_or_else(|| {
        if !gantt.displays_date || step < 1.0 {
            "%H:%M".to_owned()
        } else if step < 30.0 {
            "%d.%m".to_owned()
        } else if step < 365.0 {
            "%m.%Y".to_owned()
        } else {
            "%Y".to_owned()
        }
    });
    let mut ticks = Vec::new();
    let mut tick_time = tick_start;
    for _ in 0..2000 {
        if tick_time > last + step * 0.5 {
            break;
        }
        let x = x_at(tick_time);
        let text = if gantt.origin_date.is_some() {
            crate::gantt::format_gantt_time(tick_time, &rule)
        } else {
            xy_number((tick_time - first).max(0.0))
        };
        let label_x = x + gap_md;
        let fits = label_x + measure(&text, tick_size).0 + gap_xs <= chart_right;
        ticks.push(LaidGanttTick {
            x,
            label: fits.then_some(text),
            label_x,
            label_y: tick_row_y,
            label_size: tick_size,
            grid_top,
            grid_bottom,
        });
        tick_time += step;
    }
    let now = options.now;
    let today_x = (gantt.today_marker && gantt.displays_date && now >= first && now <= last)
        .then(|| x_at(now));
    let mut tasks_out = Vec::new();
    let mut max_content_right = chart_right;
    for (index, task) in gantt.tasks.iter().enumerate() {
        let Some((center_y, hue)) = row_info[index] else {
            continue;
        };
        let start_x = x_at(task.start);
        let end_x = x_at(task.end);
        let (x0, x1) = if task.milestone {
            (start_x, end_x)
        } else {
            (start_x, end_x.max(start_x + bar_h))
        };
        let (label_x, label_backed) = if task.milestone {
            let center = (x0 + x1) * 0.5;
            (
                center + marker_half * std::f64::consts::SQRT_2 + gap_md,
                true,
            )
        } else if gantt.compact {
            (x1 + gap_lg, true)
        } else {
            (margin, false)
        };
        max_content_right =
            max_content_right.max(label_x + measure(&task.label, task_label_size).0);
        let progress = if task.milestone {
            None
        } else {
            let fraction = if task.done {
                Some(1.0)
            } else if gantt.origin_date.is_some() && gantt.displays_date && task.end > task.start {
                Some(((now - task.start) / (task.end - task.start)).clamp(0.0, 1.0))
            } else {
                None
            };
            fraction.and_then(|fraction| {
                let text = format!("{:.0}%", fraction * 100.0);
                let available = (x1 - x0).max(bar_h);
                let needed = measure(&text, progress_size).0 * 1.08 + inset * 2.0;
                (available >= needed).then_some(LaidGanttProgress {
                    text,
                    x: x0 + inset,
                    y: center_y,
                    size: progress_size,
                })
            })
        };
        tasks_out.push(LaidGanttTask {
            label: task.label.clone(),
            hue,
            x0,
            x1,
            y: center_y,
            h: bar_h,
            marker_half,
            milestone: task.milestone,
            active: task.active,
            done: task.done,
            crit: task.crit,
            label_x,
            label_y: center_y,
            label_size: task_label_size,
            label_backed,
            progress,
        });
    }
    let pill_top = grid_bottom + gap_xs;
    let mut markers_out = Vec::new();
    for marker in &gantt.markers {
        let x = x_at(marker.time);
        let pill_w = measure(&marker.label, caption_size).0 * 1.08 + pill_pad * 2.0;
        let pill_x = (x - pill_w * 0.5).max(margin);
        max_content_right = max_content_right.max(pill_x + pill_w);
        markers_out.push(LaidGanttMarker {
            label: marker.label.clone(),
            hue: 0,
            x,
            y_top: grid_top,
            y_bottom: grid_bottom,
            pill_x,
            pill_y: pill_top + pill_h * 0.5,
            pill_w,
            pill_h,
            text_size: caption_size,
        });
    }
    let bottom = if markers_out.is_empty() {
        grid_bottom + margin
    } else {
        grid_bottom + gap_xs + pill_h + margin
    };
    let width = (chart_right + margin).max(max_content_right + margin);
    Layout {
        width: width.max(margin * 2.0),
        height: bottom.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Gantt(GanttLayout {
            x: margin,
            y: margin,
            w: (width - margin * 2.0).max(1.0),
            h: (bottom - margin * 2.0).max(1.0),
            chart_x,
            chart_right,
            grid_top,
            grid_bottom,
            sections: sections_out,
            tasks: tasks_out,
            ticks,
            excluded,
            markers: markers_out,
            today_x,
        })),
    }
}

fn layout_sankey(sankey: &crate::Sankey, measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Sankey(SankeyLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            chart_x: margin,
            chart_y: margin,
            chart_w: 1.0,
            chart_h: 1.0,
            nodes: Vec::new(),
            links: Vec::new(),
        })),
    };
    let count = sankey.nodes.len();
    let mut links: Vec<&crate::SankeyLink> = Vec::new();
    let mut link_indices: Vec<usize> = Vec::new();
    for (index, link) in sankey.links.iter().enumerate() {
        if link.source < count
            && link.target < count
            && link.source != link.target
            && link.value.is_finite()
            && link.value > 0.0
        {
            links.push(link);
            link_indices.push(index);
        }
    }
    if count == 0 || links.is_empty() {
        return empty();
    }
    let mut incoming = vec![0.0f64; count];
    let mut outgoing = vec![0.0f64; count];
    for link in &links {
        outgoing[link.source] += link.value;
        incoming[link.target] += link.value;
    }
    let size: Vec<f64> = (0..count)
        .map(|node| incoming[node].max(outgoing[node]))
        .collect();
    // Break cycles with a DFS back-edge pass before longest-path layering;
    // otherwise a mutual link pair raises both nodes to the last column and
    // their ribbons collapse into each other.
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (index, link) in links.iter().enumerate() {
        adjacency[link.source].push(index);
    }
    let mut state = vec![0u8; count];
    let mut back = vec![false; links.len()];
    fn visit(
        node: usize,
        links: &[&crate::SankeyLink],
        adjacency: &[Vec<usize>],
        state: &mut [u8],
        back: &mut [bool],
    ) {
        state[node] = 1;
        for &index in &adjacency[node] {
            let target = links[index].target;
            if state[target] == 1 {
                back[index] = true;
            } else if state[target] == 0 {
                visit(target, links, adjacency, state, back);
            }
        }
        state[node] = 2;
    }
    for node in 0..count {
        if state[node] == 0 {
            visit(node, &links, &adjacency, &mut state, &mut back);
        }
    }
    let mut column = vec![0usize; count];
    for _ in 0..count {
        let mut changed = false;
        for (index, link) in links.iter().enumerate() {
            if back[index] {
                continue;
            }
            let next = column[link.source] + 1;
            if next > column[link.target] {
                column[link.target] = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let last_before = column.iter().copied().max().unwrap_or(0);
    let align_justify = sankey.node_alignment == "justify";
    if align_justify {
        for (node, slot) in column.iter_mut().enumerate() {
            let is_sink = links.iter().all(|link| link.source != node);
            if is_sink {
                *slot = last_before;
            }
        }
    }
    let last = last_before;
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); last + 1];
    for node in 0..count {
        columns[column[node]].push(node);
    }
    let left_side: Vec<bool> = (0..count)
        .map(|node| {
            if sankey.label_style == "outlined" {
                column[node] * 2 > last
            } else {
                last > 0 && column[node] == last
            }
        })
        .collect();
    let labels: Vec<String> = sankey
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            if sankey.show_values {
                format!("{}  {}", node.name, pie_number(size[index]))
            } else {
                node.name.clone()
            }
        })
        .collect();
    let left_w = (0..count)
        .filter(|&node| left_side[node])
        .map(|node| measure(&labels[node], font).0)
        .fold(0.0, f64::max);
    let right_w = (0..count)
        .filter(|&node| !left_side[node])
        .map(|node| measure(&labels[node], font).0)
        .fold(0.0, f64::max);
    let label_gap = font * 0.45;
    let left_reserve = if left_w > 0.0 {
        left_w + label_gap
    } else {
        0.0
    };
    let right_reserve = if right_w > 0.0 {
        right_w + label_gap
    } else {
        0.0
    };
    let wanted_w = sankey.width.unwrap_or(800.0).max(260.0);
    let wanted_h = sankey.height.unwrap_or(400.0).max(160.0);
    let node_width = sankey.node_width.unwrap_or(10.0);
    let node_padding = sankey.node_padding.unwrap_or(12.0);
    let chart_w = (wanted_w - margin * 2.0 - left_reserve - right_reserve).max(font * 12.0);
    let chart_h = (wanted_h - margin * 2.0).max(font * 6.0);
    let chart_x = margin + left_reserve;
    let chart_y = margin;
    let total_w = margin * 2.0 + left_reserve + chart_w + right_reserve;
    let total_h = margin * 2.0 + chart_h;
    let mut scale = f64::MAX;
    for column_nodes in &columns {
        if column_nodes.is_empty() {
            continue;
        }
        let sum: f64 = column_nodes.iter().map(|&node| size[node]).sum();
        if sum > 0.0 {
            let available =
                (chart_h - node_padding * column_nodes.len().saturating_sub(1) as f64).max(1.0);
            scale = scale.min(available / sum);
        }
    }
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        chart_h.max(1.0)
    };
    let mut top = vec![0.0f64; count];
    let stack = |columns: &[Vec<usize>], top: &mut Vec<f64>| {
        for column_nodes in columns {
            let total = column_nodes
                .iter()
                .map(|&node| size[node] * scale)
                .sum::<f64>()
                + node_padding * column_nodes.len().saturating_sub(1) as f64;
            let mut y = chart_y + (chart_h - total).max(0.0) / 2.0;
            for &node in column_nodes {
                top[node] = y;
                y += size[node] * scale + node_padding;
            }
        }
    };
    stack(&columns, &mut top);
    for _ in 0..8 {
        for column_nodes in &mut columns {
            let mut keyed: Vec<(f64, usize)> = column_nodes
                .iter()
                .map(|&node| {
                    let near = links.iter().filter_map(|link| {
                        if link.source == node {
                            Some((link.target, link.value))
                        } else if link.target == node {
                            Some((link.source, link.value))
                        } else {
                            None
                        }
                    });
                    let (sum, weight) = near.fold((0.0, 0.0), |(sum, weight), (other, value)| {
                        (
                            sum + (top[other] + size[other] * scale * 0.5) * value,
                            weight + value,
                        )
                    });
                    let centre = if weight > 0.0 {
                        sum / weight
                    } else {
                        top[node]
                    };
                    (centre, node)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            *column_nodes = keyed.into_iter().map(|(_, node)| node).collect();
        }
        stack(&columns, &mut top);
    }
    let span = (chart_w - node_width).max(1.0);
    let step = span / last.max(1) as f64;
    let x_of = |node: usize| match sankey.node_alignment.as_str() {
        "left" => chart_x + column[node] as f64 * step,
        "right" => chart_x + span - (last.saturating_sub(column[node])) as f64 * step,
        "center" => (chart_x + span * 0.5 + (column[node] as f64 - last as f64 * 0.5) * step)
            .clamp(chart_x, chart_x + span),
        _ => chart_x + column[node] as f64 * step,
    };
    let outlined = sankey.label_style == "outlined";
    let nodes: Vec<LaidSankeyNode> = sankey
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let x = x_of(index);
            let y = top[index];
            let h = (size[index] * scale).max(1.0);
            let label_x = if left_side[index] {
                x - label_gap
            } else {
                x + node_width + label_gap
            };
            LaidSankeyNode {
                name: node.name.clone(),
                hue: node.hue.unwrap_or(index % 6),
                x,
                y,
                w: node_width,
                h,
                column: column[index],
                label: LaidXYText {
                    text: labels[index].clone(),
                    x: label_x,
                    y: y + h * 0.5,
                    size: font,
                    anchor: if left_side[index] {
                        XYAnchor::End
                    } else {
                        XYAnchor::Start
                    },
                    hue: None,
                    inside: outlined,
                    rotation: 0.0,
                },
            }
        })
        .collect();
    let mut out = top.clone();
    let mut into = top.clone();
    let mut order: Vec<usize> = (0..links.len()).collect();
    order.sort_by(|&left, &right| {
        top[links[left].target]
            .total_cmp(&top[links[right].target])
            .then(top[links[left].source].total_cmp(&top[links[right].source]))
    });
    let mut laid_links = Vec::with_capacity(links.len());
    for index in order {
        let link = links[index];
        let thickness = link.value * scale;
        let from_x = x_of(link.source) + node_width;
        let to_x = x_of(link.target);
        let from_y = out[link.source];
        let to_y = into[link.target];
        laid_links.push(LaidSankeyLink {
            source: link.source,
            target: link.target,
            index: link_indices[index],
            from_x,
            to_x,
            from_y,
            to_y,
            thickness,
            source_hue: nodes[link.source].hue,
            target_hue: nodes[link.target].hue,
            color: sankey.link_color,
        });
        out[link.source] = from_y + thickness;
        into[link.target] = to_y + thickness;
    }
    Layout {
        width: total_w,
        height: total_h,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Sankey(SankeyLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            chart_x,
            chart_y,
            chart_w,
            chart_h,
            nodes,
            links: laid_links,
        })),
    }
}

fn layout_gitgraph(git: &crate::GitGraph, measure: Measure<'_>, options: Options) -> Layout {
    let font = options.font_size;
    let margin = options.margin;
    let small = font * 0.92;
    let caption = font * 0.83;
    let radius = font * 0.58;
    let lane_step = font * 6.0;
    let step = font * 4.0;
    let gap_md = font * 0.5;
    let gap_lg = font * 0.75;
    let gap_xl = font * 1.0;
    let chip_pad_x = font * 0.6;
    let chip_h = caption * 1.5;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::GitGraph(GitGraphLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            orientation: git.orientation.clone(),
            branches: Vec::new(),
            edges: Vec::new(),
            commits: Vec::new(),
        })),
    };
    if git.commits.is_empty() || git.branches.is_empty() {
        return empty();
    }
    let lane_count = git.branches.len();
    let mut order: Vec<usize> = (0..lane_count).collect();
    let branch_key = |idx: usize| -> (u8, f64, usize) {
        if idx == 0 {
            if git.main_branch_order == 0.0 {
                (0, 0.0, 0)
            } else {
                (2, git.main_branch_order, 0)
            }
        } else if let Some(value) = git.branches[idx].order {
            (2, value, idx)
        } else {
            (1, idx as f64, idx)
        }
    };
    order.sort_by(|&a, &b| {
        let (ka, kb) = (branch_key(a), branch_key(b));
        ka.0.cmp(&kb.0)
            .then(ka.1.total_cmp(&kb.1))
            .then(ka.2.cmp(&kb.2))
    });
    let mut rank = vec![0usize; lane_count];
    for (visual, &lane) in order.iter().enumerate() {
        rank[lane] = visual;
    }
    let lane_hue = |lane: usize| rank[lane] % 6;
    let tag_size: Vec<Option<(f64, f64)>> = git
        .commits
        .iter()
        .map(|commit| {
            commit
                .tag
                .as_ref()
                .map(|tag| (measure(tag, caption).0 * 1.08 + chip_pad_x * 2.0, chip_h))
        })
        .collect();
    let commit_rotation = if git.rotate_commit_label { -45.0 } else { 0.0 };
    let label_size: Vec<Option<(f64, f64)>> = git
        .commits
        .iter()
        .map(|commit| {
            if git.show_commit_label {
                commit.id.as_ref().map(|id| measure(id, small))
            } else {
                None
            }
        })
        .collect();
    let max_label_box_h = label_size
        .iter()
        .filter_map(|size| {
            size.map(|(width, height)| xy_rotated_extent(width, height, commit_rotation).1)
        })
        .fold(small * 1.5, f64::max);
    let max_label_box_w = label_size
        .iter()
        .filter_map(|size| {
            size.map(|(width, height)| xy_rotated_extent(width, height, commit_rotation).0)
        })
        .fold(0.0, f64::max);
    let room: Vec<f64> = git
        .commits
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let id_room = label_size[index].map_or(0.0, |(width, _)| width);
            let tag_room = tag_size[index].map_or(0.0, |(width, _)| width);
            id_room.max(tag_room)
        })
        .collect();
    let mut level = vec![0usize; git.commits.len()];
    for (index, commit) in git.commits.iter().enumerate() {
        if git.parallel_commits {
            let parent_level = commit
                .parents
                .iter()
                .filter(|&&parent| parent < index)
                .map(|&parent| level[parent] + 1)
                .max();
            level[index] = parent_level.unwrap_or(0);
        } else {
            level[index] = index;
        }
    }
    let max_level = level.iter().copied().max().unwrap_or(0);
    let mut level_room = vec![0.0f64; max_level + 1];
    for (index, &commit_level) in level.iter().enumerate() {
        level_room[commit_level] = level_room[commit_level].max(room[index]);
    }
    let horizontal = git.orientation == "LR";
    let mut along_level = vec![0.0f64; max_level + 1];
    if horizontal {
        for index in 1..=max_level {
            let gap = step.max((level_room[index - 1] + level_room[index]) * 0.5 + gap_lg);
            along_level[index] = along_level[index - 1] + gap;
        }
    } else {
        for (index, value) in along_level.iter_mut().enumerate() {
            *value = index as f64 * step;
        }
    }
    let along_max = along_level[max_level];
    let along: Vec<f64> = level.iter().map(|&l| along_level[l]).collect();
    let branch_label_w = if git.show_branches {
        git.branches
            .iter()
            .map(|branch| measure(&branch.name, small).0 * 1.08)
            .fold(0.0, f64::max)
    } else {
        0.0
    };
    let max_room = room.iter().copied().fold(0.0, f64::max);
    let lane_spread =
        lane_step.max((max_room * 2.0 + radius * 2.0 + gap_md * 2.0).max(branch_label_w + gap_md));
    let mut commits_out: Vec<LaidGitCommit> = Vec::with_capacity(git.commits.len());
    let mut edges_out: Vec<LaidGitEdge> = Vec::new();
    let mut branches_out: Vec<LaidGitBranch> = Vec::new();
    let mut positions: Vec<Point> = vec![Point::new(0.0, 0.0); git.commits.len()];
    let (total_w, total_h);
    if git.orientation == "LR" {
        let names_w = if git.show_branches {
            branch_label_w + gap_xl
        } else {
            0.0
        };
        let x0 = margin + names_w + step * 0.5;
        let has_tag = git.commits.iter().any(|commit| commit.tag.is_some());
        let has_id = git.show_commit_label && git.commits.iter().any(|commit| commit.id.is_some());
        let top_pad = margin + radius + gap_md + if has_tag { chip_h } else { 0.0 };
        let bottom_pad = margin + radius + gap_md + if has_id { max_label_box_h } else { 0.0 };
        let lane_y = |lane: usize| top_pad + rank[lane] as f64 * lane_step;
        let last_x = x0 + along_max;
        let branch_end = last_x + step * 0.5;
        total_h = top_pad + (lane_count.saturating_sub(1)) as f64 * lane_step + bottom_pad;
        total_w = (branch_end + margin).max(last_x + max_room.max(max_label_box_w) * 0.5 + margin);
        for commit in 0..git.commits.len() {
            positions[commit] = Point::new(x0 + along[commit], lane_y(git.commits[commit].lane));
        }
        if git.show_branches {
            for (lane, branch) in git.branches.iter().enumerate() {
                let hue = lane_hue(lane);
                let y = lane_y(lane);
                branches_out.push(LaidGitBranch {
                    name: branch.name.clone(),
                    hue,
                    line_from: Point::new(margin + names_w, y),
                    line_to: Point::new(branch_end, y),
                    label: LaidGitLabel {
                        text: branch.name.clone(),
                        x: margin + names_w * 0.5,
                        y,
                        size: small,
                        anchor: XYAnchor::Middle,
                        hue: Some(hue),
                        backed: true,
                        bold: true,
                        rotation: 0.0,
                    },
                });
            }
        }
        for (index, commit) in git.commits.iter().enumerate() {
            let point = positions[index];
            let hue = lane_hue(commit.lane);
            let label = (git.show_commit_label && commit.id.is_some()).then(|| {
                let id = commit.id.clone().unwrap_or_default();
                let rotated_h = label_size[index]
                    .map(|(width, height)| xy_rotated_extent(width, height, commit_rotation).1)
                    .unwrap_or(0.0);
                let y = if git.rotate_commit_label {
                    point.y + radius + gap_md + rotated_h * 0.5
                } else {
                    point.y + radius + gap_md + small * 0.6
                };
                LaidGitLabel {
                    text: id,
                    x: point.x,
                    y,
                    size: small,
                    anchor: XYAnchor::Middle,
                    hue: None,
                    backed: true,
                    bold: false,
                    rotation: commit_rotation,
                }
            });
            let tag = tag_size[index]
                .zip(commit.tag.as_ref())
                .map(|((w, h), text)| {
                    let cx = point.x;
                    let cy = point.y - radius - gap_md - h * 0.5;
                    LaidGitTag {
                        text: text.clone(),
                        hue,
                        x: cx - w * 0.5,
                        y: cy - h * 0.5,
                        w,
                        h,
                        text_x: cx,
                        text_y: cy,
                        text_size: caption,
                    }
                });
            commits_out.push(LaidGitCommit {
                lane: commit.lane,
                hue,
                x: point.x,
                y: point.y,
                radius,
                mark: commit.mark,
                label,
                tag,
            });
        }
        for (index, commit) in git.commits.iter().enumerate() {
            for (parent_ordinal, &parent) in commit.parents.iter().enumerate() {
                if parent >= git.commits.len() {
                    continue;
                }
                let from = positions[parent];
                let to = positions[index];
                let edge_hue = lane_hue(if parent_ordinal == 0 {
                    commit.lane
                } else {
                    git.commits[parent].lane
                });
                let curved = git.commits[parent].lane != commit.lane;
                let (c1, c2) = if curved {
                    let control = (to.x - from.x).abs().max(0.0) * 0.45;
                    let control = control.max(step * 0.5);
                    (
                        Point::new(from.x + control, from.y),
                        Point::new(to.x - control, to.y),
                    )
                } else {
                    (
                        Point::new(from.x + (to.x - from.x) / 3.0, from.y),
                        Point::new(from.x + (to.x - from.x) * 2.0 / 3.0, from.y),
                    )
                };
                edges_out.push(LaidGitEdge {
                    from,
                    c1,
                    c2,
                    to,
                    hue: edge_hue,
                    dashed: commit.mark == GitMark::Pick && parent_ordinal > 0,
                });
            }
        }
    } else {
        let node_pad = radius.max(chip_h * 0.5);
        let left_extra = margin + radius + gap_md + max_room;
        let right_extra = margin + radius + gap_md + max_room;
        let lane_x = |lane: usize| left_extra + rank[lane] as f64 * lane_spread;
        total_w = left_extra + (lane_count.saturating_sub(1)) as f64 * lane_spread + right_extra;
        if git.orientation == "TB" {
            let branch_y = margin + small * 0.75;
            let top_offset = margin + small * 1.5 + gap_lg + node_pad;
            let y_at = |a: f64| top_offset + a;
            total_h = y_at(along_max) + step * 0.5 + margin;
            for commit in 0..git.commits.len() {
                positions[commit] =
                    Point::new(lane_x(git.commits[commit].lane), y_at(along[commit]));
            }
            if git.show_branches {
                for (lane, branch) in git.branches.iter().enumerate() {
                    let hue = lane_hue(lane);
                    let x = lane_x(lane);
                    branches_out.push(LaidGitBranch {
                        name: branch.name.clone(),
                        hue,
                        line_from: Point::new(x, top_offset - gap_lg),
                        line_to: Point::new(x, y_at(along_max) + step * 0.35),
                        label: LaidGitLabel {
                            text: branch.name.clone(),
                            x,
                            y: branch_y,
                            size: small,
                            anchor: XYAnchor::Middle,
                            hue: Some(hue),
                            backed: true,
                            bold: true,
                            rotation: 0.0,
                        },
                    });
                }
            }
        } else {
            let top_offset = margin + node_pad;
            let bottom_offset = top_offset + along_max;
            let branch_y = bottom_offset + step * 0.45 + small * 0.75;
            total_h = branch_y + small * 0.75 + margin;
            for commit in 0..git.commits.len() {
                positions[commit] = Point::new(
                    lane_x(git.commits[commit].lane),
                    bottom_offset - along[commit],
                );
            }
            if git.show_branches {
                for (lane, branch) in git.branches.iter().enumerate() {
                    let hue = lane_hue(lane);
                    let x = lane_x(lane);
                    branches_out.push(LaidGitBranch {
                        name: branch.name.clone(),
                        hue,
                        line_from: Point::new(x, top_offset),
                        line_to: Point::new(x, bottom_offset + step * 0.35),
                        label: LaidGitLabel {
                            text: branch.name.clone(),
                            x,
                            y: branch_y,
                            size: small,
                            anchor: XYAnchor::Middle,
                            hue: Some(hue),
                            backed: true,
                            bold: true,
                            rotation: 0.0,
                        },
                    });
                }
            }
        }
        for (index, commit) in git.commits.iter().enumerate() {
            let point = positions[index];
            let hue = lane_hue(commit.lane);
            let label = (git.show_commit_label && commit.id.is_some()).then(|| {
                let id = commit.id.clone().unwrap_or_default();
                LaidGitLabel {
                    text: id,
                    x: point.x + radius + gap_md,
                    y: point.y,
                    size: small,
                    anchor: XYAnchor::Start,
                    hue: None,
                    backed: true,
                    bold: false,
                    rotation: commit_rotation,
                }
            });
            let tag = tag_size[index]
                .zip(commit.tag.as_ref())
                .map(|((w, h), text)| {
                    let cx = point.x - radius - gap_md - w * 0.5;
                    LaidGitTag {
                        text: text.clone(),
                        hue,
                        x: cx - w * 0.5,
                        y: point.y - h * 0.5,
                        w,
                        h,
                        text_x: cx,
                        text_y: point.y,
                        text_size: caption,
                    }
                });
            commits_out.push(LaidGitCommit {
                lane: commit.lane,
                hue,
                x: point.x,
                y: point.y,
                radius,
                mark: commit.mark,
                label,
                tag,
            });
        }
        for (index, commit) in git.commits.iter().enumerate() {
            for (parent_ordinal, &parent) in commit.parents.iter().enumerate() {
                if parent >= git.commits.len() {
                    continue;
                }
                let from = positions[parent];
                let to = positions[index];
                let edge_hue = lane_hue(if parent_ordinal == 0 {
                    commit.lane
                } else {
                    git.commits[parent].lane
                });
                let curved = git.commits[parent].lane != commit.lane;
                let (c1, c2) = if curved {
                    let control = (to.y - from.y).abs() * 0.45;
                    let control = control.max(step * 0.5);
                    let direction = if git.orientation == "TB" { 1.0 } else { -1.0 };
                    (
                        Point::new(from.x, from.y + control * direction),
                        Point::new(to.x, to.y - control * direction),
                    )
                } else {
                    (
                        Point::new(from.x, from.y + (to.y - from.y) / 3.0),
                        Point::new(from.x, from.y + (to.y - from.y) * 2.0 / 3.0),
                    )
                };
                edges_out.push(LaidGitEdge {
                    from,
                    c1,
                    c2,
                    to,
                    hue: edge_hue,
                    dashed: commit.mark == GitMark::Pick && parent_ordinal > 0,
                });
            }
        }
    }
    Layout {
        width: total_w.max(margin * 2.0),
        height: total_h.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::GitGraph(GitGraphLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            orientation: git.orientation.clone(),
            branches: branches_out,
            edges: edges_out,
            commits: commits_out,
        })),
    }
}

struct BlockMetrics {
    font: f64,
    gap: f64,
    row_gap: f64,
    pad: f64,
    caption: f64,
    min_col: f64,
    arrow_head: f64,
}

enum BlockTempKind {
    Node {
        id: String,
        label: String,
        shape: Shape,
        arrow: Option<crate::BlockArrow>,
    },
    Group {
        id: String,
        title: Option<String>,
    },
}

struct BlockTemp {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    kind: BlockTempKind,
}

fn block_leaf_dims(
    label: &str,
    arrow: Option<crate::BlockArrow>,
    shape: Shape,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    metrics: &BlockMetrics,
) -> (f64, f64) {
    let (text_w, text_h) = measure(label, metrics.font);
    let pad_x = metrics.font * 0.95;
    let pad_y = metrics.font * 0.75;
    let mut width = (text_w + pad_x * 2.0).max(metrics.font * 3.2);
    let mut height = (text_h + pad_y * 2.0).max(metrics.font * 2.6);
    if let Some(direction) = arrow {
        match direction {
            crate::BlockArrow::Left | crate::BlockArrow::Right => width += metrics.arrow_head,
            crate::BlockArrow::Up | crate::BlockArrow::Down => height += metrics.arrow_head,
        }
    } else if matches!(shape, Shape::Circle | Shape::DoubleCircle | Shape::Diamond) {
        let side = (text_w.max(text_h) + metrics.font * 1.8).max(metrics.font * 3.2);
        width = side;
        height = side;
    }
    (width, height)
}

fn block_item_span(item: &crate::BlockItem) -> usize {
    match item {
        crate::BlockItem::Leaf { span, .. }
        | crate::BlockItem::Space { span }
        | crate::BlockItem::Group { span, .. } => *span,
    }
}

fn block_natural(
    items: &[crate::BlockItem],
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    metrics: &BlockMetrics,
) -> f64 {
    let mut widest = metrics.min_col;
    for item in items {
        match item {
            crate::BlockItem::Leaf {
                label,
                shape,
                span,
                arrow,
                ..
            } if *span == 1 => {
                widest = widest.max(block_leaf_dims(label, *arrow, *shape, measure, metrics).0);
            }
            crate::BlockItem::Group { children, .. } => {
                widest = widest.max(block_natural(children, measure, metrics));
            }
            _ => {}
        }
    }
    widest
}

#[allow(clippy::too_many_arguments)]
fn block_lay(
    items: &[crate::BlockItem],
    columns: Option<usize>,
    origin: Point,
    width: f64,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
    metrics: &BlockMetrics,
    out: &mut Vec<BlockTemp>,
) -> f64 {
    let columns = columns
        .filter(|value| *value > 0)
        .unwrap_or_else(|| items.iter().map(block_item_span).sum::<usize>().max(1));
    let col_width = (width - metrics.gap * (columns.saturating_sub(1)) as f64) / columns as f64;
    let mut cursor = 0usize;
    let mut y = origin.y;
    let mut row_height = 0.0f64;
    let mut row: Vec<usize> = Vec::new();
    for item in items {
        let span = block_item_span(item).min(columns).max(1);
        if cursor + span > columns {
            for index in row.drain(..) {
                out[index].h = row_height;
            }
            y += row_height + metrics.row_gap;
            cursor = 0;
            row_height = 0.0;
        }
        let x = origin.x + cursor as f64 * (col_width + metrics.gap);
        let cell_w = span as f64 * col_width + (span.saturating_sub(1)) as f64 * metrics.gap;
        let tall = match item {
            crate::BlockItem::Leaf {
                id,
                label,
                shape,
                arrow,
                ..
            } => {
                let dims = block_leaf_dims(label, *arrow, *shape, measure, metrics);
                let index = out.len();
                out.push(BlockTemp {
                    x,
                    y,
                    w: cell_w,
                    h: dims.1,
                    kind: BlockTempKind::Node {
                        id: id.clone(),
                        label: label.clone(),
                        shape: *shape,
                        arrow: *arrow,
                    },
                });
                row.push(index);
                dims.1
            }
            crate::BlockItem::Space { .. } => 0.0,
            crate::BlockItem::Group {
                id,
                title,
                columns: inner_columns,
                children,
                ..
            } => {
                let index = out.len();
                out.push(BlockTemp {
                    x,
                    y,
                    w: cell_w,
                    h: 0.0,
                    kind: BlockTempKind::Group {
                        id: id.clone(),
                        title: title.clone(),
                    },
                });
                let title_h = title.as_ref().map_or(0.0, |text| {
                    measure(text, metrics.caption).1 + metrics.gap * 0.35
                });
                let head = metrics.pad + title_h;
                let child_h = block_lay(
                    children,
                    *inner_columns,
                    Point::new(x + metrics.pad, y + head),
                    (cell_w - metrics.pad * 2.0).max(1.0),
                    measure,
                    metrics,
                    out,
                );
                let group_h = head + child_h + metrics.pad;
                out[index].h = group_h;
                group_h
            }
        };
        row_height = row_height.max(tall);
        cursor += span;
    }
    for index in row.drain(..) {
        out[index].h = row_height;
    }
    y + row_height - origin.y
}

fn layout_block(block: &crate::BlockDiagram, mut measure: Measure<'_>, options: Options) -> Layout {
    let margin = options.margin;
    let font = options.font_size;
    let metrics = BlockMetrics {
        font,
        gap: font * 2.2,
        row_gap: font * 2.8,
        pad: font * 1.0,
        caption: font * 0.83,
        min_col: font * 8.0,
        arrow_head: font * 2.0,
    };
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Block(BlockLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            groups: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
        })),
    };
    if block.items.is_empty() {
        return empty();
    }
    let columns = block.columns.filter(|value| *value > 0).unwrap_or_else(|| {
        block
            .items
            .iter()
            .map(block_item_span)
            .sum::<usize>()
            .max(1)
    });
    let natural = block_natural(&block.items, &mut measure, &metrics);
    let content_w = columns as f64 * natural + metrics.gap * (columns.saturating_sub(1)) as f64;
    let mut temps = Vec::new();
    let content_h = block_lay(
        &block.items,
        Some(columns),
        Point::new(margin, margin),
        content_w,
        &mut measure,
        &metrics,
        &mut temps,
    );
    let total_w = margin * 2.0 + content_w;
    let total_h = margin * 2.0 + content_h;
    let mut groups = Vec::new();
    let mut nodes = Vec::new();
    let mut node_rects: HashMap<String, (f64, f64, f64, f64, usize)> = HashMap::new();
    let mut hue_counter = 0usize;
    for temp in &temps {
        match &temp.kind {
            BlockTempKind::Group { id, title } => {
                let title_text = title.as_ref().map(|text| {
                    let (_, text_h) = measure(text, metrics.caption);
                    let title_h = text_h + metrics.gap * 0.35;
                    LaidBlockText {
                        text: text.clone(),
                        x: temp.x + metrics.pad,
                        y: temp.y + metrics.pad * 0.5 + title_h * 0.5,
                        size: metrics.caption,
                    }
                });
                node_rects.insert(id.clone(), (temp.x, temp.y, temp.w, temp.h, 0));
                groups.push(LaidBlockGroup {
                    id: id.clone(),
                    x: temp.x,
                    y: temp.y,
                    w: temp.w,
                    h: temp.h,
                    title: title_text,
                });
            }
            BlockTempKind::Node {
                id,
                label,
                shape,
                arrow,
            } => {
                let default_hue = hue_counter % 6;
                hue_counter += 1;
                let hue = block.hues.get(id).copied().unwrap_or(default_hue);
                let stroke_hue = block.stroke_hues.get(id).copied();
                let (w, h) = block_leaf_dims(label, *arrow, *shape, &mut measure, &metrics);
                let (x, y, node_w, node_h) = if arrow.is_some()
                    || !matches!(shape, Shape::Circle | Shape::DoubleCircle | Shape::Diamond)
                {
                    (temp.x, temp.y, temp.w, temp.h)
                } else {
                    (
                        temp.x + (temp.w - w).max(0.0) * 0.5,
                        temp.y + (temp.h - h).max(0.0) * 0.5,
                        w.min(temp.w),
                        h.min(temp.h),
                    )
                };
                let centre = Point::new(x + node_w * 0.5, y + node_h * 0.5);
                let head = metrics.arrow_head.min(node_w.min(node_h) * 0.45);
                let shift = match arrow {
                    Some(crate::BlockArrow::Right) => Point::new(-head * 0.5, 0.0),
                    Some(crate::BlockArrow::Left) => Point::new(head * 0.5, 0.0),
                    Some(crate::BlockArrow::Up) => Point::new(0.0, head * 0.5),
                    Some(crate::BlockArrow::Down) => Point::new(0.0, -head * 0.5),
                    None => Point::new(0.0, 0.0),
                };
                node_rects.insert(id.clone(), (x, y, node_w, node_h, hue));
                nodes.push(LaidBlockNode {
                    id: id.clone(),
                    hue,
                    stroke_hue,
                    x,
                    y,
                    w: node_w,
                    h: node_h,
                    shape: *shape,
                    arrow: *arrow,
                    label: LaidBlockText {
                        text: label.clone(),
                        x: centre.x + shift.x,
                        y: centre.y + shift.y,
                        size: font,
                    },
                });
            }
        }
    }
    let mut edges = Vec::new();
    for edge in &block.edges {
        let Some(&(ax, ay, aw, ah, from_hue)) = node_rects.get(&edge.from) else {
            continue;
        };
        let Some(&(bx, by, bw, bh, to_hue)) = node_rects.get(&edge.to) else {
            continue;
        };
        let (acx, acy) = (ax + aw * 0.5, ay + ah * 0.5);
        let (bcx, bcy) = (bx + bw * 0.5, by + bh * 0.5);
        let (dx, dy) = (bcx - acx, bcy - acy);
        let mut points = if dx.abs() >= dy.abs() {
            let start = Point::new(if dx >= 0.0 { ax + aw } else { ax }, acy);
            let end = Point::new(if dx >= 0.0 { bx } else { bx + bw }, bcy);
            let mid_x = (start.x + end.x) * 0.5;
            vec![
                start,
                Point::new(mid_x, start.y),
                Point::new(mid_x, end.y),
                end,
            ]
        } else {
            let start = Point::new(acx, if dy >= 0.0 { ay + ah } else { ay });
            let end = Point::new(bcx, if dy >= 0.0 { by } else { by + bh });
            let mid_y = (start.y + end.y) * 0.5;
            vec![
                start,
                Point::new(start.x, mid_y),
                Point::new(end.x, mid_y),
                end,
            ]
        };
        points.dedup_by(|a, b| (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01);
        let label = edge.label.as_ref().map(|text| {
            let at = midpoint(&points);
            LaidBlockText {
                text: text.clone(),
                x: at.x,
                y: at.y,
                size: metrics.caption,
            }
        });
        edges.push(LaidBlockEdge {
            points,
            label,
            from_hue,
            to_hue,
            arrow: edge.arrow,
            thick: edge.thick,
            dashed: edge.dashed,
        });
    }
    Layout {
        width: total_w.max(margin * 2.0),
        height: total_h.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Block(BlockLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            groups,
            nodes,
            edges,
        })),
    }
}

fn arch_step(side: crate::ArchSide) -> (i32, i32) {
    match side {
        crate::ArchSide::Left => (-1, 0),
        crate::ArchSide::Right => (1, 0),
        crate::ArchSide::Top => (0, -1),
        crate::ArchSide::Bottom => (0, 1),
    }
}

fn arch_normal(side: crate::ArchSide) -> (f64, f64) {
    match side {
        crate::ArchSide::Left => (-1.0, 0.0),
        crate::ArchSide::Right => (1.0, 0.0),
        crate::ArchSide::Top => (0.0, -1.0),
        crate::ArchSide::Bottom => (0.0, 1.0),
    }
}

fn arch_place(
    index: usize,
    mut at: (i32, i32),
    direction: (i32, i32),
    cells: &mut [Option<(i32, i32)>],
    taken: &mut HashMap<(i32, i32), usize>,
) {
    while taken.contains_key(&at) {
        at = (at.0 + direction.0, at.1 + direction.1);
    }
    cells[index] = Some(at);
    taken.insert(at, index);
}

fn arch_apply_align(
    groups: &[Vec<String>],
    same_row: bool,
    node_index: &HashMap<&str, usize>,
    cells: &mut [Option<(i32, i32)>],
    taken: &mut HashMap<(i32, i32), usize>,
) {
    for group in groups {
        let members: Vec<usize> = group
            .iter()
            .filter_map(|id| node_index.get(id.as_str()).copied())
            .filter(|&index| cells[index].is_some())
            .collect();
        if members.len() < 2 {
            continue;
        }
        let anchor = cells[members[0]].unwrap_or((0, 0));
        let target = if same_row { anchor.1 } else { anchor.0 };
        for &member in &members[1..] {
            let Some(old) = cells[member] else {
                continue;
            };
            let preferred = if same_row {
                (old.0, target)
            } else {
                (target, old.1)
            };
            if preferred == old {
                continue;
            }
            if taken.get(&old) == Some(&member) {
                taken.remove(&old);
            }
            let mut cell = preferred;
            if taken.contains_key(&cell) {
                for delta in 1..10_000 {
                    let mut found = false;
                    for candidate in [1, -1].map(|sign| {
                        if same_row {
                            (preferred.0 + sign * delta, preferred.1)
                        } else {
                            (preferred.0, preferred.1 + sign * delta)
                        }
                    }) {
                        if !taken.contains_key(&candidate) {
                            cell = candidate;
                            found = true;
                            break;
                        }
                    }
                    if found {
                        break;
                    }
                }
            }
            cells[member] = Some(cell);
            taken.insert(cell, member);
        }
    }
}

fn layout_architecture(
    architecture: &crate::Architecture,
    measure: Measure<'_>,
    options: Options,
) -> Layout {
    let margin = options.margin;
    let font = options.font_size;
    let pad = font * 1.0;
    let header_h = font * 1.9;
    let icon_size = font * 1.4;
    let icon_gap = font * 0.55;
    let pad_x = font * 0.9;
    let gap_x = font * 5.5;
    let gap_y = font * 4.5;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Architecture(ArchitectureLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            groups: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
        })),
    };
    if architecture.nodes.is_empty() {
        return empty();
    }
    let sizes: Vec<(f64, f64)> = architecture
        .nodes
        .iter()
        .map(|node| {
            if node.junction {
                let side = font * 1.7;
                (side, side)
            } else {
                let text_w = measure(&node.label, font).0;
                let icon_extra = if node.icon.is_some() {
                    icon_size + icon_gap
                } else {
                    0.0
                };
                (
                    (text_w + pad_x * 2.0 + icon_extra).max(font * 5.8),
                    font * 2.8,
                )
            }
        })
        .collect();
    let node_index: HashMap<&str, usize> = architecture
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.as_str(), index))
        .collect();
    let group_index: HashMap<&str, usize> = architecture
        .groups
        .iter()
        .enumerate()
        .map(|(index, group)| (group.id.as_str(), index))
        .collect();
    let count = architecture.nodes.len();
    let mut cells: Vec<Option<(i32, i32)>> = vec![None; count];
    let mut taken: HashMap<(i32, i32), usize> = HashMap::new();
    for start in 0..count {
        if cells[start].is_some() {
            continue;
        }
        let right = taken.keys().map(|cell| cell.0).max().map_or(0, |x| x + 2);
        arch_place(start, (right, 0), (0, 1), &mut cells, &mut taken);
        let mut queue = VecDeque::from([start]);
        while let Some(current) = queue.pop_front() {
            let Some(here) = cells[current] else {
                continue;
            };
            for edge in &architecture.edges {
                let Some(from) = node_index.get(edge.from.as_str()).copied() else {
                    continue;
                };
                let Some(to) = node_index.get(edge.to.as_str()).copied() else {
                    continue;
                };
                let (neighbor, side) = if from == current {
                    (to, edge.from_side)
                } else if to == current {
                    (from, edge.to_side)
                } else {
                    continue;
                };
                if cells[neighbor].is_some() {
                    continue;
                }
                let direction = arch_step(side);
                let target = (here.0 + direction.0, here.1 + direction.1);
                arch_place(neighbor, target, direction, &mut cells, &mut taken);
                queue.push_back(neighbor);
            }
        }
    }
    arch_apply_align(
        &architecture.align_rows,
        true,
        &node_index,
        &mut cells,
        &mut taken,
    );
    arch_apply_align(
        &architecture.align_columns,
        false,
        &node_index,
        &mut cells,
        &mut taken,
    );
    let xs: std::collections::BTreeSet<i32> = cells.iter().flatten().map(|cell| cell.0).collect();
    let ys: std::collections::BTreeSet<i32> = cells.iter().flatten().map(|cell| cell.1).collect();
    let mut columns: HashMap<i32, (f64, f64)> = HashMap::new();
    let mut cursor = 0.0;
    for x in xs {
        let width = (0..count)
            .filter(|&index| cells[index].is_some_and(|cell| cell.0 == x))
            .map(|index| sizes[index].0)
            .fold(0.0, f64::max);
        columns.insert(x, (cursor, width));
        cursor += width + gap_x;
    }
    let mut rows: HashMap<i32, (f64, f64)> = HashMap::new();
    let mut cursor = 0.0;
    for y in ys {
        let height = (0..count)
            .filter(|&index| cells[index].is_some_and(|cell| cell.1 == y))
            .map(|index| sizes[index].1)
            .fold(0.0, f64::max);
        rows.insert(y, (cursor, height));
        cursor += height + gap_y;
    }
    let mut node_rects: Vec<(f64, f64, f64, f64)> = vec![(0.0, 0.0, 1.0, 1.0); count];
    for index in 0..count {
        let Some(cell) = cells[index] else {
            continue;
        };
        let (col_x, col_w) = columns[&cell.0];
        let (row_y, row_h) = rows[&cell.1];
        let (node_w, node_h) = sizes[index];
        node_rects[index] = (
            col_x + (col_w - node_w) * 0.5,
            row_y + (row_h - node_h) * 0.5,
            node_w,
            node_h,
        );
    }
    let node_parent: Vec<Option<usize>> = architecture
        .nodes
        .iter()
        .map(|node| {
            node.parent
                .as_deref()
                .and_then(|parent| group_index.get(parent).copied())
        })
        .collect();
    let group_parent: Vec<Option<usize>> = architecture
        .groups
        .iter()
        .map(|group| {
            group
                .parent
                .as_deref()
                .and_then(|parent| group_index.get(parent).copied())
        })
        .collect();
    let mut group_members: Vec<Vec<usize>> = vec![Vec::new(); architecture.groups.len()];
    let mut node_ancestors: Vec<Vec<usize>> = vec![Vec::new(); count];
    for index in 0..count {
        let mut current = node_parent[index];
        while let Some(group) = current {
            group_members[group].push(index);
            node_ancestors[index].push(group);
            current = group_parent[group];
        }
    }
    let group_depth = |mut group: usize| {
        let mut depth = 0usize;
        while let Some(parent) = group_parent[group] {
            depth += 1;
            group = parent;
        }
        depth
    };
    let mut order: Vec<usize> = (0..architecture.groups.len()).collect();
    order.sort_by_key(|&group| std::cmp::Reverse(group_depth(group)));
    let mut boxes: Vec<Option<(f64, f64, f64, f64)>> = vec![None; architecture.groups.len()];
    for &group in &order {
        let members = &group_members[group];
        let mut content: Option<(f64, f64, f64, f64)> = None;
        let union = |content: &mut Option<(f64, f64, f64, f64)>, rect: (f64, f64, f64, f64)| {
            *content = Some(match *content {
                Some((x0, y0, x1, y1)) => (
                    x0.min(rect.0),
                    y0.min(rect.1),
                    x1.max(rect.0 + rect.2),
                    y1.max(rect.1 + rect.3),
                ),
                None => (rect.0, rect.1, rect.0 + rect.2, rect.1 + rect.3),
            });
        };
        for &member in members {
            union(&mut content, node_rects[member]);
        }
        for child in 0..architecture.groups.len() {
            if group_parent[child] == Some(group)
                && let Some(rect) = boxes[child]
            {
                union(&mut content, rect);
            }
        }
        if let Some((x0, y0, x1, y1)) = content {
            boxes[group] = Some((x0 - pad, y0 - pad - header_h, x1 + pad, y1 + pad));
        }
    }
    for _ in 0..2 {
        for index in 0..count {
            let rect = node_rects[index];
            let cx = rect.0 + rect.2 * 0.5;
            let cy = rect.1 + rect.3 * 0.5;
            for (group, frame) in boxes.iter().enumerate() {
                let Some((x0, y0, x1, y1)) = *frame else {
                    continue;
                };
                if node_ancestors[index].contains(&group) {
                    continue;
                }
                if cx > x0 && cx < x1 && cy > y0 && cy < y1 {
                    node_rects[index].1 = y1 + pad;
                }
            }
        }
    }
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for rect in &node_rects {
        min_x = min_x.min(rect.0);
        min_y = min_y.min(rect.1);
        max_x = max_x.max(rect.0 + rect.2);
        max_y = max_y.max(rect.1 + rect.3);
    }
    for rect in boxes.iter().flatten() {
        min_x = min_x.min(rect.0);
        min_y = min_y.min(rect.1);
        max_x = max_x.max(rect.2);
        max_y = max_y.max(rect.3);
    }
    if !min_x.is_finite() {
        return empty();
    }
    let dx = margin - min_x;
    let dy = margin - min_y;
    for rect in &mut node_rects {
        rect.0 += dx;
        rect.1 += dy;
    }
    for rect in boxes.iter_mut().flatten() {
        rect.0 += dx;
        rect.1 += dy;
        rect.2 += dx;
        rect.3 += dy;
    }
    let total_w = max_x - min_x + margin * 2.0;
    let total_h = max_y - min_y + margin * 2.0;
    let mut groups = Vec::new();
    for (index, group) in architecture.groups.iter().enumerate() {
        let Some((x0, y0, x1, y1)) = boxes[index] else {
            continue;
        };
        let title_y = y0 + header_h * 0.55;
        let icon_center_x = x0 + pad + icon_size * 0.5;
        let title_x = x0
            + pad
            + if group.icon.is_some() {
                icon_size + icon_gap
            } else {
                0.0
            };
        groups.push(LaidArchitectureGroup {
            id: group.id.clone(),
            label: group.label.clone(),
            icon: group.icon.clone(),
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
            title_x,
            title_y,
            title_size: font * 0.92,
            icon_x: icon_center_x,
            icon_y: title_y,
            icon_size,
        });
    }
    let mut nodes = Vec::new();
    let mut node_hues = vec![0usize; count];
    for (index, node) in architecture.nodes.iter().enumerate() {
        let (x, y, w, h) = node_rects[index];
        let hue = if node
            .icon
            .as_deref()
            .is_some_and(|icon| matches!(icon, "database" | "disk"))
        {
            4
        } else {
            0
        };
        node_hues[index] = hue;
        let icon = (!node.junction).then_some(node.icon.as_ref()).flatten();
        let label_x = if icon.is_some() {
            x + pad_x + icon_size + icon_gap + (w - pad_x - icon_size - icon_gap) * 0.5
        } else {
            x + w * 0.5
        };
        nodes.push(LaidArchitectureNode {
            id: node.id.clone(),
            label: if node.junction {
                String::new()
            } else {
                node.label.clone()
            },
            icon: icon.cloned(),
            junction: node.junction,
            hue,
            x,
            y,
            w,
            h,
            label_x,
            label_y: y + h * 0.5,
            label_size: font,
            icon_x: x + pad_x + icon_size * 0.5,
            icon_y: y + h * 0.5,
            icon_size,
        });
    }
    let mut edges = Vec::new();
    for edge in &architecture.edges {
        let Some(&from_index) = node_index.get(edge.from.as_str()) else {
            continue;
        };
        let Some(&to_index) = node_index.get(edge.to.as_str()) else {
            continue;
        };
        let from_rect = if edge.from_group {
            node_parent[from_index]
                .and_then(|group| boxes[group])
                .unwrap_or(node_rects[from_index])
        } else {
            node_rects[from_index]
        };
        let to_rect = if edge.to_group {
            node_parent[to_index]
                .and_then(|group| boxes[group])
                .unwrap_or(node_rects[to_index])
        } else {
            node_rects[to_index]
        };
        let boundary = |rect: (f64, f64, f64, f64), side: crate::ArchSide| match side {
            crate::ArchSide::Top => Point::new(rect.0 + rect.2 * 0.5, rect.1),
            crate::ArchSide::Bottom => Point::new(rect.0 + rect.2 * 0.5, rect.1 + rect.3),
            crate::ArchSide::Left => Point::new(rect.0, rect.1 + rect.3 * 0.5),
            crate::ArchSide::Right => Point::new(rect.0 + rect.2, rect.1 + rect.3 * 0.5),
        };
        let start = boundary(from_rect, edge.from_side);
        let end = boundary(to_rect, edge.to_side);
        let (sx, sy) = arch_normal(edge.from_side);
        let (ex, ey) = arch_normal(edge.to_side);
        let stub = font * 0.8;
        let p1 = Point::new(start.x + sx * stub, start.y + sy * stub);
        let p2 = Point::new(end.x + ex * stub, end.y + ey * stub);
        let start_h = sx != 0.0;
        let end_h = ex != 0.0;
        let mut points = vec![start, p1];
        if start_h && end_h {
            let mid_x = (p1.x + p2.x) * 0.5;
            points.push(Point::new(mid_x, p1.y));
            points.push(Point::new(mid_x, p2.y));
        } else if !start_h && !end_h {
            let mid_y = (p1.y + p2.y) * 0.5;
            points.push(Point::new(p1.x, mid_y));
            points.push(Point::new(p2.x, mid_y));
        } else if start_h {
            points.push(Point::new(p2.x, p1.y));
        } else {
            points.push(Point::new(p1.x, p2.y));
        }
        points.push(p2);
        points.push(end);
        points.dedup_by(|a, b| (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01);
        edges.push(LaidArchitectureEdge {
            points,
            from_hue: node_hues[from_index],
            to_hue: node_hues[to_index],
            arrow_start: edge.arrow_start,
            arrow_end: edge.arrow_end,
        });
    }
    Layout {
        width: total_w.max(margin * 2.0),
        height: total_h.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Architecture(ArchitectureLayout {
            x: margin,
            y: margin,
            w: (total_w - margin * 2.0).max(1.0),
            h: (total_h - margin * 2.0).max(1.0),
            groups,
            nodes,
            edges,
        })),
    }
}

fn layout_mindmap(mindmap: &crate::Mindmap, mut measure: Measure<'_>, options: Options) -> Layout {
    let margin = options.margin;
    let font = options.font_size;
    let pad = mindmap.padding.unwrap_or(font * 0.8);
    let pad_x = pad;
    let pad_y = pad * 0.55;
    let line_h = font * 1.4;
    let max_width = (mindmap.max_node_width.unwrap_or(font * 14.0) - pad_x * 2.0).max(font * 2.0);
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Mindmap(MindmapLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            nodes: Vec::new(),
            edges: Vec::new(),
        })),
    };
    if mindmap.nodes.is_empty() {
        return empty();
    }
    let count = mindmap.nodes.len();
    let root = mindmap.root.min(count - 1);
    let wrapped: Vec<Vec<String>> = mindmap
        .nodes
        .iter()
        .map(|node| timeline_wrap(&node.label, max_width, font, &mut measure))
        .collect();
    let mut node_sizes: Vec<(f64, f64)> = Vec::with_capacity(count);
    for (index, node) in mindmap.nodes.iter().enumerate() {
        let lines = &wrapped[index];
        let widest = lines
            .iter()
            .map(|line| measure(line, font).0)
            .fold(font * 2.0, f64::max);
        let mut width = widest + pad_x * 2.0;
        let mut height = lines.len().max(1) as f64 * line_h + pad_y * 2.0;
        if node.shape == crate::MindmapShape::Circle {
            let side = width.max(height);
            width = side;
            height = side;
        }
        node_sizes.push((width, height));
    }
    let max_depth = mindmap
        .nodes
        .iter()
        .map(|node| node.depth)
        .max()
        .unwrap_or(0);
    let mut column_width = vec![0.0f64; max_depth + 1];
    for (index, node) in mindmap.nodes.iter().enumerate() {
        column_width[node.depth] = column_width[node.depth].max(node_sizes[index].0);
    }
    let gap_x = font * 2.6;
    let mut column_x = vec![0.0f64; max_depth + 1];
    let mut cursor = margin;
    for depth in 0..=max_depth {
        column_x[depth] = cursor;
        cursor += column_width[depth] + gap_x;
    }
    let total_width = cursor - gap_x + margin;
    let gap_y = font * 0.9;
    let mut heights = vec![0.0f64; count];
    for index in (0..count).rev() {
        let children = &mindmap.nodes[index].children;
        let child_total = children.iter().map(|&child| heights[child]).sum::<f64>()
            + gap_y * children.len().saturating_sub(1) as f64;
        heights[index] = node_sizes[index].1.max(child_total);
    }
    let mut tops = vec![0.0f64; count];
    let mut y_stack = vec![(root, margin)];
    while let Some((index, top)) = y_stack.pop() {
        tops[index] = top + (heights[index] - node_sizes[index].1) * 0.5;
        let children = &mindmap.nodes[index].children;
        let child_total = children.iter().map(|&child| heights[child]).sum::<f64>()
            + gap_y * children.len().saturating_sub(1) as f64;
        let mut child_top = top + (heights[index] - child_total) * 0.5;
        for &child in children {
            y_stack.push((child, child_top));
            child_top += heights[child] + gap_y;
        }
    }
    let total_height = margin * 2.0 + heights[root];
    let mut branch_hue = vec![0usize; count];
    let mut next_branch = 0usize;
    for (index, node) in mindmap.nodes.iter().enumerate() {
        let hue = match node.parent {
            None => 0,
            Some(parent) if parent == root => {
                let hue = (next_branch + 1) % 6;
                next_branch += 1;
                hue
            }
            Some(parent) => branch_hue[parent],
        };
        branch_hue[index] = hue;
    }
    let mut nodes_out = Vec::with_capacity(count);
    for (index, node) in mindmap.nodes.iter().enumerate() {
        let (w, h) = node_sizes[index];
        let depth = node.depth.min(max_depth);
        let x = column_x[depth] + (column_width[depth] - w) * 0.5;
        let y = tops[index];
        let hue = mindmap
            .hues
            .get(node.id.as_deref().unwrap_or(""))
            .or_else(|| mindmap.hues.get(&node.label))
            .copied()
            .unwrap_or_else(|| {
                if mindmap.color_by_depth {
                    node.depth % 6
                } else {
                    branch_hue[index]
                }
            });
        let lines: Vec<LaidMindmapText> = wrapped[index]
            .iter()
            .enumerate()
            .map(|(line_index, line)| LaidMindmapText {
                text: line.clone(),
                x: x + w * 0.5,
                y: y + pad_y + line_h * (line_index as f64 + 0.5),
                size: font,
            })
            .collect();
        let icon_size = font * 0.9;
        nodes_out.push(LaidMindmapNode {
            id: node.id.clone(),
            label: node.label.clone(),
            shape: node.shape,
            hue,
            icon: node.icon.clone(),
            x,
            y,
            w,
            h,
            lines,
            icon_x: x + w - pad_x * 0.4,
            icon_y: y + pad_y * 0.4,
            icon_size,
        });
    }
    let mut edges_out = Vec::new();
    for (index, node) in mindmap.nodes.iter().enumerate() {
        let Some(parent) = node.parent else {
            continue;
        };
        if parent >= count || index >= count {
            continue;
        }
        let from = Point::new(
            nodes_out[parent].x + nodes_out[parent].w,
            nodes_out[parent].y + nodes_out[parent].h * 0.5,
        );
        let to = Point::new(
            nodes_out[index].x,
            nodes_out[index].y + nodes_out[index].h * 0.5,
        );
        let mid_x = (from.x + to.x) * 0.5;
        edges_out.push(LaidMindmapEdge {
            points: vec![from, Point::new(mid_x, from.y), Point::new(mid_x, to.y), to],
            hue: nodes_out[index].hue,
        });
    }
    Layout {
        width: total_width.max(margin * 2.0),
        height: total_height.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Mindmap(MindmapLayout {
            x: margin,
            y: margin,
            w: (total_width - margin * 2.0).max(1.0),
            h: (total_height - margin * 2.0).max(1.0),
            nodes: nodes_out,
            edges: edges_out,
        })),
    }
}

struct OpenSequenceFrame {
    kind: String,
    label: String,
    y0: f64,
    x0: f64,
    x1: f64,
    dividers: Vec<(String, String, f64)>,
}

fn extend_sequence_frames(open: &mut [OpenSequenceFrame], x0: f64, x1: f64) {
    for frame in open.iter_mut() {
        frame.x0 = frame.x0.min(x0);
        frame.x1 = frame.x1.max(x1);
    }
}

#[allow(clippy::too_many_arguments)]
fn finish_sequence_frame(
    frame: OpenSequenceFrame,
    fallback: (f64, f64),
    cursor: f64,
    font: f64,
    tab_h: f64,
    measure: &mut dyn FnMut(&str, f64) -> (f64, f64),
) -> LaidSequenceFrame {
    let word_size = font * 0.88;
    let mut tabs = Vec::new();
    let mut entries: Vec<(String, String, f64)> =
        vec![(frame.kind.clone(), frame.label.clone(), frame.y0)];
    entries.extend(frame.dividers.clone());
    let frame_x0 = if frame.x0.is_finite() {
        frame.x0
    } else {
        fallback.0
    };
    let mut frame_x1 = if frame.x1.is_finite() {
        frame.x1
    } else {
        fallback.1
    };
    for (word, label, y) in entries {
        let word_w = measure(&word, word_size).0;
        let label_w = if label.is_empty() {
            0.0
        } else {
            measure(&label, word_size).0 + font * 0.35
        };
        let width = tab_h * 0.55 + word_w + label_w + tab_h * 0.55;
        frame_x1 = frame_x1.max(frame_x0 + width + font * 0.5);
        let word_x = frame_x0 + tab_h * 0.55;
        let label_x = word_x + word_w + font * 0.35;
        tabs.push(LaidSequenceTab {
            word,
            label,
            x: frame_x0,
            y,
            w: width,
            h: tab_h,
            word_x,
            label_x,
            word_size,
            label_size: word_size,
        });
    }
    LaidSequenceFrame {
        kind: frame.kind,
        label: frame.label,
        x0: frame_x0,
        y0: frame.y0,
        x1: frame_x1,
        y1: cursor,
        tabs,
    }
}

fn layout_sequence(
    sequence: &crate::Sequence,
    mut measure: Measure<'_>,
    options: Options,
) -> Layout {
    let margin = options.margin;
    let font = options.font_size;
    let label_size = font * 0.92;
    let line_h = font * 1.35;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let step = font * 1.6;
    let tab_h = font * 1.9;
    let loop_w = font * 2.2;
    let number_radius = font * 0.75;
    let empty = || Layout {
        width: margin * 2.0,
        height: margin * 2.0,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Sequence(SequenceLayout {
            x: margin,
            y: margin,
            w: 1.0,
            h: 1.0,
            participants: Vec::new(),
            boxes: Vec::new(),
            messages: Vec::new(),
            notes: Vec::new(),
            frames: Vec::new(),
            activations: Vec::new(),
        })),
    };
    if sequence.participants.is_empty() {
        return empty();
    }
    let count = sequence.participants.len();
    let head_lines: Vec<Vec<String>> = sequence
        .participants
        .iter()
        .map(|participant| {
            let text = participant
                .label
                .replace("<br/>", "\n")
                .replace("<br>", "\n");
            timeline_wrap(&text, font * 14.0, font, &mut measure)
        })
        .collect();
    let head_size: Vec<(f64, f64)> = head_lines
        .iter()
        .map(|lines| {
            let widest = lines
                .iter()
                .map(|line| measure(line, font).0)
                .fold(font * 2.0, f64::max);
            (
                (widest + pad_x * 2.0).max(font * 4.4),
                lines.len().max(1) as f64 * line_h + pad_y * 2.0 + font * 0.6,
            )
        })
        .collect();
    let event_lines: Vec<Vec<String>> = sequence
        .events
        .iter()
        .map(|event| match event {
            crate::SequenceEvent::Message { text, .. }
            | crate::SequenceEvent::Note { text, .. } => {
                let text = text.replace("<br/>", "\n").replace("<br>", "\n");
                timeline_wrap(&text, font * 15.0, label_size, &mut measure)
            }
            _ => Vec::new(),
        })
        .collect();
    let mut xs = vec![0.0f64; count];
    xs[0] = head_size[0].0 * 0.5;
    for index in 1..count {
        let gap =
            ((head_size[index - 1].0 + head_size[index].0) * 0.5 + font * 2.2).max(font * 7.0);
        xs[index] = xs[index - 1] + gap;
    }
    let mut right_extra = 0.0f64;
    for (event_index, event) in sequence.events.iter().enumerate() {
        if let crate::SequenceEvent::Message { from, to, .. } = event {
            let label_w = event_lines[event_index]
                .iter()
                .map(|line| measure(line, label_size).0)
                .fold(0.0, f64::max);
            if from == to {
                let need = loop_w + font * 0.7 + label_w + font * 0.8;
                right_extra = right_extra.max(xs[*from] + need - xs[count - 1]);
            } else {
                let lo = (*from).min(*to);
                let hi = (*from).max(*to);
                let need = label_w + font * 1.4;
                let current = xs[hi] - xs[lo];
                if need > current {
                    let delta = need - current;
                    for (offset, slot) in xs[lo + 1..count].iter_mut().enumerate() {
                        let index = lo + 1 + offset;
                        let factor = ((index - lo) as f64).min((hi - lo) as f64) / (hi - lo) as f64;
                        *slot += delta * factor;
                    }
                }
            }
        }
    }
    let boxes_exist = sequence
        .boxes
        .iter()
        .any(|group| !group.participants.is_empty());
    let box_title_h = if boxes_exist { font * 1.7 } else { 0.0 };
    let box_top = margin;
    let head_y = margin + box_title_h;
    let head_h = head_size
        .iter()
        .map(|size| size.1)
        .fold(font * 2.4, f64::max);
    let heads_bottom = head_y + head_h;
    let box_bottom = heads_bottom + font * 0.5;
    let lifeline_top = heads_bottom;
    let mut cursor = lifeline_top + font * 1.2;
    let mut messages = Vec::new();
    let mut notes = Vec::new();
    let mut frames: Vec<LaidSequenceFrame> = Vec::new();
    let mut open: Vec<OpenSequenceFrame> = Vec::new();
    let mut active: Vec<Vec<f64>> = vec![Vec::new(); count];
    let mut bars: Vec<(usize, f64, f64, usize)> = Vec::new();

    for (event_index, event) in sequence.events.iter().enumerate() {
        match event {
            crate::SequenceEvent::FrameStart { kind, label } => {
                let y0 = cursor;
                cursor += tab_h + step * 0.35;
                open.push(OpenSequenceFrame {
                    kind: kind.clone(),
                    label: label.clone(),
                    y0,
                    x0: f64::INFINITY,
                    x1: f64::NEG_INFINITY,
                    dividers: Vec::new(),
                });
            }
            crate::SequenceEvent::FrameDivider { word, label } => {
                if let Some(frame) = open.last_mut() {
                    frame.dividers.push((word.clone(), label.clone(), cursor));
                }
                cursor += tab_h + step * 0.35;
            }
            crate::SequenceEvent::FrameEnd => {
                let Some(frame) = open.pop() else {
                    continue;
                };
                let fallback_x0 = xs[0] - head_size[0].0 * 0.5 - pad_x;
                let fallback_x1 = xs[count - 1] + head_size[count - 1].0 * 0.5 + pad_x;
                let laid = finish_sequence_frame(
                    frame,
                    (fallback_x0, fallback_x1),
                    cursor,
                    font,
                    tab_h,
                    &mut measure,
                );
                let (x0, x1) = (laid.x0, laid.x1);
                frames.push(laid);
                extend_sequence_frames(&mut open, x0, x1);
                cursor += step * 0.5;
            }
            crate::SequenceEvent::Activation {
                participant,
                activate,
            } => {
                if *activate {
                    active[*participant].push(cursor);
                } else if let Some(top) = active[*participant].pop() {
                    let depth = active[*participant].len();
                    bars.push((*participant, top, cursor.max(top + font * 1.2), depth));
                }
            }
            crate::SequenceEvent::Note {
                placement,
                participants,
                ..
            } => {
                let lines = &event_lines[event_index];
                let widest = lines
                    .iter()
                    .map(|line| measure(line, label_size).0)
                    .fold(font * 2.0, f64::max);
                let note_w = widest + pad_x * 2.0;
                let note_h = lines.len().max(1) as f64 * line_h + pad_y * 2.0;
                let lo = participants
                    .iter()
                    .map(|&index| xs[index])
                    .fold(f64::INFINITY, f64::min);
                let hi = participants
                    .iter()
                    .map(|&index| xs[index])
                    .fold(f64::NEG_INFINITY, f64::max);
                let (x0, w) = match placement {
                    crate::SequenceNotePlacement::Left => (lo - font * 0.8 - note_w, note_w),
                    crate::SequenceNotePlacement::Right => (hi + font * 0.8, note_w),
                    crate::SequenceNotePlacement::Over => {
                        let w = note_w.max(hi - lo + font * 1.6);
                        ((lo + hi - w) * 0.5, w)
                    }
                };
                let y = cursor;
                let line_items = lines
                    .iter()
                    .enumerate()
                    .map(|(line_index, line)| LaidSequenceText {
                        text: line.clone(),
                        x: x0 + pad_x,
                        y: y + pad_y + line_h * (line_index as f64 + 0.5),
                        size: label_size,
                        anchor: XYAnchor::Start,
                    })
                    .collect();
                notes.push(LaidSequenceNote {
                    x: x0,
                    y,
                    w,
                    h: note_h,
                    hue: 2,
                    lines: line_items,
                });
                extend_sequence_frames(&mut open, x0, x0 + w);
                cursor = y + note_h + step;
            }
            crate::SequenceEvent::Message {
                from,
                to,
                dotted,
                arrow,
                activate,
                number,
                ..
            } => {
                let lines = &event_lines[event_index];
                let label_h = lines.len().max(1) as f64 * line_h;
                let label_w = lines
                    .iter()
                    .map(|line| measure(line, label_size).0)
                    .fold(0.0, f64::max);
                let mut label_items = Vec::new();
                let points;
                let number_pos;
                if from == to {
                    let top = cursor + font * 0.45;
                    let height = font * 1.3;
                    points = vec![
                        Point::new(xs[*from], top),
                        Point::new(xs[*from] + loop_w, top),
                        Point::new(xs[*from] + loop_w, top + height),
                        Point::new(xs[*from], top + height),
                    ];
                    let label_x = xs[*from] + loop_w + font * 0.6;
                    let label_cy = top + height * 0.5;
                    for (line_index, line) in lines.iter().enumerate() {
                        label_items.push(LaidSequenceText {
                            text: line.clone(),
                            x: label_x,
                            y: label_cy - label_h * 0.5 + line_h * (line_index as f64 + 0.5),
                            size: label_size,
                            anchor: XYAnchor::Start,
                        });
                    }
                    number_pos = Point::new(xs[*from], top);
                    extend_sequence_frames(
                        &mut open,
                        xs[*from] - font * 0.4,
                        label_x + label_w + font * 0.5,
                    );
                    cursor = top + height.max(label_h) + step;
                    let line_y = top + height;
                    if let Some(flag) = activate {
                        if *flag {
                            active[*to].push(line_y);
                        } else if let Some(top_y) = active[*to].pop() {
                            let depth = active[*to].len();
                            bars.push((*to, top_y, line_y.max(top_y + font * 1.2), depth));
                        }
                    }
                } else {
                    let line_y = cursor + label_h + font * 0.25;
                    points = vec![Point::new(xs[*from], line_y), Point::new(xs[*to], line_y)];
                    let label_x = (xs[*from] + xs[*to]) * 0.5;
                    for (line_index, line) in lines.iter().enumerate() {
                        label_items.push(LaidSequenceText {
                            text: line.clone(),
                            x: label_x,
                            y: cursor + line_h * (line_index as f64 + 0.5),
                            size: label_size,
                            anchor: XYAnchor::Middle,
                        });
                    }
                    number_pos = Point::new(xs[*from], line_y);
                    extend_sequence_frames(
                        &mut open,
                        label_x - label_w * 0.5 - font * 0.4,
                        label_x + label_w * 0.5 + font * 0.4,
                    );
                    cursor = line_y + step;
                    if let Some(flag) = activate {
                        if *flag {
                            active[*to].push(line_y);
                        } else if let Some(top_y) = active[*to].pop() {
                            let depth = active[*to].len();
                            bars.push((*to, top_y, line_y.max(top_y + font * 1.2), depth));
                        }
                    }
                }
                messages.push(LaidSequenceMessage {
                    points,
                    dotted: *dotted,
                    arrow: *arrow,
                    from_hue: from % 6,
                    to_hue: to % 6,
                    label: label_items,
                    number: number.clone(),
                    number_x: number_pos.x,
                    number_y: number_pos.y,
                    number_radius,
                });
            }
        }
    }
    while let Some(frame) = open.pop() {
        let fallback_x0 = xs[0] - head_size[0].0 * 0.5 - pad_x;
        let fallback_x1 = xs[count - 1] + head_size[count - 1].0 * 0.5 + pad_x;
        frames.push(finish_sequence_frame(
            frame,
            (fallback_x0, fallback_x1),
            cursor,
            font,
            tab_h,
            &mut measure,
        ));
    }
    let lifeline_bottom = cursor + margin * 0.4;
    for (participant, stack) in active.iter_mut().enumerate() {
        for &top in stack.iter() {
            let depth = stack.len().saturating_sub(1);
            bars.push((participant, top, lifeline_bottom, depth));
        }
    }
    let mut activations: Vec<LaidSequenceActivation> = bars
        .into_iter()
        .map(|(participant, top, bottom, depth)| {
            let half = font * 0.36 + depth as f64 * font * 0.22;
            LaidSequenceActivation {
                x: xs[participant] - half,
                y: top,
                w: half * 2.0,
                h: (bottom - top).max(font * 1.2),
                hue: participant % 6,
            }
        })
        .collect();
    let mut boxes: Vec<LaidSequenceBox> = sequence
        .boxes
        .iter()
        .enumerate()
        .filter_map(|(box_index, group)| {
            if group.participants.is_empty() {
                return None;
            }
            let left = group
                .participants
                .iter()
                .map(|&index| xs[index] - head_size[index].0 * 0.5)
                .fold(f64::INFINITY, f64::min);
            let right = group
                .participants
                .iter()
                .map(|&index| xs[index] + head_size[index].0 * 0.5)
                .fold(f64::NEG_INFINITY, f64::max);
            let x = left - pad_x;
            let w = right - left + pad_x * 2.0;
            Some(LaidSequenceBox {
                box_index,
                title: group.title.clone(),
                hue: group.hue,
                x,
                y: box_top,
                w,
                h: box_bottom - box_top,
                title_x: x + pad_x,
                title_y: box_top + box_title_h * 0.55,
                title_size: font * 0.9,
            })
        })
        .collect();
    let mut participants: Vec<LaidSequenceParticipant> = Vec::new();
    for (index, participant) in sequence.participants.iter().enumerate() {
        let (w, h) = head_size[index];
        let x = xs[index] - w * 0.5;
        let lines = head_lines[index]
            .iter()
            .enumerate()
            .map(|(line_index, line)| LaidSequenceText {
                text: line.clone(),
                x: xs[index],
                y: head_y + pad_y + line_h * (line_index as f64 + 0.5) + font * 0.2,
                size: font,
                anchor: XYAnchor::Middle,
            })
            .collect();
        participants.push(LaidSequenceParticipant {
            id: participant.id.clone(),
            label: participant.label.clone(),
            actor: participant.actor,
            hue: index % 6,
            box_index: participant.box_index,
            x,
            y: head_y,
            w,
            h,
            center_x: xs[index],
            lifeline_top,
            lifeline_bottom,
            lines,
        });
    }
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    for participant in &participants {
        min_x = min_x.min(participant.x);
        max_x = max_x.max(participant.x + participant.w);
    }
    for group in &boxes {
        min_x = min_x.min(group.x);
        max_x = max_x.max(group.x + group.w);
    }
    for note in &notes {
        min_x = min_x.min(note.x);
        max_x = max_x.max(note.x + note.w);
    }
    for frame in &frames {
        min_x = min_x.min(frame.x0);
        max_x = max_x.max(frame.x1);
    }
    for message in &messages {
        for point in &message.points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
        }
        for text in &message.label {
            let half = measure(&text.text, text.size).0 * 0.5;
            match text.anchor {
                XYAnchor::Start => {
                    min_x = min_x.min(text.x);
                    max_x = max_x.max(text.x + half * 2.0);
                }
                XYAnchor::End => {
                    min_x = min_x.min(text.x - half * 2.0);
                    max_x = max_x.max(text.x);
                }
                XYAnchor::Middle => {
                    min_x = min_x.min(text.x - half);
                    max_x = max_x.max(text.x + half);
                }
            }
        }
        if message.number.is_some() {
            min_x = min_x.min(message.number_x - message.number_radius);
            max_x = max_x.max(message.number_x + message.number_radius);
        }
    }
    max_x = max_x.max(xs[count - 1] + right_extra);
    let shift = margin - min_x;
    for participant in &mut participants {
        participant.x += shift;
        participant.center_x += shift;
        for line in &mut participant.lines {
            line.x += shift;
        }
    }
    for group in &mut boxes {
        group.x += shift;
        group.title_x += shift;
    }
    for note in &mut notes {
        note.x += shift;
        for line in &mut note.lines {
            line.x += shift;
        }
    }
    for frame in &mut frames {
        frame.x0 += shift;
        frame.x1 += shift;
        for tab in &mut frame.tabs {
            tab.x += shift;
            tab.word_x += shift;
            tab.label_x += shift;
        }
    }
    for message in &mut messages {
        for point in &mut message.points {
            point.x += shift;
        }
        for line in &mut message.label {
            line.x += shift;
        }
        message.number_x += shift;
    }
    for activation in &mut activations {
        activation.x += shift;
    }
    let total_width = max_x - min_x + margin * 2.0;
    let total_height = lifeline_bottom + margin;
    Layout {
        width: total_width.max(margin * 2.0),
        height: total_height.max(margin * 2.0),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        model: Some(FamilyLayout::Sequence(SequenceLayout {
            x: margin,
            y: margin,
            w: (total_width - margin * 2.0).max(1.0),
            h: (total_height - margin * 2.0).max(1.0),
            participants,
            boxes,
            messages,
            notes,
            frames,
            activations,
        })),
    }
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
        assert!(svg.contains("linearGradient"), "{svg}");
        assert!(svg.contains("<polygon"), "{svg}");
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

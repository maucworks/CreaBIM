//! CreaBIM model core: the element store, edit operations and undo history.
//!
//! Every view, drawing and export reads from a [`Model`]. Edits never mutate
//! the model directly; they are expressed as a [`Transaction`] of [`Op`]s and
//! committed through a [`Document`], which records them for undo and redo.

pub mod annotation;
pub mod arrangement;
pub mod assembly;
pub mod carpark;
pub mod catalogue;
pub mod cells;
pub mod checks;
pub mod common;
pub mod constraint;
pub mod construction;
pub mod cropbox;
pub mod csg;
pub mod curtain;
pub mod detail;
pub mod divide;
pub mod docrefs;
pub mod document;
pub mod editmesh;
pub mod element;
pub mod footing;
pub mod garden;
pub mod graphics;
pub mod grids;
pub mod groups;
pub mod hash;
pub mod holds;
pub mod id;
pub mod ifcdata;
pub mod investigation;
pub mod joins;
pub mod levels;
pub mod library;
pub mod likeness;
pub mod linestyle;
pub mod lot;
pub mod marks;
pub mod members;
pub mod model;
pub mod modgen;
pub mod modifiers;
pub mod objects;
pub mod offset;
pub mod ops;
pub mod palette;
pub mod papermark;
pub mod parts;
pub mod patfile;
pub mod pattern;
pub mod phases;
pub mod polygon;
pub mod profiles;
pub mod progress;
pub mod project;
pub mod pushpull;
pub mod reference;
pub mod regions;
pub mod ridgeline;
pub mod road;
pub mod roofwindow;
pub mod room;
pub mod sample;
pub mod screen;
pub mod script;
pub mod services;
pub mod shape;
pub mod site;
pub mod sketch;
pub mod slab;
pub mod split;
pub mod stairrules;
pub mod stairstack;
pub mod stairwell;
pub mod standards;
pub mod starter;
pub mod styles;
pub mod symbols;
pub mod takeoff;
pub mod titleblock;
pub mod transform;
pub mod tree;
pub mod types;
pub mod units;
pub mod visibility;
pub mod walk;
pub mod walls;

/// Info-level diagnostics: loud only with `CREABIM_DIAG` set, for
/// deliberate runs. Errors and warnings always print; a plain
/// `make run` stays quiet. Same pattern as the app's `CREABIM_PERF`.
pub fn diag_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("CREABIM_DIAG").is_some())
}

/// `eprintln!` that only fires with `CREABIM_DIAG` set.
#[macro_export]
macro_rules! diag {
    ($($arg:tt)*) => {
        if $crate::diag_enabled() {
            eprintln!($($arg)*)
        }
    };
}

pub use annotation::{
    fill_note_fields, note_field_key, text_style, DimAxis, DimLeader, DimPlace, DimText,
    DimensionKind, Font, FontGroup, LeaderShape, Note, NoteFollow, NoteReads, PartTitle,
    PlacedSymbol, StyleUse, TagShape, Terminator, TextAlign, TextStyle, NOTE_FIELDS,
};
pub use assembly::{assembly_of, Assembly, AssemblyUse, Layer, LayerFunction};
pub use constraint::{Constraint, SolveError};
pub use cropbox::{CropBox, CropScope};
pub use csg::BoolOp;
pub use curtain::{CurtainGrid, GridRule, MullionProfile, PanelKind};
pub use detail::{DetailItem, DetailKind, DrawingFrame, MembraneLook};
pub use document::{Document, Step, StepId};
pub use editmesh::EditMesh;
pub use element::{layer_edge_offsets, set_layer_edge, LayerEdge, LayerEnd, LocationLine, WallTop};
pub use element::{
    Arrangement, ArrangementKind, CornerJoint, Cut, Dimension, Element, ElementKind, FreeMesh,
    Grid, GridGroup, Guide, Hatch, HostPoint, Level, LevelHead, Material, Opening, OpeningFrame,
    OpeningKind, Operation, Reach, RoofBuild, RoofLining, ScheduleCategory, Sheet, SheetTitle,
    Sketch, Slab, Source, Tag, Underlay, View, ViewKind, ViewStyle, Viewport, Wall, Workplane,
};
pub use footing::{Footing, FootingKind};
pub use graphics::{LineWeights, PlanGraphics};
pub use id::ElementId;
pub use joins::{
    corner_partner, wall_joins, CornerJoin, CornerPreset, Gap, JoinRule, JoinWinner, WallEnds,
};
pub use lot::{Easement, LotEdge, PlanningRules};
pub use marks::{marks, material_of, MarkClass, MarkOrder, MarkRule, MarkRules};
pub use members::{Beam, Column, Landing, Profile, Railing, Roof, RoofShape, Stair, StairSide};
pub use model::Model;
pub use modifiers::{Axis, Modifier, ModifierKind};
pub use objects::{CatalogueObject, Light, Object, ObjectCategory, ObjectType, Spread};
pub use ops::{Op, Transaction};
pub use papermark::{PaperMark, PaperMarkKind};
pub use parts::Part;
pub use project::{
    decimal_to_dms, dms_to_decimal, set_project, Cardinal, CasementSide, GeoPlacement, GroundRules,
    LevelReading, MapPlace, OpeningConventions, ProjectInfo, TriangleApex,
};
pub use reference::{RefSource, Reference};
pub use room::{Ceiling, Room, RoomField, Separator};
pub use screen::ScreenPattern;
pub use script::{
    drop_link_tx, entrance_path, manager_of, parse_front_matter, reconcile, registry_of,
    remap_fresh_ids, set_link_tx, slug, ParamDecl, ParamInput, ParamKind, ParamValue, ScriptLink,
    ScriptObject, ScriptOutput, ScriptRegistry,
};
pub use site::{
    GroundAnalysis, GroundData, GroundLine, GroundLineKind, GroundLook, GroundState, LayerStyle,
    Pad, PlantForm, Site, SiteCategory, SiteFeature, SiteFile, SiteForm, SiteGeometry, SiteLayer,
    SitePreset, SiteRow, SiteView, SpotTagMove, Stratum, TagMove, WorkKind,
};
pub use sketch::{bulge_through, Circle, Curve, SegmentKind};
pub use slab::{room_outline, slab_from_sketch, Shaft};
pub use titleblock::SheetTemplate;
pub use transform::Xform;
pub use tree::{
    Branching, ClumpForm, CrownShape, LeafHabit, LeafState, TreeCut, TreeDetail, TreeElevation,
    TreePlan, TreePreset, TreeShape,
};
pub use types::{ElementType, TypeCategory, TypeParams, TypeRef};
pub use units::{
    site_level, write_number, LengthUnit, NumberFormat, NumberFormats, NumberKind, Units,
};
pub use visibility::{Category, ViewHidden, WhyHidden};

/// Errors raised when an edit would leave the model inconsistent.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ModelError {
    #[error("element {0} already exists")]
    Duplicate(ElementId),
    #[error("element {0} not found")]
    NotFound(ElementId),
    #[error("element {element} references missing element {missing}")]
    DanglingReference {
        element: ElementId,
        missing: ElementId,
    },
    #[error("element {element} is still referenced by {by}")]
    StillReferenced { element: ElementId, by: ElementId },
    #[error("invalid element {0}: {1}")]
    Invalid(ElementId, String),
    #[error("element {element} is managed by script {script:?}: change the script or its inputs, not the element")]
    ManagedByScript { element: ElementId, script: String },
    #[error("element {element} is a linked site layer ({file}): move the whole package from the site editor, not the layer")]
    ManagedBySite { element: ElementId, file: String },
    /// Refused because shared parts are held (see `phases::held_change`).
    #[error("{1}")]
    Held(ElementId, String),
}

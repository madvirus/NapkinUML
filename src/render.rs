//! Drawing shapes, connectors and toolbox icons with the egui painter.

use crate::model::{ConnKind, Connector, DiagramKind, End, ErdNotation, ProjectOptions, Shape, ShapeKind};
use crate::palette::Tool;
use egui::epaint;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::f32::consts::PI;

/// DefaultShapeBackground of the original (v.ddg.r.<clinit>: new Color(122, 207, 245)).
#[allow(dead_code)]
pub const DEFAULT_SHAPE_BACKGROUND: (u8, u8, u8) = (122, 207, 245);

/// Maps diagram coordinates to screen coordinates.
#[derive(Clone, Copy)]
pub struct Cam {
    pub origin: Pos2,
    pub pan: Vec2,
    pub zoom: f32,
}

impl Cam {
    pub fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.origin + self.pan + Vec2::new(x, y) * self.zoom
    }
    pub fn to_diagram(&self, p: Pos2) -> (f32, f32) {
        let v = (p - self.origin - self.pan) / self.zoom;
        (v.x, v.y)
    }
    pub fn rect(&self, s: &Shape) -> Rect {
        Rect::from_min_size(self.pt(s.x, s.y), Vec2::new(s.w, s.h) * self.zoom)
    }
}

/// Colours and sizes used for drawing.
#[derive(Clone, Copy)]
pub struct Look {
    pub dark: bool,
    pub text_size: f32,
    /// Drawing a toolbox icon: no text at all.
    pub icon: bool,
    /// Font family for diagram text (a registered name), or None for the built-in font.
    pub family: Option<&'static str>,
    /// Project colours: canvas, text, and the fill of new shapes.
    pub bg: Color32,
    pub ink: Color32,
    pub shape_fill: Color32,
}

static FONT_NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// Mark a font family as ready to draw with (its fonts are loaded in egui).
pub fn register_family(name: &str) {
    let mut v = FONT_NAMES.lock().unwrap();
    if !v.iter().any(|n| *n == name) {
        v.push(Box::leak(name.to_string().into_boxed_str()));
    }
}

/// The registered family with this name, if its fonts are loaded.
pub fn family_ref(name: &str) -> Option<&'static str> {
    FONT_NAMES.lock().unwrap().iter().copied().find(|n| *n == name)
}

/// The look of a line's labels: its own font, bold when set.
pub fn conn_look(c: &Connector, look: &Look) -> Look {
    let mut l = *look;
    if let Some(r) = c.font.as_deref().and_then(family_ref) {
        l.family = Some(r);
    }
    if c.bold {
        if let Some(r) = family_ref(&crate::fonts::bold_family(l.family)) {
            l.family = Some(r);
        }
    }
    l
}

/// The look used for one shape: its own font and size, when set.
pub fn shape_look(shape: &Shape, look: &Look) -> Look {
    let mut l = *look;
    if let Some(sz) = shape.font_size {
        l.text_size = sz.clamp(4.0, 72.0);
    }
    if let Some(f) = &shape.font {
        if let Some(r) = family_ref(f) {
            l.family = Some(r);
        }
    }
    // bold: the family's bold face, when it has one loaded
    if shape.bold {
        if let Some(r) = family_ref(&crate::fonts::bold_family(l.family)) {
            l.family = Some(r);
        }
    }
    l
}

pub fn font_id(look: &Look, size: f32) -> FontId {
    match look.family {
        Some(n) => FontId::new(size.max(1.0), egui::FontFamily::Name(n.into())),
        None => FontId::proportional(size.max(1.0)),
    }
}

impl Look {
    /// Shape outline: DefaultShapeForeground is Color.BLACK (v.ddg.r.<clinit> bV -> field Iw).
    pub fn line(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(200, 205, 215)
        } else {
            Color32::BLACK
        }
    }
    /// Text: DefaultFontColor is black (v.ddg.r.<clinit> ad -> field HG).
    pub fn text(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(230, 232, 236)
        } else {
            self.ink
        }
    }
    /// Canvas: DefaultDiagramBackground is white (v.ddg.r.<clinit> T -> field HB).
    pub fn background(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(36, 38, 42)
        } else {
            self.bg
        }
    }
    pub fn solid(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(220, 224, 230)
        } else {
            Color32::BLACK
        }
    }
    pub fn accent(&self) -> Color32 {
        Color32::from_rgb(0, 120, 215)
    }
    /// Default fill of a shape kind. Every shape starts with DefaultShapeBackground
    /// = RGB(122, 207, 245) (v.ddg.r.<clinit> bT -> field Iv, setter f(Color)).
    /// Big frames (system, fragments, swimlanes) and stick figures stay unfilled (estimated).
    /// A colour as this look shows it (darkened in the dark look, like the default fills).
    pub fn tint(&self, r: u8, g: u8, b: u8) -> Color32 {
        if self.dark {
            Color32::from_rgb((r as f32 * 0.28) as u8 + 20, (g as f32 * 0.28) as u8 + 22, (b as f32 * 0.28) as u8 + 28)
        } else {
            Color32::from_rgb(r, g, b)
        }
    }

    pub fn fill(&self, kind: ShapeKind) -> Color32 {
        use ShapeKind::*;
        let (r, g, b) = match kind {
            TimeEvent => (self.bg.r(), self.bg.g(), self.bg.b()),
            // a timeline's band (soft orange) and milestones (purple)
            TimeAxis => (255, 214, 170),
            TimeMilestone => (156, 77, 244),
            // relationship diagrams: warm pale nodes in a pale blue-grey group
            RelRounded | RelBox | RelCircle => (255, 243, 220),
            RelGroup => (236, 241, 249),
            // a roadmap: white items, an almost white group
            RoadmapItem => (255, 255, 255),
            RoadmapGroup => (250, 250, 250),
            RoadmapBoard | RoadmapLegend => (self.bg.r(), self.bg.g(), self.bg.b()),
            Constraint | System | AltFragment | LoopFragment | Actor | ActorLifeline | VerticalSwimlane | HorizontalSwimlane | NetworkZone => (self.bg.r(), self.bg.g(), self.bg.b()),
            // network pictures get soft colours of their own
            Firewall | WebFirewall | Ids => (254, 222, 212),
            Cloud => (236, 243, 252),
            // mind maps: a warm central topic, pale blue topics
            CentralTopic => (255, 214, 150),
            Topic => (226, 239, 255),
            Router | Switch | Hub | Server | LoadBalancer | Pc | Laptop | Phone | Tablet | Printer | AccessPoint | IpCamera | Storage | Database | Person => (214, 232, 252),
            _ => (self.shape_fill.r(), self.shape_fill.g(), self.shape_fill.b()),
        };
        if self.dark {
            Color32::from_rgb((r as f32 * 0.28) as u8 + 20, (g as f32 * 0.28) as u8 + 22, (b as f32 * 0.28) as u8 + 28)
        } else {
            Color32::from_rgb(r, g, b)
        }
    }
    pub fn header_fill(&self) -> Color32 {
        if self.dark {
            Color32::from_rgb(52, 74, 100)
        } else {
            // entity/swimlane header a shade darker than the shape fill (estimated)
            let k = |v: u8| (v as f32 * 0.86) as u8;
            Color32::from_rgb(k(self.shape_fill.r()), k(self.shape_fill.g()), k(self.shape_fill.b()))
        }
    }
}

pub fn line_height(look: &Look) -> f32 {
    look.text_size * 1.4
}

fn font(look: &Look, cam: &Cam, scale: f32) -> FontId {
    font_id(look, look.text_size * scale * cam.zoom)
}

fn text_width_f(ctx: &egui::Context, text: &str, font: FontId) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    ctx.fonts(|f| f.layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x)
}

/// The lines shown above a shape's name, top to bottom: its keyword («interface»...), or the
/// user's stereotypes, each in its own guillemets on its own line. Empty when there are none.
pub fn keywords(shape: &Shape, opts: &ProjectOptions) -> Vec<String> {
    let user: Vec<String> = shape.stereotypes.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).map(|s| format!("«{s}»")).collect();
    if !user.is_empty() {
        return if opts.show_stereotypes { user } else { vec![] };
    }
    use ShapeKind::*;
    let k = match shape.kind {
        Interface => "interface",
        Enumeration => "enumeration",
        Subsystem => "subsystem",
        Device => "device",
        ExecutionEnvironment => "execution environment",
        Artifact => "artifact",
        DeploymentSpecification => "deployment spec",
        DbView => "view",
        _ => return vec![],
    };
    vec![format!("«{k}»")]
}

/// Draws the keyword lines downwards from `y` (their top), centred on `x`; returns the y below them.
fn draw_keywords(painter: &Painter, look: &Look, kws: &[String], x: f32, mut y: f32, lh: f32, font: &FontId, color: Color32) -> f32 {
    for k in kws {
        text_at(painter, look, Pos2::new(x, y), Align2::CENTER_TOP, k, font.clone(), color);
        y += lh * 0.9;
    }
    y
}

fn visible_attributes(shape: &Shape, opts: &ProjectOptions) -> bool {
    match shape.kind {
        ShapeKind::Class | ShapeKind::Interface => opts.show_attributes && !shape.hide_attributes,
        k => k.has_attributes(),
    }
}

fn visible_operations(shape: &Shape, opts: &ProjectOptions) -> bool {
    shape.kind.has_operations() && opts.show_operations && !shape.hide_operations
}

/// The tagged-value lines a shape shows in a compartment of their own; empty when it has
/// none, and then there is no compartment at all.
pub fn tagged_lines(shape: &Shape) -> Vec<String> {
    if !shape.kind.has_tagged_values() {
        return vec![];
    }
    shape.tagged_values.iter().map(|t| t.trimmed()).filter(|t| !t.name.is_empty()).map(|t| t.display()).collect()
}

/// Height of the tagged-value compartment for `n` lines of height `lh` (0 when there are none).
fn tags_h(n: usize, lh: f32, z: f32) -> f32 {
    if n == 0 {
        0.0
    } else {
        8.0 * z + n as f32 * lh
    }
}

/// Height (diagram units) of a shape's tagged-value compartment, at the bottom of the shape.
pub fn tagged_height(shape: &Shape, look: &Look) -> f32 {
    tags_h(tagged_lines(shape).len(), line_height(&shape_look(shape, look)), 1.0)
}

/// Draws the tagged-value compartment in the bottom `h` of the span `left..right` above
/// `bottom`: a dividing line, then the lines left aligned.
#[allow(clippy::too_many_arguments)]
fn draw_tags(painter: &Painter, look: &Look, lines: &[String], left: f32, right: f32, bottom: f32, h: f32, lh: f32, z: f32, font: &FontId, color: Color32, stroke: Stroke) {
    if lines.is_empty() {
        return;
    }
    let top = bottom - h;
    painter.line_segment([Pos2::new(left, top), Pos2::new(right, top)], stroke);
    let mut y = top + 4.0 * z;
    for l in lines {
        text_at(painter, look, Pos2::new(left + 8.0 * z, y), Align2::LEFT_TOP, l, font.clone(), color);
        y += lh;
    }
}

/// Smallest size (diagram units) that fits the shape's text.
pub fn min_size(ctx: &egui::Context, shape: &Shape, opts: &ProjectOptions, look: &Look) -> Vec2 {
    use ShapeKind::*;
    let look = &shape_look(shape, look);
    let text_width = |ctx: &egui::Context, t: &str, size: f32| text_width_f(ctx, t, font_id(look, size));
    let ts = look.text_size;
    let lh = line_height(look);
    // the tagged-value compartment, under everything else
    let tags = tagged_lines(shape);
    let tag_h = tags_h(tags.len(), lh, 1.0);
    let tag_w = tags.iter().map(|t| text_width(ctx, t, ts) + 24.0).fold(0.0, f32::max);
    match shape.kind {
        Class | Interface | Enumeration | Instance | Entity | DbView | State => {
            let mut w = (text_width(ctx, &shape.name, ts) + 24.0).max(tag_w);
            let mut h = 8.0 + lh + tag_h;
            for k in keywords(shape, opts) {
                w = w.max(text_width(ctx, &k, ts * 0.9) + 24.0);
                h += lh * 0.9;
            }
            if shape.kind == Entity || shape.kind == DbView {
                h += 4.0;
            }
            if visible_attributes(shape, opts) {
                for a in &shape.attributes {
                    let key = shape.kind == Entity || shape.kind == DbView;
                    w = w.max(text_width(ctx, a, ts) + 24.0 + if key { 14.0 } else { 0.0 });
                }
                h += 8.0 + lh * shape.attributes.len().max(if shape.kind == State { 0 } else { 1 }) as f32;
            }
            if visible_operations(shape, opts) {
                for o in &shape.operations {
                    w = w.max(text_width(ctx, o, ts) + 24.0);
                }
                h += 8.0 + lh * shape.operations.len().max(1) as f32;
            }
            Vec2::new(w.max(60.0), h)
        }
        Component | Artifact | DeploymentSpecification | Action | ObjectNode | SendSignal | AcceptEvent => {
            let mut w = (text_width(ctx, &shape.name, ts) + 44.0).max(tag_w);
            let kws = keywords(shape, opts);
            for k in &kws {
                w = w.max(text_width(ctx, k, ts * 0.9) + 44.0);
            }
            // room for one keyword line is already there; each more needs its own
            Vec2::new(w, lh * 2.0 + 8.0 + kws.len().saturating_sub(1) as f32 * lh * 0.9 + tag_h)
        }
        // these have no smallest size of their own; with tagged values they need room for them
        Package | Subsystem | Node | Device | ExecutionEnvironment if !tags.is_empty() => {
            // the package's tab or the node's top face
            let extra = if matches!(shape.kind, Package | Subsystem) { 16.0 } else { 12.0 };
            let kws = keywords(shape, opts);
            let mut w = (text_width(ctx, &shape.name, ts) + 24.0).max(tag_w);
            for k in &kws {
                w = w.max(text_width(ctx, k, ts * 0.9) + 24.0);
            }
            let h = extra + 6.0 + kws.len() as f32 * lh * 0.9 + lh + 4.0 + tag_h;
            Vec2::new(w + if extra == 12.0 { 12.0 } else { 0.0 }, h)
        }
        UseCase => Vec2::new(text_width(ctx, &shape.name, ts).min(220.0) * 1.2 + 30.0, lh * 2.5),
        Text => {
            // as wide as the longest line and as tall as all its lines (line breaks kept)
            let lines: Vec<&str> = shape.name.split('\n').collect();
            let w = lines.iter().map(|l| text_width(ctx, l, ts)).fold(0.0, f32::max);
            Vec2::new((w + 12.0).max(20.0), lines.len().max(1) as f32 * lh + 8.0)
        }
        Lifeline | ActorLifeline => Vec2::new(text_width(ctx, &shape.name, ts) + 24.0, 120.0),
        // a timeline event: its lines, with room for a flag
        TimeEvent | TimeMilestone => {
            let lines: Vec<&str> = shape.name.split('\n').collect();
            let w = lines.iter().map(|l| text_width(ctx, l, ts)).fold(0.0, f32::max);
            let h = lines.len().max(1) as f32 * lh;
            if shape.kind == TimeMilestone {
                Vec2::new(w + 18.0, h + 18.0)
            } else {
                let pad = if shape.timeline().style == crate::model::MARK_FLAG { 22.0 } else { 14.0 };
                Vec2::new(w + pad, h + 8.0)
            }
        }
        // a relationship node or group: its lines (a node with a picture has its name below)
        RelRounded | RelBox | RelCircle | RelGroup => {
            let lines: Vec<&str> = shape.name.split('\n').collect();
            let w = lines.iter().map(|l| text_width(ctx, l, ts)).fold(0.0, f32::max);
            let h = lines.len().max(1) as f32 * lh;
            match shape.kind {
                RelGroup => Vec2::new(w + 40.0, h + 30.0),
                _ if shape.image.is_some() => Vec2::new(24.0, 24.0),
                RelCircle => Vec2::new(w * 1.25 + 14.0, h * 1.5 + 12.0),
                _ => Vec2::new(w + 24.0, h + 14.0),
            }
        }
        // a roadmap item: its lines; a group: its title; a legend: room for its chips
        RoadmapItem | RoadmapGroup => {
            let lines: Vec<&str> = shape.name.split('\n').collect();
            let w = lines.iter().map(|l| text_width(ctx, l, ts)).fold(0.0, f32::max);
            let h = lines.len().max(1) as f32 * lh;
            if shape.kind == RoadmapGroup { Vec2::new(w + 30.0, h + 30.0) } else { Vec2::new(w + 14.0, h + 6.0) }
        }
        RoadmapLegend => {
            let entries = crate::model::legend_entries(shape);
            let w = entries.iter().map(|(l, _)| text_width(ctx, l, ts)).fold(0.0, f32::max);
            let rows = entries.len().div_ceil(2) as f32;
            Vec2::new((w + 18.0) * 2.0 + 16.0, rows * (lh + 8.0) + 16.0)
        }
        RoadmapBoard => Vec2::new(crate::model::ROAD_LABEL_W + 60.0, 60.0),
        // a topic's name may have line breaks: as wide as its longest line, as tall as its lines
        CentralTopic | Topic => {
            let k = if shape.kind == CentralTopic { 1.2 } else { 1.0 };
            let lines: Vec<&str> = shape.name.split('\n').collect();
            let w = lines.iter().map(|l| text_width(ctx, l, ts * k)).fold(0.0, f32::max);
            let (pad_w, pad_h) = if shape.kind == CentralTopic { (40.0, 18.0) } else { (24.0, 12.0) };
            // markers in front of the name
            let n = shape.markers.iter().filter(|m| crate::model::marker_def(m).is_some()).count();
            let mw = markers_width(n, ts * k, !shape.name.is_empty());
            let mh = if n > 0 { ts * k * MARKER_K } else { 0.0 };
            Vec2::new(w + mw + pad_w, (lines.len().max(1) as f32 * lh * k).max(mh) + pad_h)
        }
        _ => Vec2::new(8.0, 8.0),
    }
}

/// The outline of a rounded rectangle as a closed list of points.
/// A relationship node's outline on screen, clockwise and not closed: an ellipse, a rounded box
/// or a box.
fn rel_outline(kind: ShapeKind, r: Rect, z: f32) -> Vec<Pos2> {
    match kind {
        ShapeKind::RelCircle => ellipse_points(r.center(), r.width() / 2.0, r.height() / 2.0, 72),
        ShapeKind::RelRounded => {
            let mut v = rounded_rect_points(r, 10.0 * z);
            v.pop();
            v
        }
        _ => vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()],
    }
}

/// A picture kept in a shape (`Shape::image`) as a texture of this context: read once, then
/// kept (None when it can't be read).
pub fn picture_texture(ctx: &egui::Context, data: &str) -> Option<egui::TextureHandle> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    let key = h.finish();
    let id = egui::Id::new(("node-picture", key));
    if let Some(t) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return t;
    }
    let tex = crate::picture::pixels(data).map(|(size, px)| ctx.load_texture(format!("node-picture-{key:x}"), egui::ColorImage::from_rgba_unmultiplied(size, &px), egui::TextureOptions::LINEAR));
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// Fill a convex outline around `r` with a picture, cropped to cover `r` without stretching.
fn picture_in(painter: &Painter, pts: &[Pos2], r: Rect, tex: &egui::TextureHandle) {
    let [iw, ih] = tex.size();
    let (ia, ra) = (iw as f32 / ih.max(1) as f32, r.width() / r.height().max(0.01));
    let (uw, vh) = if ia > ra { (ra / ia, 1.0) } else { (1.0, ia / ra) };
    let (u0, v0) = ((1.0 - uw) / 2.0, (1.0 - vh) / 2.0);
    let uv = |p: Pos2| Pos2::new(u0 + (p.x - r.left()) / r.width().max(0.01) * uw, v0 + (p.y - r.top()) / r.height().max(0.01) * vh);
    let mut mesh = epaint::Mesh::with_texture(tex.id());
    let c = r.center();
    mesh.vertices.push(epaint::Vertex { pos: c, uv: uv(c), color: Color32::WHITE });
    for p in pts {
        mesh.vertices.push(epaint::Vertex { pos: *p, uv: uv(*p), color: Color32::WHITE });
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    painter.add(epaint::Shape::mesh(mesh));
}

fn rounded_rect_points(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut v = vec![];
    let corners = [(r.right() - rad, r.top() + rad, -0.5 * PI), (r.right() - rad, r.bottom() - rad, 0.0), (r.left() + rad, r.bottom() - rad, 0.5 * PI), (r.left() + rad, r.top() + rad, PI)];
    for (cx, cy, a0) in corners {
        for i in 0..=6 {
            let a = a0 + i as f32 / 6.0 * 0.5 * PI;
            v.push(Pos2::new(cx + rad * a.cos(), cy + rad * a.sin()));
        }
    }
    v.push(v[0]);
    v
}

/// A line with a small arrow head at its end.
fn arrow_line(painter: &Painter, a: Pos2, b: Pos2, stroke: Stroke, head: f32) {
    painter.line_segment([a, b], stroke);
    let d = (b - a).normalized();
    let n = Vec2::new(-d.y, d.x);
    let p1 = b - d * head + n * head * 0.6;
    let p2 = b - d * head - n * head * 0.6;
    painter.add(epaint::Shape::convex_polygon(vec![b, p1, p2], stroke.color, Stroke::NONE));
}

/// A cylinder (router body, storage): top and bottom ellipses joined by straight sides.
fn cylinder(painter: &Painter, r: Rect, eh: f32, fill: Color32, stroke: Stroke) {
    let rx = r.width() / 2.0;
    let ry = eh / 2.0;
    let top_c = Pos2::new(r.center().x, r.top() + ry);
    let bot_c = Pos2::new(r.center().x, r.bottom() - ry);
    // body: lower half of the bottom ellipse, the sides and the top ellipse
    let mut body = vec![Pos2::new(r.left(), top_c.y)];
    for i in 0..=24 {
        let a = PI - i as f32 / 24.0 * PI;
        body.push(Pos2::new(bot_c.x + rx * a.cos(), bot_c.y + ry * a.sin()));
    }
    body.push(Pos2::new(r.right(), top_c.y));
    painter.add(epaint::Shape::convex_polygon(body.clone(), fill, Stroke::NONE));
    painter.add(epaint::Shape::line(body, stroke));
    let top = ellipse_points(top_c, rx, ry, 40);
    painter.add(epaint::Shape::convex_polygon(top, fill, stroke));
}

/// A flat box seen slightly from above (switch, hub): returns its front face.
fn slab(painter: &Painter, r: Rect, fill: Color32, stroke: Stroke) -> Rect {
    let depth = r.height() * 0.32;
    let skew = r.width() * 0.12;
    let front = Rect::from_min_max(Pos2::new(r.left(), r.top() + depth), Pos2::new(r.right() - skew, r.bottom()));
    let top = vec![Pos2::new(r.left(), front.top()), Pos2::new(r.left() + skew, r.top()), Pos2::new(r.right(), r.top()), Pos2::new(front.right(), front.top())];
    let side = vec![Pos2::new(front.right(), front.top()), Pos2::new(r.right(), r.top()), Pos2::new(r.right(), r.bottom() - depth), Pos2::new(front.right(), front.bottom())];
    painter.add(epaint::Shape::convex_polygon(top, fill.gamma_multiply(0.85), stroke));
    painter.add(epaint::Shape::convex_polygon(side, fill.gamma_multiply(0.7), stroke));
    painter.rect(front, 0.0, fill, stroke, StrokeKind::Middle);
    front
}

/// The picture of a network device, drawn to fill r.
fn draw_device(painter: &Painter, kind: ShapeKind, r: Rect, fill: Color32, stroke: Stroke, z: f32) {
    use ShapeKind::*;
    let ink = stroke.color;
    let thin = Stroke::new((stroke.width * 0.9).max(0.6), ink);
    let fill = if fill.a() == 0 { Color32::WHITE } else { fill };
    match kind {
        Router => {
            let eh = r.height() * 0.42;
            cylinder(painter, r, eh, fill, stroke);
            // four arrows on the top: two in, two out
            let c = Pos2::new(r.center().x, r.top() + eh / 2.0);
            let (dx, dy) = (r.width() * 0.32, eh * 0.32);
            let head = (3.0 * z).max(1.5);
            arrow_line(painter, Pos2::new(c.x - dx, c.y - dy), Pos2::new(c.x - dx * 0.25, c.y - dy * 0.25), thin, head);
            arrow_line(painter, Pos2::new(c.x + dx, c.y + dy), Pos2::new(c.x + dx * 0.25, c.y + dy * 0.25), thin, head);
            arrow_line(painter, Pos2::new(c.x + dx * 0.25, c.y - dy * 0.25), Pos2::new(c.x + dx, c.y - dy), thin, head);
            arrow_line(painter, Pos2::new(c.x - dx * 0.25, c.y + dy * 0.25), Pos2::new(c.x - dx, c.y + dy), thin, head);
        }
        Switch => {
            let f = slab(painter, r, fill, stroke);
            let head = (3.0 * z).max(1.5);
            let (l, rr) = (f.left() + f.width() * 0.18, f.right() - f.width() * 0.18);
            let y1 = f.top() + f.height() * 0.33;
            let y2 = f.top() + f.height() * 0.67;
            arrow_line(painter, Pos2::new(l, y1), Pos2::new(rr, y1), thin, head);
            arrow_line(painter, Pos2::new(rr, y2), Pos2::new(l, y2), thin, head);
        }
        Hub => {
            let f = slab(painter, r, fill, stroke);
            let n = 6;
            let w = f.width() / (n as f32 * 1.6 + 0.6);
            for i in 0..n {
                let x = f.left() + w * 0.6 + i as f32 * w * 1.6;
                let p = Rect::from_min_size(Pos2::new(x, f.center().y - w * 0.5), Vec2::splat(w));
                painter.rect_stroke(p, 0.0, thin, StrokeKind::Middle);
            }
        }
        Server => {
            painter.rect(r, 2.0 * z, fill, stroke, StrokeKind::Middle);
            for i in 0..3 {
                let y = r.top() + r.height() * (0.18 + i as f32 * 0.14);
                painter.line_segment([Pos2::new(r.left() + r.width() * 0.18, y), Pos2::new(r.right() - r.width() * 0.18, y)], thin);
            }
            painter.circle_filled(Pos2::new(r.right() - r.width() * 0.25, r.bottom() - r.height() * 0.14), (2.0 * z).max(1.0), Color32::from_rgb(60, 170, 90));
        }
        Firewall | WebFirewall => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            let rows = 4;
            let rh = r.height() / rows as f32;
            for i in 1..rows {
                let y = r.top() + rh * i as f32;
                painter.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], thin);
            }
            for i in 0..rows {
                let y0 = r.top() + rh * i as f32;
                let off = if i % 2 == 0 { 0.5 } else { 0.0 };
                let mut k = 0.0;
                while k < 3.0 {
                    let x = r.left() + r.width() * (k + off) / 3.0;
                    if x > r.left() + 1.0 && x < r.right() - 1.0 {
                        painter.line_segment([Pos2::new(x, y0), Pos2::new(x, y0 + rh)], thin);
                    }
                    k += 1.0;
                }
            }
            if kind == WebFirewall {
                // a globe on the wall's corner: web traffic
                let rad = r.height() * 0.3;
                let c = Pos2::new(r.right() - rad * 0.4, r.top() + rad * 0.4);
                painter.circle(c, rad, Color32::from_rgb(214, 232, 252), stroke);
                painter.add(epaint::Shape::closed_line(ellipse_points(c, rad * 0.45, rad, 24), thin));
                painter.line_segment([Pos2::new(c.x - rad, c.y), Pos2::new(c.x + rad, c.y)], thin);
            }
        }
        Ids => {
            // a box with a shield holding a watching eye: detects (and blocks) attacks
            painter.rect(r, 4.0 * z, fill, stroke, StrokeKind::Middle);
            let (cx, sw, top, bot) = (r.center().x, r.height() * 0.36, r.top() + r.height() * 0.12, r.bottom() - r.height() * 0.1);
            let mid = top + (bot - top) * 0.55;
            let mut shield = vec![Pos2::new(cx - sw, top), Pos2::new(cx + sw, top), Pos2::new(cx + sw, mid)];
            for i in 1..12 {
                let t = i as f32 / 12.0;
                shield.push(Pos2::new(cx + sw * (1.0 - t), mid + (bot - mid) * (t * PI / 2.0).sin()));
            }
            shield.push(Pos2::new(cx, bot));
            for i in 1..12 {
                let t = i as f32 / 12.0;
                shield.push(Pos2::new(cx - sw * t, mid + (bot - mid) * ((1.0 - t) * PI / 2.0).sin()));
            }
            shield.push(Pos2::new(cx - sw, mid));
            painter.add(epaint::Shape::convex_polygon(shield, Color32::WHITE, thin));
            let ec = Pos2::new(cx, top + (bot - top) * 0.42);
            let (erx, ery) = (sw * 0.7, sw * 0.36);
            let upper: Vec<Pos2> = (0..=16).map(|i| {
                let a = PI + i as f32 / 16.0 * PI;
                Pos2::new(ec.x + erx * a.cos(), ec.y + ery * a.sin())
            }).collect();
            let lower: Vec<Pos2> = (0..=16).map(|i| {
                let a = i as f32 / 16.0 * PI;
                Pos2::new(ec.x + erx * a.cos(), ec.y + ery * a.sin())
            }).collect();
            painter.add(epaint::Shape::line(upper, thin));
            painter.add(epaint::Shape::line(lower, thin));
            painter.circle_filled(ec, (ery * 0.7).max(1.0), ink);
        }
        LoadBalancer => {
            painter.rect(r, 4.0 * z, fill, stroke, StrokeKind::Middle);
            let head = (3.0 * z).max(1.5);
            let a = Pos2::new(r.left() + r.width() * 0.14, r.center().y);
            let m = Pos2::new(r.left() + r.width() * 0.45, r.center().y);
            painter.line_segment([a, m], thin);
            for dy in [-0.28, 0.0, 0.28] {
                arrow_line(painter, m, Pos2::new(r.right() - r.width() * 0.14, r.center().y + r.height() * dy), thin, head);
            }
        }
        Pc => {
            let mon = Rect::from_min_max(r.min, Pos2::new(r.right(), r.top() + r.height() * 0.72));
            painter.rect(mon, 2.0 * z, fill, stroke, StrokeKind::Middle);
            painter.rect_stroke(mon.shrink(mon.height() * 0.12), 0.0, thin, StrokeKind::Middle);
            let neck_top = Pos2::new(r.center().x, mon.bottom());
            let base_y = r.bottom() - 1.0;
            painter.line_segment([neck_top, Pos2::new(r.center().x, base_y)], stroke);
            painter.line_segment([Pos2::new(r.center().x - r.width() * 0.22, base_y), Pos2::new(r.center().x + r.width() * 0.22, base_y)], stroke);
        }
        Laptop => {
            let scr = Rect::from_min_max(Pos2::new(r.left() + r.width() * 0.12, r.top()), Pos2::new(r.right() - r.width() * 0.12, r.top() + r.height() * 0.72));
            painter.rect(scr, 2.0 * z, fill, stroke, StrokeKind::Middle);
            painter.rect_stroke(scr.shrink(scr.height() * 0.12), 0.0, thin, StrokeKind::Middle);
            let base = vec![Pos2::new(scr.left(), scr.bottom()), Pos2::new(scr.right(), scr.bottom()), Pos2::new(r.right(), r.bottom()), Pos2::new(r.left(), r.bottom())];
            painter.add(epaint::Shape::convex_polygon(base, fill.gamma_multiply(0.85), stroke));
        }
        Phone => {
            painter.rect(r, 5.0 * z, fill, stroke, StrokeKind::Middle);
            let scr = Rect::from_min_max(Pos2::new(r.left() + r.width() * 0.14, r.top() + r.height() * 0.12), Pos2::new(r.right() - r.width() * 0.14, r.bottom() - r.height() * 0.2));
            painter.rect_stroke(scr, 1.0, thin, StrokeKind::Middle);
            painter.circle_stroke(Pos2::new(r.center().x, r.bottom() - r.height() * 0.1), (r.width() * 0.08).max(1.0), thin);
        }
        Tablet => {
            painter.rect(r, 4.0 * z, fill, stroke, StrokeKind::Middle);
            let scr = Rect::from_min_max(Pos2::new(r.left() + r.width() * 0.1, r.top() + r.height() * 0.08), Pos2::new(r.right() - r.width() * 0.1, r.bottom() - r.height() * 0.16));
            painter.rect_stroke(scr, 1.0, thin, StrokeKind::Middle);
            painter.circle_stroke(Pos2::new(r.center().x, r.bottom() - r.height() * 0.08), (r.width() * 0.05).max(1.0), thin);
        }
        Printer => {
            // paper in at the top, the body with a light, printed paper out at the bottom
            let body = Rect::from_min_max(Pos2::new(r.left(), r.top() + r.height() * 0.28), Pos2::new(r.right(), r.top() + r.height() * 0.74));
            let paper_in = Rect::from_min_max(Pos2::new(r.left() + r.width() * 0.22, r.top()), Pos2::new(r.right() - r.width() * 0.22, body.top()));
            painter.rect(paper_in, 0.0, Color32::WHITE, thin, StrokeKind::Middle);
            painter.rect(body, 3.0 * z, fill, stroke, StrokeKind::Middle);
            let slot_y = body.top() + body.height() * 0.68;
            painter.line_segment([Pos2::new(r.left() + r.width() * 0.16, slot_y), Pos2::new(r.right() - r.width() * 0.16, slot_y)], thin);
            painter.circle_filled(Pos2::new(body.right() - body.width() * 0.1, body.top() + body.height() * 0.3), (1.8 * z).max(1.0), Color32::from_rgb(60, 170, 90));
            let out = Rect::from_min_max(Pos2::new(r.left() + r.width() * 0.2, slot_y), Pos2::new(r.right() - r.width() * 0.2, r.bottom()));
            painter.rect(out, 0.0, Color32::WHITE, thin, StrokeKind::Middle);
            for k in 1..=2 {
                let y = body.bottom() + (r.bottom() - body.bottom()) * k as f32 / 3.0;
                painter.line_segment([Pos2::new(out.left() + out.width() * 0.15, y), Pos2::new(out.right() - out.width() * 0.15, y)], thin);
            }
        }
        IpCamera => {
            // a camera body tilted down, its lens in front, on a bracket from the wall
            let (w, h) = (r.width(), r.height());
            let at = |x: f32, y: f32| Pos2::new(r.left() + w * x, r.top() + h * y);
            let body = vec![at(0.18, 0.12), at(0.92, 0.3), at(0.84, 0.66), at(0.1, 0.48)];
            painter.add(epaint::Shape::convex_polygon(body, fill, stroke));
            let lens = vec![at(0.92, 0.3), at(1.0, 0.34), at(0.94, 0.62), at(0.84, 0.66)];
            painter.add(epaint::Shape::convex_polygon(lens, fill.gamma_multiply(0.7), stroke));
            painter.circle_filled(at(0.3, 0.3), (1.8 * z).max(1.0), Color32::from_rgb(220, 60, 60));
            // bracket: from under the body down and back to a wall plate
            painter.line_segment([at(0.42, 0.56), at(0.36, 0.84)], stroke);
            painter.line_segment([at(0.36, 0.84), at(0.06, 0.84)], stroke);
            painter.line_segment([at(0.04, 0.68), at(0.04, 1.0)], stroke);
        }
        AccessPoint => {
            let bx = Rect::from_min_max(Pos2::new(r.left(), r.top() + r.height() * 0.6), r.max);
            painter.rect(bx, 4.0 * z, fill, stroke, StrokeKind::Middle);
            painter.circle_filled(Pos2::new(bx.right() - bx.width() * 0.18, bx.center().y), (1.8 * z).max(1.0), Color32::from_rgb(60, 170, 90));
            // wireless waves above the box
            let c = Pos2::new(r.center().x, bx.top() - 1.0);
            painter.circle_filled(c, (2.0 * z).max(1.0), ink);
            for k in 1..=3 {
                let rad = r.height() * 0.17 * k as f32;
                let pts: Vec<Pos2> = (0..=16).map(|i| {
                    let a = -PI * 0.78 + i as f32 / 16.0 * PI * 0.56;
                    Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin())
                }).collect();
                painter.add(epaint::Shape::line(pts, thin));
            }
        }
        Storage => {
            // a disk array: a cabinet of drive bays, each with a light
            painter.rect(r, 2.0 * z, fill, stroke, StrokeKind::Middle);
            let n = 4;
            let pad = r.width() * 0.12;
            let bay_h = (r.height() - pad * 2.0) / n as f32;
            for i in 0..n {
                let bay = Rect::from_min_size(Pos2::new(r.left() + pad, r.top() + pad + bay_h * i as f32), Vec2::new(r.width() - pad * 2.0, bay_h * 0.72));
                painter.rect_stroke(bay, 1.0, thin, StrokeKind::Middle);
                painter.circle_filled(Pos2::new(bay.right() - bay.height() * 0.5, bay.center().y), (bay.height() * 0.18).max(0.8), Color32::from_rgb(60, 170, 90));
            }
        }
        Database => {
            // the classic database drum: a cylinder with two bands
            let eh = r.height() * 0.26;
            cylinder(painter, r, eh, fill, stroke);
            let rx = r.width() / 2.0;
            let ry = eh / 2.0;
            for k in 1..=2 {
                let cy = r.top() + ry + (r.height() - eh) * k as f32 / 3.0;
                let pts: Vec<Pos2> = (0..=24).map(|i| {
                    let a = PI - i as f32 / 24.0 * PI;
                    Pos2::new(r.center().x + rx * a.cos(), cy + ry * a.sin())
                }).collect();
                painter.add(epaint::Shape::line(pts, stroke));
            }
        }
        Person => {
            // head and shoulders
            let head_r = r.width().min(r.height()) * 0.24;
            let head_c = Pos2::new(r.center().x, r.top() + head_r + 1.0);
            let body_top = head_c.y + head_r + r.height() * 0.06;
            let sw = r.width() / 2.0;
            let mut body = vec![];
            for i in 0..=20 {
                let a = PI + i as f32 / 20.0 * PI;
                body.push(Pos2::new(r.center().x + sw * a.cos(), body_top + (r.bottom() - body_top) * 0.55 + (r.bottom() - body_top) * 0.55 * a.sin()));
            }
            body.push(Pos2::new(r.right(), r.bottom()));
            body.push(Pos2::new(r.left(), r.bottom()));
            painter.add(epaint::Shape::convex_polygon(body, fill, stroke));
            painter.circle(head_c, head_r, fill, stroke);
        }
        _ => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
        }
    }
}

/// A cloud: overlapping ellipses, with only the outside parts of their edges drawn.
fn draw_cloud(painter: &Painter, r: Rect, fill: Color32, stroke: Stroke) {
    let parts = [(0.25, 0.6, 0.2), (0.45, 0.4, 0.24), (0.7, 0.42, 0.2), (0.8, 0.65, 0.17), (0.5, 0.68, 0.25)];
    let ell: Vec<(Pos2, f32, f32)> = parts.iter().map(|(x, y, rr)| (Pos2::new(r.left() + r.width() * x, r.top() + r.height() * y), r.width() * rr, r.height() * rr * 1.3)).collect();
    for (c, rx, ry) in &ell {
        painter.add(epaint::Shape::convex_polygon(ellipse_points(*c, *rx, *ry, 40), fill, Stroke::NONE));
    }
    let inside = |p: Pos2, skip: usize| ell.iter().enumerate().any(|(j, (c, rx, ry))| j != skip && ((p.x - c.x) / rx).powi(2) + ((p.y - c.y) / ry).powi(2) < 0.995);
    for (i, (c, rx, ry)) in ell.iter().enumerate() {
        let pts = ellipse_points(*c, *rx, *ry, 64);
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            if !inside(a, i) && !inside(b, i) {
                painter.line_segment([a, b], stroke);
            }
        }
    }
}

fn dashed(painter: &Painter, pts: &[Pos2], stroke: Stroke, zoom: f32) {
    let dash = (6.0 * zoom).max(2.0);
    let gap = (4.0 * zoom).max(1.5);
    for w in pts.windows(2) {
        painter.extend(epaint::Shape::dashed_line(&[w[0], w[1]], stroke, dash, gap));
    }
}

fn ellipse_points(c: Pos2, rx: f32, ry: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn stick_figure(painter: &Painter, r: Rect, stroke: Stroke) {
    let w = r.width();
    let h = r.height();
    let cx = r.center().x;
    let head_r = (w.min(h * 0.5) * 0.28).max(1.5);
    let head_c = Pos2::new(cx, r.top() + head_r + h * 0.02);
    painter.circle_stroke(head_c, head_r, stroke);
    let neck = head_c.y + head_r;
    let hip = r.top() + h * 0.62;
    painter.line_segment([Pos2::new(cx, neck), Pos2::new(cx, hip)], stroke);
    let arm_y = neck + h * 0.12;
    painter.line_segment([Pos2::new(r.left() + w * 0.08, arm_y), Pos2::new(r.right() - w * 0.08, arm_y)], stroke);
    painter.line_segment([Pos2::new(cx, hip), Pos2::new(r.left() + w * 0.12, r.bottom())], stroke);
    painter.line_segment([Pos2::new(cx, hip), Pos2::new(r.right() - w * 0.12, r.bottom())], stroke);
}

fn text_at(painter: &Painter, look: &Look, pos: Pos2, align: Align2, text: &str, font: FontId, color: Color32) -> Rect {
    if look.icon || text.is_empty() {
        return Rect::from_min_size(pos, Vec2::ZERO);
    }
    if text.contains('\n') && align.x() == egui::Align::Center {
        // a name with line breaks (a network device's): each line centred under the one before
        let galleys: Vec<_> = text.split('\n').map(|l| painter.layout_no_wrap(l.to_string(), font.clone(), color)).collect();
        let w = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max);
        let h: f32 = galleys.iter().map(|g| g.size().y).sum();
        let block = align.anchor_size(pos, Vec2::new(w, h));
        let mut y = block.top();
        for g in galleys {
            let size = g.size();
            painter.galley(Pos2::new(block.center().x - size.x / 2.0, y), g, color);
            y += size.y;
        }
        return block;
    }
    painter.text(pos, align, text, font, color)
}

fn wrapped_center(painter: &Painter, look: &Look, r: Rect, text: &str, font: FontId, color: Color32) {
    if look.icon || text.is_empty() {
        return;
    }
    let galley = painter.layout(text.to_string(), font, color, (r.width() - 8.0).max(10.0));
    let size = galley.size();
    let pos = Pos2::new(r.center().x - size.x / 2.0, r.center().y - size.y / 2.0);
    // center each line
    let mut job_pos = pos;
    if galley.rows.len() > 1 {
        job_pos.x = r.center().x - size.x / 2.0;
    }
    painter.galley(job_pos, galley, color);
}

/// A mind map topic's outline along `pts`: solid, dashed or not at all.
fn topic_outline(painter: &Painter, pts: &[Pos2], stroke: Stroke, style: u8, zoom: f32) {
    match style {
        crate::model::BORDER_NONE => {}
        crate::model::BORDER_DASHED => {
            painter.extend(epaint::Shape::dashed_line(pts, stroke, (4.0 * zoom).max(2.0), (3.0 * zoom).max(1.5)));
        }
        _ => {
            painter.add(epaint::Shape::line(pts.to_vec(), stroke));
        }
    }
}

/// A timeline event's colour: its line, marker and name (the user's, or black: the diagram's
/// strongest ink, light in the dark look).
pub fn event_color(s: &Shape, look: &Look) -> Color32 {
    s.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(look.solid())
}

/// A timeline axis: a line with end bars and ticks, a band, or a row of chevrons, across `r`
/// or down it. Its ticks (`Shape::axis_ticks`) are spread evenly from one end to the other,
/// each with its label (none for an empty one); chevrons are equal parts, one per label.
#[allow(clippy::too_many_arguments)]
fn draw_time_axis(painter: &Painter, look: &Look, shape: &Shape, r: Rect, z: f32, sw: f32, line: Color32, f: FontId, tc: Color32) {
    use crate::model::{AXIS_BAND, AXIS_CHEVRONS};
    let t = shape.timeline();
    let vert = t.vertical;
    let labels = shape.axis_ticks();
    let n = labels.len();
    let (base, len) = if vert { (r.top(), r.height()) } else { (r.left(), r.width()) };
    // a place along the axis (0 = first end, 1 = last end) and tick i's place
    let at = |k: f32| base + k * len;
    let tick_at = |i: usize| at(if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 });
    let fill = shape.fill.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
    match t.style {
        AXIS_BAND => {
            painter.rect_filled(r, 0.0, fill.unwrap_or(look.fill(ShapeKind::TimeAxis)));
            for (i, l) in labels.iter().enumerate() {
                if vert {
                    text_at(painter, look, Pos2::new(r.right() + 5.0 * z, tick_at(i)), Align2::LEFT_CENTER, l, f.clone(), tc);
                } else {
                    text_at(painter, look, Pos2::new(tick_at(i), r.bottom() + 3.0 * z), Align2::CENTER_TOP, l, f.clone(), tc);
                }
            }
        }
        AXIS_CHEVRONS => {
            let fill = fill.unwrap_or(look.tint(213, 232, 212));
            let edge = Stroke::new((sw * 0.8).max(0.6), Color32::from_rgb((fill.r() as f32 * 0.72) as u8, (fill.g() as f32 * 0.8) as u8, (fill.b() as f32 * 0.72) as u8));
            let parts = n.max(1);
            let thick = if vert { r.width() } else { r.height() };
            let g = 3.0 * z;
            // a point (along the axis, across it 0..1) on the screen
            let pt = |u: f32, v: f32| if vert { Pos2::new(r.left() + v * r.width(), u) } else { Pos2::new(u, r.top() + v * r.height()) };
            let poly = |mut pts: Vec<Pos2>| {
                if vert {
                    pts.reverse();
                }
                painter.add(epaint::Shape::convex_polygon(pts, fill, Stroke::NONE));
            };
            let seam = 0.5 + 0.8 / thick.max(1.0);
            for i in 0..parts {
                let (a0, a1) = (at(i as f32 / parts as f32), at((i + 1) as f32 / parts as f32));
                let p = (thick * 0.35).min((a1 - a0) * 0.45).max(0.0);
                // back corners, back notch, front corners and front point along the axis
                let (tl, nl) = if i == 0 { (a0, a0) } else { (a0 - p + g / 2.0, a0 + g / 2.0) };
                let (tr, tip) = (a1 - p - g / 2.0, a1 - g / 2.0);
                poly(vec![pt(tl, 0.0), pt(tr, 0.0), pt(tip, 0.5), pt(nl, 0.5)]);
                poly(vec![pt(nl + (tl - nl) * (seam - 0.5) * 2.0, 0.5 - (seam - 0.5)), pt(tip + (tr - tip) * (seam - 0.5) * 2.0, 0.5 - (seam - 0.5)), pt(tr, 1.0), pt(tl, 1.0)]);
                painter.add(epaint::Shape::closed_line(vec![pt(tl, 0.0), pt(tr, 0.0), pt(tip, 0.5), pt(tr, 1.0), pt(tl, 1.0), pt(nl, 0.5)], edge));
                if let Some(l) = labels.get(i) {
                    text_at(painter, look, pt((nl + tip) / 2.0, 0.5), Align2::CENTER_CENTER, l, f.clone(), tc);
                }
            }
        }
        _ => {
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(line);
            let st = Stroke::new((sw * 1.8).max(1.0), col);
            let thin = Stroke::new(sw.max(0.6), col);
            let (bar, tick) = (8.0 * z, 7.0 * z);
            if vert {
                let cx = r.center().x;
                painter.line_segment([Pos2::new(cx, r.top()), Pos2::new(cx, r.bottom())], st);
                for y in [r.top(), r.bottom()] {
                    painter.line_segment([Pos2::new(cx - bar, y), Pos2::new(cx + bar, y)], st);
                }
                for (i, l) in labels.iter().enumerate() {
                    let y = tick_at(i);
                    if (y - r.top()).abs() > 1.0 && (y - r.bottom()).abs() > 1.0 {
                        painter.line_segment([Pos2::new(cx, y), Pos2::new(cx + tick, y)], thin);
                    }
                    text_at(painter, look, Pos2::new(cx + bar + 4.0 * z, y), Align2::LEFT_CENTER, l, f.clone(), tc);
                }
            } else {
                let cy = r.center().y;
                painter.line_segment([Pos2::new(r.left(), cy), Pos2::new(r.right(), cy)], st);
                for x in [r.left(), r.right()] {
                    painter.line_segment([Pos2::new(x, cy - bar), Pos2::new(x, cy + bar)], st);
                }
                for (i, l) in labels.iter().enumerate() {
                    let x = tick_at(i);
                    if (x - r.left()).abs() > 1.0 && (x - r.right()).abs() > 1.0 {
                        painter.line_segment([Pos2::new(x, cy), Pos2::new(x, cy + tick)], thin);
                    }
                    text_at(painter, look, Pos2::new(x, cy + bar + 3.0 * z), Align2::CENTER_TOP, l, f.clone(), tc);
                }
            }
        }
    }
}

/// Every timeline event's line to its axis, with its marker: a flag at the event's end, a dot
/// where it meets the event, or on the axis a pin (a dot) or a milestone (a filled diamond).
/// Drawn under the shapes.
pub fn timeline_stems(painter: &Painter, cam: &Cam, d: &crate::model::Diagram, look: &Look) {
    use crate::model::{MARK_FLAG, MARK_MILESTONE, MARK_PIN};
    if look.icon {
        return;
    }
    let z = cam.zoom;
    for ev in d.shapes.iter().filter(|s| s.kind == ShapeKind::TimeEvent) {
        let Some(((ax, ay), (lx, ly), before)) = crate::model::timeline_stem(d, ev) else { continue };
        let col = event_color(ev, look);
        let (pa, pl) = (cam.pt(ax, ay), cam.pt(lx, ly));
        painter.line_segment([pa, pl], Stroke::new((1.1 * z).clamp(0.6, 2.0), col));
        // the line runs up or down (across a horizontal axis)
        let upright = (ax - lx).abs() < 0.01;
        match ev.timeline().style {
            MARK_FLAG if upright => {
                let (h, w) = (15.0 * z, 9.0 * z);
                let pts = if before {
                    vec![pl, Pos2::new(pl.x + w, pl.y + h), Pos2::new(pl.x, pl.y + h)]
                } else {
                    vec![Pos2::new(pl.x, pl.y - h), Pos2::new(pl.x + w, pl.y - h), pl]
                };
                painter.add(epaint::Shape::convex_polygon(pts, col, Stroke::NONE));
            }
            MARK_FLAG => {
                // beside a vertical axis: a pole up the event's left edge with the flag at its top
                let top = cam.pt(ev.x, ev.y);
                painter.line_segment([pl, top], Stroke::new((1.1 * z).clamp(0.6, 2.0), col));
                let (h, w) = (15.0 * z, 9.0 * z);
                painter.add(epaint::Shape::convex_polygon(vec![top, Pos2::new(top.x + w, top.y + h), Pos2::new(top.x, top.y + h)], col, Stroke::NONE));
            }
            MARK_PIN => {
                painter.circle(pa, 4.5 * z, col, Stroke::new(1.2 * z, look.background()));
            }
            MARK_MILESTONE => {
                let s = 7.0 * z;
                let pts = vec![pa + Vec2::new(0.0, -s), pa + Vec2::new(s, 0.0), pa + Vec2::new(0.0, s), pa + Vec2::new(-s, 0.0)];
                painter.add(epaint::Shape::convex_polygon(pts, col, Stroke::new(1.2 * z, look.background())));
            }
            crate::model::MARK_NONE => {}
            _ => {
                painter.circle_filled(pl, 3.8 * z, col);
            }
        }
    }
}

/// The shapes that aren't containers, in drawing order: timeline axes first and milestones
/// last, so events' lines run into the axis and under the milestones.
pub fn paint_order(d: &crate::model::Diagram) -> Vec<&Shape> {
    let mut v: Vec<&Shape> = d.shapes.iter().filter(|s| !s.kind.is_container()).collect();
    v.sort_by_key(|s| match s.kind {
        ShapeKind::TimeAxis => 0,
        ShapeKind::TimeMilestone => 2,
        _ => 1,
    });
    v
}

/// A marker's size against the name's font size, the space between two markers and between
/// the last marker and the name (both against the marker's size).
pub const MARKER_K: f32 = 1.55;
const MARKER_GAP: f32 = 0.12;
const MARKER_TEXT_GAP: f32 = 0.3;

/// How wide `n` markers are in front of a name in a font of `size` (with the gap to the name).
pub fn markers_width(n: usize, size: f32, text: bool) -> f32 {
    if n == 0 {
        return 0.0;
    }
    let m = size * MARKER_K;
    let n = n as f32;
    n * m + (n - 1.0) * m * MARKER_GAP + if text { m * MARKER_TEXT_GAP } else { 0.0 }
}

/// A topic's markers, in front of its name (the markers and the name centred together in `r`).
/// Returns the rect left for the name.
fn topic_markers(painter: &Painter, look: &Look, r: Rect, shape: &Shape, font: &FontId) -> Rect {
    let defs: Vec<&crate::model::MarkerDef> = shape.markers.iter().filter_map(|m| crate::model::marker_def(m)).collect();
    if look.icon || defs.is_empty() {
        return r;
    }
    let text = !shape.name.is_empty();
    let m = font.size * MARKER_K;
    let mw = markers_width(defs.len(), font.size, text);
    let widest = if text { shape.name.split('\n').map(|l| painter.layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE).size().x).fold(0.0, f32::max) } else { 0.0 };
    let widest = widest.min((r.width() - mw - 8.0).max(0.0));
    let x0 = r.center().x + mw / 2.0 - widest / 2.0 - mw;
    for (i, d) in defs.iter().enumerate() {
        let c = Pos2::new(x0 + m / 2.0 + i as f32 * m * (1.0 + MARKER_GAP), r.center().y);
        draw_marker(painter, d, c, m);
    }
    Rect::from_min_max(Pos2::new(r.left() + mw, r.top()), r.max)
}

/// One marker of size `m` centred on `c` (also the palette and menu buttons).
pub fn draw_marker(painter: &Painter, def: &crate::model::MarkerDef, c: Pos2, m: f32) {
    use crate::model::MarkerLook;
    let rgb = |v: [u8; 3]| Color32::from_rgb(v[0], v[1], v[2]);
    let rad = m * 0.42;
    let edge = (m * 0.07).max(0.6);
    match def.look {
        MarkerLook::Tag(v) => {
            let col = rgb(v);
            let rim = if v == [0xFF, 0xFF, 0xFF] { Color32::from_gray(150) } else { col.gamma_multiply(0.75).to_opaque() };
            painter.circle(c, rad, col, Stroke::new(edge, rim));
        }
        MarkerLook::Priority(n, v) => {
            let col = rgb(v);
            painter.circle(c, rad, col, Stroke::new(edge, col.gamma_multiply(0.8).to_opaque()));
            let tc = if n == 3 { Color32::from_rgb(0x4E, 0x34, 0x2E) } else { Color32::WHITE };
            painter.text(c + Vec2::new(0.0, m * 0.03), Align2::CENTER_CENTER, n.to_string(), FontId::proportional(m * 0.66), tc);
        }
        MarkerLook::Progress(k) => {
            let green = Color32::from_rgb(0x43, 0xA0, 0x47);
            if k >= 8 {
                painter.circle_filled(c, rad, green);
                let s = Stroke::new((m * 0.11).max(1.0), Color32::WHITE);
                let p = |x: f32, y: f32| c + Vec2::new(x, y) * rad;
                painter.add(epaint::Shape::line(vec![p(-0.5, 0.0), p(-0.12, 0.4), p(0.55, -0.38)], s));
                return;
            }
            painter.circle_filled(c, rad, Color32::WHITE);
            // the done part: up to half a turn per piece, so each piece is convex (the second
            // starts a little early to hide the seam)
            let pie = |from: f32, to: f32| {
                let steps = (((to - from) / 0.2).ceil() as usize).max(2);
                let mut pts = vec![c];
                for i in 0..=steps {
                    let a = from + (to - from) * i as f32 / steps as f32 - std::f32::consts::FRAC_PI_2;
                    pts.push(c + Vec2::new(a.cos(), a.sin()) * rad);
                }
                painter.add(epaint::Shape::convex_polygon(pts, green, Stroke::NONE));
            };
            let turn = std::f32::consts::TAU * k as f32 / 8.0;
            if k > 0 {
                pie(0.0, turn.min(std::f32::consts::PI));
            }
            if k > 4 {
                pie(std::f32::consts::PI - 0.15, turn);
            }
            painter.circle_stroke(c, rad, Stroke::new((m * 0.09).max(0.8), green));
        }
        MarkerLook::Symbol(e, v) => {
            // the system's emoji shapes when the fonts are loaded (egui's own before that)
            let fam = egui::FontFamily::Name(crate::fonts::MARKER_FAMILY.into());
            let fam = if painter.ctx().fonts(|f| f.families().contains(&fam)) { fam } else { egui::FontFamily::Proportional };
            painter.text(c, Align2::CENTER_CENTER, e, FontId::new(m * 0.95, fam), rgb(v));
        }
    }
}

/// A topic's name: each line (the name's own line breaks) centred, the block centred in `r`;
/// a line too long for the box wraps.
fn centered_lines(painter: &Painter, look: &Look, r: Rect, text: &str, font: FontId, color: Color32) {
    if look.icon || text.is_empty() {
        return;
    }
    let wrap = (r.width() - 8.0).max(10.0);
    let galleys: Vec<_> = text.split('\n').map(|l| painter.layout(l.to_string(), font.clone(), color, wrap)).collect();
    let total: f32 = galleys.iter().map(|g| g.size().y).sum();
    let mut y = r.center().y - total / 2.0;
    for g in galleys {
        let size = g.size();
        painter.galley(Pos2::new(r.center().x - size.x / 2.0, y), g, color);
        y += size.y;
    }
}

/// Dark or light text, whichever reads on a roadmap fill.
fn road_text(fill: Color32) -> Color32 {
    if (fill.r() as u32 * 3 + fill.g() as u32 * 6 + fill.b() as u32) / 10 > 140 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// Draw one shape. `fill_override` is the user's colour.
pub fn draw_shape(painter: &Painter, cam: &Cam, shape: &Shape, look: &Look, opts: &ProjectOptions) {
    use ShapeKind::*;
    let r = cam.rect(shape);
    let z = cam.zoom;
    let line = look.line();
    let stroke = Stroke::new((1.2 * z).clamp(0.6, 2.5), line);
    let tc = look.text();
    let fill = shape.fill.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or_else(|| look.fill(shape.kind));
    let look = &shape_look(shape, look);
    let f = font(look, cam, 1.0);
    let fk = font(look, cam, 0.9);
    let lh = line_height(look) * z;
    // names drawn beside small shapes can be dragged away (label_offset)
    let off = Vec2::new(shape.label_offset.0, shape.label_offset.1) * z;
    let name_below = |painter: &Painter| {
        text_at(painter, look, Pos2::new(r.center().x, r.bottom() + 3.0 * z) + off, Align2::CENTER_TOP, &shape.name, f.clone(), tc);
    };
    // the tagged-value compartment, along the bottom of box shapes (none without tagged values)
    let tags = tagged_lines(shape);
    let tag_h = tags_h(tags.len(), lh, z);

    match shape.kind {
        Class | Interface | Enumeration | Instance | Entity | DbView | State => {
            let radius = if shape.kind == State { 10.0 * z } else { 0.0 };
            painter.rect(r, radius, fill, stroke, StrokeKind::Middle);
            draw_tags(painter, look, &tags, r.left(), r.right(), r.bottom(), tag_h, lh, z, &f, tc, stroke);
            let mut y = r.top() + 4.0 * z;
            let is_entity = matches!(shape.kind, Entity | DbView);
            let kws = keywords(shape, opts);
            let kw_h = kws.len() as f32 * lh * 0.9;
            let header_h = 8.0 * z + lh + kw_h + if is_entity { 4.0 * z } else { 0.0 };
            let simple_state = shape.kind == State && shape.attributes.is_empty();
            if simple_state {
                // a simple state shows its name in the middle (of what the tagged values leave)
                let block = lh + kw_h;
                y = r.center().y - tag_h / 2.0 - block / 2.0 - 1.0 * z;
            }
            y = draw_keywords(painter, look, &kws, r.center().x, y, lh, &fk, tc);
            let name = shape.name.clone();
            let nr = text_at(painter, look, Pos2::new(r.center().x, y + 1.0 * z), Align2::CENTER_TOP, &name, f.clone(), tc);
            if shape.kind == Instance && !look.icon && !name.is_empty() {
                painter.line_segment([Pos2::new(nr.left(), nr.bottom()), Pos2::new(nr.right(), nr.bottom())], Stroke::new(1.0 * z.max(0.7), tc));
            }
            let mut y = r.top() + header_h;
            let show_attr = visible_attributes(shape, opts);
            let show_ops = visible_operations(shape, opts);
            if show_attr && (shape.kind != State || !shape.attributes.is_empty()) {
                painter.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], stroke);
                y += 4.0 * z;
                for a in &shape.attributes {
                    let key = if is_entity { a.strip_prefix("PK ").map(|r| ("PK", r, Color32::from_rgb(200, 140, 0))).or_else(|| a.strip_prefix("FK ").map(|r| ("FK", r, Color32::from_rgb(40, 120, 200)))) } else { None };
                    if let Some((tag, rest, color)) = key {
                        text_at(painter, look, Pos2::new(r.left() + 6.0 * z, y + 1.5 * z), Align2::LEFT_TOP, tag, font(look, cam, 0.75), color);
                        text_at(painter, look, Pos2::new(r.left() + 26.0 * z, y), Align2::LEFT_TOP, rest, f.clone(), tc);
                    } else {
                        let x = if is_entity { r.left() + 26.0 * z } else { r.left() + 8.0 * z };
                        text_at(painter, look, Pos2::new(x, y), Align2::LEFT_TOP, a, f.clone(), tc);
                    }
                    y += lh;
                }
                if shape.attributes.is_empty() {
                    y += lh;
                }
                y += 4.0 * z;
            }
            if show_ops {
                painter.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], stroke);
                y += 4.0 * z;
                for o in &shape.operations {
                    text_at(painter, look, Pos2::new(r.left() + 8.0 * z, y), Align2::LEFT_TOP, o, f.clone(), tc);
                    y += lh;
                }
            }
        }
        Package | Subsystem => {
            let tab_w = (r.width() * 0.4).min(90.0 * z);
            let tab_h = 16.0 * z;
            let tab = Rect::from_min_size(r.min, Vec2::new(tab_w, tab_h));
            let body = Rect::from_min_max(Pos2::new(r.left(), r.top() + tab_h), r.max);
            painter.rect(tab, 0.0, fill, stroke, StrokeKind::Middle);
            painter.rect(body, 0.0, fill, stroke, StrokeKind::Middle);
            draw_tags(painter, look, &tags, body.left(), body.right(), body.bottom(), tag_h, lh, z, &f, tc, stroke);
            let y = draw_keywords(painter, look, &keywords(shape, opts), body.center().x, body.top() + 6.0 * z, lh, &fk, tc);
            text_at(painter, look, Pos2::new(body.center().x, y), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
        }
        Text => {
            if look.icon {
                text_at(painter, &Look { icon: false, ..*look }, r.center(), Align2::CENTER_CENTER, "T", FontId::proportional(r.height() * 0.95), tc);
            } else {
                if shape.fill.is_some() {
                    painter.rect_filled(r, 0.0, fill);
                }
                let pad = 4.0 * z;
                let mut job = egui::text::LayoutJob::simple(shape.name.clone(), f.clone(), tc, (r.width() - 2.0 * pad).max(10.0));
                // alignment: 0 left (default), 1 centre, 2 right
                let (halign, x) = match shape.orient {
                    1 => (egui::Align::Center, r.center().x),
                    2 => (egui::Align::RIGHT, r.right() - pad),
                    _ => (egui::Align::LEFT, r.left() + pad),
                };
                job.halign = halign;
                let galley = painter.layout_job(job);
                painter.galley(Pos2::new(x, r.top() + pad), galley, tc);
                if shape.name.trim().is_empty() {
                    // an empty text box stays findable
                    let mut pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()];
                    pts.push(pts[0]);
                    dashed(painter, &pts, Stroke::new((1.0 * z).max(0.6), line.gamma_multiply(0.4)), z);
                }
            }
        }
        Note => {
            let fold = (12.0 * z).min(r.width() / 3.0).min(r.height() / 3.0);
            let pts = vec![
                r.left_top(),
                Pos2::new(r.right() - fold, r.top()),
                Pos2::new(r.right(), r.top() + fold),
                r.right_bottom(),
                r.left_bottom(),
            ];
            painter.add(epaint::Shape::convex_polygon(pts, fill, stroke));
            painter.add(epaint::Shape::line(
                vec![Pos2::new(r.right() - fold, r.top()), Pos2::new(r.right() - fold, r.top() + fold), Pos2::new(r.right(), r.top() + fold)],
                stroke,
            ));
            if !look.icon && !shape.name.is_empty() {
                let galley = painter.layout(shape.name.clone(), f.clone(), tc, (r.width() - 16.0 * z).max(10.0));
                painter.galley(Pos2::new(r.left() + 6.0 * z, r.top() + 6.0 * z), galley, tc);
            }
        }
        Constraint => {
            if look.icon {
                text_at(painter, &Look { icon: false, ..*look }, r.center(), Align2::CENTER_CENTER, "{ }", FontId::proportional(r.height() * 0.8), tc);
            } else {
                let t = format!("{{{}}}", shape.name);
                wrapped_center(painter, look, r, &t, f.clone(), tc);
            }
        }
        Collaboration => {
            let pts = ellipse_points(r.center(), r.width() / 2.0, r.height() / 2.0, 48);
            painter.add(epaint::Shape::convex_polygon(pts.clone(), fill, Stroke::NONE));
            let mut closed = pts;
            closed.push(closed[0]);
            dashed(painter, &closed, stroke, z);
            wrapped_center(painter, look, r, &shape.name, f.clone(), tc);
        }
        Component => {
            // a tall component usually holds others: a lighter shade keeps them apart
            let fill = if r.height() > 100.0 * z && shape.fill.is_none() { fill.lerp_to_gamma(look.background(), 0.55) } else { fill };
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            // component icon in the top right corner (can be hidden per shape)
            if !shape.hide_icon {
                let iw = 14.0 * z;
                let ih = 16.0 * z;
                let ir = Rect::from_min_size(Pos2::new(r.right() - iw - 8.0 * z, r.top() + 6.0 * z), Vec2::new(iw, ih));
                painter.rect(ir, 0.0, fill, Stroke::new(stroke.width * 0.8, line), StrokeKind::Middle);
                for k in 0..2 {
                    let ty = ir.top() + ih * (0.22 + 0.4 * k as f32);
                    let tr = Rect::from_min_size(Pos2::new(ir.left() - 4.0 * z, ty), Vec2::new(8.0 * z, 4.0 * z));
                    painter.rect(tr, 0.0, fill, Stroke::new(stroke.width * 0.8, line), StrokeKind::Middle);
                }
            }
            draw_tags(painter, look, &tags, r.left(), r.right(), r.bottom(), tag_h, lh, z, &f, tc, stroke);
            // a component holding other components shows its name at the top
            let tall = r.height() - tag_h > 100.0 * z;
            let kws = keywords(shape, opts);
            let mut y = if tall { r.top() + 8.0 * z } else { r.center().y - tag_h / 2.0 - lh / 2.0 };
            if !tall {
                // keywords and name together, centred
                y -= kws.len() as f32 * lh * 0.45;
            }
            let y = draw_keywords(painter, look, &kws, r.center().x, y, lh, &fk, tc);
            text_at(painter, look, Pos2::new(r.center().x, y), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
        }
        ProvidedInterface => {
            // the "ball" of a provided interface
            let rad = r.width().min(r.height()) / 2.0;
            painter.circle(r.center(), rad, fill, stroke);
            name_below(painter);
        }
        RequiredInterface => {
            // the "socket" of a required interface: a half circle open toward `orient`
            let rad = r.width().min(r.height()) / 2.0;
            let open = match shape.orient % 4 {
                0 => 0.0,
                1 => PI / 2.0,
                2 => PI,
                _ => -PI / 2.0,
            };
            let pts: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = open + PI / 2.0 + PI * i as f32 / 24.0;
                    Pos2::new(r.center().x + rad * a.cos(), r.center().y + rad * a.sin())
                })
                .collect();
            painter.add(epaint::Shape::line(pts, Stroke::new(stroke.width * 1.3, line)));
            name_below(painter);
        }
        Port => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            name_below(painter);
        }
        Node | Device | ExecutionEnvironment => {
            let d = (12.0 * z).min(r.width() / 4.0).min(r.height() / 4.0);
            let front = Rect::from_min_max(Pos2::new(r.left(), r.top() + d), Pos2::new(r.right() - d, r.bottom()));
            let top = vec![front.left_top(), Pos2::new(front.left() + d, r.top()), Pos2::new(r.right(), r.top()), front.right_top()];
            let side = vec![front.right_top(), Pos2::new(r.right(), r.top()), Pos2::new(r.right(), r.bottom() - d), front.right_bottom()];
            let shade = |c: Color32, k: f32| Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8);
            painter.add(epaint::Shape::convex_polygon(top, shade(fill, 0.93), stroke));
            painter.add(epaint::Shape::convex_polygon(side, shade(fill, 0.85), stroke));
            painter.rect(front, 0.0, fill, stroke, StrokeKind::Middle);
            draw_tags(painter, look, &tags, front.left(), front.right(), front.bottom(), tag_h, lh, z, &f, tc, stroke);
            let y = draw_keywords(painter, look, &keywords(shape, opts), front.center().x, front.top() + 6.0 * z, lh, &fk, tc);
            text_at(painter, look, Pos2::new(front.center().x, y), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
        }
        Artifact | DeploymentSpecification => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            let iw = 12.0 * z;
            let ih = 15.0 * z;
            let o = Pos2::new(r.right() - iw - 8.0 * z, r.top() + 6.0 * z);
            let fold = 4.0 * z;
            painter.add(epaint::Shape::closed_line(
                vec![o, Pos2::new(o.x + iw - fold, o.y), Pos2::new(o.x + iw, o.y + fold), Pos2::new(o.x + iw, o.y + ih), Pos2::new(o.x, o.y + ih)],
                Stroke::new(stroke.width * 0.8, line),
            ));
            draw_tags(painter, look, &tags, r.left(), r.right(), r.bottom(), tag_h, lh, z, &f, tc, stroke);
            let kws = keywords(shape, opts);
            let y = r.center().y - tag_h / 2.0 - lh / 2.0 - kws.len() as f32 * lh * 0.45;
            let y = draw_keywords(painter, look, &kws, r.center().x, y, lh, &fk, tc);
            text_at(painter, look, Pos2::new(r.center().x, y), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
        }
        Actor => {
            stick_figure(painter, r, stroke);
            name_below(painter);
        }
        k @ (Router | Switch | Hub | Server | Firewall | WebFirewall | Ids | LoadBalancer | Pc | Laptop | Phone | Tablet | Printer | AccessPoint | IpCamera | Storage | Database | Person) => {
            draw_device(painter, k, r, fill, stroke, z);
            if !look.icon {
                name_below(painter);
            }
        }
        Cloud => {
            draw_cloud(painter, r, fill, stroke);
            if !look.icon {
                let c = Pos2::new(r.center().x, r.top() + r.height() * 0.62);
                text_at(painter, look, c, Align2::CENTER_CENTER, &shape.name, f.clone(), tc);
            }
        }
        TimeAxis => draw_time_axis(painter, look, shape, r, z, stroke.width, line, f.clone(), tc),
        TimeEvent => {
            let col = event_color(shape, look);
            if look.icon {
                // a flag on a pole
                let x = r.left() + r.width() * 0.3;
                painter.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], Stroke::new(1.3_f32, col));
                let h = r.height() * 0.45;
                painter.add(epaint::Shape::convex_polygon(vec![Pos2::new(x, r.top()), Pos2::new(x + r.width() * 0.45, r.top() + h), Pos2::new(x, r.top() + h)], col, Stroke::NONE));
            } else {
                if shape.fill.is_some() {
                    painter.rect_filled(r, 4.0 * z, fill);
                }
                if shape.timeline().style == crate::model::MARK_FLAG {
                    // beside the flag at its left edge
                    text_at(painter, look, Pos2::new(r.left() + 13.0 * z, r.center().y), Align2::LEFT_CENTER, &shape.name, f.clone(), col);
                } else {
                    centered_lines(painter, look, r, &shape.name, f.clone(), col);
                }
            }
        }
        TimeMilestone => {
            let pts = ellipse_points(r.center(), r.width() / 2.0, r.height() / 2.0, 64);
            painter.add(epaint::Shape::convex_polygon(pts, fill, Stroke::NONE));
            // white on a dark circle, dark on a light one
            let lum = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
            let col = if lum > 165.0 { Color32::from_rgb(40, 40, 48) } else { Color32::WHITE };
            centered_lines(painter, look, r, &shape.name, f.clone(), col);
        }
        CentralTopic | Topic => {
            // the central topic: a thicker outline and a larger name; either kind may take any of
            // the outlines (capsule, rounded box, a line under the name), colour and line
            let central = shape.kind == CentralTopic;
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(line);
            let border = Stroke::new(if central { stroke.width * 1.8 } else { stroke.width }, col);
            let style = shape.border_style.unwrap_or(crate::model::BORDER_SOLID);
            match shape.topic_look() {
                crate::model::TOPIC_UNDERLINE => {
                    // no box: only the colour the user picked behind the name, and the line under it
                    if shape.fill.is_some() {
                        painter.rect_filled(r, 0.0, fill);
                    }
                    topic_outline(painter, &[r.left_bottom(), r.right_bottom()], border, style, z);
                }
                sh => {
                    let rad = if sh == crate::model::TOPIC_CAPSULE { r.height() / 2.0 } else { 8.0 * z }.min(r.height() / 2.0);
                    if style == crate::model::BORDER_SOLID {
                        painter.rect(r, rad.min(255.0), fill, border, StrokeKind::Middle);
                    } else {
                        painter.rect_filled(r, rad.min(255.0), fill);
                        topic_outline(painter, &rounded_rect_points(r, rad), border, style, z);
                    }
                }
            }
            let (tr, tf) = if central { (r.shrink2(Vec2::new(r.height().min(64.0 * z) * 0.3, 0.0)), font(look, cam, 1.2)) } else { (r, f.clone()) };
            let tr = topic_markers(painter, look, tr, shape, &tf);
            centered_lines(painter, look, tr, &shape.name, tf, tc);
        }
        RelRounded | RelBox | RelCircle => {
            // a node: its outline (solid, dashed or none, in its colour), filled with its picture
            // (its name then below it) or its colour (its name inside)
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(line);
            let style = shape.border_style.unwrap_or(crate::model::BORDER_SOLID);
            let mut pts = rel_outline(shape.kind, r, z);
            match shape.image.as_deref().and_then(|d| picture_texture(painter.ctx(), d)) {
                Some(t) => picture_in(painter, &pts, r, &t),
                None => {
                    painter.add(epaint::Shape::convex_polygon(pts.clone(), fill, Stroke::NONE));
                }
            }
            pts.push(pts[0]);
            topic_outline(painter, &pts, Stroke::new(stroke.width, col), style, z);
            if shape.image.is_some() {
                if !look.icon {
                    name_below(painter);
                }
            } else {
                let inner = if shape.kind == RelCircle { r.shrink2(r.size() * 0.1) } else { r };
                centered_lines(painter, look, inner, &shape.name, f.clone(), tc);
            }
        }
        RoadmapBoard => {
            // a roadmap's board: time columns with their labels along the top, lanes divided
            // by thick lines, each lane named in a box in the right-hand column
            painter.rect_filled(r, 0.0, fill);
            let to_rect = |(x, y, w, h): (f32, f32, f32, f32)| Rect::from_two_pos(cam.pt(x, y), cam.pt(x + w, y + h));
            let grey = if look.dark { Color32::from_gray(95) } else { Color32::from_gray(185) };
            let thin = Stroke::new((1.0 * z).clamp(0.5, 1.5), grey);
            let cols = shape.roadmap_columns();
            let n = cols.len().max(1);
            let cw = shape.roadmap_time_width() * z / n as f32;
            for i in 1..=n {
                let x = r.left() + cw * i as f32;
                painter.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], thin);
            }
            if !look.icon {
                for (i, c) in cols.iter().enumerate() {
                    text_at(painter, look, Pos2::new(r.left() + cw * (i as f32 + 0.5), r.top() + 3.0 * z), Align2::CENTER_TOP, c, fk.clone(), tc);
                }
            }
            let thick = Stroke::new((3.5 * z).max(1.5), line);
            let box_fill = if look.dark { Color32::from_rgb(52, 82, 120) } else { Color32::from_rgb(157, 195, 230) };
            for (i, (p, (at, _))) in shape.lane_partitions().iter().zip(shape.partition_spans()).enumerate() {
                if i > 0 {
                    let y = r.top() + at * z;
                    painter.line_segment([Pos2::new(r.left(), y), Pos2::new(r.right(), y)], thick);
                }
                if let Some(h) = shape.partition_header(i) {
                    let hr = to_rect(h);
                    painter.rect(hr, 0.0, box_fill, stroke, StrokeKind::Middle);
                    let k = |c: Color32| if (c.r() as u32 * 3 + c.g() as u32 * 6 + c.b() as u32) / 10 > 140 { Color32::BLACK } else { Color32::WHITE };
                    centered_lines(painter, look, hr, &p.name, f.clone(), k(box_fill));
                }
            }
            painter.rect_stroke(r, 0.0, stroke, StrokeKind::Middle);
        }
        RoadmapItem => {
            // a work item: a rounded bar with a dark border, its fill its status
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(if look.dark { line } else { Color32::BLACK });
            let rad = (5.0 * z).min(r.height() / 2.0).min(r.width() / 2.0);
            painter.rect(r, rad, fill, Stroke::new(stroke.width, col), StrokeKind::Middle);
            centered_lines(painter, look, r, &shape.name, f.clone(), road_text(fill));
        }
        RoadmapGroup => {
            // a group of items set aside: a rounded area with its title at the top
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(Color32::from_gray(150));
            let style = shape.border_style.unwrap_or(crate::model::BORDER_SOLID);
            let rad = 8.0 * z;
            painter.rect_filled(r, rad.min(r.height() / 2.0).min(r.width() / 2.0), fill);
            topic_outline(painter, &rounded_rect_points(r, rad), Stroke::new(stroke.width, col), style, z);
            if !look.icon {
                text_at(painter, look, Pos2::new(r.center().x, r.top() + 6.0 * z), Align2::CENTER_TOP, &shape.name, f.clone(), road_text(fill));
            }
        }
        RoadmapLegend => {
            // the statuses' key: a chip per status, two to a row
            painter.rect(r, 4.0 * z, fill, Stroke::new(stroke.width, Color32::from_gray(170)), StrokeKind::Middle);
            let pad = 6.0 * z;
            let inner = r.shrink(pad);
            let entries = crate::model::legend_entries(shape);
            let rows = entries.len().div_ceil(2) as f32;
            let (cw, ch) = (inner.width() / 2.0, inner.height() / rows);
            for (i, (t, c)) in entries.iter().enumerate() {
                let cell = Rect::from_min_size(inner.min + Vec2::new((i % 2) as f32 * cw, (i / 2) as f32 * ch), Vec2::new(cw, ch)).shrink(3.0 * z);
                let cf = Color32::from_rgb(c[0], c[1], c[2]);
                let rad = (4.0 * z).min(cell.height() / 2.0);
                painter.rect(cell, rad, cf, Stroke::new(stroke.width, if look.dark { line } else { Color32::BLACK }), StrokeKind::Middle);
                centered_lines(painter, look, cell, t, fk.clone(), road_text(cf));
            }
        }
        RelGroup => {
            // a group: a rounded area, its label on a darker badge in its top-left corner
            let col = shape.border_color.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or(line);
            let style = shape.border_style.unwrap_or(crate::model::BORDER_SOLID);
            let rad = 10.0 * z;
            painter.rect_filled(r, rad.min(r.height() / 2.0).min(r.width() / 2.0), fill);
            topic_outline(painter, &rounded_rect_points(r, rad), Stroke::new(stroke.width, col), style, z);
            if !look.icon && !shape.name.is_empty() {
                let g = painter.layout_no_wrap(shape.name.clone(), f.clone(), tc);
                let badge = Rect::from_min_size(r.min + Vec2::splat(6.0 * z), g.size() + Vec2::new(14.0 * z, 6.0 * z)).intersect(r);
                let k = |v: u8| (v as f32 * 0.88) as u8;
                painter.rect_filled(badge, 4.0 * z, Color32::from_rgb(k(fill.r()), k(fill.g()), k(fill.b())));
                painter.galley(Pos2::new(badge.left() + 7.0 * z, badge.top() + 3.0 * z), g, tc);
            }
        }
        NetworkZone => {
            let rad = 8.0 * z;
            painter.rect_filled(r, rad, fill);
            let pts = rounded_rect_points(r, rad);
            dashed(painter, &pts, Stroke::new(stroke.width, line), z);
            text_at(painter, look, Pos2::new(r.left() + 8.0 * z, r.top() + 5.0 * z), Align2::LEFT_TOP, &shape.name, f.clone(), tc);
        }
        UseCase => {
            let pts = ellipse_points(r.center(), r.width() / 2.0, r.height() / 2.0, 64);
            painter.add(epaint::Shape::convex_polygon(pts, fill, stroke));
            wrapped_center(painter, look, r.shrink2(Vec2::new(r.width() * 0.1, 0.0)), &shape.name, f.clone(), tc);
        }
        System => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            text_at(painter, look, Pos2::new(r.center().x, r.top() + 6.0 * z), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
        }
        Lifeline | ActorLifeline => {
            let head_h = if shape.kind == Lifeline { 40.0 * z } else { 70.0 * z };
            let head = Rect::from_min_size(r.min, Vec2::new(r.width(), head_h.min(r.height())));
            let cx = r.center().x;
            dashed(painter, &[Pos2::new(cx, head.bottom()), Pos2::new(cx, r.bottom())], Stroke::new(stroke.width, line), z);
            if shape.kind == Lifeline {
                painter.rect(head, 0.0, fill, stroke, StrokeKind::Middle);
                let lr = text_at(painter, look, head.center(), Align2::CENTER_CENTER, &shape.name, f.clone(), tc);
                let _ = lr;
            } else {
                let fig = Rect::from_center_size(Pos2::new(cx, head.top() + 24.0 * z), Vec2::new(26.0 * z, 46.0 * z));
                stick_figure(painter, fig, stroke);
                text_at(painter, look, Pos2::new(cx, fig.bottom() + 2.0 * z), Align2::CENTER_TOP, &shape.name, f.clone(), tc);
            }
        }
        AltFragment | LoopFragment => {
            painter.rect(r, 0.0, Color32::TRANSPARENT, stroke, StrokeKind::Middle);
            let label = if shape.kind == AltFragment { "alt" } else { "loop" };
            let tw = 40.0 * z;
            let th = 18.0 * z;
            let tab = vec![
                r.left_top(),
                Pos2::new(r.left() + tw, r.top()),
                Pos2::new(r.left() + tw, r.top() + th * 0.6),
                Pos2::new(r.left() + tw - th * 0.4, r.top() + th),
                Pos2::new(r.left(), r.top() + th),
            ];
            painter.add(epaint::Shape::convex_polygon(tab, fill, stroke));
            text_at(painter, look, Pos2::new(r.left() + 5.0 * z, r.top() + th / 2.0), Align2::LEFT_CENTER, label, font(look, cam, 0.95), tc);
            if !shape.name.is_empty() {
                text_at(painter, look, Pos2::new(r.left() + 8.0 * z, r.top() + th + 4.0 * z), Align2::LEFT_TOP, &format!("[{}]", shape.name), f.clone(), tc);
            }
            if shape.kind == AltFragment {
                // the sections, each with its guard under its line
                for dv in shape.alt_dividers() {
                    let my = r.top() + dv.y.clamp(crate::model::ALT_HEAD.min(shape.h), shape.h.max(0.0)) * z;
                    dashed(painter, &[Pos2::new(r.left(), my), Pos2::new(r.right(), my)], stroke, z);
                    if !dv.guard.trim().is_empty() {
                        text_at(painter, look, Pos2::new(r.left() + 8.0 * z, my + 4.0 * z), Align2::LEFT_TOP, &format!("[{}]", dv.guard.trim()), f.clone(), tc);
                    }
                }
            }
        }
        Initial => {
            painter.circle_filled(r.center(), r.width().min(r.height()) / 2.0, look.solid());
            name_below(painter);
        }
        Final | ActivityFinal => {
            let rad = r.width().min(r.height()) / 2.0;
            painter.circle(r.center(), rad, look.background(), Stroke::new(stroke.width, look.solid()));
            painter.circle_filled(r.center(), rad * 0.6, look.solid());
            name_below(painter);
        }
        FlowFinal | ExitPoint => {
            let rad = r.width().min(r.height()) / 2.0;
            painter.circle(r.center(), rad, look.background(), Stroke::new(stroke.width, look.solid()));
            let d = rad * 0.7071;
            let c = r.center();
            painter.line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], Stroke::new(stroke.width, look.solid()));
            painter.line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], Stroke::new(stroke.width, look.solid()));
            name_below(painter);
        }
        EntryPoint => {
            let rad = r.width().min(r.height()) / 2.0;
            painter.circle(r.center(), rad, look.background(), Stroke::new(stroke.width, look.solid()));
            name_below(painter);
        }
        Terminate => {
            let c = r.center();
            let d = r.width().min(r.height()) / 2.0;
            let st = Stroke::new(stroke.width * 1.4, look.solid());
            painter.line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], st);
            painter.line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], st);
            name_below(painter);
        }
        Choice | Decision | Merge => {
            let c = r.center();
            let pts = vec![Pos2::new(c.x, r.top()), Pos2::new(r.right(), c.y), Pos2::new(c.x, r.bottom()), Pos2::new(r.left(), c.y)];
            painter.add(epaint::Shape::convex_polygon(pts, look.background(), stroke));
            if !shape.name.is_empty() {
                text_at(painter, look, Pos2::new(r.right() + 4.0 * z, r.top()), Align2::LEFT_BOTTOM, &shape.name, f.clone(), tc);
            }
        }
        Junction => {
            painter.circle_filled(r.center(), r.width().min(r.height()) / 2.0, look.solid());
            name_below(painter);
        }
        Fork | Join => {
            painter.rect_filled(r, 1.0, look.solid());
            if !shape.name.is_empty() {
                text_at(painter, look, Pos2::new(r.right() + 4.0 * z, r.center().y), Align2::LEFT_CENTER, &shape.name, f.clone(), tc);
            }
        }
        ShallowHistory | DeepHistory => {
            let rad = r.width().min(r.height()) / 2.0;
            painter.circle(r.center(), rad, look.background(), Stroke::new(stroke.width, look.solid()));
            let t = if shape.kind == ShallowHistory { "H" } else { "H*" };
            text_at(painter, &Look { icon: false, ..*look }, r.center(), Align2::CENTER_CENTER, t, FontId::proportional(rad * 1.1), look.solid());
        }
        Action => {
            painter.rect(r, (12.0 * z).min(r.height() / 2.0), fill, stroke, StrokeKind::Middle);
            wrapped_center(painter, look, r, &shape.name, f.clone(), tc);
        }
        ObjectNode => {
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            wrapped_center(painter, look, r, &shape.name, f.clone(), tc);
        }
        SendSignal => {
            let p = (14.0 * z).min(r.width() / 3.0);
            let pts = vec![r.left_top(), Pos2::new(r.right() - p, r.top()), Pos2::new(r.right(), r.center().y), Pos2::new(r.right() - p, r.bottom()), r.left_bottom()];
            painter.add(epaint::Shape::convex_polygon(pts, fill, stroke));
            wrapped_center(painter, look, Rect::from_min_max(r.min, Pos2::new(r.right() - p, r.bottom())), &shape.name, f.clone(), tc);
        }
        AcceptEvent => {
            let p = (14.0 * z).min(r.width() / 3.0);
            let body = Rect::from_min_max(Pos2::new(r.left() + p, r.top()), r.max);
            painter.rect_filled(body, 0.0, fill);
            painter.add(epaint::Shape::convex_polygon(vec![r.left_top(), body.left_top(), body.left_bottom(), r.left_bottom()], Color32::TRANSPARENT, Stroke::NONE));
            painter.add(epaint::Shape::convex_polygon(vec![r.left_top(), body.left_top(), Pos2::new(r.left() + p, r.center().y)], fill, Stroke::NONE));
            painter.add(epaint::Shape::convex_polygon(vec![Pos2::new(r.left() + p, r.center().y), body.left_bottom(), r.left_bottom()], fill, Stroke::NONE));
            painter.add(epaint::Shape::closed_line(
                vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), Pos2::new(r.left() + p, r.center().y)],
                stroke,
            ));
            wrapped_center(painter, look, body, &shape.name, f.clone(), tc);
        }
        AcceptTimeEvent => {
            let pts = vec![r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()];
            painter.add(epaint::Shape::convex_polygon(vec![pts[0], pts[1], r.center()], fill, Stroke::NONE));
            painter.add(epaint::Shape::convex_polygon(vec![r.center(), pts[3], pts[2]], fill, Stroke::NONE));
            painter.add(epaint::Shape::closed_line(pts, stroke));
            name_below(painter);
        }
        VerticalSwimlane | HorizontalSwimlane => {
            // one swimlane: an optional header with its name, then its partitions side by side,
            // each with a header naming it and a line between neighbours
            let vertical = shape.kind == VerticalSwimlane;
            painter.rect(r, 0.0, fill, stroke, StrokeKind::Middle);
            let to_rect = |(x, y, w, h): (f32, f32, f32, f32)| Rect::from_two_pos(cam.pt(x, y), cam.pt(x + w, y + h));
            let label = |hr: Rect, text: &str| {
                if text.is_empty() || look.icon {
                    return;
                }
                if vertical {
                    text_at(painter, look, hr.center(), Align2::CENTER_CENTER, text, f.clone(), tc);
                } else {
                    let galley = painter.layout_no_wrap(text.to_string(), f.clone(), tc);
                    let sz = galley.size();
                    let pos = Pos2::new(hr.center().x - sz.y / 2.0, hr.center().y + sz.x / 2.0);
                    painter.add(epaint::TextShape::new(pos, galley, tc).with_angle(-PI / 2.0));
                }
            };
            if let Some(t) = shape.lane_title_rect() {
                let hr = to_rect(t);
                painter.rect(hr, 0.0, look.header_fill(), stroke, StrokeKind::Middle);
                label(hr, &shape.name);
            }
            let head0 = if shape.lane_titled() { crate::model::LANE_HEAD * z } else { 0.0 };
            for (i, (p, (at, _))) in shape.lane_partitions().iter().zip(shape.partition_spans()).enumerate() {
                if let Some(h) = shape.partition_header(i) {
                    let hr = to_rect(h);
                    painter.rect(hr, 0.0, look.header_fill(), stroke, StrokeKind::Middle);
                    label(hr, &p.name);
                }
                if i > 0 {
                    let a = at * z;
                    let seg = if vertical { [Pos2::new(r.left() + a, r.top() + head0), Pos2::new(r.left() + a, r.bottom())] } else { [Pos2::new(r.left() + head0, r.top() + a), Pos2::new(r.right(), r.top() + a)] };
                    painter.line_segment(seg, stroke);
                }
            }
        }
    }
}

/// Selection outline and resize handles.
pub fn draw_selection(painter: &Painter, cam: &Cam, shape: &Shape, look: &Look) {
    let r = cam.rect(shape).expand(3.0);
    let st = Stroke::new(1.0_f32, look.accent());
    dashed(painter, &[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()], st, 0.7);
    if !shape.kind.fixed_size() {
        for (_, c) in handle_points(cam, shape) {
            let hr = Rect::from_center_size(c, Vec2::splat(7.0));
            painter.rect(hr, 0.0, Color32::WHITE, Stroke::new(1.0_f32, look.accent()), StrokeKind::Middle);
        }
    }
}

/// A side handle shows only when its side is at least this long on screen (so the handles of a
/// small shape don't crowd each other).
const SIDE_HANDLE_MIN: f32 = 20.0;

/// The resize handles and their screen positions: 0..=3 the corners (top-left, top-right,
/// bottom-right, bottom-left; width and height together), 4..=7 the middles of the sides (top
/// and bottom change only the height, right and left only the width).
pub fn handle_points(cam: &Cam, shape: &Shape) -> Vec<(usize, Pos2)> {
    let r = cam.rect(shape).expand(3.0);
    let mut v = vec![(0, r.left_top()), (1, r.right_top()), (2, r.right_bottom()), (3, r.left_bottom())];
    if r.width() >= SIDE_HANDLE_MIN {
        v.push((4, Pos2::new(r.center().x, r.top())));
        v.push((6, Pos2::new(r.center().x, r.bottom())));
    }
    if r.height() >= SIDE_HANDLE_MIN {
        v.push((5, Pos2::new(r.right(), r.center().y)));
        v.push((7, Pos2::new(r.left(), r.center().y)));
    }
    v
}

/// The resize handle under a screen point (the nearest within 7 points), if any.
pub fn handle_at(cam: &Cam, shape: &Shape, p: Pos2) -> Option<usize> {
    handle_points(cam, shape).into_iter().map(|(i, h)| (i, (p - h).length())).filter(|(_, d)| *d < 7.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

fn is_round(kind: ShapeKind) -> bool {
    use ShapeKind::*;
    matches!(kind, UseCase | Collaboration | RelCircle | ProvidedInterface | RequiredInterface | Initial | Final | ActivityFinal | FlowFinal | Junction | ShallowHistory | DeepHistory | EntryPoint | ExitPoint)
}

/// The point where a line from the shape's centre toward `to` leaves the shape.
pub fn boundary_point(s: &Shape, to: (f32, f32)) -> (f32, f32) {
    let (cx, cy) = s.center();
    let dx = to.0 - cx;
    let dy = to.1 - cy;
    if dx.abs() < 1e-3 && dy.abs() < 1e-3 {
        return (cx, cy);
    }
    let hw = s.w / 2.0;
    let hh = s.h / 2.0;
    if is_round(s.kind) {
        let a = dy.atan2(dx);
        return (cx + hw * a.cos(), cy + hh * a.sin());
    }
    if matches!(s.kind, ShapeKind::Choice | ShapeKind::Decision | ShapeKind::Merge) {
        let t = 1.0 / (dx.abs() / hw + dy.abs() / hh);
        return (cx + dx * t, cy + dy * t);
    }
    let tx = if dx.abs() > 1e-6 { hw / dx.abs() } else { f32::INFINITY };
    let ty = if dy.abs() > 1e-6 { hh / dy.abs() } else { f32::INFINITY };
    let t = tx.min(ty);
    (cx + dx * t, cy + dy * t)
}

/// Connector styles, with the original's codes (vpplatform.jar v.bjl.u, v.dxx.q.a).
pub const STYLE_RECTILINEAR: u8 = 0;
pub const STYLE_OBLIQUE: u8 = 1;
pub const STYLE_CURVE: u8 = 2;
pub const STYLE_FOLLOW_DIAGRAM: u8 = 3;
pub const STYLE_ROUND_OBLIQUE: u8 = 4;
pub const STYLE_ROUND_RECTILINEAR: u8 = 5;
/// Mind map branches only (set on the topic they leave, see `mindlayout::BRANCH_STYLES`): a
/// short stem out of the parent, then a quarter curve that leaves across and arrives level.
pub const STYLE_ARC: u8 = 6;
/// Mind map branches only: a stem, a slanted run to the child's height, then level into it.
pub const STYLE_BENT: u8 = 7;
/// Mind map branches only: `STYLE_BENT` with its corners rounded.
pub const STYLE_ROUND_BENT: u8 = 8;

/// Names in the original's order: the per-line list starts with "Follow diagram" (v.bjl.u.e).
pub const LINE_STYLES: [(u8, &str); 6] = [
    (STYLE_FOLLOW_DIAGRAM, "Follow diagram"),
    (STYLE_RECTILINEAR, "Rectilinear"),
    (STYLE_OBLIQUE, "Oblique"),
    (STYLE_CURVE, "Curve"),
    (STYLE_ROUND_RECTILINEAR, "Round rectilinear"),
    (STYLE_ROUND_OBLIQUE, "Round oblique"),
];

/// The style a connector is drawn with: its own, or the diagram default when "Follow diagram".
pub fn effective_style(c: &Connector, default_style: u8) -> u8 {
    if c.style == STYLE_FOLLOW_DIAGRAM {
        if default_style == STYLE_FOLLOW_DIAGRAM {
            STYLE_OBLIQUE
        } else {
            default_style
        }
    } else {
        c.style
    }
}

/// The connector's drawn path in diagram coordinates, routed with its style.
pub fn conn_path(dkind: DiagramKind, c: &Connector, from: &Shape, to: &Shape, default_style: u8) -> Vec<(f32, f32)> {
    let controls = conn_controls(dkind, c, from, to);
    if dkind == DiagramKind::Sequence && c.kind.is_message() {
        return controls;
    }
    if let Some(curve) = branch_curve(c, from, to) {
        return curve;
    }
    if let Some(path) = branch_shape(c, from, to) {
        return path;
    }
    let style = effective_style(c, default_style);
    let rect = matches!(style, STYLE_RECTILINEAR | STYLE_ROUND_RECTILINEAR);
    let mut path = if rect && from.id != to.id { rectilinear(c, from, to) } else { controls };
    path.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    match style {
        STYLE_CURVE => smooth(&path),
        STYLE_ROUND_OBLIQUE | STYLE_ROUND_RECTILINEAR => round_corners(&path, 10.0),
        _ => path,
    }
}

/// A mind map branch left on "Follow diagram" with no bend points or fixed ends: a smooth S
/// curve from the side of the parent topic facing the child to the near side of the child,
/// leaving and arriving level. None when the topics overlap side to side (a straight line then).
fn branch_curve(c: &Connector, from: &Shape, to: &Shape) -> Option<Vec<(f32, f32)>> {
    if c.kind != ConnKind::Branch || c.style != STYLE_FOLLOW_DIAGRAM || !c.points.is_empty() || from.id == to.id {
        return None;
    }
    if c.from_anchor == Some((0.5, 1.0)) && c.to_anchor == Some((0.5, 0.0)) {
        // downward (an org chart): leaving down from the parent's bottom, arriving down at the top
        let (sx, sy, ex, ey) = (from.center().0, from.y + from.h, to.center().0, to.y);
        if ey - sy < 4.0 {
            return None;
        }
        let k = (ey - sy) * 0.5;
        let n = 20;
        return Some(
            (0..=n)
                .map(|i| {
                    let t = i as f32 / n as f32;
                    let u = 1.0 - t;
                    let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    (b0 * sx + b1 * sx + b2 * ex + b3 * ex, b0 * sy + b1 * (sy + k) + b2 * (ey - k) + b3 * ey)
                })
                .collect(),
        );
    }
    if c.from_anchor.is_some() || c.to_anchor.is_some() {
        return None;
    }
    let right = to.center().0 >= from.center().0;
    let (sx, ex) = if right { (from.x + from.w, to.x) } else { (from.x, to.x + to.w) };
    if (ex - sx) * if right { 1.0 } else { -1.0 } < 4.0 {
        return None;
    }
    // a topic drawn as a line under its name is met at that line
    let level = |s: &Shape| if s.underlined() { s.y + s.h } else { s.center().1 };
    let (sy, ey) = (level(from), level(to));
    let k = (ex - sx) * 0.5;
    let n = 20;
    Some(
        (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let u = 1.0 - t;
                let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                (b0 * sx + b1 * (sx + k) + b2 * (ex - k) + b3 * ex, b0 * sy + b1 * sy + b2 * ey + b3 * ey)
            })
            .collect(),
    )
}

/// A mind map branch in one of the branch-only styles (arc, bent, round bent), between the ends
/// the layout fixed (the parent's side facing the child, the child's near side). Each starts with
/// a stem half way to the child (where its siblings' branches part), so the branches of one topic
/// share it. None for other lines, or when the ends are too close along the way the tree grows.
fn branch_shape(c: &Connector, from: &Shape, to: &Shape) -> Option<Vec<(f32, f32)>> {
    if c.kind != ConnKind::Branch || !matches!(c.style, STYLE_ARC | STYLE_BENT | STYLE_ROUND_BENT) || !c.points.is_empty() || from.id == to.id {
        return None;
    }
    let (fa, ta) = (c.from_anchor?, c.to_anchor?);
    let (s, e) = (anchor_point(from, fa), anchor_point(to, ta));
    // work along the way the tree grows (u) and across it (v)
    let down = fa.1 >= 0.999 && (fa.0 - 0.5).abs() < 0.01;
    let (du, dv) = if down { (e.1 - s.1, e.0 - s.0) } else { (e.0 - s.0, e.1 - s.1) };
    if du.abs() < 4.0 {
        return None;
    }
    let back = |(u, v): (f32, f32)| if down { (s.0 + v, s.1 + u) } else { (s.0 + u, s.1 + v) };
    let m = du * 0.5;
    let local: Vec<(f32, f32)> = match c.style {
        STYLE_ARC => {
            let n = 16;
            std::iter::once((0.0, 0.0))
                .chain((0..=n).map(|i| {
                    let t = i as f32 / n as f32;
                    let w = 1.0 - t;
                    // quadratic: from the stem's end, bending through (m, dv), arriving level
                    (w * w * m + 2.0 * w * t * m + t * t * du, 2.0 * w * t * dv + t * t * dv)
                }))
                .collect()
        }
        _ => vec![(0.0, 0.0), (m, 0.0), (m + (du - m) * 0.5, dv), (du, dv)],
    };
    let mut path: Vec<(f32, f32)> = local.into_iter().map(back).collect();
    path.dedup_by(|a, b| (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
    Some(if c.style == STYLE_ROUND_BENT { round_corners(&path, 10.0) } else { path })
}

/// Right-angle routing: through the bend points with horizontal/vertical runs only.
fn rectilinear(c: &Connector, from: &Shape, to: &Shape) -> Vec<(f32, f32)> {
    let fa = c.from_anchor.map(|f| anchor_point(from, f));
    let ta = c.to_anchor.map(|f| anchor_point(to, f));
    let (ac, bc) = (fa.unwrap_or(from.center()), ta.unwrap_or(to.center()));
    let mut out: Vec<(f32, f32)> = vec![ac];
    if c.points.is_empty() {
        // a Z (or straight) route through the middle; an end fixed on a left/right edge
        // leaves sideways, one on a top/bottom edge leaves up or down
        let sideways = match c.from_anchor {
            Some(f) => f.0 <= 0.001 || f.0 >= 0.999,
            None => (bc.0 - ac.0).abs() >= (bc.1 - ac.1).abs(),
        };
        if sideways {
            let mx = (ac.0 + bc.0) / 2.0;
            out.push((mx, ac.1));
            out.push((mx, bc.1));
        } else {
            let my = (ac.1 + bc.1) / 2.0;
            out.push((ac.0, my));
            out.push((bc.0, my));
        }
        out.push(bc);
    } else {
        let mut targets = c.points.clone();
        targets.push(bc);
        for q in targets {
            let p = *out.last().unwrap();
            if (p.0 - q.0).abs() > 0.01 && (p.1 - q.1).abs() > 0.01 {
                out.push((q.0, p.1));
            }
            out.push(q);
        }
    }
    // clip the free ends to the shapes' outlines
    let n = out.len();
    if fa.is_none() {
        out[0] = boundary_point(from, out[1]);
    }
    if ta.is_none() {
        out[n - 1] = boundary_point(to, out[n - 2]);
    }
    out
}

/// The point on a shape's outline an anchor (fractions of width and height) stands for.
pub fn anchor_point(s: &Shape, f: (f32, f32)) -> (f32, f32) {
    let p = (s.x + f.0 * s.w, s.y + f.1 * s.h);
    if is_round(s.kind) || matches!(s.kind, ShapeKind::Choice | ShapeKind::Decision | ShapeKind::Merge) {
        boundary_point(s, p)
    } else {
        p
    }
}

/// The anchor (fractions) of the point on a shape's outline nearest to `p`.
pub fn nearest_anchor(s: &Shape, p: (f32, f32)) -> (f32, f32) {
    let frac = |q: (f32, f32)| (((q.0 - s.x) / s.w.max(1.0)).clamp(0.0, 1.0), ((q.1 - s.y) / s.h.max(1.0)).clamp(0.0, 1.0));
    if is_round(s.kind) || matches!(s.kind, ShapeKind::Choice | ShapeKind::Decision | ShapeKind::Merge) {
        return frac(boundary_point(s, p));
    }
    let x = p.0.clamp(s.x, s.x + s.w);
    let y = p.1.clamp(s.y, s.y + s.h);
    let (dl, dr, dt, db) = ((x - s.x).abs(), (s.x + s.w - x).abs(), (y - s.y).abs(), (s.y + s.h - y).abs());
    let m = dl.min(dr).min(dt).min(db);
    if m == dl {
        (0.0, frac((x, y)).1)
    } else if m == dr {
        (1.0, frac((x, y)).1)
    } else if m == dt {
        (frac((x, y)).0, 0.0)
    } else {
        (frac((x, y)).0, 1.0)
    }
}

/// Lanes for lines between two side-by-side (or stacked) boxes: where the k-th of n lines
/// meets each box, so parallel lines stay apart. None when the boxes neither sit side by
/// side nor one above the other, or a box is not a plain box.
pub fn lane_anchors(a: &Shape, b: &Shape, k: usize, n: usize) -> Option<((f32, f32), (f32, f32))> {
    let boxy = |s: &Shape| s.kind.is_network_device() || !(is_round(s.kind) || s.kind.is_pseudo() || matches!(s.kind, ShapeKind::Choice | ShapeKind::Decision | ShapeKind::Merge));
    if !boxy(a) || !boxy(b) {
        return None;
    }
    let t = (k + 1) as f32 / (n + 1) as f32;
    if a.x + a.w <= b.x || b.x + b.w <= a.x {
        let (lo, hi) = (a.y.max(b.y), (a.y + a.h).min(b.y + b.h));
        if hi - lo < 8.0 {
            return None;
        }
        let y = lo + (hi - lo) * t;
        let a_left = a.x + a.w <= b.x;
        return Some(((if a_left { 1.0 } else { 0.0 }, (y - a.y) / a.h), (if a_left { 0.0 } else { 1.0 }, (y - b.y) / b.h)));
    }
    if a.y + a.h <= b.y || b.y + b.h <= a.y {
        let (lo, hi) = (a.x.max(b.x), (a.x + a.w).min(b.x + b.w));
        if hi - lo < 8.0 {
            return None;
        }
        let x = lo + (hi - lo) * t;
        let a_top = a.y + a.h <= b.y;
        return Some((((x - a.x) / a.w, if a_top { 1.0 } else { 0.0 }), ((x - b.x) / b.w, if a_top { 0.0 } else { 1.0 })));
    }
    None
}

/// A smooth curve through the points (Catmull-Rom, sampled).
fn smooth(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut out = vec![p[0]];
    for i in 0..p.len() - 1 {
        let p0 = if i == 0 { p[0] } else { p[i - 1] };
        let (p1, p2) = (p[i], p[i + 1]);
        let p3 = if i + 2 < p.len() { p[i + 2] } else { p[i + 1] };
        for s in 1..=12 {
            let t = s as f32 / 12.0;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3);
            out.push((f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1)));
        }
    }
    out
}

/// Replace each inner corner with a short rounded bend.
fn round_corners(p: &[(f32, f32)], radius: f32) -> Vec<(f32, f32)> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let mut out = vec![p[0]];
    for i in 1..p.len() - 1 {
        let (a, b, c) = (p[i - 1], p[i], p[i + 1]);
        let l1 = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let l2 = ((c.0 - b.0).powi(2) + (c.1 - b.1).powi(2)).sqrt();
        let r = radius.min(l1 / 2.0).min(l2 / 2.0);
        if r < 0.5 {
            out.push(b);
            continue;
        }
        let s = (b.0 + (a.0 - b.0) * r / l1, b.1 + (a.1 - b.1) * r / l1);
        let e = (b.0 + (c.0 - b.0) * r / l2, b.1 + (c.1 - b.1) * r / l2);
        out.push(s);
        for k in 1..6 {
            let t = k as f32 / 6.0;
            let u = 1.0 - t;
            out.push((u * u * s.0 + 2.0 * u * t * b.0 + t * t * e.0, u * u * s.1 + 2.0 * u * t * b.1 + t * t * e.1));
        }
        out.push(e);
    }
    out.push(p[p.len() - 1]);
    out
}

/// The connector's control path: end points and bend points, before routing.
pub fn conn_controls(dkind: DiagramKind, c: &Connector, from: &Shape, to: &Shape) -> Vec<(f32, f32)> {
    if dkind == DiagramKind::Sequence && c.kind.is_message() && from.kind.is_lifeline() && to.kind.is_lifeline() {
        let x1 = from.x + from.w / 2.0;
        let x2 = to.x + to.w / 2.0;
        let y = c.y;
        if from.id == to.id {
            return vec![(x1, y), (x1 + 40.0, y), (x1 + 40.0, y + 22.0), (x1, y + 22.0)];
        }
        if c.kind == ConnKind::CreateMessage {
            // ends at the head of the created lifeline
            let edge = if x2 > x1 { to.x } else { to.x + to.w };
            return vec![(x1, y), (edge, y)];
        }
        return vec![(x1, y), (x2, y)];
    }
    if !c.points.is_empty() {
        // a bent line: outline (or its fixed end) -> bend points -> outline
        let first = c.points[0];
        let last = c.points[c.points.len() - 1];
        let mut v = vec![c.from_anchor.map(|f| anchor_point(from, f)).unwrap_or_else(|| boundary_point(from, first))];
        v.extend(c.points.iter().copied());
        v.push(c.to_anchor.map(|f| anchor_point(to, f)).unwrap_or_else(|| boundary_point(to, last)));
        return v;
    }
    if from.id == to.id {
        let r = from.x + from.w;
        let t = from.y;
        let d = 28.0;
        return vec![(r - from.w * 0.25, t), (r - from.w * 0.25, t - d), (r + d, t - d), (r + d, t + from.h * 0.25), (r, t + from.h * 0.25)];
    }
    // fixed ends sit where they were put; a free end points at the other end
    let fa = c.from_anchor.map(|f| anchor_point(from, f));
    let ta = c.to_anchor.map(|f| anchor_point(to, f));
    let a = fa.unwrap_or_else(|| boundary_point(from, ta.unwrap_or(to.center())));
    let b = ta.unwrap_or_else(|| boundary_point(to, fa.unwrap_or(from.center())));
    vec![a, b]
}

fn arrow_end(painter: &Painter, tip: Pos2, dir: Vec2, end: End, stroke: Stroke, look: &Look, z: f32, notation: ErdNotation) {
    let d = dir.normalized();
    let n = Vec2::new(-d.y, d.x);
    let l = 12.0 * z.max(0.4);
    let w = 6.0 * z.max(0.4);
    match end {
        End::None => {}
        End::OpenArrow => {
            painter.line_segment([tip, tip - d * l + n * w], stroke);
            painter.line_segment([tip, tip - d * l - n * w], stroke);
        }
        End::Triangle => {
            let pts = vec![tip, tip - d * l * 1.2 + n * w * 1.2, tip - d * l * 1.2 - n * w * 1.2];
            painter.add(epaint::Shape::convex_polygon(pts, look.background(), stroke));
        }
        End::FilledArrow => {
            let pts = vec![tip, tip - d * l + n * w, tip - d * l - n * w];
            painter.add(epaint::Shape::convex_polygon(pts, stroke.color, stroke));
        }
        End::HollowDiamond | End::FilledDiamond => {
            let fill = if end == End::FilledDiamond { stroke.color } else { look.background() };
            let pts = vec![tip, tip - d * l + n * w, tip - d * l * 2.0, tip - d * l - n * w];
            painter.add(epaint::Shape::convex_polygon(pts, fill, stroke));
        }
        End::CircleCross => {
            let r = 6.0 * z.max(0.4);
            let c = tip - d * r;
            painter.circle(c, r, look.background(), stroke);
            painter.line_segment([c - d * r, c + d * r], stroke);
            painter.line_segment([c - n * r, c + n * r], stroke);
        }
        End::CrowOne | End::CrowMany => {
            if notation == ErdNotation::Multiplicity {
                let t = if end == End::CrowOne { "1" } else { "*" };
                if !look.icon {
                    painter.text(tip - d * 10.0 * z + n * 9.0 * z, Align2::CENTER_CENTER, t, FontId::proportional((look.text_size * z).max(1.0)), look.text());
                }
                return;
            }
            let bar1 = tip - d * l * 0.8;
            painter.line_segment([bar1 + n * w, bar1 - n * w], stroke);
            if end == End::CrowOne {
                let bar2 = tip - d * l * 1.3;
                painter.line_segment([bar2 + n * w, bar2 - n * w], stroke);
            } else {
                let base = tip - d * l * 0.8;
                painter.line_segment([base, tip + n * w * 1.2], stroke);
                painter.line_segment([base, tip - n * w * 1.2], stroke);
                painter.line_segment([base, tip], stroke);
            }
        }
    }
}

/// Draw a connector; `number` is the message number in sequence diagrams.
pub fn draw_connector(
    painter: &Painter,
    cam: &Cam,
    dkind: DiagramKind,
    c: &Connector,
    _from: &Shape,
    to: &Shape,
    look: &Look,
    opts: &ProjectOptions,
    number: Option<&str>,
    path_d: &[(f32, f32)],
    hops: &[(usize, f32)],
    selected: bool,
) -> [Option<Rect>; 3] {
    let path: Vec<Pos2> = path_d.iter().map(|(x, y)| cam.pt(*x, *y)).collect();
    if path.len() < 2 {
        return [None; 3];
    }
    let z = cam.zoom;
    // the user's colour and width, if set (a selected line shows in the accent colour)
    let own = c.line_color.map(|k| Color32::from_rgba_unmultiplied(k[0], k[1], k[2], k[3]));
    let color = if selected { look.accent() } else { own.unwrap_or_else(|| look.line()) };
    let base = c.line_width.map(|w| w.clamp(*crate::model::LINE_WIDTH_RANGE.start(), *crate::model::LINE_WIDTH_RANGE.end())).unwrap_or(crate::model::LINE_WIDTH);
    let k = base / crate::model::LINE_WIDTH;
    let stroke = Stroke::new((base * z).clamp(0.7 * k.min(1.0), 2.5 * k.max(1.0)) + if selected { 0.8 } else { 0.0 }, color);
    let mut style = c.kind.style();
    // the line to a provided-interface ball is a Realization drawn as a plain line
    // (PortProvidedInterfaceEdgeDrawEngine, vpplatform.jar v.dwx.b.a); the line to a
    // required-interface socket is a Usage drawn the same way (estimated)
    if (c.kind == ConnKind::Realization && to.kind == ShapeKind::ProvidedInterface) || (c.kind == ConnKind::Usage && to.kind == ShapeKind::RequiredInterface) {
        style = crate::model::ConnStyle { dashed: false, start: End::None, end: End::None, keyword: None };
    }
    // where this line crosses another, it jumps over it with a small arc
    let drawn = apply_hops(&path, hops, HOP_RADIUS * z.clamp(0.6, 2.0));
    if style.dashed {
        dashed(painter, &drawn, stroke, z);
    } else {
        painter.add(epaint::Shape::line(drawn, stroke));
    }
    let n = path.len();
    let end_dir = path[n - 1] - path[n - 2];
    let start_dir = path[0] - path[1];
    let solid = Stroke::new(stroke.width, color);
    // navigability arrows chosen by the user (association, aggregation, composition)
    let end_kind = if shows_arrow(c, true) && style.end == End::None { End::OpenArrow } else { style.end };
    let start_kind = if shows_arrow(c, false) && style.start == End::None { End::OpenArrow } else { style.start };
    arrow_end(painter, path[n - 1], end_dir, end_kind, solid, look, z, opts.erd_notation);
    arrow_end(painter, path[0], start_dir, start_kind, solid, look, z, opts.erd_notation);

    if look.icon {
        return [None; 3];
    }
    // labels, in the line's own font, colour and weight when set
    let lk = conn_look(c, look);
    let f = font_id(&lk, lk.text_size * 0.95 * z);
    let tc = c.text_color.map(|k| Color32::from_rgba_unmultiplied(k[0], k[1], k[2], k[3])).unwrap_or_else(|| look.text());
    let (mid, dir) = if n == 2 {
        (path[0] + (path[1] - path[0]) * 0.5, path[1] - path[0])
    } else {
        let k = n / 2;
        (path[k - 1] + (path[k] - path[k - 1]) * 0.5, path[k] - path[k - 1])
    };
    let mut label = String::new();
    if let Some(k) = style.keyword {
        label.push_str(&format!("«{k}»"));
    }
    let mut name = c.name.clone();
    if dkind == DiagramKind::Sequence && c.kind.is_message() {
        if let Some(num) = number {
            // every message is numbered, return messages too (no number when numbering is off
            // for the diagram or the project: seq::layout leaves it out)
            name = if c.name.is_empty() { num.to_string() } else { format!("{num}: {}", c.name) };
        }
    }
    if !name.is_empty() {
        if !label.is_empty() {
            label.push(' ');
        }
        label.push_str(&name);
    }
    let mut label_rect = None;
    if !label.is_empty() {
        let off = Vec2::new(c.label_offset.0, c.label_offset.1) * z;
        let horizontal = dir.x.abs() >= dir.y.abs();
        let r = if horizontal {
            painter.text(mid - Vec2::new(0.0, 3.0 * z) + off, Align2::CENTER_BOTTOM, &label, f.clone(), tc)
        } else {
            painter.text(mid + Vec2::new(6.0 * z, 0.0) + off, Align2::LEFT_CENTER, &label, f.clone(), tc)
        };
        // a name dragged far from its line keeps a faint leader to it
        if off.length() > 24.0 * z {
            let to = r.center() + (mid - r.center()).normalized() * (r.width().min(r.height()) * 0.5);
            dashed(painter, &[r.center(), mid], Stroke::new(0.6_f32, look.line().linear_multiply(0.45)), 0.5);
            let _ = to;
        }
        label_rect = Some(r.expand(2.0));
    }
    let mut ends = [None, None];
    if opts.show_multiplicity {
        // the source / target labels sit beside their end, or where they were dragged to
        let place = |painter: &Painter, at: Pos2, toward: Vec2, text: &str, off: (f32, f32)| -> Option<Rect> {
            if text.is_empty() {
                return None;
            }
            let d = toward.normalized();
            let nrm = Vec2::new(-d.y, d.x);
            let home = at + d * 16.0 * z + nrm * 10.0 * z;
            let off = Vec2::new(off.0, off.1) * z;
            let r = painter.text(home + off, Align2::CENTER_CENTER, text, f.clone(), tc);
            if off.length() > 24.0 * z {
                dashed(painter, &[r.center(), at], Stroke::new(0.6_f32, look.line().linear_multiply(0.45)), 0.5);
            }
            Some(r.expand(2.0))
        };
        ends[0] = place(painter, path[0], path[1] - path[0], &c.from_label, c.from_label_offset);
        ends[1] = place(painter, path[n - 1], path[n - 2] - path[n - 1], &c.to_label, c.to_label_offset);
    }
    [label_rect, ends[0], ends[1]]
}

/// Radius of the arc a line draws to jump over another line (screen px at 100%).
pub const HOP_RADIUS: f32 = 5.0;

/// Shapes whose name is drawn below them (and can be dragged).
pub fn has_name_below(k: ShapeKind) -> bool {
    use ShapeKind::*;
    matches!(
        k,
        Port | ProvidedInterface | RequiredInterface | Actor | Initial | Final | ActivityFinal | FlowFinal | ExitPoint | EntryPoint | Terminate | Junction | AcceptTimeEvent | Router | Switch | Hub | Server | Firewall | WebFirewall | Ids | LoadBalancer | Pc | Laptop | Phone | Tablet | Printer | AccessPoint | IpCamera | Storage | Database | Person
    )
}

/// The screen rectangle of a shape's name drawn below it, if it has one.
pub fn name_below_rect(painter: &Painter, cam: &Cam, shape: &Shape, look: &Look) -> Option<Rect> {
    if !(has_name_below(shape.kind) || shape.picture_below()) || shape.name.is_empty() {
        return None;
    }
    let look = shape_look(shape, look);
    let r = cam.rect(shape);
    let galley = painter.layout_no_wrap(shape.name.clone(), font(&look, cam, 1.0), Color32::WHITE);
    let off = Vec2::new(shape.label_offset.0, shape.label_offset.1) * cam.zoom;
    let top = Pos2::new(r.center().x, r.bottom() + 3.0 * cam.zoom) + off;
    Some(Rect::from_min_size(Pos2::new(top.x - galley.size().x / 2.0, top.y), galley.size()).expand(2.0))
}

/// The area a diagram covers (diagram units), with room for keywords above shapes, names and
/// labels below and beside them, bend points, and a 12-unit margin. None for an empty diagram.
pub fn diagram_bounds(d: &crate::model::Diagram) -> Option<(Pos2, Pos2)> {
    if d.shapes.is_empty() {
        return None;
    }
    let mut min = Pos2::new(f32::MAX, f32::MAX);
    let mut max = Pos2::new(f32::MIN, f32::MIN);
    let mut take = |x: f32, y: f32| {
        min.x = min.x.min(x);
        min.y = min.y.min(y);
        max.x = max.x.max(x);
        max.y = max.y.max(y);
    };
    for s in &d.shapes {
        take(s.x - 10.0, s.y - 30.0);
        // a name below a shape may have several lines
        let below = if has_name_below(s.kind) || s.picture_below() { 16.0 * s.name.matches('\n').count() as f32 } else { 0.0 };
        take(s.x + s.w + 30.0, s.y + s.h + 24.0 + below);
    }
    for c in &d.connectors {
        for (x, y) in &c.points {
            take(x - 10.0, y - 10.0);
            take(x + 10.0, y + 10.0);
        }
    }
    Some((min - Vec2::splat(12.0), max + Vec2::splat(12.0)))
}

/// Paint a whole diagram as the canvas shows it, without selection marks or handles:
/// containers (largest first), other shapes, activation bars, lines (with jumps where they
/// cross and message numbers), then network device names over the lines.
pub fn paint_diagram(painter: &Painter, cam: &Cam, d: &crate::model::Diagram, look: &Look, opts: &ProjectOptions) {
    let mut containers: Vec<&Shape> = d.shapes.iter().filter(|s| s.kind.is_container()).collect();
    containers.sort_by(|a, b| (b.w * b.h).partial_cmp(&(a.w * a.h)).unwrap_or(std::cmp::Ordering::Equal));
    for s in containers {
        draw_shape(painter, cam, s, look, opts);
    }
    timeline_stems(painter, cam, d, look);
    for s in paint_order(d) {
        draw_shape(painter, cam, s, look, opts);
    }
    let (lay, paths) = crate::seq::all_paths(d, opts);
    if opts.show_activations {
        for bar in &lay.bars {
            if let Some(l) = d.shape(bar.lifeline) {
                draw_activation(painter, cam, bar, l, look);
            }
        }
    }
    let screen: Vec<(u64, Vec<Pos2>)> = d.connectors.iter().filter_map(|c| paths.get(&c.id).map(|p| (c.id, p.iter().map(|(x, y)| cam.pt(*x, *y)).collect()))).collect();
    let hops = crossings(&screen);
    for c in &d.connectors {
        let Some(path) = paths.get(&c.id) else { continue };
        let Some(a) = d.shape(c.from) else { continue };
        let b = d.shape(c.to).unwrap_or(a);
        let h = hops.get(&c.id).map(|v| v.as_slice()).unwrap_or(&[]);
        draw_connector(painter, cam, d.kind, c, a, b, look, opts, lay.numbers.get(&c.id).map(|s| s.as_str()), path, h, false);
    }
    for s in &d.shapes {
        device_name_over_lines(painter, cam, s, look);
    }
    draw_fold_knobs(painter, cam, d, look, &|_| false);
}

/// Where a mind map topic's fold knob sits: a small circle just past its edge on the side its
/// sub-topics grow to (where its branches start). Returns the centre and radius on screen.
pub fn fold_knob(cam: &Cam, s: &Shape, g: crate::mindlayout::Grow) -> (Pos2, f32) {
    use crate::mindlayout::Grow;
    let r = cam.rect(s);
    let rad = (8.0 * cam.zoom).max(6.5);
    let gap = rad + 2.0 * cam.zoom;
    // an underlined topic's knob sits on its line, where its branches leave
    let y = if s.underlined() { r.bottom() } else { r.center().y };
    let c = match g {
        Grow::Left => Pos2::new(r.left() - gap, y),
        Grow::Down => Pos2::new(r.center().x, r.bottom() + gap),
        _ => Pos2::new(r.right() + gap, y),
    };
    (c, rad)
}

/// Mind map fold knobs: a folded topic's always, with how many topics it hides; an unfolded
/// topic's (a minus) only where `open` says (under the pointer, selected).
pub fn draw_fold_knobs(painter: &Painter, cam: &Cam, d: &crate::model::Diagram, look: &Look, open: &dyn Fn(u64) -> bool) {
    for (id, g, folded) in crate::mindlayout::fold_knobs(d) {
        if folded.is_none() && !open(id) {
            continue;
        }
        let Some(s) = d.shape(id) else { continue };
        let l = shape_look(s, look);
        let (c, rad) = fold_knob(cam, s, g);
        let stroke = Stroke::new((1.2 * cam.zoom).clamp(0.8, 2.0), l.line());
        painter.circle(c, rad, l.background(), stroke);
        match folded {
            Some(n) => {
                let text = if n > 99 { "99+".to_string() } else { n.to_string() };
                let size = rad * if text.len() > 2 { 0.8 } else { 1.15 };
                painter.text(c, Align2::CENTER_CENTER, text, font_id(&l, size), l.text());
            }
            None => {
                painter.line_segment([c - Vec2::new(rad * 0.55, 0.0), c + Vec2::new(rad * 0.55, 0.0)], stroke);
            }
        }
    }
}

/// A network device's name drawn again on top of the lines, on a small patch of the
/// background, so a line leaving the device downwards doesn't strike through it.
pub fn device_name_over_lines(painter: &Painter, cam: &Cam, shape: &Shape, look: &Look) {
    if !(shape.kind.is_network_device() || shape.picture_below()) {
        return;
    }
    let Some(rect) = name_below_rect(painter, cam, shape, look) else { return };
    let l = shape_look(shape, look);
    painter.rect_filled(rect, 2.0, l.background());
    let r = cam.rect(shape);
    let off = Vec2::new(shape.label_offset.0, shape.label_offset.1) * cam.zoom;
    let top = Pos2::new(r.center().x, r.bottom() + 3.0 * cam.zoom) + off;
    text_at(painter, &l, top, Align2::CENTER_TOP, &shape.name, font(&l, cam, 1.0), l.text());
}

/// For every pair of crossing lines, decide which one jumps: the more horizontal segment
/// jumps over the more vertical one (ties: the later line). Returns, per connector id,
/// (segment index, position along the segment 0..1) of each jump.
pub fn crossings(paths: &[(u64, Vec<Pos2>)]) -> std::collections::HashMap<u64, Vec<(usize, f32)>> {
    let mut out: std::collections::HashMap<u64, Vec<(usize, f32)>> = std::collections::HashMap::new();
    for i in 0..paths.len() {
        for j in (i + 1)..paths.len() {
            let (pa, pb) = (&paths[i].1, &paths[j].1);
            for sa in 0..pa.len().saturating_sub(1) {
                for sb in 0..pb.len().saturating_sub(1) {
                    let (a0, a1, b0, b1) = (pa[sa], pa[sa + 1], pb[sb], pb[sb + 1]);
                    let r = a1 - a0;
                    let s = b1 - b0;
                    let den = r.x * s.y - r.y * s.x;
                    if den.abs() < 1e-6 {
                        continue;
                    }
                    let q = b0 - a0;
                    let t = (q.x * s.y - q.y * s.x) / den;
                    let u = (q.x * r.y - q.y * r.x) / den;
                    if t <= 0.0 || t >= 1.0 || u <= 0.0 || u >= 1.0 {
                        continue;
                    }
                    let ha = r.x.abs() / r.length().max(1e-6);
                    let hb = s.x.abs() / s.length().max(1e-6);
                    if ha > hb + 1e-3 {
                        out.entry(paths[i].0).or_default().push((sa, t));
                    } else {
                        out.entry(paths[j].0).or_default().push((sb, u));
                    }
                }
            }
        }
    }
    out
}

/// The polyline with a small half-circle wherever it jumps over another line.
pub fn apply_hops(path: &[Pos2], hops: &[(usize, f32)], radius: f32) -> Vec<Pos2> {
    if hops.is_empty() || path.len() < 2 {
        return path.to_vec();
    }
    let mut out = vec![path[0]];
    for i in 0..path.len() - 1 {
        let (a, b) = (path[i], path[i + 1]);
        let d = b - a;
        let len = d.length();
        if len < 1e-3 {
            out.push(b);
            continue;
        }
        let u = d / len;
        // the arc bulges upward (or to the left for vertical lines)
        let mut n = Vec2::new(-u.y, u.x);
        if n.y > 0.0 || (n.y.abs() < 1e-6 && n.x > 0.0) {
            n = -n;
        }
        let mut ts: Vec<f32> = hops.iter().filter(|h| h.0 == i).map(|h| h.1 * len).filter(|s| *s > radius * 1.5 && *s < len - radius * 1.5).collect();
        ts.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        let mut last = f32::MIN;
        for s in ts {
            if s - last < radius * 2.2 {
                continue;
            }
            last = s;
            let c = a + u * s;
            for k in 0..=8 {
                let ang = PI * k as f32 / 8.0;
                out.push(c - u * radius * ang.cos() + n * radius * ang.sin());
            }
        }
        out.push(b);
    }
    out
}

/// Does an end of the line show a navigability arrow? An end that is navigable (True)
/// while the other end is not shows one; two navigable ends are drawn without arrows
/// (estimated display rule). Old files' explicit arrows still show.
pub fn shows_arrow(c: &Connector, target: bool) -> bool {
    let legacy = if target { c.arrow_end } else { c.arrow_start };
    if legacy {
        return true;
    }
    if !c.kind.has_navigability() {
        return false;
    }
    let (me, other) = if target { (c.nav_to, c.nav_from) } else { (c.nav_from, c.nav_to) };
    me == crate::model::NAV_TRUE && other != crate::model::NAV_TRUE
}

/// An activation bar on a lifeline (filled like the lifeline, estimated).
pub fn draw_activation(painter: &Painter, cam: &Cam, bar: &crate::seq::Bar, lifeline: &Shape, look: &Look) {
    use crate::seq::{BAR_HALF, BAR_STEP};
    let cx = lifeline.x + lifeline.w / 2.0 + bar.depth as f32 * BAR_STEP;
    let r = Rect::from_min_max(cam.pt(cx - BAR_HALF, bar.y0), cam.pt(cx + BAR_HALF, bar.y1));
    let fill = lifeline.fill.map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])).unwrap_or_else(|| look.fill(ShapeKind::Lifeline));
    painter.rect(r, 0.0, fill, Stroke::new((1.0 * cam.zoom).clamp(0.6, 2.0), look.line()), StrokeKind::Middle);
}

/// Distance from a point to a polyline (screen units).
pub fn distance_to_path(p: Pos2, path: &[Pos2]) -> f32 {
    let mut best = f32::INFINITY;
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let t = if ab.length_sq() < 1e-6 { 0.0 } else { ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0) };
        let q = a + ab * t;
        best = best.min((p - q).length());
    }
    best
}

/// A small picture of a toolbox entry.
pub fn draw_icon(painter: &Painter, rect: Rect, tool: Tool, look: &Look, opts: &ProjectOptions) {
    let icon_look = Look { icon: true, text_size: 1.0, ..*look };
    match tool {
        Tool::Select => {
            let c = rect.center();
            let s = rect.height() * 0.42;
            let pts = vec![
                Pos2::new(c.x - s * 0.5, c.y - s),
                Pos2::new(c.x + s * 0.55, c.y + s * 0.15),
                Pos2::new(c.x - s * 0.5, c.y + s * 0.45),
            ];
            painter.add(epaint::Shape::convex_polygon(pts, look.text(), Stroke::NONE));
        }
        Tool::Shape(kind) => {
            let (w, h) = match kind {
                ShapeKind::Lifeline | ShapeKind::ActorLifeline => (60.0, 100.0),
                ShapeKind::System | ShapeKind::VerticalSwimlane => (100.0, 120.0),
                ShapeKind::HorizontalSwimlane => (130.0, 80.0),
                ShapeKind::Fork | ShapeKind::Join => (100.0, 14.0),
                ShapeKind::Constraint => (60.0, 40.0),
                ShapeKind::Text => (40.0, 40.0),
                ShapeKind::TimeAxis => (60.0, 26.0),
                ShapeKind::TimeEvent => (40.0, 40.0),
                ShapeKind::RoadmapBoard => (130.0, 80.0),
                ShapeKind::RoadmapItem => (90.0, 30.0),
                ShapeKind::RoadmapGroup => (90.0, 110.0),
                k => k.default_size(),
            };
            let avail = rect.shrink(1.0);
            let zoom = (avail.width() / w).min(avail.height() / h);
            let size = Vec2::new(w, h) * zoom;
            let origin = avail.center() - size / 2.0;
            let cam = Cam { origin, pan: Vec2::ZERO, zoom };
            let mut shape = Shape {
                id: 0,
                kind,
                x: 0.0,
                y: 0.0,
                w,
                h,
                name: String::new(),
                stereotypes: vec![],
                tagged_values: vec![],
                attributes: if kind.has_attributes() && kind != ShapeKind::State { vec![String::new()] } else { vec![] },
                operations: vec![],
                fill: None,
                documentation: String::new(),
                font: None,
                font_size: None,
                bold: false,
                orient: 0,
                hide_icon: false,
                hide_attributes: false,
                hide_operations: false,
            fold: None,
            branch_style: None,
            topic_shape: None,
            border_color: None,
            border_style: None,
            markers: Vec::new(),
            timeline: None,
            image: None,
            legend_colors: Vec::new(),
                splits: Vec::new(),
                act_spans: Vec::new(),
                dividers: None,
                partitions: None,
                label_offset: (0.0, 0.0),
            };
            if kind == ShapeKind::Constraint {
                shape.name = "{}".into();
            }
            if kind == ShapeKind::RoadmapBoard {
                shape.attributes = vec![String::new(); 3];
                shape.partitions = Some(vec![crate::model::Partition { name: String::new(), size: 40.0 }, crate::model::Partition { name: String::new(), size: 40.0 }]);
            }
            if kind == ShapeKind::RoadmapItem {
                shape.fill = Some([255, 240, 40, 255]);
            }
            // icons keep the frame visible at tiny sizes
            draw_shape(painter, &cam, &shape, &icon_look, opts);
        }
        Tool::Conn(kind) => {
            let a = Pos2::new(rect.left() + 2.0, rect.bottom() - 2.0);
            let b = Pos2::new(rect.right() - 2.0, rect.top() + 2.0);
            let stroke = Stroke::new(1.2_f32, look.line());
            let style = kind.style();
            if kind == ConnKind::Branch {
                // a mind map branch: an S curve
                let n = 12;
                let pts: Vec<Pos2> = (0..=n)
                    .map(|i| {
                        let t = i as f32 / n as f32;
                        let s = t * t * (3.0 - 2.0 * t);
                        Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * s)
                    })
                    .collect();
                painter.add(epaint::Shape::line(pts, stroke));
            } else if style.dashed {
                dashed(painter, &[a, b], stroke, 0.5);
            } else {
                painter.line_segment([a, b], stroke);
            }
            arrow_end(painter, b, b - a, style.end, stroke, &icon_look, 0.55, ErdNotation::CrowsFoot);
            arrow_end(painter, a, a - b, style.start, stroke, &icon_look, 0.55, ErdNotation::CrowsFoot);
        }
    }
}

/// Where the attribute and operation lists sit inside a shape, in diagram units
/// measured from the shape's top. Mirrors the layout used by `draw_shape`.
pub struct Compartments {
    pub lh: f32,
    pub attr: Option<(f32, f32)>,
    pub ops: Option<(f32, f32)>,
}

pub fn compartments(shape: &Shape, opts: &ProjectOptions, look: &Look) -> Option<Compartments> {
    use ShapeKind::*;
    if !matches!(shape.kind, Class | Interface | Enumeration | Instance | Entity | DbView | State) {
        return None;
    }
    let look = shape_look(shape, look);
    let lh = line_height(&look);
    let kw_n = keywords(shape, opts).len() as f32;
    let is_entity = matches!(shape.kind, Entity | DbView);
    let header = 8.0 + lh + kw_n * lh * 0.9 + if is_entity { 4.0 } else { 0.0 };
    let mut y = header;
    let mut attr = None;
    if visible_attributes(shape, opts) && (shape.kind != State || !shape.attributes.is_empty()) {
        let n = shape.attributes.len().max(1) as f32;
        let y1 = y + 4.0 + n * lh + 4.0;
        attr = Some((y, y1));
        y = y1;
    }
    // the last list reaches down to the tagged-value compartment (or the bottom)
    let bottom = shape.h - tags_h(tagged_lines(shape).len(), lh, 1.0);
    let mut ops = None;
    if visible_operations(shape, opts) {
        ops = Some((y, bottom.max(y + lh)));
    } else if let Some((a0, a1)) = attr {
        attr = Some((a0, bottom.max(a1)));
    }
    Some(Compartments { lh, attr, ops })
}

//! Connecting without the toolbox: the C key picks the diagram's line tool, a shape's connect
//! handle (the small arrow box beside its top right corner) is dragged to draw a line, and a shape
//! dragged with Alt held draws one too. All three draw the diagram's default line (a Note's is
//! the Anchor), or the one last picked from a handle's menu (a click on the handle opens it).

use super::*;

/// The handle's size, in screen points (it doesn't zoom).
const SIZE: f32 = 18.0;
/// How far the handle sits from the shape's right edge, clear of the corner's resize handle.
const GAP: f32 = 8.0;

#[derive(Default)]
pub(super) struct ConnHandle {
    /// The shape whose handle is showing.
    pub(super) shape: Option<u64>,
    /// The handle's menu of line kinds is open for this shape.
    pub(super) menu: Option<u64>,
    /// The line each diagram type's handle menu last picked.
    pub(super) chosen: HashMap<DiagramKind, ConnKind>,
}

/// The handle's box: beside the shape's top right corner.
fn handle_rect(cam: &Cam, s: &Shape) -> Rect {
    let r = cam.rect(s);
    Rect::from_min_size(Pos2::new(r.right() + GAP, r.top()), Vec2::splat(SIZE))
}

impl UmlApp {
    /// The line a quick connect (handle or Alt+drag) from this shape draws.
    fn quick_kind(&self, d: &Diagram, s: &Shape) -> Option<ConnKind> {
        palette::quick_conn(d.kind, s.kind, self.handle.chosen.get(&d.kind).copied())
    }

    /// The line a shape's handle draws; lifelines have none (a message's height comes from where
    /// the drag starts on the lifeline, so Alt+drag is used there).
    fn handle_kind(&self, d: &Diagram, s: &Shape) -> Option<ConnKind> {
        if d.kind == DiagramKind::Sequence && s.kind.is_lifeline() {
            return None;
        }
        self.quick_kind(d, s)
    }

    /// The showing handle's shape, when the point is on the handle.
    fn handle_at(&self, d: &Diagram, cam: &Cam, p: Pos2) -> Option<u64> {
        let s = d.shape(self.handle.shape?)?;
        (handle_rect(cam, s).contains(p) && self.handle_kind(d, s).is_some()).then_some(s.id)
    }

    /// The C key: the diagram's line tool (or the line last picked from a handle's menu).
    pub(super) fn pick_line_tool(&mut self) {
        let Some(kind) = self.diag().map(|d| d.kind) else { return };
        if let Some(c) = palette::diagram_line(kind, self.handle.chosen.get(&kind).copied()) {
            self.tool = Tool::Conn(c);
            self.sticky = false;
        }
    }

    /// A Select-tool drag that draws a line: from the connect handle, or from a shape with Alt held.
    /// Returns false when it is neither.
    pub(super) fn start_quick_connect(&mut self, cam: &Cam, d: &Diagram, origin: Pos2, dp: (f32, f32), alt: bool) -> bool {
        if let Some(s) = self.handle_at(d, cam, origin).and_then(|id| d.shape(id)) {
            if let Some(kind) = self.handle_kind(d, s) {
                self.handle.menu = None;
                // from the middle, so the line takes its usual route
                let start = (s.x + s.w / 2.0, s.y + s.h / 2.0);
                self.drag = Drag::Connect { from: s.id, kind, start, cur: origin };
                return true;
            }
        }
        if alt {
            if let Some(s) = self.hit_shape(d, cam, origin, true).and_then(|id| d.shape(id)) {
                if let Some(kind) = self.quick_kind(d, s) {
                    self.handle.menu = None;
                    self.drag = Drag::Connect { from: s.id, kind, start: dp, cur: origin };
                    return true;
                }
            }
        }
        false
    }

    /// A click on the connect handle opens (or closes) its menu of line kinds. Returns true when
    /// the click was on the handle.
    pub(super) fn handle_click(&mut self, d: &Diagram, cam: &Cam, p: Pos2) -> bool {
        let Some(id) = self.handle_at(d, cam, p) else { return false };
        // a Note always draws an Anchor: nothing to pick
        let note = d.shape(id).map(|s| s.kind == ShapeKind::Note).unwrap_or(false);
        self.handle.menu = if self.handle.menu == Some(id) || note { None } else { Some(id) };
        true
    }

    /// Whether the point is on the showing connect handle (for the mouse pointer).
    pub(super) fn over_handle(&self, d: &Diagram, cam: &Cam, p: Pos2) -> bool {
        self.tool == Tool::Select && matches!(self.drag, Drag::None) && self.handle_at(d, cam, p).is_some()
    }

    /// Picks the shape that shows the handle and draws it: the shape whose menu is open, else the
    /// one whose handle the pointer is on, else the shape under the pointer, else the one selected
    /// shape. Hidden while drawing with a tool, dragging, typing or picking from a menu.
    pub(super) fn conn_handle(&mut self, ctx: &egui::Context, painter: &egui::Painter, cam: &Cam, d: &Diagram, look: &Look, canvas: Rect, hover: Option<Pos2>) {
        let busy = self.tool != Tool::Select || !matches!(self.drag, Drag::None) || self.conn_pick.is_some() || self.editing.is_some();
        let has = |id: u64| d.shape(id).map(|s| self.handle_kind(d, s).is_some()).unwrap_or(false);
        let target = if busy {
            None
        } else {
            let keep = self.handle.shape.filter(|id| has(*id) && hover.zip(d.shape(*id)).map(|(p, s)| handle_rect(cam, s).expand(4.0).contains(p)).unwrap_or(false));
            let under = hover.and_then(|p| self.hit_shape(d, cam, p, true)).filter(|id| has(*id));
            let selected = if self.sel_shapes.len() == 1 { Some(self.sel_shapes[0]).filter(|id| has(*id)) } else { None };
            self.handle.menu.filter(|id| has(*id)).or(keep).or(under).or(selected)
        };
        self.handle.shape = target;
        if self.handle.menu.is_some() && (target != self.handle.menu || busy) {
            self.handle.menu = None;
        }
        let Some(s) = target.and_then(|id| d.shape(id)) else { return };
        let Some(kind) = self.handle_kind(d, s) else { return };
        let r = handle_rect(cam, s);
        let hot = hover.map(|p| r.contains(p)).unwrap_or(false) || self.handle.menu.is_some();
        let accent = look.accent();
        let (fill, ink) = if hot { (accent, Color32::WHITE) } else { (look.background(), accent) };
        painter.rect(r, 4.0, fill, Stroke::new(1.2_f32, accent), StrokeKind::Inside);
        // a small arrow pointing up and to the right
        let (a, b) = (Pos2::new(r.left() + 5.0, r.bottom() - 5.0), Pos2::new(r.right() - 5.0, r.top() + 5.0));
        let st = Stroke::new(1.6_f32, ink);
        painter.line_segment([a, b], st);
        painter.line_segment([b, b + Vec2::new(-5.0, 0.0)], st);
        painter.line_segment([b, b + Vec2::new(0.0, 5.0)], st);
        let label = palette::label_for(d.kind, Tool::Conn(kind));
        if hot && self.handle.menu.is_none() {
            // what a drag draws and what a click does
            let tip = if s.kind == ShapeKind::Note { label.to_string() } else { format!("{label} · {}", self.t("Drag: connect · Click: line type")) };
            let font = egui::FontId::proportional(11.5);
            let galley = painter.layout_no_wrap(tip, font, ctx.style().visuals.text_color());
            let at = Pos2::new(r.right() + 6.0, r.center().y - galley.size().y / 2.0);
            let bg = Rect::from_min_size(at, galley.size()).expand(3.0);
            painter.rect(bg, 3.0, ctx.style().visuals.extreme_bg_color, Stroke::new(1.0_f32, ctx.style().visuals.weak_text_color()), StrokeKind::Inside);
            painter.galley(at, galley, Color32::WHITE);
        }
        if self.handle.menu == Some(s.id) {
            self.handle_menu(ctx, d, look, canvas, r, kind);
        }
    }

    /// The handle's menu: the diagram's line kinds, the current one highlighted. A click picks
    /// the line the handle (and Alt+drag and the C key) draws from then on in this diagram type.
    fn handle_menu(&mut self, ctx: &egui::Context, d: &Diagram, look: &Look, canvas: Rect, handle: Rect, current: ConnKind) {
        let kinds = palette::conn_kinds(d.kind);
        let opts = self.project.as_ref().map(|p| p.options.clone()).unwrap_or_default();
        const ROW: f32 = 24.0;
        const WIDTH: f32 = 200.0;
        let height = kinds.len() as f32 * ROW + 34.0;
        let x = (handle.left()).min(canvas.right() - WIDTH - 8.0).max(canvas.left() + 4.0);
        let y = (handle.bottom() + 4.0).min(canvas.bottom() - height - 8.0).max(canvas.top() + 4.0);
        let title = self.t("Line Type").to_string();
        let mut chosen = None;
        let inner = egui::Area::new(egui::Id::new("conn_handle_menu")).fixed_pos(Pos2::new(x, y)).constrain_to(canvas.shrink(4.0)).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width(WIDTH);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(egui::RichText::new(title).strong());
                ui.add_space(2.0);
                for (kind, label) in &kinds {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(WIDTH, ROW), Sense::click());
                    if *kind == current {
                        ui.painter().rect_filled(r, 3.0, ui.visuals().selection.bg_fill.linear_multiply(0.7));
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 3.0, ui.visuals().widgets.hovered.weak_bg_fill);
                    }
                    let icon = Rect::from_min_size(r.min + Vec2::new(4.0, 3.0), Vec2::splat(18.0));
                    render::draw_icon(ui.painter(), icon, Tool::Conn(*kind), look, &opts);
                    ui.painter().text(Pos2::new(icon.right() + 8.0, r.center().y), Align2::LEFT_CENTER, *label, egui::FontId::proportional(12.5), ui.visuals().text_color());
                    if resp.clicked() {
                        chosen = Some(*kind);
                    }
                }
            });
        });
        if let Some(kind) = chosen {
            self.handle.chosen.insert(d.kind, kind);
            self.handle.menu = None;
            return;
        }
        // a press outside the menu and the handle, or Esc, closes it
        let outside = ctx.input(|i| (i.pointer.primary_pressed() || i.pointer.secondary_pressed()) && i.pointer.interact_pos().map(|p| !inner.response.rect.contains(p) && !handle.contains(p)).unwrap_or(false));
        if outside || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.handle.menu = None;
        }
    }
}

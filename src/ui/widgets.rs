//! Tiny immediate-mode UI helpers: tap input, layout, buttons, text.

use macroquad::prelude::*;

use super::gfx::rgb;

/// One tap per frame (a press and release without dragging), plus drag
/// movement for panning. The first widget that claims the tap consumes it.
#[derive(Clone, Copy)]
pub struct Input {
    tap: Option<Vec2>,
    /// A press held still for half a second (fires once; its release is not a tap).
    pub long: Option<Vec2>,
    /// (where the drag started, movement this frame)
    pub drag: Option<(Vec2, Vec2)>,
}

#[derive(Default)]
struct Pointer {
    down: bool,
    start: Vec2,
    last: Vec2,
    dragging: bool,
    /// When the press began (seconds) and whether it already counted as a long press.
    since: f64,
    long_fired: bool,
}

/// How long a press must be held to count as a long press.
const LONG_PRESS: f64 = 0.5;

thread_local! {
    static LAST_TAP: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
    static INJECTED: std::cell::Cell<Option<Vec2>> = const { std::cell::Cell::new(None) };
    static SCRIPTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// While the Settings panel is open, screens underneath get no input.
    static BLOCKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static POINTER: std::cell::RefCell<Pointer> = std::cell::RefCell::new(Pointer::default());
    /// This frame's pointer reading: the mouse / touch state is read once per frame, so a
    /// second poll (an overlay over a screen) sees the same click instead of turning its
    /// release into a second tap.
    static THIS_FRAME: std::cell::Cell<Option<Input>> = const { std::cell::Cell::new(None) };
}

/// Starts a new frame of input (call once, at the top of the app's frame).
pub fn new_frame() {
    THIS_FRAME.with(|c| c.set(None));
}

/// Position of the most recent tap claimed by `tapped_in`.
pub fn last_tap() -> Option<Vec2> {
    LAST_TAP.with(|c| c.get())
}

/// Queue a synthetic tap for the next frame (used by the desktop debug script).
/// Ends a scripted tap (debug script, after the frame).
pub fn clear_injected() {
    INJECTED.with(|c| c.set(None));
}

pub fn inject_tap(p: Vec2) {
    SCRIPTED.with(|c| c.set(true));
    INJECTED.with(|c| c.set(Some(p)));
}

impl Input {
    /// This frame's input for a screen (nothing while an overlay holds the input).
    pub fn poll() -> Input {
        if BLOCKED.with(|b| b.get()) {
            return Input { tap: None, long: None, drag: None };
        }
        Self::poll_any()
    }

    /// No input at all.
    pub fn empty() -> Input {
        Input { tap: None, long: None, drag: None }
    }

    /// Keeps the screens underneath from reacting while an overlay is open.
    pub fn block(on: bool) {
        BLOCKED.with(|b| b.set(on));
    }

    /// This frame's input regardless of `block` (for the overlay itself).
    pub fn poll_any() -> Input {
        // A scripted tap stays visible for the whole frame, like a real click (every
        // poll in that frame sees it), so tests catch double reads; cleared at frame end.
        if let Some(p) = INJECTED.with(|c| c.get()) {
            return Input { tap: Some(p), long: None, drag: None };
        }
        if SCRIPTED.with(|c| c.get()) {
            return Input { tap: None, long: None, drag: None };
        }
        if let Some(i) = THIS_FRAME.with(|c| c.get()) {
            return i;
        }
        let i = Self::read_pointer();
        THIS_FRAME.with(|c| c.set(Some(i)));
        i
    }

    /// Reads the mouse / touch state and updates the press tracking (once per frame).
    fn read_pointer() -> Input {
        let (pressed, held, released, pos) = match touches().first() {
            Some(t) => (
                t.phase == TouchPhase::Started,
                matches!(t.phase, TouchPhase::Moved | TouchPhase::Stationary),
                matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled),
                t.position,
            ),
            None => {
                let (x, y) = mouse_position();
                (
                    is_mouse_button_pressed(MouseButton::Left),
                    is_mouse_button_down(MouseButton::Left),
                    is_mouse_button_released(MouseButton::Left),
                    vec2(x, y),
                )
            }
        };
        let threshold = screen_width().min(screen_height()) * 0.025;
        POINTER.with(|ptr| {
            let mut ptr = ptr.borrow_mut();
            let mut out = Input { tap: None, long: None, drag: None };
            if pressed {
                *ptr = Pointer { down: true, start: pos, last: pos, dragging: false, since: get_time(), long_fired: false };
            }
            if ptr.down && (held || pressed) {
                if (pos - ptr.start).length() > threshold {
                    ptr.dragging = true;
                }
                if ptr.dragging {
                    out.drag = Some((ptr.start, pos - ptr.last));
                } else if !ptr.long_fired && get_time() - ptr.since >= LONG_PRESS {
                    ptr.long_fired = true;
                    out.long = Some(ptr.start);
                }
                ptr.last = pos;
            }
            if released && ptr.down {
                if !ptr.dragging && !ptr.long_fired {
                    out.tap = Some(ptr.start);
                }
                ptr.down = false;
            } else if released && !pressed {
                // A very quick tap can start and end within one frame, so only the
                // release is reported. Treat it as a tap where it ended.
                out.tap = Some(pos);
            }
            out
        })
    }

    /// True while a finger/mouse is held down inside `r` (for pressed-button feedback).
    pub fn pressing_in(&self, r: Rect) -> bool {
        POINTER.with(|p| {
            let p = p.borrow();
            p.down && !p.dragging && r.contains(p.last)
        })
    }

    pub fn tapped_in(&mut self, r: Rect) -> bool {
        match self.tap {
            Some(p) if r.contains(p) => {
                self.tap = None;
                LAST_TAP.with(|c| c.set(Some(p)));
                true
            }
            _ => false,
        }
    }

    /// A tap (or long press) happened this frame, claimed or not.
    pub fn touched(&self) -> bool {
        self.tap.is_some() || self.long.is_some()
    }

    pub fn take(&mut self) -> Option<Vec2> {
        self.tap.take()
    }
}

/// Battle screen layout: a scrollable map viewport plus the side panel.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// Top-left of the map viewport on screen.
    pub ox: f32,
    pub oy: f32,
    pub tile: f32,
    /// Viewport size in pixels.
    pub map_w: f32,
    pub map_h: f32,
    pub panel: Rect,
    /// Base UI unit (font size); scales with screen.
    pub u: f32,
    /// Camera: map tile coordinate at the viewport's top-left.
    pub cam: Vec2,
    pub cols: i32,
    pub rows: i32,
}

pub const ZOOM_LEVELS: usize = 3;

impl Layout {
    /// `zoom` 0 = whole map, 1 = ~12 rows, 2 = ~8 rows.
    pub fn compute(cols: i32, rows: i32, zoom: usize, cam: Vec2) -> Layout {
        let (w, h) = (screen_width(), screen_height());
        let mw = cols as f32;
        let mh = rows as f32;
        let u = (w.min(h) / 26.0).clamp(14.0, 48.0) * super::settings::ui_scale();
        let m = (u * 0.3).floor();
        let landscape = w >= h * 1.05;
        let area = if landscape {
            // The map fills the screen; menus float over it (see BattleScreen::float_rect).
            Rect::new(0.0, 0.0, w, h)
        } else {
            Rect::new(m, m, w - m * 2.0, h * 0.62)
        };
        let fit = (area.w / mw).min(area.h / mh).floor().max(6.0);
        let vis_rows = [mh, 11.0, 8.0][zoom.min(ZOOM_LEVELS - 1)];
        // Zoomed in, small maps fill the width too (no empty side bars on wide phones).
        let tile = if zoom == 0 { fit } else { (area.h / vis_rows).max((area.w / mw).min(area.h / 7.0)).max(fit).floor() };
        // The viewport is the whole play area. The camera may run a few tiles past each
        // map edge, so tiles under the floating buttons and info boxes can always be
        // dragged into the open (e.g. a boss in a corner).
        let (map_w, map_h) = (area.w, area.h);
        let (ox, oy) = (area.x, area.y);
        let view = vec2(map_w / tile, map_h / tile);
        let pad = vec2(u * 4.25 / tile, u * 3.5 / tile);
        // When the whole map fits, it may slide far enough to clear the corner buttons
        // and info boxes (which are about 8 units wide and 7 tall).
        let fit_pad = vec2(u * 8.5 / tile, u * 7.0 / tile);
        let range = |size: f32, v: f32, pad: f32, fit: f32| {
            if size <= v {
                // Smaller than the screen: centred, free to slide by `fit`.
                let c = (size - v) / 2.0;
                (c - fit.max(pad), c + fit.max(pad))
            } else {
                (-pad, size - v + pad)
            }
        };
        let (x0, x1) = range(mw, view.x, pad.x, fit_pad.x);
        let (y0, y1) = range(mh, view.y, pad.y, fit_pad.y);
        // Snap to whole pixels so tile edges land exactly.
        let cam = (cam.clamp(vec2(x0, y0), vec2(x1, y1)) * tile).round() / tile;
        let panel = if landscape {
            let pw = (w * 0.3).clamp(u * 13.0, u * 17.0);
            Rect::new(w - pw - m * 2.0, m * 2.0, pw, h - m * 4.0)
        } else {
            let py = oy + map_h + m;
            Rect::new(m, py, w - m * 2.0, h - py - m)
        };
        Layout { ox, oy, tile, map_w, map_h, panel, u, cam, cols, rows }
    }

    pub fn view(&self) -> Rect {
        Rect::new(self.ox, self.oy, self.map_w, self.map_h)
    }

    /// Size of the viewport in tiles.
    pub fn view_tiles(&self) -> Vec2 {
        vec2(self.map_w / self.tile, self.map_h / self.tile)
    }

    /// The map is bigger than the screen (the camera can also always run a little
    /// past the edges; see `compute`).
    pub fn scrollable(&self) -> bool {
        self.view_tiles().x + 0.01 < self.cols as f32 || self.view_tiles().y + 0.01 < self.rows as f32
    }

    pub fn tile_rect(&self, x: f32, y: f32) -> Rect {
        Rect::new(self.ox + (x - self.cam.x) * self.tile, self.oy + (y - self.cam.y) * self.tile, self.tile, self.tile)
    }

    pub fn tile_at(&self, p: Vec2) -> Option<(i32, i32)> {
        if !self.view().contains(p) {
            return None;
        }
        let x = (self.cam.x + (p.x - self.ox) / self.tile).floor() as i32;
        let y = (self.cam.y + (p.y - self.oy) / self.tile).floor() as i32;
        if x >= 0 && y >= 0 && x < self.cols && y < self.rows {
            Some((x, y))
        } else {
            None
        }
    }

    /// Range of tiles at least partly visible: (x0, y0, x1, y1) inclusive.
    pub fn visible(&self) -> (i32, i32, i32, i32) {
        let v = self.view_tiles();
        let x0 = self.cam.x.floor() as i32;
        let y0 = self.cam.y.floor() as i32;
        let x1 = ((self.cam.x + v.x).ceil() as i32).min(self.cols - 1);
        let y1 = ((self.cam.y + v.y).ceil() as i32).min(self.rows - 1);
        (x0.max(0), y0.max(0), x1, y1)
    }

    /// Camera position that centres tile `p`.
    /// Camera that centres tile `p`, kept inside the map (only a drag runs past the edges).
    pub fn centred_on(&self, p: Vec2) -> Vec2 {
        let v = self.view_tiles();
        self.inside(p + vec2(0.5, 0.5) - v / 2.0)
    }

    /// Camera centring tile `p`, free to run past the edges (used at the start of a
    /// battle, so units in a corner don't sit under the info boxes).
    pub fn centred_loose(&self, p: Vec2) -> Vec2 {
        p + vec2(0.5, 0.5) - self.view_tiles() / 2.0
    }

    /// Clamps a camera position so the view stays on the map (centred if the map is smaller).
    pub fn inside(&self, cam: Vec2) -> Vec2 {
        let v = self.view_tiles();
        let axis = |c: f32, size: f32, view: f32| if size <= view { (size - view) / 2.0 } else { c.clamp(0.0, size - view) };
        vec2(axis(cam.x, self.cols as f32, v.x), axis(cam.y, self.rows as f32, v.y))
    }

    /// Whether tile `p` lies inside the viewport, keeping a margin of `m` tiles.
    pub fn shows(&self, p: Vec2, m: f32) -> bool {
        let v = self.view_tiles();
        let m = m.min(v.x / 3.0).min(v.y / 3.0);
        p.x >= self.cam.x + m - 0.01 && p.y >= self.cam.y + m - 0.01 && p.x + 1.0 <= self.cam.x + v.x - m + 0.01 && p.y + 1.0 <= self.cam.y + v.y - m + 0.01
    }
}

pub const INK: Color = Color::new(0.95, 0.93, 0.86, 1.0);
pub const DIM: Color = Color::new(0.68, 0.66, 0.62, 1.0);
pub const ACCENT: Color = Color::new(0.93, 0.76, 0.3, 1.0);
pub const GOOD: Color = Color::new(0.45, 0.85, 0.45, 1.0);
pub const BAD: Color = Color::new(0.95, 0.4, 0.35, 1.0);
pub const ALLY: Color = Color::new(0.45, 0.65, 1.0, 1.0);
/// Ink for green allied (computer-controlled) units.
pub const ALLY_GREEN: Color = Color::new(0.45, 0.9, 0.5, 1.0);

/// Vertical gradient fill.
pub fn gradient(r: Rect, top: Color, bottom: Color) {
    let bands = ((r.h / 3.0) as i32).clamp(1, 48);
    let bh = r.h / bands as f32;
    for i in 0..bands {
        let t = i as f32 / (bands - 1).max(1) as f32;
        let c = Color::new(top.r + (bottom.r - top.r) * t, top.g + (bottom.g - top.g) * t, top.b + (bottom.b - top.b) * t, top.a + (bottom.a - top.a) * t);
        draw_rectangle(r.x, (r.y + i as f32 * bh).floor(), r.w, bh.ceil() + 1.0, c);
    }
}

/// Classic tactics-RPG window: royal-blue gradient, dark outline, pale bevelled border
/// and a thin gold inner line with corner studs.
pub fn window(r: Rect, alpha: f32) {
    let a = alpha;
    // Hand-made frame: gold corners fixed, blue middle stretched.
    let corner = (r.w.min(r.h) * 0.12).clamp(10.0, 28.0);
    if super::sprites::nine_slice("window", r, 46.0, corner, Color::new(1.0, 1.0, 1.0, a)) {
        return;
    }
    let t = (r.w.min(r.h) / 60.0).clamp(2.0, 4.0).round();
    draw_rectangle(r.x - t, r.y - t, r.w + t * 2.0, r.h + t * 2.0, Color::new(0.04, 0.04, 0.1, 0.85 * a));
    gradient(r, Color::new(0.24, 0.33, 0.72, a), Color::new(0.10, 0.14, 0.42, a));
    // Light bevel
    draw_rectangle_lines(r.x, r.y, r.w, r.h, t, Color::new(0.78, 0.84, 0.98, a));
    draw_line(r.x + t, r.y + r.h - t * 1.5, r.x + r.w - t, r.y + r.h - t * 1.5, t * 0.7, Color::new(0.2, 0.25, 0.55, a));
    // Gold inner line
    let g = Color::new(0.86, 0.72, 0.36, 0.9 * a);
    let i = t * 2.2;
    draw_rectangle_lines(r.x + i, r.y + i, r.w - i * 2.0, r.h - i * 2.0, (t * 0.5).max(1.0), g);
    for (cx, cy) in [(r.x + i, r.y + i), (r.x + r.w - i, r.y + i), (r.x + i, r.y + r.h - i), (r.x + r.w - i, r.y + r.h - i)] {
        draw_rectangle(cx - t, cy - t, t * 2.0, t * 2.0, g);
    }
}

/// Window box (opaque).
pub fn frame(r: Rect) {
    window(r, 1.0);
}

pub fn text(s: &str, x: f32, y: f32, size: f32, c: Color) {
    text_raw(&super::i18n::tr(s), x, y, size, c);
}

/// `text` without the language lookup (for text already translated, like the story's
/// part-revealed lines).
pub fn text_raw(s: &str, x: f32, y: f32, size: f32, c: Color) {
    // One-pixel drop shadow for readability on top of the map.
    let k = super::font::scale(size);
    super::font::draw_raw(s, x + k, y + k, size, Color::new(0.0, 0.0, 0.0, 0.65 * c.a));
    super::font::draw_raw(s, x, y, size, c);
}

/// Text with a thick dark outline, readable on any background.
pub fn text_outlined(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    let x = cx - text_w(s, size) / 2.0;
    let o = super::font::scale(size);
    let ink = Color::new(0.06, 0.04, 0.08, c.a);
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o), (-o, -o), (o, o), (-o, o), (o, -o)] {
        super::font::draw(s, x + dx, y + dy, size, ink);
    }
    super::font::draw(s, x, y, size, c);
}

pub fn text_w(s: &str, size: f32) -> f32 {
    super::font::width(s, size)
}

/// The largest size up to `size` at which `s` (translated) is at most `max_w` wide.
/// Steps down and measures again, as the pixel font does not scale smoothly.
pub fn shrink_to(s: &str, max_w: f32, size: f32) -> f32 {
    let mut k = size;
    while k > 4.0 && text_w(s, k) > max_w {
        k *= 0.94;
    }
    k
}

pub fn text_centered(s: &str, cx: f32, y: f32, size: f32, c: Color) {
    text(s, cx - text_w(s, size) / 2.0, y, size, c);
}

pub fn text_right(s: &str, rx: f32, y: f32, size: f32, c: Color) {
    text(s, rx - text_w(s, size), y, size, c);
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonStyle {
    Normal,
    Primary,
    Danger,
    Disabled,
}

pub fn button(input: &mut Input, r: Rect, label: &str, style: ButtonStyle, u: f32) -> bool {
    button_sized(input, r, label, style, fit_size(&[label], r.w, u))
}

/// The largest label size (at most `u`) at which every one of `labels` fits a button `w`
/// wide: buttons side by side use it so their text matches.
pub fn fit_size(labels: &[&str], w: f32, u: f32) -> f32 {
    let room = (w - u * 0.8).max(u);
    let mut size = u;
    while size > 10.0 && labels.iter().any(|l| text_w(l, size) > room) {
        size -= 1.0;
    }
    size
}

/// A button with a given label size (see `fit_size`).
pub fn button_sized(input: &mut Input, r: Rect, label: &str, style: ButtonStyle, size: f32) -> bool {
    let (top, bottom, border) = match style {
        ButtonStyle::Normal => (rgb(78, 104, 196), rgb(40, 56, 132), rgb(190, 204, 244)),
        ButtonStyle::Primary => (rgb(206, 72, 62), rgb(130, 30, 34), rgb(240, 204, 112)),
        ButtonStyle::Danger => (rgb(150, 50, 70), rgb(84, 22, 40), rgb(236, 150, 150)),
        ButtonStyle::Disabled => (rgb(70, 72, 92), rgb(46, 48, 64), rgb(104, 106, 124)),
    };
    let held = style != ButtonStyle::Disabled && input.pressing_in(r);
    let (top, bottom) = if held { (bottom, top) } else { (top, bottom) };
    let piece = match style {
        _ if held => "button_pressed",
        ButtonStyle::Normal => "button",
        ButtonStyle::Primary => "button_primary",
        ButtonStyle::Danger => "button_primary",
        ButtonStyle::Disabled => "button_disabled",
    };
    let tint = if style == ButtonStyle::Danger { Color::new(0.8, 0.62, 0.7, 1.0) } else { WHITE };
    let corner = (r.h * 0.2).clamp(5.0, 11.0);
    if !super::sprites::nine_slice(piece, r, 16.0, corner, tint) {
        draw_rectangle(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, Color::new(0.03, 0.03, 0.08, 0.9));
        gradient(r, top, bottom);
        draw_rectangle(r.x + 3.0, r.y + 3.0, r.w - 6.0, (r.h * 0.12).max(2.0), Color::new(1.0, 1.0, 1.0, 0.16));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, border);
    }
    let c = if style == ButtonStyle::Disabled { DIM } else { INK };
    text_centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + size * 0.33, size, c);
    // A greyed-out button still swallows its tap, so it never falls through to the map.
    let tapped = input.tapped_in(r);
    let pressed = style != ButtonStyle::Disabled && tapped;
    if pressed {
        super::audio::sfx(super::audio::Sfx::Select);
    }
    pressed
}

/// Height of one row in a command list (see `menu_row`).
pub fn row_h(u: f32) -> f32 {
    (u * 1.85).floor()
}

/// One command in a list-style menu: plain text on the window, a bright bar and a
/// pointer while pressed (or when `pointer` marks it as the suggested command).
pub fn menu_row(input: &mut Input, r: Rect, label: &str, pointer: bool, enabled: bool, u: f32) -> bool {
    let held = enabled && input.pressing_in(r);
    if held {
        let hr = Rect::new(r.x, r.y + 2.0, r.w, r.h - 4.0);
        if !super::sprites::nine_slice("row_highlight", hr, 20.0, (hr.h * 0.45).min(16.0), WHITE) {
            gradient(hr, Color::new(0.5, 0.66, 1.0, 0.75), Color::new(0.28, 0.42, 0.9, 0.75));
        }
    }
    let size = (u * 1.0).min(u * (r.w - u * 2.6) / text_w(label, u).max(1.0));
    let c = if !enabled { DIM } else if held { Color::new(1.0, 1.0, 1.0, 1.0) } else { INK };
    text(label, r.x + u * 1.9, r.y + r.h / 2.0 + size * 0.34, size, c);
    if pointer || held {
        // pointing hand: gold glove shape
        let (px, py) = (r.x + u * 0.35, r.y + r.h / 2.0);
        let g = Color::new(0.98, 0.86, 0.5, 1.0);
        let o = Color::new(0.25, 0.16, 0.08, 1.0);
        draw_rectangle(px - 1.0, py - u * 0.28 - 1.0, u * 0.9 + 2.0, u * 0.56 + 2.0, o);
        draw_rectangle(px, py - u * 0.28, u * 0.9, u * 0.56, g);
        draw_triangle(vec2(px + u * 0.85, py - u * 0.36), vec2(px + u * 0.85, py + u * 0.36), vec2(px + u * 1.35, py), o);
        draw_triangle(vec2(px + u * 0.88, py - u * 0.24), vec2(px + u * 0.88, py + u * 0.24), vec2(px + u * 1.22, py), g);
    }
    let pressed = enabled && input.tapped_in(r);
    if pressed {
        super::audio::sfx(super::audio::Sfx::Select);
    }
    pressed
}

pub fn hp_bar(x: f32, y: f32, w: f32, h: f32, hp: i32, max: i32) {
    let frac = if max > 0 { (hp as f32 / max as f32).clamp(0.0, 1.0) } else { 0.0 };
    // Hand-made framed bar for bars big enough to show the gold rim.
    if h >= 7.0 && super::sprites::ui_art_on() {
        // The art: 1441 x 74, rim 16 px at the ends and 14 px top / 12 px bottom.
        let k = h / 74.0;
        let r = Rect::new(x, y, w, h);
        if super::sprites::nine_slice("bar_frame", r, 18.0, (18.0 * k).max(3.0), WHITE) {
            let (l, t, rr, b) = (16.0 * k, 14.0 * k, 15.0 * k, 12.0 * k);
            let fill = if frac > 0.5 { "bar_green" } else if frac > 0.25 { "bar_gold" } else { "bar_red" };
            let iw = (w - l - rr).max(0.0) * frac;
            if iw >= 1.0 {
                super::sprites::ui_stretch(fill, Rect::new(x + l, y + t, iw, (h - t - b).max(1.0)), WHITE);
            }
            return;
        }
    }
    draw_rectangle(x, y, w, h, rgb(20, 20, 24));
    let c = if frac > 0.5 {
        rgb(90, 210, 100)
    } else if frac > 0.25 {
        rgb(230, 200, 60)
    } else {
        rgb(230, 70, 60)
    };
    draw_rectangle(x + 1.0, y + 1.0, (w - 2.0) * frac, h - 2.0, c);
}

/// Grid of buttons growing upward from the bottom of `area`, `cols` per row.
pub struct ButtonColumn {
    area: Rect,
    h: f32,
    gap: f32,
    used: f32,
    cols: usize,
    in_row: usize,
}

impl ButtonColumn {
    pub fn new(area: Rect, u: f32) -> Self {
        Self::grid(area, u, 1)
    }

    pub fn grid(area: Rect, u: f32, cols: usize) -> Self {
        ButtonColumn { area, h: (u * 2.1).floor(), gap: (u * 0.4).floor(), used: 0.0, cols: cols.max(1), in_row: 0 }
    }

    pub fn next(&mut self) -> Rect {
        if self.in_row == 0 {
            self.used += self.h;
        }
        let w = (self.area.w - self.gap * (self.cols - 1) as f32) / self.cols as f32;
        let x = self.area.x + self.in_row as f32 * (w + self.gap);
        let r = Rect::new(x, self.area.y + self.area.h - self.used, w, self.h);
        self.in_row += 1;
        if self.in_row == self.cols {
            self.in_row = 0;
            self.used += self.gap;
        }
        r
    }

    /// Top of the stack so far (for placing content above).
    pub fn top(&self) -> f32 {
        let partial = if self.in_row > 0 { self.gap } else { 0.0 };
        self.area.y + self.area.h - self.used - partial
    }
}

/// Greedy word wrap to `max_w` pixels.
/// The text is translated first, so lines break where the player's language needs them.
pub fn wrap(s: &str, max_w: f32, size: f32) -> Vec<String> {
    let s = super::i18n::tr(s);
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        // Japanese and Chinese have no spaces: a line may break between any two
        // characters (punctuation stays with its neighbour).
        for (n, piece) in break_units(word).into_iter().enumerate() {
            let sep = if cur.is_empty() || n > 0 { "" } else { " " };
            let candidate = format!("{}{}{}", cur, sep, piece);
            if text_w(&candidate, size) > max_w && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = piece;
            } else {
                cur = candidate;
            }
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// True for Japanese / Chinese characters and their punctuation.
fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF)
}

/// Splits a space-free word where a line may break: before every CJK character, except
/// that closing marks (。、！) stay with the character before and opening ones (「（) with
/// the one after. A Latin word is one piece.
fn break_units(word: &str) -> Vec<String> {
    const CLOSING: &str = "。、，．！？：；」』）】〕〉》ー…々ぁぃぅぇぉっゃゅょァィゥェォッャュョ”’";
    const OPENING: &str = "「『（【〔〈《“‘";
    let mut out: Vec<String> = Vec::new();
    let mut glue_next = false;
    let mut prev_cjk = false;
    for c in word.chars() {
        let cjk = is_cjk(c) || CLOSING.contains(c) || OPENING.contains(c);
        let starts_piece = !out.is_empty() && !glue_next && !CLOSING.contains(c) && (cjk || prev_cjk);
        if out.is_empty() || starts_piece {
            out.push(String::new());
        }
        out.last_mut().unwrap().push(c);
        glue_next = OPENING.contains(c);
        prev_cjk = cjk;
    }
    out
}

/// Base UI unit (font size) for full-screen menus.
pub fn ui_unit() -> f32 {
    (screen_width().min(screen_height()) / 26.0).clamp(14.0, 48.0) * super::settings::ui_scale()
}

/// "a" or "an" for a following word ("an Iron Lance", "a Steel Sword").
pub fn a_or_an(word: &str) -> &'static str {
    match word.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

#[cfg(test)]
mod cjk_tests {
    use super::*;

    #[test]
    fn japanese_breaks_between_characters_but_keeps_punctuation() {
        assert_eq!(break_units("Kael"), vec!["Kael"]);
        assert_eq!(break_units("剣を、取れ。"), vec!["剣", "を、", "取", "れ。"]);
        assert_eq!(break_units("「はい」"), vec!["「は", "い」"]);
        assert_eq!(break_units("HP回復"), vec!["HP", "回", "復"]);
    }
}

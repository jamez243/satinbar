//! One screen: its two windows, the islands and whatever is open above them.
use crate::clips::Flight;
use crate::layout;
use crate::state::*;
use crate::surface::{lens_no, px, Cx, Lenses, Place, Surface};
use crate::ui::{Ctx, Spot};
use crate::views;
use crate::win;
use smooth_compose::painter::Shared;
use smooth_compose::parts::{Frame, Lens};
use smooth_compose::play::{Away, Carrier, Held, Touch};
use smooth_compose::{Backdrop, Bitmap, Gfx, Glass, GlassStyle, Layer, Shape, Thumbs};
use smooth_core::color::Color;
use smooth_core::config::{Backing, Corner, Edge, Fill, Island, StartAt, SwitcherAt, TrayDrop};
use smooth_core::layout::Seat;
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::taskbar::{strip_rect, Strip};
use smooth_platform::util::Monitor;
use smooth_platform::wins::Landing;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::RECT;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// The three buttons of a window together, in pixels at 100 % scaling.
const BUTTONS: f32 = 138.0;
/// How high they are at most.
const BUTTONS_HIGH: f32 = 48.0;

/// Pixels of an edge those buttons take on a screen. They follow its scaling, not the size chosen for the bar.
fn buttons(edge: Edge, scale: f32, whole: i32) -> i32 {
    ((if edge.upright() { BUTTONS_HIGH } else { BUTTONS } * scale).round() as i32).min(whole)
}

/// Something open on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    /// What it belongs to: an island, a button, the point of a click.
    pub from: Rect,
}

/// A window taken from the bar by its picture, on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub win: isize,
    /// The pointer, on the desktop, and where on the picture it holds it, in units of the interface.
    pub at: (i32, i32),
    pub grip: (f32, f32),
    /// The part of the desktop where letting go puts it back.
    pub home: Rect,
    /// Where it goes when it is let go now, if anywhere.
    pub to: Option<Landing>,
}

/// Whether a panel belongs to the pill as a whole.
pub fn of_pill(w: &What) -> bool {
    matches!(w, What::Home | What::Player | What::Code | What::Clips | What::Shot | What::Update | What::Ask)
}
/// Floats, but comes out of its button.
fn grown_out(st: &State, w: &What) -> bool {
    !in_the_middle(w) && !centred(st, w) && !matches!(w, What::Menu(_) | What::Tip(_) | What::Note | What::StartFolder(_))
}
/// Where something goes that is open. `grows`: the islands whose icons get larger under the pointer.
pub fn place_of(st: &State, sh: &Shared, ctx: Ctx, p: &Panel, grows: &[Rect]) -> Rect {
    let s = views::size(st, sh, ctx, &p.what);
    match &p.what {
        w if in_the_middle(w) => layout::middle(ctx, s),
        w if centred(st, w) => views::start::middle(st, ctx, s),
        What::StartFolder(_) => p.from.center(s.0, s.1),
        What::Note => p.from,
        What::Menu(_) => layout::at(st, ctx, p.from.x, p.from.y, s),
        // Magnified icons reach above the bar.
        What::Tip(_) => layout::above(st, ctx, p.from, s, if grows.iter().any(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
        _ => layout::above(st, ctx, p.from, s, 10.0),
    }
}

/// Start can open in the middle of the screen too.
fn centred(st: &State, w: &What) -> bool {
    *w == What::Start && st.cfg.search.start_at == StartAt::Middle
}
pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Welcome(_) | What::Switcher)
}

/// Room around the bar for its shadow, for magnified apps and for the light where the pointer calls it.
const REACH: f32 = 40.0;

/// Tie what is drawn to the edge of the window that stays where it is when the window gets larger or smaller.
fn pin(desk: &ContainerVisual, edge: Edge, m: &Monitor) -> Result<()> {
    let (x, y) = match edge {
        Edge::Bottom => (0.0, 1.0),
        Edge::Right => (1.0, 0.0),
        Edge::Top | Edge::Left => (0.0, 0.0),
    };
    desk.SetRelativeOffsetAdjustment(Vector3 { X: x, Y: y, Z: 0.0 })?;
    desk.SetOffset(Vector3 { X: -x * m.w as f32, Y: -y * m.h as f32, Z: 0.0 })
}

/// How much of the bar a screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Here,
    /// Only the pill, because it has something to say.
    Pill,
    /// Nothing of it, but there is a panel in the middle of the screen.
    Panel,
    /// Nothing at all, and the window is gone too.
    Gone,
}

/// What decides about that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The bar is not wanted right now.
    pub away: bool,
    /// The pointer called it back.
    pub revealed: bool,
    /// Something belonging to the bar is open.
    pub used: bool,
    pub middle: bool,
    pub news: bool,
}
impl Side {
    pub fn of(s: Scene) -> Side {
        match s {
            _ if !s.away || s.revealed || s.used => Side::Here,
            _ if s.news => Side::Pill,
            _ if s.middle => Side::Panel,
            _ => Side::Gone,
        }
    }
    pub fn shows(self, i: Island) -> bool {
        match self {
            Side::Here => true,
            Side::Pill => i == Island::Pill,
            Side::Panel | Side::Gone => false,
        }
    }
}

/// Whether the pill comes out to say something. Over a game or a video only the volume is worth it, and not
/// even that when a bar on another screen shows it.
pub fn worth_it(volume: bool, other: bool, full: bool, elsewhere: bool) -> bool {
    if full {
        volume && !elsewhere
    } else {
        volume || other
    }
}

#[derive(Default, Clone)]
pub struct Shown {
    pub panel: Option<Panel>,
    pub menu: Option<Panel>,
    pub tip: Option<Panel>,
    /// The colour preview outlives hover and the bar itself.
    pub picker: Option<Panel>,
    /// An island that is being dragged: on which screen, and where its middle is. On the others it only changes places.
    pub held: Option<(isize, Island, f32)>,
    pub cargo: Option<Cargo>,
    /// What has a window of its own.
    pub windows: Vec<Panel>,
}
impl Shown {
    pub fn window(&self, d: Desk) -> Option<&Panel> {
        self.windows.iter().find(|p| Desk::of(&p.what) == Some(d))
    }
    pub fn take_window(&mut self, d: Desk) -> Option<Panel> {
        let n = self.windows.iter().position(|p| Desk::of(&p.what) == Some(d))?;
        Some(self.windows.remove(n))
    }
}

/// The layers of a screen, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Menu,
    Note,
    Sheet,
    Pop,
    Bar(Island),
}

/// Room for the shadow around what has a window of its own.
pub const PAD: f32 = 48.0;
/// How often to ask again for the same strip. Explorer may have its reasons, and asking moves maximised windows.
const STRIP_TRIES: u8 = 5;

/// Whether to ask Explorer for the strip once more. It gets a few tries, and all of them again once the strip has held.
fn ask_again(tries: &mut u8, lost: bool) -> bool {
    *tries = if lost { tries.saturating_add(1) } else { 0 };
    lost && *tries <= STRIP_TRIES
}

pub struct Overlay {
    /// Not a screen but a window among others, with the settings or the chat in it. Then `m` is as large as it.
    pub desk: Option<Desk>,
    /// Put away: still there, but not to be seen.
    pub stowed: bool,
    pub m: Monitor,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    /// How much of the screen `show` covers, from the edge of the bar.
    reach: i32,
    pub edge: Edge,
    /// How far the bar reaches from the edge, in units of the interface.
    depth: f32,
    pub input: isize,
    pub input_bounds: (i32, i32, i32, i32),
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    /// A point of glass above the bar, see `feel`.
    feeler: SpriteVisual,
    /// One piece of glass from side to side, under the islands.
    band: Option<Glass>,
    /// A window fills this screen, up to the bar.
    pub filled: bool,
    /// The thin line where a hidden bar is, and its colour.
    line: Option<(Frame, Color)>,
    /// The islands, and what opens above them.
    bars: ContainerVisual,
    panels: ContainerVisual,
    touch: Touch,
    style: GlassStyle,
    wall: Option<Layer>,
    lens: Lenses,
    thumbs: Thumbs,
    thumbs_at: Option<Instant>,
    thumbs_for: Vec<(isize, Rect)>,
    strip: Option<Strip>,
    strip_tries: u8,
    pub bar: Vec<(Island, Surface)>,
    /// What takes each of them over the edge and back.
    carriers: Vec<(Island, Carrier)>,
    pop: Option<Surface>,
    /// The button it came out of and goes back to, and when it is all there.
    pop_from: Rect,
    pop_there: Instant,
    sheet: Option<Surface>,
    menu: Option<Surface>,
    note: Option<Surface>,
    tip: Option<Surface>,
    /// The picture under the pointer, and the outline and the shade of the place the window goes to.
    cargo: Option<Surface>,
    target: Option<[Frame; 2]>,
    leaving: Vec<(Surface, Option<Carrier>)>,
    /// Drag previews fading out after a drop, and when to remove them.
    fading_drags: Vec<(ContainerVisual, Instant)>,
    /// Only one screenshot can own the pill. Fading clipboard drags are independent.
    shot_flight: Option<ContainerVisual>,
    /// What is being dragged out of the stash.
    held: Option<Held>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    pub side: Side,
    /// The pill is out without the others, so it takes the middle of the screen.
    alone: bool,
    /// What was out of sight goes to its new place unseen.
    unseen: bool,
    /// Something is full screen here, and the edge belongs to it.
    kept_off: bool,
    /// Every click on this screen ends up with us.
    covers: bool,
    /// Pixels at the end of that edge which are left to the buttons of a window.
    spared: i32,
    /// What a tray icon has opened, while this is to stay below it.
    guest: isize,
    hide_at: Option<Instant>,
    /// The showing window is gone from the screen.
    out: bool,
}

impl Overlay {
    /// `covered`: something is full screen there, so it starts out of sight. `game`: as after `vanish`.
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor, covered: bool, game: bool) -> Result<Overlay> {
        let (show, input) = win::pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, m.scale * st.cfg.general.factor(&m.key), show, input, covered, game).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }
    /// A window of its own on this monitor: in the middle, or where it was.
    pub fn window(gfx: &Rc<Gfx>, st: &State, m: &Monitor, at: Option<(i32, i32)>, d: Desk) -> Result<Overlay> {
        let k = Self::window_scale(st, m, d);
        let (w, h) = (m.w as f32 / k, m.h as f32 / k);
        let (w, h) = match d {
            Desk::Settings => views::settings::fit(w, h),
            Desk::Chat => views::ask::fit(w, h),
        };
        let size = [w, h].map(|v| ((v + PAD * 2.0) * k).round() as i32);
        let (x, y) = kept_on(m, at.unwrap_or((m.x + (m.w - size[0]) / 2, m.y + (m.h - size[1]) / 2 - (12.0 * k) as i32)), size[0], (PAD * k) as i32);
        let m = Monitor { x, y, w: size[0], h: size[1], ..m.clone() };
        let (show, input) = win::own_pair(d.name(), m.x, m.y, m.w, m.h)?;
        let mut o = Self::inside(gfx, st, &m, k, show, input, false, false).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })?;
        (o.desk, o.side, o.kept_off) = (Some(d), Side::Panel, true);
        Ok(o)
    }
    /// How large everything in a window of its own is on this monitor.
    pub fn window_scale(st: &State, m: &Monitor, d: Desk) -> f32 {
        let k = m.scale * st.cfg.general.factor(&m.key);
        match d {
            Desk::Settings => k * views::settings::zoom(m.w as f32 / k, m.h as f32 / k),
            Desk::Chat => k,
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, scale: f32, show: isize, input: isize, covered: bool, game: bool) -> Result<Overlay> {
        let edge = st.cfg.bar.edge;
        let c = &gfx.compositor;
        // Not the topmost layer: live pictures of windows go above it.
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        root.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        target.SetRoot(&root)?;
        // Holds everything at its place on the screen, whatever the size of `show`.
        let desk = c.CreateContainerVisual()?;
        root.Children()?.InsertAtTop(&desk)?;
        pin(&desk, edge, m)?;
        let (bars, panels) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let touch = Touch::new(gfx, edge.turn((620.0 * scale, 150.0 * scale)), Self::glow(st))?;
        let feeler = c.CreateSpriteVisual()?;
        feeler.SetSize(Vector2 { X: 1.0, Y: 1.0 })?;
        desk.Children()?.InsertAtTop(&feeler)?;
        desk.Children()?.InsertAtTop(&touch.visual)?;
        desk.Children()?.InsertAtTop(&bars)?;
        desk.Children()?.InsertAtTop(&panels)?;
        let o = Overlay {
            desk: None,
            stowed: false,
            ctx: Ctx { apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale },
            m: m.clone(),
            scale,
            show,
            reach: m.h,
            edge,
            depth: layout::strip(st),
            input,
            input_bounds: (0, 0, 1, 1),
            gfx: gfx.clone(),
            _target: target,
            feeler,
            band: None,
            line: None,
            filled: false,
            bars,
            panels,
            touch,
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, Self::shadow(st), edge.inward(-1.0))?,
            wall: None,
            lens: [Lens::new(gfx)?, Lens::new(gfx)?, Lens::new(gfx)?],
            thumbs: Thumbs::new(show),
            thumbs_at: None,
            thumbs_for: vec![],
            strip: None,
            strip_tries: 0,
            bar: vec![],
            carriers: vec![],
            pop: None,
            pop_from: Rect::default(),
            pop_there: Instant::now(),
            sheet: None,
            menu: None,
            note: None,
            tip: None,
            cargo: None,
            target: None,
            leaving: vec![],
            fading_drags: vec![],
            shot_flight: None,
            held: None,
            region: vec![],
            side: if covered { Side::Gone } else { Side::Here },
            alone: false,
            unseen: false,
            kept_off: covered,
            covers: false,
            spared: 0,
            guest: 0,
            hide_at: None,
            out: false,
        };
        if !covered {
            win::visible(show, true);
        }
        if !game {
            win::visible(input, true);
        }
        Ok(o)
    }
    /// Where the icon of an app rests, in pixels of the desktop.
    pub fn icon(&self, id: &str) -> Option<[i16; 4]> {
        let bar = self.surface(Slot::Bar(Island::Apps)).filter(|_| self.side.shows(Island::Apps))?;
        let r = bar.page.out.sprites.iter().find(|s| s.key == id)?.r.offset(bar.rect.x, bar.rect.y);
        pixels(r, self.scale, (self.m.x, self.m.y))
    }
    /// How strong the shadows are, and how round.
    fn shadow(st: &State) -> (f32, f32) {
        (if st.pal.edge.is_some() { 0.0 } else { st.cfg.look.shadows / 100.0 } * if st.pal.dark { 1.0 } else { 0.55 }, st.cfg.look.corners / 100.0)
    }
    fn glow(st: &State) -> Color {
        st.pal.accent.alpha(0.55)
    }
    /// Pixels of the window as units of the interface.
    pub fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.scale, y as f32 / self.scale)
    }
    /// The keyboard on the screen covers this part of the desktop: everything moves above it.
    pub fn make_room(&mut self, keyboard: Option<(i32, i32, i32, i32)>) {
        let m = &self.m;
        let free = keyboard.map_or(m.h, |r| smooth_core::layout::above_keyboard((m.x, m.y, m.x + m.w, m.y + m.h), r));
        self.ctx.h = free as f32 / self.scale;
    }
    fn whole_screen(&self) -> (f32, f32) {
        (self.m.w as f32, self.m.h as f32)
    }
    /// A place on this screen as the bar sees it, in units of the interface.
    pub fn seat(&self, r: Rect) -> Seat {
        self.edge.seat((self.ctx.w, self.ctx.h), r)
    }
    /// Pixels of the desktop as units of the interface on this screen.
    pub fn desktop_point(&self, sx: i32, sy: i32) -> (f32, f32) {
        self.point(sx - self.m.x, sy - self.m.y)
    }
    /// Where along the bar a place on the desktop is.
    pub fn along(&self, (sx, sy): (i32, i32)) -> f32 {
        self.edge.turn(self.desktop_point(sx, sy)).0
    }
    /// How many pixels a place on the desktop is away from the edge of the bar.
    pub fn off_edge(&self, (sx, sy): (i32, i32)) -> i32 {
        self.edge.seat(self.whole_screen(), rect((sx - self.m.x) as f32, (sy - self.m.y) as f32, 0.0, 0.0)).off as i32
    }
    /// The other way round: a point, and the rectangle it is in.
    pub fn on_desktop(&self, at: (f32, f32), r: Rect) -> (i32, i32, RECT) {
        let point = |x: f32, y: f32| (self.m.x + (x * self.scale).round() as i32, self.m.y + (y * self.scale).round() as i32);
        let ((x, y), (left, top), (right, bottom)) = (point(at.0, at.1), point(r.x, r.y), point(r.right(), r.bottom()));
        (x, y, RECT { left, top, right, bottom })
    }

    /// Glass made of a blurred picture of the wallpaper; `None` for live blur or a plain colour.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let backdrop = match wall {
            _ if solid => Backdrop::Solid,
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                Backdrop::Wallpaper(brush)
            }
            None => Backdrop::Live,
        };
        self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, Self::shadow(st), self.edge.inward(-1.0))?;
        self.feel(st)?;
        let mut done = Ok(());
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.note, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            // As in `refresh`, one that fails does not keep the others from it.
            done = done.and(s.redo(&cx, &self.style));
        }
        if let Some(b) = &self.band {
            b.style(&self.style, &st.pal.of_bar())?;
        }
        self.target = None;
        if let Some((l, _)) = self.line.take() {
            self.bars.Children()?.Remove(&l.visual)?;
        }
        done.and(self.touch.tint(Self::glow(st)))
    }
    /// How far down the open panel is.
    pub fn scrolled(&self) -> Option<f32> {
        [&self.sheet, &self.pop].into_iter().flatten().find_map(|s| s.scrolled())
    }
    /// Keep maximised windows off the bar.
    pub fn reserve(&mut self, st: &State, on: bool) {
        if !on {
            self.forget_strip();
            return;
        }
        let deep = (layout::strip(st) * self.scale).round() as i32;
        self.strip.get_or_insert_with(|| Strip::new(self.show, win::STRIP)).set(&self.m, self.edge, deep);
    }
    /// Reserve the strip again if Explorer dropped it from this screen's work area. As a new one, since the old one may still
    /// be on Explorer's list without counting.
    pub fn check_strip(&mut self, st: &State) {
        // With several screens Explorer takes seconds for all of them. A strip it has not come to yet is not lost.
        if self.strip.is_none() || !smooth_platform::taskbar::calm(Duration::from_secs(1)) {
            return;
        }
        let deep = (layout::strip(st) * self.scale).round() as i32;
        let Some(work) = smooth_platform::taskbar::work_area(self.m.id) else { return };
        if ask_again(&mut self.strip_tries, smooth_platform::taskbar::strip_uncovered(work, &self.m, self.edge, deep)) {
            self.strip = None;
            self.reserve(st, true);
        }
    }
    /// The part of the monitor the bar needs, down to the edge: `left, top, right, bottom`.
    pub fn area(&self, st: &State) -> (i32, i32, i32, i32) {
        let deep = if st.cfg.bar.backing == Backing::Always { layout::strip(st) } else { views::bar::pill_height(st) + layout::margin(st) };
        let r = strip_rect(&self.m, self.edge, (deep * self.scale).round() as i32);
        (r.left, r.top, r.right, r.bottom)
    }
    pub fn forget_strip(&mut self) {
        self.strip = None;
        self.strip_tries = 0;
    }

    /// The bar is one piece now. What is full screen has nothing of the kind next to it.
    fn whole(&self, st: &State) -> bool {
        let wanted = match st.cfg.bar.backing {
            Backing::Off => false,
            Backing::Filled => self.filled,
            Backing::Always => !self.kept_off,
        };
        wanted && self.side == Side::Here
    }
    /// All that is kept free for the bar, in pixels: exactly as deep as `reserve` has it, or a line of the desktop would show.
    /// `over`: so much larger on all sides but the one towards the windows.
    fn band_place(&self, st: &State, over: f32) -> Rect {
        let (all, deep) = (self.whole_screen(), (layout::strip(st) * self.scale).round());
        self.edge.place(all, Seat { at: -over, len: self.edge.turn(all).0 + 2.0 * over, off: -over, deep: deep + over })
    }
    /// Is this point, in units of the interface, on the bar while that is one piece? There may be no island there.
    pub fn on_band(&self, st: &State, x: f32, y: f32) -> bool {
        self.whole(st) && self.band_place(st, 0.0).contains(x * self.scale, y * self.scale)
    }
    /// Live glass is blurred together with what lies around it, but only as far as there is glass in the same window. The
    /// islands would get brighter or darker whenever something opens above them, so a point of it lies there at all times.
    fn feel(&self, st: &State) -> Result<()> {
        let live = matches!(self.style.backdrop, Backdrop::Live) && self.side == Side::Here;
        if live {
            let (all, off) = (self.whole_screen(), (layout::strip(st) + REACH - 2.0) * self.scale);
            let r = self.edge.place(all, Seat { at: self.edge.turn(all).0 / 2.0, off, ..Default::default() });
            self.feeler.SetOffset(Vector3 { X: r.x.round(), Y: r.y.round(), Z: 0.0 })?;
            if let (Err(_), Ok(b)) = (self.feeler.Brush(), self.gfx.compositor.CreateHostBackdropBrush()) {
                self.feeler.SetBrush(&b)?;
            }
        }
        self.feeler.SetIsVisible(live)
    }
    /// One strip of glass with everything on it, or a piece for each island.
    fn unite(&mut self, st: &State, motion: Motion, held: Option<Island>) -> Result<()> {
        let (whole, time) = (self.whole(st), motion.popover());
        if whole && self.band.is_none() {
            let b = Glass::new(&self.gfx, (self.m.w as f32, self.m.h as f32))?;
            b.style(&self.style, &st.pal.of_bar())?;
            b.flat()?;
            self.bars.Children()?.InsertAtBottom(&b.root)?;
            self.band = Some(b);
        }
        if let Some(b) = &self.band {
            // Past the edges of the screen, so that its rim only shows towards the windows.
            b.move_to(Shape { rect: self.band_place(st, 4.0), radius: 0.0 }, None)?;
            match (whole, b.visible()) {
                (true, false) => b.fade_in(time)?,
                (false, true) => b.fade_out(time)?,
                _ => {}
            }
        }
        // Islands that are leaving stay as they are.
        if self.side != Side::Gone {
            for (i, s) in &self.bar {
                // A panel, a message that reaches out of the strip and what hangs on the pointer have glass of their own.
                let flat = matches!(s.what, What::Island(_)) && s.rect.h <= views::bar::pill_height(st) + 0.1 && st.cfg.bar.skin(*i).fill == Fill::Glass && held != Some(*i);
                s.glass.bare(whole && flat, time)?;
            }
        }
        Ok(())
    }

    /// Leave a thin line where the bar went, or take it away. The window stays with it.
    fn trace(&mut self, st: &State, motion: Motion) -> Result<()> {
        let (wanted, time) = (st.cfg.bar.line && !self.kept_off, motion.popover());
        if self.side == Side::Gone {
            if !wanted {
                self.hide_at = self.hide_at.or((!self.out).then(|| Instant::now() + time));
            } else if self.out {
                self.wake();
            } else {
                self.hide_at = None;
            }
        }
        if !wanted || self.side == Side::Here {
            return self.line.as_ref().map_or(Ok(()), |l| l.0.hide(time));
        }
        // The island that would turn amber is away, so the line does.
        let color = if st.alerts(self.m.id) { st.pal.warn } else { st.pal.accent.alpha(0.8) };
        if self.line.is_none() {
            let f = Frame::new(&self.gfx, (self.m.w as f32, self.m.h as f32), 0.0, color)?;
            self.bars.Children()?.InsertAtBottom(&f.visual)?;
            self.line = Some((f, color));
        }
        let Some((line, was)) = &mut self.line else { return Ok(()) };
        if std::mem::replace(was, color) != color {
            line.color(&self.gfx, color)?;
        }
        // Where the pill comes out.
        const SIZE: (f32, f32) = (120.0, 3.0);
        let place = Seat { at: layout::alone(st, self.ctx, SIZE.0), len: SIZE.0, off: SIZE.1, deep: SIZE.1 };
        line.go(px(self.edge.place((self.ctx.w, self.ctx.h), place), self.scale), SIZE.1 * self.scale / 2.0, None, time)
    }

    /// Bring everything on this screen in line with the state.
    pub fn refresh(&mut self, st: &State, motion: Motion, shown: &Shown, dirty: u64) -> Result<()> {
        if let Some(d) = self.desk {
            return self.refresh_window(st, motion, shown.window(d), dirty);
        }
        let sh = self.gfx.shared.clone();
        let mine = |p: &Option<Panel>| p.clone().filter(|p| p.monitor == self.m.id);
        let (mut panel, menu, tip) = (mine(&shown.panel), mine(&shown.menu), mine(&shown.picker).or_else(|| mine(&shown.tip)));
        let card = self.card(st).map(|c| Panel { what: What::Note, monitor: self.m.id, from: layout::corner(st, self.ctx, c, views::size(st, &sh, self.ctx, &What::Note)) });
        let edge = self.edge;
        let mut places = layout::islands(st, &sh, &mut self.ctx);
        // What belongs to a button is above it, wherever the button has gone.
        if let Some(p) = &mut panel {
            let at = |i: Island| places.iter().find(|p| p.0 == i).map(|p| p.1);
            let from = match p.what.clone() {
                What::Start if st.cfg.search.start_at == StartAt::Pill => at(Island::Pill),
                What::Start => at(Island::Apps).map(|r| views::bar::start_button(st, r)),
                // Out of whichever of the two it was opened from.
                What::Ask => at(Island::Chat).filter(|r| r.x < p.from.right() && p.from.x < r.right()).or_else(|| at(Island::Pill)),
                w if of_pill(&w) => at(Island::Pill),
                What::Weather => at(Island::Weather).or_else(|| at(Island::Status)),
                What::Calendar => at(Island::Status).filter(|r| r.x < p.from.right() && p.from.x < r.right()),
                What::Widget(i) if i != Island::Apps => at(i),
                What::Quick(_) => at(Island::Status),
                What::Folder(n) => at(views::bar::folder_home(st, n)).map(|r| views::bar::folder_button(st, self.ctx, r, n)),
                _ => None,
            };
            p.from = from.unwrap_or(p.from);
        }
        if self.alone && st.cfg.bar.side(Island::Pill) == smooth_core::layout::Side::Center {
            if let Some(p) = places.iter_mut().find(|p| p.0 == Island::Pill) {
                p.1 = edge.slide(p.1, layout::alone(st, self.ctx, edge.turn((p.1.w, p.1.h)).0));
            }
        }
        let held = shown.held.filter(|h| h.0 == self.m.id).map(|h| (h.1, h.2));
        if let Some((i, at)) = held {
            if let Some(p) = places.iter_mut().find(|p| p.0 == i) {
                let (len, all) = (edge.turn((p.1.w, p.1.h)).0, edge.turn((self.ctx.w, self.ctx.h)).0);
                p.1 = edge.slide(p.1, (at - len / 2.0).clamp(0.0, (all - len).max(0.0)));
            }
        }
        self.depth = layout::strip(st);
        if self.whole(st) {
            let (x, y) = edge.inward(-layout::sink(st));
            for (_, r) in places.iter_mut().filter(|p| p.1.h <= views::bar::pill_height(st) + 0.1) {
                *r = r.offset(x, y);
            }
        }
        // The point of a place that is closest to the edge.
        let grow = edge.anchor();
        let foot = |r: Rect| (r.x + r.w * grow.0, r.y + r.h * grow.1);
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let first = self.bar.is_empty();
        let unseen = std::mem::take(&mut self.unseen);

        // One island that cannot be painted must not take the others with it: each one stays known, or it could never be
        // taken away again. The first thing that went wrong is told at the end.
        let mut failed = Ok(());
        let mut note = |r: Result<()>| {
            if failed.is_ok() {
                failed = r;
            }
        };
        let shut = false;
        let mut old = std::mem::take(&mut self.bar);
        for (i, r) in &places {
            let what = What::Island(*i);
            match old.iter().position(|b| b.0 == *i) {
                Some(k) => {
                    let (_, mut s) = old.remove(k);
                    let held = held.is_some_and(|h| h.0 == *i);
                    // Growing swings a little, going back does not.
                    let spring = match () {
                        _ if held || unseen => None,
                        _ if r.w <= s.rect.w && r.h <= s.rect.h => motion.retreat(),
                        _ => motion.panel(),
                    };
                    let mut update = || -> Result<()> {
                        let painted = s.update(&cx, &what, *r, dirty, spring);
                        if held {
                            s.glass.lift((0.0, 0.0), motion.feedback())?;
                            s.glass.swell(None, motion.feedback())?;
                            // It passes above the others.
                            if let Some((_, c)) = self.carriers.iter().find(|c| c.0 == *i) {
                                self.bars.Children()?.Remove(&c.visual)?;
                                self.bars.Children()?.InsertAtTop(&c.visual)?;
                            }
                        }
                        if *i == Island::Apps {
                            s.page.turn(&cx, panel.as_ref().is_some_and(|p| p.what == What::Start))?;
                        }
                        painted
                    };
                    note(update());
                    self.bar.push((*i, s));
                }
                None => {
                    // Over the edge, as when it comes alone, once the others have begun to make room.
                    let slides = *i == Island::Pill && what == What::Island(*i);
                    let make = || -> Result<(Surface, Carrier)> {
                        let s = Surface::new(&cx, &self.style, size, &what, *r, grow)?;
                        let c = Carrier::new(&self.gfx, &s.glass)?;
                        self.bars.Children()?.InsertAtTop(&c.visual)?;
                        Ok((s, c))
                    };
                    let enter = |s: &Surface, c: &Carrier| -> Result<()> {
                        if first || slides || !self.side.shows(*i) {
                            c.stow()?;
                            s.glass.show()?;
                            if !first && self.side.shows(*i) {
                                c.enter(self.away(st, *r, 0.0, 0.5), motion.emerge(0.4), motion.content_out(), motion.content_out())?;
                            }
                            return Ok(());
                        }
                        let from = if *i == Island::Pill { (foot(*r).0 * self.scale, foot(*r).1 * self.scale) } else { px(*r, self.scale).center_point() };
                        s.glass.pop_in(from, motion.popover())
                    };
                    match make() {
                        Ok((s, c)) => {
                            note(enter(&s, &c));
                            self.carriers.push((*i, c));
                            self.bar.push((*i, s));
                        }
                        Err(e) => note(Err(e)),
                    }
                }
            }
        }
        if shut {
            self.freshen();
        }
        for (i, s) in old {
            note(s.glass.pop_out(motion.popover()));
            let c = self.carriers.iter().position(|c| c.0 == i).map(|k| self.carriers.remove(k).1);
            if let (Island::Pill, Some(c)) = (i, &c) {
                note(c.leave(self.away(st, s.rect, 0.0, 0.72), motion.sink(), Duration::ZERO, motion.popover(), None));
            }
            self.leaving.push((s, c));
        }

        self.unite(st, motion, held.map(|h| h.0))?;
        self.trace(st, motion)?;
        self.feel(st)?;
        if first {
            self.carry(st, motion, None, |i| self.side.shows(i).then_some(true));
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };

        // What floats: at most one popover, one sheet, one menu, one tooltip.
        let floating = |p: &Option<Panel>, sheet: bool| p.clone().filter(|p| in_the_middle(&p.what) == sheet);
        let grows: Vec<Rect> = places.iter().filter(|i| lens_no(i.0).is_some() && st.cfg.bar.skin(i.0).zoom).map(|i| i.1).collect();
        let at_bar = st.cfg.switcher.place == SwitcherAt::Bar && panel.as_ref().is_some_and(|p| p.what == What::Switcher);
        let rect_of = |p: &Panel| place_of(st, &sh, cx.ctx, p, &grows);
        // Start itself stays where it is. Its folder gets the sheet above it.
        let mut sheet = floating(&panel, true);
        let mut folder_icon = None;
        if let Some(p) = panel.as_ref().filter(|p| p.what == What::Start) {
            if let Some(f) = st.start_folder() {
                sheet = Some(Panel { what: What::StartFolder(f.id), monitor: p.monitor, from: rect_of(p) });
            }
            // On close, the state no longer carries the id but the retiring sheet still does.
            let change = sheet.as_ref().map(|p| &p.what).xor(self.sheet.as_ref().map(|s| &s.what));
            if let Some(What::StartFolder(id)) = change {
                let parent = self.surface(Slot::Pop);
                folder_icon = parent.and_then(|s| s.folder_icon(*id, crate::views::start::icon_size(st, false), self.scale));
            }
        }
        let popover = floating(&panel, false);
        let way = if popover.as_ref().is_some_and(|p| centred(st, &p.what)) { (0.5, 0.5) } else { grow };
        if let Some(p) = popover.as_ref() {
            self.pop_from = p.from;
            if self.pop.is_none() {
                self.pop_there = Instant::now() + motion.popover() * 2;
            }
        }
        let from = self.pop_from;
        let slots = [
            (&mut self.pop, popover, way),
            (&mut self.sheet, sheet, if at_bar { grow } else { (0.5, 0.5) }),
            // It opens to where one reads on.
            (&mut self.menu, menu, (st.rtl as u8 as f32, 0.0)),
            (&mut self.note, card, (0.5, 0.5)),
            (&mut self.tip, tip, grow),
        ];
        for (slot, want, anchor) in slots {
            match (slot.as_mut(), want) {
                (Some(s), Some(p)) => {
                    let r = rect_of(&p);
                    let jump = matches!(p.what, What::Menu(_)) && s.what != p.what;
                    // From one app to the next the pointer is waiting for the pictures.
                    let quick = s.what == p.what || matches!((&s.what, &p.what), (What::Windows(_), What::Windows(_)));
                    note(s.update(&cx, &p.what, r, dirty, if jump { None } else { motion.follow().filter(|_| quick).or(motion.panel()) }));
                }
                (None, Some(p)) => {
                    let r = rect_of(&p);
                    if matches!(p.what, What::StartFolder(_)) {
                        let mut make = || -> Result<Surface> {
                            let s = match self.leaving.iter().position(|(s, _)| s.what == p.what) {
                                Some(i) => {
                                    let mut s = self.leaving.remove(i).0;
                                    self.panels.Children()?.Remove(&s.glass.root)?;
                                    s.update(&cx, &p.what, r, views::topic::ALL, motion.panel())?;
                                    s
                                }
                                None => Surface::new(&cx, &self.style, size, &p.what, r, anchor)?,
                            };
                            self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                            s.unfold(&cx, folder_icon)?;
                            Ok(s)
                        };
                        match make() {
                            Ok(s) => *slot = Some(s),
                            Err(e) => note(Err(e)),
                        }
                        continue;
                    }
                    let make = || -> Result<Surface> {
                        let s = Surface::new(&cx, &self.style, size, &p.what, r, anchor)?;
                        // A notification must not cover what somebody has opened.
                        let all = self.panels.Children()?;
                        if p.what == What::Note {
                            all.InsertAtBottom(&s.glass.root)?
                        } else {
                            all.InsertAtTop(&s.glass.root)?
                        }
                        Ok(s)
                    };
                    let s = match make() {
                        Ok(s) => s,
                        Err(e) => {
                            note(Err(e));
                            continue;
                        }
                    };
                    if grown_out(st, &p.what) {
                        note(s.grow(&cx, p.from));
                        *slot = Some(s);
                        continue;
                    }
                    let at = match &p.what {
                        What::Menu(_) => (p.from.x, p.from.y),
                        _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
                        What::Switcher => foot(r),
                        _ => edge.turn((edge.turn(p.from.center_point()).0, edge.turn(foot(r)).1)),
                    };
                    // Alt+Tab has waited already, and somebody is waiting for it.
                    let time = if p.what == What::Switcher { motion.popover().mul_f32(0.4) } else { motion.popover() };
                    note(s.glass.pop_in((at.0 * self.scale, at.1 * self.scale), time));
                    *slot = Some(s);
                }
                (Some(_), None) => {
                    let s = slot.take().unwrap();
                    note(match &s.what {
                        What::StartFolder(_) => s.fold(motion, folder_icon),
                        w if grown_out(st, w) => s.shrink(&cx, from),
                        _ => s.glass.pop_out(motion.popover().mul_f32(0.8)),
                    });
                    self.leaving.push((s, None));
                }
                (None, None) => {}
            }
        }
        note(self.haul(st, motion, shown.cargo.as_ref(), dirty));
        if self.cargo.is_none() {
            self.pictures(motion);
        }
        self.mask(st);
        failed
    }

    /// The corner of this screen that a notification shows in now, if it has a card.
    pub fn card(&self, st: &State) -> Option<Corner> {
        st.card(self.m.id).filter(|_| !self.kept_off || st.cfg.alerts.over_full)
    }

    fn refresh_window(&mut self, st: &State, motion: Motion, want: Option<&Panel>, dirty: u64) -> Result<()> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let r = self.ctx_rect();
        match (self.sheet.as_mut(), want) {
            (Some(s), Some(p)) => s.update(&cx, &p.what, r, dirty, None)?,
            (None, Some(p)) => {
                let s = Surface::new(&cx, &self.style, (self.m.w as f32, self.m.h as f32), &p.what, r, (0.5, 0.5))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.pop_in(px(r, self.scale).center_point(), motion.popover())?;
                self.sheet = Some(s);
            }
            (Some(_), None) => {
                let s = self.sheet.take().unwrap();
                s.glass.pop_out(motion.popover().mul_f32(0.8))?;
                self.leaving.push((s, None));
            }
            (None, None) => {}
        }
        self.mask(st);
        Ok(())
    }
    fn ctx_rect(&self) -> Rect {
        rect(PAD, PAD, self.ctx.w - PAD * 2.0, self.ctx.h - PAD * 2.0)
    }
    /// Whether a window has closed and finished leaving.
    pub fn done(&self) -> bool {
        self.desk.is_some() && self.sheet.is_none() && self.leaving.is_empty()
    }
    /// Can it be dragged by this point? By its heading, and by what is free in the list on the left.
    pub fn handle(&self, x: f32, y: f32) -> bool {
        let r = self.ctx_rect();
        let (head, side) = match self.desk {
            Some(Desk::Settings) => (66.0, views::settings::NAV),
            Some(Desk::Chat) => views::ask::HANDLE,
            None => return false,
        };
        r.contains(x, y) && (y < r.y + head || x < r.x + side)
    }
    /// How far a place on the desktop is from the corner of the window, for `shift` to keep it there.
    pub fn grip(&self, at: (i32, i32)) -> (i32, i32) {
        apart(&self.m, at)
    }
    /// Move the window. Its heading stays on a screen, or nobody could take it back.
    pub fn shift(&mut self, x: i32, y: i32, on: &Monitor) {
        let (x, y) = kept_on(on, (x, y), self.m.w, (PAD * self.scale) as i32);
        if (x, y) != (self.m.x, self.m.y) {
            (self.m.x, self.m.y) = (x, y);
            win::shift([(self.show, (x, y)), (self.input, self.input_at())]);
        }
    }
    /// The picture of a carried window, if any of it is on this screen.
    fn carried(&self, c: &Cargo) -> Option<Rect> {
        let (x, y) = self.point(c.at.0 - self.m.x, c.at.1 - self.m.y);
        let (w, h) = views::widgets::PREVIEW;
        let r = rect(x - c.grip.0, y - c.grip.1, w, h);
        (r.right() > 0.0 && r.x < self.ctx.w && r.bottom() > 0.0 && r.y < self.ctx.h).then_some(r)
    }
    pub fn concerns(&self, c: &Cargo) -> bool {
        c.to.is_some_and(|l| l.monitor == self.m.id) || self.carried(c).is_some()
    }
    /// The pointer moves with a window, or without one again. Screens next to each other each show
    /// their part of the picture.
    pub fn haul(&mut self, st: &State, motion: Motion, cargo: Option<&Cargo>, dirty: u64) -> Result<()> {
        if self.desk.is_some() || cargo.is_none() && self.cargo.is_none() && self.target.is_none() {
            return Ok(());
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let card = cargo.and_then(|c| Some((What::Carried(c.win), self.carried(c)?)));
        match (self.cargo.as_mut(), &card) {
            (Some(s), Some((what, r))) => s.update(&cx, what, *r, dirty, None)?,
            (None, Some((what, r))) => {
                // At once: it takes the place of what the pointer was on.
                let s = Surface::new(&cx, &self.style, size, what, *r, (0.0, 0.0))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                let shown = s.glass.show();
                self.cargo = Some(s);
                shown?;
            }
            (Some(_), None) => {
                let s = self.cargo.take().unwrap();
                let gone = s.glass.pop_out(motion.popover());
                self.leaving.push((s, None));
                self.thumbs.clear();
                self.thumbs_for.clear();
                gone?;
            }
            (None, None) => {}
        }
        if self.cargo.is_some() {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }

        let k = self.scale;
        let to = cargo.and_then(|c| c.to).filter(|l| l.monitor == self.m.id).map(|l| l.seen.offset(-self.m.x as f32, -self.m.y as f32).inset(3.0 * k, 3.0 * k));
        match (to, &self.target) {
            (Some(to), t) => {
                if t.is_none() {
                    let accent = st.pal.accent;
                    let f = [Frame::new(&self.gfx, size, (2.0 * k).round(), accent)?, Frame::new(&self.gfx, size, 0.0, accent.alpha(0.12))?];
                    for f in &f {
                        self.panels.Children()?.InsertAtBottom(&f.visual)?;
                    }
                    self.target = Some(f);
                }
                for f in self.target.iter().flatten() {
                    // It opens out of the picture.
                    if let (None, Some((_, r))) = (f.at(), &card) {
                        f.go(px(*r, k), 15.0 * k, None, motion.popover())?;
                    }
                    f.go(to, 11.0 * k, motion.follow(), motion.popover())?;
                }
            }
            (None, Some(t)) => {
                for f in t {
                    f.hide(motion.popover())?;
                }
            }
            (None, None) => {}
        }
        Ok(())
    }
    /// The open popover and what is between it and the edge, on the desktop.
    pub fn nest(&self) -> Option<Rect> {
        let s = self.seat(self.pop.as_ref()?.rect);
        let r = self.edge.place((self.ctx.w, self.ctx.h), Seat { off: 0.0, deep: s.far(), ..s });
        Some(px(r, self.scale).offset(self.m.x as f32, self.m.y as f32))
    }
    /// Drop the thumbnail composition device after a display or graphics reset and refresh any open preview.
    pub fn recover_thumbs(&mut self) {
        self.thumbs.recover();
        self.thumbs_for.clear();
        let list = self.wanted_pictures();
        if list.is_empty() {
            self.thumbs_at = None;
        } else {
            self.thumbs_for = list;
            self.thumbs_at = Some(Instant::now());
        }
    }
    /// After the screen was off: nothing may be left halfway.
    pub fn settle(&self) {
        for s in self.bar.iter().map(|b| &b.1).chain([&self.pop, &self.sheet, &self.menu, &self.note, &self.tip, &self.cargo].into_iter().flatten()) {
            let _ = s.glass.settle();
        }
    }
    /// Rebuild thumbnails only when their composition device has been lost.
    pub fn check_thumbs(&mut self) {
        if !self.thumbs.healthy() {
            self.recover_thumbs();
        }
    }
    /// Live pictures of windows belong to the compositor, not to our glass, so they are placed by hand. They
    /// cannot travel with it: they go when it sets out, and come when it is there.
    fn pictures(&mut self, motion: Motion) {
        let list = self.wanted_pictures();
        let now = Instant::now();
        let there = self.pop.as_ref().map_or(Duration::ZERO, |s| s.glass.left(now)).max(self.pop_there.saturating_duration_since(now));
        let delay = if self.sheet.is_some() { motion.content_out() / 2 } else { motion.popover().max(there) };
        match plan_thumbs(&list, self.thumbs.shows(&list), self.thumbs_at, &self.thumbs_for, now, delay) {
            ThumbPlan::Clear => {
                self.thumbs.clear();
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Shown => {
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Keep => {}
            ThumbPlan::Wait(at) => {
                if !self.thumbs.any(&list) {
                    // The windows of another app, whose panel this was a moment ago.
                    self.thumbs.clear();
                }
                self.thumbs_for = list;
                self.thumbs_at = Some(at);
            }
        }
    }
    fn wanted_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        [&self.sheet, &self.pop, &self.cargo].into_iter().flatten().flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(r.offset(s.rect.x, s.rect.y), k)))).collect()
    }

    /// How thick the part of a hidden bar is that waits for the pointer.
    fn strip(&self) -> i32 {
        (2.0 * self.scale).round().max(2.0) as i32
    }

    /// Where on the desktop the window goes that takes the clicks.
    fn input_at(&self) -> (i32, i32) {
        (self.m.x + self.input_bounds.0, self.m.y + self.input_bounds.1)
    }
    /// Take clicks exactly where there is glass.
    fn mask(&mut self, st: &State) {
        let k = self.scale;
        let mut v: Vec<_> = vec![];
        if self.covers {
            v.push((0, 0, self.m.w, self.m.h, 0));
        }
        if self.side != Side::Here && !self.kept_off {
            // A thread at the edge brings the bar back.
            let r = strip_rect(&Monitor { x: 0, y: 0, ..self.m.clone() }, self.edge, self.strip());
            v.push(match self.edge {
                Edge::Right => (r.left, r.top + self.spared, r.right, r.bottom, 0),
                _ => (r.left, r.top, r.right - self.spared, r.bottom, 0),
            });
        }
        if self.whole(st) {
            let r = self.band_place(st, 0.0);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        let resting: Vec<Rect> = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| self.to_the_edge(st, b.1.rect)).collect();
        for r in resting {
            let r = px(r, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        for s in self.bar.iter().filter(|b| self.side.shows(b.0)).map(|b| &b.1).chain([&self.pop, &self.sheet, &self.note, &self.menu].into_iter().flatten()) {
            let r = px(s.rect, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(st, &s.what, (s.rect.w, s.rect.h)) * k) as i32));
        }
        if v != self.region {
            let bounds = smooth_core::layout::input_bounds(&v, self.m.w, self.m.h);
            if bounds != self.input_bounds {
                self.input_bounds = bounds;
                let (x, y) = self.input_at();
                win::place(self.input, x, y, bounds.2, bounds.3);
            }
            win::region(self.input, (bounds.0, bounds.1), &v);
            self.region = v;
        }
    }

    /// The part between the middle of an island and the edge of the screen. It belongs to the island
    /// too: the edge is easy to hit, and the pointer is there when it has called the bar. The first and the last one
    /// have all of their corner.
    fn to_the_edge(&self, st: &State, r: Rect) -> Rect {
        let (screen, margin) = ((self.ctx.w, self.ctx.h), st.cfg.bar.distance + 1.0);
        let (s, whole) = (self.seat(r), self.edge.turn(screen).0);
        let (mut from, mut to, deep) = (s.at, s.end(), s.off + s.deep / 2.0);
        if from < margin {
            from = 0.0;
        }
        if to > whole - margin {
            to = whole;
        }
        self.edge.place(screen, Seat { at: from, len: to - from, off: 0.0, deep })
    }

    /// The places whose list changed under its chrome since anyone asked.
    pub fn swapped(&mut self) -> Vec<Slot> {
        let mut out = vec![];
        for (i, s) in &mut self.bar {
            if std::mem::take(&mut s.swapped) {
                out.push(Slot::Bar(*i));
            }
        }
        for (slot, s) in [(Slot::Pop, &mut self.pop), (Slot::Sheet, &mut self.sheet), (Slot::Menu, &mut self.menu), (Slot::Note, &mut self.note)] {
            if let Some(s) = s {
                if std::mem::take(&mut s.swapped) {
                    out.push(slot);
                }
            }
        }
        for s in [&mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.swapped = false;
        }
        out
    }
    pub fn surface(&self, s: Slot) -> Option<&Surface> {
        match s {
            Slot::Menu => self.menu.as_ref(),
            Slot::Note => self.note.as_ref(),
            Slot::Sheet => self.sheet.as_ref(),
            Slot::Pop => self.pop.as_ref(),
            Slot::Bar(i) => self.bar.iter().find(|b| b.0 == i).map(|b| &b.1),
        }
    }
    /// Do something to a surface that may paint.
    pub fn with<R>(&mut self, st: &State, motion: Motion, s: Slot, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let surface = match s {
            Slot::Menu => self.menu.as_mut(),
            Slot::Note => self.note.as_mut(),
            Slot::Sheet => self.sheet.as_mut(),
            Slot::Pop => self.pop.as_mut(),
            Slot::Bar(i) => self.bar.iter_mut().find(|b| b.0 == i).map(|b| &mut b.1),
        }?;
        Some(f(&cx, surface))
    }
    /// Where a tray icon goes that is let go at this point. `pinned`: it was taken from the bar.
    pub fn tray_drop(&self, st: &State, (x, y): (f32, f32), key: &str, pinned: bool) -> TrayDrop {
        // Open panels are not the bar, even where they lie on it.
        let panels = [&self.menu, &self.sheet, &self.pop].into_iter().flatten().chain(self.bar.iter().map(|b| &b.1).filter(|s| !matches!(s.what, What::Island(_))));
        if let Some(s) = panels.into_iter().find(|s| s.rect.contains(x, y)) {
            let over = s.page.out.spots.iter().find(|p| p.drag.is_some() && p.r.inset(-2.0, -2.0).offset(s.rect.x, s.rect.y).contains(x, y));
            return over.and_then(|p| p.drag.clone()).map_or(TrayDrop::Keep, TrayDrop::Among);
        }
        let islands = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| b.1.rect);
        let Some(all) = islands.reduce(|a, r| rect(a.x.min(r.x), a.y.min(r.y), a.right().max(r.right()) - a.x.min(r.x), a.bottom().max(r.bottom()) - a.y.min(r.y))) else { return TrayDrop::Keep };
        if !all.inset(-12.0, -12.0).contains(x, y) {
            return if pinned { TrayDrop::Out } else { TrayDrop::Keep };
        }
        let others: Vec<&String> = st.cfg.bar.tray_pins.iter().filter(|k| *k != key && st.tray.iter().any(|t| t.available() && t.pin_key == **k)).collect();
        // Without pins there is no place of their own yet, so the whole bar takes it.
        if others.is_empty() {
            return if pinned { TrayDrop::Keep } else { TrayDrop::Pin(None) };
        }
        let Some(tray) = self.surface(Slot::Bar(Island::Tray)).filter(|s| s.rect.inset(-14.0, -14.0).contains(x, y)) else { return TrayDrop::Keep };
        // The gap for the one on the pointer does not count.
        let along = |p: (f32, f32)| self.edge.turn(p).0 * if layout::mirrored(st) { -1.0 } else { 1.0 };
        let centres = tray.page.out.spots.iter().filter_map(|p| Some((p.drag.as_ref()?, along(p.r.offset(tray.rect.x, tray.rect.y).center_point())))).filter(|p| p.0 != key);
        TrayDrop::Pin(centres.filter(|p| p.1 > along((x, y))).map(|p| p.0.clone()).next())
    }
    /// What is at a point, from the top layer down.
    pub fn hit(&self, st: &State, x: f32, y: f32) -> Option<(Slot, Option<Place>)> {
        let mut slots = vec![Slot::Menu, Slot::Sheet, Slot::Pop, Slot::Note];
        // An open panel covers its neighbours.
        let (open, rest): (Vec<_>, Vec<_>) = self.bar.iter().filter(|b| self.side.shows(b.0)).partition(|b| !matches!(b.1.what, What::Island(_)));
        slots.extend(open.into_iter().chain(rest).map(|b| Slot::Bar(b.0)));
        slots.into_iter().find_map(|s| {
            let f = self.surface(s)?;
            let below = || {
                let What::Island(_) = f.what else { return None };
                if !self.to_the_edge(st, f.rect).contains(x, y) {
                    return None;
                }
                // Out in the corner it is the button next to it that is meant.
                let ((at, _), (len, deep)) = (self.edge.turn((x - f.rect.x, y - f.rect.y)), self.edge.turn((f.rect.w, f.rect.h)));
                let inside = deep / 2.0;
                let at = if (0.0..len).contains(&at) { at } else { at.clamp(inside, (len - inside).max(inside)) };
                let r = self.edge.place((f.rect.w, f.rect.h), Seat { at, off: inside, ..Default::default() });
                Some((r.x, r.y))
            };
            let (lx, ly) = f.local(x, y).or_else(below)?;
            Some((s, f.page.hit(lx, ly)))
        })
    }
    pub fn spot(&self, s: Slot, p: Place) -> Option<(&Spot, Rect)> {
        let f = self.surface(s)?;
        Some((f.page.spot(p)?, f.page.place(p)?.offset(f.rect.x, f.rect.y)))
    }
    /// Whether a list can be dragged by its edge there, and how far down the mark that is.
    pub fn edge(&self, s: Slot, x: f32, y: f32) -> Option<f32> {
        let f = self.surface(s)?;
        f.page.edge(x - f.rect.x, y - f.rect.y)
    }
    pub fn island(&self, i: Island) -> Option<Rect> {
        self.bar.iter().find(|b| b.0 == i).map(|b| b.1.rect)
    }

    /// The pointer is over a row of icons, at `x` in units of the interface, or no longer there.
    pub fn magnify(&self, i: Island, x: Option<f32>, motion: Motion) {
        let Some(n) = lens_no(i) else { return };
        if let Some(x) = x {
            self.lens_to(i, x);
        }
        let _ = self.lens[n].strength(x.is_some() as u8 as f32, motion.popover());
    }
    pub fn lens_to(&self, i: Island, x: f32) {
        let left = self.island(i).map_or(0.0, |r| r.x);
        if let Some(n) = lens_no(i) {
            let _ = self.lens[n].follow((x - left) * self.scale);
        }
    }

    /// The pill, or its place at the edge while it is not on the bar.
    pub fn anchor(&self, st: &State) -> Rect {
        let nothing = Seat { at: layout::alone(st, self.ctx, 0.0), off: layout::margin(st), ..Default::default() };
        self.island(Island::Pill).unwrap_or_else(|| self.edge.place((self.ctx.w, self.ctx.h), nothing))
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        for (_, s) in &self.bar {
            s.page.levels(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.bar.iter().any(|b| self.side.shows(b.0) && b.1.page.has_wave())
    }

    /// Where an island goes to be over the edge of the screen, `pull` pixels to the side.
    fn away(&self, st: &State, r: Rect, pull: f32, scale: f32) -> Away {
        let far = r.h + 22.0 + st.cfg.bar.distance;
        let ((x, y), (dx, dy)) = (self.edge.inward(-far * self.scale), self.edge.turn((pull, 0.0)));
        Away { x: x + dx, y: y + dy, scale }
    }
    /// Send islands over the edge (`false`) or bring them back (`true`), in a wave that starts at
    /// `from`, a place along the bar, or ends there. Returns how long the last one is on its way.
    fn carry(&self, st: &State, motion: Motion, from: Option<f32>, which: impl Fn(Island) -> Option<bool>) -> Duration {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let x = from.unwrap_or(self.ctx.w / 2.0);
        // The pill alone comes out from below itself.
        let far = |s: Seat| if self.alone { 0.0 } else { (s.at - x).max(x - s.end()).max(0.0) };
        let list: Vec<_> = self.bar.iter().filter_map(|(i, s)| Some((*i, s, &self.carriers.iter().find(|c| c.0 == *i)?.1, which(*i)?))).collect();
        let (first, last) = list.iter().map(|l| far(self.seat(l.1.rect))).fold((f32::MAX, 0.0f32), |a, f| (a.0.min(f), a.1.max(f)));
        let mut longest = Duration::ZERO;
        for (i, s, c, on) in list {
            let place = self.seat(s.rect);
            let f = far(place);
            // Gathered under the pointer, from where they spread out.
            let pull = if self.alone { 0.0 } else { ((x - place.middle()) * 0.24).clamp(-150.0, 150.0) * self.scale };
            let near = (1.0 - f / 600.0).max(0.0);
            let _ = if on {
                let after = motion.wave(f - first);
                if i == Island::Apps {
                    let _ = s.page.emerge(&cx, x - place.at, after);
                }
                // What grows from less swings further, so the place of the pointer stands out.
                c.enter(self.away(st, s.rect, pull, 0.66 - 0.36 * near), motion.emerge(near), after, motion.content_out())
            } else {
                // The furthest go first, the last one is where the pointer was.
                let after = motion.wave((last - f) * 0.4);
                longest = longest.max(after);
                // Not beside something full screen, which is to have the edge at once.
                let run_up = motion.run_up(near).filter(|_| !self.alone && !self.kept_off);
                c.leave(self.away(st, s.rect, pull * 0.6, 0.72), motion.sink(), after, motion.sinking(), run_up)
            };
        }
        longest + motion.sinking()
    }

    /// Step aside, or come back. `from`: where along the bar the pointer is, if it is on this screen.
    pub fn step_aside(&mut self, st: &State, motion: Motion, side: Side, from: Option<f32>) {
        let was = std::mem::replace(&mut self.side, side);
        if was == side {
            return;
        }
        if side.shows(Island::Pill) {
            let alone = side == Side::Pill;
            self.unseen |= !was.shows(Island::Pill) && self.alone != alone;
            self.alone = alone;
        }
        let time = self.carry(st, motion, from, |i| Some(side.shows(i)).filter(|on| *on != was.shows(i)));
        if side == Side::Gone {
            // Gone from the screen altogether, so the system can hand it to the video or the game.
            self.hide_at = Some(Instant::now() + time + Duration::from_millis(60));
            if !self.kept_off {
                self.lift_up(self.input);
            }
        } else if was == Side::Gone {
            self.wake();
        }
        self.mask(st);
    }
    fn wake(&mut self) {
        self.hide_at = None;
        self.out = false;
        win::visible(self.show, true);
        self.lift_up(self.show);
        self.lift_up(self.input);
    }
    /// Leave the edge to what is full screen: neither the pointer nor clicks end up with us there.
    /// Returns whether that is news.
    pub fn keep_off(&mut self, st: &State, on: bool) -> bool {
        let news = std::mem::replace(&mut self.kept_off, on) != on;
        if news {
            self.mask(st);
        }
        news
    }
    /// Take the clicks of the whole screen, or only those on what is there. At once, and not with the next picture: what
    /// lies below must never be out of reach for longer than there is something to close.
    pub fn cover(&mut self, st: &State, on: bool) {
        if std::mem::replace(&mut self.covers, on) != on {
            if on {
                self.lift_up(self.input);
            }
            self.mask(st);
        }
    }
    /// The part of the strip that lies over the buttons of a window in the upper right corner.
    pub fn corner(&self) -> (i32, i32, i32, i32) {
        let (m, right) = (&self.m, self.m.x + self.m.w);
        match self.edge {
            Edge::Right => (right - self.strip(), m.y, right, m.y + buttons(self.edge, m.scale, m.h)),
            _ => (right - buttons(self.edge, m.scale, m.w), m.y, right, m.y + self.strip()),
        }
    }
    /// Leave that corner to the window there, so its buttons can be pointed at and clicked.
    pub fn spare(&mut self, st: &State, on: bool) {
        let w = if on { buttons(self.edge, self.m.scale, self.m.w.min(self.m.h)) } else { 0 };
        if std::mem::replace(&mut self.spared, w) != w {
            self.mask(st);
        }
    }
    /// Is this point of the desktop in a corner that was left? A bar that is out has all of its edge.
    pub fn spares(&self, (x, y): (i32, i32)) -> bool {
        self.side != Side::Here && if self.edge == Edge::Right { y < self.m.y + self.spared } else { x >= self.m.x + self.m.w - self.spared }
    }
    /// The pointer touches the edge where the bar is hidden: answer at once. `at`: where along the edge.
    pub fn touched(&mut self, motion: Motion, at: f32) {
        let time = motion.bloom();
        if time.is_zero() || self.side == Side::Here {
            return;
        }
        // With a line there the window is up anyway, and stays.
        if self.side == Side::Gone && (self.out || self.hide_at.is_some()) {
            self.wake();
            self.hide_at = Some(Instant::now() + time);
        }
        let r = self.edge.place(self.whole_screen(), Seat { at: at * self.scale, ..Default::default() });
        let _ = self.touch.at(r.x, r.y, time);
    }
    /// An island rises to meet the pointer.
    pub fn lift(&self, st: &State, i: Island, up: bool, motion: Motion) {
        let Some(s) = self.surface(Slot::Bar(i)).filter(|s| !up || matches!(s.what, What::Island(_))) else { return };
        let skin = st.cfg.bar.skin(i);
        let up = up && !motion.reduced;
        let by = if up && skin.rise { (3.0 * self.scale).round() } else { 0.0 };
        let _ = s.glass.lift(self.edge.inward(by), motion.follow());
        // Rows of icons grow one by one, the others as a whole.
        let r = px(s.rect, self.scale);
        let foot = (r.cx(), if self.edge == Edge::Bottom { r.bottom() } else { r.y });
        let _ = s.glass.swell((up && skin.zoom && lens_no(i).is_none()).then_some(foot), motion.follow());
    }
    /// Would something of this size show here, with the pointer there on the desktop?
    pub fn touches(&self, (w, h): (f32, f32), at: (i32, i32)) -> bool {
        // As it leans, it takes a little more.
        let (x, y, r) = (at.0 - self.m.x, at.1 - self.m.y, (w.max(h) * self.scale) as i32 + 40);
        x > -r && x < self.m.w + r && y > -r && y < self.m.h + r
    }
    /// Something of the stash hangs on the pointer. Screens next to each other show their part of it.
    pub fn hold(&mut self, motion: Motion, b: &Bitmap, size: (f32, f32), at: (i32, i32), lean: f32) -> Result<()> {
        let k = self.scale;
        if self.held.is_none() {
            if self.desk.is_some() || !self.touches(size, at) {
                return Ok(());
            }
            let (w, h) = ((size.0 * k).round(), (size.1 * k).round());
            // By its lower part, so that the place it goes to can be seen.
            let v = Held::new(&self.gfx, b, (w, h), (w / 2.0, h * 0.86), k, motion.follow())?;
            self.panels.Children()?.InsertAtTop(&v.root)?;
            self.held = Some(v);
            // Over windows that stay on top as well.
            self.raise();
        }
        let v = self.held.as_ref().unwrap();
        v.at((at.0 - self.m.x) as f32, (at.1 - self.m.y) as f32)?;
        v.lean(lean, motion.swing())
    }
    /// The button is up. What was held goes into the program below, or is gone at once.
    pub fn let_go(&mut self, motion: Motion, gently: bool) {
        let Some(v) = self.held.take() else { return };
        let time = if gently { motion.popover() } else { Duration::ZERO };
        if !time.is_zero() {
            let _ = v.leave(motion.retreat(), time);
        }
        self.fading_drags.push((v.root, Instant::now() + time));
    }
    pub fn end_flight(&mut self) -> bool {
        let Some(v) = self.shot_flight.take() else { return false };
        let _ = self.panels.Children().and_then(|c| c.Remove(&v));
        true
    }
    /// The picture of a screenshot flies from the pointer into the pill. Says when it is there; `None`
    /// if it cannot go.
    pub fn fly(&mut self, st: &State, motion: Motion, f: &Flight) -> Option<Duration> {
        if st.pill(self.m.id) != Pill::Shot {
            return None;
        }
        let (b, at) = (&f.picture, f.at);
        let time = motion.flight();
        let k = self.scale;
        let pill = self.surface(Slot::Bar(Island::Pill)).filter(|s| !time.is_zero() && self.side.shows(Island::Pill) && matches!(s.what, What::Island(_)))?.rect;
        let place = views::bar::shot_place(st)?;
        let to = px(if st.rtl { place.mirror(pill.w) } else { place }.offset(pill.x, pill.y), k);
        let round = views::bar::SHOT_ROUND * views::bar::zoom(st) * k;
        // As large as the pointer can hold, and all of it on the screen.
        let w = (f.width * k).min(self.m.w as f32 / 3.0);
        let h = w * to.h / to.w;
        let on = |at: i32, size: f32, all: i32| (at as f32 - size / 2.0).clamp(12.0 * k, (all as f32 - size - 12.0 * k).max(12.0 * k));
        let from = rect(on(at.0 - self.m.x, w, self.m.w), on(at.1 - self.m.y, h, self.m.h), w, h);
        let v = smooth_compose::play::fly(&self.gfx, b, k, from, to, round, f.fresh, time).ok()?;
        self.panels.Children().and_then(|c| c.InsertAtTop(&v)).ok()?;
        self.shot_flight = Some(v);
        Some(time)
    }
    /// Something has landed in an island: it gives way for a moment.
    pub fn land(&self, i: Island, motion: Motion) {
        if let Some(s) = self.surface(Slot::Bar(i)).filter(|_| !motion.reduced && self.side.shows(i)) {
            let _ = s.glass.press(true, None).and_then(|_| s.glass.press(false, motion.bounce()));
        }
    }
    /// For games: not even the thread at the edge stays.
    pub fn vanish(&self, gone: bool) {
        if self.desk.is_none() {
            win::visible(self.input, !gone);
        }
    }

    fn span(&mut self, deep: i32) {
        if deep != self.reach {
            self.reach = deep;
            let r = strip_rect(&self.m, self.edge, deep);
            win::place(self.show, r.left, r.top, r.right - r.left, r.bottom - r.top);
        }
    }
    /// Cover no more of the screen than what is drawn needs. Whoever lets you pick a window, like the Snipping Tool,
    /// takes the topmost one under the pointer, and would find nothing but ours. Returns when to look again.
    fn fit(&mut self, now: Instant) -> Option<Instant> {
        let open = [&self.pop, &self.sheet, &self.menu, &self.note, &self.tip, &self.cargo].into_iter().any(|s| s.is_some())
            || self.bar.iter().any(|b| !matches!(b.1.what, What::Island(_)))
            || !self.leaving.is_empty()
            || !self.fading_drags.is_empty()
            || self.shot_flight.is_some()
            || self.held.is_some()
            || self.target.iter().flatten().any(|f| f.at().is_some());
        let furthest = self.bar.iter().map(|b| self.seat(b.1.rect).far()).fold(self.depth, f32::max);
        let rest = (!open).then(|| ((furthest + REACH) * self.scale).ceil() as i32);
        let full = self.m.h;
        let left = self.bar.iter().map(|b| b.1.glass.left(now)).max().unwrap_or_default();
        let h = |still| smooth_core::layout::show_height(self.reach, rest, full, still);
        let (to, then) = (h(left.is_zero()), h(true));
        self.span(to);
        (to != then).then(|| now + left)
    }

    /// What was open is gone, but the blur of the islands may still be the one from before.
    fn freshen(&self) {
        if matches!(self.style.backdrop, Backdrop::Live) {
            for (_, s) in &self.bar {
                let _ = s.glass.freshen();
            }
        }
    }
    /// Finish what was scheduled. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut soon = |t: Option<Instant>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.note, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            soon(s.tick(now));
        }
        soon(self.band.as_ref().and_then(|b| b.tick(now).ok().flatten()));
        let mut gone = false;
        self.leaving.retain_mut(|(s, c)| {
            let t = s.tick(now);
            soon(t);
            // A surface on its way out lives until its glass is hidden.
            let keep = s.glass.leaving();
            if !keep {
                // Tips come and go all the time, and are too small for it.
                gone |= !matches!(s.what, What::Tip(_));
                let _ = match c {
                    Some(c) => self.bars.Children().and_then(|k| k.Remove(&c.visual)),
                    None => self.panels.Children().and_then(|k| k.Remove(&s.glass.root)),
                };
            }
            keep
        });
        if gone {
            self.freshen();
        }
        if self.thumbs_at.is_some_and(|t| now >= t) {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }
        soon(self.thumbs_at);
        let panels = &self.panels;
        self.fading_drags.retain(|(v, t)| {
            if now >= *t {
                let _ = panels.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        soon(self.fading_drags.iter().map(|f| f.1).min());
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            self.out = true;
            win::visible(self.show, false);
        }
        soon(self.hide_at);
        soon(self.fit(now));
        next
    }
    pub fn raise(&self) {
        if self.desk.is_some() {
            // It has its turn among the other windows.
            return;
        }
        if !self.out {
            self.lift_up(self.show);
        }
        if self.side != Side::Gone || !self.kept_off {
            self.lift_up(self.input);
        }
    }
    fn lift_up(&self, h: isize) {
        if self.guest != 0 && smooth_platform::wins::exists(self.guest) {
            win::below(h, self.guest);
        } else {
            win::raise(h);
        }
    }
    /// Stay below this window, or go on top again (0).
    pub fn make_way(&mut self, guest: isize) {
        if std::mem::replace(&mut self.guest, guest) != guest {
            self.raise();
        }
    }
}

/// Where a window `w` wide goes so that its heading, which begins `pad` below its top, can be reached.
fn apart(m: &Monitor, (x, y): (i32, i32)) -> (i32, i32) {
    (x - m.x, y - m.y)
}
fn kept_on(on: &Monitor, (x, y): (i32, i32), w: i32, pad: i32) -> (i32, i32) {
    let least = pad * 5;
    (x.clamp(on.x + least - w, (on.x + on.w - least).max(on.x + least - w)), y.clamp(on.y - pad, (on.y + on.h - pad * 3).max(on.y - pad)))
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.thumbs.clear();
        self.strip = None;
        crate::uia::forget(self.input);
        crate::drop::refuse(self.input);
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[derive(Debug, PartialEq)]
enum ThumbPlan {
    Clear,
    Shown,
    Keep,
    Wait(Instant),
}

/// Decide whether live window previews need a new reveal timer. Repeated refreshes while a popover
/// is still opening must keep the first deadline instead of pushing it forward indefinitely.
fn plan_thumbs(list: &[(isize, Rect)], shown: bool, pending_at: Option<Instant>, pending_for: &[(isize, Rect)], now: Instant, delay: Duration) -> ThumbPlan {
    if list.is_empty() {
        return ThumbPlan::Clear;
    }
    if shown {
        return ThumbPlan::Shown;
    }
    if pending_at.is_some() && pending_for == list {
        return ThumbPlan::Keep;
    }
    ThumbPlan::Wait(now + delay)
}

/// A place on a screen as pixels of the desktop, the short numbers Windows wants for it.
fn pixels(r: Rect, scale: f32, (x, y): (i32, i32)) -> Option<[i16; 4]> {
    let at = |from: i32, v: f32| i16::try_from(from + (v * scale).round() as i32).ok();
    Some([at(x, r.x)?, at(y, r.y)?, at(x, r.right())?, at(y, r.bottom())?])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dragged_window_stays_under_the_pointer() {
        let window = Monitor { id: 1, name: String::new(), key: String::new(), x: 2400, y: 200, w: 976, h: 716, scale: 1.5, primary: false };
        let on = Monitor { x: 1920, y: 0, w: 1920, h: 1080, ..window.clone() };
        let (dx, dy) = apart(&window, (2900, 260));
        let to = |x: i32, y: i32| kept_on(&on, (x - dx, y - dy), window.w, 48);
        assert_eq!(to(2900, 260), (2400, 200), "it does not jump when it is taken");
        assert_eq!(to(2910, 290), (2410, 230));
    }
    /// The window that takes the clicks is smaller than the one that draws, and has to stay with its glass.
    #[test]
    fn everything_in_a_dragged_window_can_be_clicked() {
        use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgn, PtInRegion};
        use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let easel = crate::ui::tests::Easel::new();
        let st = crate::ui::tests::state();
        win::register().unwrap();
        let on = Monitor { id: 1, name: String::new(), key: String::new(), x: 0, y: 0, w: 1920, h: 1080, scale: 1.0, primary: true };
        let mut o = Overlay::window(easel.gfx(), &st, &on, None, Desk::Settings).unwrap();
        let panel = Panel { what: What::Settings(Page::General), monitor: 1, from: Rect::default() };
        o.refresh_window(&st, Motion::default(), Some(&panel), views::topic::ALL).unwrap();
        let dead = |o: &Overlay| -> Vec<String> {
            let page = &o.sheet.as_ref().unwrap().page;
            let (area, hwnd, mut at) = (o.sheet.as_ref().unwrap().rect, smooth_platform::util::hwnd(o.input), RECT::default());
            let region = unsafe { CreateRectRgn(0, 0, 0, 0) };
            unsafe { GetWindowRect(hwnd, &mut at).unwrap() };
            unsafe { GetWindowRgn(hwnd, region) };
            let taken = |r: Rect| {
                let (x, y) = r.offset(area.x, area.y).center_point();
                let (x, y) = ((x * o.scale) as i32 + o.m.x, (y * o.scale) as i32 + o.m.y);
                (at.left..at.right).contains(&x) && (at.top..at.bottom).contains(&y) && unsafe { PtInRegion(region, x - at.left, y - at.top) }.as_bool()
            };
            let lost = page.out.spots.iter().filter(|s| !taken(s.r)).map(|s| s.label.clone()).collect();
            let _ = unsafe { DeleteObject(region.into()) };
            lost
        };
        assert!(o.sheet.as_ref().unwrap().page.out.spots.len() > 19, "every page and the button to close");
        assert_eq!(dead(&o), [""; 0]);
        o.shift(o.m.x + 90, o.m.y + 20, &on);
        assert_eq!(dead(&o), [""; 0], "after it was dragged");
    }
    #[test]
    fn a_window_can_always_be_taken_back() {
        let on = Monitor { id: 1, name: String::new(), key: String::new(), x: 1920, y: 0, w: 1920, h: 1080, scale: 1.0, primary: false };
        let to = |x, y| kept_on(&on, (x, y), 976, 48);
        assert_eq!(to(2400, 200), (2400, 200));
        assert_eq!(to(-9000, -9000), (1920 + 240 - 976, -48));
        assert_eq!(to(9000, 9000), (3840 - 240, 1080 - 144));
    }
    #[test]
    fn the_volume_stays_off_a_game_when_another_screen_shows_it() {
        assert!(!worth_it(true, true, true, true), "the game is left alone");
        assert!(worth_it(true, false, true, false), "there is no other place");
        assert!(!worth_it(false, true, true, false), "a message can wait");
        assert!(worth_it(true, false, false, true) && worth_it(false, true, false, true), "the other screen shows both");
    }
    #[test]
    fn an_icon_has_a_place_on_the_desktop() {
        let icon = rect(300.0, 20.0, 24.0, 24.0);
        assert_eq!(pixels(icon, 1.25, (-1920, 120)), Some([-1545, 145, -1515, 175]));
        assert_eq!(pixels(icon, 1.5, (0, -1080)), Some([450, -1050, 486, -1014]));
        assert_eq!(pixels(icon, 1.0, (32700, 0)), None, "never at the other end of the desktop");
    }
    #[test]
    fn a_lost_strip_is_asked_for_a_few_times_only() {
        let mut tries = 0;
        assert!(!ask_again(&mut tries, false));
        let asked = (0..600).filter(|_| ask_again(&mut tries, true)).count();
        assert_eq!(asked, STRIP_TRIES as usize);
        // It is back, so the next loss is a new one.
        assert!(!ask_again(&mut tries, false));
        assert!(ask_again(&mut tries, true));
    }
    #[test]
    fn the_buttons_of_a_window_follow_the_scaling_of_its_screen() {
        assert_eq!([1.0, 1.25, 1.5, 2.0].map(|k| buttons(Edge::Top, k, 3840)), [138, 173, 207, 276]);
        assert_eq!(buttons(Edge::Top, 2.0, 200), 200);
    }
    #[test]
    fn refreshes_do_not_starve_pending_window_previews() {
        let t0 = Instant::now();
        let delay = Duration::from_millis(180);
        let a = [(1, rect(10.0, 20.0, 160.0, 90.0))];
        let b = [(2, rect(10.0, 20.0, 160.0, 90.0))];

        assert_eq!(plan_thumbs(&a, false, None, &[], t0, delay), ThumbPlan::Wait(t0 + delay));
        // Another refresh arrives before the reveal deadline: keep the original deadline.
        assert_eq!(plan_thumbs(&a, false, Some(t0 + delay), &a, t0 + Duration::from_millis(80), delay), ThumbPlan::Keep);
        // Once shown on a healthy device, no extra timer is armed.
        assert_eq!(plan_thumbs(&a, true, None, &[], t0 + delay, delay), ThumbPlan::Shown);
        // Switching to another app reschedules for the new target.
        assert_eq!(plan_thumbs(&b, false, Some(t0 + delay), &a, t0 + Duration::from_millis(100), delay), ThumbPlan::Wait(t0 + Duration::from_millis(100) + delay));
        // If the preview device is lost (`shown == false`), a refresh schedules recovery immediately.
        assert_eq!(plan_thumbs(&a, false, None, &[], t0 + Duration::from_secs(5), delay), ThumbPlan::Wait(t0 + Duration::from_secs(5) + delay));
        assert_eq!(plan_thumbs(&[], false, Some(t0 + delay), &a, t0, delay), ThumbPlan::Clear);
    }
    #[test]
    fn the_bar_leaves_only_when_nobody_needs_it() {
        let away = Scene { away: true, ..Default::default() };
        assert_eq!(Side::of(Scene { news: true, middle: true, ..Default::default() }), Side::Here);
        assert_eq!(Side::of(away), Side::Gone);
        assert_eq!(Side::of(Scene { revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { used: true, news: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { news: true, middle: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { middle: true, ..away }), Side::Panel);
        assert!(Side::Pill.shows(Island::Pill) && !Side::Pill.shows(Island::Apps));
    }
}

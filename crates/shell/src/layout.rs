//! Where the islands of one screen go.
use crate::state::{State, What};
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Backing, Bar, Corner, Edge, Island, Zone, PILLS};
use smooth_core::layout::{fit_apps, rows, Item, Placed, Seat};
use smooth_core::{rect, Rect};

pub const GAP: f32 = 8.0;
/// As close as two islands of glass can stand.
pub const LEAST: f32 = 2.0;
/// How far panels stay from the edges of the screen at least.
pub const MARGIN: f32 = 8.0;
/// Between two islands. The rest of what somebody wants gone comes off the space within them, see [`bar::pad`].
pub fn gap(st: &State) -> f32 {
    (GAP + st.cfg.bar.gap).max(LEAST)
}
/// Between the bar and the edge it is at. It shrinks with the space on the bar.
pub fn margin(st: &State) -> f32 {
    let least = st.cfg.bar.distance.min(2.0);
    least + (st.cfg.bar.distance - least) * bar::ease(st)
}
/// Between the pill and the windows. One strip of glass that is always there is as thick above the islands as below.
fn over(st: &State) -> f32 {
    let usual = 1.0 + 3.0 * bar::ease(st);
    if st.cfg.bar.backing == Backing::Always {
        usual.max(margin(st))
    } else {
        usual
    }
}
/// How deep the strip is that is kept free for the bar.
pub fn strip(st: &State) -> f32 {
    margin(st) + bar::pill_height(st) + over(st)
}
/// How far the islands move towards the edge to lie in the middle of the strip, when that is one piece of glass.
pub fn sink(st: &State) -> f32 {
    ((margin(st) - over(st)) / 2.0).round()
}
/// Are there apps the bar of a screen has no room for?
pub fn more_apps(st: &State, sh: &Shared, mut ctx: Ctx) -> bool {
    islands(st, sh, &mut ctx);
    st.tasks_on(ctx.monitor).len() > ctx.apps
}

/// Whether the islands go from right to left, as the taskbar of Windows does in such a language.
pub fn mirrored(st: &State) -> bool {
    st.rtl
}

/// Places in units of the interface, on a screen of `w`×`h` such units, in the order one reads. Fills in `ctx.apps`.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx) -> Vec<(Island, Rect)> {
    let bar = &st.cfg.bar;
    let (edge, end) = (bar.edge, bar.distance);
    let order: Vec<_> = st.islands_on(ctx.monitor).filter(|i| bar::present(st, *i)).collect();
    let at = |i: Island| order.iter().position(|o| *o == i).unwrap_or(0);
    let from_pill = |i: Island| at(i).abs_diff(at(Island::Pill));
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // The place among the others is kept even while there is no icon to show.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    if st.pill_away(ctx.monitor) {
        items.retain(|i| i.kind != Island::Pill);
    }
    // Pills can stand closer or further apart: each takes half of that on either side.
    let gap = gap(st);
    let space = bar.skins.get(PILLS).map_or(0.0, |s| s.space).max(LEAST - gap);
    // On the full background nothing parts the icons from the network, nor from a pill before them.
    let full = bar.backing == Backing::Always;
    let pull = if full && bar::after_pill(st) { gap } else { 0.0 };
    let join = if full && bar::chat_by_pill(st) { gap } else { 0.0 };
    let loose = |i: Island| match i {
        Island::Chat => space - join,
        Island::Tray => -pull - if full && bar::by_tray(st) { gap } else { 0.0 },
        i if i.is_pill() => space,
        _ => 0.0,
    };
    // The apps take what the others leave.
    let slot = bar::slot(st, Island::Apps);
    let always = 10.0 * bar::zoom(st) + (1 + bar.recycle_bin as usize + bar::among(st).len()) as f32 * slot;
    let (n, titles) = (st.tasks_on(ctx.monitor).len(), bar::titles(st, *ctx).1);
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + loose(i.kind) + gap).sum();
        let room = ctx.w - end * 2.0 - others - titles;
        ctx.apps = fit_apps(n, slot, always, room);
        if ctx.apps >= n.min(4) && room >= always {
            break;
        }
        // Too tight: apps matter more than the widgets. Blank space goes first, then those furthest from the pill. What only
        // is to be clicked goes after all that is to be read.
        let rank = |i: Island| (matches!(i, Island::Padding(_)), !matches!(i, Island::Tray | Island::Desktops | Island::ShowDesktop), from_pill(i));
        let Some(out) = items.iter().map(|i| i.kind).filter(|i| !i.fixed()).max_by_key(|i| rank(*i)) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    items.iter_mut().for_each(|i| i.w += loose(i.kind));
    let [left, middle, right] = Bar::ZONES.map(|z| items.iter().filter(|i| bar.zone(i.kind) == Some(z)).copied().collect::<Vec<_>>());
    let place = |p: Placed<Island>| {
        let deep = if p.kind == Island::Pill { bar::pill_height(st) } else { bar::height(st) };
        let at = if p.kind == Island::Tray { p.x - pull } else { p.x + loose(p.kind).max(0.0) / 2.0 };
        (p.kind, edge.place((ctx.w, ctx.h), Seat { at, len: p.w - loose(p.kind), off: margin(st) + (bar::pill_height(st) - deep) / 2.0, deep }))
    };
    let mut out: Vec<_> = rows([&left, &middle, &right], ctx.w, gap, end).into_iter().map(place).collect();
    if mirrored(st) {
        // Up to here all counts from where the bar begins, which is the right end.
        out.iter_mut().for_each(|p| p.1 = p.1.mirror(ctx.w));
    }
    out
}

/// How far from the edge a panel starts, clear of the whole row.
fn inset(st: &State) -> f32 {
    margin(st) + bar::pill_height(st) + 10.0
}
/// How tall a panel of an island can be.
pub fn room(st: &State, ctx: Ctx) -> f32 {
    ctx.h - inset(st) - MARGIN
}
/// The island a panel belongs to.
pub fn widget_owner(what: &What) -> Option<Island> {
    match what {
        What::Weather | What::Calendar => Some(Island::Status),
        // More apps belongs to the overflow button. Keep the app icons available.
        What::Widget(i) if *i != Island::Apps => Some(*i),
        _ => None,
    }
}
/// Islands that are switched on and find no room on a screen.
pub fn no_room(st: &State, sh: &Shared, mut ctx: Ctx) -> Vec<Island> {
    let there = islands(st, sh, &mut ctx);
    let empty = |i: Island| !bar::present(st, i) || i == Island::Pill || i == Island::Tray && bar::size(st, sh, ctx, i).0 == 0.0;
    st.islands_on(ctx.monitor).filter(|i| !empty(*i) && !there.iter().any(|t| t.0 == *i)).collect()
}
/// Where along the bar a pill of that length goes when it comes out without the others: into the middle, or to its end.
pub fn alone(st: &State, ctx: Ctx, len: f32) -> f32 {
    let whole = ctx.w;
    let far = (whole - st.cfg.bar.distance - len).floor();
    match st.cfg.bar.zone(Island::Pill) {
        Some(Zone::Left) => {
            if mirrored(st) {
                far
            } else {
                st.cfg.bar.distance
            }
        }
        Some(Zone::Right) => {
            if mirrored(st) {
                st.cfg.bar.distance
            } else {
                far
            }
        }
        _ => ((whole - len) / 2.0).round(),
    }
}

/// As close to that place as the edges of the screen allow.
fn within(ctx: Ctx, r: Rect) -> Rect {
    let near = |at: f32, room: f32| at.clamp(MARGIN, (room - MARGIN).max(MARGIN));
    rect(near(r.x, ctx.w - r.w), near(r.y, ctx.h - r.h), r.w, r.h)
}
/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let (edge, screen, bar) = (st.cfg.bar.edge, (ctx.w, ctx.h), margin(st) + bar::pill_height(st));
    // The bar stays in sight, however much there is to show.
    let (from, (len, deep)) = (edge.seat(screen, from), edge.turn((s.0, s.1.min(ctx.h - bar - gap - MARGIN))));
    let off = from.far().max(bar - 3.0) + gap;
    within(ctx, edge.place(screen, Seat { at: from.middle() - len / 2.0, len, off, deep }))
}
/// A menu at a point: beside the pointer, where one reads on, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let (edge, screen) = (st.cfg.bar.edge, (ctx.w, ctx.h));
    let point = edge.seat(screen, rect(x, y, 0.0, 0.0));
    if point.off < strip(st) {
        return above(st, ctx, edge.place(screen, Seat { off: strip(st), ..point }), s, 4.0);
    }
    within(ctx, rect(if st.rtl { x - s.0 } else { x }, if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y }, s.0, s.1))
}
/// A corner of the screen, clear of the bar.
pub fn corner(st: &State, ctx: Ctx, c: Corner, s: (f32, f32)) -> Rect {
    let left = matches!(c, Corner::TopLeft | Corner::BottomLeft);
    let top = matches!(c, Corner::TopLeft | Corner::TopRight);
    let far = |edge: Edge| if st.cfg.bar.edge == edge { strip(st) + MARGIN } else { MARGIN };
    let x = if left { far(Edge::Left) } else { ctx.w - s.0 - far(Edge::Right) };
    rect(x, if top { far(Edge::Top) } else { ctx.h - s.1 - far(Edge::Bottom) }, s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}
#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    use smooth_core::config::{DiskShows, Idle};
    use smooth_platform::power::Battery;
    use smooth_platform::stats::{Disk, Stats};
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn the_bar_fits_on_every_screen() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            let (mut ctx, st) = screen(w, h);
            let v = islands(&st, &sh, &mut ctx);
            assert!(v.iter().any(|i| i.0 == Island::Pill));
            for (i, r) in &v {
                assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
            }
        }
    }
    #[test]
    fn everything_grows_with_the_bar() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let was = islands(&st, &sh, &mut ctx);
        st.cfg.bar.height = 60.0;
        for ((i, a), (j, b)) in was.iter().zip(&islands(&st, &sh, &mut ctx)) {
            assert!(i == j && (b.h - a.h * 1.5).abs() < 0.01 && (b.w - a.w * 1.5).abs() <= 2.0, "{i:?} {a:?} {b:?}");
            assert!(b.bottom() <= 1080.0 - MARGIN + 0.01 && b.y >= 1080.0 - strip(&st), "{b:?}");
        }
    }
    fn icon() -> smooth_platform::tray::Icon {
        let image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        let mut icon = smooth_platform::tray::Icon::default();
        (icon.pin_key, icon.image) = ("app:chat:1".into(), image);
        icon
    }
    #[test]
    fn the_tray_and_the_network_are_one_row_on_the_full_background() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.tray.push(icon());
        let at = st.cfg.bar.order.iter().position(|i| *i == Island::Status).unwrap();
        st.cfg.bar.order.insert(at, Island::Tray);
        for i in [Island::Tray, Island::Status] {
            st.cfg.bar.keep(i, smooth_core::layout::Side::Right);
        }
        let mut gap = |full| {
            st.cfg.bar.backing = if full { Backing::Always } else { Backing::Off };
            let v = islands(&st, &sh, &mut ctx);
            let at = |i| v.iter().find(|x| x.0 == i).unwrap().1;
            at(Island::Status).x - at(Island::Tray).right()
        };
        assert!((gap(false) - GAP).abs() < 0.01 && gap(true).abs() < 0.01);
    }
    #[test]
    fn the_tray_stands_close_to_a_pill_on_the_full_background() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.tray.push(icon());
        let at = st.cfg.bar.order.iter().position(|i| *i == Island::Status).unwrap();
        st.cfg.bar.order.retain(|i| *i != Island::Chat);
        st.cfg.bar.order.splice(at..at, [Island::Chat, Island::Tray]);
        for i in [Island::Chat, Island::Tray, Island::Status] {
            st.cfg.bar.keep(i, smooth_core::layout::Side::Right);
        }
        for (full, before) in [(false, GAP), (true, 0.0)] {
            st.cfg.bar.backing = if full { Backing::Always } else { Backing::Off };
            let v = islands(&st, &sh, &mut ctx);
            let at = |i| v.iter().find(|x| x.0 == i).unwrap().1;
            assert!((at(Island::Tray).x - at(Island::Chat).right() - before).abs() < 0.01, "{v:?}");
            assert!((at(Island::Status).x - at(Island::Tray).right() - before).abs() < 0.01, "{v:?}");
            assert!((at(Island::Status).right() - (1920.0 - MARGIN)).abs() < 0.01, "{v:?}");
        }
    }
    #[test]
    fn the_chat_stands_right_before_the_pill() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let words = |st: &State, sh: &Shared, ctx: Ctx| bar::size(st, sh, ctx, Island::Chat).0;
        st.cfg.bar.show(Island::Chat);
        let small = words(&st, &sh, ctx);
        for (full, before) in [(false, GAP), (true, 0.0)] {
            st.cfg.bar.backing = if full { Backing::Always } else { Backing::Off };
            let v = islands(&st, &sh, &mut ctx);
            let at = |i| v.iter().find(|x| x.0 == i).unwrap().1;
            assert!((at(Island::Pill).x - at(Island::Chat).right() - before).abs() < 0.01, "{v:?}");
        }
        st.cfg.bar.place(Island::Chat, smooth_core::layout::Side::Left, 0);
        assert!(words(&st, &sh, ctx) > small + 10.0, "elsewhere it has words");
    }
    #[test]
    fn a_lower_bar_takes_from_the_space_first() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let was = islands(&st, &sh, &mut ctx);
        let all = strip(&st);
        for (h, zoom, room) in [(34.0, 1.0, 39.0), (20.0, 20.0 / 34.0, 25.0)] {
            st.cfg.bar.height = h;
            assert!((bar::zoom(&st) - zoom).abs() < 0.001 && strip(&st) <= room && strip(&st) < all, "{h} {}", strip(&st));
            for ((i, a), (_, b)) in was.iter().zip(&islands(&st, &sh, &mut ctx)) {
                assert!((b.w - a.w * zoom).abs() <= 2.0 && b.y >= 1080.0 - strip(&st) && b.bottom() <= 1080.0, "{i:?} {a:?} {b:?}");
            }
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn groups_can_be_wide_or_narrow() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.order = vec![Island::Cpu, Island::Memory, Island::Pill, Island::Apps, Island::Status];
        let gap = |st: &State, ctx: &mut Ctx| {
            let v = islands(st, &sh, ctx);
            (v[1].1.x - v[0].1.right(), v[0].1.w)
        };
        let was = gap(&st, &mut ctx);
        for space in [-6.0, 12.0] {
            st.cfg.bar.dress(PILLS, |s| s.space = space);
            let now = gap(&st, &mut ctx);
            assert!((now.0 - was.0 - space).abs() < 0.01 && (now.1 - was.1).abs() < 0.01, "{was:?} {now:?}");
        }
    }
    #[test]
    fn everything_moves_closer_or_further_apart() {
        let sh = shared();
        for full in [false, true] {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            st.cfg.bar.backing = if full { Backing::Always } else { Backing::Off };
            st.cfg.bar.order = vec![Island::Cpu, Island::Memory, Island::Pill, Island::Apps, Island::Status];
            // From the words of one to those of the next: the gap and the space within.
            let mut far = |d: f32| {
                st.cfg.bar.gap = d;
                let v = islands(&st, &sh, &mut ctx);
                assert!(v.windows(2).all(|p| p[1].1.x - p[0].1.right() >= LEAST - 0.01), "{v:?}");
                (v[1].1.x - v[0].1.right(), v[0].1.w)
            };
            let (gap, w) = far(0.0);
            assert_eq!(far(12.0), (gap + 12.0, w));
            assert_eq!(far(-6.0), (LEAST, w));
            let (least, narrow) = far(-20.0);
            assert!(least == LEAST && (w - narrow - 14.0).abs() <= 1.0, "{w} {narrow}");
        }
    }
    #[test]
    fn the_chat_in_the_pill_stays_where_it_is() {
        use crate::state::Toast;
        use smooth_core::layout::Side;
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.models.put(smooth_core::config::Endpoint { id: "a".into(), name: "Muse".into(), ..Default::default() });
        st.cfg.home.chat_inside = true;
        st.cfg.bar.show(Island::Chat);
        for side in Side::ALL {
            st.cfg.bar.keep(Island::Pill, side);
            let mut chat = |st: &State| {
                let v = islands(st, &sh, &mut ctx);
                assert!(!v.iter().any(|i| i.0 == Island::Chat), "not twice");
                let pill = v.iter().find(|i| i.0 == Island::Pill).unwrap().1;
                (if side == Side::Right { pill.right() } else { pill.x }, pill.w)
            };
            st.toast = None;
            let was = chat(&st);
            let note = smooth_platform::notify::Note {
                id: 1,
                app: "Mail".into(),
                aumid: String::new(),
                title: "A long title of a message".into(),
                body: "And what it says".into(),
                at: 0,
                face: None,
                click: None,
                source: None,
                tray: None,
                asks: false,
            };
            st.toast = Some(Toast { note, until: std::time::Instant::now() + std::time::Duration::from_secs(60), to: crate::state::To::Sender });
            let now = chat(&st);
            assert!(now.1 > was.1 + 40.0);
            assert!(side == Side::Center || (now.0 - was.0).abs() < 0.01, "{side:?} {was:?} {now:?}");
        }
    }
    #[test]
    fn the_corner_keeps_its_islands() {
        let sh = shared();
        for w in [2560.0, 1920.0, 1366.0, 1080.0] {
            let (mut ctx, mut st) = screen(w, 1080.0);
            st.cfg.bar.right = vec![Island::Status, Island::Pill];
            let v = islands(&st, &sh, &mut ctx);
            let at = |i| v.iter().find(|x| x.0 == i).unwrap().1;
            assert_eq!(at(Island::Status).right().max(at(Island::Pill).right()), w - MARGIN, "on {w}");
            assert!(v.windows(2).all(|p| p[0].1.right() < p[1].1.x), "{v:?}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            // Not even the tallest one covers the bar.
            let r = above(&st, ctx, rect(x, 722.0, 40.0, 40.0), (400.0, 2000.0), 10.0);
            assert!(r.y >= MARGIN && r.bottom() <= 768.0 - strip(&st), "{r:?}");
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
    /// All of it, and not at the very edge.
    fn on_screen(ctx: Ctx, r: Rect) -> bool {
        r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() <= ctx.h - MARGIN
    }
    const EDGES: [Edge; 2] = [Edge::Bottom, Edge::Top];
    /// Start and the apps on the left, what tells something on the right, the pill in between.
    fn spread(st: &mut State) {
        st.cfg.bar.left = vec![Island::Apps];
        st.cfg.bar.right = vec![Island::Disk, Island::Memory, Island::Cpu, Island::Status, Island::ShowDesktop];
        st.cfg.bar.order = [vec![Island::Apps, Island::Pill], st.cfg.bar.right.clone()].concat();
        st.tasks = (0..12).map(|i| smooth_core::tasks::Task { id: i.to_string(), pinned: true, ..Default::default() }).collect();
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx), original);
        st.tray.push(icon());
        let shown = islands(&st, &sh, &mut ctx);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx), shown);
        // A program can give the same number to all of its icons, one window each: one pin shows them all.
        let one = bar::size(&st, &sh, ctx, Island::Tray).0;
        st.tray.push(st.tray[0].clone());
        assert!(bar::size(&st, &sh, ctx, Island::Tray).0 > one);
        st.tray.pop();
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
        // The arrow has the rest: what has no room and what is not pinned, but nothing that is hidden.
        st.cfg.bar.toggle_tray_pin("app:chat:2");
        let others = bar::other_tray(&st, ctx);
        assert!(!others.contains(&0) && others.contains(&1) && others.contains(&29));
        st.cfg.bar.tray_pins.clear();
        assert_eq!(bar::other_tray(&st, ctx).len(), 30);
        assert!(bar::size(&st, &sh, ctx, Island::Tray).0 > 0.0);
        for i in 1..=30 {
            st.cfg.bar.toggle_tray_hidden(&format!("app:chat:{i}"));
        }
        assert_eq!(islands(&st, &sh, &mut ctx), original);
    }
    #[test]
    fn panels_clear_the_bar_on_every_edge() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for (edge, distance) in EDGES.iter().flat_map(|e| [(*e, 0.0), (*e, 8.0), (*e, 24.0)]) {
                (st.cfg.bar.edge, st.cfg.bar.distance) = (edge, distance);
                let row = islands(&st, &sh, &mut ctx);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        // Every panel is narrower than its screen.
                        let r = above(&st, ctx, *from, ((w - 24.0).min(size.0), size.1), 10.0);
                        assert!(on_screen(ctx, r), "{r:?} on {w}x{h}");
                        // The pill stands out by three.
                        let seat = |r: Rect| edge.seat((w, h), r);
                        assert!(row.iter().all(|(_, island)| seat(r).off >= seat(*island).far() + 6.99), "{edge:?}: {r:?} {row:?}");
                        // Next to its island, as far as the ends of the screen allow.
                        let (panel, island) = (seat(r), seat(*from));
                        let end = edge.turn((w, h)).0 - MARGIN;
                        assert!((panel.middle() - island.middle()).abs() < 0.01 || panel.at == MARGIN || (panel.end() - end).abs() < 0.01, "{edge:?}: {r:?} {from:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn a_card_in_a_corner_is_clear_of_the_bar() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        for edge in EDGES {
            st.cfg.bar.edge = edge;
            for c in [Corner::TopLeft, Corner::TopRight, Corner::BottomLeft, Corner::BottomRight] {
                let r = corner(&st, ctx, c, (360.0, 90.0));
                assert!(on_screen(ctx, r) && edge.seat((ctx.w, ctx.h), r).off >= strip(&st) + MARGIN, "{edge:?} {c:?} {r:?}");
            }
        }
    }
    #[test]
    fn what_is_clicked_stays_longer_than_what_is_read() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1000.0, 900.0);
        spread(&mut st);
        let v = islands(&st, &sh, &mut ctx);
        let on = |i| v.iter().any(|x| x.0 == i);
        assert!(on(Island::ShowDesktop) && !on(Island::Cpu), "{v:?}");
    }
    #[test]
    fn titles_stand_next_to_the_icons_while_there_is_room() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        (st.cfg.bar.several, st.cfg.bar.titles) = (smooth_core::config::Several::Apart, true);
        let mut wide = |n: isize, on| {
            st.tasks = vec![smooth_core::tasks::Task { id: "a".into(), windows: (1..=n).collect(), pinned: true }];
            st.cfg.bar.titles = on;
            let all = islands(&st, &sh, &mut ctx);
            (all.iter().find(|i| i.0 == Island::Apps).unwrap().1.w, ctx.apps)
        };
        assert_eq!((wide(3, true).0 - wide(3, false).0, wide(3, true).1), (390.0, 3));
        assert!(wide(9, true).0 > wide(9, false).0 + 300.0, "narrower ones");
        assert_eq!(wide(16, true), wide(16, false), "too many to read any");
    }
    #[test]
    fn knows_when_there_are_more_apps() {
        let sh = shared();
        let (ctx, mut st) = screen(1366.0, 768.0);
        let task = |n: usize| smooth_core::tasks::Task { id: n.to_string(), windows: vec![n as isize], pinned: false };
        st.tasks = (1..40).map(task).collect();
        assert!(more_apps(&st, &sh, ctx));
        // Their windows were closed while the panel with the rest was open.
        st.tasks.truncate(4);
        assert!(!more_apps(&st, &sh, ctx));
    }
    #[test]
    fn a_full_load_moves_nothing() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.order = vec![Island::Memory, Island::Cpu, Island::Disk, Island::Status, Island::Pill];
        st.cfg.bar.disk = DiskShows::Activity;
        let mut row = |percent: u8| {
            let v = percent as f32 / 100.0;
            st.stats = Stats { cpu: v, mem_used: percent as u64, mem_total: 100, disks: vec![Disk { busy: v, ..Default::default() }], ..Default::default() };
            st.battery = Some(Battery { percent, charging: false, plugged: true, saver: false, minutes: None });
            islands(&st, &sh, &mut ctx)
        };
        let before = row(99);
        assert_eq!(before.len(), 5);
        assert_eq!(row(100), before);
    }
    #[test]
    fn what_finds_no_room_is_told() {
        let sh = shared();
        let (ctx, mut st) = screen(2560.0, 1440.0);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(no_room(&st, &sh, ctx), [], "an empty group of tray icons does not count");
        st.cfg.bar.order = Island::ALL.to_vec();
        let lost = no_room(&st, &sh, screen(800.0, 600.0).0);
        assert!(lost.contains(&Island::Github) && lost.iter().all(|i| !i.fixed() && *i != Island::Tray), "{lost:?}");
    }
    #[test]
    fn the_bar_keeps_its_distance() {
        let sh = shared();
        for distance in [0.0, 8.0, 24.0] {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            st.cfg.bar.arrange(smooth_core::config::Layout::Windows);
            st.cfg.bar.distance = distance;
            for edge in EDGES {
                st.cfg.bar.edge = edge;
                let v = islands(&st, &sh, &mut ctx);
                let seat = |r: Rect| edge.seat((ctx.w, ctx.h), r);
                let pill = seat(v.iter().find(|i| i.0 == Island::Pill).unwrap().1);
                let last = edge.turn((ctx.w, ctx.h)).0 - seat(v[v.len() - 1].1).end();
                assert_eq!((pill.off, seat(v[0].1).at, last), (distance, distance, distance), "{edge:?}");
                assert_eq!(strip(&st) - pill.far(), 4.0, "the windows end just above it");
            }
        }
    }
    #[test]
    fn from_right_to_left_the_bar_begins_on_the_right() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.arrange(smooth_core::config::Layout::Windows);
        let there = islands(&st, &sh, &mut ctx);
        let alone_there = alone(&st, ctx, 100.0);
        st.rtl = true;
        let here = islands(&st, &sh, &mut ctx);
        assert_eq!(here.len(), there.len());
        for ((i, a), (k, b)) in here.iter().zip(&there) {
            let b = b.mirror(ctx.w);
            assert!(i == k && (a.x - b.x).abs() < 0.01 && (a.y, a.w, a.h) == (b.y, b.w, b.h), "{i:?}: {a:?} {b:?}");
        }
        assert!((alone(&st, ctx, 100.0) - (ctx.w - alone_there - 100.0)).abs() <= 1.0);
        // A menu opens to the left of the pointer, and still fits.
        assert_eq!(super::at(&st, ctx, 900.0, 400.0, (200.0, 300.0)), rect(700.0, 400.0, 200.0, 300.0));
        assert!(on_screen(ctx, super::at(&st, ctx, 60.0, 400.0, (200.0, 300.0))));
    }
    #[test]
    fn one_strip_is_as_thick_above_as_below() {
        let (_, mut st) = screen(1920.0, 1080.0);
        for backing in [Backing::Always, Backing::Filled] {
            for distance in [0.0, 8.0, 24.0] {
                (st.cfg.bar.backing, st.cfg.bar.distance) = (backing, distance);
                let below = margin(&st) - sink(&st);
                assert!((strip(&st) - bar::pill_height(&st) - 2.0 * below).abs() <= 1.0, "{backing:?} {distance}");
            }
        }
    }
    #[test]
    fn the_pill_can_rest_in_other_ways() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let width = |st: &State| bar::size(st, &sh, ctx, Island::Pill).0;
        st.cfg.home.idle = Idle::Dot;
        assert_eq!(width(&st), bar::pill_height(&st));
        st.cfg.home.idle = Idle::Nothing;
        let mut shown = |st: &State| islands(st, &sh, &mut ctx).iter().any(|i| i.0 == Island::Pill);
        assert!(!shown(&st));
        st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        assert!(shown(&st));
    }
}

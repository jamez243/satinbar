//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island, PILLS};
use smooth_core::layout::{fit_apps, split, Item, Placed};
use smooth_core::{rect, Rect};

pub const GAP: f32 = 8.0;
/// As close as two islands of glass can stand.
pub const LEAST: f32 = 2.0;
pub const MARGIN: f32 = 8.0;
/// Between two islands. The rest of what somebody wants gone comes off the space within them, see [`bar::pad`].
pub fn gap(st: &State) -> f32 {
    (GAP + st.cfg.bar.gap).max(LEAST)
}
/// Between the bar and the edge it is at. It shrinks with the space on the bar.
pub fn margin(st: &State) -> f32 {
    2.0 + (MARGIN - 2.0) * bar::ease(st)
}

/// The strip kept free for the bar. One of glass is as thick above the islands as below.
pub fn strip(st: &State) -> f32 {
    bar::pill_height(st) + margin(st) * if st.cfg.bar.full { 2.0 } else { 1.5 }
}
/// The glass behind the whole bar. Its outer edges are off the screen, where nobody sees a rim.
pub fn back(st: &State, ctx: Ctx) -> Rect {
    let h = strip(st);
    rect(-2.0, if st.cfg.bar.edge == Edge::Bottom { ctx.h - h } else { -2.0 }, ctx.w + 4.0, h + 2.0)
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let mut items: Vec<_> = order.iter().filter(|i| bar::present(st, **i)).map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Pills can stand closer or further apart: each takes half of that on either side.
    let space = st.cfg.bar.skins.get(PILLS).map_or(0.0, |s| s.space).max(LEAST - gap(st));
    let gap = gap(st);
    // On the full background nothing parts the icons from the network, nor from a pill before them.
    let pull = if st.cfg.bar.full && bar::after_pill(st) { gap } else { 0.0 };
    let join = if st.cfg.bar.full && bar::chat_by_pill(st) { gap } else { 0.0 };
    let loose = |i: Island| match i {
        Island::Chat => space - join,
        Island::Tray => -pull - if st.cfg.bar.full && bar::by_tray(st) { gap } else { 0.0 },
        i if i.is_pill() => space,
        _ => 0.0,
    };
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + loose(i.kind) + gap).sum();
        let (least, room) = (10.0 * bar::zoom(st) + (1 + bar::among(st).len()) as f32 * bar::slot(st, Island::Apps), ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::slot(st, Island::Apps), least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets. Blank space goes first, then those furthest from the pill.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| (matches!(i.kind, Island::Padding(_)), far(i))).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    items.iter_mut().for_each(|i| i.w += loose(i.kind));
    let items: Vec<_> = items.into_iter().map(|i| (i, st.cfg.bar.side(i.kind))).collect();
    let placed = split(&items, ctx.w, gap, MARGIN);
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - margin(st) - bar::pill_height(st) / 2.0 } else { margin(st) + bar::pill_height(st) / 2.0 };
    let place = |p: Placed<Island>| {
        let h = if p.kind == Island::Pill { bar::pill_height(st) } else { bar::height(st) };
        let x = if p.kind == Island::Tray { p.x - pull } else { p.x + loose(p.kind).max(0.0) / 2.0 };
        (p.kind, rect(x, line - h / 2.0, p.w - loose(p.kind), h))
    };
    placed.into_iter().map(place).collect()
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - margin(st) - bar::pill_height(st);
    // The bar stays in sight, however much there is to show.
    let s = (s.0, s.1.min(bottom - gap - MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(margin(st) + bar::pill_height(st) - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let strip = strip(st);
    if if bottom { y > ctx.h - strip } else { y < strip } {
        return above(st, ctx, rect(x, if bottom { ctx.h - strip } else { strip }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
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
    #[test]
    fn the_tray_and_the_network_are_one_row_on_the_full_background() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.tray.push(Default::default());
        let at = st.cfg.bar.order.iter().position(|i| *i == Island::Status).unwrap();
        st.cfg.bar.order.insert(at, Island::Tray);
        for i in [Island::Tray, Island::Status] {
            st.cfg.bar.keep(i, smooth_core::layout::Side::Right);
        }
        let mut gap = |full| {
            st.cfg.bar.full = full;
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
        let at = st.cfg.bar.order.iter().position(|i| *i == Island::Status).unwrap();
        st.cfg.bar.order.retain(|i| *i != Island::Chat);
        st.cfg.bar.order.splice(at..at, [Island::Chat, Island::Tray]);
        for i in [Island::Chat, Island::Tray, Island::Status] {
            st.cfg.bar.keep(i, smooth_core::layout::Side::Right);
        }
        for (full, before) in [(false, GAP), (true, 0.0)] {
            st.cfg.bar.full = full;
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
            st.cfg.bar.full = full;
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
            st.cfg.bar.full = full;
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
                link: None,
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
}

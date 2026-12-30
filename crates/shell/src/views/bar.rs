//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::glass::Coat;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::{Maker, Phase};
use smooth_core::bluetooth::{rings, DeviceKind};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{
    Ai, Backing, Bar, Count, Desks, Detail, DiskShows, Edge, Fill, Folder, GpuShows, Idle, Island, Marks, Meters, Percentage, Several, Showing, Skin, StartButton, Status, Symbol,
};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::glyphs;
use smooth_core::i18n::{comma, pair, plural, span, tr};
use smooth_core::stash::StashKind;
use smooth_core::status::Doing;
use smooth_core::tasks::Seat;
use smooth_core::usage::{seats, Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;
use smooth_platform::stats::{Disk, Gpu};
use smooth_platform::tray::Pace;

/// Sizes at the usual height of the bar. The views count in these; everybody else asks for the ones below.
const H: f32 = 40.0;
const PILL_H: f32 = 46.0;
pub const SLOT: f32 = 42.0;
/// As low as the bar can be with everything on it at its usual size.
const TIGHT: f32 = 34.0;
/// How large the things on the bar are. On a lower bar the space around them gives way first.
pub fn zoom(st: &State) -> f32 {
    let h = st.cfg.bar.height;
    if h < TIGHT {
        h / TIGHT
    } else {
        (h / H).max(1.0)
    }
}
/// The height in the units the views count in.
fn inner(st: &State) -> f32 {
    st.cfg.bar.height / zoom(st)
}
/// How much of the usual space is left: 0 when it is as tight as can be, 1 from the usual height on.
pub fn ease(st: &State) -> f32 {
    (inner(st) - TIGHT) / (H - TIGHT)
}
/// The pill in the same units.
fn pill_inner(st: &State) -> f32 {
    inner(st) + 2.0 + (PILL_H - H - 2.0) * ease(st)
}
pub fn height(st: &State) -> f32 {
    st.cfg.bar.height
}
pub fn pill_height(st: &State) -> f32 {
    pill_inner(st) * zoom(st)
}
/// The room of one app.
pub fn slot(st: &State, i: Island) -> f32 {
    slot_of(st, i) * zoom(st)
}
fn slot_of(st: &State, i: Island) -> f32 {
    SLOT + st.cfg.bar.skin(i).space
}
/// The space at the ends of an island. What the gaps between them cannot give comes off here, on both sides.
pub fn pad(st: &State, usual: f32) -> f32 {
    let give = (crate::layout::LEAST - crate::layout::GAP - st.cfg.bar.gap).max(0.0) / 2.0;
    (usual - give).max(usual.min(3.0))
}
/// As wide as the rings of the AI limits.
pub const PADDING: f32 = 40.0;
/// The sprite of the mark, among those of the apps, and the picture for it among the chosen ones.
pub const START: &str = "start:";
pub const BIN: &str = "shell:RecycleBinFolder";
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
/// The most room for words of one's own.
const WORDS_W: f32 = 320.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.wide(s, size, weight).max(self.wide(like, size, weight)).ceil() + 1.0;
        let sh = self.sh;
        self.add(w, |ui, r| {
            // Each in the middle of the island, two sizes next to each other could be a pixel apart. What is bigger stands alone.
            let up = if size < 14.0 { sh.baseline(s, size, weight) - sh.baseline("0", 13.0, 400) } else { 0.0 };
            ui.text(s, r.offset(0.0, -up), size, weight, col)
        });
    }
    fn wide(&self, s: &str, size: f32, weight: u16) -> f32 {
        self.sh.measure(s, size, weight, None).0
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

/// The colour an island was given, or that of the theme.
fn paint(st: &State, skin: &Skin) -> Color {
    Color::parse(&skin.colour).unwrap_or(st.pal.accent)
}
/// The colours of what is on an island: readable on the one behind it, and with its own highlight.
pub fn palette(st: &State, skin: &Skin) -> Palette {
    let mut p = st.pal;
    if skin.fill == Fill::Colour {
        let back = paint(st, skin);
        let ink = if back.contrast(Color::WHITE) >= 3.0 { Color::WHITE } else { smooth_core::color::rgb(0x16181d) };
        p = Palette { text: ink, dim: ink.alpha(0.78), faint: ink.alpha(0.55), track: ink.alpha(0.2), glow: ink.alpha(0.16), accent: ink, on_accent: back, ..p };
    }
    p.glow = match Color::parse(&skin.hover) {
        _ if !skin.highlight => p.glow.alpha(0.0),
        Some(c) => c.alpha(0.42),
        None => p.glow,
    };
    p
}
pub fn coat(st: &State, i: Island) -> Option<Coat> {
    let skin = st.cfg.bar.skin(i);
    let own = Color::parse(&skin.colour);
    Some(match skin.fill {
        Fill::Glass => return None,
        Fill::Shade => Coat { tint: Some(own.map_or(if st.pal.dark { Color::BLACK.alpha(0.42) } else { Color::WHITE.alpha(0.55) }, |c| c.alpha(0.45))), rim: None },
        Fill::Colour => Coat { tint: Some(paint(st, &skin)), rim: Some(st.pal.rim.0) },
        Fill::Outline => Coat { tint: None, rim: Some(own.unwrap_or(st.pal.dim)) },
        Fill::None => Coat { tint: None, rim: None },
    })
}
/// A picture somebody chose: a sign, or an image of their own.
pub fn chosen(st: &State, icon: &str, size: f32, col: Color) -> Option<Drawn> {
    match glyphs::picture(icon) {
        Some(path) => st.icon(path).map(|b| Drawn::Icon(b, 1.0)),
        None => glyphs::find(icon).map(|g| Drawn::Glyph(g, size, col)),
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let (h, z) = (if i == Island::Pill { pill_inner(st) } else { inner(st) }, zoom(st));
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    ((f.x * z).ceil(), h * z)
}
/// How wide the pill is, whatever is pointed at.
pub fn pill_width(st: &State, sh: &Shared, ctx: Ctx) -> f32 {
    size(st, sh, ctx, Island::Pill).0
}
pub fn draw(ui: &mut Ui, i: Island) {
    ui.c = palette(ui.st, &ui.st.cfg.bar.skin(i));
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    if let Island::Padding(_) = i {
        let s = ui.spot(ui.p.area(), tr("Blank space"), 0.0, Act::None);
        s.alt = Act::Open(What::Menu(Menu::Space(i)));
        s.glow = None;
        return;
    }
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i, ctx.monitor) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        let toast = st.toast.as_ref().filter(|_| i == Island::Pill && st.pill(ctx.monitor) == Pill::Toast);
        s.alt = toast.and_then(|t| super::note::about(st, &t.note, t.to == To::Flash)).unwrap_or(Act::Open(What::Menu(Menu::Bar(Some(i)))));
        s.detail = detail(st, i, ctx.monitor);
        s.take = match st.pill(ctx.monitor) {
            Pill::Shot if i == Island::Pill => st.shot.map(|s| s.id),
            Pill::Toast if i == Island::Pill => offered(st),
            _ => None,
        };
        s.tip = match i {
            // A number alone says neither which limit it is nor whether that much is used or left.
            Island::Ai => Some(s.detail.clone()).filter(|d| !d.is_empty()),
            Island::ShowDesktop => Some(s.label.clone()),
            // Without words on it, it says them when pointed at.
            Island::Chat if chat_by_pill(st) => Some(s.label.clone()),
            // What was left out, and which number it is.
            i if i.meter() && st.cfg.bar.meters != Meters::Full => Some(format!("{} · {}", s.label, s.detail)),
            Island::Pill if st.pill(ctx.monitor) == Pill::Idle && st.cfg.home.idle == Idle::Dot => Some(s.label.clone()),
            _ => None,
        };
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}

/// The meters, which need no new picture while what they say stays the same.
pub fn meters(st: &State) -> [(u64, String); 5] {
    use super::topic::*;
    [(MEMORY, Island::Memory), (CPU, Island::Cpu), (GPU, Island::Gpu), (DISKS, Island::Disk), (TRAFFIC, Island::Network)].map(|(t, i)| (t, detail(st, i, 0)))
}
/// Those with a curve. It moves on even then.
pub fn curves(st: &State) -> u64 {
    use super::topic::*;
    match st.cfg.bar.meters {
        Meters::Full if gpu(st).1 == GpuShows::Load => CPU | GPU,
        Meters::Full => CPU,
        _ => 0,
    }
}
/// The letter of all drives together.
const ALL: char = '*';
/// What the disk island is about. Several drives are as busy as the busiest.
fn disk(st: &State) -> Option<Disk> {
    let mut all = st.cfg.bar.drives(&st.stats.disks, |d| d.letter).iter().cloned();
    let one = all.next()?;
    Some(all.fold(one, |a, d| Disk { letter: ALL, free: a.free + d.free, total: a.total + d.total, busy: a.busy.max(d.busy), ..a }))
}
/// The graphics card, and what there is to tell about it. Not every one knows its temperature.
fn gpu(st: &State) -> (Option<&Gpu>, GpuShows) {
    let g = st.stats.gpus.first();
    (g, if g.is_some_and(|g| g.celsius.is_none()) && st.cfg.bar.gpu == GpuShows::Temperature { GpuShows::Load } else { st.cfg.bar.gpu })
}
/// The downloaded file the pill tells about, in the list of what was copied.
pub fn offered(st: &State) -> Option<u64> {
    let To::File(p) = &st.toast.as_ref()?.to else { return None };
    st.stash.items.iter().find(|i| matches!(&i.kind, StashKind::Files(f) if f[..] == [p.clone()])).map(|i| i.id)
}

/// What an island says, in words.
fn detail(st: &State, i: Island, monitor: isize) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => percent(part(s.mem_used, s.mem_total)) + comma() + &bytes(s.mem_used),
        Island::Cpu => percent(s.cpu),
        Island::Gpu => match gpu(st) {
            (None, _) => String::new(),
            (Some(g), GpuShows::Load) => percent(g.load),
            (Some(g), GpuShows::Memory) => percent(part(g.used, g.total)) + comma() + &bytes(g.used),
            (Some(g), GpuShows::Temperature) => g.celsius.map(|t| temperature(st, t)).unwrap_or_default(),
        },
        Island::Disk => disk(st).map_or(String::new(), |d| {
            let which = if d.letter == ALL { String::new() } else { format!("{}: ", d.letter) };
            which
                + &match st.cfg.bar.disk {
                    DiskShows::Free => tr("{} free").replace("{}", &bytes(d.free)),
                    DiskShows::Used => format!("{} {}", percent(part(d.total.saturating_sub(d.free), d.total)), tr("full")),
                    DiskShows::Activity => tr("{} active").replace("{}", &percent(d.busy)),
                }
        }),
        Island::Network => format!("{} {}{}{} {}", tr("Download"), speed(&st.cfg.bar, s.down), comma(), tr("Upload"), speed(&st.cfg.bar, s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st)
                .flat_map(|(p, all)| {
                    let b = p.balance.as_ref().filter(|_| all.is_empty()).map(|b| pair(&p.name, tr("{} left").replace("{}", &b.text())));
                    all.into_iter().map(|w| pair(format!("{} {}", p.name, super::widgets::window_name(&w)), limit(&st.cfg.ai, w.used))).chain(b)
                })
                .collect();
            all.join(comma())
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        Island::Own(id) => super::making::find(st, id).map_or(String::new(), |o| super::making::shown(st, o)),
        Island::Model => super::making::model_line(st).0,
        Island::Chat if st.talk.waits.is_some() => tr("Thinking…").into(),
        Island::Chat => st.cfg.models.chosen().map_or(String::new(), |m| m.name.clone()),
        Island::Weather => forecast(st).unwrap_or_default(),
        Island::Pill if st.pill(monitor) == Pill::Idle => {
            let says = if st.cfg.home.idle == Idle::Weather { forecast(st) } else { None }.unwrap_or_else(|| quiet(st));
            if st.unread() > 0 {
                says + comma() + &pair(tr("Notifications"), st.unread().to_string())
            } else {
                says
            }
        }
        _ => String::new(),
    }
}
fn forecast(st: &State) -> Option<String> {
    st.weather.as_ref().map(|w| degrees(st, w.temp) + comma() + super::widgets::sky_name(w.sky))
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island, monitor: isize) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill(monitor) {
            Pill::Toast => super::note::whole(st.toast.as_ref()?),
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (pair(&a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                [a, ..] if a.by != Maker::T3 => (a.by.name().into(), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Status => (st.status().map(|s| format!("{}: {}", s.app, s.text))?, Act::Toggle(What::Home)),
            Pill::Next(..) => (tr("Calendar").into(), Act::Toggle(What::Calendar)),
            Pill::Hint => (st.hint.as_ref().map(|h| format!("{} {}", h.what, h.how).trim().into())?, Act::Toggle(What::Home)),
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (pair(tr("Copy"), &st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(if st.cfg.pill.player { What::Player } else { What::Home })),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Gpu => w("Graphics card"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::ShowDesktop => Some((super::settings::island_name(st, i).into(), Act::ShowDesktop)),
        Island::Model => w("Local model"),
        // As the button among the apps does: a window that stays.
        Island::Chat if chat_by_pill(st) => Some((tr("Ask").into(), Act::App(CHAT.into()))),
        Island::Chat => Some((tr("Ask").into(), Act::Toggle(What::Ask))),
        Island::Weather => st.weather.as_ref().map(|_| (tr("Weather").into(), Act::Toggle(What::Weather))),
        Island::Own(id) => Some((super::making::find(st, id)?.name.clone(), Act::Toggle(What::Widget(i)))),
        Island::Status | Island::Apps | Island::Folders | Island::Tray | Island::Desktops | Island::Padding(_) => None,
    }
}

/// The AI accounts on the bar, each with the limits that stand for it. One that has none has a balance.
fn on_bar(st: &State) -> impl Iterator<Item = (&Plan, Vec<Window>)> {
    st.accounts.iter().zip(seats(&st.cfg.ai, &st.accounts)).filter(|x| x.1 == Showing::Bar).map(|(p, _)| (p, p.shown(&st.cfg.ai, utc(st))))
}
/// Limits around each other, the first one outside, in this colour until one is nearly used up.
fn limit_rings(ui: &Ui, r: Rect, all: &[Window], radius: f32, width: f32, quiet: Color) {
    for (i, w) in all.iter().enumerate() {
        let (c, v) = (&ui.c, w.used / 100.0);
        let col = if v > 0.8 { load_color(c, v) } else { quiet };
        ui.p.ring(r.cx(), r.cy(), radius - (width + 1.4) * i as f32, width, ui.st.cfg.ai.shown(v), col, load_track(c, v));
    }
}

/// 0–1, also of nothing.
pub fn part(used: u64, total: u64) -> f32 {
    used as f32 / total.max(1) as f32
}
pub fn percent(v: f32) -> String {
    smooth_core::i18n::percent((v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
pub fn words(ai: &Ai) -> &'static str {
    if ai.count == Count::Left {
        tr("{} left")
    } else {
        tr("{} used")
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    words(ai).replace("{}", &percent(ai.shown(used / 100.0)))
}
/// Bytes in a second, told in bits if that is what is wanted.
pub fn speed(bar: &Bar, v: f64) -> String {
    if !bar.bits {
        return format!("{}{}", bytes(v as u64), tr("/s"));
    }
    // Not in steps of 1024: that is how connections are sold and Windows tells their speed.
    let (v, unit) = match v * 8.0 {
        v if v >= 1e9 => (v / 1e9, tr("Gbps")),
        v if v >= 1e6 => (v / 1e6, tr("Mbps")),
        v => (v / 1e3, tr("Kbps")),
    };
    let v = if v >= 100.0 || unit == tr("Kbps") { format!("{v:.0}") } else { tenths(v) };
    format!("{v} {unit}")
}
/// One that is as wide as they usually get, so that the island does not change its size all the time.
fn wide_speed(bar: &Bar) -> String {
    speed(bar, if bar.bits { 11.1e6 } else { 93.1e6 })
}

/// Stands for the graphics card, for which the font has no sign.
const CARD: char = '\0';
fn sign(ui: &Ui, glyph: char, r: Rect, size: f32, col: Color) {
    if glyph != CARD {
        return ui.p.icon(glyph, r, size, col);
    }
    // A board with two fans, and its connector below.
    let k = size / 15.0;
    let (w, line) = (1.2 * k.max(0.8), |x, y, w, h| rect(r.cx() + x * k, r.cy() + y * k, w * k, h * k));
    ui.p.stroke(line(-7.5, -5.0, 15.0, 9.5), 1.8 * k, w, col);
    for x in [-5.7, 0.7] {
        ui.p.stroke(line(x, -2.8, 5.0, 5.0), 2.5 * k, w, col);
    }
    ui.p.fill(line(-5.0, 5.3, 6.5, 1.6), 0.5 * k, col);
}
fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        sign(ui, glyph, r, 10.0, c.dim);
    });
}
/// The last `n` loads.
pub fn curve(ui: &Ui, r: Rect, loads: &std::collections::VecDeque<f32>, n: usize, width: f32) {
    let last = loads.back().copied().unwrap_or(0.0);
    let all: Vec<f32> = std::iter::repeat_n(0.0, n.saturating_sub(loads.len())).chain(loads.iter().skip(loads.len().saturating_sub(n)).copied()).collect();
    ui.p.chart(r, &all, width, load_color(&ui.c, last), true);
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
fn in_units(st: &State, t: f32) -> (i32, &'static str) {
    let (t, unit) = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { (t * 1.8 + 32.0, "°F") } else { (t, "°C") };
    (t.round() as i32, unit)
}
pub fn degrees(st: &State, t: f32) -> String {
    format!("{}°", in_units(st, t).0)
}
/// That of a part of the computer. Beside loads and sizes the unit is part of it.
pub fn temperature(st: &State, t: f32) -> String {
    let (t, unit) = in_units(st, t);
    format!("{t} {unit}")
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    if st.sound.muted {
        g::MUTE
    } else {
        loud(st.sound.volume)
    }
}
pub fn loud(v: f32) -> char {
    match (v * 100.0) as u32 {
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else if b.saver {
        g::SAVER[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

/// What stands out about a battery. `rest` is for one that is simply there.
pub fn battery_color(b: &smooth_platform::power::Battery, c: &Palette, rest: Color) -> Color {
    if b.percent <= 10 && !b.plugged {
        c.bad
    } else if b.saver {
        c.warn
    } else if b.charging {
        c.good
    } else {
        rest
    }
}

pub fn device_glyph(k: DeviceKind) -> char {
    match k {
        DeviceKind::Other => g::BLUETOOTH,
        DeviceKind::Headphones => g::HEADPHONES,
        DeviceKind::Speaker => g::SPEAKER,
        DeviceKind::Keyboard => g::KEYBOARD,
        DeviceKind::Mouse => g::MOUSE,
        DeviceKind::Gamepad => g::GAMEPAD,
        DeviceKind::Phone => g::PHONE,
    }
}
/// The battery of a device is nobody's business until it runs out.
pub fn device_color(percent: u8, c: &Palette) -> Color {
    match percent {
        0..=10 => c.bad,
        11..=Status::LOW => c.warn,
        _ => c.dim,
    }
}

/// The symbols that open the quick settings, from left to right.
fn symbols(st: &State) -> Vec<Symbol> {
    let all = [
        (Symbol::Microphone, !st.in_use.microphone.is_empty()),
        (Symbol::Camera, !st.in_use.camera.is_empty()),
        (Symbol::Network, true),
        (Symbol::Sound, true),
        (Symbol::Battery, st.battery.is_some()),
    ];
    all.into_iter().filter(|(s, there)| *there && st.cfg.status.shows(*s)).map(|(s, _)| s).collect()
}
/// Is there always one of them to click on? What is only in use now and then does not count.
pub fn opens_quick(st: &State) -> bool {
    symbols(st).iter().any(|s| !matches!(s, Symbol::Microphone | Symbol::Camera))
}
/// What they say, in words.
pub fn status(st: &State) -> Vec<String> {
    let words = |s: &Symbol| match s {
        Symbol::Microphone => Some(tr("{} is listening").replace("{}", &st.app_name(st.in_use.microphone.first()?))),
        Symbol::Camera => Some(pair(tr("Camera in use"), st.app_name(st.in_use.camera.first()?))),
        Symbol::Network if st.net.flight => Some([tr("Airplane mode"), &st.net.name].join(" ").trim_end().to_string()),
        Symbol::Network if st.net.name.is_empty() => Some(tr("Not connected").to_string()),
        Symbol::Network => Some(st.net.name.clone()),
        Symbol::Sound if st.sound.muted => Some(tr("Muted").to_string()),
        Symbol::Sound => Some(format!("{} {}", tr("Volume"), percent(st.sound.volume))),
        Symbol::Battery => st.battery.as_ref().map(|b| smooth_core::i18n::percent(b.percent) + comma() + &super::quick::battery(b)),
        _ => None,
    };
    symbols(st).iter().filter_map(words).collect()
}

fn sky(f: &mut Flow, st: &State, w: &smooth_core::feeds::Weather) {
    let c = f.c;
    f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
    f.gap(5.0);
    f.text(&degrees(st, w.temp), 13.0, 600, c.text);
}
/// Whether a part of an island is wanted. Makes the room before it.
type Has<'x> = dyn FnMut(&mut Flow, &str, f32) -> bool + 'x;
/// How much of some memory is taken.
fn filled(f: &mut Flow, form: Meters, glyph: char, used: u64, total: u64, has: &mut Has) {
    let (c, v) = (f.c, part(used, total));
    if form != Meters::Full {
        return short(f, form, glyph, v, &percent(v), &percent(1.0));
    }
    if has(f, "ring", 0.0) {
        gauge(f, v, glyph);
    }
    if has(f, "number", 8.0) {
        f.sized(&percent(v), &percent(1.0), 13.0, 600, c.text);
    }
    if has(f, "amount", 6.0) {
        // As wide as with a digit after the point, which is not always there.
        const GB: u64 = 1 << 30;
        f.sized(&bytes(used), &bytes(total / GB * GB + GB * 4 / 5), 12.5, 400, c.dim);
    }
}
/// How hard something works, now and lately. `None`: nobody knows.
fn busy(f: &mut Flow, form: Meters, glyph: char, load: Option<f32>, lately: &std::collections::VecDeque<f32>, has: &mut Has) {
    let (c, says) = (f.c, load.map_or("–".into(), percent));
    if form != Meters::Full {
        return short(f, form, glyph, load.unwrap_or(0.0), &says, &percent(1.0));
    }
    if has(f, "icon", 0.0) {
        f.add(17.0, |ui, r| sign(ui, glyph, r, 15.0, c.dim));
    }
    if has(f, "number", 7.0) {
        f.sized(&says, &percent(1.0), 13.0, 600, c.text);
    }
    if has(f, "graph", 8.0) {
        f.add(52.0, |ui, r| curve(ui, rect(r.x, r.cy() - 9.0, r.w, 18.0), lately, 30, 1.6));
    }
}
/// One number with a ring around the sign, or all by itself. Then its colour has to say when it is too much.
fn short(f: &mut Flow, form: Meters, glyph: char, v: f32, says: &str, like: &str) {
    let c = f.c;
    if form == Meters::Number {
        let w = f.wide(says, 13.0, 600).max(f.wide(like, 13.0, 600)).ceil() + 1.0;
        return f.add(w, |ui, r| ui.center(says, r, 13.0, 600, if v > 0.8 { load_color(&c, v) } else { c.text }));
    }
    gauge(f, v, glyph);
    f.gap(6.0);
    f.sized(says, like, 13.0, 600, c.text);
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st, ctx),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return tray(f, st, ctx),
        Island::Folders => return folders(f, st),
        Island::Padding(_) => return f.gap(PADDING),
        Island::Desktops => return desks(f, st),
        Island::ShowDesktop => {
            let own = glyphs::find(&st.cfg.bar.skin(i).icon);
            return f.add(f.h, |ui, r| ui.p.icon(own.unwrap_or(g::SCREEN), r, 18.0, c.text));
        }
        Island::Status => {
            let near = by_tray(st);
            let mut lead = match near {
                true if backed(st) => 4.0,
                true => 11.0,
                false => 9.0,
            };
            let start = if near { 0.0 } else { 6.0 };
            f.gap(start);
            let mut chunk = |f: &mut Flow, label: &str, detail: String, tip: Option<String>, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(std::mem::replace(&mut lead, 9.0));
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Bar(Some(i))));
                    s.detail = detail;
                    s.tip = tip;
                }
            };
            if let Some(w) = st.weather.as_ref().filter(|_| st.cfg.status.shows(Symbol::Weather) && !st.cfg.bar.order.contains(&Island::Weather)) {
                chunk(f, tr("Weather"), degrees(st, w.temp), None, Act::Toggle(What::Weather), &mut |f| sky(f, st, w));
            }
            if let Some(l) = st.keyboard.layout() {
                chunk(f, tr("Keyboard language"), l.name.clone(), Some(l.name.clone()), Act::Open(What::Menu(Menu::Keyboard)), &mut |f| {
                    // As wide as the widest of them, so that the clock stays where it is.
                    let widest = st.keyboard.layouts.iter().map(|l| l.short.as_str()).max_by(|a, b| f.wide(a, 12.5, 600).total_cmp(&f.wide(b, 12.5, 600)));
                    f.sized(st.keyboard.sign.unwrap_or(&l.short), widest.unwrap_or(""), 12.5, 600, c.dim);
                });
            }
            let rings = if st.cfg.status.devices { rings(&st.net.devices) } else { vec![] };
            if !rings.is_empty() {
                let words: Vec<_> = rings.iter().map(|(d, v)| format!("{} {}", d.name, smooth_core::i18n::percent(*v))).collect();
                chunk(f, "Bluetooth", words.join(comma()), Some(words.join(" · ")), Act::Toggle(What::Quick(Quick::Bluetooth)), &mut |f| {
                    for (n, (d, v)) in rings.iter().enumerate() {
                        f.gap(if n > 0 { 7.0 } else { 0.0 });
                        f.add(20.0, |ui, r| {
                            let col = device_color(*v, &c);
                            ui.p.ring(r.cx(), r.cy(), 9.0, 2.0, *v as f32 / 100.0, col, c.track);
                            ui.p.icon(device_glyph(d.kind), r, 9.0, col);
                        });
                    }
                });
            }
            let shown = symbols(st);
            if !shown.is_empty() {
                let words = status(st);
                chunk(f, tr("Quick settings"), words.join(comma()), Some(words.join(" · ")), Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                    for (n, s) in shown.iter().enumerate() {
                        if n > 0 {
                            f.gap(if matches!(shown[n - 1], Symbol::Microphone | Symbol::Camera) { 7.0 } else { 8.0 });
                        }
                        match (s, &st.battery) {
                            (Symbol::Microphone, _) => f.icon(g::MIC, 13.0, c.warn),
                            (Symbol::Camera, _) => f.icon(g::CAMERA, 13.0, c.good),
                            // Wi-Fi can stay on in airplane mode, and then nothing else would tell.
                            (Symbol::Network, _) if st.net.flight => f.icon(g::AIRPLANE, 15.0, c.text),
                            (Symbol::Network, _) => f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim }),
                            (Symbol::Sound, _) => f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text }),
                            (Symbol::Battery, Some(b)) => {
                                f.icon(battery_glyph(b), 17.0, battery_color(b, &c, c.text));
                                let low = b.percent <= Status::LOW && !b.plugged;
                                let number = match st.cfg.status.battery_percent {
                                    Percentage::Always => true,
                                    Percentage::Low => low,
                                    Percentage::Never => false,
                                };
                                if number {
                                    f.gap(3.0);
                                    f.sized(&smooth_core::i18n::percent(b.percent), &percent(1.0), 12.5, 400, c.dim);
                                }
                            }
                            _ => {}
                        }
                    }
                });
            }
            let date = st.bar_date(st.cfg.status.date);
            // With everything hidden there would be no island left to click on.
            let clock = st.cfg.status.shows(Symbol::Clock) || date.is_empty() && f.x == start;
            if !clock && date.is_empty() {
                f.gap(6.0);
                return;
            }
            let long = st.long_date(day) + &st.second(day).map_or(String::new(), |d| format!(" · {}", d.full));
            let (name, opens) = if st.cfg.status.calendar { ("Calendar", What::Calendar) } else { ("Home", What::Home) };
            chunk(f, tr(name), format!("{long}{}{}", comma(), st.clock(minutes(st.now))), Some(smooth_core::i18n::capital(&long)), Act::Toggle(opens), &mut |f| {
                let (time, like) = (st.bar_clock(st.now), st.bar_clock(20 * 3600));
                if !clock {
                    return f.text(&date, 13.0, 400, c.dim);
                }
                if st.cfg.status.two_lines && !date.is_empty() {
                    let w = f.wide(&date, 11.0, 400).max(f.wide(&time, 12.5, 600)).max(f.wide(&like, 12.5, 600)).ceil() + 1.0;
                    return f.add(w, |ui, r| {
                        ui.center(&time, rect(r.x, r.cy() - 16.0, r.w, 17.0), 12.5, 600, c.text);
                        ui.center(&date, rect(r.x, r.cy() + 1.0, r.w, 14.0), 11.0, 400, c.dim);
                    });
                }
                if !date.is_empty() {
                    f.text(&date, 13.0, 400, c.dim);
                    f.gap(7.0);
                }
                f.sized(&time, &like, 13.5, 600, c.text);
            });
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    let form = if i.meter() { st.cfg.bar.meters } else { Meters::Full };
    // A ring is as far from the round end as from the edges.
    let (before, after) = match form {
        _ if i == Island::Chat && chat_by_pill(st) => (7.0, 7.0),
        Meters::Full => (10.0, 14.0),
        Meters::Compact if i != Island::Network => (8.0, 11.0),
        _ => (12.0, 12.0),
    };
    f.gap(pad(st, before));
    // A sign of one's own takes the place of the usual one, or comes first where there is none.
    let own = glyphs::find(&st.cfg.bar.skin(i).icon);
    let usual = |usual: char| own.unwrap_or(usual);
    let quiet_ai = i == Island::Ai && matches!(st.cfg.ai.detail, Detail::Rings | Detail::Apart);
    if let Some(g) = own.filter(|_| matches!(i, Island::Network | Island::ScreenTime | Island::Ai) && form == Meters::Full && !quiet_ai) {
        f.icon(g, 14.0, c.dim);
        f.gap(8.0);
    }
    // Room only between two parts that are both there.
    let mut any = false;
    let mut has = |f: &mut Flow, part: &str, gap: f32| {
        let on = st.cfg.bar.has(i, part);
        if on {
            f.gap(if any { gap } else { 0.0 });
            any = true;
        }
        on
    };
    match i {
        Island::Memory => filled(f, form, usual(g::MEMORY), st.stats.mem_used, st.stats.mem_total, &mut has),
        Island::Cpu => busy(f, form, usual(g::CPU), Some(st.stats.cpu), &st.cpu, &mut has),
        Island::Gpu => match gpu(st) {
            (Some(g), GpuShows::Memory) => filled(f, form, usual(CARD), g.used, g.total, &mut has),
            (Some(Gpu { celsius: Some(t), .. }), GpuShows::Temperature) => {
                if form != Meters::Number {
                    f.gap(12.0 - before);
                    f.add(17.0, |ui, r| sign(ui, usual(CARD), r, 15.0, c.dim));
                    f.gap(7.0);
                }
                f.sized(&temperature(st, *t), &temperature(st, 88.0), 13.0, 600, c.text);
            }
            (g, _) => busy(f, form, usual(CARD), g.map(|g| g.load), st.gpu.of(g.map_or(0, |g| g.id)), &mut has),
        },
        Island::Disk => {
            let d = disk(st).unwrap_or_default();
            let full = if d.total > 0 { 1.0 - part(d.free, d.total) } else { 0.0 };
            let (v, says, like) = match st.cfg.bar.disk {
                DiskShows::Free => (full, bytes(d.free), String::new()),
                DiskShows::Used => (full, percent(full), percent(1.0)),
                DiskShows::Activity => (d.busy, percent(d.busy), percent(1.0)),
            };
            if form != Meters::Full {
                short(f, form, usual(g::DISK), v, &says, &like);
            } else {
                if has(f, "ring", 0.0) {
                    gauge(f, v, usual(g::DISK));
                }
                if has(f, "number", 8.0) {
                    f.sized(&says, &like, 13.0, 600, c.text);
                    if st.cfg.bar.disk == DiskShows::Free {
                        f.gap(5.0);
                        f.text(tr("free"), 12.5, 400, c.dim);
                    }
                }
            }
        }
        // One above the other, and the one that comes in at the bottom.
        Island::Network if form != Meters::Full => {
            let lines = [('↑', st.stats.up, -14.5), ('↓', st.stats.down, 0.5)].map(|(way, v, y)| (way.to_string(), speed(&st.cfg.bar, v), y));
            let w = lines.iter().map(|l| f.wide(&l.1, 11.5, 400)).fold(f.wide(&wide_speed(&st.cfg.bar), 11.5, 400), f32::max).ceil() + 1.0;
            f.add(13.0 + w, |ui, r| {
                for (way, v, y) in &lines {
                    let l = rect(r.x, r.cy() + y, r.w, 14.0);
                    ui.text(way, l, 11.5, 600, c.accent);
                    ui.text(v, rect(l.x + 13.0, l.y, w, l.h), 11.5, 400, c.text);
                }
            });
        }
        Island::Network => {
            for (name, glyph, v) in [("download", "↓", st.stats.down), ("upload", "↑", st.stats.up)] {
                if has(f, name, 8.0) {
                    f.text(glyph, 13.0, 600, c.accent);
                    f.gap(4.0);
                    f.sized(&speed(&st.cfg.bar, v), &wide_speed(&st.cfg.bar), 12.5, 400, c.text);
                }
            }
        }
        Island::Ai => {
            let cfg = &st.cfg.ai;
            // Small things, quiet until a limit is nearly used up. The rest is a click away.
            let quiet = matches!(cfg.detail, Detail::Rings | Detail::Apart);
            let marks = matches!(cfg.detail, Detail::Apart | Detail::Marks);
            // The rings, their lines, and the mark in them.
            let (size, width, mark) = match (marks, cfg.both) {
                (true, true) => (29.0, 2.2, 11.0),
                (true, false) => (26.0, 2.3, 13.0),
                (false, both) if quiet || both => (23.5, 2.3, 0.0),
                _ => (20.0, 3.0, 0.0),
            };
            let mut all: Vec<_> = on_bar(st).filter(|(p, w)| !w.is_empty() || p.balance.is_some()).map(|(p, w)| (Some(p), w)).collect();
            if cfg.detail == Detail::Rings && !cfg.both {
                let first: Vec<_> = all.iter().filter_map(|x| x.1.first().cloned()).take(3).collect();
                all.retain(|x| x.1.is_empty());
                if !first.is_empty() {
                    all.insert(0, (None, first));
                }
            }
            if all.is_empty() {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
            let edge = (f.h - size) / 2.0;
            for (i, (p, windows)) in all.iter().enumerate() {
                let ringed = !windows.is_empty();
                match i {
                    0 if quiet && ringed => f.x = edge,
                    0 => {}
                    _ => f.gap(if quiet && ringed { 8.0 } else { 12.0 }),
                }
                let mark = if ringed { mark } else { 16.0 };
                if ringed || marks {
                    f.add(if ringed { size } else { mark }, |ui, r| {
                        limit_rings(ui, r, windows, (size - width) / 2.0, width, if quiet { c.dim } else { c.accent });
                        if let Some(p) = p.filter(|_| marks) {
                            super::marks::draw(ui.p, &p.maker, r.center(mark, mark), c.text);
                        }
                    });
                }
                let Some(p) = p.filter(|_| !(quiet && ringed)) else { continue };
                f.gap(if ringed || marks { 7.0 } else { 0.0 });
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                for (i, w) in windows.iter().enumerate() {
                    f.gap(if i > 0 { 6.0 } else { 0.0 });
                    // A limit changes every few minutes, not all the time like a load, so no room is kept for more digits.
                    f.sized(&percent(cfg.shown(w.used / 100.0)), "", 13.0, 600, if i > 0 { c.dim } else { c.text });
                }
                if let Some(b) = p.balance.as_ref().filter(|_| !ringed) {
                    f.text(&b.text(), 13.0, 600, if b.amount > 0.0 { c.text } else { c.bad });
                }
            }
            if quiet && all.last().is_some_and(|x| !x.1.is_empty()) {
                f.x += edge;
                return;
            }
        }
        Island::Github => {
            let (today, week) = week(st, day);
            if has(f, "icon", 0.0) {
                f.icon(usual(g::CODE), 14.0, c.dim);
            }
            if has(f, "number", 8.0) {
                f.text(&today.to_string(), 13.0, 600, c.text);
                f.gap(5.0);
                f.text(tr("today"), 12.5, 400, c.dim);
            }
            if has(f, "week", 9.0) {
                for (i, level) in week.into_iter().enumerate() {
                    f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                    f.gap(if i < 6 { 3.0 } else { 0.0 });
                }
            }
        }
        Island::ScreenTime => {
            if has(f, "apps", 0.0) {
                for (id, _) in st.screen.top(day, 3) {
                    f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                    f.gap(3.0);
                }
            }
            if has(f, "time", 5.0) {
                f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
            }
        }
        Island::Model => {
            let (name, card) = super::making::model_line(st);
            if has(f, "icon", 0.0) {
                f.icon(usual(g::ROBOT), 15.0, c.dim);
            }
            if has(f, "name", 7.0) {
                f.text(&name, 13.0, 600, if st.local.as_ref().is_some_and(|l| !l.models.is_empty()) { c.text } else { c.dim });
            }
            if has(f, "graphics", 6.0) {
                // Not every card tells.
                card.iter().for_each(|p| f.sized(p, "88%", 12.5, 400, c.dim));
            }
        }
        Island::Weather => {
            f.gap(pad(st, 4.0) - 3.0);
            st.weather.iter().for_each(|w| sky(f, st, w));
        }
        Island::Chat if chat_by_pill(st) => f.icon(usual(g::CHAT), 19.0, if st.talk.waits.is_some() { c.accent } else { c.text }),
        Island::Chat => {
            f.icon(usual(g::CHAT), 15.0, c.accent);
            f.gap(7.0);
            let name = || st.cfg.models.chosen().map_or(tr("Ask").into(), |m| format!("{} {}", tr("Ask"), m.name.chars().take(20).collect::<String>()));
            f.text(&if st.talk.waits.is_some() { tr("Thinking…").into() } else { name() }, 13.0, 600, c.text);
        }
        Island::Own(id) => {
            let Some(o) = super::making::find(st, id) else { return };
            match own {
                Some(g) => f.icon(g, 14.0, c.dim),
                None => f.text(&o.name.chars().take(20).collect::<String>(), 12.5, 400, c.dim),
            }
            f.gap(7.0);
            let bad = st.readings.get(&id).is_some_and(|r| r.trouble.is_some());
            f.text(&super::making::shown(st, o), 13.0, 600, if bad { c.dim } else { c.text });
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match st.desktops.get(&ctx.monitor) {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(pad(st, after));
}

/// What was done on GitHub today, and how much on each of the last seven days.
fn week(st: &State, day: Date) -> (u32, [u8; 7]) {
    let on = |d: Date| st.github.iter().find(|x| x.0 == d);
    (on(day).map_or(0, |d| d.2), std::array::from_fn(|i| on(day.add(i as i64 - 6)).map_or(0, |d| d.1)))
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

/// Whether one strip of glass is always behind the bar. Nothing parts the islands then.
fn backed(st: &State) -> bool {
    st.cfg.bar.backing == Backing::Always
}
/// Whether there is anything to show of an island that is switched on.
pub fn present(st: &State, i: Island) -> bool {
    match i {
        Island::Folders => apart(st).next().is_some(),
        Island::Weather => st.weather.is_some(),
        Island::Chat => !chat_inside(st),
        Island::Tray => !st.tray_icons().is_empty(),
        _ => true,
    }
}
/// Whether the pill has the button of the chat. Without a model there is nobody to talk to.
pub fn chat_inside(st: &State) -> bool {
    st.cfg.home.chat_inside && st.cfg.models.chosen().is_some()
}
/// The folders on an island of their own.
fn apart(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.folders.iter().enumerate().filter(|f| f.1.among.is_none()).map(|f| f.0)
}
/// The folders among the pinned apps, and after how many of them.
pub fn among(st: &State) -> Vec<(usize, usize)> {
    st.cfg.bar.folders.iter().enumerate().filter_map(|(n, f)| Some((n, f.among?))).collect()
}
/// The island a folder is on.
pub fn folder_home(st: &State, n: usize) -> Island {
    if st.cfg.bar.folders.get(n).is_some_and(|f| f.among.is_some()) {
        Island::Apps
    } else {
        Island::Folders
    }
}
/// The place of the Start button on the island of the apps.
pub fn start_button(st: &State, apps: Rect) -> Rect {
    rect(apps.x + 5.0 * zoom(st), apps.y, slot(st, Island::Apps), apps.h)
}
/// The place of a folder on its island.
pub fn folder_button(st: &State, ctx: Ctx, island: Rect, n: usize) -> Rect {
    let on = folder_home(st, n);
    let at = if on == Island::Apps {
        start_shown(st, ctx) as usize + smooth_core::tasks::seats(&st.tasks_on(ctx.monitor), ctx.apps, &among(st)).iter().position(|s| *s == Seat::Folder(n)).unwrap_or(0)
    } else {
        apart(st).position(|m| m == n).unwrap_or(0)
    };
    rect(island.x + 5.0 * zoom(st) + at as f32 * slot(st, on), island.y, slot(st, on), island.h)
}

/// The picture of a folder: the one it was given, or the apps in it.
pub fn folder_tile(st: &State, c: &Palette, f: &Folder) -> Drawn {
    let one = |id: &String| {
        let key = st.cfg.bar.icons.get(id).unwrap_or(id);
        st.icon(key).map_or_else(|| Drawn::Letter(st.app_name(id)), |b| Drawn::Icon(b, 1.0))
    };
    let own = chosen(st, &f.icon, 16.0, c.text);
    // A picture of one's own needs no tile around it.
    if let (Some(Drawn::Icon(..)), true) = (&own, own.is_some()) {
        return own.unwrap();
    }
    let kids = match own {
        Some(d) => vec![d],
        None if f.apps.is_empty() => vec![Drawn::Glyph(g::FOLDER, 14.0, c.dim)],
        None => f.apps.iter().take(4).map(one).collect(),
    };
    Drawn::Tile(c.track, kids)
}

fn folder(f: &mut Flow, st: &State, on: Island, n: usize) {
    let c = f.c;
    let Some(folder) = st.cfg.bar.folders.get(n) else { return };
    f.add(slot_of(st, on), |ui, r| {
        let a = r.center(30.0, 30.0);
        let key = format!("folder:{n}");
        ui.out.sprites.push(Sprite { key: key.clone(), r: a, draw: folder_tile(st, &c, folder), badge: None, magnify: true });
        let s = ui.spot(r.center(38.0, 34.0), &folder.name, 11.0, Act::Toggle(What::Folder(n)));
        s.alt = Act::Open(What::Menu(Menu::Folder(n)));
        s.tip = Some(folder.name.clone());
        s.drag = folder.among.is_some().then(|| key.clone());
        s.pic = Some(key);
    });
}
fn folders(f: &mut Flow, st: &State) {
    f.gap(5.0);
    apart(st).for_each(|n| folder(f, st, Island::Folders, n));
    f.gap(5.0);
}

/// Whether the network stands right after the icons: then they are one row.
pub fn by_tray(st: &State) -> bool {
    let part = st.cfg.bar.part(st.cfg.bar.side(Island::Status));
    let shown: Vec<_> = part.into_iter().filter(|i| present(st, *i)).collect();
    shown.windows(2).any(|w| w == [Island::Tray, Island::Status])
}
/// Whether a pill stands right before the icons. On the full background nothing parts them, so its space is enough.
pub fn after_pill(st: &State) -> bool {
    let part = st.cfg.bar.part(st.cfg.bar.side(Island::Tray));
    let shown: Vec<_> = part.into_iter().filter(|i| present(st, *i)).collect();
    shown.windows(2).any(|w| (w[0].is_pill() || matches!(w[0], Island::Pill | Island::Weather)) && w[1] == Island::Tray)
}
/// Whether the chat stands right before the pill. The pill has the words then, and the chat only its sign.
pub fn chat_by_pill(st: &State) -> bool {
    let part = st.cfg.bar.part(st.cfg.bar.side(Island::Pill));
    let shown: Vec<_> = part.into_iter().filter(|i| present(st, *i)).collect();
    shown.windows(2).any(|w| w == [Island::Chat, Island::Pill])
}
/// The icons that were pinned, and how many of them a screen has room for.
fn pinned_tray(st: &State, ctx: Ctx) -> (Vec<usize>, usize) {
    let pins = st.tray_pins();
    let most = ((ctx.w * 0.18 / 32.0 / zoom(st)) as usize).max(2);
    let visible = pins.len().min(most);
    (pins, visible)
}
/// What is behind the arrow.
pub fn other_tray(st: &State, ctx: Ctx) -> Vec<usize> {
    let (pins, visible) = pinned_tray(st, ctx);
    let mut all = st.tray_icons();
    all.retain(|i| !pins[..visible].contains(i));
    all
}
/// The icons that were pinned, and the way to the others.
fn tray(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let (pins, visible) = pinned_tray(st, ctx);
    let close = backed(st) && after_pill(st);
    f.gap(if close { 0.0 } else { 6.0 });
    f.add(if close { 22.0 } else { 28.0 }, |ui, r| {
        let own = glyphs::find(&st.cfg.bar.skin(Island::Tray).icon);
        // To where they open.
        let way = if st.cfg.bar.edge == Edge::Top { g::DOWN } else { g::UP };
        ui.p.icon(own.unwrap_or(way), r, if own.is_some() { 15.0 } else { 11.0 }, c.dim);
        let s = ui.spot(r.center(r.w, 32.0), tr("Other background icons"), 11.0, Act::Toggle(What::Widget(Island::Tray)));
        s.alt = Act::Open(What::Menu(Menu::Bar(Some(Island::Tray))));
        s.tip = Some(tr("Other background icons").into());
    });
    for &i in &pins[..visible] {
        f.add(30.0 + st.cfg.bar.skin(Island::Tray).space, |ui, r| {
            let (sprite, key) = (format!("tray:{i}"), st.tray[i].pin_key.clone());
            let held = st.tray_drag.as_ref().is_some_and(|d| d.key == key);
            if held {
                // It hangs on the pointer, and this is where it would go.
                ui.p.fill(r.center(26.0, 26.0), 9.0, c.track);
            } else {
                let draw = st.icon(&sprite).map_or_else(|| Drawn::Letter(String::new()), |b| Drawn::Icon(b, 1.0));
                ui.out.sprites.push(Sprite { key: sprite.clone(), r: r.center(16.0, 16.0), draw, badge: None, magnify: true });
            }
            let label = super::extras::tray_label(st, i);
            let s = ui.spot(r.center(30.0, 32.0), &label, 11.0, Act::Tray(i));
            (s.alt, s.tip, s.drag) = (Act::TrayMenu(i), Some(label), Some(key));
            s.pic = (!held).then_some(sprite);
        });
    }
    // The icons have their space within, which is enough where no round end follows.
    if !(backed(st) && by_tray(st)) {
        f.gap(2.0);
    }
}

/// What a virtual desktop is called.
pub fn desk_name(st: &State, n: usize) -> String {
    match st.desks.all.get(n).map_or("", |d| &d.name) {
        "" => tr("Desktop {}").replace("{}", &(n + 1).to_string()),
        name => format!("{} · {name}", n + 1),
    }
}
fn desks(f: &mut Flow, st: &State) {
    let c = f.c;
    f.gap(8.0);
    for (n, d) in st.desks.all.iter().enumerate() {
        let on = n == st.desks.shown;
        let w = if st.cfg.bar.desktops == Desks::Numbers || on { 26.0 } else { 18.0 };
        f.add(w, |ui, r| {
            let name = desk_name(st, n);
            let s = ui.spot(r.center(w, 30.0), &name, 10.0, Act::Desktop(n));
            s.alt = Act::Open(What::Menu(Menu::Desktops));
            s.role = Role::Radio(on);
            s.tip = Some(name);
            if st.cfg.bar.desktops == Desks::Dots {
                let (w, col) = if on { (20.0, c.accent) } else { (7.0, c.faint) };
                // It keeps its identity, so it stretches when it becomes the one that is shown.
                return ui.out.sprites.push(Sprite { key: format!("desk:{}", d.id), r: r.center(w, 7.0), draw: Drawn::Dot(col), badge: None, magnify: false });
            }
            if on {
                ui.p.fill(r.center(22.0, 22.0), 11.0, c.accent);
            }
            ui.center(&(n + 1).to_string(), r, 12.0, 600, if on { c.on_accent } else { c.dim });
        });
    }
    f.gap(8.0);
}

/// What the icon of a task is about: its app, or one window when each has its own.
pub struct AppButton {
    pub name: String,
    pub act: Act,
    pub menu: Act,
    key: String,
}
pub fn button(st: &State, t: &smooth_core::tasks::Task) -> AppButton {
    let id = t.id.clone();
    match st.one(t) {
        Some(w) => AppButton { name: w.title.clone(), act: Act::One(id.clone(), w.hwnd), key: st.icon_of(&id, w.hwnd), menu: Act::Open(What::Menu(Menu::One(id, w.hwnd))) },
        None => AppButton { name: st.app_name(&id), act: Act::App(id.clone()), key: id.clone(), menu: Act::Open(What::Menu(Menu::App(id))) },
    }
}

/// How wide the title next to an icon is, and all of them together. They share what the icons leave of a good part of the
/// screen, and go when that is too little to read.
pub fn titles(st: &State, ctx: Ctx) -> (f32, f32) {
    if !st.cfg.bar.titles || st.cfg.bar.several != Several::Apart {
        return (0.0, 0.0);
    }
    let all = st.tasks_on(ctx.monitor);
    let n = all.iter().filter(|t| !t.windows.is_empty()).count() as f32;
    let each = ((ctx.w * 0.42 - all.len() as f32 * slot(st, Island::Apps)) / n.max(1.0)).min(130.0).floor();
    if each < 44.0 {
        (0.0, 0.0)
    } else {
        (each, each * n)
    }
}

/// Where the icon of an app goes. The dot next to it needs its place on a low bar too.
fn place(r: Rect, icon: f32, edge: Edge, ease: f32) -> Rect {
    let (x, y) = edge.inward(2.0 - ease);
    rect(r.cx() - icon / 2.0 + x, r.cy() - icon / 2.0 + y, icon, icon)
}
/// The place of a mark that begins there along the bar. Icons grow away from the edge of the screen, so it is on the side
/// of the edge.
fn mark(r: Rect, edge: Edge, from: f32, len: f32, ease: f32) -> Rect {
    rect(from, if edge == Edge::Top { r.y + 1.6 + ease } else { r.bottom() - 5.0 - ease }, len, 3.4)
}
/// Whether the island of the apps begins with the button for Start. Without it there has to be another way there, and
/// something else on the island.
fn start_shown(st: &State, ctx: Ctx) -> bool {
    st.cfg.bar.start_button != StartButton::Hidden || !st.cfg.general.win_key || st.tasks_on(ctx.monitor).is_empty()
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let (c, edge, ease) = (f.c, st.cfg.bar.edge, ease(st));
    // A low bar has no room for large ones.
    let icon = st.cfg.bar.icon_size.min(inner(st) - 8.0);
    let slot = slot_of(st, Island::Apps);
    let title = titles(st, ctx).0 / zoom(st);
    f.gap(5.0);
    if start_shown(st, ctx) {
        f.add(slot, |ui, r| {
            let a = r.center(36.0, 32.0);
            let draw = match st.cfg.bar.start_button {
                StartButton::Squares => Drawn::Squares,
                StartButton::Picture => st.cfg.bar.icons.get(START).and_then(|p| st.icon(p)).map_or(Drawn::Mark, |b| Drawn::Icon(b, 1.0)),
                _ => chosen(st, &st.cfg.bar.skin(Island::Apps).icon, 20.0, c.text).unwrap_or(Drawn::Mark),
            };
            ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw, badge: None, magnify: true });
            let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
            s.alt = Act::Open(What::Menu(Menu::Start));
            s.pic = Some(START.into());
        });
    }
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for seat in smooth_core::tasks::seats(&tasks, n, &among(st)) {
        let i = match seat {
            Seat::Folder(n) => {
                folder(f, st, Island::Apps, n);
                continue;
            }
            Seat::App(i) => i,
        };
        let t = &tasks[i];
        let title = if t.windows.is_empty() { 0.0 } else { title };
        f.add(slot + title, |ui, all| {
            let r = rect(all.x, all.y, all.w - title, all.h);
            let AppButton { name, act, menu, key } = button(st, t);
            let on = t.windows.contains(&st.active);
            let recent = |t: &smooth_core::tasks::Task| t.windows.is_empty() && !t.pinned;
            if recent(t) && (i == 0 || !recent(&tasks[i - 1])) {
                ui.p.fill(rect(all.x - 0.5, all.cy() - 9.0, 1.0, 18.0), 0.5, c.track);
            }
            if title > 0.0 {
                ui.text(&name, rect(r.right() - 2.0, r.y, title - 6.0, r.h), 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
            }
            let alert = st.alert(t);
            let open = if t.windows.is_empty() || key != t.id { String::new() } else { comma().to_string() + &plural(t.windows.len() as u64, "window", "windows") };
            let s = ui.spot(all.center(38.0 + title, 34.0), &format!("{name}{open}"), 11.0, act);
            s.alt = menu;
            let progress = st.progress(t);
            let far = progress.map(|p| smooth_core::i18n::percent(p.percent));
            s.tip = st.cfg.bar.labels.then(|| far.as_ref().map_or(name.clone(), |p| format!("{name} · {p}")));
            s.drag = Some(key.clone());
            s.pic = s.drag.clone();
            let badge = st.badge(t);
            s.detail = match (far, &badge) {
                (Some(p), _) => p,
                (_, Some(Badge::Number(n))) => n.clone(),
                _ if alert => tr("Wants your attention").into(),
                _ => String::new(),
            };
            let icon = place(r, icon, edge, ease);
            // Windows knows nothing of our own window, and would draw an empty page.
            let look = st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id);
            let draw = match (Desk::by_id(look), st.app_icon(&t.id)) {
                (Some(d), _) => Drawn::Glyph(d.glyph(), 20.0, c.text),
                (_, Some(b)) => Drawn::Icon(b, 1.0),
                _ => Drawn::Letter(name),
            };
            ui.out.sprites.push(Sprite { key: key.clone(), r: icon, draw, badge, magnify: true });
            if alert {
                ui.p.fill(r.center(36.0, 34.0), 11.0, c.warn.alpha(0.22));
            }
            if let Some(p) = progress {
                // The dot grows along a line below it. It comes first, since each goes beneath the ones before.
                let col = match p.pace {
                    Pace::Going => c.accent,
                    Pace::Paused => c.warn,
                    Pace::Failed => c.bad,
                };
                let mut line = |key: String, w, col| ui.out.sprites.push(Sprite { key, r: mark(r, edge, icon.x, w, ease), draw: Drawn::Dot(col), badge: None, magnify: false });
                line(format!("dot:{key}"), (icon.w * p.percent as f32 / 100.0).max(4.0), col);
                line(format!("line:{key}"), icon.w, c.faint.alpha(c.faint.a * 0.6));
            } else if !t.windows.is_empty() && (alert || st.cfg.bar.marks != Marks::None) {
                let lines = st.cfg.bar.marks == Marks::Lines;
                let w = match t.windows.len() {
                    _ if lines => icon.w * if on || alert { 1.0 } else { 0.6 },
                    _ if on || alert => 16.0,
                    1 => 4.0,
                    _ => 9.0,
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{key}"), r: mark(r, edge, r.cx() - w / 2.0, w, ease), draw: Drawn::Dot(col), badge: None, magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(slot, |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    if st.cfg.bar.recycle_bin {
        f.add(slot, |ui, r| {
            ui.p.icon(g::DELETE, r, 18.0, c.dim);
            let s = ui.spot(r.center(38.0, 34.0), tr("Recycle Bin"), 11.0, Act::Url(BIN.into()));
            s.alt = Act::Open(What::Menu(Menu::RecycleBin));
            s.tip = st.cfg.bar.labels.then(|| tr("Recycle Bin").into());
        });
    }
    f.gap(5.0);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}{}{name}", comma())
    }
}
/// What the pill says while nothing is going on.
fn quiet(st: &State) -> String {
    let home = &st.cfg.home;
    let ask = || st.cfg.models.chosen().map(|m| format!("{} {}", tr("Ask"), m.name));
    let next = || st.up_next().map(|(at, title)| format!("{}  {title}", st.clock(minutes(at))));
    let due = || {
        let n = st.todos.iter().filter(|t| !t.done).count() as u64;
        (n > 0).then(|| plural(n, "thing to do", "things to do"))
    };
    let said = match home.idle {
        Idle::Useful => next().or_else(due).or_else(ask),
        Idle::Ask => ask(),
        Idle::Date => Some(smooth_core::i18n::capital(&st.long_date(st.today()))),
        // The weather until there is a forecast is the date. A dot has the words for whoever points at it.
        Idle::Weather => Some(smooth_core::i18n::capital(&st.long_date(st.today()))),
        Idle::Greeting | Idle::Dot | Idle::Nothing => None,
        Idle::Words => Some(home.words.trim().to_string()).filter(|w| !w.is_empty()),
    };
    said.unwrap_or_else(|| greeting(st))
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour && st.pal.edge.is_none()).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let (r, z) = (shot_frame(st)?, zoom(st));
    let x = r.x + if chat_inside(st) && !chat_last(st) { CHAT_W } else { 0.0 };
    Some(rect(x * z, r.y * z, r.w * z, r.h * z))
}
fn shot_frame(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let h = pill_inner(st) - SHOT_GAP * 2.0;
    let w = (h * p.w as f32 / p.h.max(1) as f32).clamp(h, 64.0).round();
    Some(rect(SHOT_GAP, SHOT_GAP, w, h))
}

/// How wide a key of the music is, and what is before the title.
const KEY: f32 = 30.0;
const COVER: f32 = 48.0;
/// Two lines, one above the other.
fn two(r: Rect) -> (Rect, Rect) {
    (rect(r.x, r.cy() - 17.0, r.w, 18.0), rect(r.x, r.cy(), r.w, 16.0))
}
fn song(ui: &mut Ui, st: &State, t: &smooth_platform::media::Track, r: Rect) {
    let c = ui.c;
    let full = ui.p.measure(&t.title, 13.0, 600);
    let (title, artist) = if t.artist.is_empty() { (r, None) } else { (two(r).0, Some(two(r).1)) };
    let style = Ui::style(13.0, 600, c.text, Align::Left);
    if full > r.w && st.cfg.look.marquee && st.moves() && !st.saving() {
        ui.out.marquee = Some((title, t.title.clone(), style));
    } else {
        ui.p.text(&t.title, title, style);
    }
    if let Some(a) = artist {
        ui.text(&t.artist, a, 11.5, 400, c.dim);
    }
}
/// How wide the words of a song may be. One width for all of them, or the neighbours would move with every line.
const LYRIC: f32 = 300.0;
/// Whether the pill shows the words of the song.
pub fn singing(st: &State) -> bool {
    st.lyrics.as_ref().is_some_and(|l| !l.is_empty()) && st.music().is_some_and(|t| t.playing)
}
fn sung(ui: &mut Ui, st: &State, t: &smooth_platform::media::Track, r: Rect) {
    let line = st.line().and_then(|i| Some(st.lyrics.as_ref()?.get(i)?.text.as_str())).filter(|l| !l.is_empty());
    let song = [t.title.as_str(), t.artist.as_str()];
    let (line, below) = match line {
        Some(l) => (l, song.iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(" – ")),
        None => (song[0], song[1].to_string()),
    };
    // A long line is written smaller before it is cut short.
    let size = [13.5, 12.5, 11.5].into_iter().find(|s| ui.p.measure(line, *s, 600) <= r.w).unwrap_or(11.5);
    let high = if below.is_empty() { r.center(r.w, 22.0) } else { rect(r.x, r.cy() - 18.0, r.w, 20.0) };
    ui.out.verse = Some((high, line.into(), Ui::style(size, 600, ui.c.text, Align::Center)));
    ui.center(&below, rect(r.x, r.cy() + 1.0, r.w, 15.0), 11.0, 400, ui.c.dim);
}
/// The room of the chat button in the pill.
const CHAT_W: f32 = 36.0;
/// The button is at the end of the pill that stays put when the pill grows.
fn chat_last(st: &State) -> bool {
    st.cfg.bar.side(Island::Pill) == smooth_core::layout::Side::Right
}
fn pill(f: &mut Flow, st: &State, ctx: Ctx) {
    let now = st.pill(ctx.monitor);
    // What comes up only for a moment stays as wide as what was there, so that the neighbours keep their places.
    let (sh, c, h) = (f.sh, f.c, f.h);
    let width = |what: Pill, wide: f32| {
        let mut f = Flow { ui: None, sh, c, x: 0.0, h };
        says(&mut f, st, ctx, what, wide);
        f.x.ceil()
    };
    let wide = if matches!(now, Pill::Volume | Pill::Light | Pill::Keyboard | Pill::Hint) { width(st.pill_below(ctx.monitor), 0.0) } else { 0.0 };
    // Room on both sides of what is narrower than the volume.
    let room = if st.cfg.pill.wide { ((width(Pill::Volume, 0.0) - width(now.clone(), wide)) / 2.0).max(0.0) } else { 0.0 };
    let (inside, last) = (chat_inside(st), chat_last(st));
    if inside && !last {
        chat_button(f, st, 3.0);
    }
    f.gap(room);
    says(f, st, ctx, now, wide);
    f.gap(room);
    if inside && last {
        chat_button(f, st, -3.0);
    }
}
fn chat_button(f: &mut Flow, st: &State, off: f32) {
    let c = f.c;
    f.add(CHAT_W, |ui, r| {
        let r = rect(r.x + off, r.y, r.w, r.h).center(32.0, 32.0);
        ui.p.icon(g::CHAT, r, 18.0, if st.talk.waits.is_some() { c.accent } else { c.text });
        let s = ui.spot(r, tr("Ask"), 16.0, Act::App(CHAT.into()));
        s.alt = Act::Open(What::Menu(Menu::Bar(Some(Island::Pill))));
        s.tip = Some(tr("Ask").into());
    });
}
/// The button that sends an event away.
fn pass_over(f: &mut Flow, start: i64, title: String) {
    f.gap(6.0);
    f.add(26.0, |ui, r| {
        ui.icon_button(r.center(26.0, 26.0), g::CLOSE, tr("Do not show this one again"), Act::PassOver(start, title)).tip = Some(tr("Do not show this one again").into());
    });
}
/// What the pill has to say. What comes up only for a moment is as `wide` as that, as far as it can.
fn says(f: &mut Flow, st: &State, ctx: Ctx, what: Pill, wide: f32) {
    let c = f.c;
    // Where it says it: after the chat button, if that is in the pill.
    let from = f.x;
    match what {
        Pill::Idle => {
            let near = backed(st);
            // As much on one side as on the other, or it looks askew under the pointer.
            let end = pad(st, if near && (chat_by_pill(st) || after_pill(st)) { 12.0 } else { 18.0 });
            let chat = |last| if chat_inside(st) && chat_last(st) == last { end.min(8.0) } else { end };
            // Something is waiting to be read.
            let unread = |f: &mut Flow| {
                if st.unread() > 0 {
                    f.gap(9.0);
                    f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
                }
            };
            match (st.cfg.home.idle, &st.weather) {
                // As round as it gets.
                (Idle::Dot, _) => f.add(f.h, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, if st.unread() > 0 { c.accent } else { c.dim })),
                (Idle::Weather, Some(w)) => {
                    f.gap(chat(false));
                    f.text(sky_glyph(w.sky, w.day), 16.0, 400, c.text);
                    f.gap(8.0);
                    f.text(&degrees(st, w.temp), 13.5, 600, c.text);
                    f.gap(8.0);
                    f.text(super::widgets::sky_name(w.sky), 12.5, 400, c.dim);
                    unread(f);
                    f.gap(chat(true));
                }
                _ => {
                    f.gap(chat(false));
                    let said = quiet(st);
                    let w = f.wide(&said, 13.5, 600).ceil() + 2.0;
                    f.add(w.min(WORDS_W), |ui, r| ui.text(&said, r, 13.5, 600, c.text));
                    if let Some((at, title)) = st.up_next().filter(|_| st.cfg.home.idle == Idle::Useful) {
                        pass_over(f, at, title);
                    }
                    unread(f);
                    f.gap(chat(true));
                }
            }
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.app_by(a.by) {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None if a.by != Maker::T3 => super::marks::draw(ui.p, a.by.name(), r.center(20.0, 20.0), c.text),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you"),
                _ => plural(n, "agent at work", "agents at work"),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                let (one, two) = two(r);
                ui.text(&title, one, 13.0, 600, c.text);
                ui.text(doing(a.phase), two, 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            if st.cfg.pill.progress && t.duration > 0.0 {
                f.add(0.0, |ui, _| {
                    // Along the straight part of the edge.
                    let a = ui.p.area();
                    let line = rect(a.h / 2.0, a.h - 4.5, a.w - a.h, 2.0);
                    ui.p.fill(line, 1.0, c.track);
                    ui.p.fill(ui.fixed(rect(line.x, line.y, (line.w * (t.now() / t.duration) as f32).max(2.0), line.h), line), 1.0, music_color(st));
                });
            }
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let side = 30.0f32.min(r.h - 8.0);
                let r = r.center(side, side);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            let Some(keys) = st.keys.filter(|k| k.monitor == ctx.monitor && st.cfg.pill.keys) else {
                if singing(st) {
                    f.add(LYRIC.min(ctx.w * 0.16), |ui, r| sung(ui, st, t, r));
                } else {
                    f.add(shown, |ui, r| song(ui, st, t, r));
                }
                f.gap(14.0);
                f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
                f.gap(16.0);
                return;
            };
            // The keys take the place of the wave, and what else they need from the title. If too little is left of that, all of it.
            let chat = if chat_inside(st) { CHAT_W } else { 0.0 };
            let whole = keys.width / zoom(st) - chat;
            let room = whole - COVER;
            let left = room - 3.0 * KEY - 14.0;
            let step = if left >= 84.0 {
                f.add(left, |ui, r| song(ui, st, t, r));
                f.gap(6.0);
                KEY
            } else {
                let step = ((room - 8.0) / 3.0).clamp(KEY, KEY + 10.0);
                f.gap(((room - 8.0 - 3.0 * step) / 2.0).max(0.0));
                step
            };
            let play = if t.playing { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Play")) };
            let mut all = [(t.can_prev, g::PREV, tr("Previous"), Cmd::Prev), (true, play.0, play.1, Cmd::Toggle), (t.can_next, g::NEXT, tr("Next"), Cmd::Next)];
            if st.rtl {
                // A song runs from left to right in every language.
                all.reverse();
            }
            for (can, glyph, label, cmd) in all {
                f.add(step, |ui, r| {
                    let r = r.center(30.0, 30.0);
                    if can {
                        ui.icon_button(r, glyph, label, Act::Media(cmd));
                    } else {
                        // It keeps its place, so that the others keep theirs.
                        ui.p.icon(glyph, r, 15.0, c.faint);
                        ui.spot(r, label, 0.0, Act::None).glow = None;
                    }
                });
            }
            f.x = from + whole;
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let (time, full) = t.shown();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, full, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            let like = if t.counts_up() { time.replace(|c: char| c.is_ascii_digit(), "0") } else { countdown(t.total) };
            f.sized(&time, &like, 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else if t.counts_up() {
                    tr("Stopwatch")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(t @ Toast { note: n, to, .. }) = &st.toast else { return };
            let file = if let To::File(p) = to { Some(p) } else { None };
            // It stays within the bar, whatever the height of that.
            let face = (f.h - 12.0).min(34.0);
            f.gap(9.0);
            f.add(face, |ui, r| super::note::face(ui, t, r.center(face, face)));
            f.gap(11.0);
            let body = n.body.replace('\n', " · ");
            let site = n.source.as_ref().map_or(0.0, |s| (f.wide(s, 11.5, 400) + 10.0).min(165.0));
            let w = (f.wide(&n.title, 13.0, 600) + site).max(f.wide(&body, 11.5, 400)).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                let (one, two) = two(r);
                ui.headline(if n.title.is_empty() { &n.app } else { &n.title }, n.source.as_deref(), one, 13.0);
                ui.text(if body.is_empty() { &n.app } else { &body }, two, 11.5, 400, c.dim);
            });
            f.gap(8.0);
            if let Some(p) = file {
                f.add(30.0, |ui, r| {
                    ui.icon_button(r.center(28.0, 28.0), g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()));
                });
            }
            if let Some((label, name, act, w)) = super::note::extra(f.sh, t) {
                f.add(w, |ui, r| ui.button(r.center(w, 28.0), None, &label, Kind::Normal, act).label = name.into());
                f.gap(6.0);
            }
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_frame(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                let (one, two) = two(r);
                ui.text(title, one, 13.0, 600, c.text);
                ui.text(sub, two, 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            // With the digits that have to be typed.
            let digits = spaced(&k.digits);
            f.add(f.sh.typed(&digits, 16.0, 600, false).ceil() + 1.0, |ui, r| ui.p.typed(&digits, r, 16.0, 600, c.text, false));
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Status => {
            let Some(s) = st.status() else { return };
            let (sign, col) = match s.doing {
                Doing::Listening => (g::MIC, c.accent),
                Doing::Working => (g::MORE, c.accent),
                Doing::Error => (g::INFO, c.warn),
                Doing::Done => (g::CHECK, c.good),
            };
            f.gap(18.0);
            f.icon(sign, 16.0, col);
            f.gap(10.0);
            let w = f.sh.measure(&s.text, 13.5, 600, None).0.ceil() + 2.0;
            f.add(w.min(330.0), |ui, r| ui.text(&s.text, r, 13.5, 600, c.text));
            f.gap(18.0);
        }
        Pill::Volume => {
            f.gap(16.0);
            let v = match (&st.louder, st.overall) {
                (Some((id, v)), _) => {
                    f.add(18.0, |ui, r| ui.picture(&IconRef::App(id.clone()), r.center(18.0, 18.0)));
                    *v
                }
                (_, Some(v)) => {
                    f.icon(loud(v), 16.0, c.text);
                    v
                }
                _ => {
                    f.icon(volume_glyph(st), 16.0, c.text);
                    if st.sound.muted {
                        0.0
                    } else {
                        st.sound.volume
                    }
                }
            };
            f.gap(12.0);
            level(f, v, from + wide);
        }
        Pill::Light => {
            let Some((v, _)) = st.light else { return };
            f.gap(16.0);
            f.icon(g::SUN, 16.0, c.text);
            f.gap(12.0);
            level(f, v, from + wide);
        }
        Pill::Keyboard => {
            let Some(l) = st.keyboard.layout() else { return };
            hint(f, g::KEYBOARD, &l.name, "", wide);
        }
        Pill::Hint => {
            let Some(Hint { glyph, what, how, .. }) = &st.hint else { return };
            hint(f, *glyph, what, how, wide);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.wide(&title, 13.0, 600).min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { tr("in {}").replace("{}", &format!("{min} {}", tr("min"))) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            if let Some(link) = st.call(start) {
                let w = f.sh.measure(tr("Join"), 13.0, 600, None).0.ceil() + 24.0;
                f.gap(10.0);
                f.add(w, |ui, r| {
                    ui.button(r.center(w, 28.0), None, tr("Join"), Kind::Primary, Act::Join(link.clone()));
                });
            }
            pass_over(f, start, title.clone());
            f.gap(10.0);
        }
    }
}

/// What has changed, in the middle of the pill.
fn hint(f: &mut Flow, glyph: char, what: &str, how: &str, wide: f32) {
    let c = f.c;
    let w = f.wide(what, 13.5, 600).min(230.0).ceil() + 1.0;
    let more = if how.is_empty() { 0.0 } else { 9.0 + f.wide(how, 12.5, 400).ceil() };
    let side = ((wide - 63.0 - w - more) / 2.0).max(0.0);
    f.gap(16.0 + side);
    f.icon(glyph, 16.0, c.dim);
    f.gap(11.0);
    f.add(w, |ui, r| ui.text(what, r, 13.5, 600, c.text));
    if more > 0.0 {
        f.gap(8.0);
        f.text(how, 12.5, 400, c.dim);
    }
    f.gap(18.0 + side);
}
/// A line that shows how much, and the number.
fn level(f: &mut Flow, v: f32, wide: f32) {
    let c = f.c;
    let room = wide - f.x - 29.0 - f.wide("100%", 13.0, 600).ceil();
    f.add(if room < 80.0 { 130.0 } else { room }, |ui, r| {
        let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
        ui.p.fill(b, 3.0, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
    });
    f.gap(12.0);
    f.sized(&percent(v), "100%", 13.0, 600, c.text);
    f.gap(16.0);
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&tr("Code from {}").replace("{}", &k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = ui.fixed(rect(x, row.y, w, row.h), row);
        ui.plate(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        let ch = ch.to_string();
        ui.p.typed(&ch, r.center(ui.p.shared().typed(&ch, 28.0, 600, false), r.h), 28.0, 600, if k.copied { c.good } else { c.text }, false);
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    fn plain() -> smooth_platform::util::SystemLook {
        smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None }
    }
    #[test]
    fn show_desktop_is_a_button_without_a_panel() {
        use super::*;
        let st = State::new(Default::default(), plain());
        assert!(matches!(whole(&st, Island::ShowDesktop, 0), Some((_, Act::ShowDesktop))));
    }

    #[test]
    fn the_pill_keeps_its_width_while_the_volume_is_turned() {
        use super::*;
        let gfx = smooth_compose::Gfx::fonts().unwrap();
        let mut st = State::new(Default::default(), plain());
        let wide = |st: &State| size(st, &gfx, crate::ui::tests::screen(1080.0), Island::Pill).0;
        for name in ["Ada", "A name that takes a good deal more room"] {
            st.cfg.home.words = name.into();
            st.cfg.home.idle = Idle::Words;
            let rest = wide(&st);
            st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
            assert!(wide(&st) >= rest - 0.5, "{name}");
            if rest > 200.0 {
                assert!((wide(&st) - rest).abs() <= 1.0, "{} is not {rest}", wide(&st));
            }
            st.volume_until = None;
        }
    }
    #[test]
    fn a_wide_pill_has_room_for_the_volume_already() {
        use super::*;
        let gfx = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        let mut st = State::new(Default::default(), plain());
        st.cfg.home.idle = Idle::Words;
        let mut widths = |words: &str, wide: bool| {
            (st.cfg.home.words, st.cfg.pill.wide, st.volume_until) = (words.into(), wide, None);
            let before = pill_width(&st, &gfx, ctx);
            st.volume_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
            (before, pill_width(&st, &gfx, ctx))
        };
        let (narrow, grown) = widths("Ask Muse", false);
        assert!(narrow < grown);
        let (before, after) = widths("Ask Muse", true);
        assert!((before - after).abs() <= 2.0 && (after - grown).abs() <= 2.0, "{before} {after} {grown}");
        // Long words need no more than they had.
        assert_eq!(widths("Something much longer than the volume is", true), widths("Something much longer than the volume is", false));
    }
    #[test]
    fn the_island_of_the_desktops_stays_as_wide_whichever_is_shown() {
        use super::*;
        use smooth_platform::desks;
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let mut st = State::new(Default::default(), plain());
        st.desks.all = ["", "Work", ""].iter().enumerate().map(|(n, name)| desks::Desk { id: n.to_string(), name: name.to_string() }).collect();
        for look in [Desks::Dots, Desks::Numbers] {
            st.cfg.bar.desktops = look;
            let w = [0, 1, 2].map(|n| {
                st.desks.shown = n;
                size(&st, &sh, Ctx { apps: 4, monitor: 0, w: 1920.0, h: 1080.0 }, Island::Desktops).0
            });
            assert!(w[0] == w[1] && w[1] == w[2], "{w:?}");
        }
        assert_eq!((desk_name(&st, 0), desk_name(&st, 1)), ("Desktop 1".into(), "2 · Work".into()));
    }

    #[test]
    fn temperatures_follow_the_chosen_units() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        assert_eq!((degrees(&st, 20.4), temperature(&st, 51.6)), ("20°".into(), "52 °C".into()));
        st.cfg.weather.units = smooth_core::config::Units::Fahrenheit;
        assert_eq!((degrees(&st, 20.0), temperature(&st, 52.0)), ("68°".into(), "126 °F".into()));
    }
    #[test]
    fn a_limit_says_whether_it_is_used_or_left() {
        use super::*;
        let says = |count| limit(&Ai { count, ..Default::default() }, 62.0);
        assert_eq!((says(Count::Used), says(Count::Left)), ("62% used".into(), "38% left".into()));
    }

    #[test]
    fn a_meter_is_painted_again_only_when_it_says_something_else() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        (st.stats.mem_total, st.stats.mem_used) = (32 << 30, 8 << 30);
        let was = meters(&st);
        st.stats.mem_used += 1000;
        assert_eq!(meters(&st), was);
        st.stats.mem_used += 1 << 30;
        let now = meters(&st);
        assert_ne!(now[0], was[0]);
        assert_eq!(now[1..], was[1..]);
    }

    #[test]
    fn the_disk_island_is_about_the_drive_that_was_chosen() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        let one = |letter, free: u64, busy| Disk { letter, free: free << 30, total: 500 << 30, busy, ..Default::default() };
        st.stats.disks = vec![one('A', 4, 0.5), one('D', 60, 0.25)];
        let mut says = |drive: &str| {
            st.cfg.bar.drive = drive.into();
            DiskShows::ALL.iter().map(|shows| (st.cfg.bar.disk = *shows, detail(&st, Island::Disk, 0)).1).collect::<Vec<_>>()
        };
        assert_eq!(says(""), ["A: 4 GB free", "A: 99% full", "A: 50% active"]);
        assert_eq!(says("D"), ["D: 60 GB free", "D: 88% full", "D: 25% active"]);
        assert_eq!(says("all"), ["64 GB free", "94% full", "50% active"]);
    }

    #[test]
    fn a_connection_in_bits_is_what_it_was_sold_as() {
        use smooth_core::config::Bar;
        let says = |bits| {
            let bar = Bar { bits, ..Default::default() };
            [0.0, 9e4, 1.4e6, 125e6 / 8.0, 312.5e6].map(|v| super::speed(&bar, v))
        };
        assert_eq!(says(false), ["0 KB/s", "88 KB/s", "1.3 MB/s", "14.9 MB/s", "298 MB/s"]);
        assert_eq!(says(true), ["0 Kbps", "720 Kbps", "11.2 Mbps", "125 Mbps", "2.5 Gbps"]);
        assert_eq!([false, true].map(|bits| super::wide_speed(&Bar { bits, ..Default::default() })), ["88.8 MB/s", "88.8 Mbps"]);
    }

    #[test]
    fn the_recycle_bin_stays_when_the_apps_are_many() {
        use super::*;
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let mut st = State::new(Default::default(), plain());
        st.cfg.bar.recycle_bin = true;
        st.tasks = (0..40).map(|i| smooth_core::tasks::Task { id: i.to_string(), ..Default::default() }).collect();
        let mut ctx = Ctx { apps: 0, monitor: 1, w: 900.0, h: 600.0 };
        let all = crate::layout::islands(&st, &sh, &mut ctx);
        assert!((4..40).contains(&ctx.apps) && all.iter().all(|(_, r)| r.x >= 0.0 && r.right() <= ctx.w), "{} in {all:?}", ctx.apps);
        let wide = size(&st, &sh, ctx, Island::Apps).0;
        st.cfg.bar.recycle_bin = false;
        assert_eq!(wide - size(&st, &sh, ctx, Island::Apps).0, SLOT);
    }

    #[test]
    fn less_to_say_takes_less_room() {
        use super::*;
        use smooth_core::config::GpuShows;
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        let mut st = State::new(Default::default(), plain());
        st.stats.gpus = vec![Gpu { celsius: Some(50.0), total: 8 << 30, ..Default::default() }];
        for shows in GpuShows::ALL {
            st.cfg.bar.gpu = *shows;
            for i in Island::ALL.iter().copied().filter(|i| i.meter()) {
                let mut width = |form| {
                    st.cfg.bar.meters = form;
                    size(&st, &sh, ctx, i).0
                };
                let [full, compact, number] = [Meters::Full, Meters::Compact, Meters::Number].map(&mut width);
                assert!(compact < full || *shows == GpuShows::Temperature && i == Island::Gpu, "{i:?} {compact} {full}");
                assert!(number < compact || i == Island::Network, "{i:?} {number} {compact}");
            }
        }
    }

    #[test]
    fn a_magnified_icon_leaves_its_dot_free() {
        use super::*;
        use smooth_core::config::Bar;
        for size in [Bar::ICON_SIZE_MIN, 26.0, Bar::ICON_SIZE_MAX] {
            let big = size * Bar::GROWTH_MAX;
            for edge in [Edge::Bottom, Edge::Top] {
                let slot = rect(0.0, 0.0, SLOT, PILL_H);
                let (icon, dot) = (place(slot, size, edge, 1.0), mark(slot, edge, 10.0, 16.0, 1.0));
                let (icon, dot) = (edge.seat((SLOT, PILL_H), icon), edge.seat((SLOT, PILL_H), dot));
                assert!(dot.off > 0.0 && dot.far() <= icon.off + 0.01, "{edge:?} {size}: {dot:?} {icon:?}");
                assert!(icon.off + big > icon.far(), "it grows away from the edge");
            }
        }
    }

    #[test]
    fn the_island_says_only_what_it_shows() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        st.sound.volume = 0.4;
        let says = |st: &State| status(st).join(" · ");
        assert_eq!(says(&st), "Not connected · Volume 40%");
        st.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(125) });
        assert_eq!(says(&st), "Not connected · Volume 40% · 78%, 2h 5m left");
        (st.battery, st.sound.muted) = (None, true);
        assert_eq!(says(&st), "Not connected · Muted");
        st.net.name = "Lighthouse".into();
        st.cfg.status.show(Symbol::Sound, false);
        assert_eq!((says(&st), opens_quick(&st)), ("Lighthouse".into(), true));
        st.net.flight = true;
        assert_eq!(says(&st), "Airplane mode Lighthouse");
        st.cfg.status.show(Symbol::Network, false);
        st.in_use.microphone = vec!["C:\\Recorder.exe".into()];
        assert_eq!((symbols(&st), opens_quick(&st)), (vec![Symbol::Microphone], false), "a program that listens does not do so for ever");
        assert_eq!(says(&st), "Recorder is listening");
        // With nothing left the time stays, or there would be nothing to point at.
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        st.cfg.status.date = smooth_core::config::DateShows::Off;
        st.cfg.status.hidden = vec![Symbol::Clock];
        let whole = size(&st, &sh, ctx, Island::Status).0;
        st.cfg.status.hidden = Symbol::ALL.to_vec();
        let time = size(&st, &sh, ctx, Island::Status).0;
        assert!(time > 40.0 && time < whole, "{time} {whole}");
    }
    #[test]
    fn a_battery_stands_out_when_something_is_up() {
        use super::*;
        let c = State::new(Default::default(), plain()).pal;
        let look = |percent, charging, plugged, saver| {
            let b = smooth_platform::power::Battery { percent, charging, plugged, saver, minutes: None };
            (battery_glyph(&b), battery_color(&b, &c, c.text))
        };
        assert_eq!(look(48, false, false, false), (g::BATTERY[5], c.text));
        assert_eq!(look(62, true, true, false), (g::CHARGING[6], c.good));
        assert_eq!(look(100, false, true, false), (g::CHARGING[10], c.text), "full and plugged in all day is no news");
        assert_eq!(look(18, false, false, true), (g::SAVER[2], c.warn));
        assert_eq!(look(8, false, false, true), (g::SAVER[1], c.bad), "nearly empty counts for more");
    }
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}

//! The boxes of quick settings that the user can change: how they look there, and the settings for them.
use super::areas::icons;
use super::settings::List;
use crate::state::*;
use crate::ui::*;
use smooth_core::boxes::{self, Boxes, Does, Tile};
use smooth_core::config::{Config, Island, Theme};
use smooth_core::glyphs;
use smooth_core::i18n::tr;
use smooth_platform::power::Mode;
use std::rc::Rc;

/// What a box shows, and what a click does.
pub struct Face {
    pub glyph: char,
    /// A sign or a picture the user chose instead.
    pub icon: String,
    pub title: String,
    /// Only the wide one has room for it.
    pub sub: String,
    /// `None`: it is not something that stays on or off.
    pub on: Option<bool>,
    pub act: Act,
}

/// What people call the thing at the end of a path or an address.
fn short(to: &str) -> &str {
    if let Some((_, rest)) = to.split_once("://") {
        let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        return host.strip_prefix("www.").unwrap_or(host);
    }
    let last = to.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(to);
    last.rsplit_once('.').map_or(last, |l| l.0)
}

pub fn does_name(d: Does) -> &'static str {
    match d {
        Does::Open => tr("Open anything"),
        Does::House => tr("Home Assistant"),
        Does::Local => tr("Local AI"),
        Does::Mic => tr("Mute microphone"),
        Does::Mode => tr("Game mode"),
        Does::Quiet => tr("Quiet"),
        Does::Focus => tr("Focus"),
        Does::Theme => tr("Dark or light"),
        Does::Screenshot => tr("Screenshot"),
        Does::Picker => tr("Colour picker"),
        Does::Night => tr("Night light"),
        Does::Cast => tr("Cast"),
        Does::Access => tr("Accessibility"),
        Does::Power => tr("Power"),
        Does::Airplane => tr("Airplane mode"),
        Does::Hotspot => tr("Hotspot"),
        Does::Vpn => "VPN",
        Does::Saver => tr("Battery saver"),
        Does::Project => tr("Project"),
        Does::Dark => tr("Dark mode"),
        Does::Nothing => tr("Empty"),
    }
}

/// `None`: its place stays empty.
pub fn face(st: &State, n: usize) -> Option<Face> {
    let (f, t) = (usual(st, n)?, &st.cfg.boxes.list[n]);
    Some(Face { icon: t.icon.clone(), title: if t.name.is_empty() { f.title } else { t.name.clone() }, ..f })
}
/// The same without the name and the sign the user gave it.
fn usual(st: &State, n: usize) -> Option<Face> {
    let t = st.cfg.boxes.list.get(n)?;
    let set = |f: fn(&mut Config)| Act::Set(Rc::new(f));
    let url = |u: &str| Act::Url(u.into());
    let word = |on: bool| if on { tr("On") } else { tr("Off") }.to_string();
    let (glyph, title, sub, on, act) = match t.does {
        Does::Nothing => return None,
        Does::Open | Does::House if t.to.is_empty() => (if t.does == Does::Open { g::ADD } else { g::HOME }, tr("Set up").to_string(), does_name(t.does).to_string(), None, Act::BoxEdit(n)),
        Does::Open => (if t.to.contains("://") { g::GLOBE } else { g::APPS }, short(&t.to).to_string(), String::new(), None, Act::BoxOpen(t.to.clone())),
        Does::House => {
            let on = boxes::stays(&t.to).then(|| st.house.on.get(&t.to).copied().unwrap_or(false));
            (g::HOME, short(&t.to).to_string(), on.map_or(String::new(), word), on, Act::HousePress(t.to.clone()))
        }
        Does::Local => {
            let there = crate::app::local_server(&st.cfg).is_some();
            let (name, full) = super::making::model_line(st);
            let loaded = there && st.local.as_ref().is_some_and(|l| !l.models.is_empty());
            let sub = match &st.local {
                _ if !there => tr("Not set up").into(),
                Some(_) if loaded => full.map_or(name.clone(), |f| format!("{f} · {name}")),
                Some(l) if l.trouble.is_none() => tr("Nothing is loaded").into(),
                _ => tr("Local model").into(),
            };
            (g::ROBOT, tr("Local AI").into(), sub, Some(loaded), Act::Open(What::Widget(Island::Model)))
        }
        Does::Mic => {
            let off = st.sound.mic_muted;
            (g::MIC, if off { tr("Mic is off") } else { tr("Mic") }.into(), if off { tr("Muted") } else { tr("On") }.into(), Some(off), Act::MuteMic)
        }
        Does::Mode => {
            let name = st.cfg.box_mode(n);
            let on = name.is_some_and(|m| m == st.cfg.modes.current);
            let game = t.to.is_empty() || t.to == st.cfg.modes.game || t.to == tr("Gaming");
            (if game { glyphs::find("game").unwrap_or(g::WINDOW) } else { g::WINDOW }, if game { tr("Game mode").into() } else { t.to.clone() }, word(on), Some(on), Act::BoxMode(n))
        }
        Does::Quiet => {
            let on = st.cfg.alerts.do_not_disturb;
            (g::BELL, tr("Quiet").into(), word(on), Some(on), set(|c| c.alerts.do_not_disturb ^= true))
        }
        Does::Focus => {
            let on = st.timer.as_ref().is_some_and(|t| t.focus);
            (g::FOCUS, tr("Focus").into(), word(on), Some(on), if on { Act::TimerStop } else { Act::Focus })
        }
        Does::Theme => {
            let dark = st.pal.dark;
            let act = if dark { set(|c| c.look.theme = Theme::Light) } else { set(|c| c.look.theme = Theme::Dark) };
            (g::BRUSH, if dark { tr("Dark") } else { tr("Light") }.into(), tr("Appearance").into(), Some(dark), act)
        }
        Does::Screenshot => (g::PICTURE, tr("Screenshot").into(), String::new(), None, url("ms-screenclip:")),
        Does::Picker => (g::PICKER, tr("Colour picker").into(), String::new(), None, Act::ColorPicker),
        Does::Night => (g::NIGHT, tr("Night light").into(), st.night.map_or(String::new(), word), st.night, st.night.map_or(url("ms-settings:nightlight"), |on| Act::Night(!on))),
        Does::Cast => (g::CAST, tr("Cast").into(), String::new(), None, url("ms-settings-connectabledevices:devicediscovery")),
        Does::Access => (g::ACCESS, tr("Accessibility").into(), String::new(), None, url("ms-settings:easeofaccess")),
        Does::Power => {
            let plan = st.mode.map(super::quick::mode_name).or(st.plans.iter().find(|p| p.active).map(|p| p.name.as_str())).unwrap_or("");
            let saver = st.battery.is_some_and(|b| b.saver) || st.mode == Some(Mode::Efficiency);
            (if saver { g::LEAF } else { g::SPEED }, tr("Power").into(), plan.into(), Some(saver), Act::Open(What::Quick(Quick::Power)))
        }
        Does::Airplane => {
            let on = st.net.airplane;
            (g::AIRPLANE, tr("Airplane mode").into(), on.map_or(String::new(), word), on, on.map_or(url("ms-settings:network-airplanemode"), |on| Act::Airplane(!on)))
        }
        Does::Hotspot => {
            let on = st.net.hotspot;
            (g::HOTSPOT, tr("Hotspot").into(), on.map_or(String::new(), word), on, on.map_or(url(smooth_platform::hotspot::PAGE), |on| Act::Hotspot(!on)))
        }
        Does::Vpn => {
            let on = st.net.vpns.iter().find(|v| v.connected);
            let sub = match &st.net.dialing {
                Some((_, connect)) => super::quick::under_way(*connect),
                None => on.map_or(tr("Not connected"), |v| &v.name),
            };
            (g::VPN, "VPN".into(), sub.into(), Some(on.is_some()), super::quick::dial(st))
        }
        // Windows lets nobody else switch it.
        Does::Saver => {
            let on = st.battery.map(|b| b.saver);
            (g::LEAF, tr("Battery saver").into(), on.map_or(String::new(), word), on, url("ms-settings:batterysaver"))
        }
        Does::Project => (g::SCREEN, tr("Project").into(), String::new(), None, Act::Url(smooth_platform::util::system("DisplaySwitch.exe"))),
        Does::Dark => (g::CONTRAST, tr("Dark mode").into(), word(st.all_dark), Some(st.all_dark), Act::AllDark(!st.all_dark)),
    };
    Some(Face { glyph, icon: String::new(), title, sub, on, act })
}
/// Its sign, in the middle of `r`.
pub fn sign(ui: &Ui, f: &Face, r: smooth_core::Rect, size: f32, col: smooth_core::color::Color) {
    match glyphs::picture(&f.icon) {
        Some(p) => ui.picture(&IconRef::File(p.into()), r.center(size + 5.0, size + 5.0)),
        None => ui.p.icon(glyphs::find(&f.icon).unwrap_or(f.glyph), r, size, col),
    }
}

// The settings.

fn change(n: usize, f: impl Fn(&mut Tile) + 'static) -> Act {
    Act::Set(Rc::new(move |c: &mut Config| c.boxes.list.get_mut(n).into_iter().for_each(&f)))
}

pub fn rows(l: &mut List) {
    let st = l.ui.st;
    let n = st.tile.min(Boxes::COUNT - 1);
    let Some(t) = st.cfg.boxes.list.get(n) else { return };
    l.section(tr("Boxes"));
    l.note(tr("Click a box to change it. A right click on it in quick settings leads here too."));
    all(l, n);
    l.section(tr("What it does"));
    choices(l, t.does);
    match t.does {
        Does::Open => {
            l.wide_field(tr("What to open"), Field::BoxTo, tr("A path, a folder or an address"));
            l.button(tr("Or look for it"), tr("A program, a shortcut, a script or any other file"), tr("Choose…"), Act::BoxChoose(n));
        }
        Does::House => house(l, t),
        Does::Mode => mode(l, n, t),
        Does::Local => l.note(tr("Shows what is loaded and how full the graphics card is. A click opens the details, where a model can be stopped to free its memory.")),
        Does::Mic => l.note(tr("For every program at once. The box is lit while the microphone is off.")),
        Does::Nothing => return,
        _ => {}
    }
    l.section(tr("How it looks"));
    l.field(tr("Name"), "", Field::BoxName, &usual(st, n).map_or(String::new(), |f| f.title));
    icons(l, tr("Icon"), tr("The usual one"), Some(Act::ChooseIcon(format!("box:{n}"))), &t.icon, &|v| change(n, move |t| t.icon.clone_from(&v)));
}

/// The boxes as they stand in quick settings.
fn all(l: &mut List, now: usize) {
    let Some(r) = l.block(62.0 + 2.0 * 74.0 + 34.0) else { return };
    let c = l.ui.c;
    let r = r.inset(0.0, 3.0);
    l.ui.p.fill(r, 14.0, c.card);
    let mut a = r.inset(0.0, 14.0).center(352.0, r.h - 28.0);
    let mut places = vec![a.cut_top(62.0).columns(2, 8.0)[1]];
    for _ in 0..2 {
        a.cut_top(8.0);
        places.extend(a.cut_top(66.0).columns(4, 8.0));
    }
    for (n, q) in places.into_iter().enumerate() {
        let f = face(l.ui.st, n);
        let radius = if n == 0 { 17.0 } else { 15.0 };
        match f {
            Some(f) if n == 0 => super::quick::wide_box(l.ui, q, f, Act::BoxEdit(n), None),
            Some(f) => super::quick::small(l.ui, q, f, Act::BoxEdit(n)),
            None => {
                l.ui.p.stroke(q, radius, 1.0, c.track);
                l.ui.p.icon(g::ADD, q, 14.0, c.faint);
                l.ui.spot(q, tr("Empty"), radius, Act::BoxEdit(n));
            }
        }
        if let Some(s) = l.ui.out.spots.last_mut() {
            s.role = Role::Radio(n == now);
        }
        if n == now {
            l.ui.p.stroke(q.inset(-2.0, -2.0), radius + 2.0, 2.0, c.text);
        }
    }
}

fn choices(l: &mut List, now: Does) {
    const COLS: usize = 5;
    let Some(r) = l.block(Does::ALL.len().div_ceil(COLS) as f32 * 38.0 + 22.0) else { return };
    let c = l.ui.c;
    let r = r.inset(0.0, 3.0);
    l.ui.p.fill(r, 14.0, c.card);
    let mut a = r.inset(12.0, 8.0);
    for row in Does::ALL.chunks(COLS) {
        for (d, q) in row.iter().zip(a.cut_top(38.0).columns(COLS, 6.0)) {
            let q = q.inset(0.0, 3.0);
            let on = *d == now;
            l.ui.p.fill(q, 10.0, if on { c.accent } else { c.well });
            l.ui.center(does_name(*d), q, 12.5, if on { 600 } else { 400 }, if on { c.on_accent } else { c.text });
            l.ui.spot(q, does_name(*d), 10.0, Act::BoxDoes(*d)).role = Role::Radio(on);
        }
    }
}

fn mode(l: &mut List, n: usize, t: &Tile) {
    let m = &l.ui.st.cfg.modes;
    l.note(tr("One click changes to another bar, the next one back. If you have no mode for games yet, the first click makes one with a simpler bar."));
    for x in &m.list {
        let name = x.name.clone();
        l.switch(&x.name, "", l.ui.st.cfg.box_mode(n) == Some(x.name.as_str()), change(n, move |t| t.to.clone_from(&name)));
    }
    if !m.list.is_empty() || !t.to.is_empty() {
        l.button(tr("Modes"), tr("Each has a bar of its own"), tr("Open"), Act::Open(What::Settings(Page::Modes)));
    }
}

/// How many things fit below the search.
const FOUND: usize = 8;
fn house(l: &mut List, t: &Tile) {
    let st = l.ui.st;
    let h = &st.house;
    let known = !st.cfg.boxes.house.is_empty();
    if known {
        l.button(tr("Connected to"), &st.cfg.boxes.house, tr("Forget"), Act::HouseForget);
    }
    match &h.test {
        Test::Bad(e) => l.note(e),
        Test::Running => l.note(tr("Asking…")),
        _ => {}
    }
    if !known || matches!(h.test, Test::Bad(_)) {
        l.wide_field(tr("Address"), Field::HouseUrl, "http://homeassistant.local:8123");
        l.wide_field(tr("Key"), Field::HouseKey, tr("A long-lived access token"));
        l.button(tr("Connect"), tr("Windows keeps the key, the settings file does not"), tr("Connect"), Act::HouseConnect);
        l.note(tr("The key comes from Home Assistant: your profile, Security, Long-lived access tokens."));
        return;
    }
    if !t.to.is_empty() {
        l.button(tr("Now it switches"), &t.to, tr("Try it"), Act::HousePress(t.to.clone()));
    }
    if h.things.is_empty() {
        if h.test != Test::Running {
            l.button(tr("What can it switch?"), "", tr("Look"), Act::HouseLook);
        }
        return;
    }
    l.wide_field(tr("Look for"), Field::BoxFind, tr("A light, a scene, a script…"));
    let found = boxes::find(&h.things, st.draft(Field::BoxFind));
    for x in found.iter().take(FOUND) {
        l.button(&x.name, &x.id, if t.to == x.id { tr("Chosen") } else { tr("Choose") }, Act::BoxThing(x.id.clone(), x.name.clone()));
    }
    match found.len() {
        0 => l.note(tr("Nothing there has that name")),
        k if k > FOUND => l.note(&tr("and {} more. Type a part of the name").replace("{}", &(k - FOUND).to_string())),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn a_target_has_a_short_name() {
        assert_eq!(short(r"C:\Users\a\Desktop\Load Unsloth models.lnk"), "Load Unsloth models");
        assert_eq!(short("https://www.example.com/a?b"), "example.com");
        assert_eq!(short(r"D:\Music\"), "Music");
        assert_eq!(short("notepad"), "notepad");
    }
    #[test]
    fn every_box_has_a_face() {
        let mut st = state();
        for d in Does::ALL {
            st.cfg.boxes.list[1] = Tile { does: d, ..Default::default() };
            assert_eq!(face(&st, 1).is_some(), d != Does::Nothing);
        }
    }
    #[test]
    fn a_box_without_a_target_leads_to_its_settings() {
        let mut st = state();
        assert!(matches!(face(&st, 4).unwrap().act, Act::BoxEdit(4)));
        st.cfg.boxes.list[4].to = "https://example.com".into();
        assert!(matches!(face(&st, 4).unwrap().act, Act::BoxOpen(_)));
        assert_eq!(face(&st, 4).unwrap().title, "example.com");
        st.cfg.boxes.list[4].name = "Cameras".into();
        assert_eq!((face(&st, 4).unwrap().title.as_str(), usual(&st, 4).unwrap().title.as_str()), ("Cameras", "example.com"));
    }
}

//! Draws any view into a file, without touching the screen: `smooth --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::overlay::{self, Panel};
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::painter::Shared;
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::agents::{Agent, Maker, Phase};
use smooth_core::bluetooth::DeviceKind;
use smooth_core::color::{rgb, Color, Contrast};
use smooth_core::config::{Agents, Backing, Config, Edge, Endpoint, Engine, Fill, Glass, Idle, Island, Layout, Own, Provider, Purpose, Several, Showing, StartButton, StartSize, PILLS};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Day, Hour, Sky, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::layout::Seat;
use smooth_core::release::{self, Note, Release, Version};
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::{Aside, Task};
use smooth_core::usage::{Money, Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [contrast] [12h] [many] [en|pl|ru|…] [scale=1.5] [screen=1366x768] [scroll=300] [open=home] [set=status.seconds=true] [wall=picture.jpg] [accent=#rrggbb]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene. `open`: what is to
/// be open beside the whole bar, or what its pill tells.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        // `digits=٠` for the ones that the region of Windows would ask for.
        gfx.shared.set_locale(smooth_core::i18n::tag(), val("digits").and_then(|d| d.chars().next()).unwrap_or(smooth_core::i18n::zero()));
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let screen = val("screen").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1920.0, 1080.0));
        crate::icons::LIGHT.store(has("light"), std::sync::atomic::Ordering::Relaxed);
        let scroll: f32 = val("scroll").and_then(|s| s.parse().ok()).unwrap_or(0.0);
        let mut st = demo(!has("light"), val("wall"), val("accent").and_then(Color::parse));
        if has("12h") {
            st.cfg.general.clock = smooth_core::config::Clock::H12;
        }
        if has("many") {
            many(&mut st);
        }
        if has("lived") {
            lived(&mut st);
        }
        if has("calm") {
            (st.track, st.agents) = (None, None);
            // Far enough away that the pill says nothing about it yet.
            (st.events[0].start, st.events[0].end) = (st.day.at(17 * 60 + 45), st.day.at(18 * 60 + 30));
            st.own[0].start = st.day.at(18 * 60 + 30);
        }
        for change in args.iter().filter_map(|a| a.strip_prefix("set=")) {
            match st.cfg.with(change) {
                Some(c) => st.cfg = c,
                None => eprintln!("no such setting: {change}"),
            }
        }
        if has("contrast") {
            // Two that come with Windows: Desert and Night sky.
            let [window, text, highlight, highlight_text, link] =
                if has("light") { [0xfffaef, 0x3d3d3d, 0x903909, 0xfff5e3, 0x1c5e75] } else { [0x000000, 0xffffff, 0xd6b4fd, 0x2b2b2b, 0x8080ff] }.map(rgb);
            st.contrast = Some(Contrast { window, text, highlight, highlight_text, link });
        }
        st.colour(st.pal.dark, st.accent);
        if !st.cfg.status.names_keyboard(&[1, 2]) {
            st.keyboard = Default::default();
        }
        gfx.shared.set_family(&st.cfg.look.font);
        let name = args.first().map_or("bar", |s| s.as_str());
        if name == "menu-fonts" {
            st.fonts = gfx.shared.families();
        }
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = demo(!has("light"), None, val("accent").and_then(Color::parse));
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                    let tint = smooth_core::color::accent(&p.rgba());
                    st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
                }
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        let open = val("open").and_then(|name| pick(&mut st, name)).and_then(|v| v.into_iter().next()).filter(|w| !matches!(w, What::Island(_)));
        // The pill is as wide as before somebody pointed at it.
        if let Some(k) = st.keys.take() {
            let ctx = Ctx { apps: 0, monitor: k.monitor, w: 1920.0, h: 1080.0 };
            st.keys = Some(Keys { width: views::bar::pill_width(&st, &gfx.shared, ctx), ..k });
        }
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let (w, h, px) = paint(&gfx, &st, &list, open.as_ref(), screen, (scale, scroll), has("desktop"))?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

/// Words made up for the picture.
fn sing(st: &mut State) {
    let words = ["Lamps along the harbour", "Swaying in the rain", "", "Somebody is humming", "Waiting for a train", "All the windows glowing", "Someone waves goodbye"];
    st.lyrics = Some(words.iter().enumerate().map(|(i, w)| smooth_core::lyrics::Line { at: 70.0 + 6.0 * i as f64, text: w.to_string() }).collect());
    st.cfg.pill.lyrics = true;
    if let Some(t) = &mut st.track {
        t.position = 89.0;
    }
}
/// What a timer says at its end.
fn over(st: &State) -> Toast {
    let note = os::notify::Note { app: smooth_core::NAME.into(), aumid: String::new(), title: tr("Time is up").into(), body: smooth_core::i18n::exact(600), source: None, ..st.notes[0].clone() };
    Toast { note, until: Instant::now() + Duration::from_secs(60), to: To::Timer(false) }
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" => return Some(vec![]),
        "home-ask" => {
            st.cfg.models.put(Endpoint { id: "a".into(), name: "Qwen at home".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
            st.field = Some(Field::Ask);
            What::Home
        }
        "barchat" => {
            st.cfg.models.put(Endpoint { id: "a".into(), name: "Qwen at home".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
            [Island::Weather, Island::Chat].into_iter().for_each(|i| st.cfg.bar.show(i));
            return Some(vec![]);
        }
        "bar-squares" => {
            st.cfg.bar.start_button = StartButton::Squares;
            return Some(vec![]);
        }
        "bar-no-start" => {
            st.cfg.bar.start_button = StartButton::Hidden;
            return Some(vec![]);
        }
        "bar-apart" | "bar-titles" => {
            (st.cfg.bar.several, st.cfg.bar.titles) = (Several::Apart, name == "bar-titles");
            return Some(vec![]);
        }
        "bar-lines" => {
            st.cfg.bar.marks = smooth_core::config::Marks::Lines;
            st.tasks.iter_mut().filter(|t| t.windows.is_empty()).for_each(|t| t.pinned = true);
            let lately: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
            st.tasks.extend(smooth_core::tasks::recent(&st.tasks, lately.iter().map(String::as_str), 2));
            return Some(vec![]);
        }
        "bar-progress" => {
            use smooth_platform::tray::{Pace, Progress};
            let windows: Vec<isize> = st.tasks.iter().filter_map(|t| t.windows.first().copied()).collect();
            let all = windows.into_iter().zip([(62, Pace::Going), (35, Pace::Paused), (80, Pace::Failed)]);
            st.progress = all.map(|(w, (percent, pace))| (w, Progress { percent, pace })).collect();
            return Some(vec![]);
        }
        "bar-strip" | "bar-windows-strip" => {
            pick(st, name.strip_suffix("-strip")?);
            st.cfg.bar.backing = Backing::Always;
            return Some(vec![]);
        }
        "bar-airplane" | "bar-charging" | "bar-saver" | "bar-low" => {
            let b = st.battery.as_mut()?;
            match name {
                "bar-airplane" => st.net.flight = true,
                "bar-charging" => (b.charging, b.plugged) = (true, true),
                "bar-saver" => (b.percent, b.saver) = (18, true),
                _ => b.percent = 8,
            }
            return Some(vec![]);
        }
        "bar-windows" => {
            st.cfg.bar.put(Island::Wallpaper, None);
            st.cfg.bar.arrange(Layout::Windows);
            return Some(vec![]);
        }
        // The whole bar while nothing goes on and the pill is not there.
        "bar-quiet" => {
            quiet(st);
            st.cfg.home.idle = Idle::Nothing;
            return Some(vec![]);
        }
        "home" | "player" => {
            st.apps.iter_mut().find(|a| a.id == "MSEdge")?.target = r"C:\Apps\msedge.exe".into();
            st.sound.sessions.push(os::audio::Session { exe: r"C:\Apps\msedge.exe".into(), volume: 0.65, muted: false, playing: true });
            if name == "player" {
                What::Player
            } else {
                What::Home
            }
        }
        "calendar" => What::Calendar,
        "month" => {
            st.month = true;
            What::Calendar
        }
        "folder" => {
            let n = st.cfg.bar.add_folder(tr("Folder"));
            for a in st.apps.iter().map(|a| a.id.clone()).take(6) {
                st.cfg.bar.file(n, &a, true);
            }
            st.drafts.insert(Field::Folder, TextBox::new(tr("Folder")));
            What::Folder(n)
        }
        "folder-add" => {
            let n = st.cfg.bar.add_folder(tr("Folder"));
            st.cfg.bar.file(n, &st.apps[1].id.clone(), true);
            st.adding = true;
            st.field = Some(Field::AddApps);
            What::Folder(n)
        }
        "areas-folders" | "areas-apps" | "areas-pills" => {
            let n = st.cfg.bar.add_folder(tr("Games"));
            st.cfg.bar.folders[n].turn(Purpose::Words);
            st.cfg.bar.folders[n].icon = Purpose::Games.glyph().into();
            st.folds = match name {
                "areas-folders" => vec!["folders".to_string(), format!("folder:{n}")],
                "areas-apps" => vec!["apps".into()],
                _ => vec![PILLS.into(), "memory".into()],
            }
            .into_iter()
            .collect();
            st.cfg.bar.dress(PILLS, |s| (s.fill, s.colour) = (Fill::Outline, "#4ade80".into()));
            What::Settings(Page::Areas)
        }
        "wheel" => {
            let to: Paint = Rc::new(|v| Rc::new(move |c| c.look.accent.clone_from(&v)));
            st.cfg.look.accent = "#b05fd0".into();
            st.drafts.insert(Field::Hex, TextBox::new("#b05fd0"));
            st.wheel = Some(Wheel { key: "accent".into(), hsl: Color::parse("#b05fd0").unwrap().hsl(), to });
            What::Settings(Page::Look)
        }
        "models" | "model0" | "model1" | "model2" | "model3" => {
            let e = Endpoint { id: "a".into(), name: "Qwen at home".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "unsloth/Qwen3-8B-GGUF".into() };
            st.cfg.models.put(e.clone());
            st.cfg.models.put(Endpoint { id: "b".into(), name: "Claude".into(), provider: Provider::Anthropic, url: Provider::Anthropic.url().into(), model: "claude".into() });
            for (f, t) in [(Field::ModelUrl, &e.url), (Field::Model, &e.model), (Field::ModelName, &e.name)] {
                st.drafts.insert(f, TextBox::new(t));
            }
            let step = name.strip_prefix("model").and_then(|n| n.parse().ok());
            let models = vec![e.model.clone(), "unsloth/gemma-3-12b-it-GGUF".into()];
            st.wizard = step.map(|step| Wizard { step, e, saved: None, models, test: Test::Good("2 models".into()), run: 0, problem: None });
            What::Settings(Page::Models)
        }
        "notes" | "notes-many" | "notes-open" => {
            st.tab = Tab::Notes;
            if name != "notes" {
                let first = st.notes[0].clone();
                st.notes.extend([(3, "Ola Nowak", "The photos are in the shared folder now"), (4, "Newsletter", "Five walks for a rainy weekend")].map(|(id, title, body)| os::notify::Note {
                    id,
                    title: title.into(),
                    body: body.into(),
                    at: first.at - 900 * id as i64,
                    ..first.clone()
                }));
            }
            if name == "notes-open" {
                st.unfolded = st.note_rows()[0].group.clone();
            }
            What::Home
        }
        "start" => What::Start,
        "start-beside" | "start-beside-small" | "start-beside-wide" | "start-beside-drag" => {
            let s = &mut st.cfg.search;
            s.side.on = true;
            match name {
                "start-beside-small" => {
                    s.start_size = StartSize::Small;
                    (s.side.width, s.side.pins.rows, s.side.pins.columns) = (220.0, 1, 5);
                }
                "start-beside-wide" => {
                    (s.start_size, s.list, s.side.width) = (StartSize::Large, false, 560.0);
                    (s.side.pins.icon, s.side.pins.columns, s.side.files.columns) = (48.0, 5, 2);
                }
                "start-beside-drag" => {
                    use smooth_core::start::{Drag, Tile, Zone};
                    let mut d = Drag::new(&st.start_pins(), None, &Tile::App(st.taskbar_pins[3].clone()))?;
                    d.aim(Some(Zone::Over(1)), false);
                    d.arm();
                    st.pin_drag = Some(d);
                }
                _ => {}
            }
            What::Start
        }
        "start-small" => {
            st.cfg.search.start_size = StartSize::Small;
            What::Start
        }
        "start-large" => {
            (st.cfg.search.start_size, st.cfg.search.pinned) = (StartSize::Large, false);
            // The one Windows shows for somebody without a picture.
            st.user_picture = Some(r"C:\ProgramData\Microsoft\User Account Pictures\user-192.png".into());
            What::Start
        }
        "start-folders" | "start-folder" | "start-rename" => {
            use smooth_core::start::Tile;
            let mut pins = st.start_pins();
            let app = |i: usize| Tile::App(st.taskbar_pins[i].clone());
            pins.group(&app(2), &app(1), tr("Apps"));
            pins.group(&app(3), &Tile::Folder(1), tr("Apps"));
            st.cfg.bar.start_pins = Some(pins);
            if name != "start-folders" {
                st.start_folder = Some(1);
            }
            if name == "start-rename" {
                let mut field = TextBox::new(tr("Apps"));
                field.select_all();
                st.field = Some(Field::FolderName);
                st.drafts.insert(Field::FolderName, field);
            }
            What::Start
        }
        "start-new-folder" | "start-insert" => {
            use smooth_core::start::{Drag, Tile, Zone};
            let mut d = Drag::new(&st.start_pins(), None, &Tile::App(st.taskbar_pins[3].clone()))?;
            d.aim(Some(if name == "start-new-folder" { Zone::Over(1) } else { Zone::Between(1) }), false);
            d.arm();
            st.pin_drag = Some(d);
            What::Start
        }
        "start-list" => {
            let add = |name: &str, folder: &str, rare| os::apps::App { id: format!("demo-{name}"), name: name.into(), folder: folder.into(), rare, ..Default::default() };
            let more = [("Word", "Office", false), ("Excel", "Office", false), ("Discord", "", false), ("7-Zip", "", false), ("Magnifier", "Accessibility", true), ("Disk Cleanup", "", true)];
            st.apps.extend(more.map(|(n, f, rare)| add(n, f, rare)));
            st.apps.sort_by_key(|a| a.name.to_lowercase());
            st.open_folders = ["Office".into(), "\n".into()].into();
            (st.cfg.bar.start_pins, st.cfg.search.recent) = (Some(smooth_core::start::StartPins::from_bar(&["Notes".to_string()])), false);
            What::Start
        }
        "search" => {
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            st.results = crate::search::results(st, "no");
            What::Start
        }
        "code" => What::Code,
        "update" | "updating" | "updated" | "stuck" => {
            st.update = new_version(name != "updated");
            match name {
                "updating" => st.update.stage = Stage::Fetching(0.46),
                "stuck" => st.update.stage = Stage::Failed(tr("What arrived is not what was published").into()),
                _ => {}
            }
            What::Update
        }
        "clips" | "clips-large" | "clips-picture" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" => {
            copy(st);
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            st.peek = name.ends_with("large");
            if name.ends_with("picture") {
                st.selected = st.clips.iter().position(|c| st.stash.get(*c).is_some_and(|i| i.shot())).unwrap_or(0);
            }
            st.reads = Some(true);
            match name {
                "shot" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "find" => {
            st.drafts.insert(Field::Find, TextBox::new("wi"));
            st.field = Some(Field::Find);
            What::Settings(Page::General)
        }
        "about" => {
            st.update = new_version(true);
            What::Settings(Page::About)
        }
        "base" => {
            st.update = new_version(false);
            st.update.base = release::read_base(r#"{"tag_name": "v99.0.0", "published_at": "2026-05-12"}"#);
            What::Settings(Page::About)
        }
        "newer" => {
            st.update = new_version(true);
            What::Home
        }
        "switcher" => {
            st.pointed = st.switch.get(st.selected).copied();
            What::Switcher
        }
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "quick" => What::Quick(Quick::Main),
        "quick-drives" => {
            let disk = |letter, label: &str, free: u64| os::stats::Disk { letter, label: label.into(), free: free << 30, total: 256 << 30, busy: 0.0 };
            st.drives = vec![os::drives::Drive { number: 2, disks: vec![disk('E', "Holiday", 28)] }, os::drives::Drive { number: 3, disks: vec![disk('F', "Backup", 81), disk('G', "Photos", 40)] }];
            st.ejecting = vec![3];
            What::Quick(Quick::Main)
        }
        "tray-quick" | "tray-pins" | "tray-bar" | "tray-ask" | "tray-arrow" => {
            tray(st);
            for i in [0, 2, 3] {
                if let Some(id) = st.tray_exe.get(i).cloned() {
                    st.cfg.bar.toggle_tray_pin(&id);
                }
            }
            match name {
                "tray-bar" | "tray-ask" => {
                    if name == "tray-ask" {
                        st.cfg.models.put(Endpoint { id: "a".into(), name: "Muse".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
                        st.cfg.bar.backing = Backing::Always;
                        st.cfg.home.idle = Idle::Ask;
                        st.cfg.bar.show(Island::Chat);
                        st.cfg.bar.order.retain(|i| *i != Island::Tray);
                        let side = st.cfg.bar.side(Island::Pill);
                        let at = st.cfg.bar.part(side).iter().position(|i| *i == Island::Pill).map_or(0, |i| i + 1);
                        st.cfg.bar.place(Island::Tray, side, at);
                        (st.track, st.timer) = (None, None);
                        st.events.clear();
                    }
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-arrow" => What::Widget(Island::Tray),
                "tray-quick" => What::Quick(Quick::Main),
                _ => What::Quick(Quick::Tray),
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "wifi-password" => {
            st.drafts.insert(Field::WifiPassword, TextBox::new("correct horse battery"));
            (st.field, st.wifi_show) = (Some(Field::WifiPassword), true);
            What::Quick(Quick::Wifi)
        }
        "wifi-forget" => {
            st.net.networks[1].known = true;
            (st.wifi_ask, st.wifi_open, st.wifi_forget) = (None, Some("Lighthouse".into()), Some("Harbour Guest".into()));
            What::Quick(Quick::Wifi)
        }
        "wifi-joining" => {
            (st.wifi_ask, st.wifi_open, st.net.joining) = (None, Some("Lighthouse".into()), Some("Library".into()));
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "bluetooth-asked" => {
            st.net.asked = [(1, false, false), (2, true, false), (3, true, true)].map(|(n, connect, failed)| os::net::Asked { device: n, connect, failed }).into();
            What::Quick(Quick::Bluetooth)
        }
        "mixer" | "mixer-many" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-many" {
                st.sound.sessions = st.sound.sessions.iter().cycle().take(7).cloned().collect();
            }
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "boxes" | "boxes-open" | "boxes-house" | "quick-own" => {
            use smooth_core::boxes::{Does, Tile};
            let tile = |does, name: &str, icon: &str, to: &str| Tile { does, name: name.into(), icon: icon.into(), to: to.into() };
            st.cfg.boxes.house = "http://homeassistant.local:8123".into();
            st.cfg.boxes.list[4] = tile(Does::Open, "Load models", "robot", r"C:\Tools\Load models.lnk");
            st.cfg.boxes.list[5] = tile(Does::Open, "Cameras", "camera", "https://cameras.example.com");
            st.cfg.boxes.list[8] = tile(Does::House, "Desk lamp", "idea", "light.desk");
            let thing = |id: &str, name: &str, on| smooth_core::boxes::Thing { id: id.into(), name: name.into(), on };
            st.house.things = vec![thing("light.desk", "Desk lamp", true), thing("scene.film", "Film night", false), thing("switch.fan", "Fan", false)];
            st.house.on.insert("light.desk".into(), true);
            st.tile = if name == "boxes-house" { 8 } else { 4 * (name == "boxes-open") as usize };
            let t = st.cfg.boxes.list[st.tile].clone();
            for (f, t) in [(Field::BoxName, &t.name), (Field::BoxTo, &t.to)] {
                st.drafts.insert(f, TextBox::new(t));
            }
            if name == "quick-own" {
                What::Quick(Quick::Main)
            } else {
                What::Settings(Page::Quick)
            }
        }
        "vpn" | "vpn-asked" => {
            st.net.dialing = (name == "vpn-asked").then(|| ("Home".into(), true));
            What::Quick(Quick::Vpn)
        }
        "vpn-none" => {
            st.net.vpns.clear();
            What::Quick(Quick::Vpn)
        }
        "sound" => What::Quick(Quick::Sound),
        "mic" => What::Quick(Quick::Devices),
        "light" => {
            st.cfg.light.auto = true;
            What::Quick(Quick::Light)
        }
        "player-lyrics" => {
            sing(st);
            st.tab = Tab::Lyrics;
            What::Player
        }
        "lyrics" => {
            sing(st);
            st.tab = Tab::Lyrics;
            What::Home
        }
        "power" => What::Quick(Quick::Power),
        "own" | "ownform" | "ownscript" | "ownpill" | "modes" | "local" | "themes" | "barown" => {
            st.cfg.models.put(Endpoint { id: "a".into(), name: "Unsloth".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
            let own = |id, name: &str, from: &str, unit: &str| Own { id, name: name.into(), from: from.into(), unit: unit.into(), ..Default::default() };
            st.cfg.own = vec![own(1, "Living room", "http://homeassistant.local:8123/api/states/sensor.living_room", "°C"), own(2, "Mails", "C:\\Scripts\\mails.ps1", "new")];
            for (id, v) in [(1, "21.4"), (2, "3")] {
                st.readings.insert(id, Reading { value: Some(v.into()), at: st.now, ..Default::default() });
            }
            let loaded = |name: &str, gb: u64| smooth_core::local::Loaded { name: name.into(), id: name.into(), vram: Some(gb << 30) };
            st.local =
                Some(Local { name: "Unsloth".into(), models: vec![loaded("unsloth/Qwen3-14B-GGUF", 9), loaded("unsloth/gemma-3-4b-it-GGUF", 3)], trouble: None, card: Some((13 << 30, 24 << 30)) });
            st.pace = Some(41.7);
            ["Work", "Gaming", "Stream"].iter().for_each(|n| st.cfg.add_mode(n));
            st.cfg.modes.game = "Gaming".into();
            match name {
                "ownform" => {
                    let o = st.cfg.own[0].clone();
                    for (f, t) in [(Field::OwnName, &o.name), (Field::OwnFrom, &o.from), (Field::OwnUnit, &o.unit)] {
                        st.drafts.insert(f, TextBox::new(t));
                    }
                    st.making = Some(Making { own: o.clone(), saved: Some(o), test: Test::Good("21.4".into()), run: 0, problem: None, script: None, note: String::new() });
                    What::Settings(Page::Own)
                }
                "ownscript" => {
                    let o = Own { id: 3, name: "Downloads".into(), unit: "files".into(), ..Default::default() };
                    for (f, t) in [(Field::OwnName, &o.name), (Field::OwnUnit, &o.unit)] {
                        st.drafts.insert(f, TextBox::new(t));
                    }
                    let script = "$folder = Join-Path $env:USERPROFILE 'Downloads'\n(Get-ChildItem -LiteralPath $folder -File).Count".to_string();
                    st.making = Some(Making { own: o, saved: None, test: Test::Rest, run: 0, problem: None, script: Some(script), note: "Counts the files in your downloads.".into() });
                    What::Settings(Page::Own)
                }
                "own" => What::Settings(Page::Own),
                "modes" => What::Settings(Page::Modes),
                "ownpill" => What::Widget(Island::Own(1)),
                "themes" => {
                    st.themes = Themes { before: Some(Box::new(st.cfg.clone())), said: Some(tr("This is it. “Undo” brings the old look back").into()), waits: false };
                    What::Settings(Page::Look)
                }
                "barown" => {
                    return Some(vec![What::Island(Island::Own(1)), What::Island(Island::Own(2)), What::Island(Island::Model)]);
                }
                _ => What::Widget(Island::Model),
            }
        }
        "ask" | "ask-do" | "ask-wait" | "ask-shot" | "ask-new" | "ask-day" | "ask-window" | "ask-none" => {
            if name != "ask-none" {
                st.cfg.models.put(Endpoint { id: "a".into(), name: "Qwen at home".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
            }
            let said = |v: &[(bool, &str)]| v.iter().map(|(mine, t)| smooth_core::llm::Turn { mine: *mine, text: t.to_string() }).collect();
            st.field = Some(Field::Ask);
            for (days, q) in [(9, "Which plants survive a dark hallway?"), (2, "Write a short thank-you note to my neighbour"), (0, "How do I get red wine out of a wool jumper?")] {
                st.chats.put(smooth_core::chats::Chat { at: st.now - days * 86_400, turns: said(&[(true, q)]), ..Default::default() });
            }
            if name == "ask" {
                st.talk.id = 3;
            }
            match name {
                "ask" => st.talk.turns = said(&[(true, "How do I get red wine out of a wool jumper?"), (false, "Dab it with a dry cloth, do not rub. Then:\n\n• Rinse the back of the stain with cold water.\n• Mix one spoon of wool detergent and one of white vinegar in half a litre of cool water, and dab again.\n• Dry it flat, away from heat.")]),
                "ask-do" => {
                    st.talk.turns = said(&[(true, "It is late and my eyes hurt, and I want to stop in half an hour"), (false, tr("I can do this for you:"))]);
                    st.talk.offer = smooth_core::commands::parse("dark mode, brightness 30, timer 30m", &smooth_core::commands::Names { apps: &[], modes: &[] }).unwrap();
                }
                "ask-wait" => {
                    st.talk.turns = said(&[(true, tr("What did I miss?"))]);
                    st.talk.waits = Some(1);
                }
                "ask-shot" => {
                    copy(st);
                    st.talk.picture = st.stash.items.iter().find_map(|i| i.face().map(String::from));
                }
                "ask-window" => {
                    st.chat_out = true;
                    st.talk.turns = said(&[(true, tr("What is today like?")), (false, &crate::ask::today(st))]);
                }
                "ask-day" => st.talk.turns = said(&[(true, tr("What is today like?")), (false, &crate::ask::today(st))]),
                _ => {}
            }
            What::Ask
        }
        "weather" | "weather-day" => {
            st.forecast = if name == "weather" { 0 } else { 2 };
            What::Weather
        }
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-disk" => What::Menu(Menu::Bar(Some(Island::Disk))),
        "menu-cpu" => {
            st.cfg.bar.toggle_part(Island::Cpu, "graph");
            What::Menu(Menu::Bar(Some(Island::Cpu)))
        }
        "menu-button" => What::Menu(Menu::Start),
        "menu-recent" => {
            let files = [r"C:\Work\Garden.txt", r"C:\One\Letter.txt", r"C:\Two\Letter.txt"].map(String::from).to_vec();
            st.jumps = vec![smooth_core::jumps::Group { title: tr("Recent").into(), jumps: smooth_core::jumps::documents(files) }];
            What::Menu(Menu::App("Notes".into()))
        }
        "settings-town" => {
            st.cfg.weather.town = None;
            What::Settings(Page::Feeds)
        }
        "menu-sender" => What::Menu(Menu::Sender("Notes".into(), true)),
        "menu-tray" => {
            (st.in_tray, st.cfg.bar.by_tray) = (true, vec!["Notes".into()]);
            What::Menu(Menu::App("Notes".into()))
        }
        "menu-limits" => What::Menu(Menu::Limits),
        "menu-engine" => What::Menu(Menu::Engine),
        "search-settings" => {
            st.cfg.search.engine = Engine::Own;
            What::Settings(Page::Search)
        }
        "menu-system" => What::Menu(Menu::System),
        "menu-letters" => What::Menu(Menu::Letters),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-language" => What::Menu(Menu::Language),
        "menu-calendar" => What::Menu(Menu::Calendar),
        "menu-calendars" => What::Menu(Menu::SecondCalendar),
        "menu-fonts" => What::Menu(Menu::Fonts),
        "menu-screens" => What::Menu(Menu::Screens),
        "menu-power" => What::Menu(Menu::Power),
        "menu-bar" => What::Menu(Menu::Bar(None)),
        "menu-date" => What::Menu(Menu::Date),
        "menu-keyboard" => What::Menu(Menu::Keyboard),
        "menu-drive" => What::Menu(Menu::Drive),
        "menu-adapter" => What::Menu(Menu::Adapter),
        "menu-card" => What::Menu(Menu::Card),
        "menu-bin" => What::Menu(Menu::RecycleBin),
        "menu-rest" => What::Menu(Menu::AtRest),
        "menu-desktops" => What::Menu(Menu::Desktops),
        "menu-program" => What::Menu(Menu::Program(st.top.get(1)?.clone())),
        "menu-end" => What::Menu(Menu::End(st.top.get(1)?.clone())),
        "menu-reset" => What::Menu(Menu::Reset(Page::Look)),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "note-over" => {
            st.toast = Some(over(st));
            What::Note
        }
        "note" => {
            st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: Instant::now() + Duration::from_secs(60), to: To::Sender });
            What::Note
        }
        "tip" => What::Tip("Visual Studio Code".into()),
        "tip-status" => What::Tip(views::bar::status(st).join(" · ")),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        _ => match name.split_once('-') {
            Some(("settings", "pill")) => {
                (st.cfg.home.idle, st.cfg.home.words) = (Idle::Words, "Back at two".into());
                st.bright = Some(70);
                let player = |key, app: &str| os::media::Player { key, app: app.into(), playing: true, can_play_pause: true, can_prev: true, can_next: true };
                st.players = vec![player(1, "MSEdge"), player(2, "Spotify.exe")];
                st.cfg.pill.quiet = vec!["MSEdge".into()];
                st.drafts.insert(Field::Words, TextBox::new("Back at two"));
                st.drafts.insert(Field::Find, TextBox::new(tr("Pill")));
                What::Settings(Page::Islands)
            }
            Some(("settings", p)) => {
                // `settings-bar-screen`: for one screen alone.
                let one = p.strip_suffix("-screen");
                st.only = one.map(|_| st.displays[1].key.clone());
                What::Settings(page(one.unwrap_or(p))?)
            }
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("island", i)) => What::Island(island(i)?),
            Some(("pill", mode)) => {
                if !mode.starts_with("music") {
                    st.track = None;
                }
                if mode.starts_with("agent") {
                    // An event that soon begins comes first.
                    st.events.clear();
                    st.own.clear();
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "over" => st.toast = Some(over(st)),
                    "soon" => {
                        let note = os::notify::Note { title: "Design review".into(), body: format!("{}  Small room", st.clock(990)), ..over(st).note };
                        st.toast = Some(Toast { note, until: soon, to: To::Event(Some("https://meet.jit.si/a".into())) });
                    }
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender }),
                    "download" => {
                        let note = os::notify::Note { title: "win.ini".into(), body: format!("{} · 2.4 MB", tr("Downloaded")), aumid: String::new(), face: None, source: None, ..st.notes[0].clone() };
                        st.toast = Some(Toast { note, until: soon, to: To::File(r"C:\Windows\win.ini".into()) })
                    }
                    "agent" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Question)]),
                    "agents" => st.agents = Some(vec![agent("Dark theme for the settings", Phase::Working), agent("Release notes", Phase::Working)]),
                    "agent-copilot" => st.agents = Some(vec![Agent { by: Maker::Copilot, ..agent("Dark theme for the settings", Phase::Approval) }]),
                    // The lived-in desktop has none.
                    "code" => st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: soon }),
                    "status" => {
                        st.code = None;
                        let line = "{\"v\":1,\"type\":\"status\",\"app\":\"Voice Type\",\"state\":\"listening\",\"text\":\"Listening…\"}";
                        st.board.say(1, smooth_core::status::parse(line).unwrap(), Instant::now());
                    }
                    "music-line" => st.cfg.pill.progress = true,
                    "music-lyrics" => sing(st),
                    "music-keys" => st.keys = Some(Keys { monitor: 1, width: 0.0, hold: false }),
                    "music-long" => {
                        st.track.as_mut()?.title = "Northern Lights over the Old Harbour".into();
                        st.keys = Some(Keys { monitor: 1, width: 0.0, hold: false });
                    }
                    "music-short" => {
                        st.events.clear();
                        st.own.clear();
                        st.agents = None;
                        let t = st.track.as_mut()?;
                        (t.title, t.artist, t.playing, t.can_prev) = ("Lights".into(), "Quiet".into(), false, false);
                        st.keys = Some(Keys { monitor: 1, width: 0.0, hold: true });
                    }
                    "volume" => st.volume_until = Some(soon),
                    "overall" => (st.volume_until, st.overall) = (Some(soon), Some(0.425)),
                    "louder" => (st.volume_until, st.louder) = (Some(soon), st.tasks.iter().find(|t| !t.windows.is_empty()).map(|t| (t.id.clone(), 0.4))),
                    "keyboard" => st.keyboard_until = Some(soon),
                    "caps" => st.hint = Some(Hint { glyph: g::KEYBOARD, what: "Caps Lock".into(), how: tr("On"), until: soon }),
                    "output" => st.hint = Some(Hint { glyph: g::HEADPHONES, what: "Headphones (WH-900)".into(), how: "", until: soon }),
                    "light" => st.light = Some((0.7, soon)),
                    "greeting" | "date" | "weather" | "words" | "dot" => {
                        quiet(st);
                        st.cfg.home.words = "Back at two".into();
                        st.cfg.home.idle = match mode {
                            "date" => Idle::Date,
                            "weather" => Idle::Weather,
                            "words" => Idle::Words,
                            "dot" => Idle::Dot,
                            _ => Idle::Greeting,
                        };
                    }
                    "stopwatch" => st.timer = Some(Timer::up(Duration::from_secs(754))),
                    "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true }),
                    _ => {}
                }
                (st.cfg.alerts.agents, st.cfg.alerts.copilot) = (Agents::All, Agents::All);
                if mode != "code" {
                    st.code = None;
                }
                if mode == "call" {
                    st.events[0].title = "Catch-up".into();
                    (st.events[0].start, st.events[0].link) = (st.now + 240, Some("https://meet.jit.si/a".into()));
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody pays for more than one plan, all of them on the bar.
fn many(st: &mut State) {
    let utc = os::util::now();
    let win = |label: &str, used, left: i64, days: i64| Window { label: label.into(), used, resets_at: utc + left, length: if days == 0 { 18000 } else { days * 86400 }, worth: None };
    let month = |used| win("", used, 12 * 86400, 30);
    let plan = |name: &str, maker: &str, windows| Plan { id: name.into(), name: name.into(), maker: maker.into(), windows, seen: utc, ..Default::default() };
    st.accounts = vec![
        plan("Claude", "Claude", vec![win("", 58.0, 7200, 0), win("", 34.0, 4 * 86400, 7), win("Opus", 12.0, 4 * 86400, 7)]),
        plan("Claude work", "Claude", vec![win("", 22.0, 11400, 0), win("", 88.0, 2 * 86400, 7)]),
        plan("Claude team", "Claude", vec![Window { worth: Money::new(1000.0, "USD"), ..win(tr("Limit"), 25.0, 12 * 86400, 30) }]),
        Plan { spare: 1, seen: utc - 4000, ..plan("Codex", "Codex", vec![win("", 81.0, 9000, 0), win("", 61.0, 2 * 86400, 7)]) },
        plan("Copilot", "Copilot", vec![month(63.0)]),
        plan("Gemini", "Antigravity", vec![win("", 24.0, 9000, 0), win("", 78.0, 5 * 86400, 7)]),
        Plan { balance: Money::new(12.4, "USD"), ..plan("OpenRouter", "OpenRouter", vec![]) },
    ];
    st.cfg.ai.accounts = st.accounts.iter().map(|p| (p.id.clone(), Showing::Bar)).collect();
}
/// Icons next to the clock, of programs that come with Windows.
fn tray(st: &mut State) {
    for (id, label) in [
        ("Microsoft.Windows.Explorer", "Explorer"),
        (r"C:\Windows\System32\notepad.exe", "Notepad"),
        (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
        ("MSEdge", "Microsoft Edge"),
        (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
        (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
    ] {
        let Some(p) = crate::icons::load(id, None) else { continue };
        let i = st.tray.len();
        st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
        let mut icon = os::tray::Icon::default();
        (icon.tip, icon.pin_key) = (label.into(), id.into());
        st.tray_exe.push(id.into());
        st.tray_path.push(String::new());
        icon.image = Some(Arc::new(p));
        st.tray.push(icon);
    }
}
/// A computer that somebody uses every day, for the pictures in the README: programs with icons of their own, a model that
/// runs here and icons next to the clock. What the bar looks like comes with `set=`.
fn lived(st: &mut State) {
    st.code = None;
    st.cfg.models.put(Endpoint { id: "a".into(), name: "Muse".into(), provider: Provider::Unsloth, url: "http://localhost:8888/v1".into(), model: "m".into() });
    let model = smooth_core::local::Loaded { name: "Qwen3-8B".into(), id: "m".into(), vram: Some(9 << 30) };
    st.local = Some(Local { name: "Muse".into(), models: vec![model], trouble: None, card: Some((9 << 30, 24 << 30)) });
    // A cable, and no battery.
    (st.net.wireless, st.battery) = (false, None);
    tray(st);
    st.cfg.bar.tray_pins = st.tray_exe.iter().skip(1).cloned().collect();
    let more = [
        ("Firefox", r"C:\Program Files\Mozilla Firefox\firefox.exe"),
        ("Chrome", r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        ("VLC", r"C:\Program Files\VideoLAN\VLC\vlc.exe"),
        ("Inkscape", r"C:\Program Files\Inkscape\bin\inkscape.exe"),
        ("Audacity", r"C:\Program Files\Audacity\Audacity.exe"),
        ("Git", r"C:\Program Files\Git\git-bash.exe"),
        ("Notepad", r"C:\Windows\System32\notepad.exe"),
        ("Task Manager", r"C:\Windows\System32\Taskmgr.exe"),
        ("Remote Desktop", r"C:\Windows\System32\mstsc.exe"),
        ("Registry Editor", r"C:\Windows\regedit.exe"),
    ];
    st.apps.retain(|a| ["Explorer", "Terminal", "Settings", "Microsoft Edge"].contains(&a.name.as_str()));
    st.apps.extend(more.into_iter().filter(|m| std::path::Path::new(m.1).exists()).map(|(name, path)| os::apps::App { id: path.into(), name: name.into(), target: path.into(), ..Default::default() }));
    st.apps.sort_by_key(|a| a.name.to_lowercase());
    let id = |name: &str| st.apps.iter().find(|a| a.name == name).map(|a| a.id.clone());
    st.taskbar_pins = ["Explorer", "Terminal", "Settings", "Audacity", "VLC", "Inkscape", "Git", "Firefox"].into_iter().filter_map(id).collect();
    for apps in [["Chrome", "Microsoft Edge", "Notepad", "Remote Desktop"], ["Task Manager", "Registry Editor", "Git", "Terminal"]] {
        st.cfg.bar.folders.push(smooth_core::config::Folder { apps: apps.into_iter().filter_map(id).collect(), among: Some(0), ..Default::default() });
    }
    (st.tasks, st.wins) = (vec![], vec![]);
    (st.owner, st.attention, st.badges, st.numbers) = Default::default();
    for (i, id) in st.taskbar_pins.iter().enumerate() {
        let window = 100 + i as isize;
        let open = [3, 4, 6, 7].contains(&i);
        st.tasks.push(Task { id: id.clone(), windows: if open { vec![window] } else { vec![] }, pinned: true });
        if open {
            st.owner.insert(window, id.clone());
            let title = ["Birdsong", "Holiday film", "~/projects", "Ideas for the garden"][st.wins.len() % 4];
            st.wins.push(os::wins::Win { hwnd: window, title: title.into(), aumid: id.clone(), exe: String::new(), pid: 1, minimized: false, monitor: 1 });
        }
    }
    st.active = 107;
    st.opened = st.wins.iter().map(|w| w.hwnd).collect();
    st.switch = st.opened.clone();
    let program = |name: &str| more.iter().find(|m| m.0 == name).map_or(String::new(), |m| m.1.into());
    (st.notes[0].aumid, st.sound.sessions[0].exe) = (program("Firefox"), program("Firefox"));
    (st.notes[1].aumid, st.sound.sessions[1].exe) = ("MSEdge".into(), program("VLC"));
    st.recent = ["Garden plan.txt", "Packing list.txt", "Recipes.txt"].map(|n| (n.to_string(), format!(r"C:\Users\Public\Documents\{n}"))).to_vec();
}
/// Nothing is going on.
fn quiet(st: &mut State) {
    (st.track, st.code, st.agents) = (None, None, None);
    st.events.clear();
    st.own.clear();
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t }),
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                st.results = crate::search::results(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.done();
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                    if let Some((a, h)) = out.day {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::aside(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::radius(&st, &what, (r.w, r.h)), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim.0), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

fn new_version(newer: bool) -> Update {
    let own = Version::own();
    let item = |t: &str| Note::Item(t.into());
    let notes = vec![
        Note::Head("New".into()),
        item("Satinbar updates itself: the pill tells when there is a new version, one click brings it."),
        item("Windows can be moved to another screen by dragging their preview."),
        Note::Head("Better".into()),
        item("Alt+Tab lays windows out wider than tall."),
        item("Notifications show the picture of whoever wrote."),
    ];
    let version = if newer { Version(own.0, own.1 + 1, 0) } else { own };
    let release = Release { version, notes, url: String::new(), size: 1, sum: String::new(), page: String::new() };
    Update { release: Some(release), base: None, stage: Stage::Rest, looked: Some(Date::new(2026, 5, 14).at(16 * 60)) }
}

fn agent(title: &str, phase: Phase) -> Agent {
    Agent { id: title.into(), title: title.into(), project: "Notes".into(), run: String::new(), phase, by: Maker::T3, within: vec![] }
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32, tint: (Color, Color)) {
    let shadow = if st.pal.edge.is_some() { 0.0 } else { st.cfg.look.shadows / 100.0 } * if st.pal.dark { 0.018 } else { 0.007 };
    for i in (1..=14).rev().filter(|_| shadow > 0.0) {
        let g = i as f32 * 1.6;
        p.fill(rect(r.x - g, r.y - g + 5.0, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha(shadow));
    }
    if st.cfg.look.glass == Glass::Solid {
        p.fill(r, radius, st.pal.solid);
    }
    p.fill_gradient(r, radius, &[(0.0, tint.0), (1.0, tint.1)], false);
    p.stroke(r, radius, if st.pal.edge.is_some() { 2.0 } else { 1.0 }, st.pal.rim.0);
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect, scroll: f32) -> Out {
    let mut out = Out::default();
    p.inner(r, |p| {
        let mut ui = Ui::new(p, st, ctx);
        views::draw(&mut ui, w);
        out = ui.done();
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        // As on the screen, where a dot goes beneath those before it.
        for s in out.sprites.iter().rev() {
            draw_sprite(p, &st.pal, &s.draw, s.r);
            if let Some(b) = &s.badge {
                b.draw(p, b.place(s.r));
            }
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        for (r, t, s) in out.marquee.iter().chain(&out.verse) {
            p.mirror(st.rtl);
            p.text(t, if st.rtl { r.mirror(p.size.0) } else { *r }, *s);
            p.mirror(false);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            p.inner(rect(r.x, r.y - scroll.min(h - r.h).max(0.0), r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                views::body(&mut ui, w);
                pins(&ui, w);
                let o = ui.done();
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
        if let Some((r, h)) = out.day {
            p.clip(r);
            p.inner(rect(r.x, r.y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                views::aside(&mut ui, w);
                pins(&ui, w);
            });
            p.unclip();
        }
    });
    out
}
/// The pins while one of them is dragged, which are layers of their own on the screen.
fn pins(ui: &Ui, w: &What) {
    let Some(d) = ui.st.pin_drag.as_ref().filter(|d| d.folder.is_some() == matches!(w, What::StartFolder(_))) else { return };
    let size = views::start::icon_size(ui.st, d.folder.is_some());
    for (i, tile) in d.tiles.iter().enumerate().filter(|(i, _)| *i != d.from) {
        if let Some(&r) = ui.out.pin_cells.get(d.position(i)) {
            views::start::paint_tile(ui, r, tile, size, d.preview(i));
        }
    }
}
/// Where that would be opened from: its island, or one of the apps.
fn source(st: &State, sh: &Shared, mut ctx: Ctx, w: &What) -> Rect {
    let owner = match w {
        What::Start => Island::Apps,
        w if overlay::of_pill(w) => Island::Pill,
        What::Quick(_) => Island::Status,
        w => layout::widget_owner(w).unwrap_or(Island::Apps),
    };
    let r = layout::islands(st, sh, &mut ctx).into_iter().find(|i| i.0 == owner).map_or(Rect::default(), |i| i.1);
    if owner != Island::Apps {
        return r;
    }
    let (edge, screen) = (st.cfg.bar.edge, (ctx.w, ctx.h));
    let s = edge.seat(screen, r);
    let n = if *w == What::Start { 0.0 } else { 2.0 };
    edge.place(screen, Seat { at: s.at + 5.0 + n * views::bar::SLOT, len: views::bar::SLOT, ..s })
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], open: Option<&What>, screen: (f32, f32), (scale, scroll): (f32, f32), desktop: bool) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { apps: 10, monitor: 1, w: screen.0, h: screen.1 };
    let edge = st.cfg.bar.edge;
    let (mut all, mut beside) = (vec![], None);
    let (w, h) = match list.first() {
        None => {
            let panel = open.map(|w| Panel { what: w.clone(), monitor: ctx.monitor, from: source(st, sh, ctx, w) });
            all = layout::islands(st, sh, &mut ctx);
            beside = panel.map(|p| (overlay::place_of(st, sh, ctx, &p, &[]), p.what));
            let far = all.iter().map(|a| a.1).chain(beside.iter().map(|b| b.0)).map(|r| edge.seat(screen, r).far()).fold(90.0, f32::max);
            if desktop {
                screen
            } else {
                edge.turn((edge.turn(screen).0, far + 40.0))
            }
        }
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match st.desktops.get(&ctx.monitor) {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                let whole = st.cfg.bar.backing == Backing::Always;
                if whole {
                    let r = edge.place((w, h), Seat { at: -4.0, len: edge.turn((w, h)).0 + 8.0, off: -4.0, deep: layout::strip(st) + 4.0 });
                    if st.cfg.look.glass == Glass::Solid {
                        p.fill(r, 0.0, st.pal.solid);
                    }
                    p.fill_gradient(r, 0.0, &[(0.0, st.pal.bar.0), (1.0, st.pal.bar.1)], false);
                    p.stroke(r, 0.0, 1.0, st.pal.rim.0);
                }
                // The picture only shows the part of the screen at that edge.
                let cut = match edge {
                    Edge::Bottom => (0.0, h - ctx.h),
                    Edge::Right => (w - ctx.w, 0.0),
                    Edge::Top | Edge::Left => (0.0, 0.0),
                };
                let sunk = edge.inward(if whole { -layout::sink(st) } else { 0.0 });
                for (i, r) in &all {
                    let (r, what) = (r.offset(cut.0 + sunk.0, cut.1 + sunk.1), What::Island(*i));
                    let radius = views::radius(st, &what, (r.w, r.h));
                    match views::coat(st, &what) {
                        None if whole => {}
                        None => glass(p, st, r, radius, st.pal.bar),
                        Some(coat) => {
                            if let Some(c) = coat.tint {
                                p.fill(r, radius, c);
                            }
                            if let Some(c) = coat.rim {
                                p.stroke(r.inset(0.5, 0.5), radius - 0.5, 1.0, c);
                            }
                        }
                    }
                    view(p, st, ctx, &what, r, 0.0);
                }
                if let Some((r, what)) = &beside {
                    let r = r.offset(cut.0, cut.1);
                    glass(p, st, r, views::radius(st, what, (r.w, r.h)), st.pal.tint);
                    view(p, st, ctx, what, r, scroll);
                }
            }
            Some(x) => {
                let r = rect(40.0, 40.0, w - 80.0, h - 80.0);
                glass(p, st, r, views::radius(st, x, (r.w, r.h)), st.pal.tint);
                view(p, st, ctx, x, r, scroll);
                if let Some(f) = st.start_folder().filter(|_| *x == What::Start) {
                    let sheet = What::StartFolder(f.id);
                    let (w, h) = views::start::folder_size(st, ctx);
                    let folder = r.center(w, h);
                    let radius = views::radius(st, &sheet, (w, h));
                    p.fill(folder, radius, st.pal.tint.0.alpha(1.0));
                    glass(p, st, folder, radius, st.pal.tint);
                    view(p, st, ctx, &sheet, folder, scroll);
                }
            }
        }
    })?;
    Ok((pw, ph, px))
}

/// A made-up day, so that every view has something to show.
fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.general.name = "Ada".into();
    cfg.bar.order = vec![Island::Wallpaper, Island::Github, Island::Cpu, Island::Memory, Island::Status, Island::Pill, Island::Apps, Island::Ai, Island::Disk];
    cfg.bar.right = vec![Island::ShowDesktop];
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    cfg.bar.always_show = vec!["Notes".into()];
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    st.rtl = smooth_core::i18n::rtl();
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.put(Island::Wallpaper, None);
    }
    if let Some(mut p) = picture {
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.put(Island::Wallpaper, None);
            }
            None => {
                st.accent = smooth_core::color::accent(&p.rgba()).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.desktops.insert(1, Bitmap::new(p.w, p.h, p.bgra));
    }
    st.colour(dark, st.accent);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    let jump = |label: &str| smooth_core::jumps::Jump { label: label.into(), ..Default::default() };
    st.jumps = vec![smooth_core::jumps::Group { title: "Recent Folders".into(), jumps: ["Letters", "Recipes", "garden-planner [SSH: greenhouse]"].map(jump).to_vec() }];
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.left_out = vec![("MSEdge".into(), Aside::ClickThrough), ("Notes".into(), Aside::Asked)];
    st.active = 21;
    st.opened = st.wins.iter().map(|w| w.hwnd).collect();
    st.attention.insert(61);
    // A red dot, the plainest badge there is.
    let round: Vec<u8> = (0..1024i32).flat_map(|i| if (i % 32 * 2 - 31).pow(2) + (i / 32 * 2 - 31).pow(2) < 900 { [60, 60, 230, 255] } else { [0; 4] }).collect();
    st.badges.insert(61, Bitmap::new(32, 32, round));
    st.numbers.insert(st.apps[1].id.to_lowercase(), "3".into());
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            let d = ((x as f32 - 60.0).hypot(y as f32 - 38.0) / 26.0).min(1.0);
            cover.extend_from_slice(&[(150.0 - 70.0 * d) as u8, (120.0 + 60.0 * (1.0 - d)) as u8, (240.0 - 60.0 * d - y as f32 * 0.6) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    st.track = Some(os::media::Track {
        app: "MSEdge".into(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: true,
        source: Some(1),
        sources: 3,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        quiet: Some(false),
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        input: "m".into(),
        inputs: vec![dev("m", "Headset microphone", true), dev("n", "Webcam", false)],
        mic_muted: true,
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
        stepped: None,
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: u128, name: &str, kind, connected, battery| os::net::Bluetooth { name: name.into(), connected, battery, kind, container: n, audio: n < 4 };
    let vpn = |name: &str, connected| os::vpn::Vpn { name: name.into(), connected };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        airplane: Some(false),
        flight: false,
        hotspot: Some(false),
        vpns: vec![vpn("Office", true), vpn("Home", false), vpn("University", false)],
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        blocked: false,
        joining: None,
        failed: Some("Harbour Guest".into()),
        devices: vec![
            bt(1, "Headphones", DeviceKind::Headphones, true, Some(80)),
            bt(4, "Mouse", DeviceKind::Mouse, true, Some(15)),
            bt(2, "Kitchen speaker", DeviceKind::Speaker, false, None),
            bt(3, "Car", DeviceKind::Speaker, false, None),
            bt(5, "Keyboard", DeviceKind::Keyboard, false, None),
        ],
        ..Default::default()
    };
    let layout = |id, language: &str, region: &str, name: &str| smooth_core::keyboard::Layout { id, language: language.into(), region: region.into(), name: name.into(), ..Default::default() };
    st.keyboard.layouts = vec![layout(1, "en", "US", "English"), layout(2, "pl", "PL", "Polish")];
    smooth_core::keyboard::label(&mut st.keyboard.layouts);
    st.keyboard.id = 1;
    st.desks.all = ["", "Work", ""].iter().enumerate().map(|(n, name)| os::desks::Desk { id: n.to_string(), name: name.to_string() }).collect();
    st.desks.shown = 1;
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7, deaf: false }, os::power::Screen { monitor: 2, level: 0.5, deaf: true }];
    st.displays = [(1, "DELL U2723QE"), (2, "LG ULTRAGEAR (1)"), (3, "LG ULTRAGEAR (2)")].map(|(monitor, name)| Display { monitor, key: name.into(), name: name.into() }).to_vec();
    st.bars = vec![1, 2, 3];
    st.mode = Some(os::power::Mode::Balanced);
    st.can_hibernate = true;
    st.night = Some(true);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    let gpu = |id, name: &str, load, used, total, celsius| os::stats::Gpu { id, name: name.into(), load, used, total, celsius };
    st.stats = os::stats::Stats {
        cpu: 0.41,
        uptime: 3 * 86400 + 4 * 3600,
        mem_used: 27 * GB,
        mem_total: 32 * GB,
        disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)],
        down: 1.4e6,
        up: 9.2e4,
        adapter: String::new(),
        gpus: vec![gpu(1, "Example Graphics 9000 XT", 0.34, 6 * GB + GB / 5, 24 * GB, Some(52.0)), gpu(2, "Example UHD Graphics", 0.03, GB / 2, 16 * GB, None)],
    };
    st.adapters = [("1", "Ethernet"), ("2", "VPN"), ("3", "Wi-Fi")].map(|(id, name)| os::stats::Adapter { id: id.into(), name: name.into() }).into();
    for i in 0..60 {
        st.gpu.next([(1, 0.22 + 0.12 * (i as f32 * 0.21).sin()), (2, 0.03)].into_iter(), 60);
    }
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20, gpu: p.1 * 2.0, window: true, ..Default::default() })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        click: None,
        source: None,
        asks: false,
        tray: None,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.notes[0].source = Some("example.com".into());
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    st.todos = [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| Todo { text: t.0.into(), done: t.1, day }).collect();
    let ev = |t: &str, place: &str, d: i64, m: i64, len: i64| Event { title: t.into(), place: place.into(), start: day.add(d).at(m), end: day.add(d).at(m + len), all_day: false, link: None };
    st.events = vec![ev("Design review", "Small room", 0, 990, 45), ev("Dinner with Ola", "", 0, 1140, 90), ev("Dentist", "", 2, 600, 30), ev("Release day", "", 4, 540, 60)];
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        at: (day, minutes(st.now)),
        air: Some([44.0, 63.0]),
        hours: (0..7 * 24)
            .map(|i| {
                let hour = (i % 24) as u8;
                let warm = 12.0 + i as f32 / 24.0 - 5.0 * ((hour as f32 - 3.0) / 24.0 * std::f32::consts::TAU).cos();
                Hour { date: day.add(i / 24), hour, temp: warm, sky: if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, rain: i as f32 * 7.0 % 60.0, light: (5..21).contains(&hour) }
            })
            .collect(),
        days: (0..7)
            .map(|i| {
                let sky = [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3];
                Day { date: day.add(i), low: 6.0 + i as f32, high: 15.0 + (i % 3) as f32 * 2.0, sky, rain: [20.0, 85.0, 0.0][i as usize % 3], uv: Some(5.6), sun: Some((312, 1228)) }
            })
            .collect(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length, worth: None };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, ..Default::default() };
    st.accounts = vec![
        plan("claude", "Claude", "Claude", vec![win("", 58.0, 7200, 18000), win("", 34.0, 4 * 86400, 7 * 86400)], 0),
        plan("codex", "Codex", "Codex", vec![win("", 81.0, 9000, 18000), win("", 61.0, 2 * 86400, 7 * 86400)], 4000),
    ];
    st.found = crate::jobs::Found { t3: Some(2), claude: true, copilot: true, opencode: true, services: vec![(crate::jobs::Service::Grok, crate::jobs::Asked::Missing)], ..Default::default() };
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("notepad.exe".into(), r"C:\Windows\notepad.exe".into()), ("win.ini".into(), r"C:\Windows\win.ini".into())];
    st.wallpapers = os::wallpaper::choices(12);
    st.towns = vec![];
    st
}

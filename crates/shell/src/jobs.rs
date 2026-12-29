//! Work done away from the interface: files, network, pictures. Each job sends its result back.
use crate::limits::{self as ask, Audience, Outcome, Who};
use crate::state::Local;
use smooth_core::agents::{Agent, Maker};
use smooth_core::boxes::{self, Thing};
use smooth_core::color::Color;
use smooth_core::config::{Ai, Config, Endpoint, Own, Provider, Tool};
use smooth_core::date::{self, Date};
use smooth_core::feeds::{self, Town, Weather};
use smooth_core::i18n::{plural, tr};
use smooth_core::ics::{self, Event};
use smooth_core::llm;
use smooth_core::lyrics::{self, Song};
use smooth_core::removal::Remove;
use smooth_core::stash::{is_shot, read_text, Picture, StashKind};
use smooth_core::usage::{self, Plan};
use smooth_core::{local, own, theme};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use smooth_platform::run::Said;
use smooth_platform::util::{data_dir, hwnd, thread, to_local};
use smooth_platform::{codex, web, Post};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Which of several answers to the same question counts. A slow one may arrive after a newer one, or after what it is
/// about was removed from the settings. Each answer carries the number of its question.
pub struct Turn(AtomicU64);
impl Turn {
    /// Another question: answers to the ones before no longer count.
    pub fn next(&self) -> u64 {
        self.0.fetch_add(1, SeqCst) + 1
    }
    pub fn counts(&self, turn: u64) -> bool {
        self.0.load(SeqCst) == turn
    }
}
pub static WEATHER: Turn = Turn(AtomicU64::new(0));
pub static TOWNS: Turn = Turn(AtomicU64::new(0));
pub static CALENDARS: Turn = Turn(AtomicU64::new(0));
pub static GITHUB: Turn = Turn(AtomicU64::new(0));
pub static DOCUMENTS: Turn = Turn(AtomicU64::new(0));

/// Everything that arrives from other threads. A number in front is the turn it belongs to.
pub enum Msg {
    /// What is pinned in the Start menu of Windows, if it tells.
    StartPins(Option<Vec<smooth_core::tasks::Shortcut>>),
    Key(os::keys::Key),
    Track(Option<os::media::Track>),
    Players(Vec<os::media::Player>),
    /// Recordings of the song with that key; `None` if nobody answered.
    Songs(String, Option<Vec<Song>>),
    Levels([f32; os::audio::BANDS]),
    Sound(os::audio::Sound),
    /// A key has changed the brightness, or could do no more.
    Brightness(u8),
    Net(os::net::Net),
    /// A Bluetooth device has connected or left.
    Device,
    Screens(Vec<os::power::Screen>),
    Schemes((Option<os::power::Mode>, Vec<os::power::Plan>)),
    InUse(os::privacy::InUse),
    /// Windows is in Xbox mode, or no longer.
    Xbox(bool),
    Keyboard(os::keyboard::Now),
    Desks(os::desks::Desks),
    Notes(os::notify::Event),
    Status(os::status::Event),
    Tray(os::tray::Event),
    Numbers(os::badges::Numbers),
    Windows(os::wins::Change),
    Stats(os::stats::Stats, Option<Vec<os::stats::Process>>),
    Copied(Copied),
    /// Pictures dropped on the bar that were no files, and the text that came with them.
    Brought(Vec<Copied>, Option<String>),
    Downloaded(os::downloads::Download),
    /// Can Windows read words in pictures?
    Reads(bool),
    /// The words in a picture, or what went wrong.
    Words(Result<String, String>),
    /// The pointer moves with something dragged out of the stash.
    Dragged,
    /// What a box is to open.
    Program(usize, String),
    /// Windows did not find or start this.
    Unopened(String),
    /// What there is in Home Assistant.
    Things(u64, Result<Vec<Thing>, String>),
    /// Whether one of them is on; `true` if its box was pressed.
    Thing(String, bool, Result<bool, String>),
    /// It has been let go; `true` when somebody took it.
    Taken(bool),
    /// Nobody was there to hear of the click on a notification of that app.
    Unheard(String),
    /// An app with that name could not open what was dropped on it.
    NotOpened(String),
    /// To be pinned to the bar behind that app, or first of all.
    Dropped(Vec<smooth_core::tasks::Shortcut>, Option<String>),
    /// A file that could not be written.
    NotSaved(PathBuf),
    Icon(String, Option<Pixels>),
    /// The id and the name of an app that is gone, or what went wrong.
    Uninstalled(String, String, Result<(), String>),
    Apps(Vec<os::apps::App>),
    /// The apps a model would put away.
    Rare(Result<Vec<String>, String>),
    /// A program was installed, or signed in to, by its package.
    Got(&'static str, Result<(), String>),
    /// Installed apps changed on this computer.
    AppsChanged,
    /// Something was written in our own folder, by us or by somebody else.
    DataChanged,
    /// What is pinned to the Windows taskbar.
    Pins(Vec<smooth_core::tasks::Shortcut>),
    Name(String, String),
    Recent(Vec<(String, String)>),
    /// The last files of the app whose menu was opened.
    Documents(u64, Vec<String>),
    Files(String, Vec<os::files::Hit>),
    Weather(u64, Option<Weather>),
    Towns(u64, Vec<Town>),
    /// Latitude and longitude of this computer, if Windows tells.
    Here(u64, Option<(f64, f64)>),
    Events(u64, Vec<Event>),
    Github(u64, Vec<(Date, u8, u32)>),
    /// What the model answered to which question.
    Said(u64, Result<String, String>),
    /// What a pill of the user's own is to show.
    Own(u8, Result<String, String>),
    /// The same for one that is still being made.
    Tried(u64, Result<String, String>),
    Script(String),
    /// A pill made by a model, and what it showed when it was tried, if it was.
    Made(u64, Result<(own::Made, Option<Result<String, String>>), String>),
    /// The text of a theme, or what went wrong.
    Theme(Result<String, String>),
    /// What became of saving one.
    ThemeSaved(Result<(), String>),
    Local(Local, Option<f32>),
    /// A model was told to go.
    Stopped(Result<(), String>),
    Limits(Vec<Plan>, Found),
    /// One of the programs has answered, or a file with limits was written.
    MoreLimits,
    Release(crate::update::Answer),
    Base(smooth_core::release::Base),
    /// How much of the new version is here, 0–1.
    Fetched(f32),
    /// It is in place, or what went wrong.
    Updated(Result<(), String>),
    /// The agents of a program, if they could be read, and the files that tell about them where they are not always the same.
    Agents(Maker, Option<Vec<Agent>>, Vec<PathBuf>),
    /// The desktop picture of every screen, the accent colour of the main one, and blurred pictures for the glass.
    Wallpaper(Vec<(isize, Pixels)>, Option<Color>, Vec<(isize, Pixels)>),
    /// The wallpaper may have changed.
    DesktopChanged,
    Wallpapers(Vec<String>),
    ChosenIcon(String, String),
    /// A test of a model: what it said, and what models there are.
    Tested(u64, Result<(String, Option<Vec<String>>), String>),
    /// Apps a model has chosen for a folder with these words.
    Sorted(usize, String, Result<Vec<String>, String>),
    /// The drives that can be pulled out.
    Drives(Vec<os::drives::Drive>),
    /// Whether that one may be pulled out now.
    Ejected(os::drives::Drive, bool),
    /// What is in the recycle bin now.
    Recycled(String),
    ChosenTool(Tool, String),
    /// The settings are in the file the user chose, or what went wrong.
    Kept(Result<(), String>),
    /// Settings from such a file; `None` if there are none in it.
    Loaded(Option<Box<Config>>),
    /// Colour under the pointer while picking; `true` when it was clicked.
    Picked(Option<(Color, i32, i32, bool)>),
}

/// A way back to the interface's thread, which it wakes up.
#[derive(Clone)]
pub struct Link {
    tx: Sender<Msg>,
    host: isize,
    woken: Arc<AtomicBool>,
}
impl Link {
    pub fn new(host: isize) -> (Link, Receiver<Msg>) {
        let (tx, rx) = channel();
        (Link { tx, host, woken: Default::default() }, rx)
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        // One wake-up is enough for any number of messages.
        if !self.woken.swap(true, SeqCst) {
            unsafe {
                let _ = PostMessageW(Some(hwnd(self.host)), crate::win::WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }
    /// Call before reading the messages.
    pub fn awake(&self) {
        self.woken.store(false, SeqCst);
    }
    pub fn post<T: 'static>(&self, wrap: fn(T) -> Msg) -> Post<T> {
        let me = Mutex::new(self.clone());
        Arc::new(move |v| me.lock().unwrap().send(wrap(v)))
    }
}

/// Loads pictures. Windows takes some 35 ms for one icon of a store app, hence several threads.
pub struct Loader(Sender<(String, Option<isize>)>);
impl Loader {
    pub fn new(link: &Link) -> Loader {
        let (tx, rx) = channel::<(String, Option<isize>)>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..4 {
            let (rx, link) = (rx.clone(), link.clone());
            thread("pictures", move || loop {
                let Ok((key, window)) = rx.lock().unwrap().recv() else { return };
                let p = crate::icons::load(&key, window);
                link.send(Msg::Icon(key, p));
            });
        }
        Loader(tx)
    }
    pub fn load(&self, key: String, window: Option<isize>) {
        let _ = self.0.send((key, window));
    }
}

pub struct Copied {
    pub kind: StashKind,
    pub picture: Option<Picture>,
    /// A small version of a screenshot, to show at once.
    pub small: Option<Pixels>,
}

/// Reads what was copied, when told that something was. Programs may take their time to hand it over,
/// and a big picture takes a while to save.
pub fn clips(link: &Link) -> Sender<()> {
    let (tx, rx) = channel::<()>();
    let link = link.clone();
    thread("clipboard", move || {
        let (reader, mut sequence) = (os::clipboard::reader(), 0);
        while rx.recv().is_ok() {
            // Some programs clear it first and open it again to fill it, and would find us in the way.
            std::thread::sleep(Duration::from_millis(20));
            // Of several in a row only the last is still there.
            while rx.try_recv().is_ok() {}
            // What we copied ourselves is already where it belongs.
            if os::clipboard::owner() == link.host {
                continue;
            }
            // Asked first: the program may be gone once its picture has been read.
            let from = os::clipboard::owner_program().unwrap_or_default();
            let shot = || is_shot(&from, os::keys::since_snip());
            let plain = |kind| Some(Copied { kind, picture: None, small: None });
            let c = os::clipboard::read_changed(reader, &mut sequence).and_then(|c| match c {
                os::clipboard::Clip::Text(t) => plain(StashKind::Text(t)),
                os::clipboard::Clip::Files(f) => plain(StashKind::Files(f)),
                os::clipboard::Clip::Image(p) => keep_picture(&p, None, shot()),
                os::clipboard::Clip::Png(b) => keep_picture(&os::image::decode(&b, 0).ok()?, Some(&b), shot()),
            });
            if let Some(c) = c {
                link.send(Msg::Copied(c));
            }
        }
    });
    tx
}
/// Keep pictures that came as the bytes of a file. Whatever cannot be read is left out.
pub fn bring(link: &Link, pictures: Vec<Vec<u8>>, text: Option<String>) {
    let link = link.clone();
    thread("bring", move || {
        let one = |b: &Vec<u8>| {
            let png = b.starts_with(b"\x89PNG").then_some(&b[..]);
            // Never a screenshot, whatever was pressed a moment ago.
            keep_picture(&os::image::decode(b, 0).ok()?, png, false)
        };
        link.send(Msg::Brought(pictures.iter().filter_map(one).collect(), text));
    });
}
/// The longer side of a picture that is looked at closely.
pub const BIG: u32 = 720;
/// Save a picture that was copied. It gets a name that says something wherever it is dragged to, in a
/// folder of its own.
fn keep_picture(p: &Pixels, png: Option<&[u8]>, shot: bool) -> Option<Copied> {
    let dir = data_dir().join("stash");
    // The same picture gets the same name, so copying it twice keeps it once.
    let sum = p.bgra.as_chunks::<8>().0.iter().fold(p.w as u64 * 31 + p.h as u64, |h, c| (h.rotate_left(5) ^ u64::from_le_bytes(*c)).wrapping_mul(0x517c_c1b7_2722_0a95));
    let own = dir.join(format!("{sum:016x}"));
    // Versions before 0.4 had no folders.
    let old = own.with_extension("png");
    let there = || std::fs::read_dir(&own).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "png"));
    let path = Some(old).filter(|o| o.exists()).or_else(there).unwrap_or_else(|| {
        let what = if shot { tr("Screenshot") } else { tr("Picture") };
        own.join(format!("{what} {}.png", date::stamp(os::util::local_now())))
    });
    let bytes = match os::vault::read(&path) {
        Ok(b) => b.len(),
        // Not there yet, or sealed with a key that is gone.
        Err(_) => {
            let b = png.map_or_else(|| os::image::png(p), |b| Ok(b.to_vec())).ok()?;
            let n = b.len();
            smooth_core::store::write_atomic(&path, &os::vault::seal(b)).ok()?;
            n
        }
    };
    let k = (BIG as f32 / p.w.max(p.h) as f32).min(1.0);
    Some(Copied {
        picture: Some(Picture { w: p.w, h: p.h, bytes: bytes as u64, shot }),
        small: shot.then(|| p.shrink((p.w as f32 * k) as u32, (p.h as f32 * k) as u32)),
        kind: StashKind::Image(path.to_string_lossy().into_owned()),
    })
}

pub fn reads(link: &Link) {
    let link = link.clone();
    thread("reads", move || link.send(Msg::Reads(os::ocr::ready())));
}
pub fn words(link: &Link, path: String) {
    let link = link.clone();
    thread("words", move || link.send(Msg::Words(os::ocr::read(&path).map(|l| read_text(&l)).map_err(|e| e.message()))));
}

/// Measures the computer when asked. `None`: nobody looks any more.
pub fn stats(link: &Link) -> Sender<Option<os::stats::Ask>> {
    let (tx, rx) = channel::<Option<os::stats::Ask>>();
    let link = link.clone();
    thread("stats", move || {
        let mut s = os::stats::Sampler::default();
        while let Ok(mut ask) = rx.recv() {
            while let Ok(next) = rx.try_recv() {
                ask = next;
            }
            let Some(ask) = ask else {
                s.rest();
                continue;
            };
            let now = s.sample(&ask);
            let list = match &ask.top {
                Some((by, windows)) => Some(s.top(6, *by, windows)),
                None => {
                    s.clear_top();
                    None
                }
            };
            link.send(Msg::Stats(now, list));
        }
    });
    tx
}

static APPS: AtomicU64 = AtomicU64::new(0);
/// `folders`: also those of the Start menu.
pub fn apps(link: &Link, folders: bool) {
    let link = link.clone();
    let turn = APPS.fetch_add(1, SeqCst) + 1;
    thread("apps", move || {
        // Quick to read, so the bar does not wait for the list of apps to have its pins.
        link.send(Msg::Pins(os::apps::taskbar_pins()));
        let mut v = os::apps::installed();
        if folders {
            os::apps::sort_into_folders(&mut v);
        }
        let games = os::apps::steam();
        fn key(a: &os::apps::App) -> (&str, &str) {
            (&a.id, &a.name)
        }
        let shortcuts = smooth_core::tasks::steam_shortcuts(v.iter().map(key), games.iter().map(key));
        for (g, shortcut) in games.into_iter().zip(shortcuts) {
            // Keep the Start shortcut and let the manifest supply the game folder.
            if let Some(i) = shortcut {
                let a = &mut v[i];
                if a.id == g.id && a.place.is_empty() {
                    a.place = g.place;
                }
            } else {
                v.push(g);
            }
        }
        v.sort_by_cached_key(|a| smooth_core::search::plain(&a.name));
        // A newer scan has started in the meantime.
        if APPS.load(SeqCst) == turn {
            link.send(Msg::Apps(v));
        }
    });
}
pub fn drives(link: &Link) {
    let link = link.clone();
    thread("drives", move || link.send(Msg::Drives(os::drives::list())));
}
pub fn eject(link: &Link, d: os::drives::Drive) {
    let link = link.clone();
    thread("eject", move || {
        let done = os::drives::eject(&d);
        link.send(Msg::Ejected(d, done));
    });
}
/// Remove an app, and tell when it is gone. An uninstaller asks questions and starts others to do the
/// work, so what counts is the list of Windows. After ten minutes nobody waits any more.
pub fn uninstall(link: &Link, a: os::apps::App) {
    let link = link.clone();
    thread("uninstall", move || {
        let there = || match &a.remove {
            Remove::Entry(e) => os::apps::listed(e),
            Remove::Steam(_) => os::apps::steam().iter().any(|g| g.id == a.id),
            _ => false,
        };
        let done = match os::apps::uninstall(&a.remove) {
            Ok(false) => return,
            Ok(true) => {
                let mut turns = 0;
                while there() {
                    turns += 1;
                    if turns > 300 {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
                Ok(())
            }
            Err(e) => Err(e),
        };
        link.send(Msg::Uninstalled(a.id, a.name, done));
    });
}
pub fn describe(link: &Link, exe: String) {
    let link = link.clone();
    thread("name", move || {
        let name = os::wins::describe(&exe);
        link.send(Msg::Name(exe, name));
    });
}
/// Ask Windows what is pinned in its Start menu.
pub fn start_pins(link: &Link) {
    let link = link.clone();
    thread("start-pins", move || link.send(Msg::StartPins(os::apps::start_pins())));
}
pub fn recent(link: &Link) {
    let link = link.clone();
    thread("recent", move || link.send(Msg::Recent(os::apps::recent(crate::views::start::FILES))));
}
pub fn documents(link: &Link, id: String) {
    let (link, turn) = (link.clone(), DOCUMENTS.next());
    thread("documents", move || link.send(Msg::Documents(turn, os::jumps::recent(&id))));
}
/// Without this one, and with the next in its place.
pub fn forget_recent(link: &Link, path: String) {
    let link = link.clone();
    thread("recent", move || {
        os::apps::forget_recent(&path);
        link.send(Msg::Recent(os::apps::recent(crate::views::start::FILES)))
    });
}
pub fn wallpapers(link: &Link) {
    let link = link.clone();
    thread("wallpapers", move || link.send(Msg::Wallpapers(os::wallpaper::choices(60))));
}

static QUERY: AtomicU64 = AtomicU64::new(0);
/// `everything`: ask the program of that name first, if it runs.
pub fn files(link: &Link, query: String, everything: bool) {
    let link = link.clone();
    let turn = QUERY.fetch_add(1, SeqCst) + 1;
    thread("files", move || {
        const MAX: usize = 8;
        // Something else may be typed in the meantime.
        let current = || QUERY.load(SeqCst) == turn;
        if let Some(hits) = everything.then(|| os::files::everything(&query, MAX)).flatten() {
            if current() {
                link.send(Msg::Files(query, hits));
            }
            return;
        }
        let mut hits = os::files::search(&query, MAX).unwrap_or_default();
        if current() {
            link.send(Msg::Files(query.clone(), hits.clone()));
        }
        if hits.len() < MAX && current() {
            let more = os::files::elsewhere(&query, MAX - hits.len());
            if !more.is_empty() && current() {
                hits.extend(more);
                link.send(Msg::Files(query, hits));
            }
        }
    });
}

pub fn weather(link: &Link, t: &Town, air: bool) {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,weather_code,precipitation_probability,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,uv_index_max,sunrise,sunset&timezone=auto&forecast_days=7",
        t.lat, t.lon
    );
    let air = air.then(|| format!("https://air-quality-api.open-meteo.com/v1/air-quality?latitude={:.3}&longitude={:.3}&current=european_aqi,us_aqi", t.lat, t.lon));
    let (link, turn) = (link.clone(), WEATHER.next());
    thread("weather", move || {
        let mut w = os::web::get(&url).ok().and_then(|j| feeds::weather(&j));
        if let (Some(w), Some(air)) = (&mut w, air) {
            w.air = os::web::get(&air).ok().and_then(|j| feeds::air(&j));
        }
        link.send(Msg::Weather(turn, w))
    });
}
pub fn songs(link: &Link, key: String, url: String) {
    let link = link.clone();
    thread("lyrics", move || {
        let found = match os::web::get(&url) {
            Ok(j) => Some(lyrics::songs(&j)),
            Err(e) if os::web::missing(&e) => Some(vec![]),
            Err(_) => None,
        };
        link.send(Msg::Songs(key, found))
    });
}
pub fn towns(link: &Link, name: &str) {
    // It knows `zh`, but not `zh-tw`.
    let lang = smooth_core::i18n::language_code().split('-').next().unwrap_or("en");
    let (link, turn, names) = (link.clone(), TOWNS.next(), feeds::town_names(name));
    thread("towns", move || {
        let ask = |name: &String| {
            let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=50&language={lang}&name={}", smooth_core::search::encode(name));
            Some(feeds::towns(&os::web::get(&url).ok()?, name)).filter(|t| !t.is_empty())
        };
        link.send(Msg::Towns(turn, names.iter().find_map(ask).unwrap_or_default()));
    });
}
pub fn here(link: &Link) {
    let (link, turn) = (link.clone(), TOWNS.next());
    thread("here", move || link.send(Msg::Here(turn, os::place::here().ok())));
}
/// Calendars from last year to next year; a calendar that cannot be fetched keeps its last copy.
pub fn calendars(link: &Link, urls: Vec<String>) {
    // Many years of appointments can be longer than other documents.
    const LARGEST: usize = 32 << 20;
    let (link, turn) = (link.clone(), CALENDARS.next());
    thread("calendars", move || {
        let today = Date::of(os::util::local_now());
        let dir = data_dir().join("calendars");
        let _ = std::fs::create_dir_all(&dir);
        let mut all = vec![];
        for u in &urls {
            let local = std::path::Path::new(u).is_file();
            let copy = dir.join(format!("{:016x}.ics", hash(u)));
            let text = if local {
                ics::read_file(std::path::Path::new(u), LARGEST).unwrap_or_default()
            } else {
                match os::web::get_up_to(u, LARGEST) {
                    Ok(t) if ics::whole(&t) => {
                        let _ = smooth_core::store::write_atomic(&copy, t.as_bytes());
                        t
                    }
                    _ => std::fs::read_to_string(&copy).unwrap_or_default(),
                }
            };
            all.extend(ics::events(&text, today.add(-60), today.add(370), &to_local));
        }
        all.sort_by_key(|e| e.start);
        link.send(Msg::Events(turn, all));
    });
}

/// Earlier versions could sign in to Google. What that left on this PC goes.
pub fn google_over() {
    thread("google", || {
        os::vault::forget("calendar-google");
        os::vault::forget("calendar-google-client");
        let _ = std::fs::remove_file(data_dir().join("calendars").join("google.json"));
    });
}
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn github(link: &Link, user: &str) {
    if user.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return;
    }
    let url = format!("https://github.com/users/{user}/contributions");
    let (link, turn) = (link.clone(), GITHUB.next());
    thread("github", move || {
        if let Ok(t) = os::web::get(&url) {
            link.send(Msg::Github(turn, feeds::contributions(&t)));
        }
    });
}

/// Where the status line command leaves what Claude Code told it about an account; the usual one has no name.
pub fn claude_file(account: &str) -> PathBuf {
    data_dir().join(if account.is_empty() { "claude.json".into() } else { format!("claude-{account}.json") })
}
fn age(p: &Path) -> Option<i64> {
    Some(p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)
}
/// A service whose own program is asked in the background, without a window and at no cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Service {
    /// Only to sign in: `limits.rs` asks it.
    Claude,
    Grok,
    Antigravity,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Missing,
    /// It gave no answer, which nearly always means that nobody is signed in.
    Silent,
    /// Somebody is, but there are no limits we understand.
    Strange,
    Known,
}
impl Service {
    pub const ALL: [Service; 2] = [Service::Grok, Service::Antigravity];
    pub fn name(self) -> &'static str {
        match self {
            Service::Claude => "Claude",
            Service::Grok => "Grok",
            Service::Antigravity => "Antigravity",
        }
    }
    pub fn on(self, c: &smooth_core::config::Ai) -> bool {
        match self {
            Service::Claude => c.claude,
            Service::Grok => c.grok,
            Service::Antigravity => c.antigravity,
        }
    }
    /// The package winget knows.
    pub fn package(self) -> &'static str {
        match self {
            Service::Claude => "Anthropic.ClaudeCode",
            Service::Grok => "xAI.GrokBuild",
            Service::Antigravity => "Google.AntigravityCLI",
        }
    }
    fn program(self) -> Option<PathBuf> {
        match self {
            Service::Claude => os::run::find(&["claude.exe", "claude.cmd"]).or_else(claude_of_desktop),
            Service::Grok => os::run::find(&["grok.exe", "grok.cmd"]),
            Service::Antigravity => os::run::find(&["agy.exe", "agy.cmd"]),
        }
    }
    /// What signs in; Antigravity does so whenever it starts.
    fn door(self) -> &'static [&'static str] {
        match self {
            Service::Claude => &["auth", "login"],
            Service::Grok => &["login"],
            Service::Antigravity => &[],
        }
    }
    fn ask(self) -> (Asked, Option<Plan>) {
        let Some(program) = self.program() else { return (Asked::Missing, None) };
        // An empty folder: nothing in it that the program could read.
        let dir = data_dir().join("quiet");
        let _ = std::fs::create_dir_all(&dir);
        let start = |args: &[&str]| {
            let mut c = Command::new(&program);
            c.args(args).current_dir(&dir);
            c
        };
        let get = |args: &[&str]| match os::run::output(&mut start(args), 40) {
            Said::Text(t) => Some(t),
            _ => None,
        };
        let now = os::util::now();
        let plan = match self {
            Service::Claude => None,
            Service::Grok => {
                let said = os::run::talk(&mut start(&["agent", "stdio"]), GROK, 40, |l| l.replace(' ', "").contains("\"id\":2"));
                match said {
                    Said::Text(t) if t.contains("\"error\"") => None,
                    Said::Text(t) => match usage::grok(&t, now) {
                        None => return (Asked::Strange, None),
                        plan => plan,
                    },
                    _ => None,
                }
            }
            Service::Antigravity => {
                let said = [&["usage", "--json"][..], &["-p", "/usage", "--output-format", "json"]].into_iter().filter_map(get).collect::<Vec<_>>();
                match said.iter().find_map(|t| usage::antigravity(t, now)) {
                    None if !said.is_empty() => return (Asked::Strange, None),
                    plan => plan,
                }
            }
        };
        (if plan.is_some() { Asked::Known } else { Asked::Silent }, plan)
    }
    /// What it said last, without asking.
    fn known(self) -> Option<(Asked, Option<Plan>)> {
        KEPT[self as usize].try_lock().ok()?.as_ref().map(|k| (k.1, k.2.clone()))
    }
    /// Asked again after ten minutes, or two if there was no answer. `true` if that brought something new.
    fn limits(self) -> bool {
        let mut kept = KEPT[self as usize].lock().unwrap_or_else(|e| e.into_inner());
        if kept.as_ref().is_some_and(|k| k.0.elapsed().as_secs() < if k.1 == Asked::Known { 590 } else { 115 }) {
            return false;
        }
        let (how, plan) = self.ask();
        *kept = Some((Instant::now(), how, plan));
        true
    }
}
const GROK: &str =
    concat!(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{}}}"#, "\n", r#"{"jsonrpc":"2.0","id":2,"method":"_x.ai/billing","params":{}}"#, "\n");
type Kept = Mutex<Option<(Instant, Asked, Option<Plan>)>>;
static KEPT: [Kept; 3] = [const { Mutex::new(None) }; 3];

/// The desktop app of Claude brings Claude Code along, in a folder for each version.
fn claude_of_desktop() -> Option<PathBuf> {
    let var = |v: &str| std::env::var_os(v).map(PathBuf::from);
    let store = std::fs::read_dir(var("LOCALAPPDATA")?.join("Packages")).into_iter().flatten().flatten();
    let store = store.filter(|e| e.file_name().to_string_lossy().starts_with("Claude")).map(|e| e.path().join(r"LocalCache\Roaming"));
    let all = var("APPDATA").into_iter().chain(store).filter_map(|d| std::fs::read_dir(d.join(r"Claude\claude-code")).ok()).flatten().flatten();
    let all = all.map(|e| e.path().join("claude.exe")).filter(|p| p.is_file());
    all.max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}
/// Opens a window in which the program signs in, and waits for its end.
pub fn log_in(link: &Link, s: Service) {
    let link = link.clone();
    thread("sign in", move || {
        let done = match s.program() {
            Some(p) => os::run::console(Command::new(p).args(s.door())).map(drop).map_err(|e| e.to_string()),
            None => Err(tr("The program is gone").to_string()),
        };
        *KEPT[s as usize].lock().unwrap_or_else(|e| e.into_inner()) = None;
        link.send(Msg::Got(s.package(), done));
    });
}
/// Installs a program with winget, in a window that shows how it goes: it may have a question,
/// and Windows only asks for permission in front of a window.
pub fn install(link: &Link, package: &'static str) {
    let link = link.clone();
    thread("install", move || {
        let done = match os::run::find(&["winget.exe"]) {
            None => Err(tr("winget is not on this PC; it comes with “App Installer” from the Microsoft Store").to_string()),
            Some(w) => match os::run::console(Command::new(w).args(["install", "--id", package, "--exact", "--source", "winget"])).map(|c| c as u32) {
                // The last two: it is there already.
                Ok(0 | 0x8A15_002B | 0x8A15_0061) => Ok(()),
                Ok(code) => Err(format!("{} ({code:#x})", tr("The installation did not finish"))),
                Err(e) => Err(e.to_string()),
            },
        };
        for k in &KEPT {
            *k.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        link.send(Msg::Got(package, done));
    });
}

/// What the search for limits came upon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// Those of our own that were asked in the background.
    pub services: Vec<(Service, Asked)>,
    /// A change to local sign-in state can mean a different account.
    pub codex_since: Option<i64>,
    /// Accounts T3 Code knows; `None` when it is not on this PC.
    pub t3: Option<usize>,
    /// The same for Orca.
    pub orca: Option<usize>,
    /// The Claude app writes its limits down here.
    pub claude: bool,
    /// Accounts in each source of one's own.
    pub own: Vec<usize>,
    /// GitHub Copilot has been used on this PC, and OpenCode.
    pub copilot: bool,
    pub opencode: bool,
    /// What came of asking Claude Code and Codex.
    pub asked: [Outcome; 2],
}

pub fn agents(link: &Link, by: Maker) {
    let link = link.clone();
    thread("agents", move || {
        let (all, files) = match by {
            Maker::T3 => (os::agents::root().and_then(|r| os::agents::read(&r)).map(|r| smooth_core::agents::agents(&r, by)), vec![]),
            Maker::OpenCode => (os::opencode::database().and_then(|f| os::opencode::read(&f)).map(|r| smooth_core::agents::agents(&r, by)), vec![]),
            Maker::Copilot => os::copilot::root().map(|r| os::copilot::read(&r)).map_or((None, vec![]), |(all, files)| (Some(all), files)),
        };
        link.send(Msg::Agents(by, all, files));
    });
}
/// Tells the limits, and asks the programs themselves if what they left is old and somebody would see the answer.
pub fn limits(link: &Link, cfg: &Ai, by: Audience) {
    let (link, cfg) = (link.clone(), cfg.clone());
    thread("limits", move || {
        let Some((all, found)) = read_limits(&cfg) else { return };
        let seen = |id: &str| all.iter().find(|p| p.id == id).map(|p| p.seen);
        let asks = [(Who::Claude, cfg.claude && cfg.ask_claude, seen("claude")), (Who::Codex, cfg.codex && cfg.ask_codex, seen("codex"))];
        // Nobody waits for the answers.
        link.send(Msg::Limits(all, found));
        let mut new = false;
        for (who, wanted, seen) in asks {
            if wanted {
                new |= ask::ask(who, seen, by);
            } else {
                ask::forget(who);
            }
        }
        // Each takes some seconds, so all at once.
        new |= std::thread::scope(|t| {
            let all: Vec<_> = Service::ALL.into_iter().filter(|s| s.on(&cfg)).map(|s| t.spawn(move || s.limits())).collect();
            all.into_iter().any(|h| h.join().unwrap_or(false))
        });
        if new {
            link.send(Msg::MoreLimits);
        }
    });
}
/// Reads the limits the tools left on this computer, and whatever else the settings name. `None` if somebody signed in meanwhile.
fn read_limits(cfg: &Ai) -> Option<(Vec<Plan>, Found)> {
    let app = claude_app_file();
    let claude = app.is_some();
    let mut all = vec![];
    if cfg.claude {
        // An account nobody has used for a month is probably gone.
        let recent = os::util::now() - 30 * 86400;
        let told = smooth_core::store::claude_files(&data_dir()).into_iter().filter_map(|(account, f)| usage::claude_of(&account, &os::util::read(&f)?, age(&f)?));
        all.extend(told.filter(|p| p.id == "claude" || p.seen > recent));
        all.extend(app.and_then(claude_app));
        all.extend(ask::known(Who::Claude).0.filter(|_| cfg.ask_claude));
    }
    let home = cfg.codex.then(codex_home).flatten();
    let since = || age(&home.as_ref()?.join("auth.json"));
    let codex_since = since();
    if let Some(home) = &home {
        all.extend(codex(home.join("sessions"), codex_since));
        let (asked, _) = ask::known(Who::Codex);
        if asked.as_ref().is_some_and(|p| codex_since.is_some_and(|t| p.seen < t)) {
            ask::forget(Who::Codex);
        } else {
            all.extend(asked.filter(|_| cfg.ask_codex));
        }
    }
    let files = os::agents::limits(cfg.t3);
    let mut t3: Vec<Plan> = files.iter().flatten().filter_map(|t| usage::t3(t)).collect();
    // It reads all accounts together, so one that stayed behind was removed there.
    let newest = t3.iter().map(|p| p.seen).max().unwrap_or(0);
    t3.retain(|p| p.seen > newest - 86400);
    let orca = orca_file().map(|f| if cfg.orca { orca(f) } else { vec![] });
    let mut found = Found {
        services: vec![],
        codex_since,
        t3: files.map(|_| t3.len()),
        orca: orca.as_ref().map(Vec::len),
        claude,
        own: vec![],
        copilot: os::copilot::root().is_some(),
        opencode: os::opencode::database().is_some(),
        asked: [Who::Claude, Who::Codex].map(|w| ask::known(w).1),
    };
    for (s, (how, plan)) in Service::ALL.into_iter().filter(|s| s.on(cfg)).filter_map(|s| Some((s, s.known()?))) {
        found.services.push((s, how));
        all.extend(plan);
    }
    all.extend(t3);
    all.extend(orca.into_iter().flatten());
    for s in &cfg.sources {
        let own = match s.starts_with("https://") {
            true => usage::own(&fetched(s), s, os::util::now()),
            false => os::util::read(s).map(|t| usage::own(&t, s, age(s.as_ref()).unwrap_or(0))).unwrap_or_default(),
        };
        found.own.push(own.len());
        all.extend(own);
    }
    // A slow custom source may have kept this worker alive across an account switch.
    (since() == codex_since).then(|| (usage::in_order(usage::merge(all)), found))
}
/// Tells when a file with limits of one's own changes, for as long as the answer is kept. Others may be written all the time next to it.
pub fn watch_source(link: &Link, path: &str) -> Option<os::files::Watch> {
    let (link, path) = (link.clone(), PathBuf::from(path));
    let dir = path.parent()?.to_path_buf();
    let written = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    let mut last = written(&path);
    os::files::watch(&dir, move || {
        let now = written(&path);
        if now != std::mem::replace(&mut last, now) {
            link.send(Msg::MoreLimits);
        }
    })
}
/// A page that was asked for before.
struct Page {
    url: String,
    text: String,
    /// When it came. `None` while somebody is still waiting for it.
    at: Option<Instant>,
}
/// A page, asked for at most every five minutes.
fn fetched(url: &str) -> String {
    static KEPT: Mutex<Vec<Page>> = Mutex::new(vec![]);
    kept(&KEPT, url, || os::web::get(url).unwrap_or_default())
}
/// Nobody waits for a page that somebody else is fetching: a server may take very long, and the other limits have nothing to do with it.
fn kept(pages: &Mutex<Vec<Page>>, url: &str, get: impl FnOnce() -> String) -> String {
    {
        let mut pages = pages.lock().unwrap();
        match pages.iter_mut().find(|p| p.url == url) {
            Some(p) if p.at.is_none_or(|t| t.elapsed().as_secs() < 290) => return p.text.clone(),
            Some(p) => p.at = None,
            None => pages.push(Page { url: url.into(), text: String::new(), at: None }),
        }
    }
    let text = get();
    if let Some(p) = pages.lock().unwrap().iter_mut().find(|p| p.url == url) {
        (p.text, p.at) = (text.clone(), Some(Instant::now()));
    }
    text
}
type Dated = (std::time::SystemTime, PathBuf);
fn orca_file() -> Option<Dated> {
    let f = PathBuf::from(std::env::var_os("APPDATA")?).join(r"orca\orca-usage-readings.json");
    Some((f.metadata().ok()?.modified().ok()?, f))
}
/// It keeps many readings, so they are only gone through again when there are new ones.
fn orca(f: Dated) -> Vec<Plan> {
    static KEPT: Mutex<Option<(Dated, Vec<Plan>)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap();
    match &*kept {
        Some((of, plans)) if *of == f => plans.clone(),
        _ => {
            let plans = os::util::read(&f.1).map(|t| usage::orca(&t)).unwrap_or_default();
            kept.insert((f, plans)).1.clone()
        }
    }
}
/// In the folder of the Claude app: there is one for each edition of it, including MSIX packages.
fn claude_app_file() -> Option<Dated> {
    let dir = |v: &str| std::env::var_os(v).map(PathBuf::from);
    claude_app_file_in(dir("LOCALAPPDATA").as_deref(), dir("APPDATA").as_deref())
}
fn claude_app_file_in(local: Option<&Path>, roaming: Option<&Path>) -> Option<Dated> {
    const NAME: &str = "plan-usage-history.json";
    let editions = local.into_iter().flat_map(|d| std::fs::read_dir(d.join("Claude-Data")).into_iter().flatten().flatten().map(|e| e.path()));
    let msix = local.into_iter().flat_map(|d| {
        std::fs::read_dir(d.join("Packages"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().starts_with("claude_"))
            .map(|e| e.path().join(r"LocalCache\Roaming\Claude"))
    });
    let files = editions.chain(msix).chain(roaming.map(|d| d.join("Claude"))).map(|d| d.join(NAME));
    files.filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f))).max_by_key(|f| f.0)
}
fn claude_app(f: Dated) -> Option<Plan> {
    // It is written a few times an hour and looked at more often.
    static KEPT: Mutex<Option<(Dated, String)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap();
    if kept.as_ref().is_none_or(|k| k.0 != f) {
        let text = os::util::read(&f.1)?;
        *kept = Some((f, text));
    }
    usage::claude_app(&kept.as_ref()?.1, os::util::now())
}
fn codex_home() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME").filter(|p| !p.is_empty()).map(PathBuf::from).or_else(|| Some(PathBuf::from(std::env::var_os("USERPROFILE")?).join(".codex")))
}
fn codex(root: PathBuf, since: Option<i64>) -> Option<Plan> {
    use std::io::{Read, Seek, SeekFrom};
    // Year, month, day: the newest folders are the last ones by name.
    let newest = |p: &PathBuf| {
        let mut v: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v.reverse();
        v
    };
    let days = newest(&root).into_iter().take(2).flat_map(|y| newest(&y).into_iter().take(2)).flat_map(|m| newest(&m).into_iter().take(4));
    let mut files: Vec<_> = days.take(6).flat_map(|d| newest(&d)).filter_map(|f| Some((age(&f)?, f))).collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    files.truncate(12);
    // Nothing has to be read again while none of them has grown.
    type Seen = (Option<i64>, Vec<(PathBuf, u64)>);
    static KEPT: Mutex<Option<(Seen, Option<Plan>)>> = Mutex::new(None);
    let seen = (since, files.iter().map(|(_, f)| (f.clone(), f.metadata().map_or(0, |m| m.len()))).collect());
    let mut kept = KEPT.lock().unwrap();
    if let Some((_, plan)) = kept.as_ref().filter(|k| k.0 == seen) {
        return plan.clone();
    }
    let plan = usage::newest_codex(&files, since, |f| {
        // The limits are repeated all the time, so the end of the file is enough.
        let mut f = std::fs::File::open(f).ok()?;
        let len = f.metadata().ok()?.len();
        f.seek(SeekFrom::Start(len.saturating_sub(512 << 10))).ok()?;
        let mut b = vec![];
        f.take(512 << 10).read_to_end(&mut b).ok()?;
        Some(b)
    });
    *kept = Some((seen, plan.clone()));
    plan
}

static LOOK: AtomicU64 = AtomicU64::new(0);
/// The longer side of the small picture of a desktop.
const SMALL: f32 = 480.0;
/// `screens`: all with a bar, the main one first, as id, x, y, width, height. `blur`: whether the glass needs pictures too.
pub fn wallpaper(link: &Link, screens: Vec<(isize, i32, i32, i32, i32)>, blur: bool) {
    let link = link.clone();
    let turn = LOOK.fetch_add(1, SeqCst) + 1;
    thread("wallpaper", move || {
        let (mut small, mut accent, mut blurred) = (vec![], None, vec![]);
        for (id, x, y, w, h) in screens {
            let now = os::wallpaper::current(x + w / 2, y + h / 2);
            let k = SMALL / w.max(h).max(1) as f32;
            let p = os::wallpaper::pixels(&now, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
            if small.is_empty() {
                accent = smooth_core::color::accent(&p.rgba());
            }
            small.push((id, p));
            if blur {
                let mut p = os::wallpaper::pixels(&now, (w / 8).max(1) as u32, (h / 8).max(1) as u32);
                p.blur(9);
                blurred.push((id, p));
            }
        }
        // Drop the result if a newer check has started.
        if LOOK.load(SeqCst) == turn {
            link.send(Msg::Wallpaper(small, accent, blurred));
        }
    });
}

/// Let the user choose a picture for an app.
pub fn choose_icon(link: &Link, id: String) {
    let link = link.clone();
    thread("icon", move || {
        if let Some(p) = crate::pick::picture() {
            link.send(os::image::load(&p, 16).map_or_else(|e| Msg::Kept(Err(e.message())), |_| Msg::ChosenIcon(id, p)));
        }
    });
}

// Models.

/// What is wrong with an address or a key, in words.
pub fn wrong(b: llm::Bad) -> &'static str {
    match b {
        llm::Bad::Address => tr("That is not a complete address. It begins with https:// or, for this PC, http://"),
        llm::Bad::Open => tr("Over the internet only https:// is safe"),
        llm::Bad::Key => tr("There is something in the key that does not belong there"),
    }
}
fn call(r: Result<llm::Request, llm::Bad>) -> Result<String, String> {
    let r = r.map_err(|b| wrong(b).to_string())?;
    match web::call(&r) {
        Ok((200, text)) => Ok(text),
        Ok((code, text)) => Err(llm::trouble(code, &text)),
        Err(e) => Err(format!("{} ({})", tr("Nobody answers there"), e.message().trim())),
    }
}
fn codex_ready() -> Result<(), String> {
    match codex::signed_in() {
        Some(true) => Ok(()),
        Some(false) => Err(tr("Codex is not signed in. Run “codex login” in a terminal").into()),
        None => Err(tr("Codex is not on this PC").into()),
    }
}
/// The longer side of a picture that is sent; larger ones only cost more.
const SEEN: u32 = 1568;
/// How fast a model at home was last time.
static PACE: Mutex<Option<f32>> = Mutex::new(None);
fn talk(e: &Endpoint, key: &str, text: &str) -> Result<String, String> {
    say(e, key, &[llm::Turn { mine: true, text: text.into() }], None)
}
fn say(e: &Endpoint, key: &str, turns: &[llm::Turn], picture: Option<&str>) -> Result<String, String> {
    let nothing = || tr("The model gave no answer").to_string();
    if e.provider == Provider::Codex {
        codex_ready()?;
        // It takes one text, so the conversation is written down for it.
        let text = match turns {
            [one] => one.text.clone(),
            all => all.iter().map(|t| format!("{}: {}\n\n", if t.mine { "User" } else { "You" }, t.text)).collect(),
        };
        return codex::ask(&e.model, &text, picture.map(std::path::Path::new)).filter(|s| !s.trim().is_empty()).ok_or_else(nothing);
    }
    let png = match picture {
        Some(p) => Some(small_png(p).ok_or_else(|| tr("The picture is gone").to_string())?),
        None => None,
    };
    let began = Instant::now();
    let said = call(llm::chat(e, key, turns, png.as_deref()))?;
    if let Some(n) = llm::written(&said).filter(|_| llm::at_home(e)) {
        *PACE.lock().unwrap() = Some(n as f32 / began.elapsed().as_secs_f32().max(0.001));
    }
    llm::answer(e.provider, &said).filter(|s| !s.is_empty()).ok_or_else(nothing)
}
/// A picture as a PNG that is not larger than need be.
fn small_png(path: &str) -> Option<Vec<u8>> {
    let p = os::image::load(path, SEEN).ok()?;
    let file = std::env::temp_dir().join(format!("smooth-{}-{}.png", std::process::id(), os::util::now()));
    os::image::save_png(&file, &p).ok()?;
    let png = std::fs::read(&file).ok();
    let _ = std::fs::remove_file(&file);
    png
}
/// Go on with a conversation.
pub fn converse(link: &Link, run: u64, e: Endpoint, turns: Vec<llm::Turn>, picture: Option<String>) {
    let link = link.clone();
    thread("ask", move || {
        let key = smooth_platform::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Said(run, say(&e, &key, &turns, picture.as_deref())));
    });
}
/// See whether an address answers and what models it has, or, with `ask`, whether the model does.
pub fn test_model(link: &Link, run: u64, e: Endpoint, key: String, ask: bool) {
    let link = link.clone();
    thread("model", move || {
        let r = if ask {
            talk(&e, &key, "Reply with one short friendly sentence.").map(|s| (s.chars().take(200).collect::<String>().replace(['\r', '\n'], " "), None))
        } else if e.provider == Provider::Codex {
            codex_ready().map(|_| (tr("Codex is signed in").to_string(), None))
        } else {
            call(llm::list(&e, &key)).and_then(|t| {
                let m = llm::models(&t).ok_or_else(|| tr("Something answers, but not a list of models. Is the address complete?").to_string())?;
                Ok((plural(m.len() as u64, "model", "models"), Some(m)))
            })
        };
        link.send(Msg::Tested(run, r));
    });
}
/// Ask which apps belong into a folder. `apps`: ids and names.
pub fn sort_out(link: &Link, folder: usize, words: String, e: Endpoint, apps: Vec<(String, String)>) {
    let link = link.clone();
    thread("sort", move || {
        let r = picks(&e, &words, apps);
        link.send(Msg::Sorted(folder, words, r));
    });
}
/// Let a model say which apps nobody needs in a list.
pub fn rare(link: &Link, e: Endpoint, apps: Vec<(String, String)>) {
    const WORDS: &str = "Things people hardly ever open from the Start menu: settings and maintenance tools, configuration helpers, updaters, drivers, command prompts, tools for databases or developers that come along with something else. Not games, browsers, office, chat, music, creative or AI apps";
    let link = link.clone();
    thread("sort", move || link.send(Msg::Rare(picks(&e, WORDS, apps))));
}
fn picks(e: &Endpoint, words: &str, apps: Vec<(String, String)>) -> Result<Vec<String>, String> {
    let names: Vec<&str> = apps.iter().map(|a| a.1.as_str()).collect();
    let key = smooth_platform::vault::get(&e.id).unwrap_or_default();
    let said = talk(e, &key, &llm::sort_out(words, &names))?;
    let picked = llm::picked(&said, apps.len()).ok_or_else(|| tr("The model answered, but not with a list. Another one may do better").to_string())?;
    Ok(picked.into_iter().map(|i| apps[i].0.clone()).collect())
}

// What the user makes.

/// Ask for the value of a pill. `run`: it is still being made. Without a key the saved one is used.
pub fn own(link: &Link, o: Own, key: Option<String>, run: Option<u64>) {
    let link = link.clone();
    thread("own", move || {
        let r = own_value(&o, key);
        link.send(match run {
            Some(n) => Msg::Tried(n, r),
            None => Msg::Own(o.id, r),
        });
    });
}
fn own_value(o: &Own, key: Option<String>) -> Result<String, String> {
    let text = if own::script(o) {
        match os::run::script(&o.from, 20) {
            os::run::Said::Text(t) => t,
            os::run::Said::Missing => return Err(tr("There is no such file").into()),
            os::run::Said::Failed => return Err(tr("The script ended badly or took too long").into()),
        }
    } else {
        let key = key.or_else(|| os::vault::get(&crate::making::vault_id(o.id))).unwrap_or_default();
        call(own::request(o, &key))?
    };
    own::value(&text, &o.field).ok_or_else(|| tr("An answer came, but this value is not in it").into())
}
/// Let a model make a pill. An address on the internet is tried at once, and the model hears what came
/// of it. A script is never tried here, and nothing at home is asked either.
pub fn make_pill(link: &Link, run: u64, e: Endpoint, words: String) {
    let link = link.clone();
    thread("pill", move || link.send(Msg::Made(run, made(&e, &words))));
}
fn made(e: &Endpoint, words: &str) -> Result<(own::Made, Option<Result<String, String>>), String> {
    let key = os::vault::get(&e.id).unwrap_or_default();
    let language = smooth_core::i18n::language();
    let mut turns = vec![llm::Turn { mine: true, text: own::wish(words, language) }];
    let (mut last, mut heard) = (Err(String::new()), false);
    for _ in 0..3 {
        let said = match say(e, &key, &turns, None) {
            Ok(s) => s,
            Err(t) if turns.len() == 1 => return Err(format!("{} {t}", tr("The model could not be asked:"))),
            Err(_) => break,
        };
        let again = match own::made(&said) {
            Err(Some(why)) if turns.len() == 1 => return Err(why),
            Err(_) => {
                if last.is_err() {
                    let said: String = said.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect();
                    last = Err(format!("{} “{said}…”", tr("The model did not answer with a pill. Try again, or another model. It said:")));
                }
                own::mend("that was not the JSON object", None)
            }
            // What a server answered may have talked the model into it.
            Ok(m) if m.script.is_some() && heard => break,
            Ok(m) if m.script.is_some() || !llm::outside(&m.own.from) => return Ok((m, None)),
            Ok(m) => {
                let came = call(own::request(&m.own, ""));
                let value = came.clone().and_then(|t| own::value(&t, &m.own.field).ok_or_else(|| tr("An answer came, but this value is not in it").into()));
                let Err(trouble) = value else { return Ok((m, Some(value))) };
                last = Ok((m, Some(Err(trouble.clone()))));
                heard |= came.is_ok();
                own::mend(&trouble, came.as_deref().ok())
            }
        };
        turns.extend([llm::Turn { mine: false, text: said }, llm::Turn { mine: true, text: again }]);
    }
    last
}
pub fn choose_script(link: &Link) {
    let link = link.clone();
    thread("script", move || {
        if let Some(p) = crate::pick::script() {
            link.send(Msg::Script(p));
        }
    });
}
pub fn choose_program(link: &Link, n: usize) {
    let link = link.clone();
    thread("program", move || {
        if let Some(p) = crate::pick::program() {
            link.send(Msg::Program(n, p));
        }
    });
}
fn house(r: impl Fn(&str) -> Result<llm::Request, llm::Bad>) -> Result<String, String> {
    let key = os::vault::get(crate::boxes::KEY).unwrap_or_default();
    let r = r(&key).map_err(|b| wrong(b).to_string())?;
    match web::call(&r) {
        Ok((200, text)) => Ok(text),
        Ok((401 | 403, _)) => Err(tr("Home Assistant does not take this key").into()),
        Ok((404, _)) => Err(tr("Home Assistant does not know it").into()),
        Ok((code, text)) => Err(llm::trouble(code, &text)),
        Err(e) => Err(format!("{} ({})", tr("Nobody answers there"), e.message().trim())),
    }
}
pub fn house_all(link: &Link, at: String, run: u64) {
    let link = link.clone();
    thread("house", move || {
        let r = house(|k| boxes::all(&at, k)).and_then(|t| boxes::things(&t).ok_or_else(|| tr("Something answers there, but not Home Assistant").into()));
        link.send(Msg::Things(run, r));
    });
}
/// Whether a thing is on, after pressing it or without.
pub fn house_state(link: &Link, at: String, id: String, press: bool) {
    let link = link.clone();
    thread("house", move || {
        let ask = || {
            if press {
                house(|k| boxes::press(&at, k, &id))?;
                if !boxes::stays(&id) {
                    return Ok(false);
                }
                // A lamp says so a moment later.
                std::thread::sleep(Duration::from_millis(700));
            }
            let text = house(|k| boxes::state(&at, k, &id))?;
            boxes::one(&text).map(|t| t.on).ok_or_else(|| tr("Something answers there, but not Home Assistant").into())
        };
        let r = ask();
        link.send(Msg::Thing(id, press, r));
    });
}
pub fn save_theme(link: &Link, text: String) {
    let link = link.clone();
    thread("theme", move || {
        if let Some(p) = crate::pick::theme(true) {
            link.send(Msg::ThemeSaved(std::fs::write(p, text).map_err(|e| e.to_string())));
        }
    });
}
pub fn open_theme(link: &Link) {
    let link = link.clone();
    thread("theme", move || {
        let Some(p) = crate::pick::theme(false) else { return };
        let mut text = String::new();
        // One byte more than allowed is enough to be turned down.
        let r = std::fs::File::open(p).and_then(|f| f.take(theme::LIMIT as u64 + 1).read_to_string(&mut text));
        link.send(Msg::Theme(r.map(|_| text).map_err(|e| e.to_string())));
    });
}
pub fn wish(link: &Link, e: Endpoint, words: String) {
    let link = link.clone();
    thread("wish", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Theme(talk(&e, &key, &theme::wish(&words))));
    });
}
/// What is loaded at the server on this PC, and how full the graphics card is.
pub fn local(link: &Link, e: Endpoint) {
    let link = link.clone();
    thread("local", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        let r = call(local::look(&e, &key)).and_then(|t| local::loaded(e.provider, &t).ok_or_else(|| tr("The server says it differently from what Smooth knows").into()));
        let (models, trouble) = r.map_or_else(|e| (vec![], Some(e)), |m| (m, None));
        let pace = *PACE.lock().unwrap();
        link.send(Msg::Local(Local { name: e.name, models, trouble, card: os::gpu::memory() }, pace));
    });
}
pub fn stop_model(link: &Link, e: Endpoint, id: String) {
    let link = link.clone();
    thread("stop", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Stopped(call(local::stop(&e, &key, &id)).map(|_| ())));
    });
}

/// Let the user choose a program that stands in for one of Windows.
pub fn choose_tool(link: &Link, t: Tool) {
    let link = link.clone();
    thread("tool", move || {
        if let Some(p) = crate::pick::tool() {
            link.send(Msg::ChosenTool(t, p));
        }
    });
}

/// Write the settings into a file the user chooses.
pub fn keep_settings(link: &Link, cfg: Config) {
    let link = link.clone();
    thread("settings", move || {
        if let Some(p) = crate::pick::settings(true) {
            link.send(Msg::Kept(cfg.save(Path::new(&p)).map_err(|e| e.to_string())));
        }
    });
}
/// Read them from such a file.
pub fn load_settings(link: &Link) {
    let link = link.clone();
    thread("settings", move || {
        if let Some(p) = crate::pick::settings(false) {
            link.send(Msg::Loaded(std::fs::read_to_string(p).ok().and_then(|t| Config::given(&t)).map(Box::new)));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    /// A server that answers so many calls with this, and tells what it was asked.
    fn server(calls: usize, answer: &'static str) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", door.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            (0..calls)
                .map(|_| {
                    let mut s = door.accept().unwrap().0;
                    let mut b = vec![0; 4096];
                    let mut n = 0;
                    // To the end, body included: Windows cuts the line when something is left unread.
                    let whole = |t: &str| {
                        let (head, body) = t.split_once("\r\n\r\n")?;
                        let long = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
                        (body.len() >= long.unwrap_or(0)).then_some(())
                    };
                    while whole(&String::from_utf8_lossy(&b[..n])).is_none() {
                        n += s.read(&mut b[n..]).unwrap();
                    }
                    write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len()).unwrap();
                    String::from_utf8_lossy(&b[..n]).into_owned()
                })
                .collect()
        });
        (at, t)
    }
    #[test]
    fn a_sensor_is_read_with_its_key() {
        let (at, t) = server(1, r#"{"state":"21.4","attributes":{"unit":"C"}}"#);
        let o = Own { from: format!("{at}/api/states/sensor.x"), ..Default::default() };
        assert_eq!(own_value(&o, Some("abc".into())).as_deref(), Ok("21.4"));
        let asked = t.join().unwrap().remove(0);
        assert!(asked.starts_with("GET /api/states/sensor.x HTTP/1.1") && asked.contains("Authorization: Bearer abc"), "{asked}");
    }
    #[test]
    fn a_server_tells_what_it_holds() {
        let (at, t) = server(2, r#"{"models":[{"name":"qwen3:latest","size_vram":7}]}"#);
        let e = Endpoint { provider: Provider::Ollama, url: format!("{at}/v1"), ..Default::default() };
        let v = local::loaded(e.provider, &call(local::look(&e, "")).unwrap()).unwrap();
        call(local::stop(&e, "", &v[0].id)).unwrap();
        let asked = t.join().unwrap();
        assert!(asked[0].starts_with("GET /api/ps ") && asked[1].starts_with("POST /api/generate "), "{asked:?}");
    }
    #[test]
    fn claude_app_file_finds_msix_and_picks_newest() {
        let base = std::env::temp_dir().join(format!("smooth-claude-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let local = base.join("Local");
        let roaming = base.join("Roaming");
        let old = roaming.join("Claude");
        let msix = local.join("Packages").join("Claude_pzs8sxrjxfjjc").join("LocalCache").join("Roaming").join("Claude");
        let other = local.join("Packages").join("Other_abc").join("LocalCache").join("Roaming").join("Claude");
        for d in [&old, &msix, &other] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(old.join("plan-usage-history.json"), "{}").unwrap();
        // Ensure a distinct newer timestamp for the MSIX file.
        std::thread::sleep(std::time::Duration::from_millis(20));
        let expected = msix.join("plan-usage-history.json");
        std::fs::write(&expected, "{}").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(other.join("plan-usage-history.json"), "{}").unwrap();

        let found = claude_app_file_in(Some(&local), Some(&roaming)).map(|(_, p)| p);
        assert_eq!(found, Some(expected));

        let _ = std::fs::remove_dir_all(&base);
    }
    #[test]
    fn looks_at_orca_again_when_it_wrote_something() {
        let f = std::env::temp_dir().join(format!("smooth-orca-{}.json", std::process::id()));
        let used = |used: i64, secs: u64| {
            std::fs::write(&f, format!(r#"{{"series":{{"local|codex|default|weekly":{{"points":[[100,{used},500]]}}}}}}"#)).unwrap();
            orca((std::time::UNIX_EPOCH + Duration::from_secs(secs), f.clone()))[0].windows[0].used
        };
        assert_eq!((used(15, 1), used(20, 1), used(20, 2)), (15.0, 15.0, 20.0));
        let _ = std::fs::remove_file(f);
    }
    #[test]
    fn a_slow_server_holds_up_nobody_else() {
        let pages = Mutex::new(vec![]);
        kept(&pages, "slow", || {
            // While this one is still on its way.
            assert_eq!(kept(&pages, "quick", || "b".into()), "b");
            assert_eq!(kept(&pages, "slow", || unreachable!("asked for twice")), "");
            "a".into()
        });
        for (url, text) in [("slow", "a"), ("quick", "b")] {
            assert_eq!(kept(&pages, url, || unreachable!("asked for again too soon")), text);
        }
        // Once it is old it is fetched again, and until then the last answer counts.
        pages.lock().unwrap()[0].at = Instant::now().checked_sub(std::time::Duration::from_secs(300));
        let text = kept(&pages, "slow", || {
            assert_eq!(kept(&pages, "slow", || unreachable!("asked for twice")), "a");
            "c".into()
        });
        assert_eq!(text, "c");
    }
}

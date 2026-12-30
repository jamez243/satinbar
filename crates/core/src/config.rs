//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::agents::Maker;
use crate::color::Color;
use crate::feeds::Town;
use crate::layout::Side;
pub use crate::layout::Side as Zone;
use crate::stash::Stash;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(
    /// Where on the screen the bar is. At the left and the right it stands upright.
    Edge { Bottom, Top, Left, Right }
);
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// An app with several windows: a click goes to the next one, shows all to choose from, or each has its own icon.
    Several { Next, Show, Apart }
);
choice!(
    /// Which apps show their windows while somebody points at them.
    Previews { Always, Several, Never }
);
choice!(
    /// What is under the icon of an open app. Without marks there is still one when the app wants attention.
    Marks { Dots, Lines, None }
);
choice!(
    /// What the wheel does over an app of the bar: nothing, go through its windows, or change how loud it is.
    Wheel { Nothing, Windows, Volume }
);
choice!(
    /// Ready-made places for the islands: all in the middle, or Start and the apps on the left and the clock on the right.
    Layout { Middle, Windows }
);
choice!(
    /// Whether the bar lies on one strip of glass from side to side: never, while a window fills the screen, or always.
    Backing { Off, Filled, Always }
);
choice!(
    /// Where Alt+Tab opens.
    SwitcherAt { Middle, Bar }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which screens tell about something new: all with a bar, the main one, or the one that is worked on.
    TellOn { All, Main, Used }
);
choice!(
    /// The corner of the screen where notifications have a card of their own, if any.
    Corner { Off, TopLeft, TopRight, BottomLeft, BottomRight }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other or side by side, or also numbers, with symbols or names.
    Detail { Rings, Apart, Numbers, Marks, Names }
);
choice!(
    /// Which news of the agents in a program the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Showing { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, how full it is, or how busy the drive is.
    DiskShows { Free, Used, Activity }
);
choice!(
    /// What the island of the graphics card tells.
    GpuShows { Load, Memory, Temperature }
);
choice!(
    /// How much the meters say: all, a ring with one number, or only the number.
    Meters { Full, Compact, Number }
);
choice!(
    /// How the virtual desktops look on their island.
    Desks { Dots, Numbers }
);
choice!(
    /// What the wheel does over the bar: change the volume, over the pill and the status, or go to another virtual desktop.
    Scrolling { Volume, Desktops }
);
choice!(
    /// When the status island names the language of the keyboard. `Auto`: when there is something to choose from.
    Shows { Auto, Always, Never }
);
choice!(
    /// What the status island shows, unless it is hidden. The microphone and the camera only while they are in use.
    Symbol { Clock, Weather, Network, Sound, Battery, Microphone, Camera }
);
choice!(
    /// When the battery has its percentage next to it.
    Percentage { Always, Low, Never }
);
choice!(
    /// The date on the bar: `Thu 14`, the short one of Windows, or that one with the day of the week in front.
    DateShows { Day, Windows, Full, Off }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(
    /// The thin line around the glass.
    Border { Normal, Clear, Off }
);
choice!(Theme { Dark, Light, Auto });
choice!(
    /// Whether things move: as Windows is told to, in any case, or not at all.
    Animations { Windows, On, Off }
);
choice!(MotionStyle { Springy, Calm });
choice!(
    /// Whether to go easy on the battery: while Windows does, in any case, or never.
    Saving { Windows, Always, Never }
);
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(
    /// What lies behind an island: the glass of the theme, a shade, a colour of one's own, only its edge, or nothing.
    Fill { Glass, Shade, Colour, Outline, None }
);
choice!(
    /// What a folder is for. All but the first find their apps by themselves; `Words` asks a model.
    Purpose { Own, Games, Ai, Development, Creative, Internet, Chat, Media, Office, Tools, Words }
);
choice!(
    /// Who answers at an address with a model.
    Provider { OpenaiCompatible, Unsloth, Openai, Codex, Anthropic, Openrouter, Ollama, LmStudio, Azure, Groq, Together, Gemini }
);
choice!(
    /// What the pill says while nothing is going on. `Weather` is the date until there is a forecast. `Nothing`: the pill is not on
    /// the bar until there is something to say.
    Idle { Useful, Ask, Date, Greeting, Words, Weather, Dot, Nothing }
);
choice!(
    /// The day a week begins with. `Auto`: the one Windows has for the region.
    Week { Auto, Monday, Saturday, Sunday }
);
choice!(
    /// The calendars a day can be shown in. `Off` is only for the second one.
    Calendar { Off, Gregorian, Persian, Islamic, Hebrew, Chinese, Vietnamese, Korean }
);
impl Calendar {
    /// Those whose months can be the ones on show.
    pub const MAIN: [Self; 4] = [Self::Gregorian, Self::Persian, Self::Islamic, Self::Hebrew];
}
choice!(Units { Celsius, Fahrenheit });
choice!(
    /// Where Start opens: out of the pill, in the middle of the screen, or at its button.
    StartAt { Pill, Middle, Button }
);
choice!(
    /// What the Start button looks like. `Picture`: the one chosen for it under `icons`.
    StartButton { Smooth, Squares, Picture, Hidden }
);
choice!(StartSize { Small, Normal, Large });
choice!(Engine { Google, DuckDuckGo, Bing, Brave, Qwant, Startpage, Ecosia, Kagi, Own });

impl Engine {
    /// Those with an address of their own.
    pub const KNOWN: [(Engine, &str, &str); 8] = [
        (Engine::Google, "Google", "https://www.google.com/search?q=%s"),
        (Engine::DuckDuckGo, "DuckDuckGo", "https://duckduckgo.com/?q=%s"),
        (Engine::Bing, "Bing", "https://www.bing.com/search?q=%s"),
        (Engine::Brave, "Brave", "https://search.brave.com/search?q=%s"),
        (Engine::Qwant, "Qwant", "https://www.qwant.com/?q=%s"),
        (Engine::Startpage, "Startpage", "https://www.startpage.com/do/search?q=%s"),
        (Engine::Ecosia, "Ecosia", "https://www.ecosia.org/search?q=%s"),
        (Engine::Kagi, "Kagi", "https://kagi.com/search?q=%s"),
    ];
}

/// The site of an address to search with, which has `%s` where the words go.
pub fn site(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("https://").or_else(|| address.strip_prefix("http://"))?;
    let (host, path) = rest.split_at(rest.find(['/', '?', '#'])?);
    let plain = |s: &str| !s.contains(|c: char| c.is_whitespace() || c.is_control());
    (!host.is_empty() && !host.contains(['%', '@']) && path.contains("%s") && plain(rest)).then(|| host.strip_prefix("www.").unwrap_or(host))
}

impl SearchCfg {
    /// What searches the web, and its address for `q`. Without a usable address of one's own it is the first of the known ones.
    pub fn web(&self, q: &str) -> (&str, String) {
        let known = Engine::KNOWN.iter().find(|k| k.0 == self.engine).map(|k| (k.1, k.2));
        let own = || site(&self.own).map(|name| (name, self.own.as_str()));
        let (name, address) = known.or_else(own).unwrap_or((Engine::KNOWN[0].1, Engine::KNOWN[0].2));
        (name, address.replace("%s", &crate::search::encode(q)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Gpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    /// The model that is loaded on this PC.
    Model,
    /// Opens the conversations with a model.
    Chat,
    Folders,
    Tray,
    Desktops,
    ShowDesktop,
    /// The weather by itself; without it, it stands next to the clock.
    Weather,
    /// One made by the user, by its number.
    Own(u8),
    /// Blank space. There can be many, told apart by their number.
    Padding(u8),
}

impl From<Island> for String {
    fn from(i: Island) -> String {
        i.id()
    }
}
impl TryFrom<String> for Island {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        Island::from_id(&s).ok_or(s)
    }
}

impl Island {
    /// All but the blank ones and those made by the user.
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Model,
        Island::Chat,
        Island::Folders,
        Island::Tray,
        Island::Weather,
        Island::Desktops,
        Island::ShowDesktop,
    ];
    pub const PILLS: &'static [Island] =
        &[Island::Memory, Island::Cpu, Island::Gpu, Island::Disk, Island::Network, Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper, Island::Model, Island::Chat, Island::Desktops];
    /// What it is made of. Each part can be left out, but not all of them.
    pub fn parts(self) -> &'static [&'static str] {
        match self {
            Island::Memory => &["ring", "number", "amount"],
            Island::Cpu => &["icon", "number", "graph"],
            Island::Disk => &["ring", "number"],
            Island::Network => &["download", "upload"],
            Island::Github => &["icon", "number", "week"],
            Island::ScreenTime => &["apps", "time"],
            Island::Model => &["icon", "name", "graphics"],
            _ => &[],
        }
    }
    /// The name in the settings file.
    pub fn id(self) -> String {
        let name = match self {
            Island::Status => "status",
            Island::Pill => "pill",
            Island::Apps => "apps",
            Island::Memory => "memory",
            Island::Cpu => "cpu",
            Island::Gpu => "gpu",
            Island::Disk => "disk",
            Island::Network => "network",
            Island::Ai => "ai",
            Island::Github => "github",
            Island::ScreenTime => "screen-time",
            Island::Wallpaper => "wallpaper",
            Island::Model => "model",
            Island::Chat => "chat",
            Island::Own(n) => return format!("own-{n}"),
            Island::Folders => "folders",
            Island::Tray => "tray",
            Island::Weather => "weather",
            Island::Desktops => "desktops",
            Island::ShowDesktop => "show-desktop",
            Island::Padding(n) => return format!("padding-{n}"),
        };
        name.into()
    }
    pub fn from_id(s: &str) -> Option<Island> {
        if let Some(n) = s.strip_prefix("padding-") {
            return n.parse().ok().map(Island::Padding);
        }
        if let Some(n) = s.strip_prefix("own-") {
            return n.parse().ok().map(Island::Own);
        }
        Island::ALL.iter().copied().find(|i| i.id() == s)
    }
    pub fn is_pill(self) -> bool {
        Island::PILLS.contains(&self) || matches!(self, Island::Own(_))
    }
    /// Those that measure the computer.
    pub fn meter(self) -> bool {
        matches!(self, Island::Memory | Island::Cpu | Island::Gpu | Island::Disk | Island::Network)
    }
    /// The pill, the apps and the clock are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub light: crate::light::Light,
    pub look: Look,
    pub bar: Bar,
    pub switcher: Switcher,
    pub quick: QuickCfg,
    pub status: Status,
    pub pill: PillCfg,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub tools: Tools,
    pub models: Models,
    /// Pills made by the user.
    pub own: Vec<Own>,
    pub modes: Modes,
    /// Of quick settings.
    pub boxes: crate::boxes::Boxes,
}

/// A pill that shows what an address or a script says. Its key is kept by Windows, never here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    pub id: u8,
    pub name: String,
    /// An address, or the path of a script.
    pub from: String,
    /// The way to the value in JSON, with dots.
    pub field: String,
    /// Written after the value.
    pub unit: String,
    pub seconds: u32,
}
impl Default for Own {
    fn default() -> Self {
        Self { id: 0, name: String::new(), from: String::new(), field: String::new(), unit: String::new(), seconds: 60 }
    }
}

/// The window with the conversations goes by this id among the apps.
pub const CHAT: &str = "smooth:chat";

/// Bars for different things one does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Modes {
    pub list: Vec<Mode>,
    /// The one in use. Its bar is the one of the settings; that in the list is as old as the last change of mode.
    pub current: String,
    /// The one to use while a game runs; empty for none.
    pub game: String,
    /// Where to go back to after the game.
    pub back: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mode {
    pub name: String,
    pub bar: Bar,
}

/// Models that Smooth may ask. Their keys are kept by Windows, never here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Models {
    /// Id of the one that answers.
    pub chosen: String,
    pub list: Vec<Endpoint>,
    /// Do not write down what was said.
    pub forget: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub provider: Provider,
    pub url: String,
    pub model: String,
}
impl Models {
    pub fn chosen(&self) -> Option<&Endpoint> {
        self.list.iter().find(|e| e.id == self.chosen).or(self.list.first())
    }
    /// Add one, or put it in the place of the one with the same id. The first is the one that answers.
    pub fn put(&mut self, e: Endpoint) {
        if self.list.is_empty() {
            self.chosen = e.id.clone();
        }
        match self.list.iter_mut().find(|x| x.id == e.id) {
            Some(x) => *x = e,
            None => self.list.push(e),
        }
    }
    pub fn free_id(&self) -> String {
        (1..).map(|n| format!("model-{n}")).find(|id| self.list.iter().all(|e| e.id != *id)).unwrap_or_default()
    }
}

/// Something of Windows another program can stand in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    TaskManager,
    Files,
    Settings,
}
/// Those programs. Empty is the one of Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tools {
    pub task_manager: String,
    pub file_manager: String,
    /// Gets the address of the page, such as `ms-settings:display`.
    pub settings: String,
}
impl Tools {
    pub fn slot(&mut self, t: Tool) -> &mut String {
        match t {
            Tool::TaskManager => &mut self.task_manager,
            Tool::Files => &mut self.file_manager,
            Tool::Settings => &mut self.settings,
        }
    }
    /// The path of the program that was chosen. "Copy as path" puts quotes around it.
    pub fn chosen(&self, t: Tool) -> Option<&str> {
        let p = match t {
            Tool::TaskManager => &self.task_manager,
            Tool::Files => &self.file_manager,
            Tool::Settings => &self.settings,
        };
        Some(p.trim().trim_matches('"').trim()).filter(|p| !p.is_empty())
    }
}
impl Tool {
    /// Whose work it is to open this, and the words the program gets for it.
    pub fn of(target: &str, folder: bool) -> Option<(Tool, String)> {
        let low = target.to_lowercase();
        if low.starts_with("ms-settings:") {
            return Some((Tool::Settings, target.to_owned()));
        }
        match low.rsplit('\\').next() {
            Some("taskmgr.exe") => Some((Tool::TaskManager, String::new())),
            Some("explorer.exe") => Some((Tool::Files, String::new())),
            // After a single backslash the quote would belong to the path, as in "D:\".
            _ if folder => Some((Tool::Files, format!("\"{target}{}\"", if target.ends_with('\\') { "\\" } else { "" }))),
            _ => None,
        }
    }
}

/// Up to 0.6 there were four sizes, and they had names.
fn percent<'a, D: serde::Deserializer<'a>>(d: D) -> Result<f32, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Size {
        Number(f32),
        Name(String),
    }
    Ok(match Size::deserialize(d)? {
        Size::Number(n) => n,
        Size::Name(n) if n == "small" => 88.0,
        Size::Name(n) if n == "large" => 114.0,
        Size::Name(n) if n == "larger" => 130.0,
        Size::Name(_) => 100.0,
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    /// Of everything Smooth shows, in per cent.
    #[serde(deserialize_with = "percent")]
    pub size: f32,
    /// By screen, on top of that: 0.8 is four fifths of the usual size.
    pub screens: BTreeMap<String, f32>,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// They belong to the GoXLR-Sonar bridge while it runs; the pill shows its volume.
    pub sonar_bridge: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Win+S opens our search, not that of Windows.
    pub search_key: bool,
    pub clock: Clock,
    pub week: Week,
    /// What months, days and years are counted by.
    pub calendar: Calendar,
    /// Another one, whose days stand below those of the month.
    pub second_calendar: Calendar,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    /// Argus takes the place of the Task Manager, if it is installed.
    pub argus: bool,
}

/// Alt+Tab, unless it is left to Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Switcher {
    pub place: SwitcherAt,
    /// Pointing at a window does not choose it.
    pub by_click: bool,
    /// Leave out the windows on other screens.
    pub this_screen: bool,
    /// Alt and the key above Tab goes through the windows of the app in front.
    pub same_app: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// The glass of the bar: 0 (clear) – 1 (solid).
    pub tint: f32,
    /// The glass of the panels, 0.3 – 1. Without it they are like the bar.
    pub panels: Option<f32>,
    /// How dark the shadows are, in per cent. At 0 there are none.
    pub shadows: f32,
    /// How round the corners of islands and panels are, in per cent. At 0 they are square.
    pub corners: f32,
    pub border: Border,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub animations: Animations,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub saving: Saving,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// Of its islands, in units of the interface; the pill is a little taller.
    pub height: f32,
    /// Everything on the bar, from left to right. What is not in one of the lists for the two ends is in the middle.
    pub order: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    /// Neither islands nor apps can be dragged to another place.
    pub locked: bool,
    pub all_screens: bool,
    /// What is different on single screens, by a name that stays the same when the computer starts again.
    pub screens: BTreeMap<String, OnScreen>,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    pub hide: Hide,
    /// The edge lights up under the pointer that calls the bar.
    pub edge_glow: bool,
    /// A thin line stays at the edge while the bar is hidden.
    pub line: bool,
    /// It comes out while a program wants the user.
    pub on_alert: bool,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// How far the bar is from the edge of the screen, in units of the interface.
    pub distance: f32,
    pub backing: Backing,
    /// What `backing` was called here before it could be only while a window fills the screen.
    #[serde(skip_serializing)]
    pub full: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    /// Added to the space between the things on the bar. Below what the gaps can give, they give some of the space within.
    pub gap: f32,
    pub magnify: bool,
    /// How many times its size an icon has under the pointer.
    pub growth: f32,
    /// Icons hop on a click, while an app starts and when it wants attention.
    pub hop: bool,
    /// Icons that are full squares, such as those of many games, get round corners.
    pub round_icons: bool,
    /// Behind the apps.
    pub recycle_bin: bool,
    pub middle_click_closes: bool,
    pub several: Several,
    pub wheel: Wheel,
    pub marks: Marks,
    /// So many apps that were used lately stay at the end.
    pub recent: u8,
    /// Their titles next to the icons, when each window has its own.
    pub titles: bool,
    pub labels: bool,
    /// The menu of an app has what the app offers there: recent folders, things to do.
    pub jumps: bool,
    /// The numbers and small pictures programs put on their icons, such as unread messages.
    pub badges: bool,
    pub previews: Previews,
    /// Show a window whole while pointing at its preview.
    pub peek: bool,
    pub meters: Meters,
    pub disk: DiskShows,
    /// Which drive the disk island is about, by its letter. Empty is the first one, `all` all of them together.
    pub drive: String,
    /// The id of the network adapter to measure. Empty is the one that leads to the internet.
    pub adapter: String,
    /// Speeds as those who sell connections tell them, in bits.
    pub bits: bool,
    pub desktops: Desks,
    pub scrolling: Scrolling,
    pub gpu: GpuShows,
    /// The name of the graphics card to measure. Empty is the busiest one.
    pub card: String,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    /// Apps whose windows are shown even if they ask to be left out.
    pub always_show: Vec<String>,
    pub icons: BTreeMap<String, String>,
    /// Where pills are kept that were not told otherwise, and those that were. Nothing means the middle.
    pub pills_side: Option<Side>,
    pub aligned: Vec<Island>,
    /// The profiles of browsers among the pins and `hidden_apps`, for when they have no window to ask.
    pub profiles: BTreeMap<String, Profile>,
    /// Start follows the bar until its first edit.
    pub start_button: StartButton,
    pub start_pins: Option<crate::start::StartPins>,
    /// Persistent notification icon identities, in the order they were pinned: `guid:…`, or what `tray_key` says.
    pub tray_pins: Vec<String>,
    /// The others the way somebody has put them. New ones come last.
    pub tray_order: Vec<String>,
    /// Apps that are brought back by their icon in the notification area while they have no window. Starting them again would
    /// give a second one.
    pub by_tray: Vec<String>,
    /// Those that nobody wants to see.
    pub tray_hidden: Vec<String>,
    pub folders: Vec<Folder>,
    /// Looks of the islands, by their id; "pills" is for every pill without one of its own.
    pub skins: BTreeMap<String, Skin>,
    /// Parts of pills that were taken off, as `cpu graph`.
    pub without: Vec<String>,
    /// The chat was put next to the pill once. Whoever takes it off does not get it again.
    pub chat_placed: bool,
    /// The places somebody gave the islands, while a ready-made layout or a reset has taken them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept: Option<Kept>,
}

/// Where every island is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Places {
    pub order: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    pub pills_side: Option<Side>,
    pub aligned: Vec<Island>,
    /// What single screens leave out.
    pub without: BTreeMap<String, Vec<Island>>,
}
/// Somebody's own places, and those that took over from them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub own: Places,
    pub made: Places,
}

/// Where a screen differs from the others. What is not said here follows the settings for all of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnScreen {
    /// There is no bar on it.
    pub off: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide: Option<Hide>,
    /// Islands that are left out there.
    pub without: Vec<Island>,
}

/// How an island looks, and what it does under the pointer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skin {
    pub fill: Fill,
    /// `#rrggbb` for the shade, the colour or the edge; empty follows the accent.
    pub colour: String,
    pub highlight: bool,
    pub rise: bool,
    pub zoom: bool,
    /// `#rrggbb` of the highlight; empty is the one of the theme.
    pub hover: String,
    /// A name from `glyphs` or a picture; empty is the usual one.
    pub icon: String,
    /// More room between the things in a group, or less.
    pub space: f32,
}
impl Skin {
    /// The least and the most of it.
    pub const SPACES: (f32, f32) = (-6.0, 24.0);
}
impl Default for Skin {
    fn default() -> Self {
        Self { fill: Fill::Glass, colour: String::new(), highlight: true, rise: true, zoom: false, hover: String::new(), icon: String::new(), space: 0.0 }
    }
}
pub const PILLS: &str = "pills";

/// Apps kept together under one button of the bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub name: String,
    /// App ids.
    pub apps: Vec<String>,
    /// A name from `glyphs` or a picture; empty shows the apps in it.
    pub icon: String,
    pub kind: Purpose,
    /// For `Purpose::Words`: what belongs here, in one's own words.
    pub words: String,
    /// Those of `apps` that were found, not put here by hand.
    pub found: Vec<String>,
    /// Taken out by hand: never found again.
    pub out: Vec<String>,
    /// Stands among the pinned apps, after so many of them, and not with the other folders.
    pub among: Option<usize>,
}
impl Folder {
    /// Take in what was found, and let go of what was found before and is no longer.
    pub fn fill(&mut self, found: &[String]) {
        let old = std::mem::take(&mut self.found);
        self.apps.retain(|a| !old.contains(a) || found.contains(a));
        for a in found.iter().filter(|a| !self.out.contains(a)) {
            if !self.apps.contains(a) {
                self.apps.push(a.clone());
                self.found.push(a.clone());
            } else if old.contains(a) {
                self.found.push(a.clone());
            }
        }
    }
    /// Give it another purpose. What it holds stays until something else is found.
    pub fn turn(&mut self, kind: Purpose) {
        self.kind = kind;
        self.out.clear();
        if kind == Purpose::Own {
            self.found.clear();
        }
    }
}

impl Bar {
    pub const ALL_DRIVES: &'static str = "all";
    /// The drives the disk island is about. One that is not there may come back; until then it is the first.
    pub fn drives<'a, T>(&self, all: &'a [T], letter: impl Fn(&T) -> char) -> &'a [T] {
        let one = |d: &T| self.drive.len() == 1 && self.drive.starts_with(letter(d));
        match all.iter().find(|d| one(d)) {
            Some(d) => std::slice::from_ref(d),
            None if self.drive == Self::ALL_DRIVES => all,
            None => &all[..all.len().min(1)],
        }
    }
    /// Which of the screens have a bar, by their place in the list; the main one comes first in it. There is always a
    /// bar, for without any nobody could get to the settings, and which screens are connected changes.
    pub fn bars(&self, all: &[&str]) -> Vec<usize> {
        let on = |k: &str| self.all_screens && self.screens.get(k).is_none_or(|s| !s.off);
        let v: Vec<usize> = (0..all.len()).filter(|n| on(all[*n])).collect();
        if v.is_empty() {
            (0..all.len().min(1)).collect()
        } else {
            v
        }
    }
    /// Give a screen a bar or take it away. The last one stays.
    pub fn toggle_screen(&mut self, screen: &str, all: &[&str]) {
        let on = self.bars(all);
        // One that only stood in for the others has a bar of its own from here on.
        for n in &on {
            self.on_screen(all[*n], |s| s.off = false);
        }
        let has = on.iter().any(|n| all[*n] == screen);
        self.on_screen(screen, |s| s.off = has && on.len() > 1);
    }
    /// Change what is different on one screen. Nothing is kept of a screen that is like all the others.
    pub fn on_screen(&mut self, screen: &str, f: impl FnOnce(&mut OnScreen)) {
        let mut s = self.screens.remove(screen).unwrap_or_default();
        f(&mut s);
        if s != OnScreen::default() {
            self.screens.insert(screen.to_owned(), s);
        }
    }
    pub fn hide_on(&self, screen: &str) -> Hide {
        self.screens.get(screen).and_then(|s| s.hide).unwrap_or(self.hide)
    }
    /// Whether an island that is on the bar is on that of this screen too.
    pub fn is_on(&self, i: Island, screen: &str) -> bool {
        self.screens.get(screen).is_none_or(|s| !s.without.contains(&i))
    }
    /// The parts of the bar, in the order in which they are on the screen.
    pub const ZONES: [Zone; 3] = Side::ALL;
    pub fn row(&self, z: Zone) -> Vec<Island> {
        self.part(z)
    }
    /// Every island that is switched on, from left to right.
    pub fn islands(&self) -> impl Iterator<Item = Island> + '_ {
        Self::ZONES.into_iter().flat_map(|z| self.part(z))
    }
    /// Which part an island is in, if it is on the bar at all.
    pub fn zone(&self, i: Island) -> Option<Zone> {
        self.order.contains(&i).then(|| self.side(i))
    }
    /// Show an island in that part, or take it off the bar. A new one joins on the side of the middle, so that
    /// whatever is in the corner stays there. Only the button for the desktop belongs into the corner itself.
    pub fn put(&mut self, i: Island, to: Option<Zone>) {
        if self.zone(i) == to {
            return;
        }
        match to {
            Some(z) => self.place(i, z, if z == Zone::Right && i != Island::ShowDesktop { 0 } else { usize::MAX }),
            None => {
                self.order.retain(|o| *o != i);
                self.keep(i, Side::Center);
            }
        }
        self.note_sides();
    }
    /// Move an island into a part, behind another one there, or to its beginning.
    pub fn move_to(&mut self, i: Island, to: Zone, after: Option<Island>) {
        let row: Vec<Island> = self.part(to).into_iter().filter(|x| *x != i).collect();
        let at = after.and_then(|a| row.iter().position(|x| *x == a)).map_or(0, |n| n + 1);
        self.place(i, to, at);
        self.note_sides();
    }
    /// Which of the ready-made layouts this is, in whatever order the islands are.
    pub fn layout(&self) -> Option<Layout> {
        if self.part(Side::Left).is_empty() && self.part(Side::Right).iter().all(|i| *i == Island::ShowDesktop) {
            return Some(Layout::Middle);
        }
        let at = [Island::Apps, Island::Pill, Island::Status].map(|i| self.zone(i));
        (at == [Some(Zone::Left), Some(Zone::Center), Some(Zone::Right)]).then_some(Layout::Windows)
    }
    /// Put the islands that are there into the places of a ready-made layout. Nothing changes if it is this one already.
    pub fn arrange(&mut self, to: Layout) {
        if self.layout() == Some(to) {
            return;
        }
        let was = self.places();
        use Island::*;
        let is = |i: &Island| self.order.contains(i);
        // The folders stay with the apps, and the button for the chat with the pill.
        let fixed = [Folders, Chat, Pill, Apps, Status, Tray, ShowDesktop];
        let some = |v: &[Island]| v.iter().copied().filter(is).collect::<Vec<_>>();
        let widgets: Vec<Island> = self.islands().filter(|i| !fixed.contains(i)).collect();
        let (left, middle, right) = match to {
            Layout::Middle => {
                // As at the beginning: the limits come after the apps, all the others before the clock.
                let (limits, others): (Vec<_>, Vec<_>) = widgets.into_iter().partition(|i| *i == Ai);
                (vec![], [others, some(&[Tray, Status, Chat, Pill, Apps, Folders]), limits].concat(), some(&[ShowDesktop]))
            }
            Layout::Windows => (some(&[Apps, Folders]), some(&[Chat, Pill]), [widgets, some(&[Tray, Status]), vec![ShowDesktop]].concat()),
        };
        self.order = [&left[..], &middle, &right].concat();
        (self.left, self.right, self.pills_side, self.aligned) = (left, right, None, vec![]);
        self.note_sides();
        self.keep_own(was);
    }
    fn places(&self) -> Places {
        let without = self.screens.iter().filter(|(_, s)| !s.without.is_empty()).map(|(k, s)| (k.clone(), s.without.clone())).collect();
        Places { order: self.order.clone(), left: self.left.clone(), right: self.right.clone(), pills_side: self.pills_side, aligned: self.aligned.clone(), without }
    }
    /// The islands have just been given other places than `was`. From one ready-made layout to the next, somebody's own
    /// stays the one that is kept.
    fn keep_own(&mut self, was: Places) {
        let made = self.places();
        if made == was {
            return;
        }
        let own = match self.kept.take() {
            Some(k) if k.made == was => k.own,
            _ => was,
        };
        self.kept = (own != made).then_some(Kept { own, made });
    }
    /// Back to one's own places. What was put on the bar or taken off since then stays that way.
    pub fn restore_own(&mut self) {
        let Some(Kept { own, made }) = self.kept.take() else { return };
        let now = self.places();
        (self.order, self.left, self.right) = (own.order, own.left, own.right);
        (self.pills_side, self.aligned) = (own.pills_side, own.aligned);
        self.order.retain(|i| now.order.contains(i) || !made.order.contains(i));
        for i in now.order.iter().filter(|i| !made.order.contains(i)) {
            self.show(*i);
        }
        if now.without == made.without {
            for (name, islands) in own.without {
                self.screens.entry(name).or_default().without = islands;
            }
        }
    }
    /// The islands of the beginning in their places. What was pinned to the bar stays pinned.
    pub fn reset_layout(&mut self) {
        let was = self.places();
        let new = Bar::default();
        (self.left, self.order, self.right) = (new.left, new.order, new.right);
        (self.pills_side, self.aligned) = (None, vec![]);
        self.place_tray();
        for s in self.screens.values_mut() {
            s.without.clear();
        }
        self.keep_own(was);
    }
    /// Whether there is something for the island of the tray.
    pub fn has_tray(&self) -> bool {
        !self.tray_pins.is_empty()
    }
    /// What is pinned needs an island. It starts next to the clock, wherever that is.
    pub fn place_tray(&mut self) {
        if self.has_tray() {
            self.show(Island::Tray);
        }
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.drop_tray(key, &TrayDrop::Pin(None));
        }
    }
    /// This fork pinned tray icons by the file name of their program until 0.5. `icons`: that name and the key of each
    /// icon there is. Programs that do not run yet keep their old pin until they do.
    pub fn renew_tray_pins(&mut self, icons: &[(&str, &str)]) {
        let old = std::mem::take(&mut self.tray_pins);
        for pin in old {
            let mut keys: Vec<String> = icons.iter().filter(|(exe, _)| *exe == pin).map(|i| i.1.to_owned()).collect();
            if keys.is_empty() {
                keys.push(pin);
            }
            for k in keys {
                if !self.tray_pins.contains(&k) {
                    self.tray_pins.push(k);
                }
            }
        }
    }
    pub fn toggle_tray_hidden(&mut self, key: &str) {
        if self.tray_hidden.iter().any(|k| k == key) {
            self.tray_hidden.retain(|k| k != key);
        } else {
            self.tray_pins.retain(|k| k != key);
            self.tray_hidden.push(key.to_owned());
        }
    }
    /// What letting go of a dragged tray icon does to the pins. The order in the panels is up to `tray_order`.
    pub fn drop_tray(&mut self, key: &str, to: &TrayDrop) {
        match to {
            TrayDrop::Keep | TrayDrop::Among(_) => return,
            TrayDrop::Pin(Some(before)) if before == key => return,
            _ => self.tray_pins.retain(|k| k != key),
        }
        if let TrayDrop::Pin(before) = to {
            let at = before.as_ref().and_then(|b| self.tray_pins.iter().position(|k| k == b)).unwrap_or(self.tray_pins.len());
            self.tray_pins.insert(at, key.to_owned());
            self.tray_hidden.retain(|k| k != key);
            self.place_tray();
        }
    }
    fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.order.retain(|i| seen.insert(*i));
        // The chat used to be pinned among the apps. Its place is next to the pill, which asks the same model.
        let pins = self.pins.iter_mut().flat_map(|p| p.iter().position(|id| id == CHAT).map(|at| p.remove(at))).count();
        if pins > 0 {
            self.show(Island::Chat);
        }
        // This fork leaves out the upright bar of the original.
        if matches!(self.edge, Edge::Left | Edge::Right) {
            self.edge = Edge::Bottom;
        }
        self.note_sides();
        for (must, at) in [(Island::Pill, self.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.order.contains(&must) {
                self.order.insert(at.min(self.order.len()), must);
            }
        }
        for f in self.folders.iter_mut().filter(|f| f.name.trim().is_empty()) {
            f.name = "Folder".into();
        }
        for s in self.skins.values_mut() {
            s.space = if s.space.is_finite() { s.space.clamp(Skin::SPACES.0, Skin::SPACES.1) } else { 0.0 };
            for c in [&mut s.colour, &mut s.hover] {
                if !c.is_empty() && Color::parse(c).is_none() {
                    c.clear();
                }
            }
        }
        if std::mem::take(&mut self.full) {
            self.backing = Backing::Always;
        }
        self.gap = if self.gap.is_finite() { self.gap.clamp(Bar::GAPS.0, Bar::GAPS.1) } else { 0.0 };
        let (low, tall) = Bar::HEIGHTS;
        self.height = if self.height.is_finite() { self.height.round().clamp(low, tall) } else { 40.0 };
        for s in self.screens.values_mut() {
            // The pill is what comes out when the rest of the bar is hidden.
            s.without.retain(|i| *i != Island::Pill);
        }
        self.screens.retain(|_, s| *s != OnScreen::default());
        let (pins, hidden, start) = (&self.pins, &self.hidden_apps, &self.start_pins);
        self.profiles.retain(|id, _| pins.iter().flatten().chain(hidden).any(|p| p == id) || start.as_ref().is_some_and(|s| s.contains(id)));
        for keys in [&mut self.tray_pins, &mut self.tray_order, &mut self.tray_hidden] {
            let mut seen = std::collections::HashSet::new();
            *keys = keys.iter().map(|k| lasting(k)).filter(|k| seen.insert(k.clone())).collect();
        }
        self.tray_hidden.retain(|k| !self.tray_pins.contains(k));
        self.distance = if self.distance.is_finite() { self.distance.clamp(0.0, Bar::DISTANCE_MAX).round() } else { 8.0 };
        self.growth = if self.growth.is_finite() { self.growth.clamp(Bar::GROWTH_MIN, Bar::GROWTH_MAX) } else { 1.4 };
        self.recent = self.recent.min(Bar::RECENT_MAX);
        self.icon_size = if self.icon_size.is_finite() { self.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
    }
}

/// How a tray icon without a GUID is remembered: by its owner, such as `app:chat`, and the number it has there. Some programs take
/// the handle of a window or an address in memory for that number, and have another one after every start. Nobody counts that
/// far, so a large number is left out.
pub fn tray_key(owner: &str, number: u32) -> String {
    if number > 0xFFFF {
        format!("{owner}:any")
    } else {
        format!("{owner}:{number}")
    }
}
/// The same for one that was written down with such a number.
fn lasting(key: &str) -> String {
    let named = !key.starts_with("guid:");
    key.rsplit_once(':').filter(|_| named).and_then(|(owner, n)| Some(tray_key(owner, n.parse().ok()?))).unwrap_or_else(|| key.into())
}

/// Where a tray icon on the pointer would go.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TrayDrop {
    /// Letting go changes nothing.
    #[default]
    Keep,
    /// Onto the bar, before that pin or last.
    Pin(Option<String>),
    /// Off the bar.
    Out,
    /// In a panel, to the place of that one.
    Among(String),
}

/// A browser as one of its profiles, in the words of the windows of that profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// The browser.
    pub app: String,
    pub name: String,
    /// The file of its icon, if it has one.
    pub icon: String,
    /// The command line that opens a window of this profile.
    pub command: String,
}

impl Profile {
    /// The program that opens it, and what to tell it.
    pub fn start(&self) -> (String, String) {
        crate::removal::split(&self.command, |p| Path::new(p).is_file())
    }
}

impl Bar {
    pub const DISTANCE_MAX: f32 = 24.0;
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    /// How low and how tall it can be.
    pub const HEIGHTS: (f32, f32) = (20.0, 72.0);
    /// The least and the most that can be added to the gaps.
    pub const GAPS: (f32, f32) = (-28.0, 24.0);
    /// Put an island on the bar, where people look for it.
    pub fn show(&mut self, i: Island) {
        if self.order.contains(&i) {
            return;
        }
        let place = |k: Island| self.order.iter().position(|o| *o == k);
        let at = match i {
            Island::Tray => place(Island::Status),
            Island::Folders => place(Island::Apps).map(|x| x + 1),
            Island::Weather => Some(0),
            _ => None,
        };
        self.order.insert(at.unwrap_or(self.order.len()), i);
        if i == Island::Chat && !self.aligned.contains(&i) {
            let side = self.side(Island::Pill);
            let at = self.part(side).iter().filter(|x| **x != i).position(|x| *x == Island::Pill);
            // In a part of its own, or it would follow the other pills.
            self.aligned.push(i);
            return self.place(i, side, at.unwrap_or(usize::MAX));
        }
        // The icons belong next to the clock, a folder next to the apps, the weather in the far corner.
        match i {
            Island::Weather => self.keep(i, Side::Left),
            Island::Tray => self.keep(i, self.side(Island::Status)),
            Island::Folders => self.keep(i, self.side(Island::Apps)),
            _ if i.is_pill() && !self.aligned.contains(&i) => self.keep(i, self.pills_side.unwrap_or_default()),
            _ => {}
        }
    }
    pub fn side(&self, i: Island) -> Side {
        if self.left.contains(&i) {
            Side::Left
        } else if self.right.contains(&i) {
            Side::Right
        } else {
            Side::Center
        }
    }
    pub fn keep(&mut self, i: Island, side: Side) {
        for v in [&mut self.left, &mut self.right] {
            v.retain(|r| *r != i);
        }
        match side {
            Side::Left => self.left.push(i),
            Side::Right => self.right.push(i),
            Side::Center => {}
        }
    }
    /// Keep a pill in a part of its own, or with `None` where the pills are kept.
    pub fn align(&mut self, i: Island, side: Option<Side>) {
        let all = *self.pills_side.get_or_insert_default();
        self.aligned.retain(|a| *a != i);
        if side.is_some() {
            self.aligned.push(i);
        }
        self.keep(i, side.unwrap_or(all));
    }
    /// Keep all pills there, but for those with a part of their own.
    pub fn align_pills(&mut self, side: Side) {
        self.pills_side = Some(side);
        let own = self.order.iter().filter(|i| matches!(i, Island::Own(_)));
        for i in Island::PILLS.iter().chain(own).filter(|i| !self.aligned.contains(i)).copied().collect::<Vec<_>>() {
            self.keep(i, side);
        }
    }
    /// A pill dragged away from the others has a part of its own from then on.
    fn note_sides(&mut self) {
        let on: Vec<Island> = self.order.iter().copied().filter(|i| i.is_pill()).collect();
        if let (None, Some(side)) = (self.pills_side, on.first().map(|i| self.side(*i))) {
            if side != Side::Center && on.iter().all(|i| self.side(*i) == side) {
                self.pills_side = Some(side);
            }
        }
        let all = self.pills_side.unwrap_or_default();
        for i in on {
            if self.side(i) != all && !self.aligned.contains(&i) {
                self.aligned.push(i);
            }
        }
    }
    /// What is in one part of the bar, from left to right.
    pub fn part(&self, side: Side) -> Vec<Island> {
        self.order.iter().copied().filter(|i| self.side(*i) == side).collect()
    }
    /// Move an island into a part of the bar, before the one that is `at` there.
    pub fn place(&mut self, i: Island, side: Side, at: usize) {
        self.keep(i, side);
        self.order.retain(|o| *o != i);
        let next = self.part(side).get(at).copied();
        let at = next.and_then(|n| self.order.iter().position(|o| *o == n));
        let last = self.part(side).last().and_then(|n| self.order.iter().position(|o| o == n)).map(|x| x + 1);
        self.order.insert(at.or(last).unwrap_or(self.order.len()), i);
    }
    /// Blank space at the end of the middle. `None` when there is all there can be.
    pub fn add_padding(&mut self) -> Option<Island> {
        let i = (1..=u8::MAX).map(Island::Padding).find(|i| !self.order.contains(i))?;
        self.keep(i, Side::Center);
        self.order.push(i);
        Some(i)
    }
    /// Where the look of an island is written: with its own, or with that of all pills.
    pub fn skin_key(&self, i: Island) -> String {
        let id = i.id();
        if i.is_pill() && !self.skins.contains_key(&id) {
            return PILLS.into();
        }
        id
    }
    pub fn skin(&self, i: Island) -> Skin {
        let plain = Skin::default();
        match i {
            Island::Padding(_) => Skin { fill: Fill::None, highlight: false, rise: false, ..plain },
            // The icons have always grown, and a row that also jumps is too much of a good thing.
            Island::Apps => Skin { zoom: self.magnify, ..self.skins.get("apps").cloned().unwrap_or(Skin { rise: false, ..plain }) },
            _ => self.skins.get(&self.skin_key(i)).cloned().unwrap_or(plain),
        }
    }
    /// Change one look. A pill without one of its own starts from that of all pills.
    pub fn dress(&mut self, key: &str, change: impl FnOnce(&mut Skin)) {
        let now = match (self.skins.get(key), Island::from_id(key)) {
            (Some(s), _) => s.clone(),
            (None, Some(i)) => self.skin(i),
            _ => Skin::default(),
        };
        let s = self.skins.entry(key.into()).or_insert(now);
        change(s);
        if key == "apps" {
            self.magnify = s.zoom;
        } else if *s == Skin::default() && (key == PILLS || !self.skins.contains_key(PILLS)) {
            self.skins.remove(key);
        }
    }
    /// A new folder, and its place in the list. `name` gets a number if there is one like it.
    pub fn add_folder(&mut self, name: &str) -> usize {
        let taken = |n: &str| self.folders.iter().any(|f| f.name == n);
        let name = if taken(name) { (2..).map(|n| format!("{name} {n}")).find(|n| !taken(n)).unwrap_or_default() } else { name.into() };
        self.folders.push(Folder { name, ..Default::default() });
        self.show(Island::Folders);
        self.folders.len() - 1
    }
    /// Let a folder stand after so many of the pinned apps, or with the other folders.
    pub fn seat(&mut self, folder: usize, among: Option<usize>) {
        if let Some(f) = self.folders.get_mut(folder) {
            f.among = among;
            self.show(Island::Folders);
        }
    }
    /// Put an app into a folder, or take it out.
    pub fn file(&mut self, folder: usize, app: &str, on: bool) {
        let Some(f) = self.folders.get_mut(folder) else { return };
        for v in [&mut f.apps, &mut f.found, &mut f.out] {
            v.retain(|a| a != app);
        }
        if on {
            f.apps.push(app.into());
        } else if f.kind != Purpose::Own {
            f.out.push(app.into());
        }
    }
    pub fn has(&self, i: Island, part: &str) -> bool {
        !self.without.contains(&format!("{} {part}", i.id()))
    }
    /// Shows a part of a pill or takes it off. The last one stays, or there would be nothing to click.
    pub fn toggle_part(&mut self, i: Island, part: &str) {
        if !self.has(i, part) {
            let key = format!("{} {part}", i.id());
            self.without.retain(|w| *w != key);
        } else if i.parts().iter().filter(|p| self.has(i, p)).count() > 1 {
            self.without.push(format!("{} {part}", i.id()));
        }
    }
    pub const GROWTH_MIN: f32 = 1.1;
    pub const GROWTH_MAX: f32 = 1.8;
    pub const RECENT_MAX: u8 = 5;

    /// Panels open beside the bar and leave the islands where they are.
    pub fn floats(&self) -> bool {
        true
    }
    /// How far an icon really grows: big ones have less room before they lie on their neighbours.
    pub fn grows(&self) -> f32 {
        self.growth.min(47.0 / self.icon_size)
    }
}

/// What the island with the clock shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub seconds: bool,
    pub date: DateShows,
    /// The date goes below the time.
    pub two_lines: bool,
    /// A click on the clock opens the calendar, and not all that the pill has.
    pub calendar: bool,
    pub hidden: Vec<Symbol>,
    pub battery_percent: Percentage,
    /// A ring for the battery of each Bluetooth device that is connected.
    pub devices: bool,
    pub keyboard: Shows,
    /// The pill names the new language when it changes.
    pub keyboard_pill: bool,
}
impl Status {
    /// With so much left a battery is low.
    pub const LOW: u8 = 20;
    pub fn shows(&self, s: Symbol) -> bool {
        !self.hidden.contains(&s)
    }
    pub fn show(&mut self, s: Symbol, on: bool) {
        self.hidden.retain(|x| *x != s);
        if !on {
            self.hidden.push(s);
        }
    }
    /// Is the language of the keyboard worth a place, with these layouts to choose from? One that writes in two ways is
    /// enough.
    pub fn names_keyboard(&self, layouts: &[isize]) -> bool {
        match self.keyboard {
            Shows::Auto => layouts.len() > 1 || layouts.iter().any(|l| crate::keyboard::writes_two_ways(*l)),
            Shows::Always => true,
            Shows::Never => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PillCfg {
    /// Show the brightness, and not the bubble of Windows.
    pub brightness: bool,
    /// Caps Lock, Num Lock and another sound output show for a moment.
    pub changes: bool,
    pub music: bool,
    /// Players whose music it leaves out, by the names Windows has for them.
    pub quiet: Vec<String>,
    /// Keys for the music while it is pointed at.
    pub keys: bool,
    /// A line that shows how far the song is.
    pub progress: bool,
    /// A click on the music opens the player alone, not all of Home.
    pub player: bool,
    /// The words of the song, line by line. They come from the internet.
    pub lyrics: bool,
    /// Never narrower than the volume needs, so that it does not grow when the wheel turns.
    pub wide: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    /// Write on the sliders how far they are.
    pub percent: bool,
    /// The brightness slider sets every screen, and not only the one it is on.
    pub all_screens: bool,
    /// Play the sound of Windows when the volume slider is let go.
    pub chime: bool,
    /// What can be pulled out, while there is something.
    pub drives: bool,
}

/// Which part of the panel of the pill is in front when it opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Opens {
    /// The one that was there last.
    #[default]
    Last,
    Notes,
    Stash,
    Todo,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    /// The pill shows a new song for a moment, whatever else it has to say.
    pub new_songs: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    /// Also here, and not only above the clock.
    pub calendar: bool,
    /// A field at the bottom that asks the model.
    pub ask: bool,
    /// Offer the plan of the day every morning.
    pub brief: bool,
    pub idle: Idle,
    /// For [`Idle::Words`].
    pub words: String,
    pub focus_minutes: i64,
    /// Whether a focus of 25 minutes was the user's own choice: that was the usual before 30 was.
    #[serde(default = "no")]
    pub half_hour: bool,
    /// What the panel of the pill shows first.
    pub opens: Opens,
    /// The chat button is a part of the pill, not an island beside it.
    pub chat_inside: bool,
    /// The break that starts by itself afterwards; 0 for none.
    pub break_minutes: i64,
    /// Minutes on the two buttons for a timer.
    pub timers: [i64; 2],
    /// So many minutes before an event the pill tells; 0 for never.
    pub remind_minutes: i64,
    /// Ring when a timer ends, instead of a short sound.
    pub ring: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
    /// How clean the air is, too.
    pub air: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    /// The address of a search of one's own, with `%s` in it.
    pub own: String,
    pub files: bool,
    /// Ask the program Everything for them while it is running.
    pub everything: bool,
    /// The Windows key and the button open the Start menu of Windows.
    pub windows_start: bool,
    pub start_at: StartAt,
    pub start_size: StartSize,
    pub pinned: bool,
    pub recent: bool,
    /// Buttons for the user's own folders at the bottom of Start.
    pub places: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Leave out what hardly anyone opens: tools of Windows, helpers, settings.
    pub useful: bool,
    /// A list with folders, as in Windows, or else tiles.
    pub list: bool,
    /// What the user, or a model, put away or wants to see, whatever else is said about it.
    pub hidden: Vec<String>,
    pub shown: Vec<String>,
    /// What a right click on the Start button offers besides power, by name.
    pub start_menu: Vec<String>,
    /// Pinned apps and recent files next to all apps instead of above them.
    pub side: Beside,
}
/// The part of Start next to the list of all apps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Beside {
    pub on: bool,
    pub width: f32,
    pub pins: Shelf,
    pub files: Shelf,
}
/// How things stand next to and below each other there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub icon: f32,
    pub rows: u8,
    pub columns: u8,
}
impl Beside {
    pub const WIDTHS: (f32, f32) = (220.0, 560.0);
    fn repair(&mut self) {
        let (least, most) = Self::WIDTHS;
        self.width = if self.width.is_finite() { self.width.round().clamp(least, most) } else { Self::default().width };
        self.pins.repair(Shelf::PINS, Shelf::columns(true));
        self.files.repair(Shelf::FILES, Shelf::columns(false));
    }
}
impl Default for Beside {
    fn default() -> Self {
        Self { on: false, width: 320.0, pins: Shelf::PINS, files: Shelf::FILES }
    }
}
impl Shelf {
    pub const PINS: Shelf = Shelf { icon: 32.0, rows: 3, columns: 4 };
    pub const FILES: Shelf = Shelf { icon: 22.0, rows: 5, columns: 1 };
    pub const ICONS: (f32, f32) = (16.0, 56.0);
    pub const ROWS: u8 = 8;
    /// How many can be next to each other: pins, or files with their names beside them.
    pub fn columns(pins: bool) -> u8 {
        if pins {
            8
        } else {
            3
        }
    }
    fn repair(&mut self, usual: Shelf, columns: u8) {
        let (least, most) = Self::ICONS;
        self.icon = if self.icon.is_finite() { self.icon.round().clamp(least, most) } else { usual.icon };
        self.rows = self.rows.clamp(1, Self::ROWS);
        self.columns = self.columns.clamp(1, columns);
    }
}
impl Default for Shelf {
    fn default() -> Self {
        Self::PINS
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    /// Quiet while others can see the screen.
    pub quiet_shared: bool,
    /// New ones show by themselves.
    pub in_pill: bool,
    /// On a card there instead of in the pill.
    pub card: Corner,
    /// Keep the banners of Windows off the screen meanwhile.
    pub only_ours: bool,
    /// Tell about a window that flashes, too.
    pub flashing: bool,
    /// Where, while the bar is on every screen.
    pub screen: TellOn,
    pub codes: bool,
    /// Also over a video or a game.
    pub over_full: bool,
    pub seconds: u32,
    /// Those of T3 Code.
    pub agents: Agents,
    /// The sessions of GitHub Copilot, and those of OpenCode.
    pub copilot: Agents,
    pub opencode: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// Programs on this PC may say in the pill what they are doing.
    pub programs: bool,
    /// So do files that were downloaded.
    pub downloads: bool,
    pub muted: Vec<String>,
    /// Apps whose flashing means nothing. Their notifications still count.
    pub no_flash: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// Leave out what looks like a key, a token or a private key.
    pub skip_secrets: bool,
    /// Days after which it is forgotten, except for what is kept; 0 for never.
    pub forget_days: u32,
    /// How many texts and files are remembered; pictures are fewer, see `Stash::pictures`.
    pub remember: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Ask Claude Code itself, which starts it for a moment. The same for Codex.
    pub ask_claude: bool,
    pub ask_codex: bool,
    /// Read what Orca writes down.
    pub orca: bool,
    /// Ask these programs in the background; each is signed in by itself.
    pub grok: bool,
    pub antigravity: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    /// The session and the week next to each other, whatever `number` says.
    pub both: bool,
    pub count: Count,
    pub detail: Detail,
    /// In the panel one card for each service, with its accounts in short lines.
    pub grouped: bool,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Showing>,
}

impl General {
    pub const SIZE_MIN: f32 = 70.0;
    pub const SIZE_MAX: f32 = 150.0;
    /// The size for a place on the slider. It moves in steps, so that a whole number is easy to hit.
    pub fn size_at(v: f32) -> f32 {
        ((Self::SIZE_MIN + (Self::SIZE_MAX - Self::SIZE_MIN) * v) / 5.0).round() * 5.0
    }
    /// How large everything is on a screen, before what Windows adds.
    pub fn factor(&self, screen: &str) -> f32 {
        self.size / 100.0 * self.screens.get(screen).copied().unwrap_or(1.0)
    }
}
impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: 100.0,
            screens: BTreeMap::new(),
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            sonar_bridge: false,
            clips_key: true,
            search_key: true,
            clock: Clock::Auto,
            week: Week::Auto,
            calendar: Calendar::Gregorian,
            second_calendar: Calendar::Off,
            welcomed: false,
            updates: true,
            argus: true,
        }
    }
}
impl Look {
    pub const PANELS: (f32, f32) = (crate::color::Palette::PANEL_LEAST, 1.0);

    /// How dense the glass of the panels is.
    pub fn of_panels(&self) -> f32 {
        self.panels.unwrap_or(self.tint).clamp(Self::PANELS.0, Self::PANELS.1)
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            panels: None,
            shadows: 100.0,
            corners: 100.0,
            border: Border::Normal,
            accent: String::new(),
            font: String::new(),
            animations: Animations::Windows,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            saving: Saving::Windows,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            height: 40.0,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            left: vec![],
            right: vec![],
            locked: false,
            all_screens: true,
            screens: BTreeMap::new(),
            apps_on: AppsOn::Everywhere,
            hide: Hide::Never,
            edge_glow: true,
            line: false,
            on_alert: false,
            reserve_space: true,
            distance: 8.0,
            backing: Backing::Off,
            full: false,
            icon_size: 26.0,
            gap: 0.0,
            magnify: true,
            growth: 1.4,
            hop: true,
            round_icons: false,
            recycle_bin: false,
            middle_click_closes: false,
            several: Several::Next,
            wheel: Wheel::Nothing,
            marks: Marks::Dots,
            recent: 0,
            titles: false,
            labels: true,
            jumps: true,
            badges: true,
            previews: Previews::Always,
            peek: false,
            meters: Meters::Full,
            disk: DiskShows::Free,
            drive: String::new(),
            adapter: String::new(),
            bits: false,
            desktops: Desks::Dots,
            scrolling: Scrolling::Volume,
            gpu: GpuShows::Load,
            card: String::new(),
            pins: None,
            hidden_apps: vec![],
            always_show: vec![],
            icons: BTreeMap::new(),
            start_button: StartButton::Smooth,
            profiles: BTreeMap::new(),
            start_pins: None,
            pills_side: None,
            aligned: vec![],
            tray_pins: vec![],
            tray_order: vec![],
            by_tray: vec![],
            tray_hidden: vec![],
            folders: vec![],
            skins: BTreeMap::new(),
            without: vec![],
            chat_placed: false,
            kept: None,
        }
    }
}
impl Default for QuickCfg {
    fn default() -> Self {
        Self { percent: false, all_screens: false, chime: false, drives: true }
    }
}
impl Default for Status {
    fn default() -> Self {
        Self { seconds: false, date: DateShows::Day, two_lines: false, calendar: true, hidden: vec![], battery_percent: Percentage::Always, devices: false, keyboard: Shows::Auto, keyboard_pill: true }
    }
}
impl Default for PillCfg {
    fn default() -> Self {
        Self { brightness: true, changes: false, music: true, quiet: vec![], keys: true, progress: false, player: false, lyrics: false, wide: false }
    }
}
fn no() -> bool {
    false
}
impl Default for Home {
    fn default() -> Self {
        Self {
            media: true,
            new_songs: false,
            timer: true,
            stash: true,
            todo: true,
            notifications: true,
            calendar: false,
            focus_minutes: 30,
            half_hour: true,
            opens: Opens::Last,
            break_minutes: 0,
            timers: [5, 15],
            remind_minutes: 0,
            ring: false,
            ask: true,
            brief: false,
            idle: Idle::Useful,
            words: String::new(),
            chat_inside: false,
        }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius, air: false }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self {
            engine: Engine::Google,
            own: String::new(),
            files: true,
            everything: false,
            windows_start: false,
            // Where this fork has always opened it. The original begins with the pill.
            start_at: StartAt::Button,
            start_size: StartSize::Normal,
            pinned: true,
            recent: true,
            places: false,
            all_apps: true,
            useful: true,
            list: true,
            hidden: vec![],
            shown: vec![],
            start_menu: ["installed-apps", "task-manager", "files", "windows-settings"].map(String::from).into(),
            side: Beside::default(),
        }
    }
}
impl Alerts {
    pub fn of(&self, by: Maker) -> Agents {
        match by {
            Maker::T3 => self.agents,
            Maker::Copilot => self.copilot,
            Maker::OpenCode => self.opencode,
        }
    }
    pub fn any_agents(&self) -> bool {
        Maker::ALL.iter().any(|m| self.of(*m) != Agents::Off)
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self {
            do_not_disturb: false,
            quiet_shared: true,
            in_pill: true,
            card: Corner::Off,
            only_ours: false,
            flashing: false,
            screen: TellOn::All,
            codes: true,
            over_full: false,
            seconds: 6,
            agents: Agents::Off,
            copilot: Agents::Off,
            opencode: Agents::Off,
            shots: true,
            downloads: false,
            programs: true,
            muted: vec![],
            no_flash: vec![],
        }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, skip_secrets: true, forget_days: 0, remember: Stash::OTHERS }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            t3: true,
            claude: true,
            codex: true,
            ask_claude: false,
            ask_codex: false,
            orca: false,
            grok: false,
            antigravity: false,
            sources: vec![],
            number: Number::Fullest,
            both: false,
            count: Count::Left,
            detail: Detail::Rings,
            grouped: false,
            warn: true,
            accounts: BTreeMap::new(),
        }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest. A list only loses the entries that do not.
            let one = |k: &str, v: &toml::Value| toml::Value::Table(toml::Table::from_iter([(k.to_string(), v.clone())]));
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let fits = |v: &toml::Value| one(key, v).try_into::<T>().is_ok();
                let mut val = val.clone();
                if !fits(&val) {
                    match &mut val {
                        toml::Value::Array(a) => a.retain(|x| fits(&toml::Value::Array(vec![x.clone()]))),
                        toml::Value::Table(t) => t.retain(|k, x| fits(&one(k, x))),
                        _ => continue,
                    }
                    // With nothing left it says nothing.
                    if val.as_array().is_some_and(|a| a.is_empty()) || !fits(&val) {
                        continue;
                    }
                }
                good.insert(key.clone(), val);
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            light: section(&t, "light"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            switcher: section(&t, "switcher"),
            quick: section(&t, "quick"),
            status: section(&t, "status"),
            pill: section(&t, "pill"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            models: section(&t, "models"),
            own: t.get("own").and_then(toml::Value::as_array).into_iter().flatten().filter_map(|v| v.clone().try_into().ok()).collect(),
            modes: section(&t, "modes"),
            boxes: section(&t, "boxes"),
            tools: section(&t, "tools"),
        };
        // Up to 0.6 there was one row, and at its end the button for the desktop went to the corner by itself.
        if t.get("bar").is_some_and(|b| b.get("right").is_none()) && c.bar.order.last() == Some(&Island::ShowDesktop) {
            c.bar.put(Island::ShowDesktop, Some(Zone::Right));
        }
        // Up to 0.6 a week began on Monday or on Sunday, whatever Windows said.
        if let Some(monday) = t.get("general").filter(|g| g.get("week").is_none()).and_then(|g| g.get("week_starts_monday")?.as_bool()) {
            c.general.week = if monday { Week::Monday } else { Week::Sunday };
        }
        // Here `claude` used to mean asking Claude Code, which is a switch of its own now.
        if t.get("ai").is_some_and(|a| a.get("claude").is_some() && a.get("ask_claude").is_none()) {
            (c.ai.ask_claude, c.ai.claude) = (c.ai.claude, true);
        }
        c.repair();
        c
    }
    /// Without ours, those of Windows are all there is.
    pub fn hides_banners(&self) -> bool {
        self.alerts.in_pill && self.alerts.only_ours
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        if !Calendar::MAIN.contains(&self.general.calendar) {
            self.general.calendar = Calendar::Gregorian;
        }
        let size = &mut self.general.size;
        *size = if size.is_finite() { size.clamp(General::SIZE_MIN, General::SIZE_MAX).round() } else { 100.0 };
        let mut seen = std::collections::HashSet::new();
        self.own.retain(|o| seen.insert(o.id));
        for o in &mut self.own {
            o.seconds = o.seconds.clamp(5, 86400);
        }
        for bar in std::iter::once(&mut self.bar).chain(self.modes.list.iter_mut().map(|m| &mut m.bar)) {
            bar.order.retain(|i| !matches!(i, Island::Own(n) if !seen.contains(n)));
            bar.repair();
            // Once there is a model to talk to, the chat takes its place next to the pill, one time.
            if !self.models.list.is_empty() && !std::mem::replace(&mut bar.chat_placed, true) {
                bar.show(Island::Chat);
            }
            if let Some(pins) = &mut bar.start_pins {
                pins.repair();
            }
        }
        let m = &mut self.modes;
        for name in [&mut m.current, &mut m.game, &mut m.back] {
            if !m.list.iter().any(|x| x.name == *name) {
                name.clear();
            }
        }
        self.repair_boxes();
        self.general.screens.retain(|_, k| k.is_finite() && *k != 1.0);
        self.general.screens.values_mut().for_each(|k| *k = k.clamp(0.5, 2.0));
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.0, 1.0) } else { 0.62 };
        self.look.panels = self.look.panels.filter(|k| k.is_finite()).map(|k| k.clamp(Look::PANELS.0, Look::PANELS.1));
        for part in [&mut self.look.shadows, &mut self.look.corners] {
            *part = if part.is_finite() { part.clamp(0.0, 100.0).round() } else { 100.0 };
        }
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.light.repair();
        // Whoever had the usual gets the new one, one time.
        if !std::mem::replace(&mut self.home.half_hour, true) && self.home.focus_minutes == 25 {
            self.home.focus_minutes = 30;
        }
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.search.side.repair();
        self.home.break_minutes = self.home.break_minutes.clamp(0, 60);
        self.home.remind_minutes = self.home.remind_minutes.clamp(0, 24 * 60);
        self.home.timers = self.home.timers.map(|m| m.clamp(1, 180));
        self.feeds.remember = self.feeds.remember.clamp(10, 1000);
    }
    /// The settings after somebody else changed the file. `None` while it is not whole: an editor may be halfway through, and a slip
    /// must not throw away what is in use.
    pub fn changed(text: &str) -> Option<Config> {
        let t = text.trim_start_matches('\u{feff}');
        (!t.trim().is_empty() && t.parse::<toml::Table>().is_ok()).then(|| Config::parse(t))
    }
    /// Settings from a file that the user picked. `None` if there are none in it, so that a wrong file does not reset everything.
    pub fn given(text: &str) -> Option<Config> {
        let t: toml::Table = text.trim_start_matches('\u{feff}').parse().ok()?;
        let ours = toml::Table::try_from(Config::default()).ok()?;
        t.iter().any(|(k, v)| v.is_table() && ours.contains_key(k)).then(|| Config::parse(text.trim_start_matches('\u{feff}')))
    }
    /// The same with one thing changed, written like `status.date="full"`.
    pub fn with(&self, change: &str) -> Option<Config> {
        let mut t = toml::Table::try_from(self).ok()?;
        let new = change.parse::<toml::Table>().ok()?;
        for (section, keys) in new {
            t.get_mut(&section)?.as_table_mut()?.extend(keys.try_into::<toml::Table>().ok()?);
        }
        Some(Config::parse(&t.to_string()))
    }
    /// The same with these keys as they are at first. They are written like `bar.hide`.
    pub fn reset(&self, keys: &[&str]) -> Config {
        let (Ok(mut t), Ok(first)) = (toml::Table::try_from(self), toml::Table::try_from(Config::default())) else { return self.clone() };
        for (section, key) in keys.iter().filter_map(|k| k.split_once('.')) {
            let Some(part) = t.get_mut(section).and_then(|s| s.as_table_mut()) else { continue };
            match first.get(section).and_then(|s| s.get(key)) {
                Some(v) => part.insert(key.into(), v.clone()),
                None => part.remove(key),
            };
        }
        let mut c = Config::parse(&t.to_string());
        if keys.contains(&"bar.order") {
            // What is pinned stays, and has to be somewhere.
            c.bar.place_tray();
            c.bar.keep_own(self.bar.places());
        }
        c
    }

    /// Whether the bar has a button for the chat, on its own or in the pill.
    pub fn chat_on_bar(&self) -> bool {
        self.home.chat_inside && self.models.chosen().is_some() || self.bar.order.contains(&Island::Chat)
    }
    /// Keep the bar as it is now under the name of its mode, and take that of another.
    pub fn enter(&mut self, name: &str) {
        let m = &mut self.modes;
        if m.current == name || !m.list.iter().any(|x| x.name == name) {
            return;
        }
        if let Some(x) = m.list.iter_mut().find(|x| x.name == m.current) {
            x.bar = self.bar.clone();
        }
        if let Some(x) = m.list.iter().find(|x| x.name == name) {
            self.bar = x.bar.clone();
            m.current = name.into();
        }
    }
    /// A new one with the bar as it is now. The first one is in use at once.
    pub fn add_mode(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() || self.modes.list.iter().any(|m| m.name == name) {
            return;
        }
        self.modes.list.push(Mode { name: name.into(), bar: self.bar.clone() });
        if self.modes.list.len() == 1 {
            self.modes.current = name.into();
        }
    }
    /// The bar stays as it is, also when its own mode goes.
    pub fn drop_mode(&mut self, name: &str) {
        self.modes.list.retain(|m| m.name != name);
    }
    /// A game has begun or is over. Whoever chose another mode in the meantime keeps it.
    pub fn play(&mut self, on: bool) {
        let game = self.modes.game.clone();
        if on && !game.is_empty() && self.modes.current != game {
            self.modes.back = self.modes.current.clone();
            self.enter(&game);
        } else if !on {
            let back = std::mem::take(&mut self.modes.back);
            if self.modes.current == game && !back.is_empty() {
                self.enter(&back);
            }
        }
    }
    /// A free number for a pill of one's own.
    pub fn free_own(&self) -> u8 {
        (1..=u8::MAX).find(|n| self.own.iter().all(|o| o.id != *n)).unwrap_or(0)
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    /// What the settings file says.
    pub fn text(&self) -> std::io::Result<String> {
        toml::to_string_pretty(self).map_err(std::io::Error::other)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        crate::store::write_atomic(path, self.text()?.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_screen_has_a_size_of_its_own() {
        let mut c = Config::parse("[general]\nsize = \"small\"\n[general.screens]\nA = 0.8\nB = 1.0\nC = 9\nD = nan\n[bar]\nheight = 500");
        assert_eq!((c.general.factor("A"), c.general.factor("B"), c.general.screens["C"]), (0.88 * 0.8, 0.88, 2.0));
        assert_eq!((c.general.screens.len(), c.bar.height), (2, 72.0));
        c.bar.height = f32::NAN;
        c.repair();
        assert_eq!(c.bar.height, 40.0);
    }
    #[test]
    fn modes_keep_their_bars() {
        let mut c = Config::default();
        ["Work", "Gaming", " ", "Work"].iter().for_each(|n| c.add_mode(n));
        assert_eq!((c.modes.list.len(), c.modes.current.as_str()), (2, "Work"));
        c.modes.game = "Gaming".into();
        c.bar.pins = Some(vec!["word".into()]);
        c.play(true);
        assert_eq!((c.modes.current.as_str(), &c.bar.pins), ("Gaming", &None));
        c.bar.height = 60.0;
        c.play(false);
        assert_eq!((c.modes.current.as_str(), c.bar.height, c.bar.pins.as_ref().map(Vec::len)), ("Work", 40.0, Some(1)));
        // Changed by hand while playing: it stays.
        c.play(true);
        c.enter("Work");
        c.play(false);
        c.enter("nowhere");
        assert_eq!((c.modes.current.as_str(), c.modes.back.as_str()), ("Work", ""));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.drop_mode("Work");
        c.repair();
        assert_eq!((c.modes.current.as_str(), c.bar.pins.is_some()), ("", true));
    }
    #[test]
    fn own_pills_come_and_go() {
        let mut c = Config::parse("[[own]]\nid = 1\nname = \"a\"\nseconds = 0\n[[own]]\nid = \"x\"\n[[own]]\nid = 1\n[bar]\norder = [\"own-1\", \"own-7\", \"apps\"]");
        assert_eq!((c.own.len(), c.own[0].seconds, c.free_own()), (1, 5, 2));
        assert!(c.bar.order.contains(&Island::Own(1)) && !c.bar.order.contains(&Island::Own(7)));
        c.bar.align_pills(Side::Right);
        assert_eq!(c.bar.side(Island::Own(1)), Side::Right);
        c.own.clear();
        c.repair();
        assert!(!c.bar.order.contains(&Island::Own(1)));
    }
    #[test]
    fn a_reset_touches_only_what_it_names() {
        let mut c = Config::default();
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.tray_pins = vec!["vpn".into()];
        (c.bar.hide, c.bar.icon_size, c.look.tint) = (Hide::Always, 30.0, 0.9);
        let new = c.reset(&["bar.hide", "look.tint"]);
        assert_eq!(new, Config { look: Look { tint: Look::default().tint, ..c.look.clone() }, bar: Bar { hide: Bar::default().hide, ..c.bar.clone() }, ..c.clone() });
        assert_eq!(c.reset(&["bar.pins", "bar.none", "none.at_all"]).bar.pins, None);
        assert_eq!((c.bar.zone(Island::Tray), c.reset(&["bar.order"]).bar.zone(Island::Tray)), (None, Some(Zone::Center)));
    }
    #[test]
    fn timers_of_ones_own_stay_sensible() {
        let c = Config::parse("[home]\nbreak_minutes = 999\ntimers = [0, 45]\n");
        assert_eq!((c.home.break_minutes, c.home.timers, c.home.focus_minutes), (60, [1, 45], 30));
        let minutes = |t| Config::parse(t).home.focus_minutes;
        assert_eq!(minutes("[home]\nfocus_minutes = 25\n"), 30, "it was the usual");
        assert_eq!(minutes("[home]\nfocus_minutes = 25\nhalf_hour = true\n"), 25, "it was chosen since");
        assert_eq!(minutes("[home]\nfocus_minutes = 45\n"), 45);
    }
    #[test]
    fn a_drive_that_is_gone_can_come_back() {
        let shown = |bar: &str, all: &'static str| {
            let bar = Config::parse(&format!("[bar]\ndrive = '{bar}'")).bar;
            bar.drives(&all.chars().collect::<Vec<_>>(), |d| *d).iter().collect::<String>()
        };
        assert_eq!([shown("", "ACD"), shown("D", "ACD"), shown("all", "ACD")], ["A", "D", "ACD"]);
        assert_eq!([shown("X", "ACD"), shown("Data", "CD"), shown("D", ""), shown("", "")], ["A", "C", "", ""]);
    }
    #[test]
    fn a_program_stands_in_for_one_of_windows() {
        let all = [Tool::TaskManager, Tool::Files, Tool::Settings];
        assert!(all.iter().all(|t| Config::default().tools.chosen(*t).is_none()));
        let mut c = Config::parse("[tools]\ntask_manager = ' \"C:\\Tools\\Tasks.exe\" '\nfile_manager = '\"\"'\nsettings = 5");
        assert_eq!(all.map(|t| c.tools.chosen(t)), [Some(r"C:\Tools\Tasks.exe"), None, None]);
        *c.tools.slot(Tool::Settings) = r"D:\Set.exe".into();
        assert_eq!(c.tools.chosen(Tool::Settings), Some(r"D:\Set.exe"));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn knows_what_a_program_can_stand_in_for() {
        let of = |t, folder| Tool::of(t, folder).unzip();
        assert_eq!(of("ms-settings:display", false), (Some(Tool::Settings), Some("ms-settings:display".into())));
        assert_eq!(of(r"C:\Windows\System32\Taskmgr.exe", false), (Some(Tool::TaskManager), Some(String::new())));
        assert_eq!(of(r"C:\Windows\explorer.exe", false), (Some(Tool::Files), Some(String::new())));
        assert_eq!(of(r"C:\My things", true).1.as_deref(), Some(r#""C:\My things""#));
        assert_eq!(of(r"D:\", true).1.as_deref(), Some(r#""D:\\""#));
        for other in ["https://example.org/explorer.exe?", "ms-settings-connectabledevices:devicediscovery", r"C:\a.txt", "ms-gamebar:"] {
            assert_eq!(Tool::of(other, false), None, "{other}");
        }
    }
    #[test]
    fn one_thing_is_changed_and_the_rest_stays() {
        let c = Config::default().with("status.date = \"full\"").unwrap();
        assert_eq!(c.status, Status { date: DateShows::Full, ..Default::default() });
        assert_eq!((c.bar, c.general), Default::default());
        assert!(Config::default().with("nothing.date = 1").is_none() && Config::default().with("full").is_none());
    }
    #[test]
    fn symbols_stay_until_they_are_hidden() {
        let mut c = Config::parse("[status]\nseconds = true");
        assert!(Symbol::ALL.iter().all(|s| c.status.shows(*s)));
        c.status.show(Symbol::Sound, false);
        c.status.show(Symbol::Clock, false);
        c.status.show(Symbol::Clock, true);
        let c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.status.hidden, c.status.seconds), (vec![Symbol::Sound], true));
        assert_eq!(Config::parse("[status]\nhidden = [\"toaster\"]\nseconds = true").status, Status { seconds: true, ..Default::default() });
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn a_file_that_is_not_whole_changes_nothing() {
        for t in ["", " \n", "[bar", "[bar]\nhide = "] {
            assert_eq!(Config::changed(t), None, "{t:?}");
        }
        assert_eq!(Config::changed("\u{feff}[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
        let c = Config::default();
        assert_eq!(Config::changed(&toml::to_string_pretty(&c).unwrap()), Some(c));
    }

    #[test]
    fn a_week_begins_as_before() {
        let week = |t: &str| Config::parse(t).general.week;
        assert_eq!([week(""), week("[general]\nweek_starts_monday = true"), week("[general]\nweek_starts_monday = false")], [Week::Auto, Week::Monday, Week::Sunday]);
        assert_eq!(week("[general]\nweek_starts_monday = true\nweek = \"saturday\""), Week::Saturday, "what was chosen since counts");
    }
    #[test]
    fn not_every_calendar_can_be_the_main_one() {
        let of = |main: &str| Config::parse(&format!("[general]\ncalendar = \"{main}\"\nsecond_calendar = \"chinese\"")).general;
        let read = ["persian", "chinese", "off", "maya"].map(|c| (of(c).calendar, of(c).second_calendar));
        assert_eq!(read, [Calendar::Persian, Calendar::Gregorian, Calendar::Gregorian, Calendar::Gregorian].map(|c| (c, Calendar::Chinese)));
    }
    #[test]
    fn a_file_of_another_program_holds_no_settings() {
        for t in ["", "[package]\nname = \"smooth\"", "bar = 3", "[bar"] {
            assert_eq!(Config::given(t), None, "{t:?}");
        }
        assert_eq!(Config::given("[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.always_show.push("chat".into());
        c.bar.profiles.insert("a".into(), Profile { name: "Work".into(), command: "\"C:\\b.exe\" --profile=2".into(), ..Default::default() });
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.pins = Some(vec![]);
        assert!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.profiles.is_empty(), "nobody needs it any more");
    }

    #[test]
    fn tray_icons_stay_where_they_are_dropped() {
        let mut b = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]").bar;
        let before = |k: &str| TrayDrop::Pin(Some(k.into()));
        b.drop_tray("a", &TrayDrop::Pin(None));
        assert!(b.tray_pins == ["a"] && b.zone(Island::Tray).is_some());
        b.drop_tray("b", &before("a"));
        b.drop_tray("c", &before("a"));
        b.drop_tray("a", &before("b"));
        assert_eq!(b.tray_pins, ["a", "b", "c"], "a pin moves");
        for nothing in [TrayDrop::Keep, before("c"), TrayDrop::Among("a".into())] {
            b.drop_tray("c", &nothing);
        }
        b.drop_tray("x", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["a", "b", "c"]);
        b.drop_tray("a", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["b", "c"]);
    }
    #[test]
    fn a_tray_icon_is_pinned_or_hidden() {
        let mut b = Config::default().bar;
        b.toggle_tray_pin("a");
        b.toggle_tray_pin("b");
        b.toggle_tray_hidden("a");
        assert!(b.tray_pins == ["b"] && b.tray_hidden == ["a"]);
        b.toggle_tray_pin("a");
        assert!(b.tray_pins == ["b", "a"] && b.tray_hidden.is_empty(), "whoever pins it wants to see it");
    }
    #[test]
    fn a_tray_icon_is_known_again_after_a_restart() {
        assert_eq!(tray_key("app:chat", 1), "app:chat:1");
        assert_eq!(tray_key("app:chat", 0xFFFF), "app:chat:65535");
        assert_eq!(tray_key("app:synth", 0x000A_04D2), tray_key("app:synth", 0x0021_0B3C), "the handle of a window");
        // What earlier versions have written down, with a number for every start.
        let c = Config::parse(
            r#"[bar]
            tray_pins = ["app:synth:656594", "app:chat:1", "guid:00000000000000000000000000656594", "app:synth:2165564"]
            tray_order = ["app:chat:2", "class:Some:Window:7340038"]
            tray_hidden = ["app:synth:99999", "app:chat:2", "app:old:88888"]"#,
        );
        assert_eq!(c.bar.tray_pins, ["app:synth:any", "app:chat:1", "guid:00000000000000000000000000656594"]);
        assert_eq!(c.bar.tray_order, ["app:chat:2", "class:Some:Window:any"]);
        assert_eq!(c.bar.tray_hidden, ["app:chat:2", "app:old:any"], "what is pinned is not hidden");
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn a_pill_keeps_its_last_part() {
        let mut c = Config::default();
        c.bar.toggle_part(Island::Cpu, "graph");
        c.bar.toggle_part(Island::Cpu, "icon");
        c.bar.toggle_part(Island::Cpu, "number");
        assert!(c.bar.has(Island::Cpu, "number") && !c.bar.has(Island::Cpu, "graph") && c.bar.has(Island::Memory, "number"));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_part(Island::Cpu, "graph");
        assert!(c.bar.has(Island::Cpu, "graph"));
    }
    #[test]
    fn folders_survive_and_keep_their_names_apart() {
        let mut c = Config::default();
        let (a, b) = (c.bar.add_folder("Games"), c.bar.add_folder("Games"));
        c.bar.file(a, "steam:1", true);
        c.bar.file(a, "steam:1", true);
        c.bar.file(b, "x", true);
        c.bar.file(b, "x", false);
        assert_eq!((c.bar.folders[a].apps.len(), c.bar.folders[b].name.as_str(), c.bar.folders[b].apps.len()), (1, "Games 2", 0));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Folders).count(), 1);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn pins_by_file_name_become_pins_of_icons() {
        let mut b = Bar { tray_pins: ["steam.exe", "app:chat:1", "later.exe"].map(String::from).to_vec(), ..Default::default() };
        let icons = [("chat.exe", "app:chat:1"), ("steam.exe", "app:steam:1"), ("steam.exe", "app:steam:2")];
        b.renew_tray_pins(&icons);
        assert_eq!(b.tray_pins, ["app:steam:1", "app:steam:2", "app:chat:1", "later.exe"]);
        let now = b.clone();
        b.renew_tray_pins(&icons);
        assert_eq!(b, now);
    }
    #[test]
    fn icons_go_where_the_clock_is() {
        let mut b = Bar::default();
        b.keep(Island::Status, Side::Right);
        b.show(Island::Tray);
        let at = |i| b.order.iter().position(|o| *o == i).unwrap();
        assert_eq!(at(Island::Tray) + 1, at(Island::Status));
        assert!(b.right.contains(&Island::Tray));
        b.toggle_tray_pin("a.exe");
        assert_eq!(b.tray_pins, ["a.exe"]);
        b.toggle_tray_pin("a.exe");
        assert!(b.tray_pins.is_empty());
    }
    #[test]
    fn islands_go_where_they_are_put() {
        use Island::*;
        let mut b = Bar { order: vec![Disk, Cpu, Status, Pill, Apps], ..Default::default() };
        b.place(Cpu, Side::Left, 0);
        b.place(Disk, Side::Left, 0);
        b.place(Status, Side::Right, 9);
        assert_eq!((b.part(Side::Left), b.part(Side::Center), b.part(Side::Right)), (vec![Disk, Cpu], vec![Pill, Apps], vec![Status]));
        b.place(Disk, Side::Left, 1);
        b.place(Apps, Side::Center, 0);
        assert_eq!((b.part(Side::Left), b.part(Side::Center)), (vec![Cpu, Disk], vec![Apps, Pill]));
        b.place(Disk, Side::Center, 1);
        assert_eq!((b.part(Side::Left), b.part(Side::Center), b.order.len()), (vec![Cpu], vec![Apps, Disk, Pill], 5));
    }
    #[test]
    fn a_pill_follows_the_others_until_it_has_a_part_of_its_own() {
        use Island::*;
        let mut c = Config::default();
        for i in [Cpu, Disk, Memory] {
            c.bar.show(i);
        }
        c.bar.align(Disk, Some(Side::Left));
        c.bar.align_pills(Side::Right);
        assert_eq!([Cpu, Disk, Memory].map(|i| c.bar.side(i)), [Side::Right, Side::Left, Side::Right]);
        c.bar.align(Disk, None);
        c.bar.show(Network);
        assert_eq!([Disk, Network].map(|i| c.bar.side(i)), [Side::Right; 2]);
        // Dragged elsewhere, it stays there.
        c.bar.place(Cpu, Side::Center, 0);
        c.repair();
        c.bar.align_pills(Side::Left);
        assert_eq!([Cpu, Disk].map(|i| c.bar.side(i)), [Side::Center, Side::Left]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Settings from before this was there: all pills in a corner means that they are kept there.
        let old = Config::parse("[bar]\norder = [\"pill\", \"cpu\", \"disk\", \"apps\", \"status\"]\nright = [\"cpu\", \"disk\"]");
        assert_eq!((old.bar.pills_side, old.bar.aligned.len()), (Some(Side::Right), 0));
    }
    #[test]
    fn blank_space_can_be_stacked() {
        let mut c = Config::default();
        c.bar.add_padding();
        c.bar.add_padding();
        c.bar.keep(Island::Padding(2), Side::Left);
        assert_eq!(c.bar.order.iter().filter(|i| matches!(i, Island::Padding(_))).count(), 2);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        assert!(Island::ALL.iter().all(|i| Island::from_id(&i.id()) == Some(*i)) && Island::from_id("padding-x").is_none());
    }
    #[test]
    fn a_pill_looks_like_the_others_until_told_otherwise() {
        let mut c = Config::default();
        c.bar.dress(PILLS, |s| s.fill = Fill::Outline);
        assert_eq!((c.bar.skin(Island::Cpu).fill, c.bar.skin(Island::Status).fill), (Fill::Outline, Fill::Glass));
        c.bar.dress("cpu", |s| s.zoom = true);
        c.bar.dress(PILLS, |s| s.fill = Fill::Shade);
        assert_eq!((c.bar.skin(Island::Cpu).fill, c.bar.skin(Island::Disk).fill), (Fill::Outline, Fill::Shade));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Back to how everything looks at first: nothing to write down.
        c.bar.skins.remove("cpu");
        c.bar.dress(PILLS, |s| s.fill = Fill::Glass);
        assert!(c.bar.skins.is_empty());
    }
    #[test]
    fn a_folder_that_fills_itself_respects_what_was_done_by_hand() {
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut b = Bar::default();
        let n = b.add_folder("Games");
        b.file(n, "mine", true);
        b.folders[n].turn(Purpose::Games);
        b.folders[n].fill(&ids(&["a", "b", "mine"]));
        assert_eq!(b.folders[n].apps, ["mine", "a", "b"]);
        b.file(n, "a", false);
        b.folders[n].fill(&ids(&["a", "c"]));
        assert_eq!((&b.folders[n].apps, &b.folders[n].found), (&ids(&["mine", "c"]), &ids(&["c"])));
        b.folders[n].turn(Purpose::Own);
        b.folders[n].fill(&[]);
        assert_eq!(b.folders[n].apps, ["mine", "c"]);
    }
    #[test]
    fn the_first_model_answers() {
        let mut m = Models::default();
        for name in ["one", "two"] {
            m.put(Endpoint { id: m.free_id(), name: name.into(), ..Default::default() });
        }
        assert_eq!((m.chosen().unwrap().name.as_str(), m.list[1].id.as_str()), ("one", "model-2"));
        m.list.remove(0);
        assert_eq!((m.chosen().unwrap().name.as_str(), m.free_id().as_str()), ("two", "model-1"));
        let mut c = Config { models: m, ..Default::default() };
        c.repair();
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn the_weather_goes_to_the_far_corner() {
        let mut b = Bar::default();
        b.keep(Island::Apps, Side::Left);
        b.show(Island::Weather);
        assert_eq!(b.part(Side::Left), [Island::Weather, Island::Apps]);
        assert!(!Island::Weather.is_pill() && !Island::Weather.fixed() && Island::Chat.is_pill());
    }
    #[test]
    fn a_file_from_before_still_works() {
        let c = Config::parse("[home]\ncalendar = false\ntodo = false\n[bar]\nmagnify = false\n");
        assert!(!c.home.todo && c.home.media && !c.bar.magnify && !c.bar.full);
    }
    #[test]
    fn an_island_is_in_one_row_only() {
        use Island::*;
        let [l, m, r] = Side::ALL;
        let mut c = Config::parse("[bar]\nleft = ['disk', 'tray']\nright = ['status']\norder = ['disk', 'disk', 'tray', 'pill', 'status', 'apps', 'cpu']").bar;
        assert_eq!((&c.part(l)[..], &c.part(m)[..], &c.part(r)[..]), (&[Disk, Tray][..], &[Pill, Apps, Cpu][..], &[Status][..]));
        assert_eq!(c.islands().collect::<Vec<_>>(), [Disk, Tray, Pill, Apps, Cpu, Status]);
        c.put(Github, Some(Zone::Right));
        c.put(ShowDesktop, Some(Zone::Right));
        c.put(Memory, Some(Zone::Right));
        assert_eq!(c.part(r), [Memory, Github, Status, ShowDesktop], "the corner keeps what is in it");
        c.put(Disk, Some(Zone::Center));
        c.put(Disk, Some(Zone::Center));
        c.put(Cpu, None);
        assert_eq!((&c.part(l)[..], &c.part(m)[..], c.zone(Cpu)), (&[Tray][..], &[Pill, Apps, Disk][..], None));
        c.move_to(Pill, Zone::Left, None);
        c.move_to(Apps, Zone::Left, Some(Tray));
        assert_eq!((&c.part(l)[..], &c.part(m)[..]), (&[Pill, Tray, Apps][..], &[Disk][..]));
        // What the bar cannot do without comes back into the middle.
        c.left.clear();
        c.order.retain(|i| !matches!(i, Pill | Apps));
        c.repair();
        assert!(c.part(m).contains(&Pill) && c.part(m).contains(&Apps));
        let all = Config { bar: c, ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&all).unwrap()), all);
    }
    #[test]
    fn the_button_for_the_desktop_keeps_its_corner() {
        use Island::*;
        let old = Config::parse("[bar]\norder = ['status', 'pill', 'apps', 'show-desktop']").bar;
        assert_eq!((&old.part(Side::Center)[..], &old.part(Side::Right)[..]), (&[Status, Pill, Apps][..], &[ShowDesktop][..]));
        // Elsewhere it was one of the row, and so it is wherever somebody has put it since.
        let old = Config::parse("[bar]\norder = ['show-desktop', 'status', 'pill', 'apps']").bar;
        assert_eq!((old.order[0], old.right.len()), (ShowDesktop, 0));
        assert_eq!(Config::parse("[bar]\nright = []\norder = ['status', 'pill', 'apps', 'show-desktop']").bar.order[3], ShowDesktop);
    }
    #[test]
    fn a_ready_made_layout_moves_what_is_there() {
        use Island::*;
        let mut b = Bar::default();
        assert_eq!(b.layout(), Some(Layout::Middle));
        b.put(Github, Some(Zone::Center));
        b.toggle_tray_pin("app:chat:1");
        b.arrange(Layout::Windows);
        assert_eq!((&b.part(Side::Left)[..], &b.part(Side::Center)[..], &b.part(Side::Right)[..]), (&[Apps][..], &[Pill][..], &[Disk, Memory, Cpu, Ai, Github, Tray, Status, ShowDesktop][..]));
        // Choosing it again leaves alone what was moved since.
        b.place(Memory, Side::Right, 0);
        b.arrange(Layout::Windows);
        assert_eq!((b.layout(), b.part(Side::Right)[0]), (Some(Layout::Windows), Memory));
        b.arrange(Layout::Middle);
        assert_eq!((&b.part(Side::Left)[..], &b.part(Side::Center)[..], &b.part(Side::Right)[..]), (&[][..], &[Memory, Disk, Cpu, Github, Tray, Status, Pill, Apps, Ai][..], &[ShowDesktop][..]));
        b.put(Status, Some(Zone::Right));
        assert_eq!(b.layout(), None);
        b.reset_layout();
        assert_eq!((&b.part(Side::Left)[..], &b.part(Side::Center)[..], &b.part(Side::Right)[..]), (&[][..], &[Disk, Memory, Cpu, Tray, Status, Pill, Apps, Ai][..], &[][..]));
    }
    #[test]
    fn ones_own_layout_comes_back() {
        use Island::*;
        let mut c = Config::default();
        c.bar.put(Status, Some(Zone::Right));
        c.bar.put(Github, Some(Zone::Left));
        c.bar.put(Cpu, None);
        c.bar.screens.entry("second".into()).or_default().without = vec![Memory];
        let own = c.bar.places();
        // Through every ready-made one and the file, and back.
        c.bar.arrange(Layout::Windows);
        c.bar.arrange(Layout::Middle);
        c.bar.reset_layout();
        assert!(c.bar.screens["second"].without.is_empty());
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.bar.restore_own();
        assert_eq!((c.bar.places(), &c.bar.kept), (own.clone(), &None));
        // Starting the page over can be taken back too.
        let mut again = c.reset(&["bar.order", "bar.left", "bar.right", "bar.pills_side"]);
        assert_ne!(again.bar.places(), own);
        again.bar.restore_own();
        assert_eq!(again.bar.places(), own);
        // What came or went in between is not undone.
        c.bar.arrange(Layout::Windows);
        c.bar.put(Github, None);
        c.bar.put(Weather, Some(Zone::Left));
        c.bar.restore_own();
        assert!(!c.bar.order.contains(&Github) && c.bar.order.contains(&Weather));
        assert_eq!(c.bar.zone(Status), Some(Zone::Right));
        // Nothing to keep where nothing changes, and what was moved by hand since is one's own from then on.
        let mut b = Bar::default();
        b.arrange(Layout::Middle);
        assert_eq!(b.kept, None);
        b.arrange(Layout::Windows);
        b.place(Memory, Side::Left, 0);
        let own = b.places();
        b.arrange(Layout::Middle);
        b.restore_own();
        assert_eq!(b.places(), own);
    }
    #[test]
    fn a_bar_on_some_screens() {
        let all = ["main", "left", "strip"];
        let mut b = Config::parse("[bar]\nmagnify = false").bar;
        assert_eq!(b.bars(&all), [0, 1, 2], "as before there was a choice");
        b.toggle_screen("strip", &all);
        assert_eq!((b.bars(&all), b.bars(&["main", "strip", "new"])), (vec![0, 1], vec![0, 2]));
        b.toggle_screen("main", &all);
        b.toggle_screen("left", &all);
        assert_eq!(b.bars(&all), [1], "the last one stays");
        // The only one with a bar is unplugged, so the main one stands in, until another is chosen beside it.
        assert_eq!(b.bars(&["main", "strip"]), [0]);
        b.toggle_screen("strip", &["main", "strip"]);
        assert_eq!((b.bars(&["main", "strip"]), b.screens.len()), (vec![0, 1], 0));
        b.all_screens = false;
        assert_eq!(b.bars(&all), [0]);
        assert!(b.bars(&[]).is_empty());
    }
    #[test]
    fn a_screen_differs_only_where_it_was_told_to() {
        let mut c = Config::parse("[bar]\nhide = 'covered'");
        c.bar.on_screen("tv", |s| s.hide = Some(Hide::Always));
        c.bar.on_screen("desk", |s| s.without = vec![Island::Disk, Island::Pill]);
        c.repair();
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.bar.hide = Hide::Never;
        assert_eq!((c.bar.hide_on("tv"), c.bar.hide_on("desk"), c.bar.hide_on("new")), (Hide::Always, Hide::Never, Hide::Never));
        assert_eq!((c.bar.is_on(Island::Disk, "desk"), c.bar.is_on(Island::Pill, "desk"), c.bar.is_on(Island::Disk, "tv")), (false, true, true));
        c.bar.on_screen("tv", |s| s.hide = None);
        assert!(!c.bar.screens.contains_key("tv"));
        c.bar.reset_layout();
        c.repair();
        assert!(c.bar.screens.is_empty());
        // One value of a newer version does not lose the others.
        assert!(Config::parse("[bar]\nedge = 'top'\n[bar.screens.tv]\nhide = 'later'").bar.edge == Edge::Top);
    }
    #[test]
    fn start_opens_at_its_button_until_told_otherwise() {
        let at = |raw: &str| Config::parse(raw).search.start_at;
        assert_eq!([at(""), at("[search]\nfiles = true"), at("[search]\nstart_at = 'pill'")], [StartAt::Button, StartAt::Button, StartAt::Pill]);
    }
    #[test]
    fn a_bar_is_never_upright() {
        for edge in ["left", "right"] {
            assert!(Config::parse(&format!("[bar]\nedge = '{edge}'\nheight = 44")).bar.edge == Edge::Bottom);
        }
    }
    #[test]
    fn a_size_with_a_name_is_understood() {
        for (raw, is) in
            [("'small'", 88.0), ("'normal'", 100.0), ("'large'", 114.0), ("'larger'", 130.0), ("'huge'", 100.0), ("85", 85.0), ("92.4", 92.0), ("7", 70.0), ("900", 150.0), ("true", 100.0)]
        {
            assert_eq!(Config::parse(&format!("[general]\nsize = {raw}")).general.size, is, "size = {raw}");
        }
        assert_eq!([0.0, 0.374, 0.38, 1.0].map(General::size_at), [70.0, 100.0, 100.0, 150.0]);
    }
    #[test]
    fn the_distance_stays_sane() {
        for (raw, is) in [("20", 20.0), ("-4.0", 0.0), ("90.0", 24.0), ("7.6", 8.0), ("nan", 8.0), ("'lots'", 8.0)] {
            assert_eq!(Config::parse(&format!("[bar]\ndistance = {raw}")).bar.distance, is, "distance = {raw}");
        }
    }
    #[test]
    fn the_tray_starts_next_to_the_clock() {
        use Island::*;
        let mut b = Config::parse("[bar]\norder = ['pill', 'apps', 'cpu', 'status', 'show-desktop']\nright = ['cpu', 'status', 'show-desktop']").bar;
        b.toggle_tray_pin("app:chat:1");
        assert_eq!(b.part(Side::Right), [Cpu, Tray, Status, ShowDesktop]);
        b.put(Tray, Some(Zone::Left));
        b.toggle_tray_pin("app:mail:1");
        assert_eq!(b.zone(Tray), Some(Zone::Left), "moved away later, it stays there");
    }
    #[test]
    fn the_language_of_the_keyboard_is_named_when_there_is_a_choice() {
        let status = |s: &str| Config::parse(s).status;
        let (pl, en, zh) = (0x0415_0415, 0x0409_0409, 0x0804_0804);
        let auto = status("");
        assert_eq!([auto.names_keyboard(&[pl]), auto.names_keyboard(&[pl, en]), auto.names_keyboard(&[zh])], [false, true, true]);
        assert!(status("[status]\nkeyboard = \"always\"").names_keyboard(&[pl]));
        let never = status("[status]\nkeyboard = \"never\"\nkeyboard_pill = 7");
        assert!(!never.names_keyboard(&[pl, en]) && never.keyboard_pill);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", 100.0));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn one_unknown_entry_does_not_cost_the_list() {
        // An island of a newer version, after going back to this one.
        let c = Config::parse("[bar]\norder = [\"tray\", \"status\", \"from-tomorrow\", \"apps\", \"pill\"]\npins = [\"a\", 7, \"b\"]\n");
        assert_eq!(c.bar.order, [Island::Tray, Island::Status, Island::Apps, Island::Pill]);
        assert_eq!(c.bar.pins, Some(vec!["a".into(), "b".into()]));
        let c = Config::parse("[ai.accounts]\nclaude = \"hidden\"\ncodex = \"somewhere\"\n");
        assert_eq!(c.ai.accounts, BTreeMap::from([("claude".into(), Showing::Hidden)]));
        // Nothing in it makes sense, or it is only whole with all its parts.
        assert_eq!(Config::parse("[bar]\norder = [\"x\", 1]\n").bar.order, Bar::default().order);
        assert_eq!(Config::parse("[weather.town]\nname = \"Rome\"\nregion = \"\"\nlat = \"x\"\nlon = 1.0\n").weather.town, None);
    }
    #[test]
    fn no_program_is_asked_unless_somebody_wants_it() {
        let ai = |s: &str| Config::parse(s).ai;
        assert!(!ai("[ai]\ncodex = false\n").ask_claude && !ai("").ask_codex && !ai("").orca && ai("[ai]\nask_codex = true\n").ask_codex);
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn the_sonar_bridge_is_off_until_asked_for() {
        let old = "[general]\nmedia_keys = true\n";
        assert!(!Config::parse(old).general.sonar_bridge);
        assert!(Config::parse(&format!("{old}sonar_bridge = true\n")).general.sonar_bridge);
    }
    #[test]
    fn the_chat_comes_to_the_pill_once() {
        let bar = |order: &str, rest: &str| Config::parse(&format!("[bar]\norder = [{order}]\n{rest}"));
        let model = "[[models.list]]\nid = \"model-1\"\nname = \"Muse\"\n";
        let usual = "\"cpu\", \"pill\", \"apps\", \"status\"";
        assert!(!bar(usual, "").bar.order.contains(&Island::Chat), "nobody to talk to yet");
        let mut c = bar(usual, model);
        let part = c.bar.part(c.bar.side(Island::Pill));
        assert!(part.windows(2).any(|w| w == [Island::Chat, Island::Pill]), "{part:?}");
        c.bar.order.retain(|i| *i != Island::Chat);
        assert!(!Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.order.contains(&Island::Chat), "taken off is taken off");
        let c = bar("\"pill\", \"apps\", \"status\", \"chat\"", model);
        assert_eq!(c.bar.order.last(), Some(&Island::Chat), "it stays where somebody put it");
    }
    #[test]
    fn a_pinned_chat_moves_next_to_the_pill() {
        for side in Side::ALL {
            let mut c = Config::default();
            c.bar.keep(Island::Pill, side);
            c.bar.pins = Some(vec!["a".into(), CHAT.into(), "b".into()]);
            c.repair();
            assert_eq!(c.bar.pins.as_deref().unwrap(), ["a", "b"]);
            let part = c.bar.part(side);
            assert!(part.windows(2).any(|w| w == [Island::Chat, Island::Pill]), "{part:?}");
            let was = c.clone();
            c.repair();
            assert_eq!(c, was);
        }
    }
    #[test]
    fn the_web_is_searched_with_what_was_chosen() {
        assert_eq!(SearchCfg::default().web("a b"), ("Google", "https://www.google.com/search?q=a%20b".into()));
        let own = |address: &str| SearchCfg { engine: Engine::Own, own: address.into(), ..Default::default() };
        assert_eq!(own("https://www.find.example/s?q=%s&l=en").web("50%s"), ("find.example", "https://www.find.example/s?q=50%25s&l=en".into()));
        for wrong in ["", "find.example/?q=%s", "https://find.example/", "https://%s/", "javascript:alert('%s')", "file:///c:/%s", "https://find.example/? %s", "https://me@find.example/?%s"] {
            assert_eq!(own(wrong).web("x").0, "Google", "{wrong}");
        }
        assert!(Engine::KNOWN.iter().all(|k| site(k.2).is_some()));
        assert_eq!(Engine::KNOWN.len() + 1, Engine::ALL.len());
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (1.0, "", 2));
        for (key, part) in [("shadows", (|l| l.shadows) as fn(&Look) -> f32), ("corners", |l| l.corners)] {
            let of = |v: &str| part(&Config::parse(&format!("[look]\n{key} = {v}")).look);
            assert_eq!(["0", "35.4", "-3", "1000.0", "nan", "\"dark\""].map(of), [0.0, 35.0, 0.0, 100.0, 100.0, 100.0]);
        }
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}

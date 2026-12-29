//! The boxes of quick settings that the user can change, and the way to Home Assistant for some of them.
use crate::config::{Bar, Config, Island, Own};
use crate::llm::{Bad, Request};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a box does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Does {
    /// Opens a program, a shortcut, a file, a folder or an address.
    Open,
    /// Switches something in Home Assistant.
    House,
    /// The model that runs on this PC.
    Local,
    /// Mutes the microphone.
    Mic,
    /// Another bar, such as one for games, and back.
    Mode,
    Quiet,
    Focus,
    Theme,
    Screenshot,
    Picker,
    Night,
    Cast,
    Access,
    Power,
    Airplane,
    Hotspot,
    Vpn,
    /// Battery saver.
    Saver,
    /// What a second screen shows.
    Project,
    /// Dark for every program, not only here.
    Dark,
    /// Leaves its place empty; also for what a newer version wrote.
    #[default]
    #[serde(other)]
    Nothing,
}
impl Does {
    pub const ALL: [Does; 21] = [
        Does::Open,
        Does::House,
        Does::Local,
        Does::Mic,
        Does::Mode,
        Does::Quiet,
        Does::Focus,
        Does::Theme,
        Does::Screenshot,
        Does::Picker,
        Does::Night,
        Does::Cast,
        Does::Access,
        Does::Power,
        Does::Airplane,
        Does::Hotspot,
        Does::Vpn,
        Does::Saver,
        Does::Project,
        Does::Dark,
        Does::Nothing,
    ];
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tile {
    pub does: Does,
    /// Empty is the usual name.
    pub name: String,
    /// A name from `glyphs` or a picture; empty is the usual one.
    pub icon: String,
    /// What to open, the thing in Home Assistant, or the name of the mode.
    pub to: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Boxes {
    /// Where Home Assistant is. Its key is kept by Windows, never here.
    pub house: String,
    /// The wide one, then two rows of four.
    pub list: Vec<Tile>,
}
impl Boxes {
    pub const COUNT: usize = 9;
    const FIRST: [Does; Boxes::COUNT] = [Does::Local, Does::Quiet, Does::Mic, Does::Mode, Does::Open, Does::Open, Does::Night, Does::Cast, Does::House];
}
impl Default for Boxes {
    fn default() -> Self {
        Boxes { house: String::new(), list: Boxes::FIRST.map(|does| Tile { does, ..Default::default() }).into() }
    }
}

impl Config {
    pub(crate) fn repair_boxes(&mut self) {
        let list = &mut self.boxes.list;
        list.truncate(Boxes::COUNT);
        let have = list.len();
        list.extend(Boxes::default().list.into_iter().skip(have));
        for t in list.iter_mut().filter(|t| t.does == Does::Mode) {
            if !self.modes.list.iter().any(|m| m.name == t.to) {
                t.to.clear();
            }
        }
    }
    /// The mode a box goes to: its own, or else the one for games.
    pub fn box_mode(&self, n: usize) -> Option<&str> {
        let t = self.boxes.list.get(n)?;
        Some(if t.to.is_empty() { self.modes.game.as_str() } else { &t.to }).filter(|m| !m.is_empty())
    }
    /// Go to the mode of a box, or back from it. The first time there may be none for games:
    /// then one is made, with only what a bar cannot do without and the background icons.
    pub fn flip_mode(&mut self, n: usize, usual: &str, game: &str) {
        let name = match self.box_mode(n) {
            Some(m) => m.to_string(),
            None => {
                if self.modes.list.is_empty() {
                    self.add_mode(usual);
                }
                if !self.modes.list.iter().any(|m| m.name == game) {
                    self.add_mode(game);
                    if let Some(m) = self.modes.list.last_mut() {
                        plain(&mut m.bar);
                    }
                }
                if let Some(t) = self.boxes.list.get_mut(n) {
                    t.to = game.into();
                }
                game.into()
            }
        };
        if self.modes.current != name {
            let was = self.modes.current.clone();
            self.enter(&name);
            self.modes.back = was;
            return;
        }
        let back = std::mem::take(&mut self.modes.back);
        let back = if back.is_empty() || back == name { self.modes.list.iter().map(|m| m.name.clone()).find(|m| *m != name).unwrap_or_default() } else { back };
        self.enter(&back);
    }
}
fn plain(b: &mut Bar) {
    b.order.retain(|i| matches!(i, Island::Pill | Island::Status | Island::Apps | Island::Tray));
}

// Home Assistant.

/// Something in Home Assistant that a box can switch.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub on: bool,
}

/// What each kind of thing is told when its box is pressed.
const KINDS: [(&str, &str); 16] = [
    ("light", "homeassistant/toggle"),
    ("switch", "homeassistant/toggle"),
    ("fan", "homeassistant/toggle"),
    ("cover", "homeassistant/toggle"),
    ("media_player", "homeassistant/toggle"),
    ("input_boolean", "homeassistant/toggle"),
    ("climate", "homeassistant/toggle"),
    ("humidifier", "homeassistant/toggle"),
    ("siren", "homeassistant/toggle"),
    ("group", "homeassistant/toggle"),
    ("vacuum", "vacuum/start"),
    ("scene", "scene/turn_on"),
    ("script", "script/turn_on"),
    ("automation", "automation/trigger"),
    ("button", "button/press"),
    ("input_button", "input_button/press"),
];
/// The service for a thing; `None` for a name that is none, or for what only tells something.
fn service(id: &str) -> Option<&'static str> {
    let (kind, name) = id.split_once('.')?;
    let plain = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    KINDS.iter().find(|k| plain && k.0 == kind).map(|k| k.1)
}
pub fn switchable(id: &str) -> bool {
    service(id).is_some()
}
/// It stays on or off, so its box can show which.
pub fn stays(id: &str) -> bool {
    service(id) == Some("homeassistant/toggle")
}
fn is_on(state: &str) -> bool {
    !matches!(state, "off" | "closed" | "closing" | "idle" | "standby" | "paused" | "unavailable" | "unknown" | "")
}

/// Protocol, name and port of an address, whatever page of it somebody copied.
pub fn house(url: &str) -> Result<String, Bad> {
    let url = url.trim();
    let (kind, rest) = url.split_once("://").ok_or(Bad::Address)?;
    crate::llm::address(&format!("{kind}://{}", rest.split(['/', '?', '#']).next().unwrap_or("")))
}
fn request(house: &str, path: &str, key: &str) -> Result<Request, Bad> {
    if key.trim().is_empty() {
        return Err(Bad::Key);
    }
    crate::own::request(&Own { from: format!("{}/api/{path}", self::house(house)?), ..Default::default() }, key)
}
/// Ask for everything there is.
pub fn all(house: &str, key: &str) -> Result<Request, Bad> {
    request(house, "states", key)
}
pub fn state(house: &str, key: &str, id: &str) -> Result<Request, Bad> {
    service(id).ok_or(Bad::Address)?;
    request(house, &format!("states/{id}"), key)
}
pub fn press(house: &str, key: &str, id: &str) -> Result<Request, Bad> {
    let mut r = request(house, &format!("services/{}", service(id).ok_or(Bad::Address)?), key)?;
    r.headers.push(("Content-Type", "application/json".into()));
    r.body = Some(serde_json::json!({ "entity_id": id }).to_string());
    Ok(r)
}
fn thing(v: &Value) -> Option<Thing> {
    let id = v["entity_id"].as_str().filter(|i| switchable(i))?;
    let name: String = v["attributes"]["friendly_name"].as_str().unwrap_or(id).chars().filter(|c| !c.is_control()).take(60).collect();
    Some(Thing { id: id.into(), name, on: stays(id) && is_on(v["state"].as_str().unwrap_or("")) })
}
/// One thing in an answer.
pub fn one(text: &str) -> Option<Thing> {
    thing(&serde_json::from_str(text).ok()?)
}
/// What a box could switch, by name. `None`: this is no answer of Home Assistant.
pub fn things(text: &str) -> Option<Vec<Thing>> {
    let mut v: Vec<Thing> = serde_json::from_str::<Vec<Value>>(text).ok()?.iter().filter_map(thing).collect();
    v.sort_by_key(|t| t.name.to_lowercase());
    Some(v)
}
/// Those whose name or id has all of these words.
pub fn find<'a>(all: &'a [Thing], words: &str) -> Vec<&'a Thing> {
    let words = words.to_lowercase();
    all.iter().filter(|t| words.split_whitespace().all(|w| t.id.contains(w) || t.name.to_lowercase().contains(w))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boxes_are_kept_and_mended() {
        let mut c = Config::default();
        assert_eq!(c.boxes.list.len(), Boxes::COUNT);
        c.boxes.list[4] = Tile { does: Does::Open, name: "Load models".into(), icon: "robot".into(), to: r"C:\Users\a\Load.lnk".into() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let c = Config::parse("[[boxes.list]]\ndoes = \"teleport\"\n[[boxes.list]]\ndoes = \"mode\"\nto = \"gone\"");
        assert_eq!((c.boxes.list.len(), c.boxes.list[0].does, c.boxes.list[1].to.as_str()), (Boxes::COUNT, Does::Nothing, ""));
        assert_eq!(c.boxes.list[2].does, Does::Mic, "the others are the usual ones");
    }
    #[test]
    fn the_box_for_games_goes_there_and_back() {
        let mut c = Config::default();
        c.bar.show(Island::Cpu);
        let usual = c.bar.clone();
        let flip = |c: &mut Config| c.flip_mode(3, "Usual", "Gaming");
        flip(&mut c);
        assert_eq!((c.modes.current.as_str(), c.modes.list.len()), ("Gaming", 2));
        assert!(!c.bar.order.contains(&Island::Cpu) && c.bar.order.contains(&Island::Apps));
        assert_eq!(c.modes.game, "", "no game changes the bar by itself");
        c.play(false);
        flip(&mut c);
        assert_eq!((c.modes.current.as_str(), &c.bar), ("Usual", &usual));
        flip(&mut c);
        flip(&mut c);
        assert_eq!((c.modes.current.as_str(), c.modes.list.len()), ("Usual", 2));
    }
    #[test]
    fn it_goes_back_to_where_one_was() {
        let mut c = Config::default();
        ["Work", "Stream", "Gaming"].iter().for_each(|m| c.add_mode(m));
        c.modes.game = "Gaming".into();
        c.enter("Stream");
        c.flip_mode(3, "", "");
        assert_eq!(c.modes.current, "Gaming");
        c.flip_mode(3, "", "");
        assert_eq!(c.modes.current, "Stream");
    }
    #[test]
    fn home_assistant_is_asked_as_it_wants() {
        let at = "http://homeassistant.local:8123/lovelace/0?edit=1";
        let r = press(at, "k", "light.desk").unwrap();
        assert_eq!(r.url, "http://homeassistant.local:8123/api/services/homeassistant/toggle");
        assert_eq!(r.body.as_deref(), Some(r#"{"entity_id":"light.desk"}"#));
        assert!(r.headers.contains(&("Authorization", "Bearer k".into())));
        assert!(press(at, "k", "scene.film").unwrap().url.ends_with("/scene/turn_on"));
        assert_eq!(state(at, "k", "light.desk").unwrap().url, "http://homeassistant.local:8123/api/states/light.desk");
        for id in ["sensor.heat", "light", "light.", "light.a/../../x", "light.a\"b"] {
            assert!(press(at, "k", id).is_err(), "{id}");
        }
        assert!(all(at, " ").is_err() && all("http://example.com", "k").is_err(), "a key does not travel in the open");
    }
    #[test]
    fn only_what_can_be_switched_is_offered() {
        let text = r#"[{"entity_id":"light.desk","state":"on","attributes":{"friendly_name":"Desk lamp"}},
            {"entity_id":"sensor.heat","state":"21"},{"entity_id":"scene.film","state":"2026-01-01","attributes":{}},
            {"entity_id":"cover.door","state":"closed","attributes":{"friendly_name":"Blind"}}]"#;
        let v = things(text).unwrap();
        assert_eq!(v.iter().map(|t| (t.name.as_str(), t.on)).collect::<Vec<_>>(), [("Blind", false), ("Desk lamp", true), ("scene.film", false)]);
        assert_eq!(find(&v, "LAMP desk").len(), 1);
        assert!(things("<html>").is_none());
        assert!(one(r#"{"entity_id":"light.desk","state":"on"}"#).unwrap().on);
    }
}

//! What the boxes of quick settings do that the user can change.
use crate::app::App;
use crate::jobs;
use crate::state::*;
use crate::views::topic;
use smooth_core::boxes::{self, Does, Thing};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_platform::{util, vault};

/// Where the key for Home Assistant is kept.
pub const KEY: &str = "home-assistant";

impl App {
    /// Show the settings of a box.
    pub fn box_edit(&mut self, n: usize, monitor: isize) {
        self.box_begin(n);
        self.open(What::Settings(Page::Boxes), Some(monitor), None);
    }
    /// The fields are about this box from now on.
    pub fn box_begin(&mut self, n: usize) {
        // What was typed still belongs to the one before.
        self.set_field(None);
        let Some(t) = self.st.cfg.boxes.list.get(n).cloned() else { return };
        self.st.tile = n;
        for (f, text) in [(Field::BoxName, t.name.as_str()), (Field::BoxTo, &t.to), (Field::BoxFind, "")] {
            self.st.drafts.insert(f, TextBox::new(text));
        }
        if t.does == Does::House && self.st.house.things.is_empty() && !self.st.cfg.boxes.house.is_empty() {
            self.house_ask(None);
        }
        self.dirty |= topic::VIEW;
    }
    pub fn box_does(&mut self, does: Does) {
        self.set_field(None);
        let n = self.st.tile;
        self.set(|c| {
            if let Some(t) = c.boxes.list.get_mut(n).filter(|t| t.does != does) {
                *t = boxes::Tile { does, ..Default::default() };
            }
        });
        self.box_begin(n);
    }
    /// A program or a file for the box was chosen.
    pub fn box_file(&mut self, n: usize, path: String) {
        self.set(|c| c.boxes.list.get_mut(n).into_iter().filter(|t| t.does == Does::Open).for_each(|t| t.to.clone_from(&path)));
        if self.st.tile == n {
            self.box_begin(n);
        }
    }
    pub fn box_thing(&mut self, id: String, name: String) {
        let n = self.st.tile;
        self.set(|c| c.boxes.list.get_mut(n).into_iter().filter(|t| t.does == Does::House).for_each(|t| (t.to, t.name) = (id.clone(), name.clone())));
        self.box_begin(n);
    }
    /// Go to the mode of a box, or back.
    pub fn box_mode(&mut self, n: usize) {
        self.close(true);
        self.mode(|c| c.flip_mode(n, tr("Usual"), tr("Gaming")));
    }
    pub fn box_open(&mut self, to: String) {
        self.expect();
        self.close(false);
        let link = self.link.clone();
        util::thread("open", move || {
            let script = to.to_lowercase().ends_with(".ps1");
            // Windows would open a script in an editor.
            let well = if script { util::run("powershell.exe", &format!("-ExecutionPolicy RemoteSigned -File \"{to}\""), false) } else { util::open(&to) };
            if !well {
                link.send(jobs::Msg::NotOpened(to));
            }
        });
    }

    // Home Assistant.

    /// Take the address and the key from the fields, and see whether it answers.
    pub fn house_connect(&mut self) {
        self.set_field(None);
        self.dirty |= topic::VIEW;
        let typed = self.st.draft(Field::HouseKey).trim().to_string();
        let url = match boxes::house(self.st.draft(Field::HouseUrl)) {
            Ok(u) => u,
            Err(b) => return self.st.house.test = Test::Bad(jobs::wrong(b).into()),
        };
        // A saved key only goes back to where it was meant for.
        if typed.is_empty() && url != self.st.cfg.boxes.house {
            return self.st.house.test = Test::Bad(tr("It needs a key. In Home Assistant: your profile, Security, Long-lived access tokens").into());
        }
        if let Err(b) = boxes::all(&url, if typed.is_empty() { "-" } else { &typed }) {
            return self.st.house.test = Test::Bad(jobs::wrong(b).into());
        }
        if !typed.is_empty() && vault::put(KEY, &typed).is_err() {
            return self.st.house.test = Test::Bad(tr("Windows did not keep the key").into());
        }
        self.st.drafts.insert(Field::HouseKey, TextBox::default());
        self.st.drafts.insert(Field::HouseUrl, TextBox::new(&url));
        self.st.house = House::default();
        self.set(|c| c.boxes.house = url);
        self.house_ask(None);
    }
    pub fn house_forget(&mut self) {
        self.set_field(None);
        vault::forget(KEY);
        self.st.house = House::default();
        self.set(|c| c.boxes.house.clear());
        for f in [Field::HouseUrl, Field::HouseKey] {
            self.st.drafts.insert(f, TextBox::default());
        }
        self.dirty |= topic::VIEW;
    }
    /// Ask for everything, or only how the things in the boxes are.
    pub fn house_ask(&mut self, only: Option<Vec<String>>) {
        let at = self.st.cfg.boxes.house.clone();
        if at.is_empty() {
            return;
        }
        match only {
            Some(ids) => ids.into_iter().for_each(|id| jobs::house_state(&self.link, at.clone(), id, false)),
            None => {
                self.runs += 1;
                (self.st.house.run, self.st.house.test) = (self.runs, Test::Running);
                jobs::house_all(&self.link, at, self.runs);
            }
        }
    }
    /// How are the things that have a box?
    pub fn house_look(&mut self) {
        let ids = self.st.cfg.boxes.list.iter().filter(|t| t.does == Does::House && boxes::stays(&t.to)).map(|t| t.to.clone()).collect();
        self.house_ask(Some(ids));
    }
    pub fn house_press(&mut self, id: String) {
        // It shows at once; the answer corrects it.
        if boxes::stays(&id) {
            let on = self.st.house.on.entry(id.clone()).or_default();
            *on = !*on;
        }
        jobs::house_state(&self.link, self.st.cfg.boxes.house.clone(), id, true);
        self.dirty |= topic::VIEW;
    }
    pub fn house_came(&mut self, run: u64, r: Result<Vec<Thing>, String>) {
        if self.st.house.run != run {
            return;
        }
        let h = &mut self.st.house;
        match r {
            Ok(v) => {
                h.on = v.iter().map(|t| (t.id.clone(), t.on)).collect();
                (h.things, h.test) = (v, Test::Good(String::new()));
            }
            Err(e) => h.test = Test::Bad(e),
        }
        self.dirty |= topic::VIEW;
    }
    pub fn house_said(&mut self, id: String, pressed: bool, r: Result<bool, String>) {
        match r {
            Ok(on) => drop(self.st.house.on.insert(id, on)),
            Err(e) => {
                self.st.house.on.remove(&id);
                if pressed {
                    self.say(tr("Home Assistant did not do it"), &e);
                }
            }
        }
        self.dirty |= topic::VIEW;
    }
}

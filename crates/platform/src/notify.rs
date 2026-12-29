//! Notifications that other apps show.
use crate::sqlite::Db;
use crate::Post;
use smooth_core::toast::{face, lines, link, Face};
use std::collections::HashSet;
use std::ffi::CStr;
use std::path::Path;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;
use windows::core::*;
use windows::UI::Notifications::Management::*;
use windows::UI::Notifications::*;

/// How often to look. A new one is shown up to this much late, or twice that when its words are not written down yet.
const EVERY: Duration = Duration::from_millis(250);
/// How many looks to wait for the words of a new one: 7.5 seconds.
const PATIENCE: u32 = 30;

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub app: String,
    pub aumid: String,
    pub title: String,
    pub body: String,
    /// Seconds since 1970, UTC.
    pub at: i64,
    pub face: Option<Face>,
    /// Where a click leads, when the notification says so itself.
    pub link: Option<String>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Windows does not let us read them.
    Denied,
    /// Everything there is, and which of it is new.
    All(Vec<Note>, Vec<u32>),
}
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Look,
    Remove(u32),
    Clear,
}

/// Read them from the list that Windows itself keeps. The official way to the words of a notification brings
/// some builds of Windows 11 down, along with whoever asked, as soon as there are three of them. It also leaves
/// out the pictures. `None` when the list cannot be read or looks different than expected. `known` are those
/// from the last time.
fn read(ids: &[u32], known: &[Note]) -> Option<Vec<Note>> {
    const ONE: &CStr = c"SELECT n.Payload, h.PrimaryId, n.ArrivalTime FROM Notification n JOIN NotificationHandler h ON h.RecordId = n.HandlerId WHERE n.Id = ?1 ORDER BY n.ArrivalTime DESC LIMIT 1";
    let dir = std::env::var_os("LOCALAPPDATA")?;
    let db = Db::open(&Path::new(&dir).join(r"Microsoft\Windows\Notifications\wpndatabase.db"))?;
    let mut out = vec![];
    for id in ids {
        let Some([xml, sender, at]) = db.rows(ONE, *id as i64)?.pop().and_then(|r| <[String; 3]>::try_from(r).ok()) else { continue };
        let mut lines = lines(&xml);
        let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
        out.push(Note {
            id: *id,
            app: known.iter().find(|n| n.aumid == sender).map_or_else(|| crate::apps::sender_name(&sender), |n| n.app.clone()),
            aumid: sender,
            title,
            body: lines.join("\n"),
            at: at.parse::<i64>().unwrap_or(0) / 10_000_000 - 11_644_473_600,
            face: face(&xml),
            link: link(&xml),
        });
    }
    Some(out)
}
/// The official way, in case the other one stops working.
fn ask(n: &UserNotification) -> Result<Note> {
    // Windows does not say who sent it when the program was not installed as a package.
    let info = n.AppInfo().ok();
    let mut lines = vec![];
    for b in n.Notification()?.Visual()?.Bindings()? {
        for t in b.GetTextElements()? {
            let t = t.Text()?.to_string();
            if !t.trim().is_empty() {
                lines.push(t.trim().to_string());
            }
        }
    }
    let title = if lines.is_empty() { String::new() } else { lines.remove(0) };
    Ok(Note {
        id: n.Id()?,
        app: info.as_ref().and_then(|i| i.DisplayInfo().ok()?.DisplayName().ok()).map(|s| s.to_string()).unwrap_or_default(),
        aumid: info.and_then(|i| i.AppUserModelId().ok()).map(|s| s.to_string()).unwrap_or_default(),
        title,
        body: lines.join("\n"),
        at: n.CreationTime()?.UniversalTime / 10_000_000 - 11_644_473_600,
        face: None,
        link: None,
    })
}

/// What was cleared, and what was told before. Windows may list a notification again after it was removed: when its
/// banner moves to the notification centre, or when it did not take the removal.
#[derive(Default)]
struct Ledger {
    cleared: Vec<Note>,
    told: Vec<Note>,
}
impl Ledger {
    /// Far more than there ever are at once.
    const MOST: usize = 300;
    fn keep(list: &mut Vec<Note>, n: Note) {
        list.push(n);
        if list.len() > Self::MOST {
            list.remove(0);
        }
    }
    fn clear(&mut self, n: Note) {
        Self::keep(&mut self.cleared, n);
    }
    /// The same one, not another with the same words: those come with a time of their own.
    fn is_cleared(&self, n: &Note) -> bool {
        self.cleared.iter().any(|c| c.id == n.id && c.title == n.title && c.body == n.body && (c.at - n.at).abs() < 10)
    }
    /// Which are news. `before` are those of the last look.
    fn news(&mut self, now: &[Note], before: &HashSet<u32>) -> Vec<u32> {
        let mut new = vec![];
        for n in now.iter().filter(|n| !before.contains(&n.id)) {
            if !self.told.iter().any(|t| t.id == n.id && t.title == n.title && t.body == n.body && t.at == n.at) {
                new.push(n.id);
                Self::keep(&mut self.told, n.clone());
            }
        }
        new
    }
}

pub fn start(post: Post<Event>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    crate::util::thread("notifications", move || {
        let Ok(l) = UserNotificationListener::Current() else { return post(Event::Denied) };
        let allowed = |s: Result<UserNotificationListenerAccessStatus>| s.is_ok_and(|s| s == UserNotificationListenerAccessStatus::Allowed);
        if !allowed(l.GetAccessStatus()) && !allowed(l.RequestAccessAsync().and_then(|a| a.join())) {
            post(Event::Denied);
        }
        let mut last: Vec<Note> = vec![];
        // What there was at the last look, words or not.
        let (mut looked, mut late): (Vec<u32>, u32) = (vec![], 0);
        let mut seen: Option<HashSet<u32>> = None;
        let mut ledger = Ledger::default();
        loop {
            // The change event only works for packaged apps, so look a few times a second.
            // One look costs well under a millisecond when nothing changed.
            match rx.recv_timeout(EVERY) {
                Ok(Cmd::Remove(id)) => {
                    last.iter().filter(|n| n.id == id).for_each(|n| ledger.clear(n.clone()));
                    let _ = l.RemoveNotification(id);
                    // Look again even if Windows still lists it.
                    looked.clear();
                }
                Ok(Cmd::Clear) => {
                    last.iter().for_each(|n| ledger.clear(n.clone()));
                    let _ = l.ClearNotifications();
                    looked.clear();
                }
                Ok(Cmd::Look) | Err(RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
            if !allowed(l.GetAccessStatus()) {
                continue;
            }
            let Ok(list) = l.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join()) else { continue };
            let ids: Vec<u32> = (&list).into_iter().filter_map(|n| n.Id().ok()).collect();
            if seen.is_some() && ids.len() == looked.len() && ids.iter().all(|i| looked.contains(i)) {
                continue;
            }
            let mut now = match read(&ids, &last) {
                Some(v) => v,
                None if late < PATIENCE => {
                    late += 1;
                    continue;
                }
                None => list.into_iter().filter_map(|n| ask(&n).ok()).collect(),
            };
            // One that is not written down yet is there the next time. If it never is, that is that.
            late = if now.len() < ids.len() && late < PATIENCE { late + 1 } else { 0 };
            looked = if late == 0 { ids } else { vec![] };
            now.retain(|n| !n.title.is_empty() || !n.body.is_empty());
            now.retain(|n| {
                let gone = ledger.is_cleared(n);
                if gone {
                    let _ = l.RemoveNotification(n.id);
                }
                !gone
            });
            now.sort_by_key(|n| std::cmp::Reverse(n.at));
            let ids: HashSet<u32> = now.iter().map(|n| n.id).collect();
            // What was there before we started is not news.
            let news = ledger.news(&now, seen.as_ref().unwrap_or(&HashSet::new()));
            let new = if seen.is_some() { news } else { vec![] };
            seen = Some(ids);
            if now != last {
                last = now.clone();
                post(Event::All(now, new));
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    fn note(id: u32, title: &str, at: i64) -> Note {
        Note { id, app: "Mail".into(), aumid: "mail".into(), title: title.into(), body: String::new(), at, face: None, link: None }
    }
    #[test]
    fn what_was_cleared_stays_cleared() {
        let mut l = Ledger::default();
        l.clear(note(1, "Hello", 100));
        assert!(l.is_cleared(&note(1, "Hello", 100)) && l.is_cleared(&note(1, "Hello", 105)), "back with its banner");
        assert!(!l.is_cleared(&note(2, "Hello", 101)), "said once more is another one");
        assert!(!l.is_cleared(&note(1, "Hello", 200)) && !l.is_cleared(&note(1, "Bye", 100)), "the number was given again");
    }
    #[test]
    fn one_that_was_out_of_sight_is_no_news() {
        let mut l = Ledger::default();
        let (none, one) = (HashSet::new(), HashSet::from([1]));
        assert_eq!(l.news(&[note(1, "Hello", 100)], &none), [1]);
        assert!(l.news(&[note(1, "Hello", 100)], &none).is_empty());
        assert!(l.news(&[note(1, "Hello again", 100)], &one).is_empty(), "changed in its place");
        assert_eq!(l.news(&[note(1, "Hello", 200), note(2, "Hello", 100)], &none), [1, 2]);
    }
}

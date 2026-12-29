//! What other programs on this PC say in the pill while they are busy. One line of JSON says one thing.
use serde_json::Value;
use std::time::{Duration, Instant};

/// The longest line that is read, in bytes.
pub const LINE: usize = 1024;
/// The most letters that are shown.
const TEXT: usize = 80;
const NAME: usize = 40;
/// The longest that the last words stay.
const LINGER: u64 = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Listening,
    Working,
    Error,
    Done,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Status {
        app: String,
        doing: Doing,
        text: String,
    },
    /// It is over, with last words that stay for so long.
    End(Option<(String, Duration)>),
}

/// One line for the eye: no line ends or other signs that move the text.
fn plain(v: &Value, most: usize) -> String {
    let s: String = v.as_str().unwrap_or("").chars().map(|c| if c.is_whitespace() || c.is_control() { ' ' } else { c }).collect();
    // Marks that turn the direction of the text could make it say something else.
    let s = s.replace(|c| matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'), "");
    s.trim().chars().take(most).collect()
}
/// What a line says, or what is wrong with it.
pub fn parse(line: &str) -> Result<Said, &'static str> {
    let v: Value = serde_json::from_str(line.trim_start_matches('\u{feff}').trim()).map_err(|_| "not JSON")?;
    if v["v"] != 1 {
        return Err("unknown version");
    }
    let text = plain(&v["text"], TEXT);
    match v["type"].as_str() {
        Some("status") => {
            let doing = match v["state"].as_str() {
                Some("listening") => Doing::Listening,
                Some("working") => Doing::Working,
                Some("error") => Doing::Error,
                _ => return Err("unknown state"),
            };
            let app = plain(&v["app"], NAME);
            if app.is_empty() || text.is_empty() {
                return Err("app and text must not be empty");
            }
            Ok(Said::Status { app, doing, text })
        }
        Some("end") => {
            let ms = v["linger_ms"].as_u64().unwrap_or(0).min(LINGER);
            Ok(Said::End((!text.is_empty() && ms > 0).then_some((text, Duration::from_millis(ms)))))
        }
        _ => Err("unknown type"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    client: u64,
    pub app: String,
    pub doing: Doing,
    pub text: String,
    /// When the last words go. `None` while the program is still at it.
    pub until: Option<Instant>,
}
/// What all programs say, each on a connection of its own. The latest is last.
#[derive(Clone, Debug, Default)]
pub struct Board(Vec<Status>, std::collections::BTreeSet<String>);
impl Board {
    pub fn say(&mut self, client: u64, said: Said, now: Instant) {
        let was = self.0.iter().position(|s| s.client == client).map(|i| self.0.remove(i));
        match (said, was) {
            (Said::Status { app, doing, text }, _) => {
                // Any program can choose any name, so not all of them are kept.
                if self.1.len() < 32 {
                    self.1.insert(app.clone());
                }
                self.0.push(Status { client, app, doing, text, until: None })
            }
            (Said::End(Some((text, stays))), Some(s)) => {
                let doing = if s.doing == Doing::Error { Doing::Error } else { Doing::Done };
                self.0.push(Status { doing, text, until: Some(now + stays), ..s });
            }
            (Said::End(_), _) => {}
        }
    }
    /// The connection is gone, perhaps with the program. Only last words may stay.
    pub fn close(&mut self, client: u64) {
        self.0.retain(|s| s.client != client || s.until.is_some());
    }
    pub fn tidy(&mut self, now: Instant) {
        self.0.retain(|s| s.until.is_none_or(|t| t > now));
    }
    /// Whether such a program has said something since Smooth started.
    pub fn knows(&self, name: impl Fn(&str) -> bool) -> bool {
        self.1.iter().any(|n| name(n))
    }
    pub fn latest(&self, now: Instant) -> Option<&Status> {
        self.0.iter().rfind(|s| s.until.is_none_or(|t| t > now))
    }
    /// When the next last words go.
    pub fn next(&self) -> Option<Instant> {
        self.0.iter().filter_map(|s| s.until).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn status(text: &str) -> Said {
        parse(&format!(r#"{{"v":1,"type":"status","app":"Voice Typer","state":"listening","text":"{text}","more":[1]}}"#)).unwrap()
    }
    #[test]
    fn lines_are_read_or_refused() {
        assert_eq!(status("Listening…"), Said::Status { app: "Voice Typer".into(), doing: Doing::Listening, text: "Listening…".into() });
        assert_eq!(status("a\\nb\\u202ec"), Said::Status { app: "Voice Typer".into(), doing: Doing::Listening, text: "a bc".into() });
        assert!(matches!(status(&"ż".repeat(200)), Said::Status { text, .. } if text.chars().count() == 80));
        let end = |s| parse(s).unwrap();
        assert_eq!(end(r#"{"v":1,"type":"end"}"#), Said::End(None));
        assert_eq!(end(r#"{"v":1,"type":"end","text":"Done","linger_ms":999999}"#), Said::End(Some(("Done".into(), Duration::from_secs(10)))));
        for bad in [
            "",
            "{",
            "[]",
            "1",
            r#"{"v":2,"type":"end"}"#,
            r#"{"v":1}"#,
            r#"{"v":1,"type":"status","app":"a","state":"x","text":"b"}"#,
            r#"{"v":1,"type":"status","app":"a","state":"working","text":" "}"#,
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn a_status_stays_until_it_ends() {
        let (mut b, now) = (Board::default(), Instant::now());
        let later = now + Duration::from_secs(3600);
        b.say(1, status("Listening"), now);
        assert_eq!(b.latest(later).unwrap().text, "Listening");
        b.say(2, status("Another"), now);
        assert_eq!(b.latest(now).unwrap().text, "Another");
        b.close(2);
        assert_eq!(b.latest(now).unwrap().text, "Listening", "a program that is gone says nothing");
        b.say(1, Said::End(Some(("Done".into(), Duration::from_secs(2)))), now);
        b.close(1);
        assert_eq!((b.latest(now).unwrap().text.as_str(), b.next()), ("Done", Some(now + Duration::from_secs(2))));
        assert!(b.latest(later).is_none());
        b.tidy(later);
        assert!(b.next().is_none());
        b.say(3, Said::End(None), now);
        assert!(b.latest(now).is_none());
    }
}

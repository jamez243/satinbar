//! The door through which programs on this PC say what they are doing: a named pipe that only this user can open.
use crate::Post;
use smooth_core::status::{parse, Said, LINE};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Pipes::*;
use windows::Win32::System::Threading::*;

const NAME: &str = r"\\.\pipe\smooth-status-v1";
/// How many programs can be connected at once.
const MOST: u32 = 16;
/// Whether anyone is listened to. Whoever hears no can tell the user in another way.
pub static ON: AtomicBool = AtomicBool::new(true);

#[derive(Debug)]
pub enum Event {
    Said(u64, Said),
    /// The connection is closed.
    Gone(u64),
}

/// Who may open it: the user Smooth runs as, and nobody else.
struct Lock(PSECURITY_DESCRIPTOR);
impl Lock {
    fn new() -> Result<Self> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
            let token = Owned::new(token);
            // Room for the largest identity there is; aligned for the pointer in front of it.
            let (mut user, mut n) = ([0u64; 32], 0);
            GetTokenInformation(*token, TokenUser, Some(user.as_mut_ptr() as _), size_of_val(&user) as u32, &mut n)?;
            let mut sid = PWSTR::null();
            ConvertSidToStringSidW((*(user.as_ptr() as *const TOKEN_USER)).User.Sid, &mut sid)?;
            let rule = format!("D:P(A;;GA;;;{})", sid.to_string().unwrap_or_default());
            LocalFree(Some(HLOCAL(sid.0 as _)));
            let mut out = PSECURITY_DESCRIPTOR::default();
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(rule), SDDL_REVISION_1, &mut out, None)?;
            Ok(Lock(out))
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe { LocalFree(Some(HLOCAL(self.0 .0))) };
    }
}

fn door(name: &str, lock: &Lock, first: bool) -> Result<File> {
    let rules = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: lock.0 .0, bInheritHandle: false.into() };
    // The first one must be the first anywhere, or another program has taken the name.
    let how = if first { PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE } else { PIPE_ACCESS_DUPLEX };
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    unsafe {
        let h = CreateNamedPipeW(&HSTRING::from(name), how, mode, MOST, 4096, 4096, 0, Some(&rules));
        if h.is_invalid() {
            return Err(Error::from_thread());
        }
        Ok(File::from(OwnedHandle::from_raw_handle(h.0)))
    }
}
fn wait(door: &File) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    match unsafe { ConnectNamedPipe(HANDLE(door.as_raw_handle()), None) } {
        // It came between the opening and the waiting.
        Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => Ok(()),
        r => r,
    }
}
/// Listen to one program until it leaves.
fn serve(who: u64, door: File, post: &Post<Event>) {
    let mut from = BufReader::new(&door);
    loop {
        let mut line = vec![];
        match (&mut from).take(LINE as u64 + 1).read_until(b'\n', &mut line) {
            Ok(n) if n > 0 => {}
            _ => break,
        }
        let long = line.len() > LINE;
        // Half a line is what is left of a program that broke off.
        if !long && line.last() != Some(&b'\n') {
            break;
        }
        let said = match std::str::from_utf8(&line) {
            _ if long => Err("too long"),
            _ if !ON.load(Relaxed) => Err("switched off"),
            Ok(s) => parse(s),
            Err(_) => Err("not UTF-8"),
        };
        let answer = match said {
            Ok(s) => {
                post(Event::Said(who, s));
                "{\"ok\":true}\n".to_string()
            }
            Err(e) => format!("{{\"ok\":false,\"error\":\"{e}\"}}\n"),
        };
        if (&door).write_all(answer.as_bytes()).is_err() || long {
            break;
        }
    }
    post(Event::Gone(who));
}
fn open(name: String, post: Post<Event>) {
    crate::util::thread("status", move || {
        let Ok(lock) = Lock::new() else { return };
        let (mut first, mut who) = (true, 0);
        loop {
            let Ok(d) = door(&name, &lock, first) else {
                // Every place is taken, or a Smooth that is being replaced has not left yet.
                std::thread::sleep(Duration::from_millis(if first { 2000 } else { 200 }));
                continue;
            };
            first = false;
            if wait(&d).is_err() {
                continue;
            }
            who += 1;
            let post = post.clone();
            crate::util::thread("status client", move || serve(who, d, &post));
        }
    });
}
pub fn start(post: Post<Event>) {
    open(NAME.into(), post);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc::channel, Arc, Mutex};
    #[test]
    fn a_program_says_what_it_does() {
        let (tx, rx) = channel();
        let tx = Mutex::new(tx);
        let name = format!(r"\\.\pipe\smooth-status-test-{}", std::process::id());
        open(name.clone(), Arc::new(move |e| drop(tx.lock().unwrap().send(e))));
        let call = || {
            for _ in 0..100 {
                if let Ok(f) = File::options().read(true).write(true).open(&name) {
                    return f;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            panic!("nobody opens");
        };
        let next = || rx.recv_timeout(Duration::from_secs(5)).unwrap();
        let ask = |f: &File, s: &str| {
            let mut f = f;
            f.write_all(s.as_bytes()).unwrap();
            let mut answer = String::new();
            BufReader::new(f).read_line(&mut answer).unwrap();
            answer
        };
        let (a, b) = (call(), call());
        let line = "{\"v\":1,\"type\":\"status\",\"app\":\"A\",\"state\":\"working\",\"text\":\"Busy\"}\n";
        assert_eq!(ask(&a, line), "{\"ok\":true}\n");
        let Event::Said(one, Said::Status { .. }) = next() else { panic!() };
        assert!(ask(&b, "nonsense\n").starts_with("{\"ok\":false"));
        assert_eq!(ask(&b, line), "{\"ok\":true}\n", "a bad line does no harm");
        assert!(matches!(next(), Event::Said(two, _) if two != one));
        drop(a);
        assert!(matches!(next(), Event::Gone(w) if w == one));
        assert!(ask(&b, &"x".repeat(LINE + 1)).contains("too long"));
        assert!(matches!(next(), Event::Gone(_)));
    }
}

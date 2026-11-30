//! Human-initiated, read-only page snapshots. The fixed transport runs in an isolated
//! directory and speaks DevTools over inherited pipes, never a listening debugging port.
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use image::{ImageDecoder, RgbImage};
use reqwest::Url;
use serde::Deserialize;

mod pins;
mod setup;
pub use setup::setup;

const TRANSPORT: &str = include_str!("browser/capture.cjs");
const TIMEOUT: Duration = Duration::from_secs(20);
pub(crate) const MAX_URL: usize = 4096;
const MAX_REPLY: u64 = 768 * 1024;
const MAX_TEXT: usize = 64 * 1024;
const MAX_LINKS: usize = 128;

#[derive(Debug)]
pub struct Page {
    pub url: String,
    pub title: String,
    pub text: String,
    /// (visible label, absolute HTTP(S) URL), in document order.
    pub links: Vec<(String, String)>,
    pub image: RgbImage,
}

fn bidi(ch: char) -> bool {
    matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{206f}')
}

pub fn validate_url(input: &str) -> Result<String, String> {
    let invalid = || "Enter an absolute http:// or https:// URL without credentials.".to_string();
    if input.len() > MAX_URL || input.contains(|c: char| c.is_control() || bidi(c) || c == '\\') {
        return Err(invalid());
    }
    let input = input.trim();
    let (scheme, rest) = input.split_once("://").ok_or_else(invalid)?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        || authority.is_empty()
        || authority.contains('@')
    {
        return Err(invalid());
    }
    let url = Url::parse(input).map_err(|_| invalid())?;
    if !url.has_host() || url.as_str().len() > MAX_URL {
        return Err(invalid());
    }
    Ok(url.into())
}

fn clean(input: &str, limit: usize, multiline: bool) -> String {
    let mut result = String::with_capacity(input.len().min(limit));
    for ch in input.chars() {
        let ch = match ch {
            '\n' if multiline => '\n',
            '\t' | '\n' => ' ',
            _ if ch.is_control() || bidi(ch) => continue,
            _ => ch,
        };
        if result.len() + ch.len_utf8() > limit {
            break;
        }
        result.push(ch);
    }
    result
}

struct Profile(PathBuf);
impl Profile {
    fn create() -> Result<Self, String> {
        let mut random = [0u8; 16];
        getrandom::getrandom(&mut random)
            .map_err(|_| "Could not create a private browser profile.")?;
        let path = std::env::temp_dir().join(format!(
            "eevee-browser-{:032x}",
            u128::from_le_bytes(random)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder
            .create(&path)
            .map_err(|e| format!("Could not create a private browser profile: {e}"))?;
        Ok(Self(path))
    }
}
impl Drop for Profile {
    fn drop(&mut self) {
        // A killed renderer can hold a file briefly on Windows.
        for _ in 0..5 {
            match fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
                Err(_) => std::thread::sleep(Duration::from_millis(25)),
            }
        }
    }
}

fn executable(path: &Path, cwd: &Path) -> Option<PathBuf> {
    if !path.is_absolute() || (cwd.parent().is_some() && path.starts_with(cwd)) {
        return None;
    }
    let path = path.canonicalize().ok()?;
    if cwd.parent().is_some() && path.starts_with(cwd) {
        return None;
    }
    let metadata = path.metadata().ok()?;
    if !metadata.is_file() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return None;
        }
    }
    #[cfg(windows)]
    if !path.extension()?.eq_ignore_ascii_case("exe") {
        return None;
    }
    Some(path)
}

fn on_path(names: &[&str], cwd: &Path) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|d| d.is_absolute() && (cwd.parent().is_none() || !d.starts_with(cwd)))
        .filter_map(|d| d.canonicalize().ok())
        .filter(|d| cwd.parent().is_none() || !d.starts_with(cwd))
        .find_map(|d| names.iter().find_map(|name| executable(&d.join(name), cwd)))
}

fn browser_exe(cwd: &Path) -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("EEVEE_CHROME") {
        return executable(Path::new(&path), cwd).ok_or_else(|| {
            "EEVEE_CHROME must be an absolute Chrome/Chromium executable outside the workspace."
                .into()
        });
    }
    #[cfg(target_os = "macos")]
    for app in [
        "Google Chrome.app/Contents/MacOS/Google Chrome",
        "Chromium.app/Contents/MacOS/Chromium",
    ] {
        for root in [
            Some(PathBuf::from("/Applications")),
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications")),
        ]
        .into_iter()
        .flatten()
        {
            if let Some(path) = executable(&root.join(app), cwd) {
                return Ok(path);
            }
        }
    }
    #[cfg(windows)]
    for root in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
    {
        for app in [
            r"Google\Chrome\Application\chrome.exe",
            r"Chromium\Application\chrome.exe",
        ] {
            if let Some(path) = executable(&Path::new(&root).join(app), cwd) {
                return Ok(path);
            }
        }
    }
    let names: &[&str] = if cfg!(windows) {
        &["chrome.exe", "chromium.exe"]
    } else {
        &[
            "google-chrome",
            "chromium",
            "chromium-browser",
            "google-chrome-stable",
        ]
    };
    on_path(names, cwd).ok_or_else(|| "No installed Chrome or Chromium found. Install one or set EEVEE_CHROME to its absolute executable path.".into())
}

#[cfg(unix)]
struct Worker(std::process::Child);
#[cfg(unix)]
impl Worker {
    fn spawn(command: &mut Command) -> std::io::Result<Self> {
        use std::os::unix::process::CommandExt;
        command.process_group(0).spawn().map(Self)
    }
    fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
        self.0.try_wait()
    }
}
#[cfg(unix)]
impl Drop for Worker {
    fn drop(&mut self) {
        // The group includes the helper, browser, and its subprocesses. Never kill by name.
        unsafe { libc::kill(-(self.0.id() as libc::pid_t), libc::SIGKILL) };
        let _ = self.0.wait();
    }
}

#[cfg(windows)]
use super::native_process::NativeChild as Worker;

fn launch(node: &Path, chrome: &Path, profile: &Profile, reply: File) -> Result<Worker, String> {
    let mut cmd = Command::new(node);
    cmd.current_dir(&profile.0)
        .env_clear() // No loader hooks, NODE_OPTIONS/PATH, proxy credentials or provider environment.
        .env("APPDATA", &profile.0)
        .env("LOCALAPPDATA", &profile.0)
        .env("HOME", &profile.0)
        .env("USERPROFILE", &profile.0)
        .env("TMPDIR", &profile.0)
        .env("TEMP", &profile.0)
        .env("TMP", &profile.0)
        .env("LANG", "en_US.UTF-8")
        .args([
            OsStr::new("-e"),
            OsStr::new(TRANSPORT),
            OsStr::new("--"),
            chrome.as_os_str(),
        ])
        .stdin(Stdio::null())
        .stdout(reply)
        .stderr(Stdio::null());
    #[cfg(unix)]
    cmd.env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
    #[cfg(windows)]
    for key in ["SystemRoot", "WINDIR"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let worker = Worker::spawn(&mut cmd)
        .map_err(|e| format!("Could not start the Chromium transport: {e}"))?;
    #[cfg(windows)]
    let worker = {
        let mut worker = worker;
        // On Windows this assigns the still-suspended process to a kill-on-close Job, then resumes it.
        worker
            .claim_terminal()
            .map_err(|e| format!("Could not contain the Chromium process tree: {e}"))?;
        worker
    };
    Ok(worker)
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Reply {
    Error(String),
    Page {
        url: String,
        title: String,
        text: String,
        links: Vec<(String, String)>,
        png: String,
    },
}

fn parse_reply(bytes: &[u8]) -> Result<Page, String> {
    if bytes.len() as u64 > MAX_REPLY {
        return Err("Chromium response exceeded the capture limit.".into());
    }
    let reply: Reply = serde_json::from_slice(bytes)
        .map_err(|_| "Chromium transport returned an incomplete response.")?;
    let (url, title, text, links, png) = match reply {
        Reply::Page {
            url,
            title,
            text,
            links,
            png,
        } => (url, title, text, links, png),
        Reply::Error(error) => return Err(clean(&error, 512, false)),
    };
    let url = validate_url(&url)?;
    if png.len() > 128 * 1024 {
        return Err("Chromium thumbnail exceeded the capture limit.".into());
    }
    let data = base64_simd::STANDARD
        .decode_to_vec(png.as_bytes())
        .map_err(|_| "Invalid Chromium thumbnail encoding.")?;
    let decoder = image::codecs::png::PngDecoder::new(Cursor::new(data))
        .map_err(|_| "Invalid Chromium PNG thumbnail.")?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || w > 96 || h > 80 {
        return Err("Invalid Chromium thumbnail dimensions.".into());
    }
    let image = image::DynamicImage::from_decoder(decoder)
        .map_err(|_| "Could not decode Chromium thumbnail.")?
        .into_rgb8();
    let links = links
        .into_iter()
        .take(MAX_LINKS)
        .filter_map(|(label, href)| {
            let href = validate_url(&href).ok()?;
            let label = clean(&label, 256, false);
            Some((
                if label.trim().is_empty() {
                    href.clone()
                } else {
                    label
                },
                href,
            ))
        })
        .collect();
    Ok(Page {
        url,
        title: clean(&title, 512, false),
        text: clean(&text, MAX_TEXT, true),
        links,
        image,
    })
}

pub fn capture(url: &str, cancel: &AtomicBool) -> Result<Page, String> {
    let url = validate_url(url)?;
    if cancel.load(Ordering::Acquire) {
        return Err("Browser navigation cancelled.".into());
    }
    let cwd = std::env::current_dir()
        .and_then(fs::canonicalize)
        .map_err(|_| "Workspace directory unavailable.")?;
    let (node, chrome) = setup::resolve(&cwd)?;
    parse_reply(&transport(&url, &node, &chrome, cancel)?)
}

fn transport(
    request: &str,
    node: &Path,
    chrome: &Path,
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let deadline = Instant::now() + TIMEOUT;
    let check = || {
        if cancel.load(Ordering::Acquire) {
            Err("Browser navigation cancelled.".to_owned())
        } else if Instant::now() >= deadline {
            Err("Chromium timed out while loading the page.".to_owned())
        } else {
            Ok(())
        }
    };
    check()?;
    let profile = Profile::create()?;
    let reply_path = profile.0.join("reply");
    // Keep the requested URL out of the process command line.
    fs::write(profile.0.join("request"), request)
        .map_err(|_| "Could not prepare browser navigation.")?;
    let reply = File::create_new(&reply_path).map_err(|_| "Could not prepare browser capture.")?;
    check()?;
    let mut child = launch(node, chrome, &profile, reply)?;
    let status = loop {
        check()?;
        if let Some(status) = child
            .try_wait()
            .map_err(|_| "Could not monitor Chromium transport.")?
        {
            break status;
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    drop(child); // Also terminate any remaining descendants before decoding/removing the directory.
    if !status.success() {
        return Err("The Chromium transport stopped unexpectedly. Use Node.js 18+ and a sandbox-capable Chrome or Chromium installation.".into());
    }
    let mut bytes = Vec::new();
    File::open(reply_path)
        .and_then(|f| f.take(MAX_REPLY + 1).read_to_end(&mut bytes))
        .map_err(|_| "Could not read Chromium capture.")?;
    Ok(bytes)
}

/// The only action that leaves the isolated browser. Never interpolate a URL into a shell command.
pub fn open_original(url: &str) -> Result<(), String> {
    let url = validate_url(url)?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let wide: Vec<_> = url.encode_utf16().chain(Some(0)).collect();
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                wide.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize <= 32 {
            return Err("Could not open the system browser.".into());
        }
    }
    #[cfg(unix)]
    {
        let program = if cfg!(target_os = "macos") {
            "/usr/bin/open"
        } else {
            "/usr/bin/xdg-open"
        };
        let mut child = Command::new(program)
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Could not open the system browser: {e}"))?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests;

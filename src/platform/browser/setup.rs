//! Only the explicit setup command may fetch a runtime. Navigation only resolves paths.
use super::{
    pins::{self, Asset},
    *,
};
use crate::platform::{distribution::linked, external_editor::private_directory};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

const LIMIT: u64 = 192 * 1024 * 1024;
const REPAIR: &str = "Run ev --setup-browser to prepare the browser preview.";

fn base(cwd: &Path) -> Result<PathBuf, String> {
    let path = crate::config::default_cache_dir(&|key| std::env::var_os(key))
        .filter(|path| {
            path.is_absolute()
                && !path
                    .components()
                    .any(|p| p == std::path::Component::ParentDir)
        })
        .ok_or("An absolute per-user cache directory is required for browser setup.")?;
    // Resolve even the existing prefix of a not-yet-created cache before checking the workspace.
    let prefix = path
        .ancestors()
        .find(|dir| dir.exists())
        .ok_or("Browser cache unavailable.")?;
    let actual = prefix
        .canonicalize()
        .map_err(|e| e.to_string())?
        .join(path.strip_prefix(prefix).unwrap());
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .and_then(|h| PathBuf::from(h).canonicalize().ok());
    if cwd.parent().is_some()
        && actual.starts_with(cwd)
        && (home.as_deref() != Some(cwd) || cwd.join(".git").exists())
    {
        return Err("Refusing a browser runtime cache inside the current workspace.".into());
    }
    Ok(path)
}

fn check_directory(path: &Path) -> Result<(), String> {
    let m = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if linked(&m) || !m.is_dir() {
        return Err(format!(
            "Refusing linked or non-directory cache: {}",
            path.display()
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o022 != 0 {
            return Err(format!(
                "Browser cache must be user-owned and not writable by others: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    if !path.exists()
        && let Err(e) = private_directory(path)
        && !path.exists()
    {
        return Err(e);
    }
    check_directory(path)
}

fn installed(base: &Path, asset: Asset) -> Option<PathBuf> {
    let cache = base.join("browser");
    let package = cache.join(asset.sha256);
    let binary = package.join(asset.executable);
    check_directory(base).ok()?;
    check_directory(&cache).ok()?;
    for dir in binary
        .parent()?
        .ancestors()
        .take_while(|p| p.starts_with(&package))
    {
        check_directory(dir).ok()?;
    }
    let metadata = fs::symlink_metadata(&binary).ok()?;
    if linked(&metadata) || !metadata.is_file() {
        return None;
    }
    binary.canonicalize().ok()
}

fn system_node(cwd: &Path) -> Option<PathBuf> {
    on_path(
        if cfg!(windows) {
            &["node.exe"]
        } else {
            &["node"]
        },
        cwd,
    )
}

fn candidates(cwd: &Path) -> Result<(Option<PathBuf>, Option<PathBuf>), String> {
    let explicit = std::env::var_os("EEVEE_CHROME").is_some();
    let (mut node, mut chrome) = (None, None);
    if let (Ok(base), Some((n, c))) = (base(cwd), pins::current()) {
        node = installed(&base, n);
        if !explicit {
            chrome = installed(&base, c);
        }
    }
    if chrome.is_none() {
        match browser_exe(cwd) {
            Ok(path) => chrome = Some(path),
            Err(e) if explicit => return Err(e),
            Err(_) => {}
        }
    }
    Ok((node.or_else(|| system_node(cwd)), chrome))
}

pub(super) fn resolve(cwd: &Path) -> Result<(PathBuf, PathBuf), String> {
    let (node, chrome) = candidates(cwd)?;
    Ok((
        node.ok_or_else(|| format!("Node.js unavailable. {REPAIR}"))?,
        chrome.ok_or_else(|| format!("Chromium unavailable. {REPAIR}"))?,
    ))
}

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fetch(asset: Asset, dest: &Path) -> Result<(), String> {
    let resp = ureq::AgentBuilder::new()
        .https_only(true)
        .redirects(3)
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(40))
        .timeout(Duration::from_secs(240))
        .build()
        .get(asset.url)
        .call()
        .map_err(|e| format!("Runtime download failed from {}: {e}", asset.url))?;
    if resp.status() != 200 {
        return Err(format!("Runtime download returned HTTP {}", resp.status()));
    }
    let mut src = resp.into_reader().take(LIMIT + 1);
    let mut out = File::create_new(dest).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut size = 0u64;
    loop {
        let n = src.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > LIMIT {
            return Err("Runtime download exceeded the size limit.".into());
        }
        out.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
        hash.update(&buffer[..n]);
    }
    if format!("{:x}", hash.finalize()) != asset.sha256 {
        return Err("Runtime SHA-256 mismatch. Nothing was extracted.".into());
    }
    Ok(())
}

// Extract only archives matching the compiled-in hashes. All Chromium members were inspected
// at pin time (regular files/directories); Node needs only the binary and upstream license.
fn unpack(asset: Asset, stage: &Path, node: bool) -> Result<(), String> {
    let input = stage.join("download");
    let root = asset.executable.split('/').next().unwrap();
    let license = format!("{root}/LICENSE");
    if asset.url.ends_with(".zip") {
        let file = File::open(&input).map_err(|e| e.to_string())?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        if node {
            fs::create_dir(stage.join(root)).map_err(|e| e.to_string())?;
            for member in [asset.executable, &license] {
                let mut src = archive.by_name(member).map_err(|e| e.to_string())?;
                let mut dst = File::create_new(stage.join(member)).map_err(|e| e.to_string())?;
                io::copy(&mut src, &mut dst).map_err(|e| e.to_string())?;
            }
        } else {
            archive.extract(stage).map_err(|e| e.to_string())?;
        }
    } else {
        let status = Command::new("/usr/bin/tar")
            .current_dir(stage)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args(["-xf", "download", asset.executable, &license])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .map_err(|e| format!("Cannot unpack Node with tar: {e}"))?;
        if !status.success() {
            return Err(format!("Pinned Node extraction failed ({status})."));
        }
    }
    fs::remove_file(input).map_err(|e| e.to_string())
}

fn install(base: &Path, asset: Asset, node: bool) -> Result<PathBuf, String> {
    if let Some(path) = installed(base, asset) {
        return Ok(path);
    }
    let parent = base.parent().ok_or("Invalid cache path")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    ensure_directory(base)?;
    let cache = base.join("browser");
    ensure_directory(&cache)?;
    let dest = cache.join(asset.sha256);
    if fs::symlink_metadata(&dest).is_ok() {
        return Err(format!(
            "Incomplete or unsafe managed runtime at {}. Move it aside and rerun ev --setup-browser.",
            dest.display()
        ));
    }
    let mut nonce = [0; 16];
    getrandom::getrandom(&mut nonce).map_err(|e| e.to_string())?;
    let temp = cache.join(format!(".stage-{:032x}", u128::from_le_bytes(nonce)));
    private_directory(&temp)?;
    let stage = Stage(temp);
    eprintln!(
        "Downloading and verifying {}…",
        asset.url.rsplit('/').next().unwrap()
    );
    fetch(asset, &stage.0.join("download"))?;
    unpack(asset, &stage.0, node)?;
    if !stage.0.join(asset.executable).is_file() {
        return Err("Pinned package did not contain its executable.".into());
    }
    // A concurrent successful installer can win the rename; never replace its nonempty directory.
    if let Err(e) = fs::rename(&stage.0, &dest)
        && installed(base, asset).is_none()
    {
        return Err(format!("Cannot publish browser runtime: {e}"));
    }
    installed(base, asset).ok_or_else(|| "Published runtime is not usable.".into())
}

fn probe(node: &Path, chrome: &Path) -> Result<(), String> {
    let bytes = transport("setup-probe", node, chrome, &AtomicBool::new(false))?;
    let reply: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "Incomplete browser setup response")?;
    if reply.get("ready").and_then(|v| v.as_bool()) == Some(true) {
        Ok(())
    } else {
        Err(clean(
            reply["error"]
                .as_str()
                .unwrap_or("Browser preview probe failed."),
            512,
            false,
        ))
    }
}

pub fn setup(managed: bool) -> Result<String, String> {
    let cwd = std::env::current_dir()
        .and_then(fs::canonicalize)
        .map_err(|e| e.to_string())?;
    if managed && std::env::var_os("EEVEE_CHROME").is_some() {
        return Err("Unset EEVEE_CHROME to select a fully managed browser runtime.".into());
    }
    let (node, chrome) = if managed {
        (None, None)
    } else {
        candidates(&cwd)?
    };
    let ready = |n: &Path, c: &Path| {
        format!(
            "Browser preview ready (verified rendering).\nNode: {}\nChromium: {}",
            n.display(),
            c.display()
        )
    };
    let pins = pins::current().ok_or("No managed browser runtime for this platform.");
    let explicit = std::env::var_os("EEVEE_CHROME").is_some();
    // Don't fetch anything when the installed components already render successfully.
    let initial = match (&node, &chrome) {
        (Some(n), Some(c)) => match probe(n, c) {
            Ok(()) => return Ok(ready(n, c)),
            Err(error) => Some(error),
        },
        _ => None,
    };
    let (n, c) = pins?;
    let base = base(&cwd)?;
    let mut node = match node {
        Some(path) => path,
        None => install(&base, n, true)?,
    };
    let mut chrome = match chrome {
        Some(path) => path,
        None => install(&base, c, false)?,
    };
    let mut result = match initial {
        Some(e) => Err(e),
        None => probe(&node, &chrome),
    };
    if result.is_err() && installed(&base, n).as_ref() != Some(&node) {
        node = install(&base, n, true)?;
        result = probe(&node, &chrome);
    }
    if result.is_err() && !explicit && installed(&base, c).as_ref() != Some(&chrome) {
        chrome = install(&base, c, false)?;
        result = probe(&node, &chrome);
    }
    result.map_err(|e|format!("Browser preview could not render: {e} Check Chromium's OS libraries and sandbox support{}; no machine packages or sandbox settings were changed.", if explicit {" and EEVEE_CHROME"} else {""}))?;
    Ok(ready(&node, &chrome))
}

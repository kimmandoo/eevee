use super::*;
use image::ImageEncoder;
use serde_json::json;

#[test]
fn accepts_loopback_ipv6_and_canonical_http_links() {
    assert_eq!(
        validate_url("HTTP://[::1]:8080").unwrap(),
        "http://[::1]:8080/"
    );
    assert_eq!(
        validate_url(" https://example.org/a b?q=a&b=1#docs ").unwrap(),
        "https://example.org/a%20b?q=a&b=1#docs"
    );
}

#[test]
fn rejects_non_http_ambiguous_credentials_and_terminal_controls() {
    for bad in [
        "localhost:8080",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/plain,x",
        "chrome://settings",
        "//example.org",
        "http:example.org",
        "https:////example.org",
        "http://",
        "https://me:p%40ss@example.org/",
        "https://@example.org",
        "https://example.org\\@foo/",
        "https://example.org/\x1b]52;x",
        "https://example.org/\u{202e}",
        "https://example.org/\nq",
    ] {
        assert!(validate_url(bad).is_err(), "{bad:?}");
    }
    assert!(validate_url(&format!("https://example.org/{}", "x".repeat(MAX_URL))).is_err());
    assert!(open_original("file:///local").is_err());
}

#[test]
fn rejects_relative_and_workspace_browser_executables() {
    let profile = Profile::create().unwrap();
    let cwd = profile.0.canonicalize().unwrap();
    let local = cwd.join(if cfg!(windows) {
        "chrome.exe"
    } else {
        "chromium"
    });
    File::create(&local).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&local, fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(executable(&local, &cwd).is_none());
    assert!(executable(Path::new("./chromium"), &cwd).is_none());
    #[cfg(unix)]
    {
        let other = Profile::create().unwrap();
        let alias = other.0.join("chromium");
        std::os::unix::fs::symlink(&local, &alias).unwrap();
        assert!(executable(&alias, &cwd).is_none());
    }
    drop(profile);
    assert!(!cwd.exists());
}

fn png(w: u32, h: u32) -> String {
    let mut buf = Vec::new();
    image::codecs::png::PngEncoder::new(&mut buf)
        .write_image(
            &vec![0x42; w as usize * h as usize * 3],
            w,
            h,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
    base64_simd::STANDARD.encode_to_string(&buf)
}

#[test]
fn publishes_only_bounded_clean_text_safe_links_and_verified_pixels() {
    let mut reply = json!({ "page": { "url": "https://example.org/", "title": "Top\u{2066}\npage", "text": "Line\n2\x07\u{202e}",
        "links": [["\x1bNext", "https://example.org/next"], ["code", "javascript:x"], ["auth", "https://a:b@example.org/"]], "png": png(2, 1) } });
    let page = parse_reply(&serde_json::to_vec(&reply).unwrap()).unwrap();
    assert_eq!(page.title, "Top page");
    assert_eq!(page.text, "Line\n2");
    assert_eq!(
        page.links,
        [(
            String::from("Next"),
            String::from("https://example.org/next")
        )]
    );
    assert_eq!(page.image.dimensions(), (2, 1));
    assert_eq!(page.image.get_pixel(0, 0).0, [0x42; 3]);
    assert_eq!(clean("あいう", 7, true), "あい");
    reply["page"]["png"] = png(97, 1).into();
    assert!(parse_reply(&serde_json::to_vec(&reply).unwrap()).is_err());
    reply["page"]["png"] = "no image".into();
    assert!(parse_reply(&serde_json::to_vec(&reply).unwrap()).is_err());
}

#[test]
fn failed_or_cancelled_navigation_does_not_publish_a_page() {
    assert!(
        capture("http://127.0.0.1:1/", &AtomicBool::new(true))
            .unwrap_err()
            .contains("cancelled")
    );
    assert!(
        parse_reply(b"{\"error\":\"Not installed\"}")
            .unwrap_err()
            .contains("Not installed")
    );
    assert!(parse_reply(b"{\"url\":").is_err());
    assert!(parse_reply(&vec![0; MAX_REPLY as usize + 1]).is_err());
}

#[cfg(unix)]
#[test]
fn dropping_the_worker_terminates_its_private_group() {
    let worker = Worker::spawn(Command::new("/bin/sleep").arg("20")).unwrap();
    let pid = worker.0.id() as libc::pid_t;
    assert_eq!(unsafe { libc::getpgid(pid) }, pid);
    drop(worker);
    assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
    assert_eq!(
        std::io::Error::last_os_error().raw_os_error(),
        Some(libc::ESRCH)
    );
}

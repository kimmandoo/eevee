//! Fixed native runtime archives from Node's signed SHASUMS release and Chrome for Testing Stable.
//! Both components are downloaded directly from their publishers, not bundled in Eevee.
#[derive(Clone, Copy)]
pub(super) struct Asset {
    pub url: &'static str,
    pub sha256: &'static str,
    pub executable: &'static str,
}

pub(super) fn current() -> Option<(Asset, Asset)> {
    Some(match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => (
            Asset {
                url: "https://nodejs.org/dist/v24.22.3/node-v24.22.3-darwin-arm64.tar.gz",
                sha256: "ff6e17d4874b76d272212b908cc020d6e815fba5a6c7eaaa06add725840307fd",
                executable: "node-v24.22.3-darwin-arm64/bin/node",
            },
            Asset {
                url: "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.88/mac-arm64/chrome-headless-shell-mac-arm64.zip",
                sha256: "69320f6869c4defbbdac8b8fa83aef65dc63975e83bbd06899b75dbea5c464b3",
                executable: "chrome-headless-shell-mac-arm64/chrome-headless-shell",
            },
        ),
        ("macos", "x86_64") => (
            Asset {
                url: "https://nodejs.org/dist/v24.22.3/node-v24.22.3-darwin-x64.tar.gz",
                sha256: "977614af0504c81045e7fd85596dbca0e5f951b96681516dadafedcca8c447f7",
                executable: "node-v24.22.3-darwin-x64/bin/node",
            },
            Asset {
                url: "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.88/mac-x64/chrome-headless-shell-mac-x64.zip",
                sha256: "dc1ac31965cb2ec7794aed8c66127aceea304ae15353cd56fc4b8bde44091548",
                executable: "chrome-headless-shell-mac-x64/chrome-headless-shell",
            },
        ),
        ("linux", "aarch64") => (
            Asset {
                url: "https://nodejs.org/dist/v24.22.3/node-v24.22.3-linux-arm64.tar.gz",
                sha256: "261af2af250dfd7e9f25cf151d1b2713a0adf8f10a9ad116c4947f68627affe8",
                executable: "node-v24.22.3-linux-arm64/bin/node",
            },
            Asset {
                url: "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.88/linux-arm64/chrome-headless-shell-linux-arm64.zip",
                sha256: "9f89b7ef6574e4bbf6ddda9f17f1fab5626e93d6f7d852653232d0d3554df975",
                executable: "chrome-headless-shell-linux-arm64/chrome-headless-shell",
            },
        ),
        ("linux", "x86_64") => (
            Asset {
                url: "https://nodejs.org/dist/v24.22.3/node-v24.22.3-linux-x64.tar.gz",
                sha256: "061ec3e3062115705b56b51fa9cc330ab50d34b6969387d4e4b1a50c6809acc2",
                executable: "node-v24.22.3-linux-x64/bin/node",
            },
            Asset {
                url: "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.88/linux64/chrome-headless-shell-linux64.zip",
                sha256: "63401333cc587645bfaeea7f0c90958b327d249251e23954a47f30112ca23d5b",
                executable: "chrome-headless-shell-linux64/chrome-headless-shell",
            },
        ),
        ("windows", "x86_64") => (
            Asset {
                url: "https://nodejs.org/dist/v24.22.3/node-v24.22.3-win-x64.zip",
                sha256: "e612af99f626ab415ea225af6bce5c971feb448cb5cae250bb1c3fa50c5f7d9f",
                executable: "node-v24.22.3-win-x64/node.exe",
            },
            Asset {
                url: "https://storage.googleapis.com/chrome-for-testing-public/158.0.8127.88/win64/chrome-headless-shell-win64.zip",
                sha256: "e935ea2d4633495b5e9ab7bc66bcd982806329c0ee9ecbafc1ac9596a3b34cdb",
                executable: "chrome-headless-shell-win64/chrome-headless-shell.exe",
            },
        ),
        _ => return None,
    })
}

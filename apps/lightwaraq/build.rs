//! Windows only: embed the app icon and version info (VERSIONINFO) into `lightwaraq.exe`, so
//! Explorer, the taskbar, the Start menu and Alt-Tab show the lynx.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `LIGHTWARAQ_REQUIRE_WINRES=1` turns it
//! into an error (for release and Nightly builds).

#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=LIGHTWARAQ_BUILD_CHANNEL");
    println!("cargo:rustc-check-cfg=cfg(lightwaraq_nightly_v1)");
    // Only the Nightly producer sets this; anything else is a build error, never a silent fallback.
    let nightly = match std::env::var("LIGHTWARAQ_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=lightwaraq_nightly_v1");
            true
        }
        // An empty value (an unset CI input) means the default stable build.
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported LIGHTWARAQ_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    println!("cargo:rerun-if-changed=../../assets/app-icon/lightwaraq.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/lightwaraq-nightly.ico");
    println!("cargo:rerun-if-env-changed=LIGHTWARAQ_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=LIGHTWARAQ_VERSION");
    println!("cargo:rerun-if-env-changed=LIGHTWARAQ_OVERRIDE_VERSION");
    let built_version = if nightly {
        // The feed identity: LIGHTWARAQ_VERSION, or the packaging scripts' LIGHTWARAQ_OVERRIDE_VERSION.
        match std::env::var("LIGHTWARAQ_VERSION").or_else(|_| std::env::var("LIGHTWARAQ_OVERRIDE_VERSION")) {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit LIGHTWARAQ_VERSION feed identity");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=LIGHTWARAQ_BUILT_VERSION={built_version}");
    println!("cargo:rerun-if-env-changed=LIGHTWARAQ_BUILD_SHA");
    let built_commit = std::env::var("LIGHTWARAQ_BUILD_SHA").unwrap_or_default();
    if nightly && !(built_commit.len() == 40 && built_commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) {
        eprintln!("nightly-v1 requires the exact LIGHTWARAQ_BUILD_SHA source commit");
        std::process::exit(1);
    }
    println!("cargo:rustc-env=LIGHTWARAQ_BUILD_COMMIT={built_commit}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "LightWaraq Nightly" } else { "LightWaraq" })
        .set(
            "FileDescription",
            if nightly { "LightWaraq Nightly photo library and raw developer" } else { "LightWaraq photo library and raw developer" },
        )
        .set("LegalCopyright", "Modified by Waraq. MIT OR Apache-2.0; copyright notices in NOTICE.")
        .set("OriginalFilename", "LightWaraq.exe")
        .set("InternalName", "LightWaraq")
        .set("CompanyName", "Waraq");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("LIGHTWARAQ_REQUIRE_WINRES").is_some() {
            panic!("embedding Windows resources failed: {e}");
        }
        println!("cargo:warning=lightwaraq.exe built without icon/version resources: {e}");
    }
}

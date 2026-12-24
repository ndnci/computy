//! Operating-system integration: window options, external links, file dialogs,
//! login startup, maintenance, boot/USB helpers and process icons. These were
//! Tauri host commands; their validation rules are unchanged.
use crate::{app::Computy, i18n::t, model::Report};
use computy_engine::service::AppService;
use gpui::*;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Duration,
};

pub const APP_ID: &str = "computy";

/// Height of the title bar drawn by the application on Linux. GNOME's Wayland
/// compositor provides no server-side decorations, so the window draws its own
/// (as the former GTK header bar did). The requested size grows by this height
/// so the page area keeps the previous 1440×960 viewport.
pub const TITLE_BAR_HEIGHT: f32 = 34.;

pub fn client_decorated() -> bool {
    cfg!(target_os = "linux") && !crate::capture_mode()
}

pub fn main_window_options(size: Size<Pixels>, cx: &App) -> WindowOptions {
    let capture = crate::capture_mode();
    let client = client_decorated();
    let size = if client {
        gpui::size(size.width, size.height + px(TITLE_BAR_HEIGHT))
    } else {
        size
    };
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        window_min_size: Some(gpui::size(
            px(1000.),
            px(680. + if client { TITLE_BAR_HEIGHT } else { 0. }),
        )),
        titlebar: Some(TitlebarOptions {
            title: Some(format!("Computy — {}", t("common.hardware_clearly")).into()),
            ..Default::default()
        }),
        window_decorations: Some(if client {
            WindowDecorations::Client
        } else {
            WindowDecorations::Server
        }),
        app_id: Some(APP_ID.into()),
        focus: !capture,
        ..Default::default()
    }
}

pub fn initialize_window(window: &mut Window) {
    window.set_app_id(APP_ID);
}

const EXTERNAL_HOSTS: &[&str] = &[
    "www.ndnci.com",
    "ndnci.com",
    "www.memtest.org",
    "memtest.org",
    "www.memtest86.com",
    "memtest86.com",
    "www.smartmontools.org",
    "smartmontools.org",
    "learn.microsoft.com",
    "support.apple.com",
    "kernel.org",
    "www.kernel.org",
    "github.com",
];

pub fn open_external(link: &str, cx: &mut App) {
    let Ok(parsed) = url::Url::parse(link) else {
        return;
    };
    if parsed.scheme() == "https"
        && parsed.username().is_empty()
        && parsed.password().is_none()
        && parsed
            .host_str()
            .is_some_and(|h| EXTERNAL_HOSTS.contains(&h))
    {
        cx.open_url(parsed.as_str());
    }
}

pub fn export_report(
    app: &mut Computy,
    report: Report,
    _window: &mut Window,
    cx: &mut Context<Computy>,
) {
    let Some(service) = app.backend.service().cloned() else {
        return;
    };
    let directory = dirs_documents();
    let receiver = cx.prompt_for_new_path(&directory, Some(&format!("computy-{}.json", report.id)));
    cx.spawn(async move |this, cx| {
        let Ok(Ok(Some(path))) = receiver.await else {
            return;
        };
        let result = service
            .repository
            .get(&report.id)
            .and_then(|value| serde_json::to_vec_pretty(&value).map_err(|e| e.to_string()))
            .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string()));
        let _ = this.update(cx, |this, cx| match result {
            Ok(()) => this.notify(t("platform.report_exported"), false, cx),
            Err(error) => this.notify(error, true, cx),
        });
    })
    .detach();
}

fn dirs_documents() -> PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

/// Due cleanup schedules run every minute unless a diagnostic is active.
pub fn start_housekeeping(service: Arc<AppService>) {
    std::thread::Builder::new()
        .name("computy-housekeeping".into())
        .spawn(move || {
            loop {
                if !service.active_job().is_some_and(|j| j.running)
                    && let Err(error) = computy_engine::clean::run_due(&service.data_root())
                {
                    eprintln!("Computy automation: {error}");
                }
                std::thread::sleep(Duration::from_secs(60));
            }
        })
        .ok();
}

fn autolaunch() -> Result<auto_launch::AutoLaunch, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    auto_launch::AutoLaunchBuilder::new()
        .set_app_name("Computy")
        .set_app_path(&exe.to_string_lossy())
        // The same entries as `computy-cli startup`: on Windows, never for every account
        // of the computer, even when Computy runs as an administrator.
        .set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent)
        .set_windows_enable_mode(auto_launch::WindowsEnableMode::CurrentUser)
        .set_args(&[computy_engine::startup::BACKGROUND_ARGUMENT])
        .build()
        .map_err(|e| e.to_string())
}

/// Login monitoring is enabled on first installed launch, never in development.
pub fn sync_login_startup(service: &AppService) {
    if cfg!(debug_assertions) {
        return;
    }
    if computy_engine::startup::desired(&service.data_root()).unwrap_or(false)
        && let Err(error) = autolaunch().and_then(|a| a.enable().map_err(|e| e.to_string()))
    {
        eprintln!("Computy login startup: {error}");
    }
}

/// Version 0.4.0 started at login through a macOS login item. The launch agent used since
/// does not replace it, so both would start Computy: the login item is removed once.
/// macOS may ask the person to allow it, so it is not tried on a new installation.
#[cfg(target_os = "macos")]
pub fn retire_login_item(service: &AppService, had_data: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    let done = service.data_root().join("login-item-retired.state");
    if done.exists() {
        return;
    }
    // In its own thread: the answer of the person can take minutes.
    std::thread::Builder::new()
        .name("computy-login-item".into())
        .spawn(move || {
            let removed = if had_data {
                remove_login_items("/Computy.app/Contents/MacOS/computy")
            } else {
                Ok(())
            };
            if let Err(error) =
                removed.and_then(|()| std::fs::write(&done, "true").map_err(|e| e.to_string()))
            {
                eprintln!("Computy former login item: {error}");
            }
        })
        .ok();
}

/// Removes the login items whose path ends with `suffix`. Version 0.4.0 registered the
/// program inside the application; an item that the person added points to the application.
#[cfg(target_os = "macos")]
fn remove_login_items(suffix: &str) -> Result<(), String> {
    const SCRIPT: &str = r#"on run argv
    set formerPath to item 1 of argv
    tell application "System Events"
        repeat with n from (count of login items) to 1 by -1
            set itemPath to ""
            try
                set itemPath to (path of login item n) as text
            end try
            if itemPath ends with formerPath then delete login item n
        end repeat
    end tell
end run"#;
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", SCRIPT, "--", suffix])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

pub fn startup_status() -> bool {
    autolaunch()
        .and_then(|a| a.is_enabled().map_err(|e| e.to_string()))
        .unwrap_or(false)
}

pub fn set_startup(service: &AppService, enabled: bool) -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Err("Turn on automatic startup from an installed version of Computy, not from development mode.".into());
    }
    let launcher = autolaunch()?;
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())?;
    computy_engine::startup::save_desired(&service.data_root(), enabled)
}

pub fn open_offline_tool(service: &Arc<AppService>) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        computy_engine::offline::prepare(service)?;
        Command::new("mdsched.exe")
            .spawn()
            .map_err(|e| format!("Could not open the Windows Memory Diagnostic: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        computy_engine::offline::prepare(service)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = service;
        Err("Use the standalone test path shown for your system.".into())
    }
}

pub fn boot_action(action: &str) -> Result<serde_json::Value, String> {
    #[cfg(target_os = "linux")]
    {
        match action {
            "verify" | "cancel" => computy_engine::linux_boot::request(action),
            "reboot" => computy_engine::linux_boot::reboot().map(|_| serde_json::json!(true)),
            _ => Err("platform.command_not_allowed".into()),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = action;
        Err("This automatic path is available on Linux.".into())
    }
}

pub fn usb_targets() -> Result<serde_json::Value, String> {
    #[cfg(target_os = "linux")]
    {
        computy_engine::usb_boot::targets().map(|targets| serde_json::json!(targets))
    }
    #[cfg(not(target_os = "linux"))]
    {
        Ok(serde_json::json!([]))
    }
}

pub fn prepare_usb(id: &str) -> Result<serde_json::Value, String> {
    #[cfg(target_os = "linux")]
    {
        computy_engine::usb_boot::prepare(id).map(|target| serde_json::json!(target))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = id;
        Err("Automatic USB preparation is available on Linux.".into())
    }
}

pub fn installation() -> Result<(&'static str, PathBuf), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    if executable == Path::new("/usr/bin/computy") {
        let status = Command::new("/usr/bin/dpkg-query")
            .args(["-W", "-f=${db:Status-Status}", "computy"])
            .output()
            .map_err(|e| e.to_string())?;
        if status.status.success() && status.stdout == b"installed" {
            return Ok(("deb", executable));
        }
    }
    #[cfg(target_os = "windows")]
    if let Some(parent) = executable.parent() {
        let uninstaller = parent.join("uninstall.exe");
        if uninstaller.is_file() {
            return Ok(("nsis", uninstaller));
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(bundle) = executable
        .ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
    {
        return Ok(("app", bundle.to_owned()));
    }
    Ok(("portable", executable))
}

/// Uninstall through the platform's package owner, after explicit confirmation.
pub fn uninstall(service: &AppService) -> Result<(), String> {
    if service.active_job().is_some_and(|j| j.running) {
        return Err("Stop the diagnostic before continuing.".into());
    }
    let (kind, path) = installation()?;
    if kind == "portable" {
        return Err("Delete the portable file from your file manager.".into());
    }
    #[cfg(target_os = "linux")]
    {
        let _ = path;
        let status = Command::new("/usr/bin/pkexec")
            .args(["/usr/bin/apt-get", "remove", "--yes", "computy"])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Uninstall cancelled or refused.".into());
        }
    }
    #[cfg(target_os = "windows")]
    {
        Command::new(path).spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("/usr/bin/osascript")
            .args(["-e", "on run argv\ntell application \"Finder\" to delete POSIX file (item 1 of argv)\nend run", "--"])
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Uninstall cancelled or refused.".into());
        }
    }
    if let Ok(launcher) = autolaunch()
        && launcher.is_enabled().unwrap_or(false)
    {
        let _ = launcher.disable();
    }
    Ok(())
}

/// Install a downloaded, checksum-verified release. Returns `true` when the
/// installer was opened for the user to finish (macOS disk image).
pub fn install_update(path: &Path) -> Result<bool, String> {
    let (kind, executable) = installation()?;
    #[cfg(target_os = "linux")]
    {
        let _ = executable;
        if kind != "deb" {
            return Err(
                "This copy was not installed from a package: download the new version.".into(),
            );
        }
        // apt-get resolves new dependencies; pkexec asks for the system password.
        let status = Command::new("/usr/bin/pkexec")
            .args(["/usr/bin/apt-get", "install", "--yes", "--reinstall"])
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Update cancelled or refused.".into());
        }
        Ok(false)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = kind;
        // Extract next to the executable, then swap: a running executable can
        // be renamed but not overwritten.
        let directory = path.with_extension("");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let tar = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| "C:\\Windows".into())
            .join("System32\\tar.exe");
        let status = Command::new(tar)
            .arg("-xf")
            .arg(path)
            .arg("-C")
            .arg(&directory)
            .status()
            .map_err(|e| e.to_string())?;
        let fresh = directory.join("Computy.exe");
        if !status.success() || !fresh.is_file() {
            return Err("Unreadable update archive.".into());
        }
        let previous = executable.with_extension("old.exe");
        let _ = std::fs::remove_file(&previous);
        std::fs::rename(&executable, &previous).map_err(|e| e.to_string())?;
        if let Err(error) = std::fs::copy(&fresh, &executable) {
            let _ = std::fs::rename(&previous, &executable);
            return Err(error.to_string());
        }
        Ok(false)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (kind, executable);
        Command::new("/usr/bin/open")
            .arg(path)
            .status()
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = (kind, executable, path);
        Err("Updates are not available for this platform.".into())
    }
}

/// Start the installed executable after this process exits (single instance).
pub fn relaunch_after_exit() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    // Linux reports the replaced binary as "<path> (deleted)".
    let executable = PathBuf::from(
        executable
            .to_string_lossy()
            .trim_end_matches(" (deleted)")
            .to_owned(),
    );
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Command::new("/bin/sh")
            .args(["-c", "sleep 2; exec \"$0\""])
            .arg(&executable)
            .process_group(0)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let shell = std::env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into());
        Command::new(shell)
            .raw_arg(format!(
                "/C timeout /T 2 /NOBREAK >NUL & start \"\" \"{}\"",
                executable.display()
            ))
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Application icon for a process, resolved locally from its executable.
pub fn process_icon(pid: u32) -> Option<PathBuf> {
    use std::{collections::HashMap, sync::Mutex, sync::OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Option<PathBuf>>>> = OnceLock::new();
    let executable = computy_engine::monitor::process_executable(pid)?;
    let cache = CACHE.get_or_init(Default::default);
    if let Some(value) = cache
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&executable)
    {
        return value.clone();
    }
    let value = icons::lookup(&executable);
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= 256 {
        cache.clear();
    }
    cache.insert(executable, value.clone());
    value
}

/// Edge of the decoded process icon: the avatar draws it at 20 px, so 40 px
/// stays sharp at 2× scaling.
const ICON_PIXELS: u32 = 40;

/// Small decoded image for a process icon. Icon themes often ship 256 px or
/// larger PNGs and SVGs with large canvases; decoding those at native size
/// costs megabytes per icon in RAM and in the GPU atlas for a 20 px avatar.
pub fn process_image(pid: u32) -> Option<Arc<RenderImage>> {
    let path = process_icon(pid)?;
    icon_image(&path)
}

pub fn icon_image(path: &Path) -> Option<Arc<RenderImage>> {
    use std::{collections::HashMap, sync::Mutex, sync::OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Option<Arc<RenderImage>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(value) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(path) {
        return value.clone();
    }
    let value = decode_icon(path, ICON_PIXELS).map(|frame| {
        Arc::new(RenderImage::new(smallvec::SmallVec::from_elem(
            image::Frame::new(frame),
            1,
        )))
    });
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= 256 {
        cache.clear();
    }
    cache.insert(path.to_owned(), value.clone());
    value
}

/// Decode and scale an icon file to a BGRA square of `edge` pixels.
fn decode_icon(path: &Path, edge: u32) -> Option<image::RgbaImage> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > 8 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg") || e.eq_ignore_ascii_case("svgz"));
    let mut rgba = if is_svg {
        let tree = resvg::usvg::Tree::from_data(
            &bytes,
            &resvg::usvg::Options::default(),
            &resvg::usvg::Resolvers::default(),
        )
        .ok()?;
        let size = tree.size();
        let scale = edge as f32 / size.width().max(size.height()).max(1.);
        let mut pixmap = resvg::tiny_skia::Pixmap::new(edge, edge)?;
        let dx = (edge as f32 - size.width() * scale) / 2.;
        let dy = (edge as f32 - size.height() * scale) / 2.;
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_row(scale, 0., 0., scale, dx, dy),
            &mut pixmap.as_mut(),
        );
        // tiny-skia stores premultiplied RGBA; GPUI expects straight BGRA.
        let mut data = pixmap.take();
        for px in data.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            if a > 0 && a < 255 {
                for channel in &mut px[..3] {
                    *channel = ((*channel as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        image::RgbaImage::from_raw(edge, edge, data)?
    } else {
        let decoded = image::load_from_memory(&bytes).ok()?;
        decoded
            .resize(edge, edge, image::imageops::FilterType::Triangle)
            .into_rgba8()
    };
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    Some(rgba)
}

#[cfg(target_os = "linux")]
mod icons {
    //! Desktop-entry and icon-theme lookup without GTK.
    use std::{
        path::{Path, PathBuf},
        sync::OnceLock,
    };

    fn normalized(value: &str) -> String {
        value
            .to_lowercase()
            .trim_end_matches(".desktop")
            .trim_start_matches("google-")
            .trim_start_matches("microsoft-")
            .trim_end_matches("-stable")
            .trim_end_matches("-beta")
            .replace([' ', '_'], "-")
    }

    fn data_dirs() -> Vec<PathBuf> {
        let mut dirs = vec![];
        if let Some(home) = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        {
            dirs.push(home);
        }
        let system =
            std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        dirs.extend(
            system
                .split(':')
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
        );
        dirs.push(PathBuf::from("/var/lib/flatpak/exports/share"));
        dirs
    }

    struct Entry {
        id: String,
        exec: Option<String>,
        icon: String,
    }

    fn entries() -> &'static [Entry] {
        static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
        ENTRIES.get_or_init(|| {
            let mut result = vec![];
            for dir in data_dirs() {
                let Ok(files) = std::fs::read_dir(dir.join("applications")) else {
                    continue;
                };
                for file in files.flatten() {
                    let path = file.path();
                    if path.extension().is_none_or(|e| e != "desktop") {
                        continue;
                    }
                    let Ok(text) = std::fs::read_to_string(&path) else {
                        continue;
                    };
                    let mut exec = None;
                    let mut icon = None;
                    let mut in_entry = false;
                    for line in text.lines() {
                        if line.starts_with('[') {
                            in_entry = line == "[Desktop Entry]";
                            continue;
                        }
                        if !in_entry {
                            continue;
                        }
                        if let Some(value) = line.strip_prefix("Exec=") {
                            exec = value
                                .split_whitespace()
                                .find(|part| !part.contains('='))
                                .map(|p| p.trim_matches('"').to_owned());
                        } else if let Some(value) = line.strip_prefix("Icon=") {
                            icon = Some(value.trim().to_owned());
                        }
                    }
                    if let Some(icon) = icon {
                        result.push(Entry {
                            id: path
                                .file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or_default()
                                .to_owned(),
                            exec,
                            icon,
                        });
                    }
                }
            }
            result
        })
    }

    fn resolve(icon: &str) -> Option<PathBuf> {
        let path = Path::new(icon);
        if path.is_absolute() {
            return path.is_file().then(|| path.to_owned());
        }
        for dir in data_dirs() {
            for theme in ["hicolor", "Adwaita", "Yaru"] {
                for size in ["48x48", "64x64", "32x32", "128x128", "256x256", "scalable"] {
                    for ext in ["png", "svg"] {
                        let candidate = dir.join(format!("icons/{theme}/{size}/apps/{icon}.{ext}"));
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
            for ext in ["png", "svg"] {
                let candidate = dir.join(format!("pixmaps/{icon}.{ext}"));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    }

    pub fn lookup(executable: &Path) -> Option<PathBuf> {
        let stem = normalized(executable.file_name()?.to_str()?);
        let entry = entries().iter().find(|entry| {
            let exec = entry.exec.as_deref().unwrap_or("");
            let name = Path::new(exec)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("");
            normalized(name) == stem
                || Path::new(exec) == executable
                || normalized(entry.id.rsplit('.').next().unwrap_or("")) == stem
        })?;
        resolve(&entry.icon)
    }
}

#[cfg(not(target_os = "linux"))]
mod icons {
    use std::path::{Path, PathBuf};
    pub fn lookup(executable: &Path) -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        let executable = executable
            .ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"))
            .unwrap_or(executable);
        let icon = file_icon_provider::get_file_icon(executable, 32).ok()?;
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, icon.width, icon.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().ok()?;
            writer.write_image_data(&icon.pixels).ok()?;
        }
        let path = std::env::temp_dir().join(format!(
            "computy-icon-{:x}.png",
            executable
                .to_string_lossy()
                .bytes()
                .fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(b as u64))
        ));
        std::fs::write(&path, bytes).ok()?;
        Some(path)
    }
}

#[cfg(all(test, target_os = "macos"))]
mod login_item_tests {
    // Not `super::*`: it brings the `test` attribute of GPUI.
    use super::remove_login_items;
    use std::process::Command;

    fn system_events(command: &str) -> String {
        let output = Command::new("/usr/bin/osascript")
            .args([
                "-e",
                &format!("tell application \"System Events\" to {command}"),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{command}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    /// It changes the login items of the account, so only CI runs it (`--ignored`).
    #[test]
    #[ignore = "changes the login items of the account"]
    fn only_the_login_item_of_the_former_version_is_removed() {
        let root = std::env::temp_dir().join(format!("computy-login-item-{}", std::process::id()));
        let application = root.join("Computy.app");
        let program = application.join("Contents/MacOS/computy");
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::copy("/usr/bin/true", &program).unwrap();
        let other = "/System/Applications/Calculator.app";
        // The first command is the one of version 0.4.0.
        for (name, path) in [
            ("computy", program.to_str().unwrap()),
            ("Calculator", other),
        ] {
            system_events(&format!(
                "make login item at end with properties {{name:\"{name}\",path:\"{path}\",hidden:false}}"
            ));
        }
        let before = system_events("get the path of every login item");
        assert!(before.contains("Contents/MacOS/computy"), "{before}");

        remove_login_items("/Computy.app/Contents/MacOS/computy").unwrap();

        let after = system_events("get the path of every login item");
        system_events("delete login item \"Calculator\"");
        std::fs::remove_dir_all(&root).unwrap();
        assert!(!after.contains("Contents/MacOS/computy"), "{after}");
        assert!(after.contains(other), "{after}");
    }
}

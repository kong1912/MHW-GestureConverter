#![windows_subsystem = "windows"]
//! MotionConverter: MMD dance (.vmd) -> MHW hunter gesture. Window by default; command-line checks with -- options.
#[cfg(feature = "dev")] mod dev;
mod bytes; mod bc7; mod gamedata; mod tex; mod model; mod convert; mod faces; mod sound; mod gui; mod lmt; mod zipw; mod math; mod pmx; mod retarget; mod sjis; mod skel; mod vmd;

/// where settings (work/) and made zips (out/) go: the exe's own folder when we may write there (portable use),
/// else %APPDATA%\MotionConverter (for example when the exe sits under Program Files)
fn app_dir() -> std::path::PathBuf {
    if let Ok(v) = std::env::var("MOTIONCONVERTER_HOME") { if !v.is_empty() { return v.into(); } }
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(|x| x.to_path_buf())).unwrap_or(".".into());
    let probe = exe.join("work").join(".write_test");
    if std::fs::create_dir_all(exe.join("work")).is_ok() && std::fs::write(&probe, b"").is_ok() { let _ = std::fs::remove_file(&probe); return exe; }
    std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("MotionConverter")).unwrap_or(exe)
}
/// options that open the window (anything else starting with -- is a command-line tool)
const WINDOW_FLAGS: &[&str] = &["--shot", "--slot", "--time", "--zip", "--yaw", "--model", "--view", "--zoom", "--closeup", "--sound", "--sound-at"];
static ICON_PNG: &[u8] = include_bytes!("app_icon.png");
#[link(name = "kernel32")]
extern "system" { fn AttachConsole(pid: u32) -> i32; }

fn window(a: &[String]) {
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let shot = get("--shot").map(std::path::PathBuf::from);
    let files: Vec<std::path::PathBuf> = a.iter().skip(1).filter(|x| !x.starts_with("--") && std::path::Path::new(x).exists() && Some(x.as_str()) != get("--shot").as_deref() && Some(x.as_str()) != get("--model").as_deref() && Some(x.as_str()) != get("--sound").as_deref()).map(Into::into).collect();
    let slot = get("--slot").and_then(|x| x.parse().ok());
    let time: Option<f64> = get("--time").and_then(|x| x.parse().ok());
    let yaw: Option<f32> = get("--yaw").and_then(|x| x.parse().ok());
    let model = get("--model");
    let view: Option<u8> = get("--view").and_then(|x| x.parse().ok());
    let closeup = a.iter().any(|x| x == "--closeup");
    let zoom: Option<f32> = get("--zoom").and_then(|x| x.parse().ok());
    let sound = get("--sound"); let sound_at: f64 = get("--sound-at").and_then(|x| x.parse().ok()).unwrap_or(1.0);
    let shot_zip = a.iter().any(|x| x == "--zip");
    if shot.is_some() { if let Err(e) = gamedata::load() { eprintln!("{} (run with --chunk <folder> first)", e); return; } }
    let icon = image::load_from_memory(ICON_PNG).unwrap().to_rgba8();
    let mut vp = eframe::egui::ViewportBuilder::default();
    if shot.is_some() { vp = vp.with_position([-20000.0, 0.0]).with_taskbar(false).with_active(false); }
    let opts = eframe::NativeOptions {
        viewport: vp.with_title("MHW Motion Converter").with_inner_size([1300.0, 880.0]).with_min_inner_size([1100.0, 760.0])
            .with_icon(std::sync::Arc::new(eframe::egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() })),
        centered: shot.is_none(), ..Default::default()
    };
    let _ = eframe::run_native("MHW Motion Converter", opts, Box::new(move |cc| {
        gui::fonts(&cc.egui_ctx);
        let make = move |ctx: &eframe::egui::Context| {
        let mut app = gui::App::new(ctx, app_dir(), shot, shot_zip, files, slot);
        if let Some(t) = time { gui::set_time(&mut app, t); }
        if let Some(y) = yaw { gui::set_yaw(&mut app, y); }
        if let Some(m) = &model { gui::set_model_cli(&mut app, std::path::Path::new(m)); }
        if let Some(v) = view { gui::set_view(&mut app, v); }
        if closeup { gui::set_closeup(&mut app); }
        if let Some(z) = zoom { gui::set_zoom(&mut app, z); }
        if let Some(sp) = &sound { gui::add_sound_cli(&mut app, std::path::Path::new(sp), (sound_at * 60.0) as u32); }
        app
        };
        // the game files come from the player's own chunk: ask for it on the first start
        Ok(Box::new(gui::Root::new(&cc.egui_ctx, gamedata::load().err(), Box::new(make))))
    }));
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cli = a.get(1).map(|s| s.starts_with("--") && !WINDOW_FLAGS.contains(&s.as_str())).unwrap_or(false);
    if !cli { window(&a); return; }
    unsafe { AttachConsole(u32::MAX); }
    if a.get(1).map(|s| s.as_str()) == Some("--chunk") {
        // --chunk <unpacked chunk folder>: copy the game files the app needs (what the first-start screen does)
        match a.get(2).ok_or("usage: --chunk <unpacked chunk folder>".to_string()).and_then(|p| gamedata::import(std::path::Path::new(p))) {
            Ok(()) => println!("game files copied to {}", gamedata::cache_dir().display()),
            Err(e) => { eprintln!("{}", e); std::process::exit(1); }
        }
        return;
    }
    if let Err(e) = gamedata::load() { eprintln!("note: {} (run with --chunk <folder> first)", e); }
    #[cfg(feature = "dev")]
    dev::run(&a);
    #[cfg(not(feature = "dev"))]
    println!("usage: MotionConverter [dance.vmd | pose.vpd | files ...]  opens the window
       MotionConverter --chunk <unpacked chunk folder>  copies the game files the app needs
(developer commands need a build with --features dev)");
}

//! Desktop app (Windows / macOS / Linux) built with GPUI via `gpui-kit`.
//!
//! Depends on `app_core` directly (no FFI, no tokio) and draws only with `app_ui`
//! components. See docs/ARCHITECTURE.md.
//!
//! ```text
//! app_desktop                          normal app; the list is saved in the user data dir
//! app_desktop --data <file.json>       use another file (e.g. a throwaway one)
//! app_desktop --screen <route>         start on another screen (see app.rs `Route`)
//! app_desktop --scenario <name>        open a fixed state (see <screen>/scenarios.rs)
//! app_desktop --gallery                every component in every state
//! app_desktop --list                   print scenario names
//! app_desktop ... --theme light|dark   force a theme
//! app_desktop ... --size WxH           override the window size
//! ```

mod app;
mod commands;
mod project;
mod scenarios;
mod todo;

use std::{path::PathBuf, sync::Arc};

use app_core::{JsonFile, TodoStore};
use app_ui::{ThemeMode, layout};
use gpui_kit::*;

use app::{AppRoot, Host, Route};
use scenarios::Scenario;

const GALLERY_SIZE: (f32, f32) = (1120., 2300.);
/// `<data dir>/<app id>/todos.json` (`~/.local/share`, `~/Library/Application Support`,
/// `%APPDATA%`), or `todos.json` in the working dir if the OS has none.
fn default_data_file() -> PathBuf {
    dirs::data_dir()
        .map(|d| d.join(project::APP_ID))
        .unwrap_or_default()
        .join("todos.json")
}

enum Mode {
    App,
    Scenario(&'static dyn Scenario),
    Gallery,
}

struct Args {
    mode: Mode,
    theme: ThemeMode,
    size: Option<(f32, f32)>,
    data: Option<PathBuf>,
    route: Route,
}

fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let mut out = Args {
        mode: Mode::App,
        theme: ThemeMode::System,
        size: None,
        data: None,
        route: Route::Todo,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--list" => {
                for s in scenarios::all() {
                    let (w, h) = s.size();
                    println!("{:<22} {w:>4}x{h:<4} {}", s.name(), s.about());
                }
                let (w, h) = GALLERY_SIZE;
                println!(
                    "{:<22} {w:>4}x{h:<4} mọi component, mọi trạng thái",
                    "gallery"
                );
                std::process::exit(0);
            }
            "--gallery" => out.mode = Mode::Gallery,
            "--scenario" => {
                let name = args.next().ok_or("--scenario needs a name (see --list)")?;
                out.mode = if name == "gallery" {
                    Mode::Gallery
                } else {
                    Mode::Scenario(
                        scenarios::find(&name)
                            .ok_or(format!("unknown scenario '{name}' (see --list)"))?,
                    )
                };
            }
            "--theme" => {
                out.theme = match args.next().as_deref() {
                    Some("light") => ThemeMode::Light,
                    Some("dark") => ThemeMode::Dark,
                    Some("system") => ThemeMode::System,
                    _ => return Err("--theme needs light, dark or system".into()),
                };
            }
            "--size" => {
                let v = args.next().ok_or("--size needs WxH")?;
                let (w, h) = v.split_once('x').ok_or("--size needs WxH")?;
                out.size = Some((
                    w.parse().map_err(|_| "bad width")?,
                    h.parse().map_err(|_| "bad height")?,
                ));
            }
            "--data" => out.data = Some(args.next().ok_or("--data needs a file path")?.into()),
            "--screen" => {
                let name = args.next().ok_or("--screen needs a name")?;
                out.route = Route::parse(&name).ok_or_else(|| {
                    let names: Vec<_> = Route::ALL.iter().map(|r| r.name()).collect();
                    format!("unknown screen '{name}' (one of: {})", names.join(", "))
                })?;
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    Ok(out)
}

fn window_options(title: &str, (w, h): (f32, f32), fixed_origin: bool, cx: &App) -> WindowOptions {
    let bounds = if fixed_origin {
        // Snapshots: top-left, exact size, so a screen grab equals the window.
        WindowBounds::Windowed(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(w), px(h)),
        })
    } else {
        WindowBounds::centered(size(px(w), px(h)), cx)
    };
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_string().into()),
            ..Default::default()
        }),
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(layout::MIN_WIDTH), px(layout::MIN_HEIGHT))),
        ..Default::default()
    }
}

fn main() {
    let args = parse_args().unwrap_or_else(|e| {
        eprintln!("app_desktop: {e}");
        std::process::exit(2);
    });

    gpui_kit::application()
        .with_assets(app_ui::assets())
        .run(move |cx: &mut App| {
            app_ui::init(args.theme, cx);
            todo::bind_keys(cx);

            let opened = match args.mode {
                Mode::Gallery => {
                    let opts =
                        window_options("Gallery", args.size.unwrap_or(GALLERY_SIZE), true, cx);
                    gpui_kit::open_window(opts, cx, |window, cx| {
                        cx.new(|cx| app_ui::gallery::Gallery::new(project::NAME, window, cx))
                    })
                    .map(|_| ())
                }
                Mode::Scenario(s) => {
                    let opts = window_options(s.name(), args.size.unwrap_or(s.size()), true, cx);
                    gpui_kit::open_window(opts, cx, |window, cx| {
                        let view = s.open(window, cx);
                        cx.new(|_| Host(view))
                    })
                    .map(|_| ())
                }
                Mode::App => {
                    // In a real app this would be your session / dependency container.
                    let path = args.data.clone().unwrap_or_else(default_data_file);
                    // An unreadable file is left untouched; this launch runs in memory.
                    let (store, open_failed) = match TodoStore::open(JsonFile::new(&path)) {
                        Ok(store) => (store, false),
                        Err(err) => {
                            eprintln!("app_desktop: {}: {err}", path.display());
                            (TodoStore::new(), true)
                        }
                    };
                    let store = Arc::new(store);
                    let opts = window_options(
                        project::NAME,
                        args.size.unwrap_or(scenarios::WIDE),
                        false,
                        cx,
                    );
                    let route = args.route;
                    gpui_kit::open_window(opts, cx, |window, cx| {
                        cx.new(|cx| AppRoot::new(route, store, open_failed, window, cx))
                    })
                    .map(|_| ())
                }
            };
            opened.expect("failed to open window");
            cx.activate(true);
        });
}

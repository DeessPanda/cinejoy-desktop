use std::env;
use tao::{
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::KeyCode,
    window::{Fullscreen, WindowBuilder},
};
use wry::WebViewBuilder;

#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use wry::WebViewBuilderExtUnix;

const USER_AGENT: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36";
const ICON_RAW: &[u8] = include_bytes!("../icon_128.rgba");

fn print_help() {
    println!("Cinejoy Desktop App");
    println!("Usage: cinejoy-desktop [OPTIONS] [URL]");
    println!();
    println!("Options:");
    println!("  -s, --search <QUERY>   Open search directly for query (e.g., --search avengers)");
    println!("  -h, --help             Print this help message");
    println!();
    println!("Keyboard Shortcuts in App:");
    println!("  F11                    Toggle Fullscreen");
    println!("  F5 / Ctrl+R            Reload");
    println!("  Alt + Left Arrow       Navigate Back");
    println!("  Alt + Right Arrow      Navigate Forward");
}

fn main() -> wry::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut target_url = "https://cinejoy.pk/".to_string();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "-s" | "--search" => {
                if i + 1 < args.len() {
                    let query = &args[i + 1];
                    target_url = format!("https://cinejoy.pk/search/{}", query);
                    i += 1;
                }
            }
            other if !other.starts_with('-') => {
                target_url = other.to_string();
            }
            _ => {}
        }
        i += 1;
    }

    let event_loop = EventLoop::new();

    let icon = tao::window::Icon::from_rgba(ICON_RAW.to_vec(), 128, 128).ok();

    let mut window_builder = WindowBuilder::new()
        .with_title("Cinejoy")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 720.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(800.0, 500.0))
        .with_resizable(true);

    if let Some(ic) = icon {
        window_builder = window_builder.with_window_icon(Some(ic));
    }

    let window = window_builder.build(&event_loop).unwrap();

    #[cfg(target_os = "linux")]
    let builder = {
        let vbox = window.default_vbox().expect("Failed to get GTK vbox");
        WebViewBuilder::new_gtk(vbox)
    };

    #[cfg(not(target_os = "linux"))]
    let builder = WebViewBuilder::new(&window);

    // Injected helper script for keyboard navigation and quality of life
    let init_script = r#"
        window.addEventListener('keydown', (e) => {
            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'r') {
                e.preventDefault();
                window.location.reload();
            }
        });
    "#;

    let webview = builder
        .with_url(&target_url)
        .with_autoplay(true)
        .with_devtools(true)
        .with_user_agent(USER_AGENT)
        .with_back_forward_navigation_gestures(true)
        .with_initialization_script(init_script)
        .build()?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::KeyboardInput { event: key_event, .. } => {
                    if key_event.state == ElementState::Pressed {
                        match key_event.physical_key {
                            KeyCode::F11 => {
                                let is_fullscreen = window.fullscreen().is_some();
                                if is_fullscreen {
                                    window.set_fullscreen(None);
                                } else {
                                    window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                                }
                            }
                            KeyCode::F5 => {
                                let _ = webview.evaluate_script("window.location.reload()");
                            }
                            KeyCode::ArrowLeft => {
                                // Alt+Left or Back
                                let _ = webview.evaluate_script("if (event && event.altKey) { window.history.back(); }");
                            }
                            KeyCode::ArrowRight => {
                                // Alt+Right or Forward
                                let _ = webview.evaluate_script("if (event && event.altKey) { window.history.forward(); }");
                            }
                            KeyCode::Escape => {
                                if window.fullscreen().is_some() {
                                    window.set_fullscreen(None);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            },
            _ => (),
        }
    });
}

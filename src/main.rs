use std::env;
use tao::{
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::KeyCode,
    window::WindowBuilder,
};
use wry::WebViewBuilder;

#[cfg(target_os = "linux")]
use gtk::prelude::*;
#[cfg(target_os = "linux")]
use tao::platform::unix::WindowExtUnix;
#[cfg(target_os = "linux")]
use webkit2gtk::{SettingsExt as WebKitSettingsExt, WebViewExt};
#[cfg(target_os = "linux")]
use wry::{WebViewBuilderExtUnix, WebViewExtUnix};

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
    println!("  F11                    Toggle Fullscreen (Website Player)");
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

    let init_script = r#"
        (function() {
            // Redirect any webkitEnterFullscreen calls to container requestFullscreen
            if (window.HTMLVideoElement) {
                HTMLVideoElement.prototype.webkitEnterFullscreen = function() {
                    const playerRoot = this.closest('.player-root') || this.parentElement || this;
                    if (playerRoot && playerRoot.requestFullscreen) {
                        playerRoot.requestFullscreen().catch(() => {});
                    } else if (this.requestFullscreen) {
                        this.requestFullscreen().catch(() => {});
                    }
                };
            }

            // Inject CSS to ensure website player retains custom controls and suppress native WebKit duplicate subtitle rendering
            const injectStyles = () => {
                if (document.getElementById('cinejoy-custom-fs-style')) return;
                const style = document.createElement('style');
                style.id = 'cinejoy-custom-fs-style';
                style.textContent = `
                    .player-root:fullscreen {
                        width: 100vw !important;
                        height: 100vh !important;
                        max-width: 100vw !important;
                        max-height: 100vh !important;
                        position: fixed !important;
                        inset: 0 !important;
                        z-index: 999999 !important;
                    }

                    /* Hide WebKit's native subtitle display container & cues so only the website's customizable player subtitles show */
                    video::-webkit-media-text-track-container,
                    video::-webkit-media-text-track-display,
                    video::-webkit-media-text-track-region,
                    video::-webkit-media-text-track-region-container {
                        display: none !important;
                        visibility: hidden !important;
                        opacity: 0 !important;
                        height: 0 !important;
                        width: 0 !important;
                    }
                    video.hide-native-subs::cue,
                    video::cue {
                        color: transparent !important;
                        background: transparent !important;
                        background-color: transparent !important;
                        text-shadow: none !important;
                        -webkit-text-stroke: 0 !important;
                        font-size: 0px !important;
                        line-height: 0 !important;
                        visibility: hidden !important;
                        opacity: 0 !important;
                    }
                `;
                if (document.head) {
                    document.head.appendChild(style);
                }
            };
            injectStyles();
            document.addEventListener('DOMContentLoaded', injectStyles);

            // Continuously ensure native WebKit textTracks stay hidden so only website player subtitles render
            const suppressNativeTracks = () => {
                const vids = document.querySelectorAll('video');
                vids.forEach(v => {
                    if (v.textTracks) {
                        for (let i = 0; i < v.textTracks.length; i++) {
                            const track = v.textTracks[i];
                            if (track.mode === 'showing') {
                                track.mode = 'hidden';
                            }
                        }
                    }
                });
            };
            setInterval(suppressNativeTracks, 500);

            // Global toggle helper for F11 or shortcut
            window.togglePlayerFullscreen = function() {
                const playerRoot = document.querySelector('.player-root');
                if (!document.fullscreenElement) {
                    if (playerRoot && playerRoot.requestFullscreen) {
                        playerRoot.requestFullscreen().catch(() => {});
                    } else if (document.documentElement.requestFullscreen) {
                        document.documentElement.requestFullscreen().catch(() => {});
                    }
                } else {
                    if (document.exitFullscreen) {
                        document.exitFullscreen().catch(() => {});
                    }
                }
            };

            // Keyboard shortcut for reload and F11
            window.addEventListener('keydown', (e) => {
                if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'r') {
                    e.preventDefault();
                    window.location.reload();
                }
                if (e.key === 'F11') {
                    e.preventDefault();
                    window.togglePlayerFullscreen();
                }
            });
        })();
    "#;

    let webview = builder
        .with_url(&target_url)
        .with_autoplay(true)
        .with_devtools(true)
        .with_user_agent(USER_AGENT)
        .with_back_forward_navigation_gestures(true)
        .with_initialization_script(init_script)
        .build()?;

    #[cfg(target_os = "linux")]
    {
        let webkit_view = webview.webview();
        if let Some(settings) = WebViewExt::settings(&webkit_view) {
            WebKitSettingsExt::set_enable_fullscreen(&settings, true);
            WebKitSettingsExt::set_enable_media(&settings, true);
            WebKitSettingsExt::set_enable_mediasource(&settings, true);
            WebKitSettingsExt::set_media_playback_allows_inline(&settings, true);
            WebKitSettingsExt::set_media_playback_requires_user_gesture(&settings, false);
        }

        let gtk_win = window.gtk_window().clone();
        let gtk_win_leave = gtk_win.clone();

        // Handle enter-fullscreen signal: maximize the window and return true so WebKit
        // uses the in-page DOM player instead of opening a dedicated media player
        webkit_view.connect_enter_fullscreen(move |_| {
            gtk_win.fullscreen();
            true
        });

        webkit_view.connect_leave_fullscreen(move |_| {
            gtk_win_leave.unfullscreen();
            true
        });
    }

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
                                let _ = webview.evaluate_script("window.togglePlayerFullscreen()");
                            }
                            KeyCode::F5 => {
                                let _ = webview.evaluate_script("window.location.reload()");
                            }
                            KeyCode::ArrowLeft => {
                                let _ = webview.evaluate_script("if (event && event.altKey) { window.history.back(); }");
                            }
                            KeyCode::ArrowRight => {
                                let _ = webview.evaluate_script("if (event && event.altKey) { window.history.forward(); }");
                            }
                            KeyCode::Escape => {
                                let _ = webview.evaluate_script("if (document.fullscreenElement) { document.exitFullscreen().catch(()=>{}); }");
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

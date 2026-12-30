// Hide the console window for release builds on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod art;
mod control;
mod entities;
mod game;
mod guardians;
mod input;
mod json;
mod map;
mod math;
mod physics;
mod render;
mod rng;
mod save;
mod sprites;
mod tiles;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Rustbound".to_owned(),
        window_width: 768,
        window_height: 672,
        high_dpi: true,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let control = control::start_from_env();
    let mut app = app::App::new();
    app.sprites.load_overrides().await;
    let mut shots: Vec<(String, std::sync::mpsc::Sender<String>)> = Vec::new();
    loop {
        // Clamp so a long hitch (window drag, breakpoint) can't teleport anything.
        let dt = get_frame_time().min(1.0 / 20.0);

        if let Some(rx) = &control {
            while let Ok(req) = rx.try_recv() {
                if let control::Cmd::Screenshot(path) = &req.cmd {
                    if control::debug_enabled() {
                        shots.push((path.clone(), req.reply));
                        continue;
                    }
                }
                let reply = app.handle_command(req.cmd);
                let _ = req.reply.send(reply);
            }
        }

        let mut input = input::read_keyboard();
        app.remote.apply(&mut input, dt);
        app.update(&input, dt);
        app.draw();
        for (path, reply) in shots.drain(..) {
            let img = get_screen_data();
            img.export_png(&path);
            let msg = json::obj(vec![
                ("ok", true.into()),
                ("path", path.as_str().into()),
                ("width", (img.width as i32).into()),
                ("height", (img.height as i32).into()),
            ]);
            let _ = reply.send(msg.to_json());
        }

        if app.quit {
            std::process::exit(0);
        }
        next_frame().await;
    }
}

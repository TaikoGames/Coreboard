//! Screen snip: drag a box anywhere on the screen (a game, a video, a web page, a 3D viewport)
//! and that piece lands on the board. Core Board steps aside while the computer's own
//! screenshot tool runs: Snipping Tool on Windows, the screenshot crosshair on macOS, and on
//! Linux the first of the usual tools that's installed.

use std::process::Command;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration as StdDuration;

use super::*;

/// What a snip came back with: the picture, nothing (cancelled), or why it couldn't run.
type Snipped = Result<Option<Vec<u8>>, String>;

pub(super) struct Snipping {
    busy: bool,
    tx: Sender<Snipped>,
    rx: Receiver<Snipped>,
}

impl Snipping {
    pub(super) fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            busy: false,
            tx,
            rx,
        }
    }
}

/// A file in the temp folder for the snip to be saved to.
fn temp_file() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "coreboard-snip-{}-{}.png",
        std::process::id(),
        Instant::now().elapsed().as_nanos()
    ))
}

/// Whether `program` can be run (it's on the PATH).
fn installed(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| {
            let path = dir.join(program);
            path.is_file() || path.with_extension("exe").is_file()
        })
    })
}

/// The picture a tool saved to `file`, if it saved one (none when the snip was cancelled).
fn take_file(file: &std::path::Path) -> Option<Vec<u8>> {
    let bytes = std::fs::read(file).ok().filter(|b| !b.is_empty());
    let _ = std::fs::remove_file(file);
    bytes
}

/// The clipboard's picture as PNG bytes, if it holds one.
fn clipboard_png() -> Option<Vec<u8>> {
    let image = arboard::Clipboard::new().ok()?.get_image().ok()?;
    let rgba = image::RgbaImage::from_raw(
        image.width as u32,
        image.height as u32,
        image.bytes.into_owned(),
    )?;
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(rgba)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    Some(png)
}

/// Runs the computer's screenshot tool and waits for the snip (in a background thread).
fn snip() -> Snipped {
    if cfg!(target_os = "macos") {
        // -i: drag a box (Space for a window, Esc cancels); saves to the file when done.
        let file = temp_file();
        Command::new("screencapture")
            .arg("-i")
            .arg(&file)
            .status()
            .map_err(|e| e.to_string())?;
        return Ok(take_file(&file));
    }
    if cfg!(windows) {
        // Snipping Tool puts the snip on the clipboard: wait for a new picture there.
        let before = clipboard_png().map(|png| crate::board::fnv1a(&png));
        Command::new("explorer.exe")
            .arg("ms-screenclip:")
            .spawn()
            .map_err(|e| e.to_string())?;
        let started = Instant::now();
        while started.elapsed() < StdDuration::from_secs(120) {
            std::thread::sleep(StdDuration::from_millis(300));
            if let Some(png) = clipboard_png()
                && Some(crate::board::fnv1a(&png)) != before
            {
                return Ok(Some(png));
            }
        }
        return Ok(None);
    }
    // Linux: the first screenshot tool found, saving the snip to a file.
    let file = temp_file();
    let path = file.to_string_lossy().to_string();
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let tools: Vec<(&str, Vec<String>)> = vec![
        (
            "gnome-screenshot",
            vec!["-a".into(), "-f".into(), path.clone()],
        ),
        (
            "spectacle",
            vec![
                "-r".into(),
                "-b".into(),
                "-n".into(),
                "-o".into(),
                path.clone(),
            ],
        ),
        ("flameshot", vec!["gui".into(), "-p".into(), path.clone()]),
        (
            "xfce4-screenshooter",
            vec!["-r".into(), "-s".into(), path.clone()],
        ),
        (
            "sh",
            vec![
                "-c".into(),
                format!("grim -g \"$(slurp)\" '{}'", path.replace('\'', "")),
            ],
        ),
        ("maim", vec!["-s".into(), path.clone()]),
        ("scrot", vec!["-s".into(), "-o".into(), path.clone()]),
    ];
    for (program, args) in tools {
        let available = match program {
            "sh" => wayland && installed("grim") && installed("slurp"),
            other => installed(other),
        };
        if !available {
            continue;
        }
        Command::new(program)
            .args(&args)
            .status()
            .map_err(|e| e.to_string())?;
        // Some tools hand the saving to a helper: give it a moment.
        for _ in 0..10 {
            if file.is_file() {
                break;
            }
            std::thread::sleep(StdDuration::from_millis(100));
        }
        return Ok(take_file(&file));
    }
    Err(tr("no screenshot tool found (install gnome-screenshot, spectacle or flameshot)").into())
}

impl CoreBoardApp {
    /// Alt+S: steps aside and lets the person snip part of the screen onto the board.
    pub(super) fn start_snip(&mut self, ctx: &egui::Context) {
        if self.snipping.busy {
            return;
        }
        self.snipping.busy = true;
        // Out of the way, so what's behind it can be snipped.
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        let (tx, ctx) = (self.snipping.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Give the window a moment to get out of the way.
            std::thread::sleep(StdDuration::from_millis(350));
            let _ = tx.send(snip());
            ctx.request_repaint();
        });
    }

    /// Puts a finished snip on the board, at the middle of the view, and brings the window back.
    pub(super) fn receive_snips(&mut self, ctx: &egui::Context, canvas: Rect) {
        if self.snipping.busy {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        while let Ok(result) = self.snipping.rx.try_recv() {
            self.snipping.busy = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            match result {
                Ok(Some(png)) => {
                    let added = self.import_all(canvas, canvas.center(), vec![(png, None)]);
                    if added > 0 {
                        self.toast(tr("Snip added").into());
                    }
                }
                Ok(None) => self.toast(tr("Snip cancelled").into()),
                Err(err) => self.toast(trf("Couldn't snip: {}", &[&err])),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_programs_on_the_path() {
        assert!(installed("sh"));
        assert!(!installed("surely-not-a-real-program-name"));
        let file = temp_file();
        std::fs::write(&file, b"png").unwrap();
        assert_eq!(take_file(&file), Some(b"png".to_vec()));
        assert!(!file.exists());
        assert_eq!(take_file(&file), None);
    }
}

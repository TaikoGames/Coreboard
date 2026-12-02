//! Video frames: a local video plays in a small Core Board window with an "Add this frame to the
//! board" button, for animators and anyone studying motion. It runs as its own process
//! (`coreboard --grab-frames <video> <folder>`), like the video player. Each grabbed frame is
//! saved as a PNG in `<folder>`, which the board watches and empties onto itself.
//!
//! The window's page and the video are served to the web view by Core Board itself (with
//! byte ranges, so seeking works), which also keeps the page allowed to copy frames.
//! Windows and macOS have a web view built in; on Linux the video opens in its usual app.

// The window itself is Windows and macOS only; Linux opens videos in their usual app.
#![cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]

use std::path::{Path, PathBuf};

use base64::Engine;

/// The command-line flag that starts the frame grabber instead of the board.
pub const FLAG: &str = "--grab-frames";
/// Videos the frame grabber can play (what Chromium and Safari's web views play).
const VIDEO_EXTENSIONS: [&str; 5] = ["mp4", "m4v", "webm", "mov", "ogv"];
/// At most this much of the video is sent per request; the web view asks for the rest.
const CHUNK: u64 = 4 * 1024 * 1024;

/// Whether `path` is a video the frame grabber can play.
pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Whether this computer has the frame grabber (else videos open in their usual app).
pub fn available() -> bool {
    cfg!(any(windows, target_os = "macos"))
}

/// Opens `video` in the frame grabber, saving grabbed frames into `frames`.
pub fn open(video: &Path, frames: &Path) -> Result<(), String> {
    std::fs::create_dir_all(frames).map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe)
        .arg(FLAG)
        .arg(video)
        .arg(frames)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The part of a file a `Range: bytes=…` header asks for, as (first, last) byte, inclusive;
/// at most `CHUNK` long. None asks for it all (served from the start, one chunk at a time).
fn range(header: Option<&str>, len: u64) -> Option<(u64, u64)> {
    if len == 0 {
        return None;
    }
    let spec = header?.trim().strip_prefix("bytes=")?;
    let (start, end) = spec.split_once('-')?;
    let (first, last) = match (start.trim(), end.trim()) {
        // "bytes=-500": the last 500 bytes.
        ("", n) => {
            let n: u64 = n.parse().ok()?;
            (len.saturating_sub(n), len - 1)
        }
        (s, "") => (s.parse().ok()?, len - 1),
        (s, e) => (s.parse().ok()?, e.parse::<u64>().ok()?.min(len - 1)),
    };
    if first > last || first >= len {
        return None;
    }
    Some((first, last.min(first + CHUNK - 1)))
}

fn mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("ogv") => "video/ogg",
        _ => "video/mp4",
    }
}

/// The frame a page sent (`data:image/png;base64,…`), as PNG bytes.
fn frame_png(message: &str) -> Option<Vec<u8>> {
    let data = message.strip_prefix("data:image/png;base64,")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .ok()?;
    bytes.starts_with(b"\x89PNG").then_some(bytes)
}

/// Saves a grabbed frame into `frames` (written under a temporary name first, so the board
/// never picks up half a file).
fn save_frame(frames: &Path, png: &[u8]) -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = frames.join(format!("frame-{stamp}.png"));
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, png)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

/// PNG frames waiting in `frames`, oldest first.
pub fn waiting(frames: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(frames) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .collect();
    found.sort();
    found
}

/// The page: the video with its controls, a frame-by-frame step, and the button.
fn page(title: &str, add: &str, hint: &str) -> String {
    let esc = |t: &str| {
        t.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>{title}</title><style>
html,body{{margin:0;height:100%;background:#0d0f0c;color:#f3f6ee;font:14px system-ui,sans-serif}}
body{{display:flex;flex-direction:column}}
video{{flex:1;min-height:0;width:100%;background:#000}}
.bar{{display:flex;gap:8px;align-items:center;padding:8px 10px}}
button{{font:inherit;border:0;border-radius:8px;padding:7px 12px;cursor:pointer;background:#262a23;color:#f3f6ee}}
button.main{{background:#a0ff00;color:#0d0f0c;font-weight:700}}
.hint{{margin-left:auto;opacity:.6;font-size:12px}}
.flash{{position:fixed;inset:0;background:#fff;opacity:0;pointer-events:none;transition:opacity .25s}}
</style></head><body>
<video id="v" src="/video" controls preload="auto"></video>
<div class="bar"><button id="back" title="Back one frame">◀</button><button id="next" title="Forward one frame">▶</button>
<button class="main" id="grab">📷 {add}</button><span class="hint">{hint}</span></div>
<div class="flash" id="flash"></div>
<script>
const v=document.getElementById('v'),flash=document.getElementById('flash');
const step=d=>{{v.pause();v.currentTime=Math.max(0,v.currentTime+d/30);}};
document.getElementById('back').onclick=()=>step(-1);
document.getElementById('next').onclick=()=>step(1);
function grab(){{
  if(!v.videoWidth)return;
  const c=document.createElement('canvas');c.width=v.videoWidth;c.height=v.videoHeight;
  c.getContext('2d').drawImage(v,0,0);
  window.ipc.postMessage(c.toDataURL('image/png'));
  flash.style.transition='none';flash.style.opacity=.6;
  requestAnimationFrame(()=>{{flash.style.transition='opacity .25s';flash.style.opacity=0;}});
}}
document.getElementById('grab').onclick=grab;
addEventListener('keydown',e=>{{
  if(e.key==='Enter'||e.key==='g'){{e.preventDefault();grab();}}
  else if(e.key===','){{step(-1);}} else if(e.key==='.'){{step(1);}}
  else if(e.key===' '){{e.preventDefault();v.paused?v.play():v.pause();}}
}});
</script></body></html>"#,
        title = esc(title),
        add = esc(add),
        hint = esc(hint),
    )
}

/// Runs the frame grabber window (in its own process); returns when it's closed.
#[cfg(any(windows, target_os = "macos"))]
pub fn run(video: &str, frames: &str) {
    use std::borrow::Cow;
    use std::io::{Read, Seek, SeekFrom};

    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::window::WindowBuilder;
    use wry::WebViewBuilder;
    use wry::http::{Response, header};

    let video = PathBuf::from(video);
    let frames = PathBuf::from(frames);
    let name = video
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let html = page(
        &name,
        crate::i18n::tr("Add this frame to the board"),
        crate::i18n::tr("Enter grabs · , . step a frame · Space plays"),
    );

    let event_loop = EventLoop::new();
    let Ok(window) = WindowBuilder::new()
        .with_title(format!("Core Board · {name}"))
        .with_inner_size(LogicalSize::new(800.0, 520.0))
        .with_min_inner_size(LogicalSize::new(360.0, 240.0))
        .with_always_on_top(true)
        .build(&event_loop)
    else {
        let _ = opener::open(&video);
        return;
    };

    let served = video.clone();
    let protocol = move |_id: wry::WebViewId, request: wry::http::Request<Vec<u8>>| {
        let not_found = || {
            Response::builder()
                .status(404)
                .body(Cow::Borrowed(&b""[..]))
                .unwrap()
        };
        if request.uri().path() != "/video" {
            return Response::builder()
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .body(Cow::Owned(html.clone().into_bytes()))
                .unwrap();
        }
        let Ok(mut file) = std::fs::File::open(&served) else {
            return not_found();
        };
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let asked = request
            .headers()
            .get(header::RANGE)
            .and_then(|v| v.to_str().ok());
        let (first, last) = range(asked.or(Some("bytes=0-")), len).unwrap_or((0, 0));
        let mut body = vec![0; (last + 1 - first) as usize];
        if len == 0
            || file.seek(SeekFrom::Start(first)).is_err()
            || file.read_exact(&mut body).is_err()
        {
            return not_found();
        }
        Response::builder()
            .status(206)
            .header(header::CONTENT_TYPE, mime(&served))
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_RANGE, format!("bytes {first}-{last}/{len}"))
            .header(header::CONTENT_LENGTH, body.len().to_string())
            .body(Cow::Owned(body))
            .unwrap()
    };
    let saving = frames.clone();
    let webview = WebViewBuilder::new()
        .with_custom_protocol("coreboard".into(), protocol)
        .with_ipc_handler(move |request| {
            if let Some(png) = frame_png(request.body()) {
                let _ = save_frame(&saving, &png);
            }
        })
        // Windows serves custom protocols as http://<name>.localhost.
        .with_url(if cfg!(windows) {
            "http://coreboard.localhost/"
        } else {
            "coreboard://localhost/"
        })
        .build(&window);
    let Ok(webview) = webview else {
        let _ = opener::open(&video);
        return;
    };
    event_loop.run(move |event, _, control_flow| {
        let _ = &webview;
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn run(video: &str, _frames: &str) {
    let _ = opener::open(video);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_the_video_in_pieces() {
        assert_eq!(range(Some("bytes=0-"), 100), Some((0, 99)));
        assert_eq!(range(Some("bytes=10-19"), 100), Some((10, 19)));
        assert_eq!(range(Some("bytes=-30"), 100), Some((70, 99)));
        assert_eq!(range(Some("bytes=90-500"), 100), Some((90, 99)));
        assert_eq!(range(Some("bytes=200-"), 100), None);
        assert_eq!(range(Some("bytes=0-"), 0), None);
        // A big file goes a chunk at a time.
        let big = 100 * CHUNK;
        assert_eq!(range(Some("bytes=0-"), big), Some((0, CHUNK - 1)));
    }

    #[test]
    fn keeps_grabbed_frames() {
        assert!(is_video(Path::new("walk cycle.MP4")));
        assert!(!is_video(Path::new("notes.txt")));
        let png = {
            let mut b = Vec::new();
            image::RgbaImage::new(2, 2)
                .write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png)
                .unwrap();
            b
        };
        let message = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&png)
        );
        assert_eq!(frame_png(&message), Some(png.clone()));
        assert_eq!(frame_png("data:text/plain;base64,aGk="), None);
        let dir = std::env::temp_dir().join(format!("coreboard-frames-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        save_frame(&dir, &png).unwrap();
        assert_eq!(waiting(&dir).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(page("a<b", "Add", "hint").contains("a&lt;b"));
    }
}

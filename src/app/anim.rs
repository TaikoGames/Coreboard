//! Moving GIFs: an animated GIF plays on the board and in focus view, frame by frame with its
//! own timing. Study views, adjustments and exports use its first frame, like any picture.

use std::io::Cursor;
use std::sync::mpsc::{Receiver, Sender, channel};

use image::AnimationDecoder;

use super::*;

/// Longer GIFs stop at this many frames (they'd hold a lot of memory otherwise).
const MAX_FRAMES: usize = 400;
/// Frames are kept at most this big.
const MAX_SIDE: u32 = 1024;
/// GIFs that ask for less than this between frames get this (as browsers do).
const MIN_DELAY: f32 = 0.02;

type Frames = Vec<(ColorImage, f32)>;

pub(super) enum Anim {
    Loading,
    /// One frame, or couldn't be read: shown like any picture.
    Still,
    Playing {
        frames: Vec<TextureHandle>,
        /// When each frame ends, in seconds from the start of the loop.
        ends: Vec<f32>,
    },
}

pub(super) struct Anims {
    map: HashMap<String, Anim>,
    tx: Sender<(String, Option<Frames>)>,
    rx: Receiver<(String, Option<Frames>)>,
    /// Every GIF's clock starts here, so they play steadily.
    start: Instant,
}

impl Anims {
    pub(super) fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            map: HashMap::new(),
            tx,
            rx,
            start: Instant::now(),
        }
    }

    pub(super) fn clear(&mut self) {
        self.map.clear();
    }
}

/// Whether `file` (a picture in the board's images folder) may be an animated GIF.
pub(super) fn is_gif(file: &str) -> bool {
    file.to_ascii_lowercase().ends_with(".gif")
}

/// Every frame of a GIF, with how long each shows; None for a single-frame or unreadable one.
fn decode_frames(bytes: &[u8]) -> Option<Frames> {
    let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).ok()?;
    let mut out = Vec::new();
    for frame in decoder.into_frames().take(MAX_FRAMES) {
        let frame = frame.ok()?;
        let (num, den) = frame.delay().numer_denom_ms();
        let delay = (num as f32 / den.max(1) as f32 / 1000.0).max(MIN_DELAY);
        let mut img = frame.into_buffer();
        if img.width().max(img.height()) > MAX_SIDE {
            img = image::DynamicImage::ImageRgba8(img)
                .thumbnail(MAX_SIDE, MAX_SIDE)
                .to_rgba8();
        }
        let size = [img.width() as usize, img.height() as usize];
        out.push((
            ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
            delay,
        ));
    }
    (out.len() > 1).then_some(out)
}

/// The frame showing `t` seconds into a loop that ends at `ends`.
fn frame_at(ends: &[f32], t: f32) -> usize {
    let total = ends.last().copied().unwrap_or(1.0).max(f32::EPSILON);
    let t = t.rem_euclid(total);
    ends.iter().position(|end| t < *end).unwrap_or(0)
}

impl CoreBoardApp {
    /// The current frame of GIF `file`, when it's animated and ready; asks for the next
    /// repaint when that frame ends. None means: show it as a still picture.
    pub(super) fn gif_frame(&mut self, ctx: &egui::Context, file: &str) -> Option<egui::TextureId> {
        if !is_gif(file) {
            return None;
        }
        if !self.anims.map.contains_key(file) {
            self.anims.map.insert(file.to_string(), Anim::Loading);
            let path = self.store.image_path(file);
            let tx = self.anims.tx.clone();
            let (file, ctx) = (file.to_string(), ctx.clone());
            std::thread::spawn(move || {
                let frames = std::fs::read(path).ok().and_then(|b| decode_frames(&b));
                let _ = tx.send((file, frames));
                ctx.request_repaint();
            });
        }
        while let Ok((file, frames)) = self.anims.rx.try_recv() {
            let anim = match frames {
                Some(frames) => {
                    let mut end = 0.0;
                    let mut ends = Vec::new();
                    let mut textures = Vec::new();
                    for (n, (img, delay)) in frames.into_iter().enumerate() {
                        end += delay;
                        ends.push(end);
                        textures.push(ctx.load_texture(
                            format!("{file}#frame{n}"),
                            img,
                            TextureOptions::LINEAR,
                        ));
                    }
                    Anim::Playing {
                        frames: textures,
                        ends,
                    }
                }
                None => Anim::Still,
            };
            self.anims.map.insert(file, anim);
        }
        let Some(Anim::Playing { frames, ends }) = self.anims.map.get(file) else {
            return None;
        };
        let t = self.anims.start.elapsed().as_secs_f32();
        let n = frame_at(ends, t);
        // Wake up for the next frame.
        let total = ends.last().copied().unwrap_or(1.0);
        let into = t.rem_euclid(total);
        let wait = (ends[n] - into).max(MIN_DELAY);
        ctx.request_repaint_after(Duration::from_secs_f32(wait));
        frames.get(n).map(|f| f.id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_each_frame_for_its_time() {
        let ends = [0.1, 0.3, 0.4];
        assert_eq!(frame_at(&ends, 0.05), 0);
        assert_eq!(frame_at(&ends, 0.2), 1);
        assert_eq!(frame_at(&ends, 0.35), 2);
        // And loops.
        assert_eq!(frame_at(&ends, 0.45), 0);
        assert!(is_gif("abc.GIF") && !is_gif("abc.png"));
    }

    #[test]
    fn reads_every_frame_of_a_gif() {
        use image::codecs::gif::GifEncoder;
        let mut bytes = Vec::new();
        {
            let mut enc = GifEncoder::new(&mut bytes);
            for shade in [0u8, 120, 240] {
                let img = image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, shade, 0, 255]));
                let frame =
                    image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(100, 1));
                enc.encode_frame(frame).unwrap();
            }
        }
        let frames = decode_frames(&bytes).unwrap();
        assert_eq!(frames.len(), 3);
        assert!((frames[1].1 - 0.1).abs() < 1e-3);
        // A single picture isn't animated.
        let mut still = Vec::new();
        GifEncoder::new(&mut still)
            .encode_frame(image::Frame::new(image::RgbaImage::new(4, 4)))
            .unwrap();
        assert!(decode_frames(&still).is_none());
    }
}

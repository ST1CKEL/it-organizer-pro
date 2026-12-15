//! Permission is granted for one visible desktop, never for the whole application.
//! A bounded encoder queue keeps disk I/O and GIF quantization off the UI thread.
use image::{Delay, Frame, RgbaImage, codecs::gif::GifEncoder};
use std::fs::{File, OpenOptions};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const INTERVAL: Duration = Duration::from_millis(500);
const LIMIT: Duration = Duration::from_secs(600);

pub(super) struct Recording {
    pub started: Instant,
    next: Instant,
    size: [usize; 2],
    screen: Zeroizing<Vec<u8>>,
    sender: SyncSender<RgbaImage>,
    done: Receiver<Result<(), ()>>,
}

fn encode(file: File, images: Receiver<RgbaImage>) -> Result<(), ()> {
    let mut gif = GifEncoder::new_with_speed(&file, 25);
    for image in images {
        let delay = Delay::from_numer_denom_ms(INTERVAL.as_millis() as u32, 1);
        gif.encode_frame(Frame::from_parts(image, 0, 0, delay))
            .map_err(|_| ())?;
        if file.metadata().map_err(|_| ())?.len() >= 128 * 1024 * 1024 {
            break;
        }
    }
    drop(gif);
    file.sync_all().map_err(|_| ())
}

fn private_file(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

// No persistent screenshot buffer. The request belongs to a single live tab and expires
// if that tab stops showing the same complete desktop before a full frame arrives.
pub(super) struct Snapshot {
    path: std::path::PathBuf,
    size: [usize; 2],
    started: Instant,
}

impl Snapshot {
    pub fn new(path: std::path::PathBuf, size: [usize; 2]) -> Self {
        Self {
            path,
            size,
            started: Instant::now(),
        }
    }

    pub fn valid(&self, visible: bool, size: [usize; 2]) -> bool {
        visible && self.size == size && self.started.elapsed() < Duration::from_secs(5)
    }

    pub fn save(self, data: &[u8]) -> std::io::Result<()> {
        use image::{ImageEncoder, codecs::png::PngEncoder};
        use std::io::Write;
        let [w, h] = self.size;
        if w.checked_mul(h).and_then(|n| n.checked_mul(4)) != Some(data.len()) {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let mut png = Zeroizing::new(Vec::new());
        PngEncoder::new(&mut *png)
            .write_image(data, w as u32, h as u32, image::ExtendedColorType::Rgba8)
            .map_err(std::io::Error::other)?;
        let mut file = private_file(&self.path)?;
        file.write_all(&png)?;
        file.sync_all()
    }
}

impl Recording {
    pub fn start(path: &Path) -> std::io::Result<Self> {
        let file = private_file(path)?;
        let (sender, images) = mpsc::sync_channel(1);
        let (finish, done) = mpsc::channel();
        std::thread::Builder::new()
            .name("rdp-gif".into())
            .spawn(move || {
                let _ = finish.send(encode(file, images));
            })?;
        let started = Instant::now();
        Ok(Self {
            started,
            next: started,
            size: [0; 2],
            screen: Default::default(),
            sender,
            done,
        })
    }

    pub fn needs_full_frame(&self) -> bool {
        self.screen.is_empty()
    }

    // The caller has already checked dimensions, rectangle and byte count.
    pub fn update(
        &mut self,
        size: [usize; 2],
        pos: [usize; 2],
        patch: [usize; 2],
        data: &[u8],
    ) -> bool {
        if self.size == [0; 2] {
            if patch == size {
                self.size = size;
                self.screen.extend_from_slice(data);
            }
            return true;
        }
        if size != self.size {
            return false;
        }
        let stride = patch[0] * 4;
        for (row, line) in data.chunks_exact(stride).enumerate() {
            let start = ((row + pos[1]) * size[0] + pos[0]) * 4;
            self.screen[start..start + stride].copy_from_slice(line);
        }
        true
    }

    pub fn tick(&mut self) -> Result<bool, ()> {
        if let Ok(result) = self.done.try_recv() {
            return result.map(|_| false);
        }
        if self.started.elapsed() >= LIMIT {
            return Ok(false);
        }
        if !self.screen.is_empty() && Instant::now() >= self.next {
            let image = RgbaImage::from_raw(
                self.size[0] as u32,
                self.size[1] as u32,
                self.screen.to_vec(),
            )
            .ok_or(())?;
            if let Err(TrySendError::Disconnected(_)) = self.sender.try_send(image) {
                return Err(());
            }
            self.next = Instant::now() + INTERVAL;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_is_private_one_shot_and_expires_on_change() {
        let path = std::env::temp_dir().join(format!(
            "itop-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let take = || Snapshot::new(path.clone(), [2, 1]);
        let mut pending = take();
        assert!(pending.valid(true, [2, 1]));
        assert!(!pending.valid(false, [2, 1]));
        assert!(!pending.valid(true, [1, 2]));
        pending.started -= Duration::from_secs(6);
        assert!(!pending.valid(true, [2, 1]));
        assert!(take().save(&[0; 4]).is_err());
        assert!(!path.exists());
        let pixels = [12, 0, 0, 255, 0, 24, 0, 255];
        take().save(&pixels).unwrap();
        assert!(take().save(&[0; 8]).is_err());
        assert_eq!(image::open(&path).unwrap().into_rgba8().as_raw(), &pixels);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn exclusive_gif_with_partial_updates_and_bounded_dimensions() {
        let path = std::env::temp_dir().join(format!(
            "itop-test-{}-{}.gif",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut r = Recording::start(&path).unwrap();
        assert!(Recording::start(&path).is_err());
        assert!(r.update([2, 1], [1, 0], [1, 1], &[0; 4]));
        assert!(r.needs_full_frame());
        assert!(r.update([2, 1], [0, 0], [2, 1], &[0, 0, 0, 255, 0, 0, 0, 255]));
        assert!(r.update([2, 1], [1, 0], [1, 1], &[255, 0, 0, 255]));
        assert!(r.tick().unwrap());
        assert!(!r.update([4, 1], [0, 0], [4, 1], &[0; 16]));
        drop(r.sender);
        r.done
            .recv_timeout(Duration::from_secs(4))
            .unwrap()
            .unwrap();
        let image = image::open(&path).unwrap().into_rgba8();
        assert_eq!(image.get_pixel(1, 0).0, [255, 0, 0, 255]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        }
        std::fs::remove_file(path).unwrap();
    }
}

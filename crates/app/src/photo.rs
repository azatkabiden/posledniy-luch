//! Writing photos: the GPU finishes drawing, a separate thread compresses the PNG. The game does not wait
//! meanwhile.
use crate::session::Photo;
#[allow(unused_imports)]
use gpu::{CommandBuffer, Gpu, mtl::*};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::*};

static PENDING: AtomicUsize = AtomicUsize::new(0);
/// How the last write ended: 1 written, 2 not. 0 means there is no news.
static RESULT: AtomicU8 = AtomicU8::new(0);

/// The outcome of writing a photo, once per photo.
pub fn outcome() -> Option<bool> {
    match RESULT.swap(0, AcqRel) {
        0 => None,
        r => Some(r == 1),
    }
}

/// Metal textures can be read from any thread, and writing to this one is already finished by the time it is
/// handed over.
struct Ready(Gpu, Photo);
unsafe impl Send for Ready {}

pub fn save_when_ready(gpu: &Gpu, cb: &CommandBuffer, photo: Photo) {
    PENDING.fetch_add(1, AcqRel);
    let slot = std::cell::Cell::new(Some(Ready(gpu.clone(), photo)));
    gpu::on_done(cb, move |_| {
        let Some(ready) = slot.take() else { return };
        std::thread::spawn(move || {
            let Ready(gpu, p) = { ready };
            let px = gpu.read_rgba8(&p.texture);
            let saved = core3d::image::save_rgba8(&p.path, p.texture.width() as u32, p.texture.height() as u32, &px);
            RESULT.store(if saved.is_ok() { 1 } else { 2 }, Release);
            if let Err(e) = saved {
                core3d::both!(eprintln!, "снимок {} не записан: {e}", "photo {} was not saved: {e}", p.path.display());
            }
            PENDING.fetch_sub(1, AcqRel);
        });
    });
}

/// Finish what was started before exiting.
pub fn wait_all(gpu: &Gpu) {
    while PENDING.load(Acquire) > 0 {
        gpu.poll();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

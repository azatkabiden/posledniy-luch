//! Запись снимков: GPU дорисовывает, отдельный поток сжимает PNG. Игра в это время не ждёт.
use crate::session::Photo;
#[allow(unused_imports)]
use gpu::{CommandBuffer, Gpu, mtl::*};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering::*};

static PENDING: AtomicUsize = AtomicUsize::new(0);
/// Чем закончилась последняя запись: 1 записан, 2 нет. 0 означает, что новостей нет.
static RESULT: AtomicU8 = AtomicU8::new(0);

/// Итог записи снимка, один раз на снимок.
pub fn outcome() -> Option<bool> {
    match RESULT.swap(0, AcqRel) {
        0 => None,
        r => Some(r == 1),
    }
}

/// Текстуры Metal можно читать с любого потока, а запись в эту уже закончена к моменту передачи.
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

/// Перед выходом дописать начатое.
pub fn wait_all(gpu: &Gpu) {
    while PENDING.load(Acquire) > 0 {
        gpu.poll();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

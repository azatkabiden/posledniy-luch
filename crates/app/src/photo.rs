//! Запись снимков: GPU дорисовывает, отдельный поток сжимает PNG. Игра в это время не ждёт.
use crate::session::Photo;
use block2::RcBlock;
use gpu::{CommandBuffer, Gpu, mtl::*};
use objc2::runtime::ProtocolObject;
use std::{
    ptr::NonNull,
    sync::atomic::{AtomicU8, AtomicUsize, Ordering::*},
};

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
    let done = RcBlock::new(move |_: NonNull<ProtocolObject<dyn MTLCommandBuffer>>| {
        let Some(ready) = slot.take() else { return };
        std::thread::spawn(move || {
            let Ready(gpu, p) = { ready };
            let px = gpu.read_rgba8(&p.texture);
            let saved = core3d::image::save_rgba8(&p.path, p.texture.width() as u32, p.texture.height() as u32, &px);
            RESULT.store(if saved.is_ok() { 1 } else { 2 }, Release);
            if let Err(e) = saved {
                eprintln!("снимок {} не записан: {e}", p.path.display());
            }
            PENDING.fetch_sub(1, AcqRel);
        });
    });
    unsafe { cb.addCompletedHandler(RcBlock::as_ptr(&done).cast()) };
}

/// Перед выходом дописать начатое.
pub fn wait_all() {
    while PENDING.load(Acquire) > 0 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

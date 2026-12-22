//! Запись снимков: GPU дорисовывает, отдельный поток сжимает PNG. Игра в это время не ждёт.
use crate::session::Photo;
use block2::RcBlock;
use gpu::{CommandBuffer, Gpu, mtl::*};
use objc2::runtime::ProtocolObject;
use std::{
    ptr::NonNull,
    sync::atomic::{AtomicUsize, Ordering::*},
};

static PENDING: AtomicUsize = AtomicUsize::new(0);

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
            if let Err(e) = core3d::image::save_rgba8(&p.path, p.texture.width() as u32, p.texture.height() as u32, &px) {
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

//! В кадре нет выделений памяти: ни в езде, ни в падении, ни у автопилота.
mod common;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Count;
static N: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        N.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Count = Count;

#[test]
fn frames_do_not_allocate() {
    let mut w = common::rolling(1500.0);
    for i in 0..60 {
        common::tree(&mut w, ((i * 37) % 40) as f32 - 20.0, 100.0 + i as f32 * 20.0, 0.4);
    }
    let mut s = sim::Sim::new(&w);
    let mut p = sim::Autopilot::new(&w);
    let mut f = s.update(&w, &sim::Input::default(), 0.01);
    let (mut falls, before) = (0, N.load(Ordering::Relaxed));
    for i in 0..60 * 90 {
        let auto = p.input(&w, &f);
        let input = if (i / 600) % 2 == 0 { sim::Input { pitch: 1.0, ..Default::default() } } else { auto };
        f = s.update(&w, &input, 1.0 / 60.0);
        falls += f.tumbling as u32;
    }
    assert_eq!(N.load(Ordering::Relaxed), before);
    assert!(falls > 0, "сценарий должен включать падение");
}

//! В кадре нет выделений памяти и он укладывается в бюджет.
mod common;
use common::*;
use core3d::level::Character;
use quest::{Order, Quest, RideFacts};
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
    for l in [forest(), gully()] {
        let mut q = Quest::new(&l, Character::Snowboarder);
        let mut d = Doll::new(&l, 0.0);
        let mut times = vec![0u64; 60 * 110];
        let (dt, mut returns, mut finished) = (1.0 / 60.0, 0, false);
        let before = N.load(Ordering::Relaxed);
        for t in &mut times {
            // Однажды остановится: в прогон попадают бросок и возврат.
            let v = if returns == 0 && d.s > 400.0 { 0.0 } else { 14.0 };
            d.ride(&l, v, dt);
            let f = d.frame(&l, dt);
            let facts = RideFacts { progress: d.progress(&l), ..Default::default() };
            let clock = std::time::Instant::now();
            q.update(&l, &f, &facts, dt);
            *t = clock.elapsed().as_nanos() as u64;
            while let Some(o) = q.take_order() {
                match o {
                    Order::ReturnTo(c, _) => {
                        returns += 1;
                        d.jump_to(&l, c.progress);
                    }
                    Order::Finished(_) => finished = true,
                    _ => {}
                }
            }
        }
        assert_eq!(N.load(Ordering::Relaxed), before);
        assert!(returns == 1 && finished);
        times.sort_unstable();
        let at = |p: f32| times[(times.len() as f32 * p) as usize] as f32 / 1000.0;
        println!("update: медиана {:.1} мкс, 99% {:.1} мкс", at(0.5), at(0.99));
        assert!(at(0.99) < 60.0, "{}", at(0.99));
    }
}

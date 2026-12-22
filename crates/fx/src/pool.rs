//! Кольцевой пул частиц: процессор знает только номера живых, сами частицы живут в памяти GPU.

/// Живые частицы занимают номера `tail..head`; ячейка буфера это `номер & (cap - 1)`.
/// Рождение только в голове, поэтому не нужны ни счётчики на GPU, ни чтение обратно.
pub struct Pool {
    cap: u32,
    head: u32,
    tail: u32,
    /// Пачки одного кадра: (номер за последней частицей, когда умрёт последняя).
    batches: [(u32, f32); BATCHES],
    b_head: usize,
    b_len: usize,
}
const BATCHES: usize = 1024;

impl Pool {
    pub fn new(cap: u32) -> Self {
        assert!(cap.is_power_of_two());
        Self { cap, head: 0, tail: 0, batches: [(0, 0.0); BATCHES], b_head: 0, b_len: 0 }
    }
    pub fn clear(&mut self) {
        self.tail = self.head;
        self.b_len = 0;
    }
    pub fn mask(&self) -> u32 {
        self.cap - 1
    }
    pub fn live(&self) -> u32 {
        self.head.wrapping_sub(self.tail)
    }
    pub fn head(&self) -> u32 {
        self.head
    }
    pub fn tail(&self) -> u32 {
        self.tail
    }
    /// Забыть пачки, которые точно умерли к моменту `now`.
    pub fn expire(&mut self, now: f32) {
        while self.b_len > 0 {
            let (end, dies) = self.batches[self.b_head];
            if dies > now {
                break;
            }
            self.tail = end;
            self.b_head = (self.b_head + 1) % BATCHES;
            self.b_len -= 1;
        }
    }
    /// Занять до `want` частиц. Чем полнее пул, тем скупее: поток редеет плавно, а не обрывается.
    /// Возвращает первый номер и сколько дали.
    pub fn alloc(&mut self, want: u32, now: f32, life: f32) -> (u32, u32) {
        let free = self.cap - self.live();
        let room = free as f32 / self.cap as f32;
        let n = ((want as f32 * (room * 4.0).min(1.0)) as u32).min(free);
        let first = self.head;
        if n > 0 {
            self.head = self.head.wrapping_add(n);
            let dies = now + life;
            let last = (self.b_head + self.b_len + BATCHES - 1) % BATCHES;
            if self.b_len > 0 && (self.b_len == BATCHES || self.batches[last].1 == dies) {
                self.batches[last] = (self.head, self.batches[last].1.max(dies));
            } else {
                // Время смерти в очереди не убывает: иначе короткая пачка ждала бы длинную, но не наоборот.
                let dies = if self.b_len > 0 { dies.max(self.batches[last].1) } else { dies };
                self.batches[(self.b_head + self.b_len) % BATCHES] = (self.head, dies);
                self.b_len += 1;
            }
        }
        (first, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_exceeds_capacity_and_frees_everything() {
        let mut p = Pool::new(4096);
        let mut now = 0.0;
        for i in 0..5000 {
            now += 1.0 / 500.0;
            p.expire(now);
            let (first, n) = p.alloc(if i % 7 == 0 { 900 } else { 40 }, now, 0.5 + (i % 5) as f32 * 0.4);
            assert_eq!(first.wrapping_add(n), p.head());
            assert!(p.live() <= 4096);
        }
        p.expire(now + 10.0);
        assert_eq!(p.live(), 0);
        p.head = u32::MAX - 10;
        p.tail = p.head;
        p.alloc(100, 0.0, 1.0);
        assert_eq!(p.live(), 100, "номера переживают переполнение u32");
        p.clear();
        assert_eq!(p.live(), 0);
    }
    #[test]
    fn thins_out_before_it_is_full() {
        let mut p = Pool::new(1024);
        p.alloc(900, 0.0, 9.0);
        let (_, n) = p.alloc(100, 0.0, 9.0);
        assert!(n > 0 && n < 100);
    }
}

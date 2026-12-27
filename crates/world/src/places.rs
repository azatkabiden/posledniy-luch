//! Названия мест по номеру. Сами слова живут в `core3d::places`, рядом с тем, что о местах пишет журнал.
//! Этот файл не входит в отпечаток генератора: правка слов не пересобирает гору.
use core3d::{lang::Text, places::PLACES};

pub const NAMES: [Text; PLACES.len()] = {
    let mut out = [PLACES[0].name; PLACES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = PLACES[i].name;
        i += 1;
    }
    out
};

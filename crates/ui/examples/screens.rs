//! All screens over the references in `shots/ui/`: `./x run -p ui --example screens [part of a
//! name]`
use gpu::{Gpu, Texture, mtl::*};
use core3d::{
    glam::vec2,
    lang::{self, Lang, t},
    level::{Character, LevelId, STORY},
    ride::Mode,
};
use ui::*;

/// A background from `shots/`, or a sunset gradient if it has not been shot yet.
fn load(path: &str) -> (usize, usize, Vec<u8>) {
    let Ok(file) = std::fs::File::open(path) else {
        return (2, 64, (0..64u8).flat_map(|y| [[90 + y * 2, 60 + y, 130 - y, 255]; 2]).flatten().collect());
    };
    let d = png::Decoder::new(std::io::BufReader::new(file));
    let mut r = d.read_info().unwrap();
    let mut b = vec![0; r.output_buffer_size().unwrap()];
    let i = r.next_frame(&mut b).unwrap();
    let n = i.color_type.samples();
    let mut out = Vec::with_capacity(i.width as usize * i.height as usize * 4);
    b[..i.buffer_size()].chunks(n).for_each(|p| out.extend([p[0], p[1], p[2], 255]));
    (i.width as usize, i.height as usize, out)
}
/// A picture cropped and scaled to the frame size.
fn cover((iw, ih, src): &(usize, usize, Vec<u8>), w: usize, h: usize) -> Vec<u8> {
    let k = (*iw as f32 / w as f32).min(*ih as f32 / h as f32);
    let (ox, oy) = ((*iw as f32 - w as f32 * k) * 0.5, (*ih as f32 - h as f32 * k) * 0.5);
    let mut o = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (ox + x as f32 * k, oy + y as f32 * k);
            let i = (fy as usize).min(ih - 1) * iw + (fx as usize).min(iw - 1);
            o.extend([src[i * 4 + 2], src[i * 4 + 1], src[i * 4], 255]);
        }
    }
    o
}

fn render(gpu: &Gpu, ui: &mut Ui, target: &Texture, bg: &[u8]) -> Vec<u8> {
    let (w, h) = (target.width(), target.height());
    gpu::upload(target, w, h, 4, bg);
    let rp = MTLRenderPassDescriptor::new();
    let c = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
    c.setTexture(Some(target));
    c.setLoadAction(MTLLoadAction::Load);
    c.setStoreAction(MTLStoreAction::Store);
    let cb = gpu.queue.commandBuffer().unwrap();
    let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
    ui.draw(&e);
    e.endEncoding();
    cb.commit();
    cb.waitUntilCompleted();
    gpu.read_rgba8(target)
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    let gpu = Gpu::new();
    let refs = ["ridge", "forest", "village"].map(|n| load(&format!("shots/ui/bg-{n}.png")));
    let sizes = [("1280", 1280, 800, 1.0), ("3024", 3024, 1964, 2.0), ("narrow", 700, 1000, 1.0), ("small", 640, 480, 1.0)];
    for (tag, w, h, scale, l) in sizes.into_iter().flat_map(|(tag, w, h, k)| Lang::ALL.map(|l| (format!("{tag}-{}", l.code()), w, h, k, l))) {
        lang::set(l);
        let target = gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget, MTLStorageMode::Shared, false);
        let mut ui = Ui::new(&gpu, Settings::default());
        let shot = |name: &str, bg: usize, ui: &mut Ui| {
            if !format!("{name}-{tag}").contains(&only) {
                return;
            }
            for _ in 0..60 {
                ui.frame(0.02, vec2(w as f32, h as f32), scale);
            }
            let bg = cover(&refs[bg], w, h);
            let px = render(&gpu, ui, &target, &bg);
            core3d::image::save_rgba8(format!("shots/ui/{name}-{tag}.png"), w as u32, h as u32, &px).unwrap();
            if name != "loading" {
                println!("{name}-{tag}: worst text contrast {:.2}", contrast(&gpu, ui, &target, &bg, &px));
            }
        };
        ui.menu.progress = 0.55;
        shot("loading", 0, &mut ui);
        ui.menu.open(Screen::Title);
        shot("title-first", 0, &mut ui);
        ui.menu.begun = true;
        for id in [LevelId::Summit, LevelId::BearForest] {
            let mut goals = core3d::actors::List::default();
            id.info().goals.iter().enumerate().for_each(|(i, g)| goals.push(quest::Aim { goal: *g, have: 6.0, of: 9.0, done: i != 1 }));
            let mut r = quest::Report { level: id, character: Character::Skier, mode: Default::default(), time: 112.0, lights: 14, lights_total: 23, goals, today: None, falls: 1, returns: 0, air: 1.4, rail: 0.0, combo: 2, best_time: None, pace: None, fresh: Default::default() };
            let record = ui.menu.story.record(&mut r);
            (ui.menu.playing, ui.menu.report) = (id, Some((r, record)));
        }
        ui.menu.open(Screen::Settings);
        ui.menu.open(Screen::Title);
        shot("title", 0, &mut ui);
        ui.menu.open(Screen::Hero);
        shot("hero", 0, &mut ui);
        ui.menu.open(Screen::Levels);
        ui.menu.nav(Nav::Up);
        shot("levels", 1, &mut ui);
        ui.menu.nav(Nav::Down);
        ui.menu.nav(Nav::Down);
        shot("levels-locked", 1, &mut ui);
        ui.menu.settings.mode = Mode::Zen;
        ui.menu.open(Screen::Modes);
        shot("modes", 1, &mut ui);
        // A map with twelve levels: the story's slope is longer than the present one.
        let mut long = vec![Item::Level(LevelId::Free), Item::Level(LevelId::Free), Item::Modes, Item::Back];
        (0..10).for_each(|i| long.insert(i, Item::Level(STORY[i % STORY.len()])));
        let short = std::mem::replace(&mut ui.menu.map, long.leak());
        ui.menu.open(Screen::Levels);
        shot("levels-long", 1, &mut ui);
        (ui.menu.map, ui.menu.settings.mode) = (short, Mode::Usual);
        ui.menu.open(Screen::Ride);
        ui.hud.restart();
        for (name, n) in Notice::samples() {
            for (side, bg) in [("light", 0), ("dusk", 2)] {
                ui.hud.hold(n);
                shot(&format!("say-{name}-{side}"), bg, &mut ui);
            }
        }
        ui.hud.pad = true;
        ui.hud.hold(Notice::Lesson(Hint::Jump));
        shot("say-pad", 0, &mut ui);
        ui.menu.settings.large = true;
        ui.hud.hold(Notice::samples()[8].1);
        shot("say-large", 0, &mut ui);
        ui.menu.settings.large = false;
        ui.hud.restart();
        let chased = |side, snow, tod| RideInfo { speed: 9.0, threat: Threat { level: 0.95, side, snow }, tod, ..Default::default() };
        for (name, side, snow, tod, bg) in [("bear", 0.7, false, 0.3, 1), ("bear-dusk", -0.7, false, 0.8, 2), ("slide", 0.1, true, 0.5, 0)] {
            (0..200).for_each(|_| _ = ui.hud.ride(0.02, &chased(side, snow, tod), &mut 0));
            shot(name, bg, &mut ui);
            ui.hud.restart();
        }
        ui.menu.open(Screen::Photo);
        ui.hud.enter_photo();
        shot("photo", 2, &mut ui);
        ui.hud.say(t("Снимок сохранён в папку «Снимки»", "Photo saved to the Photos folder"));
        shot("saved", 1, &mut ui);
        ui.hud.leave_photo();
        (ui.veil, ui.wait) = (1.0, Some((LevelId::Avalanche.title(), 0.4)));
        shot("wait", 1, &mut ui);
        (ui.veil, ui.wait) = (0.0, None);
        ui.menu.open(Screen::Pause);
        shot("pause", 1, &mut ui);
        ui.menu.open(Screen::Settings);
        for _ in 0..6 {
            ui.menu.nav(Nav::Down);
        }
        shot("settings", 0, &mut ui);
        ui.menu.open(Screen::Camera);
        shot("camera", 0, &mut ui);
        ui.menu.open(Screen::Controls);
        shot("controls", 0, &mut ui);
        ui.menu.open(Screen::Finish);
        shot("finish", 2, &mut ui);
    }
}

/// The lowest contrast: compares almost solid text pixels with what lies under them.
fn contrast(gpu: &Gpu, ui: &mut Ui, target: &Texture, bg: &[u8], with: &[u8]) -> f32 {
    ui.paint.backing_only = true;
    ui.frame(0.0, vec2(target.width() as f32, target.height() as f32), if target.width() == 3024 { 2.0 } else { 1.0 });
    let back = render(gpu, ui, target, bg);
    ui.paint.backing_only = false;
    let lum = |p: &[u8]| {
        let l = |v: u8| (v as f32 / 255.0).powf(2.2);
        0.2126 * l(p[0]) + 0.7152 * l(p[1]) + 0.0722 * l(p[2])
    };
    // The lightest cream and amber pixels are the core of the strokes.
    with.chunks(4).zip(back.chunks(4)).filter(|(a, _)| a[0] > 224 && a[1] > 200 && a[2] > 120).map(|(a, b)| (lum(a) + 0.05) / (lum(b) + 0.05)).filter(|c| *c > 1.02).fold(99.0, f32::min)
}

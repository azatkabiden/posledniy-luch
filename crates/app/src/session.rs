//! Ход игры: какой экран открыт, что делает мир, какая камера, что нажато. Об окне не знает ничего,
//! поэтому один и тот же код играет в окне, на снимках меню и в тестах.
use crate::{
    director::{Director, Shot, Swap, Veil},
    game::{Game, Progress},
    input::{Held, Pad, key},
    paths::Paths,
};
use core3d::{
    frame::FrameState,
    glam::{Vec2, vec2},
    rig::Bone,
};
use gpu::{CommandBuffer, Gpu, Texture, mtl::*};
use std::sync::{Arc, mpsc::Receiver};
use ui::{Action, Hint, Item, Nav, Pointer, RideInfo, Screen, Settings, Ui};

/// С какой частотой нужны кадры прямо сейчас.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    /// Езда: сколько разрешает настройка.
    Full,
    /// Живой фон меню и анимации.
    Calm,
    /// Ничего не движется: только опрос геймпада, кадр рисуется лишь по событию.
    Idle,
}
/// Просьбы к окну.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Command {
    Quit,
    Fullscreen(bool),
    /// Изменилась частота кадров.
    Rate,
}

pub struct Session {
    pub ui: Ui,
    pub held: Held,
    pub commands: Vec<Command>,
    pub game: Option<Game>,
    loading: Option<(Receiver<Game>, Arc<Progress>)>,
    paths: Paths,
    director: Director,
    veil: Veil,
    view: Option<FrameState>,
    size: Vec2,
    scale: f32,
    /// Что-то изменилось с последнего кадра, хотя мир стоит.
    dirty: bool,
    /// Секунд после прибытия на площадь.
    arrived: f32,
    /// Следующий кадр снят с другой точки: временное накопление начинается заново.
    cut: bool,
    capture: bool,
    pub shutter: Option<Photo>,
    /// Вместо игрока едет автопилот (`--auto`).
    pub auto: bool,
}
/// Снимок, который ждёт GPU: когда командный буфер завершится, его можно записать.
pub struct Photo {
    pub texture: Texture,
    pub path: std::path::PathBuf,
}

impl Session {
    pub fn new(gpu: &Gpu, paths: Paths, settings: Settings, loading: (Receiver<Game>, Arc<Progress>)) -> Self {
        Self {
            ui: Ui::new(gpu, settings),
            held: Held::default(),
            commands: Vec::with_capacity(4),
            game: None,
            loading: Some(loading),
            paths,
            director: Director::new(),
            veil: Veil::default(),
            view: None,
            size: vec2(1280.0, 800.0),
            scale: 1.0,
            dirty: true,
            arrived: 0.0,
            cut: false,
            capture: false,
            shutter: None,
            auto: false,
        }
    }

    pub fn resize(&mut self, w: usize, h: usize, scale: f32) {
        self.dirty = true;
        (self.size, self.scale) = (vec2(w as f32, h as f32), scale);
        self.director.side = (w as f32 / h.max(1) as f32 / 1.6).min(1.0);
        if let Some(g) = &mut self.game {
            g.resize(w, h);
        }
    }
    pub fn drawable_mismatch(&self, w: usize, h: usize) -> bool {
        self.size != vec2(w as f32, h as f32)
    }
    pub fn reduce_motion(&mut self, on: bool) {
        self.ui.menu.reduce_motion = on;
        self.director.still = on;
    }
    pub fn touch(&mut self) {
        self.dirty = true;
    }
    /// Мышь управляет взглядом, а не меню: курсор спрятан.
    pub fn captures_mouse(&self) -> bool {
        matches!(self.ui.menu.screen(), Screen::Ride | Screen::Photo)
    }

    pub fn pace(&self) -> Pace {
        match self.ui.menu.screen() {
            Screen::Ride | Screen::Photo => Pace::Full,
            s if s.is_live() || s == Screen::Loading || self.veil.busy() || self.ui.animating() || self.dirty => Pace::Calm,
            _ => Pace::Idle,
        }
    }

    // ---- ввод ----

    pub fn key(&mut self, code: u16, down: bool, repeat: bool) {
        if !repeat {
            self.held.press(code, down);
        }
        if !down {
            return;
        }
        self.dirty = true;
        match (self.ui.menu.screen(), code) {
            (Screen::Ride, key::R) if !repeat => self.veil.start(Swap::Respawn),
            (Screen::Ride, key::F) if !repeat => self.enter_photo(),
            (Screen::Photo, key::F | key::SPACE | key::ENTER) if !repeat => self.capture = true,
            (Screen::Ride | Screen::Photo, key::ESC) => self.nav(Nav::Back),
            (Screen::Ride | Screen::Photo, _) => {}
            (_, key::SPACE | key::ENTER | key::ENTER2 | key::ESC) if repeat => {}
            (_, code) => {
                if let Some(n) = crate::input::nav(code) {
                    self.nav(n);
                }
            }
        }
    }
    pub fn nav(&mut self, n: Nav) {
        let a = self.ui.menu.nav(n);
        self.act(a);
    }
    pub fn pointer(&mut self, p: Vec2, what: Pointer) {
        self.held.on_pad = false;
        if self.ui.menu.screen() == Screen::Photo {
            self.capture |= what == Pointer::Down;
            return;
        }
        let a = self.ui.pointer(p, what);
        self.dirty |= a.is_some();
        self.act(a);
    }
    pub fn pad(&mut self, pad: Pad, dt: f32) {
        let step = self.held.poll(pad, dt);
        match self.ui.menu.screen() {
            Screen::Ride => {
                if self.held.pad_pressed(|p| p.menu) {
                    self.nav(Nav::Back);
                } else if self.held.pad_pressed(|p| p.y) {
                    self.veil.start(Swap::Respawn);
                } else if self.held.pad_pressed(|p| p.dpad.y > 0.5) {
                    self.enter_photo();
                }
            }
            Screen::Photo => {
                self.capture |= self.held.pad_pressed(|p| p.a);
                if self.held.pad_pressed(|p| p.b || p.menu) {
                    self.nav(Nav::Back);
                }
            }
            _ => {
                if let Some(n) = step {
                    self.dirty = true;
                    self.nav(n);
                }
            }
        }
    }
    /// Окно потеряло фокус: спуск ставится на паузу, клавиши отпускаются.
    pub fn blur(&mut self) {
        self.held.release_all();
        if self.ui.menu.screen() == Screen::Ride {
            self.nav(Nav::Back);
        }
    }
    /// Полноэкранный режим сменили не из меню (зелёная кнопка, Cmd+Ctrl+F).
    pub fn fullscreen_changed(&mut self, on: bool) {
        self.dirty = true;
        if self.ui.menu.settings.fullscreen != on {
            self.ui.menu.settings.fullscreen = on;
            self.save();
        }
    }

    fn enter_photo(&mut self) {
        self.ui.menu.open(Screen::Photo);
        self.act(Some(Action::EnterPhoto));
    }
    fn save(&self) {
        self.paths.save_settings(&self.ui.menu.settings);
    }

    fn act(&mut self, a: Option<Action>) {
        let Some(a) = a else { return };
        self.dirty = true;
        match a {
            Action::Descend => {
                self.ui.hud.restart();
                self.arrived = 0.0;
                self.director.cut_to(Shot::Ride, true);
                if let Some(g) = &mut self.game {
                    g.launch();
                }
            }
            Action::Resume => {}
            Action::ToTop => self.veil.start(Swap::ToTop),
            Action::EnterPhoto => {
                self.director.cut_to(Shot::Photo, false);
                self.ui.hud.pad = self.held.on_pad;
                self.ui.hud.show(Hint::Photo);
            }
            Action::LeavePhoto => {
                self.ui.hud.hide_hint();
                // Полёт мог закончиться далеко, поэтому к райдеру камера возвращается сразу.
                self.director.cut_to(Shot::Ride, false);
                self.cut = true;
            }
            Action::Quit => self.commands.push(Command::Quit),
            Action::Changed(item) => {
                self.save();
                match item {
                    Item::Fullscreen => self.commands.push(Command::Fullscreen(self.ui.menu.settings.fullscreen)),
                    Item::Rate => self.commands.push(Command::Rate),
                    _ => {}
                }
                if let Some(g) = &mut self.game {
                    g.apply(&self.ui.menu.settings, item == Item::Quality);
                }
            }
            Action::Moved | Action::Opened => {}
        }
        if let Some(g) = &mut self.game {
            g.sound(a);
        }
    }

    // ---- кадр ----

    fn finish_loading(&mut self) {
        let Some((rx, progress)) = &self.loading else { return };
        // Полоса не дёргается: догоняет настоящий ход плавно и доходит до конца только с готовым миром.
        let p = &mut self.ui.menu.progress;
        *p += (progress.get() * 0.97 - *p).max(0.0) * 0.08;
        let Ok(mut g) = rx.try_recv() else { return };
        *p = 1.0;
        g.resize(self.size.x as usize, self.size.y as usize);
        g.apply(&self.ui.menu.settings, false);
        self.ui.set_places(g.world().landmarks.iter().map(|l| l.name));
        self.game = Some(g);
        self.loading = None;
        self.ui.menu.open(Screen::Title);
    }

    /// Сразу открыть экран для снимка: без переходов и ввода.
    pub fn stage(&mut self, s: Screen) {
        let shot = match s {
            Screen::Title => Shot::Top,
            Screen::Finish => Shot::Fire,
            _ => Shot::Ride,
        };
        self.director.cut_to(shot, false);
        self.cut = true;
        self.ui.menu.open(s);
        if s == Screen::Photo {
            self.act(Some(Action::EnterPhoto));
        }
    }
    /// Снимок рисует кадр дважды и занимает два места в кольцах буферов: ему нужна почти пустая очередь.
    pub fn wants_capture(&self) -> bool {
        self.capture
    }

    /// Продвинуть игру на `dt`. Возвращает false, если рисовать новый кадр незачем.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.game.is_none() {
            self.finish_loading();
        }
        let (dark, swap) = self.veil.update(dt);
        self.ui.veil = dark;
        let screen = self.ui.menu.screen();
        let live = screen.is_live() || swap.is_some();
        let moving = live || matches!(screen, Screen::Photo | Screen::Loading) || self.veil.busy() || self.ui.animating();
        if !moving && !self.dirty {
            return false;
        }
        self.dirty = false;

        let drive = self.held.take(dt, self.ui.menu.settings.invert);
        if let Some(g) = &mut self.game {
            match swap {
                Some(Swap::Respawn) => g.respawn(),
                Some(Swap::ToTop) => {
                    g.to_top();
                    self.director.cut_to(Shot::Top, false);
                }
                None => {}
            }
            self.cut |= swap.is_some();
            g.set_paused(!live);
            if live {
                match screen {
                    Screen::Ride => {
                        if self.auto {
                            g.autopilot(dt);
                        } else {
                            g.ride(&drive, dt);
                        }
                        self.arrived = if g.at_finish() { self.arrived + dt } else { 0.0 };
                        let s = g.state();
                        let info = RideInfo {
                            pos: s.pose.pos(Bone::Board),
                            speed: s.velocity.length(),
                            airborne: !s.contact.grounded,
                            steering: drive.steer.abs() > 0.3,
                            jumping: drive.jump,
                            grabbing: drive.grab,
                            looking: drive.look.length() > 0.004,
                            tumbling: s.tumbling,
                            pad: drive.pad,
                        };
                        let menu = &mut self.ui.menu;
                        if self.ui.hud.ride(dt, &info, &g.world().landmarks, &mut menu.settings.seen) {
                            self.paths.save_settings(&menu.settings);
                        }
                        // Дать присесть и посмотреть на огонь, прежде чем что-то предлагать.
                        if self.arrived > 1.4 {
                            menu.open(Screen::Finish);
                            self.director.cut_to(Shot::Fire, true);
                        }
                    }
                    _ => g.wait(dt),
                }
            }
            let mut v = *g.state();
            if !live {
                // Мир замер: время не идёт ни для снега, ни для ветра.
                v.dt = 0.0;
            }
            let cut = std::mem::take(&mut self.cut) || (live && v.camera.cut) || self.view.is_none();
            if live || cut || screen == Screen::Photo {
                v.camera = self.director.camera(dt, v.camera, v.pose.pos(Bone::Pelvis), g.world(), &drive);
            } else if let Some(o) = &self.view {
                v.camera = o.camera;
            }
            v.camera.cut = cut;
            self.view = Some(v);
        }
        if self.capture && self.ui.flash == 0.0 {
            self.ui.flash = 1.0;
        } else {
            self.capture = false;
        }
        self.ui.frame(dt, self.size, self.scale);
        true
    }

    /// Записать кадр в командный буфер.
    pub fn render(&mut self, gpu: &Gpu, cb: &CommandBuffer, target: &Texture) {
        let (Some(g), Some(v)) = (&mut self.game, &self.view) else {
            return overlay_only(cb, &mut self.ui, target);
        };
        if std::mem::take(&mut self.capture) {
            // Тот же миг без интерфейса и вспышки.
            let (w, h) = (target.width(), target.height());
            let t = gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, false);
            g.render(cb, v, None, &t);
            self.shutter = Some(Photo { texture: t, path: self.paths.next_photo() });
            self.ui.hud.say("Снимок сохранён в папку «Снимки»");
        }
        g.render(cb, v, Some(&mut self.ui), target);
    }
}

/// Пока мира нет, интерфейс рисуется сам, поверх пустого кадра.
pub fn overlay_only(cb: &CommandBuffer, ui: &mut Ui, target: &Texture) {
    let rp = MTLRenderPassDescriptor::new();
    let c = unsafe { rp.colorAttachments().objectAtIndexedSubscript(0) };
    c.setTexture(Some(target));
    c.setLoadAction(MTLLoadAction::Clear);
    c.setClearColor(MTLClearColor { red: 0.1, green: 0.09, blue: 0.19, alpha: 1.0 });
    c.setStoreAction(MTLStoreAction::Store);
    let e = cb.renderCommandEncoderWithDescriptor(&rp).unwrap();
    ui.draw(&e);
    e.endEncoding();
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Вся игра без окна: старт, пауза, фото, спуск автопилотом до костра и снова наверх.
    /// Собирает настоящий мир, поэтому запускается отдельно: `./x test -p app --release -- --ignored`.
    #[test]
    #[ignore = "собирает мир"]
    fn whole_descent() {
        let gpu = Gpu::new();
        let root = std::env::temp_dir().join("luch-test");
        std::fs::create_dir_all(root.join("cache")).unwrap();
        let settings = Settings::default();
        let game = Game::load(&gpu, &Paths::find().cache(), &settings, (640, 400), true, &Progress::default());
        let (tx, rx) = mpsc::channel();
        tx.send(game).unwrap_or_else(|_| panic!());
        let mut s = Session::new(&gpu, Paths { root: root.clone() }, settings, (rx, Arc::default()));
        s.resize(640, 400, 1.0);
        let run = |s: &mut Session, secs: f32| (0..(secs * 60.0) as u32).for_each(|_| drop(s.tick(1.0 / 60.0)));
        run(&mut s, 0.5);
        assert_eq!(s.ui.menu.screen(), Screen::Title);
        let top = s.view.unwrap().pose.pos(Bone::Pelvis);
        run(&mut s, 3.0);
        assert!(s.view.unwrap().pose.pos(Bone::Pelvis).distance(top) < 0.5, "на вершине райдер стоит");

        s.key(key::SPACE, true, false);
        s.key(key::SPACE, false, false);
        run(&mut s, 5.0);
        assert_eq!(s.ui.menu.screen(), Screen::Ride);
        assert!(s.view.unwrap().velocity.length() > 2.0, "после старта едет сам");

        s.blur();
        run(&mut s, 0.8);
        assert_eq!((s.ui.menu.screen(), s.pace()), (Screen::Pause, Pace::Idle), "без фокуса пауза и тишина");
        assert!(!s.tick(0.01), "замерший кадр не рисуется");
        let (still, eye) = (s.view.unwrap().pose.pos(Bone::Pelvis), s.view.unwrap().camera.eye);
        s.key(key::ESC, true, false);

        s.key(key::F, true, false);
        s.key(key::F, false, false);
        s.held.press(key::W, true);
        run(&mut s, 1.0);
        let v = s.view.unwrap();
        assert!(v.camera.eye.distance(eye) > 1.0 && v.pose.pos(Bone::Pelvis) == still, "камера летит, райдер замер");
        s.held.press(key::W, false);
        s.key(key::ESC, true, false);
        assert_eq!(s.ui.menu.screen(), Screen::Ride);

        s.key(key::R, true, false);
        run(&mut s, 1.0);
        assert_eq!(s.ui.veil, 0.0);

        s.auto = true;
        let mut secs = 0.0;
        while s.ui.menu.screen() == Screen::Ride && secs < 900.0 {
            run(&mut s, 1.0);
            secs += 1.0;
        }
        assert_eq!(s.ui.menu.screen(), Screen::Finish, "за {secs} с не доехал");
        run(&mut s, 4.0);
        s.key(key::ENTER, true, false);
        run(&mut s, 1.0);
        assert_eq!(s.ui.menu.screen(), Screen::Title);
        assert!(s.view.unwrap().pose.pos(Bone::Pelvis).distance(top) < 1.0, "снова на вершине");
        let _ = std::fs::remove_dir_all(root);
    }
}

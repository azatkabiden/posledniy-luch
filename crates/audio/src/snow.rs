//! Snow under the board: the main sound of the game.
//!
//! It is events rather than noise that bring it to life: thousands of micro-fractures of the crust
//! (impulses of random strength and pitch) over a soft rustle, and a terrain that "scrolls" under the
//! board with the distance covered.
use crate::dsp::*;
use crate::link::Controls;

/// Grain bands: (frequency, Q, strength). The low 150–400 Hz gives the snow settling, short clicks at 1–4 kHz the
/// breaking of the crust. The upper bands sound as rare impulses rather than a steady hiss, so they crunch without
/// tiring the ear.
const GRAIN: [(f32, f32, f32); 6] = [(210.0, 1.8, 1.0), (390.0, 2.2, 1.0), (980.0, 2.4, 0.85), (1650.0, 2.2, 0.80), (2500.0, 1.7, 0.42), (3900.0, 1.3, 0.14)];
/// Bending modes of the board.
const BOARD: [(f32, f32); 5] = [(88.0, 0.11), (151.0, 0.10), (236.0, 0.075), (372.0, 0.055), (610.0, 0.03)];

struct Ear {
    pink: Pink,
    hiss: [Svf; 3],
    spray: [Svf; 3],
    glide: Svf,
    grain: [Svf; 6],
    env: [f32; 6],
    air: Svf,
    dip: Svf,
    top: Svf,
    muffle: Lp1,
}

pub struct Snow {
    rng: Rng,
    ear: [Ear; 2],
    board: Modes<5>,
    rumble: [Lp1; 2],
    thin: [Lp1; 2],
    whistle: [Svf; 2],
    path: [Drift; 4],
    slow: [Drift; 6],
    clump: f32,
    clump_to: f32,
    ridge: f32,
    ground: Glide,
    g_hiss: Glide,
    g_spray: Glide,
    g_glide: Glide,
    g_grain: Glide,
    g_carve: Glide,
    g_board: Glide,
    g_air: Glide,
    side: Glide,
    hard: Glide,
    v: Glide,
    skid: Glide,
    edge: Glide,
    press: Glide,
    dark: Glide,
    /// Two skis: 0 is a board .. 1 is skis. Each has its own track of terrain.
    ski: Glide,
    own: [Drift; 4],
}

impl Snow {
    pub fn new() -> Self {
        let ear = || Ear {
            pink: Pink::default(),
            hiss: [Svf::new(420.0, 0.8), Svf::new(1150.0, 0.9), Svf::new(7200.0, 0.7)],
            spray: [Svf::new(480.0, 1.0), Svf::new(1050.0, 1.1), Svf::new(2300.0, 0.9)],
            glide: Svf::new(330.0, 0.7),
            grain: std::array::from_fn(|i| Svf::new(GRAIN[i].0, GRAIN[i].1)),
            env: [0.0; 6],
            air: Svf::new(7800.0, 0.6),
            dip: Svf::new(3600.0, 0.8),
            top: Svf::new(9500.0, 0.6),
            muffle: Lp1::hz(18_000.0),
        };
        let mut board = Modes::SILENT;
        for (i, (f, t)) in BOARD.iter().enumerate() {
            board.tune(i, *f, *t);
        }
        Self {
            rng: Rng::new(11),
            ear: [ear(), ear()],
            board,
            rumble: [Lp1::hz(260.0), Lp1::hz(500.0)],
            thin: [Lp1::hz(120.0), Lp1::hz(90.0)],
            whistle: [Svf::new(1300.0, 7.0), Svf::new(1310.0, 7.0)],
            path: [Drift::new(1, 1.0), Drift::new(2, 1.0), Drift::new(3, 1.0), Drift::new(4, 1.0)],
            slow: std::array::from_fn(|i| Drift::new(20 + i as u32, [0.23, 0.31, 0.17, 0.41, 0.6, 0.13][i])),
            clump: 0.0,
            clump_to: 0.0,
            ridge: 0.0,
            ground: Glide::new(0.0, 0.012, 0.035),
            g_hiss: Glide::new(0.0, 0.05, 0.09),
            g_spray: Glide::new(0.0, 0.03, 0.11),
            g_glide: Glide::new(0.0, 0.05, 0.09),
            g_grain: Glide::new(0.0, 0.03, 0.07),
            g_carve: Glide::new(0.0, 0.12, 0.10),
            g_board: Glide::new(0.0, 0.03, 0.06),
            g_air: Glide::new(0.0, 0.04, 0.09),
            side: Glide::new(0.0, 0.12, 0.12),
            hard: Glide::new(0.0, 0.10, 0.10),
            v: Glide::new(0.0, 0.05, 0.05),
            skid: Glide::new(0.0, 0.03, 0.05),
            edge: Glide::new(0.0, 0.04, 0.05),
            press: Glide::new(1.0, 0.04, 0.05),
            dark: Glide::new(18_000.0, 0.10, 0.06),
            ski: Glide::new(0.0, 0.3, 0.3),
            own: [Drift::new(5, 1.0), Drift::new(6, 1.0), Drift::new(7, 1.0), Drift::new(8, 1.0)],
        }
    }

    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let v = self.v.to(c.speed).end();
        let skid = self.skid.to(c.skid).end();
        let edge = self.edge.to((c.edge / 0.9).min(1.2)).end();
        let press = self.press.to(c.load.clamp(0.0, 2.6).sqrt()).end();
        let deep = (c.depth / 0.12).clamp(0.0, 1.0);
        let hard = self.hard.to((c.groomed * (1.0 - 0.7 * c.powder)).clamp(0.0, 1.0)).end();
        let ground = self.ground.to(c.ground);
        // The slope is not uniform: every few dozen metres the snow is firmer or looser.
        let patch = self.path[3].advance(v * DT / 34.0);
        let hard = (hard + 0.16 * patch).clamp(0.0, 1.0);
        let soft = 1.0 - hard;
        let vn = v / 17.0; // the usual speed of a run is 16–18 m/s

        // The terrain under the board changes with the distance covered: it freezes when standing still and
        // merges into a rustle at speed.
        let ds = v * DT;
        let relief = 0.42 * self.path[0].advance(ds / 2.6) + 0.34 * self.path[1].advance(ds / 0.8) + 0.30 * self.path[2].advance(ds / 0.27);
        let slow: [f32; 6] = std::array::from_fn(|i| self.slow[i].next());
        // Clusters of crunch: the crust breaks in slabs, not in an even stream.
        if self.rng.chance((1.2 + v * 0.42 + skid * 0.8) * (1.0 + 0.5 * patch) * DT) {
            self.clump_to = self.rng.range(0.4, 2.0);
            // A slab first settles dully and only then scatters into clicks.
            for e in &mut self.ear {
                e.env[0] += 0.8 * self.clump_to;
                e.env[1] += 0.5 * self.clump_to;
            }
        }
        self.clump_to *= 1.0 - DT / 0.045;
        self.clump += (self.clump_to - self.clump) * (DT / 0.008);
        let swell = (relief * 0.9 + 0.22 * slow[0]).exp();
        // Skis are narrow and run over different ground: the left and right ears each hear their
        // own.
        let ski = self.ski.to(if c.ski { 1.0 } else { 0.0 }).end();
        let own = [0usize, 2].map(|k| (0.75 * self.own[k].advance(ds / 0.62) + 0.55 * self.own[k + 1].advance(ds / 0.21)) * ski);
        // There is more load on the outer ski.
        let feet = [(own[0] - 0.22 * ski * c.lean).exp(), (own[1] + 0.22 * ski * c.lean).exp()];

        let slip = (skid / 5.0).clamp(0.0, 1.6);
        let moving = step(0.15, 2.5, v);
        let run = vn.min(1.9).powf(0.6);
        // Between arcs the board almost floats: the snow goes quiet and lets the ear rest, and on
        // the edge it comes alive.
        let work = 0.62 + 0.70 * edge.min(1.0) + 0.25 * slip.min(1.0);
        let hiss = self.g_hiss.to(moving * soft * run * work * (0.55 + 0.45 * deep) * press * swell * 0.105 * (1.0 - 0.38 * ski));
        let spray = self.g_spray.to(moving * slip.powf(1.15) * press * swell * (0.75 + 0.25 * soft) * 0.115);
        let glide = self.g_glide.to(moving * run * work * (0.35 + 0.65 * hard) * press.sqrt() * swell * 0.270 * (1.0 - 0.45 * ski));
        let crisp = 0.20 + 0.50 * edge + 0.22 * slip + 0.25 * self.clump;
        let grains = self.g_grain.to(moving * (0.35 + 0.65 * vn.min(1.4)) * crisp * press * swell.sqrt() * (0.62 + 0.38 * soft) * 2.6 * (1.0 + 0.10 * ski));
        let clean = (-skid / 1.6).exp();
        let carve = self.g_carve.to(moving * edge.min(1.0).powi(2) * vn.min(1.6).powf(1.4) * clean * (0.18 + 0.82 * hard) * press * (0.75 + 0.35 * slow[3]) * 0.060 * (1.0 + 0.55 * ski));
        let board = self.g_board.to(moving * (0.25 + 0.75 * hard) * (0.3 + 0.7 * vn.min(1.6)) * (0.6 + 0.6 * slip + 0.4 * self.clump) * swell * 0.0020 * (1.0 - 0.60 * ski));
        let air = self.g_air.to(moving * run * (0.4 + 0.6 * slip.min(1.0)) * swell * 0.028);
        let side = self.side.to((c.lean * 0.22).clamp(-0.3, 0.3));
        let dark = self.dark.to(if c.tumble > 0.5 { 900.0 } else { 15_000.0 }).end();

        // Formants: the faster and the deeper the edge, the brighter; loose snow is darker.
        let bright = 1.0 + 0.24 * ski + 0.10 * patch + 0.30 * (vn - 0.8).clamp(-0.8, 1.0) + 0.14 * edge;
        for (n, e) in self.ear.iter_mut().enumerate() {
            let w = if n == 0 { slow[1] } else { slow[2] };
            e.hiss[0].set(390.0 * bright * (1.0 + 0.12 * w), 0.8);
            e.hiss[1].set(1120.0 * bright * (1.0 - 0.14 * w), 0.9);
            let p = 0.72 + 0.32 * slip.min(1.3) + 0.12 * vn.min(1.5);
            e.spray[0].set(440.0 * p * (1.0 + 0.10 * w), 1.1);
            e.spray[1].set(980.0 * p * (1.0 + 0.13 * slow[4]), 1.2);
            e.spray[2].set(2050.0 * p, 0.9);
            e.glide.set((230.0 + 130.0 * vn.min(1.6)) * (1.0 + 0.15 * w), 0.7);
            for (k, g) in e.grain.iter_mut().enumerate() {
                let (f, q, _) = GRAIN[k];
                g.set(f * (1.0 + 0.16 * slow[(k + n) % 6]) * lerp(0.92, 1.16, hard) * (1.0 + 0.20 * ski), q);
            }
            e.muffle.set(dark);
        }
        let hz = 850.0 + 260.0 * vn.min(1.7) + 240.0 * edge;
        self.whistle[0].set(hz * (1.0 + 0.05 * slow[4]), 6.5);
        self.whistle[1].set(hz * (1.012 + 0.17 * ski) * (1.0 + 0.05 * slow[5]), 6.5);

        // Corduroy: a board across the ridges purrs at the frequency "speed across / pitch".
        let ridge_hz = ((skid + 0.12 * v * edge) / 0.034).min(170.0);
        let ridge_amt = hard * step(9.0, 35.0, ridge_hz) * 0.5;
        // Loose snow: rarer and finer; there are as many grains as still lets single ones be made
        // out.
        let rate = ((20.0 + 12.0 * v + 40.0 * skid + (90.0 + 26.0 * v) * self.clump) * (0.5 + 0.5 * swell)).min(1500.0) / SR;
        let decay: [f32; 6] = [0.0090, 0.0060, 0.0024, 0.0014, 0.0009, 0.0006].map(|t| 1.0 - 1.0 / (t * SR));
        let weight: [f32; 6] = std::array::from_fn(|k| GRAIN[k].2 * [lerp(1.0, 0.30, ski), lerp(1.0, 0.55, ski), 1.0, 1.0, lerp(1.0, 1.15, ski), 1.0][k] * if k < 3 { lerp(1.1, 0.85, hard) } else { lerp(0.75, 1.25, hard) });
        let silent = ground.silent();
        let (mid_w, side_w) = (lerp(0.78, 0.45, ski), lerp(0.63, 0.89, ski));

        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            // The shared part keeps the board in the middle, the separate part spreads the snow to
            // the sides.
            let (m, a, b) = (self.rng.white(), self.rng.white(), self.rng.white());
            let w = [mid_w * m + side_w * a, mid_w * m + side_w * b];
            self.ridge = (self.ridge + ridge_hz / SR).fract();
            let purr = 1.0 + ridge_amt * sin_turn(self.ridge);
            let mut knock = 0.0;
            if self.rng.unit() < rate {
                let u = self.rng.unit();
                let r = self.rng.bits();
                // Many weak fractures and a few strong ones.
                let u3 = u * u * u;
                let a = 0.10 + 1.9 * u3 * u3;
                let k = [0usize, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 5, 5][(r & 15) as usize];
                let p = (r >> 8 & 255) as f32 * (1.0 / 255.0);
                self.ear[0].env[k] += a * (1.0 - 0.8 * p);
                self.ear[1].env[k] += a * (0.2 + 0.8 * p);
                knock = a * (w[0] + 0.5);
            }
            let g = ground.at(i);
            let sd = side.at(i);
            let mut o = [0.0; 2];
            for n in 0..2 {
                let e = &mut self.ear[n];
                let pink = e.pink.tick(w[n]);
                let h = e.hiss[0].bp(pink) * 1.1 + e.hiss[1].bp(pink) * 0.62;
                let s = e.spray[0].bp(pink) + e.spray[1].bp(pink) * 0.85 + e.spray[2].bp(pink) * 0.36;
                let gl = e.glide.bp(pink);
                let mut gr = 0.0;
                for k in 0..6 {
                    gr += e.grain[k].bp(e.env[k] * w[n]) * weight[k];
                    e.env[k] *= decay[k];
                }
                let x = h * hiss.at(i) + s * spray.at(i) * purr + gl * glide.at(i) * purr + gr * grains.at(i) * (0.4 + 0.6 * purr) + e.air.bp(w[n]) * air.at(i);
                let x = e.top.lp(e.dip.bell(x, 0.74));
                o[n] = e.muffle.lp(x) * feet[n] * (1.0 + if n == 0 { -sd } else { sd });
            }
            let mid = self.whistle[0].bp(w[0]) + self.whistle[1].bp(w[1]);
            let r0 = self.rumble[0].lp(w[0] + w[1]);
            let rum = self.rumble[1].lp(r0);
            let b = self.thin[0].hp(self.board.tick((rum * 0.5 + knock * 0.8) * board.at(i)));
            let b = self.thin[1].hp(b) + mid * carve.at(i);
            if !silent {
                // Saturation rounds off the ringing grains without touching the quiet scatter.
                let (l, r) = (crate::dsp::soft((o[0] + b) * 1.9) * 0.30 * g, crate::dsp::soft((o[1] + b) * 1.9) * 0.30 * g);
                ol[i] += l;
                or[i] += r;
                sl[i] += l * 0.10;
                sr[i] += r * 0.10;
            }
        }
    }
}

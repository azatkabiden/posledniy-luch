//! Wind in the ears, the rustle of crowns, trees rushing past and the flutter of the jacket.
use crate::dsp::*;
use crate::link::Controls;

struct Ear {
    pink: Pink,
    pink2: Pink,
    body: Svf,
    mid: Svf,
    tone: Svf,
    needles: Svf,
    needles_hp: Lp1,
    pass: Svf,
    cloth: Svf,
    cut: Svf,
    gust: Drift,
    quick: Drift,
    g_air: Glide,
    g_tone: Glide,
    g_need: Glide,
    g_pass: Glide,
}
pub struct Wind {
    rng: Rng,
    ear: [Ear; 2],
    gust: [Drift; 3],
    flap: Drift,
    air: Glide,
    side: Glide,
    forest: Glide,
    lift: Glide,
    g_cloth: Glide,
    storm: Glide,
}
impl Wind {
    pub fn new() -> Self {
        let ear = |s: u32| Ear {
            pink: Pink::default(),
            pink2: Pink::default(),
            body: Svf::new(180.0, 0.7),
            mid: Svf::new(420.0, 1.1),
            tone: Svf::new(520.0, 5.0),
            needles: Svf::new(1500.0, 0.6),
            needles_hp: Lp1::hz(500.0),
            pass: Svf::new(620.0, 0.7),
            cloth: Svf::new(820.0, 0.8),
            cut: Svf::new(5000.0, 0.6),
            gust: Drift::new(s, 0.37),
            quick: Drift::new(s + 1, 5.5),
            g_air: Glide::new(0.0, 0.10, 0.18),
            g_tone: Glide::new(0.0, 0.5, 0.5),
            g_need: Glide::new(0.0, 0.6, 0.8),
            g_pass: Glide::new(0.0, 0.035, 0.12),
        };
        Self {
            rng: Rng::new(31),
            ear: [ear(41), ear(51)],
            gust: [Drift::new(61, 0.11), Drift::new(62, 0.29), Drift::new(63, 0.05)],
            flap: Drift::new(64, 17.0),
            air: Glide::new(0.0, 0.14, 0.22),
            side: Glide::new(0.0, 0.18, 0.18),
            forest: Glide::new(0.0, 0.7, 0.7),
            lift: Glide::new(0.0, 0.16, 0.10),
            g_cloth: Glide::new(0.0, 0.025, 0.08),
            storm: Glide::new(0.0, 0.9, 1.2),
        }
    }
    pub fn run(&mut self, c: &Controls, out: [&mut Buf; 2], send: [&mut Buf; 2]) {
        let air = self.air.to(c.air).end();
        let side = self.side.to(c.air_side).end();
        let forest = self.forest.to(c.forest.max(c.village * 0.55)).end();
        // In flight the snow is silent, and the wind comes forward.
        let lift = self.lift.to((1.0 - c.ground) * step(0.0, 1.2, c.height + 0.25)).end();
        // On a rail too: rails are quiet themselves, and the air remains the main thing.
        let ahead = if c.grind { 3.0 } else { 1.0 + 0.75 * lift };
        let g = [self.gust[0].next(), self.gust[1].next(), self.gust[2].next()];
        let gust = (0.55 * g[0] + 0.35 * g[1]).exp();
        let a = (air / 19.0).min(2.0); // the oncoming air on a run is 15–21 m/s
        let rush = a.powf(1.55);
        let open = 1.0 - 0.55 * forest;
        let flutter = self.flap.next();
        let cloth = self.g_cloth.to((c.body * 0.75 + 0.10 * step(7.0, 20.0, air) * (0.5 + 0.5 * flutter) + 0.5 * c.tumble * (0.6 + 0.4 * flutter)) * 0.085);
        // A snowstorm: the same low voice of the wind, only thicker, and the forest gives no
        // shelter from it.
        let storm = self.storm.to(c.storm.min(1.0)).end();
        let mut ramps = [[Ramp::line(0.0, 0.0); 4]; 2];
        for (n, e) in self.ear.iter_mut().enumerate() {
            let s = if n == 0 { -side } else { side };
            let own = e.gust.next();
            let q = e.quick.next();
            let near = if n == 0 { c.near_l } else { c.near_r };
            let push = 1.0 + 0.38 * s + 0.18 * own + 0.10 * q * a.min(1.4);
            e.body.set(105.0 + 95.0 * a + 25.0 * own, 0.75);
            e.mid.set((290.0 + 230.0 * a + 45.0 * q) * (1.0 + 0.16 * s + 0.15 * lift), 1.0);
            // The distant voice of the ridge: barely audible, creeping slowly in pitch.
            e.tone.set(330.0 + 90.0 * g[0] + 60.0 * own + 60.0 * a, 4.5);
            e.needles.set(1250.0 + 350.0 * own + 250.0 * g[1], 0.6);
            e.pass.set(480.0 + 16.0 * c.speed, 0.75);
            e.cut.set((1500.0 + 2300.0 * a) * lerp(1.0, 0.55, forest), 0.6);
            ramps[n] = [
                e.g_air.to(rush * gust.sqrt() * open * push * ahead * 0.100 + storm * (0.85 + 0.15 * own) * (1.0 + 0.2 * s) * 0.085),
                e.g_tone.to((0.012 + 0.030 * a.min(1.0)) * gust * (1.0 - forest)),
                e.g_need.to(forest * (1.0 - c.village) * gust * (0.6 + 0.4 * own) * (0.020 + 0.018 * a.min(1.2))),
                e.g_pass.to((near * (c.speed / 13.0).min(1.6).powf(1.3) * 0.15).min(0.2)),
            ];
        }
        let [ol, or] = out;
        let [sl, sr] = send;
        for i in 0..BLOCK {
            for n in 0..2 {
                let w = self.rng.white();
                let w2 = self.rng.white();
                let e = &mut self.ear[n];
                let p = e.pink.tick(w);
                let p2 = e.pink2.tick(w2);
                let [a, t, nd, ps] = ramps[n];
                let rush = (e.body.bp(p) * 1.15 + e.mid.bp(p) * 0.75) * a.at(i) + e.tone.bp(p2) * t.at(i);
                let pass = e.pass.bp(p2) * ps.at(i);
                let need = e.needles.bp(p2);
                let need = e.needles_hp.hp(need) * nd.at(i);
                let x = e.cut.lp(rush + pass) + need + e.cloth.bp(p2) * cloth.at(i);
                if n == 0 {
                    ol[i] += x;
                    sl[i] += (pass + need) * 0.3;
                } else {
                    or[i] += x;
                    sr[i] += (pass + need) * 0.3;
                }
            }
        }
    }
}

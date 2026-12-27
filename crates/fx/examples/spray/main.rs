//! A test range for the effects: a snowy slope, a capsule rider and riding scripts. `./x run --profile fast
//! -p fx --example spray -- [script ...] [--strip] [--bench]`
mod events;
mod ride;
mod scene;

use core3d::glam::{Mat4, UVec2, Vec2};
use fx::Fx;
use gpu::{Frame, Gpu, Ring, SceneEffects, mtl::*};
use scene::Stage;

const SIZE: UVec2 = UVec2::new(1814, 1178);
const DT: f32 = 1.0 / 120.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| args.iter().find_map(|a| a.strip_prefix(f).map(str::to_string));
    let named: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let quality = value("--q=").map_or(1.0, |v| v.parse().unwrap());
    let dt = value("--fps=").map_or(DT, |v| 1.0 / v.parse::<f32>().unwrap());
    let gpu = Gpu::new();
    let world = scene::world();
    let mut stage = Stage::new(&gpu, &world, SIZE);
    let t1 = std::time::Instant::now();
    let mut fx = Fx::new(&gpu, &world);
    println!("Fx::new {:.0} ms", t1.elapsed().as_secs_f64() * 1e3);
    fx.quality = quality;
    fx.level(&events::level(&world));
    // In the game the renderer provides the terrain.
    let hz = &world.sun_horizon;
    let half: Vec<u8> = hz.data.iter().flat_map(|v| core3d::mesh::f16(*v).to_le_bytes()).collect();
    let horizon = gpu.texture_from(MTLPixelFormat::R16Float, hz.w, hz.h, 2, &half, false);
    fx.over(&world).ground(&stage.height, &horizon);
    fx.parts = value("--parts=").map_or(!0, |v| v.parse().unwrap());
    if flag("--atlas") {
        for (i, t) in fx.atlas().into_iter().enumerate() {
            let out = gpu.texture(t.pixelFormat(), t.width(), t.height(), MTLTextureUsage::ShaderRead, MTLStorageMode::Shared, true);
            let cb = gpu.queue.commandBuffer().unwrap();
            let e = cb.blitCommandEncoder().unwrap();
            unsafe { e.copyFromTexture_toTexture(t, &out) };
            e.endEncoding();
            cb.commit();
            cb.waitUntilCompleted();
            let px = gpu.read_rgba8(&out);
            // Colour of the light on the left, density on the right.
            let n = out.width();
            let mut img = vec![255u8; n * 2 * n * 4];
            for y in 0..n {
                for x in 0..n {
                    let s = (y * n + x) * 4;
                    let (a, b) = ((y * 2 * n + x) * 4, (y * 2 * n + n + x) * 4);
                    for c in 0..3 {
                        img[a + c] = (px[s + c] as u32 * px[s + 3] as u32 / 255) as u8;
                        img[b + c] = px[s + 3];
                    }
                }
            }
            core3d::image::save_rgba8(format!("shots/fx/atlas-{i}.png"), n as u32 * 2, n as u32, &img).unwrap();
        }
        return;
    }
    for (name, mut ride) in events::all(&world) {
        if !named.is_empty() && !named.iter().any(|n| *n == name) {
            continue;
        }
        fx.reset();
        let ring = Ring::new(&gpu, size_of::<Frame>());
        let (mut prev, mut index) = (None::<Mat4>, 0u32);
        let (mut cpu, mut g_compute, mut g_with, mut g_without) = (vec![], vec![], vec![], vec![]);
        let (shots, strip) = (ride.shots(), flag("--strip"));
        let frames = (ride.length() / dt) as usize;
        for i in 0..frames {
            let mut s = ride.step(&world, dt);
            stage.extra = events::direct(name, s.time, dt, &world, &mut s, &mut fx);
            let mut frame = Frame::new(&s, SIZE.as_vec2(), Vec2::ZERO, index, prev, &world.lamps);
            frame.rider.w = 1.3;
            let fb = ring.write(index as usize, &[frame]).clone();
            let cb = gpu.queue.commandBuffer().unwrap();
            let c0 = std::time::Instant::now();
            fx.over(&world).compute(&cb, &s, &frame, &fb);
            cpu.push(c0.elapsed().as_secs_f64() * 1e3);
            if flag("--bench") {
                g_compute.push(scene::finish_ms(&cb));
            } else {
                cb.commit();
            }
            let t = i as f32 * dt;
            let shot = shots.iter().position(|q| (q - t).abs() < dt * 0.5);
            let in_strip = strip && shots.first().is_some_and(|q| t >= *q && t < q + 8.0 / 30.0 && ((t - q) * 30.0).fract() < dt * 30.0 - 1e-3);
            if flag("--bench") {
                // Other programs share the graphics card: we draw the same frame several times and take the
                // best.
                let (mut without, mut with) = (f64::MAX, f64::MAX);
                for _ in 0..6 {
                    without = without.min(stage.render(&gpu, &s, &fb, &mut fx.over(&world), false));
                    with = with.min(stage.render(&gpu, &s, &fb, &mut fx.over(&world), true));
                }
                g_without.push(without);
                g_with.push(with);
            } else if shot.is_some() || in_strip {
                stage.render(&gpu, &s, &fb, &mut fx.over(&world), true);
                let px = stage.finish(&gpu, &fb);
                let file = if in_strip { format!("shots/fx/strip/{name}-{:02}.png", ((t - shots[0]) * 30.0).round()) } else { format!("shots/fx/{name}-{}.png", shot.unwrap()) };
                core3d::image::save_rgba8(&file, SIZE.x, SIZE.y, &px).unwrap();
                println!("{file}  {:?}", fx.stats());
            } else {
                cb.waitUntilCompleted();
            }
            prev = Some(frame.view_proj_nj);
            index += 1;
        }
        if flag("--bench") {
            let stat = |v: &mut Vec<f64>| {
                let mut v: Vec<f64> = v.split_off(v.len() / 4);
                v.sort_by(f64::total_cmp);
                (v[v.len() / 2], v[v.len() * 98 / 100])
            };
            let mut draw: Vec<f64> = g_with.iter().zip(&g_without).map(|(a, b)| a - b).collect();
            let (c, d, p) = (stat(&mut g_compute), stat(&mut draw), stat(&mut cpu));
            println!("{name:8} compute {:.3}/{:.3}  draw {:.3}/{:.3}  sum {:.3}/{:.3} ms | CPU {:.3}/{:.3} ms  {:?}", c.0, c.1, d.0, d.1, c.0 + d.0, c.1 + d.1, p.0, p.1, fx.stats());
        }
    }
}

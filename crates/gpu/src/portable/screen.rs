//! Window frames.
use core3d::both;

use super::{CommandBuffer, Gpu, Texture, core::fail, format::*};

pub struct Screen {
    gpu: Gpu,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// Drawing straight into the window's frame is possible only if it has the right format and may be read
    /// (interface backdrops ask for that). Otherwise the game draws into this texture, and a copy goes to the
    /// window.
    own: Option<Texture>,
    direct: bool,
}
pub struct Drawable {
    pub texture: Texture,
    frame: wgpu::SurfaceTexture,
}

impl Screen {
    pub fn new(gpu: &Gpu, window: impl Into<wgpu::SurfaceTarget<'static>>, w: usize, h: usize) -> Self {
        use wgpu::TextureUsages as U;
        let core = gpu.core();
        let surface = core.instance.create_surface(window).unwrap_or_else(|e| fail(&both!(format!, "Видеокарта не может рисовать в это окно: {e}", "The graphics card cannot draw into this window: {e}")));
        let caps = surface.get_capabilities(&core.adapter);
        let want = wgpu::TextureFormat::Bgra8Unorm;
        let plain = |f: &&wgpu::TextureFormat| f.remove_srgb_suffix() == **f;
        let Some(format) = caps.formats.iter().find(|f| **f == want).or_else(|| caps.formats.iter().find(plain)).or(caps.formats.first()).copied() else {
            fail(&both!(
                format!,
                "Видеокарта «{}» не подключена к этому экрану. Другую можно выбрать переменной LUCH_GPU, например LUCH_GPU=intel.",
                "The graphics card {} is not connected to this display. You can pick another one with the LUCH_GPU variable, for example LUCH_GPU=intel.",
                core.adapter.get_info().name
            ))
        };
        let direct = format == want && caps.usages.contains(U::COPY_SRC);
        let config = wgpu::SurfaceConfiguration {
            usage: if direct { U::RENDER_ATTACHMENT | U::COPY_SRC } else { U::RENDER_ATTACHMENT },
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: w.max(1) as u32,
            height: h.max(1) as u32,
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            // The colours are already in screen gamma: they must not be converted again.
            view_formats: if format.remove_srgb_suffix() != format { vec![format.remove_srgb_suffix()] } else { vec![] },
        };
        surface.configure(&core.device, &config);
        Self { gpu: gpu.clone(), surface, config, own: None, direct }
    }
    pub fn resize(&mut self, w: usize, h: usize) {
        let (w, h) = (w.max(1) as u32, h.max(1) as u32);
        if (self.config.width, self.config.height) != (w, h) {
            (self.config.width, self.config.height) = (w, h);
            self.configure();
        }
    }
    fn configure(&self) {
        self.surface.configure(&self.gpu.core().device, &self.config);
    }
    /// The next frame. `None`: the window is covered by others or has just changed, and there is nothing to
    /// draw into yet.
    pub fn next(&mut self) -> Option<Drawable> {
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match self.surface.get_current_texture() {
            T::Success(f) => f,
            T::Suboptimal(f) => {
                drop(f);
                self.configure();
                match self.surface.get_current_texture() {
                    T::Success(f) | T::Suboptimal(f) => f,
                    _ => return None,
                }
            }
            T::Outdated | T::Lost => {
                self.configure();
                return None;
            }
            _ => return None,
        };
        let (w, h) = (frame.texture.width() as usize, frame.texture.height() as usize);
        let texture = if self.direct {
            self.gpu.wrap(frame.texture.clone())
        } else {
            if self.own.as_ref().is_none_or(|t| (t.width(), t.height()) != (w, h)) {
                self.own = Some(self.gpu.texture(MTLPixelFormat::BGRA8Unorm, w, h, MTLTextureUsage::RenderTarget, MTLStorageMode::Private, false));
            }
            self.own.clone().unwrap()
        };
        Some(Drawable { texture, frame })
    }
    /// Submit the frame and show it.
    pub fn show(&self, cb: &CommandBuffer, d: Drawable) {
        if !self.direct {
            let view = d.frame.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(self.config.format.remove_srgb_suffix()), ..Default::default() });
            cb.copy_to_screen(&d.texture, &view, self.config.format.remove_srgb_suffix());
        }
        cb.commit();
        self.gpu.core().queue.present(d.frame);
    }
}

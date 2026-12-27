//! Temporal upscaling by the system.
use crate::upscale::Input;
use gpu::{mtl::*, *};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_metal_fx::*;

pub struct Scaler(Retained<ProtocolObject<dyn MTLFXTemporalScaler>>);

impl Scaler {
    pub fn new(gpu: &Gpu, max: (usize, usize), min: (usize, usize), out: (usize, usize)) -> Option<Self> {
        unsafe {
            if !MTLFXTemporalScalerDescriptor::supportsDevice(&gpu.device) {
                return None;
            }
            let d = MTLFXTemporalScalerDescriptor::new();
            d.setColorTextureFormat(targets::COLOR);
            d.setDepthTextureFormat(targets::DEPTH);
            d.setMotionTextureFormat(targets::MOTION);
            d.setOutputTextureFormat(MTLPixelFormat::RGBA16Float);
            d.setInputWidth(max.0);
            d.setInputHeight(max.1);
            d.setOutputWidth(out.0);
            d.setOutputHeight(out.1);
            d.setAutoExposureEnabled(false);
            if min.0 < max.0 {
                d.setInputContentPropertiesEnabled(true);
                let hi = MTLFXTemporalScalerDescriptor::supportedInputContentMaxScaleForDevice(&gpu.device);
                let lo = MTLFXTemporalScalerDescriptor::supportedInputContentMinScaleForDevice(&gpu.device);
                d.setInputContentMinScale((out.0 as f32 / max.0 as f32 * 0.99).max(lo));
                d.setInputContentMaxScale((out.0 as f32 / min.0 as f32 * 1.02).min(hi));
            }
            d.newTemporalScalerWithDevice(&gpu.device).map(Self)
        }
    }
    pub fn encode(&self, cb: &CommandBuffer, i: &Input, out: &Texture, exposure: &Texture) {
        unsafe {
            self.0.setColorTexture(Some(i.color));
            self.0.setDepthTexture(Some(i.depth));
            self.0.setMotionTexture(Some(i.motion));
            self.0.setOutputTexture(Some(out));
            self.0.setExposureTexture(Some(exposure));
            self.0.setInputContentWidth(i.size.0);
            self.0.setInputContentHeight(i.size.1);
            self.0.setJitterOffsetX(i.jitter.x);
            self.0.setJitterOffsetY(i.jitter.y);
            self.0.setMotionVectorScaleX(1.0);
            self.0.setMotionVectorScaleY(1.0);
            self.0.setDepthReversed(true);
            self.0.setReset(i.reset);
            self.0.encodeToCommandBuffer(cb);
        }
    }
}

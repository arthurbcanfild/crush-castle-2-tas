//! Placa de vídeo de mentira: aceita tudo e não desenha nada. `BitmapData.draw` devolve transparente.
use ruffle_render::backend::*;
use ruffle_render::bitmap::*;
use ruffle_render::commands::CommandList;
use ruffle_render::error::Error;
use ruffle_render::pixel_bender::{PixelBenderShader, PixelBenderShaderHandle};
use ruffle_render::pixel_bender_support::PixelBenderShaderArgument;
use ruffle_render::quality::StageQuality;
use ruffle_render::shape_utils::DistilledShape;
use std::borrow::Cow;
use std::num::NonZeroU32;
use std::sync::Arc;

pub struct SemTela;
#[derive(Debug)]
struct B;
impl BitmapHandleImpl for B {}
#[derive(Debug)]
struct F;
impl ShapeHandleImpl for F {}
#[derive(Debug)]
struct Area(PixelRegion);
impl SyncHandle for Area {}

fn bmp() -> Result<BitmapHandle, Error> {
    Ok(BitmapHandle(Arc::new(B)))
}

impl RenderBackend for SemTela {
    fn viewport_dimensions(&self) -> ViewportDimensions {
        ViewportDimensions { width: 800, height: 550, scale_factor: 1.0 }
    }
    fn set_viewport_dimensions(&mut self, _: ViewportDimensions) {}
    fn register_shape(&mut self, _: DistilledShape, _: &dyn BitmapSource) -> ShapeHandle {
        ShapeHandle(Arc::new(F))
    }
    fn render_offscreen(&mut self, _: BitmapHandle, _: CommandList, _: StageQuality, r: PixelRegion) -> Option<Box<dyn SyncHandle>> {
        Some(Box::new(Area(r)))
    }
    fn submit_frame(&mut self, _: ruffle_core::Color, _: CommandList, _: Vec<BitmapCacheEntry>) {}
    fn register_bitmap(&mut self, _: Bitmap<'_>) -> Result<BitmapHandle, Error> {
        bmp()
    }
    fn update_texture(&mut self, _: &BitmapHandle, _: Bitmap<'_>, _: PixelRegion) -> Result<(), Error> {
        Ok(())
    }
    fn create_context3d(&mut self, _: Context3DProfile) -> Result<Box<dyn Context3D>, Error> {
        Err(Error::Unimplemented("3d".into()))
    }
    fn debug_info(&self) -> Cow<'static, str> {
        "sem tela".into()
    }
    fn name(&self) -> &'static str {
        "sem tela"
    }
    fn set_quality(&mut self, _: StageQuality) {}
    fn run_pixelbender_shader(&mut self, _: PixelBenderShaderHandle, _: &[PixelBenderShaderArgument], _: &PixelBenderTarget) -> Result<PixelBenderOutput, Error> {
        Err(Error::Unimplemented("shader".into()))
    }
    fn resolve_sync_handle(&mut self, h: Box<dyn SyncHandle>, f: RgbaBufRead) -> Result<(), Error> {
        let h: Box<dyn std::any::Any> = h;
        let r = h.downcast::<Area>().unwrap().0;
        let (w, a) = (r.width(), r.height());
        f(&vec![0; (w * a * 4) as usize], w * 4);
        Ok(())
    }
    fn compile_pixelbender_shader(&mut self, _: PixelBenderShader) -> Result<PixelBenderShaderHandle, Error> {
        Err(Error::Unimplemented("shader".into()))
    }
    fn create_empty_texture(&mut self, _: NonZeroU32, _: NonZeroU32) -> Result<BitmapHandle, Error> {
        bmp()
    }
}

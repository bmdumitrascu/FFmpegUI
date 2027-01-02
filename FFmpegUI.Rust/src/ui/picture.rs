//! The app's picture on a see-through background, embedded in the exe.

use windows::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromScan0, GdipCreateBitmapFromStream, GdipCreateHICONFromBitmap,
    GdipDeleteGraphics, GdipDisposeImage, GdipDrawImageRectI, GdipGetImageGraphicsContext,
    GdipSetInterpolationMode, GpBitmap, InterpolationModeHighQualityBicubic,
};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::HICON;

const PICTURE: &[u8] = include_bytes!("../../assets/picture.png");
/// Trimmed, bolder and with a light film strip, to show at a title bar's size.
const TITLE: &[u8] = include_bytes!("../../assets/title.png");

/// Four bytes a pixel, the colours already scaled by how opaque the pixel is.
const PREMULTIPLIED: i32 = 0x000E_200B;
/// The same with the colours as they are, which is what an icon holds.
const PLAIN: i32 = 0x0026_200A;

/// Draws the picture, `size` pixels square, into memory laid out as `PREMULTIPLIED`.
///
/// # Safety
/// `pixels` must hold `size` times `size` pixels of four bytes each.
pub unsafe fn draw(pixels: *mut u8, size: i32) {
    let mut canvas = std::ptr::null_mut();
    unsafe {
        GdipCreateBitmapFromScan0(size, size, size * 4, PREMULTIPLIED, Some(pixels), &mut canvas);
        draw_on(canvas, PICTURE, size);
        GdipDisposeImage(canvas.cast());
    }
}

/// The title bar's picture as an icon, `size` pixels square. The caller destroys it.
pub fn icon(size: i32) -> HICON {
    let mut canvas = std::ptr::null_mut();
    let mut icon = HICON::default();
    unsafe {
        GdipCreateBitmapFromScan0(size, size, 0, PLAIN, None, &mut canvas);
        draw_on(canvas, TITLE, size);
        // Without the picture there is no icon, and the window keeps the exe's.
        GdipCreateHICONFromBitmap(canvas, &mut icon);
        GdipDisposeImage(canvas.cast());
    }
    icon
}

unsafe fn draw_on(canvas: *mut GpBitmap, png: &[u8], size: i32) {
    let stream = unsafe { SHCreateMemStream(Some(png)) };
    let Some(stream) = stream else { return };
    let (mut picture, mut graphics) = (std::ptr::null_mut(), std::ptr::null_mut());
    unsafe {
        GdipCreateBitmapFromStream(&stream, &mut picture);
        GdipGetImageGraphicsContext(canvas.cast(), &mut graphics);
        GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);
        GdipDrawImageRectI(graphics, picture.cast(), 0, 0, size, size);
        GdipDeleteGraphics(graphics);
        GdipDisposeImage(picture.cast());
    }
}

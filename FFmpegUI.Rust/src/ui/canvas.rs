//! Smooth rounded shapes (GDI+) and text (GDI) on one device context.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateSolidBrush,
    DRAW_TEXT_FORMAT, DT_CALCRECT, DT_NOPREFIX, DeleteDC, DeleteObject, DrawTextW, EndPaint,
    FillRect, HDC, HFONT, PAINTSTRUCT, SRCCOPY, SelectObject, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows::Win32::Graphics::GdiPlus::{
    FillModeAlternate, GdipAddPathArc, GdipClosePathFigure, GdipCreateFromHDC, GdipCreatePath,
    GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush, GdipDeleteGraphics, GdipDeletePath,
    GdipDeletePen, GdipDrawArc, GdipDrawLines, GdipDrawPath, GdipFillPath, GdipFillPolygon,
    GdipSetPenLineJoin, GdipSetPixelOffsetMode, GdipSetSmoothingMode, GdiplusStartup,
    GdiplusStartupInput, GpGraphics, GpPath, LineJoinRound, PixelOffsetModeHalf, PointF,
    SmoothingModeAntiAlias, UnitPixel,
};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use super::theme::Rgb;

/// Loads GDI+ for the life of the process.
pub fn start() {
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    let mut token = 0;
    // Without it the shapes are missing but the text still shows.
    unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
}

/// Paints a window off screen first, so nothing flickers; `draw` gets the context and the area.
pub fn buffered(window: HWND, draw: impl FnOnce(HDC, RECT)) {
    let mut paint = PAINTSTRUCT::default();
    let mut area = RECT::default();
    unsafe {
        let screen = BeginPaint(window, &mut paint);
        let _ = GetClientRect(window, &mut area);
        let memory = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, area.right, area.bottom);
        let previous = SelectObject(memory, bitmap.into());
        draw(memory, area);
        // A missed frame is made up by the next one.
        let _ = BitBlt(screen, 0, 0, area.right, area.bottom, Some(memory), 0, 0, SRCCOPY);
        SelectObject(memory, previous);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        let _ = EndPaint(window, &paint);
    }
}

pub struct Canvas {
    context: HDC,
    graphics: *mut GpGraphics,
}

impl Canvas {
    pub fn new(context: HDC) -> Self {
        let mut graphics = std::ptr::null_mut();
        unsafe {
            GdipCreateFromHDC(context, &mut graphics);
            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            // A pixel spans x to x + 1, as in GDI. By default GDI+ centres it on x, which
            // shifts shapes half a pixel and squares off their right and bottom corners.
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHalf);
        }
        Self { context, graphics }
    }

    pub fn fill(&self, area: RECT, radius: i32, color: Rgb) {
        if radius == 0 {
            // Square corners need no smoothing, which would leave a faint edge.
            return self.fill_rectangle(area, color);
        }
        let path = rounded_path(area, radius, 0.0);
        let mut brush = std::ptr::null_mut();
        unsafe {
            GdipCreateSolidFill(color.argb(), &mut brush);
            GdipFillPath(self.graphics, brush.cast(), path);
            GdipDeleteBrush(brush.cast());
            GdipDeletePath(path);
        }
    }

    /// A line just inside the area.
    pub fn outline(&self, area: RECT, radius: i32, color: Rgb, width: i32) {
        let path = rounded_path(area, radius, width as f32 / 2.0);
        let mut pen = std::ptr::null_mut();
        unsafe {
            GdipCreatePen1(color.argb(), width as f32, UnitPixel, &mut pen);
            GdipDrawPath(self.graphics, pen, path);
            GdipDeletePen(pen);
            GdipDeletePath(path);
        }
    }

    /// Part of a circle inside the area, in degrees clockwise from three o'clock.
    pub fn arc(&self, area: RECT, start: f32, sweep: f32, color: Rgb, width: i32) {
        let mut pen = std::ptr::null_mut();
        let inset = width as f32 / 2.0;
        unsafe {
            GdipCreatePen1(color.argb(), width as f32, UnitPixel, &mut pen);
            GdipDrawArc(
                self.graphics,
                pen,
                area.left as f32 + inset,
                area.top as f32 + inset,
                (area.right - area.left) as f32 - width as f32,
                (area.bottom - area.top) as f32 - width as f32,
                start,
                sweep,
            );
            GdipDeletePen(pen);
        }
    }

    /// A filled shape with straight sides.
    pub fn polygon(&self, corners: &[(f32, f32)], color: Rgb) {
        let points = points(corners);
        let mut brush = std::ptr::null_mut();
        unsafe {
            GdipCreateSolidFill(color.argb(), &mut brush);
            GdipFillPolygon(
                self.graphics,
                brush.cast(),
                points.as_ptr(),
                points.len() as i32,
                FillModeAlternate,
            );
            GdipDeleteBrush(brush.cast());
        }
    }

    /// A line through the points, round where it turns.
    pub fn polyline(&self, through: &[(f32, f32)], color: Rgb, width: f32) {
        let points = points(through);
        let mut pen = std::ptr::null_mut();
        unsafe {
            GdipCreatePen1(color.argb(), width, UnitPixel, &mut pen);
            GdipSetPenLineJoin(pen, LineJoinRound);
            GdipDrawLines(self.graphics, pen, points.as_ptr(), points.len() as i32);
            GdipDeletePen(pen);
        }
    }

    pub fn text(
        &self,
        text: &str,
        mut area: RECT,
        font: HFONT,
        color: Rgb,
        format: DRAW_TEXT_FORMAT,
    ) {
        let mut text: Vec<u16> = text.encode_utf16().collect();
        // An empty vector has no real address, which `DrawTextW` reads when told to
        // shorten the text.
        if text.is_empty() {
            return;
        }
        unsafe {
            let previous = SelectObject(self.context, font.into());
            SetBkMode(self.context, TRANSPARENT);
            SetTextColor(self.context, color.colorref());
            DrawTextW(self.context, &mut text, &mut area, format);
            SelectObject(self.context, previous);
        }
    }

    /// The width and height a text takes; with a wrapping format, within `width`.
    pub fn measure(
        &self,
        text: &str,
        font: HFONT,
        width: i32,
        format: DRAW_TEXT_FORMAT,
    ) -> (i32, i32) {
        let mut text: Vec<u16> = text.encode_utf16().collect();
        if text.is_empty() {
            return (0, 0);
        }
        let mut area = RECT { left: 0, top: 0, right: width, bottom: 0 };
        unsafe {
            let previous = SelectObject(self.context, font.into());
            DrawTextW(self.context, &mut text, &mut area, format | DT_CALCRECT | DT_NOPREFIX);
            SelectObject(self.context, previous);
        }
        (area.right, area.bottom)
    }

    fn fill_rectangle(&self, area: RECT, color: Rgb) {
        unsafe {
            let brush = CreateSolidBrush(color.colorref());
            FillRect(self.context, &area, brush);
            let _ = DeleteObject(brush.into());
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe { GdipDeleteGraphics(self.graphics) };
    }
}

fn points(corners: &[(f32, f32)]) -> Vec<PointF> {
    corners.iter().map(|&(x, y)| PointF { X: x, Y: y }).collect()
}

/// A rectangle with round corners; a radius of half the size makes a circle.
fn rounded_path(area: RECT, radius: i32, inset: f32) -> *mut GpPath {
    let left = area.left as f32 + inset;
    let top = area.top as f32 + inset;
    let right = area.right as f32 - inset;
    let bottom = area.bottom as f32 - inset;
    let diameter = (radius as f32 * 2.0 - inset * 2.0).max(1.0);
    let corners = [
        (left, top, 180.0),
        (right - diameter, top, 270.0),
        (right - diameter, bottom - diameter, 0.0),
        (left, bottom - diameter, 90.0),
    ];
    let mut path = std::ptr::null_mut();
    unsafe {
        GdipCreatePath(FillModeAlternate, &mut path);
        for (x, y, start) in corners {
            GdipAddPathArc(path, x, y, diameter, diameter, start, 90.0);
        }
        GdipClosePathFigure(path);
    }
    path
}

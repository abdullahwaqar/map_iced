//! wilco: raster images pinned to the map, such as a georeferenced chart.
//!
//! An overlay is given by three corners of the image (top-left, top-right,
//! bottom-left). On a Web-Mercator map any rotate-and-scale placement is a
//! rotated rectangle on screen, so it draws as one image with a rotation;
//! shear, which three arbitrary corners could imply, is not represented.

use crate::gui_system::internal_math::DrawingPositionConverter;
use crate::gui_system::latitude_longitude::LatitudeLongitude;
use iced::advanced::graphics::geometry::Frame;
use iced::advanced::image::{Handle, Image};
use iced::{Radians, Rectangle, Renderer, Size, Vector};

/// An image pinned to the map by its corners.
#[derive(Debug, Clone)]
pub struct ImageOverlay {
    /// The pixels.
    pub handle: Handle,
    /// Where the image's top-left corner lies.
    pub top_left: LatitudeLongitude,
    /// Where its top-right corner lies.
    pub top_right: LatitudeLongitude,
    /// Where its bottom-left corner lies.
    pub bottom_left: LatitudeLongitude,
    /// 0.0 (invisible) to 1.0 (as is).
    pub opacity: f32,
}

/// Draws the overlays that reach into a view of `size`, in order.
pub(crate) fn draw_overlays(
    frame: &mut Frame<Renderer>,
    converter: &DrawingPositionConverter,
    size: Size,
    overlays: &[ImageOverlay],
) {
    for overlay in overlays {
        let p0 = converter.get_unclipped_drawing_position(overlay.top_left);
        let p1 = converter.get_unclipped_drawing_position(overlay.top_right);
        let p2 = converter.get_unclipped_drawing_position(overlay.bottom_left);
        let u = Vector::new(p1.x - p0.x, p1.y - p0.y);
        let v = Vector::new(p2.x - p0.x, p2.y - p0.y);
        let (width, height) = (u.x.hypot(u.y), v.x.hypot(v.y));
        if width < 1.0 || height < 1.0 || overlay.opacity <= 0.0 {
            continue;
        }
        let centre = Vector::new(p0.x + (u.x + v.x) / 2.0, p0.y + (u.y + v.y) / 2.0);
        // Cull by the circle around the image; cheap and conservative.
        let radius = width.hypot(height) / 2.0;
        let (w, h) = (size.width as f64, size.height as f64);
        if centre.x + radius < 0.0
            || centre.y + radius < 0.0
            || centre.x - radius > w
            || centre.y - radius > h
        {
            continue;
        }
        let angle = u.y.atan2(u.x);
        frame.with_save(|frame| {
            frame.translate(Vector::new(centre.x as f32, centre.y as f32));
            frame.rotate(Radians(angle as f32));
            frame.draw_image(
                Rectangle {
                    x: -width as f32 / 2.0,
                    y: -height as f32 / 2.0,
                    width: width as f32,
                    height: height as f32,
                },
                Image::new(overlay.handle.clone()).opacity(overlay.opacity.clamp(0.0, 1.0)),
            );
        });
    }
}

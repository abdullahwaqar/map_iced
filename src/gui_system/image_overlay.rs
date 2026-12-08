//! wilco: raster images pinned to the map, such as a georeferenced chart.
//!
//! An overlay is north-up: its pixel rows run east–west, and it is placed by
//! its north-west and south-east corners. A rotated image (a chart drawn
//! with its runways across the page) is to be rotated into a north-up one,
//! with see-through corners, before it is handed over.
//!
//! Why not rotate while drawing: iced 0.14 rotates an image by turning its
//! texture coordinates in normalised (0..1) space, which skews any image
//! that is not square, and an image too big for one atlas page is split
//! into pieces that each turn about their own centre. Both shift and warp
//! the image, so it no longer lines up with the map.

use crate::gui_system::internal_math::DrawingPositionConverter;
use crate::gui_system::latitude_longitude::LatitudeLongitude;
use iced::advanced::graphics::geometry::Frame;
use iced::advanced::image::{Handle, Image};
use iced::{Rectangle, Renderer, Size};

/// A north-up image pinned to the map by two corners.
#[derive(Debug, Clone)]
pub struct ImageOverlay {
    /// The pixels.
    pub handle: Handle,
    /// Where the image's top-left corner lies.
    pub north_west: LatitudeLongitude,
    /// Where its bottom-right corner lies.
    pub south_east: LatitudeLongitude,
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
        let nw = converter.get_unclipped_drawing_position(overlay.north_west);
        let se = converter.get_unclipped_drawing_position(overlay.south_east);
        let (width, height) = (se.x - nw.x, se.y - nw.y);
        if width < 1.0 || height < 1.0 || overlay.opacity <= 0.0 {
            continue;
        }
        let (w, h) = (size.width as f64, size.height as f64);
        if se.x < 0.0 || se.y < 0.0 || nw.x > w || nw.y > h {
            continue;
        }
        frame.draw_image(
            Rectangle {
                x: nw.x as f32,
                y: nw.y as f32,
                width: width as f32,
                height: height as f32,
            },
            Image::new(overlay.handle.clone()).opacity(overlay.opacity.clamp(0.0, 1.0)),
        );
    }
}

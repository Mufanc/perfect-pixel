use crate::{Image, RgbBuffer};

pub fn sample_center<I: Image>(image: &I, x_coords: &[usize], y_coords: &[usize]) -> RgbBuffer {
    let nx = x_coords.len().saturating_sub(1);
    let ny = y_coords.len().saturating_sub(1);
    let mut out = RgbBuffer::new(nx, ny);

    for j in 0..ny {
        for i in 0..nx {
            let cx = ((x_coords[i] + x_coords[i + 1]) / 2).min(image.size().0 - 1);
            let cy = ((y_coords[j] + y_coords[j + 1]) / 2).min(image.size().1 - 1);
            out.data[j * nx + i] = image.at(cx, cy);
        }
    }

    out
}

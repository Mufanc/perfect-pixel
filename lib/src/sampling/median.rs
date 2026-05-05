use crate::{Image, RgbBuffer};

pub fn sample_median<I: Image>(image: &I, x_coords: &[usize], y_coords: &[usize]) -> RgbBuffer {
    let nx = x_coords.len().saturating_sub(1);
    let ny = y_coords.len().saturating_sub(1);
    let mut out = RgbBuffer::new(nx, ny);

    for j in 0..ny {
        let y0 = y_coords[j];
        let y1 = y_coords[j + 1];
        for i in 0..nx {
            let x0 = x_coords[i];
            let x1 = x_coords[i + 1];

            let mut r_vals = Vec::new();
            let mut g_vals = Vec::new();
            let mut b_vals = Vec::new();

            for y in y0..y1 {
                for x in x0..x1 {
                    let [r, g, b] = image.at(x, y);
                    r_vals.push(r);
                    g_vals.push(g);
                    b_vals.push(b);
                }
            }

            if !r_vals.is_empty() {
                r_vals.sort_unstable();
                g_vals.sort_unstable();
                b_vals.sort_unstable();
                let mid = r_vals.len() / 2;
                out.data[j * nx + i] = [r_vals[mid], g_vals[mid], b_vals[mid]];
            }
        }
    }

    out
}

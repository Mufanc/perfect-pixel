use crate::{Image, RgbBuffer};
use rand::RngExt;

pub fn sample_majority<I: Image>(
    image: &I,
    x_coords: &[usize],
    y_coords: &[usize],
    max_samples: usize,
    iters: u32,
) -> RgbBuffer {
    let nx = x_coords.len().saturating_sub(1);
    let ny = y_coords.len().saturating_sub(1);
    let mut out = RgbBuffer::new(nx, ny);

    for j in 0..ny {
        let y0 = y_coords[j];
        let y1 = y_coords[j + 1];
        for i in 0..nx {
            let x0 = x_coords[i];
            let x1 = x_coords[i + 1];

            let mut pixels = Vec::new();
            for y in y0..y1 {
                for x in x0..x1 {
                    pixels.push(image.at(x, y));
                }
            }

            if pixels.is_empty() {
                continue;
            }

            let n = pixels.len();
            if n > max_samples {
                let mut rng = rand::rng();
                let mut sampled = Vec::with_capacity(max_samples);
                for _ in 0..max_samples {
                    sampled.push(pixels[rng.random_range(0..n)]);
                }
                pixels = sampled;
            }

            if pixels.len() < 2 {
                out.data[j * nx + i] = pixels[0];
                continue;
            }

            let mut c0 = pixels[0];
            let mut c1 = pixels[1];
            let mut m1 = vec![false; pixels.len()];

            for _ in 0..iters {
                let mut count0 = 0usize;
                let mut count1 = 0usize;
                let mut sum0 = [0.0f32; 3];
                let mut sum1 = [0.0f32; 3];

                for (idx, &p) in pixels.iter().enumerate() {
                    let d0 = dist_sq(p, c0);
                    let d1 = dist_sq(p, c1);
                    if d1 < d0 {
                        m1[idx] = true;
                        count1 += 1;
                        sum1[0] += p[0] as f32;
                        sum1[1] += p[1] as f32;
                        sum1[2] += p[2] as f32;
                    } else {
                        m1[idx] = false;
                        count0 += 1;
                        sum0[0] += p[0] as f32;
                        sum0[1] += p[1] as f32;
                        sum0[2] += p[2] as f32;
                    }
                }

                if count0 > 0 {
                    c0 = [
                        (sum0[0] / count0 as f32).round() as u8,
                        (sum0[1] / count0 as f32).round() as u8,
                        (sum0[2] / count0 as f32).round() as u8,
                    ];
                }
                if count1 > 0 {
                    c1 = [
                        (sum1[0] / count1 as f32).round() as u8,
                        (sum1[1] / count1 as f32).round() as u8,
                        (sum1[2] / count1 as f32).round() as u8,
                    ];
                }
            }

            let count1 = m1.iter().filter(|&&v| v).count();
            let count0 = m1.len() - count1;
            out.data[j * nx + i] = if count1 >= count0 { c1 } else { c0 };
        }
    }

    out
}

fn dist_sq(a: [u8; 3], b: [u8; 3]) -> f32 {
    let dr = a[0] as f32 - b[0] as f32;
    let dg = a[1] as f32 - b[1] as f32;
    let db = a[2] as f32 - b[2] as f32;
    dr * dr + dg * dg + db * db
}

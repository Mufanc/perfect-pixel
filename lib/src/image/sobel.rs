pub fn sobel_xy(gray: &[f32], width: usize, height: usize) -> (Vec<f32>, Vec<f32>) {
    let mut gx = vec![0.0f32; width * height];
    let mut gy = vec![0.0f32; width * height];

    let kx = [[-1.0f32, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
    let ky = [[-1.0f32, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];

    for y in 0..height {
        for x in 0..width {
            let mut sx = 0.0;
            let mut sy = 0.0;
            for dy in 0..3 {
                for dx in 0..3 {
                    let offset_y = dy as isize - 1;
                    let offset_x = dx as isize - 1;
                    let py = (y as isize + offset_y).clamp(0, height as isize - 1) as usize;
                    let px = (x as isize + offset_x).clamp(0, width as isize - 1) as usize;
                    let v = gray[py * width + px];
                    sx += v * kx[dy][dx];
                    sy += v * ky[dy][dx];
                }
            }
            gx[y * width + x] = sx;
            gy[y * width + x] = sy;
        }
    }

    (gx, gy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertical_edge() {
        let width = 5;
        let height = 5;
        let mut gray = vec![0.0f32; width * height];
        for y in 0..height {
            for x in 0..width {
                gray[y * width + x] = if x >= 2 { 255.0 } else { 0.0 };
            }
        }
        let (gx, _gy) = sobel_xy(&gray, width, height);
        let center = gx[2 * width + 2];
        assert!(
            center.abs() > 100.0,
            "expected strong vertical edge at center"
        );
    }
}

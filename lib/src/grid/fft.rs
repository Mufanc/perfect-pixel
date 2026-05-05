use rustfft::{FftPlanner, num_complex::Complex};

pub fn estimate_grid_fft(
    gray: &[f32],
    width: usize,
    height: usize,
    peak_width: u32,
) -> Option<(usize, usize)> {
    let mag = compute_fft_magnitude(gray, width, height);

    let band_row = width / 2;
    let band_col = height / 2;

    let mut row_sum = vec![0.0f32; height];
    for y in 0..height {
        let start_x = width.saturating_sub(band_row) / 2;
        let end_x = (width / 2 + band_row).min(width);
        for x in start_x..end_x {
            row_sum[y] += mag[y * width + x];
        }
    }

    let mut col_sum = vec![0.0f32; width];
    for x in 0..width {
        let start_y = height.saturating_sub(band_col) / 2;
        let end_y = (height / 2 + band_col).min(height);
        for y in start_y..end_y {
            col_sum[x] += mag[y * width + x];
        }
    }

    let row_sum = crate::image::normalize_minmax(&row_sum, 0.0, 1.0);
    let col_sum = crate::image::normalize_minmax(&col_sum, 0.0, 1.0);

    let row_sum = smooth_1d(&row_sum, 17);
    let col_sum = smooth_1d(&col_sum, 17);

    let scale_row = detect_peak(&row_sum, peak_width)?;
    let scale_col = detect_peak(&col_sum, peak_width)?;

    if scale_col <= 0.0 {
        return None;
    }

    Some((scale_col.round() as usize, scale_row.round() as usize))
}

fn compute_fft_magnitude(gray: &[f32], width: usize, height: usize) -> Vec<f32> {
    let mut planner = FftPlanner::new();
    let fft_row = planner.plan_fft_forward(width);
    let fft_col = planner.plan_fft_forward(height);

    let mut buf: Vec<Complex<f32>> = gray.iter().map(|&v| Complex::new(v, 0.0)).collect();

    for row in 0..height {
        let start = row * width;
        fft_row.process(&mut buf[start..start + width]);
    }

    let mut transposed = vec![Complex::new(0.0f32, 0.0); width * height];
    for y in 0..height {
        for x in 0..width {
            transposed[x * height + y] = buf[y * width + x];
        }
    }

    for col in 0..width {
        let start = col * height;
        fft_col.process(&mut transposed[start..start + height]);
    }

    let mut out = vec![0.0f32; width * height];
    for y in 0..height {
        for x in 0..width {
            let c = transposed[x * height + y];
            out[y * width + x] = c.norm();
        }
    }

    fftshift(&mut out, width, height);

    for v in &mut out {
        *v = 1.0 - (1.0 + *v).ln();
    }

    crate::image::normalize_minmax(&out, 0.0, 1.0)
}

fn fftshift(buf: &mut [f32], width: usize, height: usize) {
    let mut tmp = vec![0.0f32; width * height];
    let cy = height / 2;
    let cx = width / 2;
    for y in 0..height {
        for x in 0..width {
            let ny = (y + cy) % height;
            let nx = (x + cx) % width;
            tmp[ny * width + nx] = buf[y * width + x];
        }
    }
    buf.copy_from_slice(&tmp);
}

fn smooth_1d(v: &[f32], k: usize) -> Vec<f32> {
    let mut k = k;
    if k < 3 {
        return v.to_vec();
    }
    if k.is_multiple_of(2) {
        k += 1;
    }
    let sigma = k as f32 / 6.0;
    let half = k / 2;
    let mut ker = Vec::with_capacity(k);
    for i in 0..k {
        let x = i as f32 - half as f32;
        ker.push((-(x * x) / (2.0 * sigma * sigma)).exp());
    }
    let sum: f32 = ker.iter().sum();
    for v in &mut ker {
        *v /= sum + 1e-8;
    }

    let mut out = vec![0.0f32; v.len()];
    for (i, o) in out.iter_mut().enumerate() {
        let mut s = 0.0;
        for (j, &kval) in ker.iter().enumerate().take(k) {
            let idx = (i + j).saturating_sub(half).min(v.len() - 1);
            s += v[idx] * kval;
        }
        *o = s;
    }
    out
}

fn detect_peak(proj: &[f32], peak_width: u32) -> Option<f32> {
    let center = proj.len() / 2;
    let mx = proj.iter().copied().fold(0.0f32, f32::max);
    if mx < 1e-6 {
        return None;
    }
    let thr = mx * 0.35;
    let peak_width = peak_width as usize;
    let min_dist = 6usize;

    let mut candidates = Vec::new();
    for i in 1..proj.len() - 1 {
        let mut is_peak = true;
        for j in 1..peak_width {
            if i < j || i + j >= proj.len() {
                continue;
            }
            if proj[i - j + 1] < proj[i - j] || proj[i + j - 1] < proj[i + j] {
                is_peak = false;
                break;
            }
        }
        if is_peak && proj[i] >= thr {
            let mut left_climb = 0.0f32;
            for k in (1..=i).rev() {
                if proj[k] > proj[k - 1] {
                    left_climb = (proj[i] - proj[k - 1]).abs();
                } else {
                    break;
                }
            }
            let mut right_fall = 0.0f32;
            for k in i..proj.len() - 1 {
                if proj[k] > proj[k + 1] {
                    right_fall = (proj[i] - proj[k + 1]).abs();
                } else {
                    break;
                }
            }
            candidates.push((i, left_climb.max(right_fall)));
        }
    }

    let left: Vec<_> = candidates
        .iter()
        .filter(|(i, _)| *i < center - min_dist && *i > center / 4)
        .copied()
        .collect();
    let right: Vec<_> = candidates
        .iter()
        .filter(|(i, _)| *i > center + min_dist && *i < center * 7 / 4)
        .copied()
        .collect();

    if left.is_empty() || right.is_empty() {
        return None;
    }

    let peak_left = left
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap()
        .0;
    let peak_right = right
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .unwrap()
        .0;

    Some((peak_right.abs_diff(peak_left) as f32) / 2.0)
}

use crate::image::sobel::sobel_xy;

pub fn estimate_grid_gradient(gray: &[f32], width: usize, height: usize) -> Option<(usize, usize)> {
    let (gx, gy) = sobel_xy(gray, width, height);

    let grad_x_sum: Vec<f32> = (0..width)
        .map(|x| (0..height).map(|y| gx[y * width + x].abs()).sum())
        .collect();
    let grad_y_sum: Vec<f32> = (0..height)
        .map(|y| (0..width).map(|x| gy[y * width + x].abs()).sum())
        .collect();

    let thr_x = grad_x_sum.iter().copied().fold(0.0f32, f32::max) * 0.2;
    let thr_y = grad_y_sum.iter().copied().fold(0.0f32, f32::max) * 0.2;

    let mut peak_x = Vec::new();
    let mut peak_y = Vec::new();

    let min_interval = 4;
    for i in 1..grad_x_sum.len() - 1 {
        if grad_x_sum[i] > grad_x_sum[i - 1]
            && grad_x_sum[i] > grad_x_sum[i + 1]
            && grad_x_sum[i] >= thr_x
        {
            if peak_x.is_empty() || i - peak_x.last().unwrap() >= min_interval {
                peak_x.push(i);
            }
        }
    }

    for i in 1..grad_y_sum.len() - 1 {
        if grad_y_sum[i] > grad_y_sum[i - 1]
            && grad_y_sum[i] > grad_y_sum[i + 1]
            && grad_y_sum[i] >= thr_y
        {
            if peak_y.is_empty() || i - peak_y.last().unwrap() >= min_interval {
                peak_y.push(i);
            }
        }
    }

    if peak_x.len() < 4 || peak_y.len() < 4 {
        return None;
    }

    let mut intervals_x = Vec::new();
    for i in 1..peak_x.len() {
        intervals_x.push(peak_x[i] - peak_x[i - 1]);
    }
    let mut intervals_y = Vec::new();
    for i in 1..peak_y.len() {
        intervals_y.push(peak_y[i] - peak_y[i - 1]);
    }

    intervals_x.sort_unstable();
    intervals_y.sort_unstable();

    let median_x = intervals_x[intervals_x.len() / 2] as f32;
    let median_y = intervals_y[intervals_y.len() / 2] as f32;

    let scale_x = width as f32 / median_x;
    let scale_y = height as f32 / median_y;

    Some((scale_x.round() as usize, scale_y.round() as usize))
}

use crate::image::sobel::sobel_xy;

pub mod fft;
pub mod gradient;
pub mod refine;

pub fn detect_grid_scale(
    gray: &[f32],
    width: usize,
    height: usize,
    peak_width: u32,
    min_size: f32,
) -> Option<(usize, usize)> {
    let (grid_w, grid_h) = match fft::estimate_grid_fft(gray, width, height, peak_width) {
        Some((gw, gh)) => {
            let pixel_size_x = width as f32 / gw as f32;
            let pixel_size_y = height as f32 / gh as f32;
            let max_pixel_size = 20.0;
            let max_ratio = 1.5;

            if pixel_size_x < min_size
                || pixel_size_y < min_size
                || pixel_size_x > max_pixel_size
                || pixel_size_y > max_pixel_size
                || (pixel_size_x / pixel_size_y) > max_ratio
                || (pixel_size_y / pixel_size_x) > max_ratio
            {
                gradient::estimate_grid_gradient(gray, width, height)?
            } else {
                (gw, gh)
            }
        }
        None => gradient::estimate_grid_gradient(gray, width, height)?,
    };

    // Match Python: always unify pixel size and recompute grid
    let pixel_size_x = width as f32 / grid_w as f32;
    let pixel_size_y = height as f32 / grid_h as f32;
    let max_ratio = 1.5f32;
    let pixel_size =
        if (pixel_size_x / pixel_size_y) > max_ratio || (pixel_size_y / pixel_size_x) > max_ratio {
            pixel_size_x.min(pixel_size_y)
        } else {
            (pixel_size_x + pixel_size_y) / 2.0
        };

    let grid_w = (width as f32 / pixel_size).round() as usize;
    let grid_h = (height as f32 / pixel_size).round() as usize;

    Some((grid_w, grid_h))
}

pub fn refine_grids<I: crate::Image>(
    image: &I,
    grid_x: usize,
    grid_y: usize,
    refine_intensity: f32,
) -> (Vec<usize>, Vec<usize>) {
    let (w, h) = image.size();
    let cell_w = w as f32 / grid_x as f32;
    let cell_h = h as f32 / grid_y as f32;

    let gray = crate::image::rgb_to_gray(image);
    let (gx, gy) = sobel_xy(&gray, w, h);

    let grad_x_sum: Vec<f32> = (0..w)
        .map(|x| (0..h).map(|y| gx[y * w + x].abs()).sum())
        .collect();
    let grad_y_sum: Vec<f32> = (0..h)
        .map(|y| (0..w).map(|x| gy[y * w + x].abs()).sum())
        .collect();

    let mut x_coords = Vec::new();
    let mut y_coords = Vec::new();

    // Right side (positive direction)
    let mut xf = refine::find_best_grid(w as f32 / 2.0, cell_w, cell_w, &grad_x_sum) as f32;
    while xf < w as f32 + cell_w / 2.0 {
        let new_x = refine::find_best_grid(
            xf,
            cell_w * refine_intensity,
            cell_w * refine_intensity,
            &grad_x_sum,
        );
        x_coords.push(new_x);
        xf = new_x as f32 + cell_w;
    }

    // Left side (negative direction)
    xf = refine::find_best_grid(w as f32 / 2.0, cell_w, cell_w, &grad_x_sum) as f32 - cell_w;
    while xf > -cell_w / 2.0 {
        let new_x = refine::find_best_grid(
            xf,
            cell_w * refine_intensity,
            cell_w * refine_intensity,
            &grad_x_sum,
        );
        x_coords.push(new_x);
        xf = new_x as f32 - cell_w;
    }

    // Right side (positive direction) for y
    let mut yf = refine::find_best_grid(h as f32 / 2.0, cell_h, cell_h, &grad_y_sum) as f32;
    while yf < h as f32 + cell_h / 2.0 {
        let new_y = refine::find_best_grid(
            yf,
            cell_h * refine_intensity,
            cell_h * refine_intensity,
            &grad_y_sum,
        );
        y_coords.push(new_y);
        yf = new_y as f32 + cell_h;
    }

    // Left side (negative direction) for y
    yf = refine::find_best_grid(h as f32 / 2.0, cell_h, cell_h, &grad_y_sum) as f32 - cell_h;
    while yf > -cell_h / 2.0 {
        let new_y = refine::find_best_grid(
            yf,
            cell_h * refine_intensity,
            cell_h * refine_intensity,
            &grad_y_sum,
        );
        y_coords.push(new_y);
        yf = new_y as f32 - cell_h;
    }

    x_coords.sort();
    y_coords.sort();
    (x_coords, y_coords)
}

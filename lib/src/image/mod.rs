use crate::Image;

pub fn rgb_to_gray<I: Image>(img: &I) -> Vec<f32> {
    let (w, h) = img.size();
    let mut gray = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = img.at(x, y);
            let v = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
            gray.push(v);
        }
    }
    gray
}

pub fn normalize_minmax(v: &[f32], a: f32, b: f32) -> Vec<f32> {
    let mn = v.iter().copied().fold(f32::INFINITY, f32::min);
    let mx = v.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if mx - mn < 1e-8 {
        return vec![a; v.len()];
    }
    v.iter()
        .map(|&x| a + (b - a) * (x - mn) / (mx - mn))
        .collect()
}

pub mod sobel;

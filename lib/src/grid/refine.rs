pub fn find_best_grid(origin: f32, range_min: f32, range_max: f32, grad_mag: &[f32]) -> usize {
    // Match Python: round(origin) for fallback, but round(origin + i) for each candidate
    let best = py_round(origin);
    let mut peaks = Vec::new();
    let mx = grad_mag.iter().copied().fold(0.0f32, f32::max);
    if mx < 1e-6 {
        return best.max(0) as usize;
    }
    let rel_thr = mx * 0.0;

    let rmin = py_round(range_min);
    let rmax = py_round(range_max);

    for i in -rmin..=rmax {
        let candidate = py_round(origin + i as f32);
        if candidate <= 0 || candidate >= grad_mag.len() as isize - 1 {
            continue;
        }
        let c = candidate as usize;
        if grad_mag[c] > grad_mag[c - 1] && grad_mag[c] > grad_mag[c + 1] && grad_mag[c] >= rel_thr
        {
            peaks.push((grad_mag[c], c));
        }
    }

    if peaks.is_empty() {
        return best.max(0) as usize;
    }

    peaks.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    peaks[0].1
}

// Python 3 style round: banker's rounding (ties to even)
fn py_round(x: f32) -> isize {
    let floor = x.floor();
    let ceil = x.ceil();
    let frac = x - floor;

    if frac < 0.5 {
        floor as isize
    } else if frac > 0.5 {
        ceil as isize
    } else {
        // tie: round to even
        let f = floor as isize;
        if f % 2 == 0 { f } else { ceil as isize }
    }
}

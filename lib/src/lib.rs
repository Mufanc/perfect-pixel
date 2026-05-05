use thiserror::Error;

pub mod grid;
pub mod image;
pub mod sampling;

#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to detect grid size")]
    GridDetectionFailed,
    #[error("invalid image dimensions: {0}x{1}")]
    InvalidDimensions(usize, usize),
}

pub trait Image {
    fn size(&self) -> (usize, usize);
    fn at(&self, x: usize, y: usize) -> [u8; 3];
}

pub struct RgbBuffer {
    width: usize,
    height: usize,
    data: Vec<[u8; 3]>,
}

impl RgbBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![[0, 0, 0]; width * height],
        }
    }

    pub fn data(&self) -> &[[u8; 3]] {
        &self.data
    }

    pub fn into_data(self) -> Vec<[u8; 3]> {
        self.data
    }
}

impl Image for RgbBuffer {
    fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.data[y * self.width + x]
    }
}

pub enum SampleMethod {
    Center,
    Median,
    Majority { max_samples: usize, iters: u32 },
}

pub struct Options {
    pub sample_method: SampleMethod,
    pub grid_size: Option<(u32, u32)>,
    pub min_size: f32,
    pub peak_width: u32,
    pub refine_intensity: f32,
    pub fix_square: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            sample_method: SampleMethod::Center,
            grid_size: None,
            min_size: 4.0,
            peak_width: 6,
            refine_intensity: 0.25,
            fix_square: true,
        }
    }
}

pub fn fix_image<I: Image>(input: &I, options: &Options) -> Result<RgbBuffer, Error> {
    let (w, h) = input.size();
    if w == 0 || h == 0 {
        return Err(Error::InvalidDimensions(w, h));
    }

    let (grid_w, grid_h) = match options.grid_size {
        Some((gw, gh)) => (gw as usize, gh as usize),
        None => {
            let gray = image::rgb_to_gray(input);
            grid::detect_grid_scale(&gray, w, h, options.peak_width, options.min_size)
                .ok_or(Error::GridDetectionFailed)?
        }
    };

    let (x_coords, y_coords) = grid::refine_grids(input, grid_w, grid_h, options.refine_intensity);

    let refined_w = x_coords.len().saturating_sub(1);
    let refined_h = y_coords.len().saturating_sub(1);

    let mut output = match options.sample_method {
        SampleMethod::Center => sampling::sample_center(input, &x_coords, &y_coords),
        SampleMethod::Median => sampling::sample_median(input, &x_coords, &y_coords),
        SampleMethod::Majority { max_samples, iters } => {
            sampling::sample_majority(input, &x_coords, &y_coords, max_samples, iters)
        }
    };

    if options.fix_square && refined_w.abs_diff(refined_h) == 1 {
        let (ow, oh) = output.size();
        if ow > oh {
            if ow % 2 == 1 {
                output = remove_column(output);
            } else {
                output = duplicate_first_row(output);
            }
        } else {
            if oh % 2 == 1 {
                output = remove_row(output);
            } else {
                output = duplicate_first_col(output);
            }
        }
    }

    Ok(output)
}

fn remove_column(buf: RgbBuffer) -> RgbBuffer {
    let (w, h) = buf.size();
    if w <= 1 {
        return buf;
    }
    let mut new = RgbBuffer::new(w - 1, h);
    for y in 0..h {
        for x in 0..w - 1 {
            new.data[y * (w - 1) + x] = buf.at(x, y);
        }
    }
    new
}

fn remove_row(buf: RgbBuffer) -> RgbBuffer {
    let (w, h) = buf.size();
    if h <= 1 {
        return buf;
    }
    let mut new = RgbBuffer::new(w, h - 1);
    for y in 0..h - 1 {
        for x in 0..w {
            new.data[y * w + x] = buf.at(x, y);
        }
    }
    new
}

fn duplicate_first_row(buf: RgbBuffer) -> RgbBuffer {
    let (w, h) = buf.size();
    let mut new = RgbBuffer::new(w, h + 1);
    for x in 0..w {
        new.data[x] = buf.at(x, 0);
    }
    for y in 0..h {
        for x in 0..w {
            new.data[(y + 1) * w + x] = buf.at(x, y);
        }
    }
    new
}

fn duplicate_first_col(buf: RgbBuffer) -> RgbBuffer {
    let (w, h) = buf.size();
    let mut new = RgbBuffer::new(w + 1, h);
    for y in 0..h {
        new.data[y * (w + 1)] = buf.at(0, y);
        for x in 0..w {
            new.data[y * (w + 1) + x + 1] = buf.at(x, y);
        }
    }
    new
}

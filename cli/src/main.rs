use anyhow::{Context, Result};
use clap::Parser;
use image::{ImageReader, RgbImage};
use perfect_pixel::{Image, Options, SampleMethod, fix_image};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "ppcli")]
#[command(about = "Perfect Pixel — auto-detect and refine pixel art")]
struct Cli {
    input: PathBuf,
    output: PathBuf,

    #[arg(short, long, default_value = "center", value_parser = ["center", "median", "majority"])]
    method: String,

    #[arg(short, long, value_name = "WxH")]
    grid_size: Option<String>,

    #[arg(long, default_value_t = 4.0)]
    min_size: f32,

    #[arg(long, default_value_t = 6)]
    peak_width: u32,

    #[arg(short, long, default_value_t = 0.25)]
    refine_intensity: f32,

    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    fix_square: bool,

    #[arg(long, default_value_t = 128)]
    majority_samples: usize,

    #[arg(long, default_value_t = 6)]
    majority_iters: u32,
}

struct WrappedRgbImage(RgbImage);

impl Image for WrappedRgbImage {
    fn size(&self) -> (usize, usize) {
        (self.0.width() as usize, self.0.height() as usize)
    }

    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let pixel = self.0.get_pixel(x as u32, y as u32);
        [pixel[0], pixel[1], pixel[2]]
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let img = ImageReader::open(&cli.input)
        .with_context(|| format!("failed to open {}", cli.input.display()))?
        .decode()
        .with_context(|| format!("failed to decode {}", cli.input.display()))?
        .to_rgb8();

    let grid_size = cli.grid_size.map(|s| {
        let parts: Vec<&str> = s.split('x').collect();
        let w = parts[0].parse::<u32>().expect("invalid grid width");
        let h = parts[1].parse::<u32>().expect("invalid grid height");
        (w, h)
    });

    let sample_method = match cli.method.as_str() {
        "median" => SampleMethod::Median,
        "majority" => SampleMethod::Majority {
            max_samples: cli.majority_samples,
            iters: cli.majority_iters,
        },
        _ => SampleMethod::Center,
    };

    let options = Options {
        sample_method,
        grid_size,
        min_size: cli.min_size,
        peak_width: cli.peak_width,
        refine_intensity: cli.refine_intensity,
        fix_square: cli.fix_square,
    };

    let wrapped = WrappedRgbImage(img);
    let result = fix_image(&wrapped, &options).context("image processing failed")?;

    let (w, h) = result.size();
    let mut output_img = RgbImage::new(w as u32, h as u32);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b] = result.at(x, y);
            output_img.put_pixel(x as u32, y as u32, image::Rgb([r, g, b]));
        }
    }

    output_img
        .save(&cli.output)
        .with_context(|| format!("failed to save {}", cli.output.display()))?;

    println!("Output saved: {} ({}x{})", cli.output.display(), w, h);

    Ok(())
}

use perfect_pixel::{Image, Options, SampleMethod, fix_image};

struct TestImage {
    width: usize,
    height: usize,
    data: Vec<[u8; 3]>,
}

impl Image for TestImage {
    fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        self.data[y * self.width + x]
    }
}

fn load_png(path: &str) -> TestImage {
    let file = std::fs::File::open(path).unwrap();
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let bytes = &buf[..info.buffer_size()];

    let width = info.width as usize;
    let height = info.height as usize;
    let mut data = Vec::with_capacity(width * height);

    match info.color_type {
        png::ColorType::Rgb => {
            for chunk in bytes.chunks_exact(3) {
                data.push([chunk[0], chunk[1], chunk[2]]);
            }
        }
        png::ColorType::Rgba => {
            for chunk in bytes.chunks_exact(4) {
                data.push([chunk[0], chunk[1], chunk[2]]);
            }
        }
        _ => panic!("unsupported color type"),
    }

    TestImage {
        width,
        height,
        data,
    }
}

#[test]
fn test_center_on_fixture_1() {
    let img = load_png("tests/fixtures/test-1.png");
    let opts = Options {
        sample_method: SampleMethod::Center,
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (64, 64), "test-1 center output size mismatch");
}

#[test]
fn test_median_on_fixture_1() {
    let img = load_png("tests/fixtures/test-1.png");
    let opts = Options {
        sample_method: SampleMethod::Median,
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (64, 64), "test-1 median output size mismatch");
}

#[test]
fn test_majority_on_fixture_1() {
    let img = load_png("tests/fixtures/test-1.png");
    let opts = Options {
        sample_method: SampleMethod::Majority {
            max_samples: 128,
            iters: 6,
        },
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (64, 64), "test-1 majority output size mismatch");
}

#[test]
fn test_center_on_fixture_2() {
    let img = load_png("tests/fixtures/test-2.png");
    let opts = Options {
        sample_method: SampleMethod::Center,
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (74, 74), "test-2 center output size mismatch");
}

#[test]
fn test_median_on_fixture_2() {
    let img = load_png("tests/fixtures/test-2.png");
    let opts = Options {
        sample_method: SampleMethod::Median,
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (74, 74), "test-2 median output size mismatch");
}

#[test]
fn test_majority_on_fixture_2() {
    let img = load_png("tests/fixtures/test-2.png");
    let opts = Options {
        sample_method: SampleMethod::Majority {
            max_samples: 128,
            iters: 6,
        },
        ..Default::default()
    };
    let result = fix_image(&img, &opts).unwrap();
    let (w, h) = result.size();
    assert_eq!((w, h), (74, 74), "test-2 majority output size mismatch");
}

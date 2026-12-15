//! Pixel comparison for committed UI reference images.
//!
//! `visual_regression` (run by CI) renders the gallery and key app screens,
//! writes every actual frame under `$AQUILUM_VISUAL_OUT/actual`, compares it
//! with the committed PNG in `native/testdata/visual`, and writes a red/grey
//! diff image under `$AQUILUM_VISUAL_OUT/diff` for every changed frame.
//! Set `AQUILUM_VISUAL_UPDATE=1` to refresh the committed references.

use std::path::{Path, PathBuf};

use image::RgbaImage;

/// Same channel tolerance as the in-process render checks: tiny rounding
/// differences up to two levels are ignored, larger differences are failures.
const CHANNEL_TOLERANCE: u8 = 2;

pub(crate) struct VisualRegression {
    actual: PathBuf,
    diffs: PathBuf,
    references: PathBuf,
    report: PathBuf,
    update: bool,
    passed: usize,
    updated: usize,
    failures: Vec<String>,
}

impl VisualRegression {
    pub(crate) fn start() -> Self {
        let root = std::env::var_os("AQUILUM_VISUAL_OUT")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("milly-visual"));
        let references = std::env::var_os("AQUILUM_VISUAL_REFS")
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata").join("visual"));
        let update = std::env::var("AQUILUM_VISUAL_UPDATE").is_ok_and(|value| value == "1" || value.eq_ignore_ascii_case("true"));
        let actual = root.join("actual");
        let diffs = root.join("diff");
        std::fs::create_dir_all(&actual).expect("create visual actual directory");
        std::fs::create_dir_all(&diffs).expect("create visual diff directory");
        if update {
            std::fs::create_dir_all(&references).expect("create visual reference directory");
        }
        Self {
            actual,
            diffs,
            references,
            report: root.join("report.txt"),
            update,
            passed: 0,
            updated: 0,
            failures: Vec::new(),
        }
    }

    pub(crate) fn record(&mut self, name: &str, png: &[u8]) {
        let actual_path = self.actual.join(name);
        std::fs::write(&actual_path, png).unwrap_or_else(|error| panic!("write {}: {error}", actual_path.display()));
        if self.update {
            let reference = self.references.join(name);
            std::fs::write(&reference, png).unwrap_or_else(|error| panic!("write {}: {error}", reference.display()));
            self.updated += 1;
            return;
        }
        let reference_path = self.references.join(name);
        let reference = match std::fs::read(&reference_path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.failures.push(format!("{name}: missing reference ({error})"));
                return;
            }
        };
        let actual = decode(png, name);
        let expected = decode(&reference, &reference_path.display().to_string());
        if actual.dimensions() != expected.dimensions() {
            self.failures.push(format!(
                "{name}: dimensions changed from {}x{} to {}x{}",
                expected.width(),
                expected.height(),
                actual.width(),
                actual.height()
            ));
            return;
        }
        let mut diff = RgbaImage::new(actual.width(), actual.height());
        let (mut changed, mut max_delta) = (0usize, 0u8);
        let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0u32, 0u32);
        for (x, y, pixel) in actual.enumerate_pixels() {
            let other = expected.get_pixel(x, y);
            let mut delta = 0u8;
            for channel in 0..3 {
                delta = delta.max(pixel[channel].abs_diff(other[channel]));
            }
            if delta > CHANNEL_TOLERANCE {
                changed += 1;
                max_delta = max_delta.max(delta);
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
                diff.put_pixel(x, y, image::Rgba([255, 0, 64, 255]));
            } else {
                let luma = (0.299 * f32::from(other[0]) + 0.587 * f32::from(other[1]) + 0.114 * f32::from(other[2])) as u8;
                let faded = 200 + luma / 6;
                diff.put_pixel(x, y, image::Rgba([faded, faded, faded, 255]));
            }
        }
        if changed == 0 {
            self.passed += 1;
            return;
        }
        let diff_path = self.diffs.join(name);
        diff.save(&diff_path).unwrap_or_else(|error| panic!("write {}: {error}", diff_path.display()));
        let total = actual.width() * actual.height();
        self.failures.push(format!(
            "{name}: {changed} of {total} pixels changed ({:.2}%), max channel delta {max_delta}, bbox {left},{top}..{right},{bottom}, diff diff/{name}",
            100.0 * changed as f64 / f64::from(total)
        ));
    }

    pub(crate) fn finish(self) {
        let mut lines = vec![
            if self.update {
                format!("Visual references updated: {} images written to {}", self.updated, self.references.display())
            } else {
                format!("Visual regression: {} passed, {} failed", self.passed, self.failures.len())
            },
        ];
        for failure in &self.failures {
            lines.push(failure.clone());
        }
        let report = lines.join("\n") + "\n";
        std::fs::write(&self.report, &report).unwrap_or_else(|error| panic!("write {}: {error}", self.report.display()));
        eprintln!("{report}");
        if !self.failures.is_empty() {
            panic!(
                "visual regression failed: {} frame(s) differ; report: {}, actual: {}, diffs: {}",
                self.failures.len(),
                self.report.display(),
                self.actual.display(),
                self.diffs.display()
            );
        }
    }
}

fn decode(bytes: &[u8], source: &str) -> RgbaImage {
    image::load_from_memory(bytes).unwrap_or_else(|error| panic!("decode {source}: {error}")).to_rgba8()
}

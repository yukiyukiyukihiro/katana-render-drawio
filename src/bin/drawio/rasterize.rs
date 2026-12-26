use anyhow::{Context, Result};
use katana_svg_engine::markdown::svg_rasterize::{RasterizedSvg, SvgRasterizeOps};
use katana_svg_engine::tiny_skia::{IntSize, Pixmap};
use std::path::{Path, PathBuf};

pub(crate) struct Rasterizer;

impl Rasterizer {
    pub(crate) fn rasterize(input: &Path, output: &Path) -> Result<()> {
        if input.is_dir() {
            return Self::rasterize_directory(input, output);
        }
        Self::rasterize_file(input, output)
    }

    fn rasterize_directory(input: &Path, output: &Path) -> Result<()> {
        let inputs = Self::svg_files(input)?;
        anyhow::ensure!(
            !inputs.is_empty(),
            "no regular SVG files in {}",
            input.display()
        );
        std::fs::create_dir_all(output)
            .with_context(|| format!("failed to create PNG directory {}", output.display()))?;
        Self::ensure_empty_png_directory(output)?;
        for input_path in inputs {
            let file_name = input_path
                .file_name()
                .context("SVG input has no file name")?;
            let output_path = output.join(file_name).with_extension("png");
            Self::rasterize_file(&input_path, &output_path)?;
        }
        Ok(())
    }

    fn svg_files(input: &Path) -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(input)
            .with_context(|| format!("failed to read SVG directory {}", input.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_file() && path.extension().is_some_and(|ext| ext == "svg") {
                paths.push(path);
            }
        }
        paths.sort();
        Ok(paths)
    }

    fn ensure_empty_png_directory(output: &Path) -> Result<()> {
        let existing = std::fs::read_dir(output)?.next().transpose()?;
        anyhow::ensure!(
            existing.is_none(),
            "PNG output directory is not empty: {}",
            output.display()
        );
        Ok(())
    }

    fn rasterize_file(input: &Path, output: &Path) -> Result<()> {
        let svg = std::fs::read_to_string(input)
            .with_context(|| format!("failed to read SVG {}", input.display()))?;
        let raster = SvgRasterizeOps::rasterize_svg(&svg, 1.0).map_err(|error| {
            anyhow::anyhow!("failed to rasterize SVG {}: {error}", input.display())
        })?;
        let png = Self::encode_raster_png(raster)?;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)
            .with_context(|| format!("failed to create PNG {}", output.display()))?;
        Self::write_png_bytes(&mut file, output, &png)
    }

    pub(crate) fn encode_raster_png(raster: RasterizedSvg) -> Result<Vec<u8>> {
        let size =
            IntSize::from_wh(raster.width, raster.height).context("invalid raster dimensions")?;
        /* WHY: SVG rasterization returns premultiplied RGBA while PNG stores straight alpha. */
        let pixmap = Pixmap::from_vec(raster.rgba, size).context("invalid raster pixel buffer")?;
        Ok(pixmap.encode_png()?)
    }

    pub(crate) fn write_png_bytes(
        file: &mut std::fs::File,
        output: &Path,
        png: &[u8],
    ) -> Result<()> {
        std::io::Write::write_all(file, png)
            .with_context(|| format!("failed to write PNG {}", output.display()))
    }
}

#[cfg(test)]
#[path = "rasterize_tests.rs"]
mod tests;

extern crate katana_render_drawio as katana_render_runtime;

use katana_render_runtime::markdown::color_preset::DiagramColorPreset;
use katana_render_runtime::markdown::drawio_renderer::{DRAWIO_JS_CHECKSUM, DrawioRendererOps};
use katana_render_runtime::markdown::svg_rasterize::{RasterizedSvg, SvgRasterizeOps};
use katana_render_runtime::markdown::{DiagramBlock, DiagramKind, DiagramResult};
use std::path::{Path, PathBuf};
#[path = "support/katana_transfer.rs"]
mod katana_transfer;
use katana_transfer::{TestResult, TransferFixture};
#[path = "support/katana_env_override.rs"]
mod katana_env_override;
use katana_env_override::EnvOverride;
#[path = "support/drawio_fixture.rs"]
mod drawio_fixture;
use drawio_fixture::SIMPLE_DRAWIO_XML;
use sha2::{Digest, Sha256};
use std::thread;

#[test]
fn returns_not_installed_without_drawio_js() -> TestResult<()> {
    let missing_path = TransferFixture::missing_runtime_path("drawio");

    let result = DrawioRendererOps::render_drawio_with_runtime_path(
        &drawio_block(SIMPLE_DRAWIO_XML),
        &missing_path,
        DiagramColorPreset::current(),
    );

    match result {
        DiagramResult::NotInstalled {
            kind, install_path, ..
        } => {
            assert_eq!(kind, "Draw.io");
            assert_eq!(install_path, missing_path);
        }
        other => {
            return Err(TransferFixture::test_error(format!(
                "Expected Draw.io NotInstalled, got {other:?}"
            )));
        }
    }
    Ok(())
}

#[test]
fn resolve_drawio_js_prefers_env_var() -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let custom_path = PathBuf::from("/custom/drawio.min.js");
    let _env = EnvOverride::set("DRAWIO_JS", &custom_path);

    let path = DrawioRendererOps::resolve_drawio_js().map_err(std::io::Error::other)?;

    assert_eq!(path, custom_path);
    Ok(())
}

#[test]
fn invalid_drawio_javascript_does_not_fallback_to_native_svg() -> TestResult<()> {
    let invalid_runtime = InvalidRuntimeFile::create()?;

    let result = DrawioRendererOps::render_drawio_with_runtime_path(
        &drawio_block(SIMPLE_DRAWIO_XML),
        invalid_runtime.path(),
        DiagramColorPreset::current(),
    );

    assert!(matches!(result, DiagramResult::Err { .. }));
    Ok(())
}

#[test]
fn packaged_drawio_runtime_renders_svg() -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let drawio_js = DrawioRendererOps::find_drawio_js()
        .map_err(std::io::Error::other)?
        .ok_or_else(|| TransferFixture::test_error("Packaged Draw.io runtime is unavailable"))?;
    let runtime_bytes = std::fs::read(&drawio_js)?;
    let runtime_checksum = Sha256::digest(&runtime_bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    assert_eq!(runtime_checksum, DRAWIO_JS_CHECKSUM);

    let result = DrawioRendererOps::render_drawio_with_runtime_path(
        &drawio_block(SIMPLE_DRAWIO_XML),
        &drawio_js,
        DiagramColorPreset::current(),
    );

    let DiagramResult::Ok(svg) = result else {
        return Err(TransferFixture::test_error(format!(
            "Expected Draw.io SVG, got {result:?}"
        )));
    };
    assert!(svg.contains("<svg"));
    assert!(svg.contains("Box A"));
    Ok(())
}

#[test]
fn concurrent_drawio_renders_without_drawio_js() -> TestResult<()> {
    let missing_path = TransferFixture::missing_runtime_path("drawio-concurrent");

    let handles = (0..3)
        .map(|index| {
            let runtime_path = missing_path.clone();
            thread::spawn(move || {
                let source = SIMPLE_DRAWIO_XML.replace("test", &format!("test-{index}"));
                let result = DrawioRendererOps::render_drawio_with_runtime_path(
                    &drawio_block(&source),
                    &runtime_path,
                    DiagramColorPreset::current(),
                );
                assert!(matches!(result, DiagramResult::NotInstalled { .. }));
            })
        })
        .collect::<Vec<_>>();

    for handle in handles {
        match handle.join() {
            Ok(()) => {}
            Err(_) => {
                return Err(TransferFixture::test_error(
                    "Draw.io render thread panicked",
                ));
            }
        }
    }
    Ok(())
}

fn drawio_block(source: &str) -> DiagramBlock {
    DiagramBlock {
        kind: DiagramKind::DrawIo,
        source: source.to_string(),
    }
}

#[path = "drawio_katana_transfer/fixture.rs"]
mod fixture;
use fixture::{
    InvalidRuntimeFile, assert_concrete_svg_paint, assert_connector_pixels, render_packaged_drawio,
};

#[path = "drawio_katana_transfer_render_tests.rs"]
mod render_tests;
#[path = "drawio_katana_transfer_resource_tests.rs"]
mod resource_tests;
#[path = "drawio_katana_transfer_rich_geometry_tests.rs"]
mod rich_geometry_tests;

#[path = "drawio_katana_transfer/visual_tests.rs"]
mod visual_tests;

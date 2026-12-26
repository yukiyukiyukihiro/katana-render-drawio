use super::{DiagramColorPreset, DrawioJsRuntimeOps};
use crate::markdown::runtime_resource_loader::{
    BundledResource, RuntimeResourceLoader as runtime_resource_loader,
};
use std::path::Path;

impl DrawioJsRuntimeOps {
    pub(in super::super) fn render(
        source: &str,
        drawio_js: &Path,
        preset: &DiagramColorPreset,
    ) -> Result<String, String> {
        Self::render_with_origin(source, drawio_js, preset, false)
    }

    pub(in super::super) fn render_with_origin(
        source: &str,
        drawio_js: &Path,
        preset: &DiagramColorPreset,
        bundled: bool,
    ) -> Result<String, String> {
        let bundle =
            runtime_resource_loader::read(drawio_js, bundled.then_some(BundledResource::Drawio))
                .map_err(|error| format!("Failed to read Draw.io JavaScript bundle: {error}"))?;
        Self::render_bundle(source, &bundle, preset)
    }
}

pub(super) fn read_drawio_bundle(drawio_js: &Path) -> Result<String, String> {
    runtime_resource_loader::read_file(drawio_js)
        .map_err(|error| format!("Failed to read Draw.io JavaScript bundle: {error}"))
}

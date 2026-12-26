use super::js_runtime_resources::{DrawioResource, DrawioResourceCatalog};
use super::js_runtime_scripts::DrawioRuntimeScripts;
use crate::markdown::color_preset::DiagramColorPreset;
use crate::markdown::diagram_js_runtime::DiagramV8Runtime;

#[path = "js_runtime_svg_response.rs"]
mod svg_response;
#[cfg(test)]
#[path = "js_runtime_test_loader.rs"]
mod test_loader;
#[cfg(test)]
use svg_response::ensure_svg;
use svg_response::rendered_svg;
#[cfg(test)]
use test_loader::read_drawio_bundle;

pub(super) struct DrawioJsRuntimeOps;

impl DrawioJsRuntimeOps {
    pub(super) fn render_bundle(
        source: &str,
        bundle: &str,
        preset: &DiagramColorPreset,
    ) -> Result<String, String> {
        let request = DrawioRenderRequest::new(source, preset)?;
        let request_json = request.to_json_value().to_string();
        let scripts = DrawioRuntimeScripts::build(bundle, &request_json);
        let svg = DiagramV8Runtime::render(&scripts)?;
        rendered_svg(svg)
    }
}

struct DrawioRenderRequest<'a> {
    source: &'a str,
    dark_mode: bool,
    background: &'a str,
    resources: Vec<DrawioResource>,
}

impl<'a> DrawioRenderRequest<'a> {
    fn new(source: &'a str, preset: &'a DiagramColorPreset) -> Result<Self, String> {
        Ok(Self {
            source,
            dark_mode: preset.dark_mode,
            background: preset.background.as_ref(),
            resources: DrawioResourceCatalog::builtin(source)?,
        })
    }

    fn to_json_value(&self) -> serde_json::Value {
        let resources = self.resources.iter().map(resource_json).collect::<Vec<_>>();
        serde_json::json!({
            "source": self.source,
            "dark_mode": self.dark_mode,
            "background": self.background,
            "resources": resources,
        })
    }
}

fn resource_json(resource: &DrawioResource) -> serde_json::Value {
    serde_json::json!({
        "path": resource.path,
        "mime_type": resource.mime_type,
        "content": resource.content,
        "encoding": resource.encoding.as_str(),
        "external": resource.external,
    })
}

#[cfg(test)]
#[path = "js_runtime_test_support.rs"]
mod test_support;

#[cfg(test)]
#[path = "js_runtime_stencil_test_support.rs"]
mod stencil_test_support;

#[cfg(test)]
#[path = "js_runtime_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "js_runtime_html_dom_tests.rs"]
mod html_dom_tests;

#[cfg(test)]
#[path = "js_runtime_shadow_tests.rs"]
mod shadow_tests;

#[cfg(test)]
#[path = "js_runtime_color_tests.rs"]
mod color_tests;

#[cfg(test)]
#[path = "js_runtime_shape_color_tests.rs"]
mod shape_color_tests;

#[cfg(test)]
#[path = "js_runtime_neutral_color_tests.rs"]
mod neutral_color_tests;

#[cfg(test)]
#[path = "js_runtime_path_color_tests.rs"]
mod path_color_tests;

#[cfg(test)]
#[path = "js_runtime_palette_color_tests.rs"]
mod palette_color_tests;

#[cfg(test)]
#[path = "js_runtime_floorplan_color_tests.rs"]
mod floorplan_color_tests;

#[cfg(test)]
#[path = "js_runtime_table_color_tests.rs"]
mod table_color_tests;

#[cfg(test)]
#[path = "js_runtime_page_bounds_tests.rs"]
mod page_bounds_tests;

#[cfg(test)]
#[path = "js_runtime_page_crop_test_support.rs"]
mod page_crop_test_support;

#[cfg(test)]
#[path = "js_runtime_page_crop_tests.rs"]
mod page_crop_tests;

#[cfg(test)]
#[path = "js_runtime_device_page_test_support.rs"]
mod device_page_test_support;

#[cfg(test)]
#[path = "js_runtime_device_page_crop_tests.rs"]
mod device_page_crop_tests;

#[cfg(test)]
#[path = "js_runtime_device_page_export_tests.rs"]
mod device_page_export_tests;

#[cfg(test)]
#[path = "js_runtime_page_layout_crop_tests.rs"]
mod page_layout_crop_tests;

#[cfg(test)]
#[path = "js_runtime_export_top_tests.rs"]
mod export_top_tests;

#[cfg(test)]
#[path = "js_runtime_label_crop_tests.rs"]
mod label_crop_tests;

#[cfg(test)]
#[path = "js_runtime_html_label_tests.rs"]
mod html_label_tests;

#[cfg(test)]
#[path = "js_runtime_html_label_content_tests.rs"]
mod html_label_content_tests;

#[cfg(test)]
#[path = "js_runtime_edge_label_tests.rs"]
mod edge_label_tests;

#[cfg(test)]
#[path = "js_runtime_geometry_tests.rs"]
mod geometry_tests;

#[cfg(test)]
#[path = "js_runtime_html_text_source_color_tests.rs"]
mod html_text_source_color_tests;

#[cfg(test)]
#[path = "js_runtime_html_text_explicit_color_tests.rs"]
mod html_text_explicit_color_tests;

#[cfg(test)]
#[path = "js_runtime_image_label_tests.rs"]
mod image_label_tests;

#[cfg(test)]
#[path = "js_runtime_plain_text_label_tests.rs"]
mod plain_text_label_tests;

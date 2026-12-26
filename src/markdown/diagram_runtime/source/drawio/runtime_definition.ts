import {
  RuntimeBundleDefinition,
  type RuntimeFragment,
  RuntimeFragmentFactory,
} from "katana-diagram-bridge-scripts/bundle/runtime_bundle";

const DRAWIO_JS_RUNTIME = "src/markdown/drawio_renderer/js_runtime";

export const DrawioRuntimeBundleDefinition = {
  create(dom: readonly RuntimeFragment[]): RuntimeBundleDefinition {
    return new RuntimeBundleDefinition(
      "drawio",
      "drawio-runtime.min.js",
      [...dom, ...drawioRuntimeFragments()],
      DRAWIO_RUNTIME_ENTRYPOINT,
    );
  },
};

function script(name: string): RuntimeFragment {
  const filename = `drawio_${name}.js`;
  return RuntimeFragmentFactory.verbatim(filename.replaceAll("_", "-"), `${DRAWIO_JS_RUNTIME}/${filename}`);
}

function drawioRuntimeFragments(): RuntimeFragment[] {
  return [
    script("globals"),
    script("dom_classes"),
    script("resources"),
    script("stencils"),
    script("xml_document"),
    script("mx_adapter"),
    RuntimeFragmentFactory.transformed(
      "drawio-runtime-adapter.js",
      `${DRAWIO_JS_RUNTIME}/drawio_runtime_adapter.js`,
      "drawio-runtime-adapter-without-installer",
    ),
    script("svg_source_crop"),
    script("svg_source_geometry"),
    script("svg_source_offsets"),
    script("svg_crop"),
    script("svg_crop_box"),
    script("svg_swimlane_crop"),
    script("svg_content_bounds"),
    script("svg_transform_bounds"),
    script("svg_crop_alignment"),
    script("svg_crop_export"),
    script("svg_source_styles"),
    script("svg_light_dark"),
    script("svg_paint"),
    script("svg_color_context"),
    script("svg_path_paint"),
    script("svg_azure_colors"),
    script("svg_stencil_placeholder_colors"),
    script("svg_colors"),
    script("svg_html_text_source_color"),
    script("svg_paint_resolution"),
    script("svg_theme_colors"),
    script("svg_gcp_colors"),
    script("svg_shape_colors"),
    script("svg_palette_rgb"),
    script("svg_palette_named"),
    script("svg_style_color_tables"),
    script("svg_style_color_parse"),
    script("svg_style_colors"),
    script("svg_shadow"),
    script("svg_source_labels"),
    script("svg_labels"),
    script("svg_rich_text_labels"),
    script("svg_label_clip"),
    script("svg_label_wrap"),
    script("svg_html_text_styles"),
    script("svg_html_text_position"),
    script("svg_html_text_box"),
    script("svg_html_text_theme"),
    script("svg_html_text_spacing"),
    script("svg_html_text_labels"),
    script("svg_html_text_native_labels"),
    script("svg_html_text_fallback"),
    script("svg_html_text_dom"),
    script("svg_html_tables"),
    script("svg_text_baseline"),
    script("svg_foreign_object"),
    script("svg_geometry"),
    script("svg_fonts"),
    script("svg_comment_artifacts"),
    script("svg_postprocess"),
    script("svg_page_crop_policy"),
    script("svg_label_overflow"),
    script("svg_canvas_alignment"),
    script("svg_text_overflow"),
    script("svg_page_background"),
    RuntimeFragmentFactory.transformed(
      "render-drawio.js",
      `${DRAWIO_JS_RUNTIME}/render_drawio.js`,
      "drawio-render-without-auto-call",
    ),
  ];
}

const DRAWIO_RUNTIME_ENTRYPOINT = `
globalThis["katanaRunDrawioRuntime"] = function katanaRunDrawioRuntime() {
  katanaInstallDrawioRuntimeAdapter();
  return katanaRenderDrawioSvg();
};
`;

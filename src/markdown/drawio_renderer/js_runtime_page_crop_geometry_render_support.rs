use super::*;

pub(in super::super) fn normal_crop_is_smaller_than_special(
    svg: &str,
    special_canvas: Option<SvgBox>,
) -> bool {
    let Some(canvas) = svg_canvas_box(svg) else {
        return false;
    };
    let Some(special_canvas) = special_canvas else {
        return false;
    };
    svg_canvas_contains_cells(svg, ["board", "column-a", "column-b", "column-c"])
        && canvas.width < special_canvas.width
        && canvas.height <= special_canvas.height
}

pub(in super::super) fn render_sketch_bundle_with_normal_crop_control(
    source: &str,
    bundle: &str,
    control_source: &str,
    control_bundle: &str,
    prefix: &str,
) -> (Result<String, String>, Result<String, String>) {
    let path = temp_runtime_path(&format!("{prefix}-rendered"));
    let control_path = temp_runtime_path(&format!("{prefix}-normal-control"));
    assert!(std::fs::write(&path, bundle).is_ok());
    assert!(std::fs::write(&control_path, control_bundle).is_ok());
    let preset = DiagramColorPreset::dark();
    let rendered = DrawioJsRuntimeOps::render(source, &path, preset);
    let control = DrawioJsRuntimeOps::render(control_source, &control_path, preset);
    (rendered, control)
}

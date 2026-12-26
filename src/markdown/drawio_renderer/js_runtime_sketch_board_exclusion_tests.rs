use super::*;

#[test]
fn fake_bundle_keeps_top_level_shape_outside_sketch_board_in_normal_crop() {
    let (rendered, control) = render_sketch_bundle_with_normal_crop_control(
        &top_level_outside_source(),
        &sketch_bundle_with_top_level_shape(),
        &sketch_normal_crop_source(),
        sketch_stack_layout_bundle(),
        "krr-drawio-sketch-top-level-shape-boundary-unit",
    );
    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            let Some(canvas) = svg_canvas_box(svg) else {
                return false;
            };
            let Some(control_canvas) = control.as_ref().ok().and_then(|svg| svg_canvas_box(svg))
            else {
                return false;
            };
            let Some(outside) = svg_cell_rect_box(svg, "outside") else {
                return false;
            };
            svg_canvas_contains_cells(
                svg,
                ["board", "column-a", "column-b", "column-c", "outside"],
            ) && canvas.contains(outside)
                && canvas.right() > control_canvas.right()
        }),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_keeps_second_sketch_board_in_normal_crop() {
    let (rendered, control) = render_sketch_bundle_with_normal_crop_control(
        &second_sketch_board_source(),
        &sketch_bundle_with_second_board(),
        &sketch_normal_crop_source(),
        sketch_stack_layout_bundle(),
        "krr-drawio-sketch-multiple-board-boundary-unit",
    );
    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            let Some(canvas) = svg_canvas_box(svg) else {
                return false;
            };
            let Some(control_canvas) = control.as_ref().ok().and_then(|svg| svg_canvas_box(svg))
            else {
                return false;
            };
            let Some(second_board) = svg_cell_rect_box(svg, "board-2") else {
                return false;
            };
            svg_canvas_contains_cells(
                svg,
                ["board", "column-a", "column-b", "column-c", "board-2"],
            ) && canvas.contains(second_board)
                && canvas.right() > control_canvas.right()
                && canvas.bottom() > control_canvas.bottom()
        }),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_keeps_non_stack_child_in_normal_crop() {
    let (rendered, control) = render_sketch_bundle_with_normal_crop_control(
        &non_stack_outside_child_source(),
        &sketch_bundle_with_outside_child(),
        &sketch_normal_crop_source(),
        sketch_stack_layout_bundle(),
        "krr-drawio-sketch-non-stack-child-boundary-unit",
    );
    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            let Some(canvas) = svg_canvas_box(svg) else {
                return false;
            };
            let Some(control_canvas) = control.as_ref().ok().and_then(|svg| svg_canvas_box(svg))
            else {
                return false;
            };
            let Some(outside_child) = svg_cell_rect_box(svg, "outside-child") else {
                return false;
            };
            svg_canvas_contains_cells(
                svg,
                ["board", "column-a", "column-b", "column-c", "outside-child"],
            ) && canvas.contains(outside_child)
                && canvas.right() > control_canvas.right()
                && canvas.bottom() > control_canvas.bottom()
        }),
        "{rendered:?}"
    );
}

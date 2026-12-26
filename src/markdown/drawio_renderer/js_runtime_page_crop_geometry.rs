use super::super::DrawioJsRuntimeOps;
use super::super::page_crop_test_support::temp_runtime_path;
use crate::markdown::color_preset::DiagramColorPreset;

const SKETCH_BOARD_WIDTH: i32 = 540;
const SKETCH_BOARD_HEIGHT: i32 = 440;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SvgBox {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

impl SvgBox {
    pub(super) fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x: f64::from(x),
            y: f64::from(y),
            width: f64::from(width),
            height: f64::from(height),
        }
    }

    pub(super) fn right(self) -> f64 {
        self.x + self.width
    }

    pub(super) fn bottom(self) -> f64 {
        self.y + self.height
    }

    pub(super) fn contains(self, other: Self) -> bool {
        self.x <= other.x
            && self.y <= other.y
            && self.right() >= other.right()
            && self.bottom() >= other.bottom()
    }
}

pub(super) fn svg_canvas_box(svg: &str) -> Option<SvgBox> {
    let root = svg.split_once("<svg")?.1.split_once('>')?.0;
    let values = svg_attribute(root, "viewBox")
        .split_whitespace()
        .map(parse_svg_number)
        .collect::<Option<Vec<_>>>()?;
    let [x, y, width, height] = values.as_slice() else {
        return None;
    };
    Some(SvgBox {
        x: *x,
        y: *y,
        width: *width,
        height: *height,
    })
}

pub(super) fn svg_canvas_contains_cells<const N: usize>(svg: &str, cell_ids: [&str; N]) -> bool {
    let Some(canvas) = svg_canvas_box(svg) else {
        return false;
    };
    cell_ids
        .into_iter()
        .all(|cell_id| svg_cell_rect_box(svg, cell_id).is_some_and(|box_| canvas.contains(box_)))
}

pub(super) fn svg_cell_rect_box(svg: &str, cell_id: &str) -> Option<SvgBox> {
    let cell_marker = format!(r#"<g data-cell-id="{cell_id}">"#);
    let group = svg.split_once(&cell_marker)?.1.split_once("</g>")?.0;
    let rect = group.split_once("<rect")?.1.split_once('>')?.0;
    let (translate_x, translate_y) = svg_group_translate(group);
    let x = parse_svg_number(svg_attribute(rect, "x"))?;
    let y = parse_svg_number(svg_attribute(rect, "y"))?;
    let width = parse_svg_number(svg_attribute(rect, "width"))?;
    let height = parse_svg_number(svg_attribute(rect, "height"))?;
    Some(SvgBox {
        x: x + translate_x,
        y: y + translate_y,
        width,
        height,
    })
}

pub(super) fn svg_cell_stroked_path_box(svg: &str, cell_id: &str) -> Option<SvgBox> {
    let cell_marker = format!(r#"<g data-cell-id="{cell_id}">"#);
    let group = svg.split_once(&cell_marker)?.1.split_once("</g>")?.0;
    let path = group
        .split("<path")
        .skip(1)
        .filter_map(|path| path.split_once('>').map(|(path, _)| path))
        .find(|path| !["", "none"].contains(&svg_attribute(path, "stroke")))?;
    let values = svg_attribute(path, "d")
        .split_whitespace()
        .collect::<Vec<_>>();
    let ["M", x, y, "H", right, "V", bottom, ..] = values.as_slice() else {
        return None;
    };
    let x = parse_svg_number(x)?;
    let y = parse_svg_number(y)?;
    Some(SvgBox {
        x,
        y,
        width: parse_svg_number(right)? - x,
        height: parse_svg_number(bottom)? - y,
    })
}

fn parse_svg_number(value: &str) -> Option<f64> {
    match value.parse() {
        Ok(number) => Some(number),
        Err(error) => {
            tracing::debug!(%error, "Draw.io SVG geometry contains an invalid number");
            None
        }
    }
}

pub(super) fn svg_group_translate(group: &str) -> (f64, f64) {
    let transform = svg_attribute(group, "transform");
    let Some(value) = transform
        .strip_prefix("translate(")
        .and_then(|value| value.strip_suffix(')'))
    else {
        return (0.0, 0.0);
    };
    let Some(values) = value
        .split([',', ' '])
        .filter(|value| !value.is_empty())
        .map(parse_svg_number)
        .collect::<Option<Vec<_>>>()
    else {
        return (0.0, 0.0);
    };
    let Some((x, y)) = values.first().zip(values.get(1)).map(|(x, y)| (*x, *y)) else {
        return (0.0, 0.0);
    };
    (x, y)
}

pub(super) fn svg_attribute<'a>(element: &'a str, name: &str) -> &'a str {
    let Some((_, value)) = element.split_once(&format!(r#"{name}=""#)) else {
        return "";
    };
    let Some((value, _)) = value.split_once('"') else {
        return "";
    };
    value
}

pub(super) fn sketch_stack_layout_crop_matches(
    svg: &str,
    width: i32,
    height: i32,
    origin: i32,
) -> bool {
    let Some(canvas) = svg_canvas_box(svg) else {
        return false;
    };
    let Some(board) = svg_cell_rect_box(svg, "board") else {
        return false;
    };
    canvas.width == f64::from(width)
        && canvas.height == f64::from(height)
        && board == SvgBox::new(1, 1, SKETCH_BOARD_WIDTH, SKETCH_BOARD_HEIGHT)
        && canvas.contains(board)
        && svg_canvas_contains_cells(svg, ["column-a", "column-b", "column-c"])
        && canvas.x <= f64::from(origin)
        && canvas.y <= f64::from(origin)
}

#[path = "js_runtime_page_crop_geometry_render_support.rs"]
mod render_support;
pub(super) use render_support::{
    normal_crop_is_smaller_than_special, render_sketch_bundle_with_normal_crop_control,
};

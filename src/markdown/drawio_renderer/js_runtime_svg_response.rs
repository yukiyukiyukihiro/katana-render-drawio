pub(super) fn ensure_svg(svg: &str) -> Result<(), String> {
    if svg.contains("<svg") && svg.contains("</svg>") {
        return Ok(());
    }
    Err("Draw.io JavaScript did not return SVG markup".to_string())
}

pub(super) fn rendered_svg(svg: String) -> Result<String, String> {
    match ensure_svg(&svg) {
        Ok(()) => Ok(svg),
        Err(error) => Err(error),
    }
}

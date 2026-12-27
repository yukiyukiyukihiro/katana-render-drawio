use super::*;

#[rstest::rstest]
#[case::light(DiagramColorPreset::light(), "#ffffff", [255, 255, 255])]
#[case::dark(DiagramColorPreset::dark(), "#121212", [18, 18, 18])]
fn packaged_drawio_adaptive_background_uses_official_paint(
    #[case] preset: &DiagramColorPreset,
    #[case] expected_fill: &str,
    #[case] expected_rgb: [u8; 3],
) -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let source = r##"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>
      <mxCell id="2" style="whiteSpace=wrap;html=1;" vertex="1" parent="1">
        <mxGeometry x="10" y="10" width="100" height="40" as="geometry"/>
      </mxCell></root></mxGraphModel>"##;
    let svg = render_packaged_drawio(source, preset)?;
    assert_concrete_svg_paint(&svg)?;
    let document = roxmltree::Document::parse(&svg)?;
    assert!(document.descendants().any(|element| {
        element.has_tag_name("rect") && element.attribute("fill") == Some(expected_fill)
    }));
    let image = SvgRasterizeOps::rasterize_svg(&svg, 1.0)?;
    let center = ((image.height / 2 * image.width + image.width / 2) * 4) as usize;
    assert_eq!(image.rgba[center..center + 3], expected_rgb);
    assert_eq!(image.rgba[center + 3], 255);
    Ok(())
}

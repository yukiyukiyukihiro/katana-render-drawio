use super::*;

#[rstest::rstest]
#[case::multiline_label(include_str!("../fixtures/drawio/official/templates/software/ldap_1.drawio"), 542, 357)]
#[case::edge_overflow(include_str!("../fixtures/drawio/official/templates/uml/activity_diagram_1.drawio"), 775, 1202)]
#[case::source_bottom_margin(include_str!("../fixtures/drawio/official/templates/business/sipoc_diagram.drawio"), 1044, 518)]
#[case::source_left_margin(include_str!("../fixtures/drawio/official/templates/uml/sequence_2.drawio"), 581, 402)]
#[case::equivalent_html_fallback(include_str!("../fixtures/drawio/official/templates/ibm-cloud/ibm_vpc_architecture.drawio"), 1022, 652)]
#[case::multiline_left_label(include_str!("../fixtures/drawio/official/examples/aws-saas-example.drawio"), 755, 691)]
fn packaged_drawio_preserves_official_export_bounds(
    #[case] source: &str,
    #[case] width: u32,
    #[case] height: u32,
) -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let svg = render_packaged_drawio(source, DiagramColorPreset::dark())?;
    let image = SvgRasterizeOps::rasterize_svg(&svg, 1.0)?;
    assert!(
        image.width.abs_diff(width) <= 1 && image.height.abs_diff(height) <= 1,
        "official dimensions {width}x{height}, actual {}x{}",
        image.width,
        image.height
    );
    Ok(())
}

#[test]
fn packaged_drawio_renders_er_cardinality_markers() -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let source = include_str!("../fixtures/drawio/official/templates/software/database_3.drawio");
    let svg = render_packaged_drawio(source, DiagramColorPreset::dark())?;
    let image = SvgRasterizeOps::rasterize_svg(&svg, 1.0)?;
    let header_offset = (10 * image.width as usize + 10) * 4;
    assert_eq!(
        &image.rgba[header_offset..header_offset + 4],
        &[41, 41, 41, 255]
    );
    assert_er_cardinality_paths(source, &svg)?;
    Ok(())
}

fn assert_er_cardinality_paths(source: &str, svg: &str) -> TestResult<()> {
    let document = roxmltree::Document::parse(svg)?;
    let source = roxmltree::Document::parse(source)?;
    let edge_ids = source
        .descendants()
        .filter(|node| {
            node.has_tag_name("mxCell")
                && node.attribute("style").is_some_and(|style| {
                    style.contains("startArrow=ERmandOne") && style.contains("endArrow=ERoneToMany")
                })
        })
        .filter_map(|node| node.attribute("id"))
        .collect::<Vec<_>>();
    assert_eq!(edge_ids.len(), 9);
    for id in edge_ids {
        let paths = document
            .descendants()
            .filter(|node| {
                node.has_tag_name("path")
                    && node
                        .ancestors()
                        .any(|group| group.attribute("data-cell-id") == Some(id))
            })
            .count();
        assert!(
            paths >= 3,
            "ER connector {id} has only {paths} painted paths"
        );
    }
    Ok(())
}

#[test]
fn packaged_drawio_step_analysis_keeps_default_nested_label_text_white() -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let source =
        include_str!("../fixtures/drawio/official/templates/business/step_analysis.drawio");
    let svg = render_packaged_drawio(source, DiagramColorPreset::dark())?;
    let document = roxmltree::Document::parse(&svg)?;
    // WHY: step_analysis の未指定ラベルは公式では白文字であり、adaptive色の解決結果を再変換しない。
    let body = document
        .descendants()
        .find(|element| {
            element.has_tag_name("text")
                && element
                    .text()
                    .is_some_and(|text| text.contains("Lorem ipsum dolor sit amet"))
                && element.ancestors().any(|ancestor| {
                    ancestor.attribute("data-katana-native-rich-label") == Some("true")
                })
        })
        .ok_or("native body text missing")?;
    assert_eq!(body.attribute("fill"), Some("#ffffff"));
    Ok(())
}

#[test]
fn packaged_drawio_keeps_scaled_page_first_paint_row() -> TestResult<()> {
    let _guard = TransferFixture::env_guard()?;
    let source =
        include_str!("../fixtures/drawio/official/templates/education/educational_11.drawio");
    let svg = render_packaged_drawio(source, DiagramColorPreset::dark())?;
    let image = SvgRasterizeOps::rasterize_svg(&svg, 1.0)?;
    let alpha_at = |x: usize, y: usize| image.rgba[(y * image.width as usize + x) * 4 + 3];
    assert_eq!(alpha_at(45, 152), 0);
    assert_eq!(alpha_at(45, 153), 255);
    Ok(())
}

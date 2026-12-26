use super::DrawioJsRuntimeOps;
use super::test_support::fake_color_bundle;
use crate::markdown::color_preset::DiagramColorPreset;

#[test]
fn fake_bundle_maps_explicit_white_text_to_official_dark_text() {
    let path = temp_runtime_path("kdr-drawio-color-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxGraphModel><root><mxCell id="cell" value="Label" style="text;html=1;fontColor=#FFFFFF;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #121212"))
    );
}

#[test]
fn fake_bundle_maps_dark_gray_text_to_official_dark_theme_text() {
    let path = temp_runtime_path("kdr-drawio-gray-text-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxGraphModel><root><mxCell id="cell" value="Label" style="text;html=1;fontColor=#333333;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #c1c1c1"))
    );
}

#[test]
fn duplicate_cell_ids_in_later_pages_do_not_override_first_page_colors() {
    let path = temp_runtime_path("kdr-drawio-page-local-color-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());
    let source = r##"<mxfile><diagram><mxGraphModel><root><mxCell id="cell" value="Label" style="text;html=1;fontColor=#7BAC36;" vertex="1"/></root></mxGraphModel></diagram><diagram><mxGraphModel><root><mxCell id="cell" value="Other" style="text;html=1;fontColor=#FFFFFF;" vertex="1"/></root></mxGraphModel></diagram></mxfile>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #507a14")),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_uses_drawio_adaptive_dark_color_for_source_text() {
    let path = temp_runtime_path("kdr-drawio-adaptive-source-text-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());

    let source = r##"<mxGraphModel><root><mxCell id="cell" value="Label" style="rounded=1;html=1;fontColor=#7BAC36;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #507a14")),
        "{rendered:?}"
    );
    assert!(
        !rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #ffffff"))
    );
}

#[test]
fn fake_bundle_uses_drawio_adaptive_dark_color_for_html_font_color() {
    let path = temp_runtime_path("kdr-drawio-adaptive-html-font-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());

    let source = r##"<mxGraphModel><root><mxCell id="cell" value="&lt;font color=&quot;#ffffff&quot;&gt;Label&lt;/font&gt;" style="rounded=1;html=1;fontColor=#7BAC36;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r##"font color="#121212" style="color: #ffffff""##)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_keeps_mapped_html_font_color_after_normalization() {
    let path = temp_runtime_path("kdr-drawio-html-font-map-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());

    let source = r##"<mxGraphModel><root><mxCell id="cell" value="&lt;font color=&quot;#78A65F&quot;&gt;Label&lt;/font&gt;" style="text;html=1;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r##"font color="#78a65f" style="color: #50783b""##)),
        "{rendered:?}"
    );
    assert!(
        !rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r##"font color="#78a65f" style="color: #ffffff""##)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_preserves_default_black_html_text_as_white() {
    let path = temp_runtime_path("kdr-drawio-default-html-font-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());

    let source = r##"<mxGraphModel><root><mxCell id="cell" value="Label" style="rounded=1;html=1;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #ffffff")),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_preserves_default_font_color_html_text_as_white() {
    let path = temp_runtime_path("kdr-drawio-default-font-color-unit");
    assert!(std::fs::write(&path, fake_source_text_bundle()).is_ok());

    let source = r##"<mxGraphModel><root><mxCell id="cell" value="Label" style="rounded=1;html=1;fontColor=default;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #ffffff")),
        "{rendered:?}"
    );
}

#[path = "js_runtime_color_fixtures.rs"]
mod color_fixtures;
use color_fixtures::{fake_bundle, fake_source_text_bundle, temp_runtime_path};

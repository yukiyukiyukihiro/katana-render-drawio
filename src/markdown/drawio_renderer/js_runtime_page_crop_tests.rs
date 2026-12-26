use super::DrawioJsRuntimeOps;
use super::page_crop_test_support::{
    FAKE_BUNDLE_WITH_LEFT_TEXT_OVERFLOW, FAKE_BUNDLE_WITH_NEGATIVE_DISABLED_PAGE_BOUNDS,
    FAKE_BUNDLE_WITH_POSITIVE_TOP_PADDING, FAKE_BUNDLE_WITH_RENDERED_OVERFLOW,
    FAKE_BUNDLE_WITH_WIDE_WHITE_RECTANGLES, temp_runtime_path,
};
use crate::markdown::color_preset::DiagramColorPreset;

#[test]
fn fake_bundle_preserves_unmatched_disabled_page_svg_bounds() {
    let path = temp_runtime_path("kdr-drawio-disabled-page-bounds-unit");
    assert!(std::fs::write(&path, FAKE_BUNDLE_WITH_NEGATIVE_DISABLED_PAGE_BOUNDS).is_ok());

    let source = r#"<mxGraphModel page="0"><root><mxCell id="shape" parent="1" vertex="1"><mxGeometry x="10" y="880" width="246" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"width="1571px""#)),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"height="512px""#))
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| !svg.contains(r#"translate(-121,62)"#))
    );
}

#[test]
fn fake_bundle_preserves_enabled_page_svg_bounds() {
    let path = temp_runtime_path("kdr-drawio-enabled-page-bounds-unit");
    assert!(std::fs::write(&path, FAKE_BUNDLE_WITH_NEGATIVE_DISABLED_PAGE_BOUNDS).is_ok());

    let source = r#"<mxGraphModel page="1"><root><mxCell id="shape" parent="1" vertex="1"><mxGeometry x="10" y="880" width="246" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"width="1571px""#))
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"height="512px""#))
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| !svg.contains(r#"translate(-121,62)"#))
    );
}

#[test]
fn fake_bundle_crops_from_the_rendered_model_in_a_multi_page_file() {
    let path = temp_runtime_path("kdr-drawio-active-page-crop-unit");
    assert!(std::fs::write(&path, FAKE_BUNDLE_WITH_POSITIVE_TOP_PADDING).is_ok());

    let source = r#"<mxfile>
<diagram name="Page-1"><mxGraphModel page="0"><root>
<mxCell id="shape" parent="1" vertex="1"><mxGeometry width="100" height="100" as="geometry"/></mxCell>
</root></mxGraphModel></diagram>
<diagram name="Page-2"><mxGraphModel page="0"><root>
<mxCell id="other" parent="1" vertex="1"><mxGeometry x="5000" y="5000" width="1000" height="1000" as="geometry"/></mxCell>
</root></mxGraphModel></diagram>
</mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"width="101px""#)),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"height="112px""#)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_preserves_linked_background_page_bounds() {
    let path = temp_runtime_path("kdr-drawio-linked-background-page-unit");
    assert!(std::fs::write(&path, FAKE_BUNDLE_WITH_POSITIVE_TOP_PADDING).is_ok());

    let source = r#"<mxfile>
<diagram id="foreground"><mxGraphModel page="0" backgroundImage="data:page/id,background"><root>
<mxCell id="shape" parent="1" vertex="1"><mxGeometry width="100" height="100" as="geometry"/></mxCell>
</root></mxGraphModel></diagram>
<diagram id="background"><mxGraphModel page="0"><root>
<mxCell id="background-shape" parent="1" vertex="1"><mxGeometry width="1000" height="1000" as="geometry"/></mxCell>
</root></mxGraphModel></diagram>
</mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"height="300px""#)),
        "{rendered:?}"
    );
}

#[path = "js_runtime_source_crop_tests.rs"]
mod source_crop_tests;

#[path = "js_runtime_page_crop_geometry.rs"]
mod page_crop_geometry;

#[path = "js_runtime_page_crop_geometry_tests.rs"]
mod page_crop_geometry_tests;

#[path = "js_runtime_page_crop_source_fixtures.rs"]
mod page_crop_source_fixtures;

#[path = "js_runtime_page_crop_bundle_fixtures.rs"]
mod page_crop_bundle_fixtures;

#[path = "js_runtime_page_crop_sketch_tests.rs"]
mod page_crop_sketch_tests;

#[path = "js_runtime_page_crop_multipage_tests.rs"]
mod page_crop_multipage_tests;

#[path = "js_runtime_page_crop_bezier_tests.rs"]
mod page_crop_bezier_tests;

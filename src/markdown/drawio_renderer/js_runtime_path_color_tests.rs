use super::DrawioJsRuntimeOps;
use crate::markdown::color_preset::DiagramColorPreset;

#[test]
fn fake_bundle_maps_opaque_black_path_to_official_dark_connector() {
    let source = r#"<mxGraphModel><root><mxCell id="cell" edge="1"><mxGeometry relative="1" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = render_path_fixture(
        "kdr-drawio-opaque-black-path-unit",
        fake_black_path_bundle(),
        source,
    );

    assert!(
        rendered.as_ref().is_ok_and(
            |svg| svg.contains(r##"<path d="M 0 0 L 80 0" fill="#ffffff" stroke="#ffffff""##,)
        ),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_maps_opaque_black_vertex_path_to_official_dark_white() {
    let source = r#"<mxGraphModel><root><mxCell id="cell" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = render_path_fixture(
        "kdr-drawio-opaque-black-vertex-path-unit",
        fake_black_path_bundle(),
        source,
    );

    assert!(
        rendered.as_ref().is_ok_and(
            |svg| svg.contains(r##"<path d="M 0 0 L 80 0" fill="#ffffff" stroke="#ffffff""##,)
        ),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_maps_explicit_black_shape_stroke_to_official_dark_shape_stroke() {
    let source = r#"<mxGraphModel><root><mxCell id="cell" style="strokeColor=#000000;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = render_path_fixture(
        "kdr-drawio-explicit-black-shape-stroke-unit",
        fake_black_path_bundle(),
        source,
    );

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r##"stroke="#ededed""##,)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_maps_swimlane_black_path_to_official_dark_white() {
    let source = r#"<mxGraphModel><root><mxCell id="cell" style="swimlane;html=1;" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = render_path_fixture(
        "kdr-drawio-swimlane-black-path-unit",
        fake_black_path_bundle(),
        source,
    );

    assert!(
        rendered.as_ref().is_ok_and(
            |svg| svg.contains(r##"<path d="M 0 0 L 80 0" fill="#ffffff" stroke="#ffffff""##,)
        ),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_maps_transparent_black_path_to_official_dark_white() {
    let source = r#"<mxGraphModel><root><mxCell id="cell" vertex="1"><mxGeometry x="0" y="0" width="80" height="30" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = render_path_fixture(
        "kdr-drawio-transparent-black-path-unit",
        fake_black_path_bundle(),
        source,
    );

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r##"fill="#ffffff" fill-opacity="0.1""##)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_maps_android_device_screen_path_to_transparent() {
    let source = r##"<mxfile><diagram name="Page-1"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="cell" style="shape=mxgraph.android.phone2;fillColor=#ffffff;strokeColor=#c0c0c0;" parent="1" vertex="1"><mxGeometry x="0" y="0" width="200" height="390" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"##;
    let rendered = render_path_fixture(
        "kdr-drawio-android-device-screen-unit",
        fake_android_device_bundle(),
        source,
    );

    assert!(
        rendered.as_ref().is_ok_and(|svg| svg
            .contains(r##"<path d="M 8 35 L 8 355 L 193 355 L 193 35 Z" fill="transparent""##,)),
        "{rendered:?}"
    );
}

#[path = "js_runtime_path_color_fixtures.rs"]
mod path_color_fixtures;
use path_color_fixtures::{
    fake_android_device_bundle, fake_black_path_bundle, render_path_fixture,
};

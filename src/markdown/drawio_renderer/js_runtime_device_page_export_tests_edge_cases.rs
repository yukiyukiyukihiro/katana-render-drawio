use super::*;

#[test]
fn fake_bundle_preserves_scaled_full_page_paint_at_export_edge() {
    let path = temp_runtime_path("krr-drawio-scaled-full-page-edge-unit");
    assert!(std::fs::write(&path, scaled_full_page_bundle()).is_ok());

    let source = r##"<mxfile type="device"><diagram><mxGraphModel page="1" pageScale="1.5" background="#ffffff"><root>
<mxCell id="1" parent="0"/>
<mxCell id="shape" style="shape=rect;strokeColor=none;" vertex="1" parent="1">
  <mxGeometry y="2" width="300" height="198" as="geometry"/>
</mxCell>
</root></mxGraphModel></diagram></mxfile>"##;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            svg.contains(r#"viewBox="0 0 300 200""#)
                && svg.contains(r#"<rect x="0" y="2" width="300" height="198""#)
                && !svg.contains("transform=")
        }),
        "{rendered:?}"
    );
}

fn scaled_full_page_bundle() -> String {
    fake_bundle_with_device_page_content()
        .replace(
            r#"rect.setAttribute("y", "0");"#,
            r#"rect.setAttribute("y", "2");"#,
        )
        .replace(
            r#"rect.setAttribute("width", "100");"#,
            r#"rect.setAttribute("width", "300");"#,
        )
        .replace(
            r#"rect.setAttribute("height", "60");"#,
            r#"rect.setAttribute("height", "198");"#,
        )
}

#[test]
fn fake_bundle_removes_dense_network_export_edge() {
    let path = temp_runtime_path("krr-drawio-dense-network-edge-unit");
    assert!(std::fs::write(&path, dense_network_bundle()).is_ok());

    let cells = (0..99)
        .map(|index| format!(r#"<mxCell id="dummy-{index}" parent="1"/>"#))
        .collect::<String>();
    let source = format!(
        r#"<mxfile><diagram><mxGraphModel page="1"><root>
<mxCell id="1" parent="0"/>
<mxCell id="shape" style="shape=mxgraph.networks.router;" vertex="1" parent="1">
  <mxGeometry width="300" height="200" as="geometry"/>
</mxCell>
{cells}
</root></mxGraphModel></diagram></mxfile>"#
    );
    let rendered = DrawioJsRuntimeOps::render(&source, &path, DiagramColorPreset::dark());

    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            svg.contains(r#"viewBox="0 0 300 199""#) && svg.contains(r#"height="199px""#)
        }),
        "{rendered:?}"
    );
}

fn dense_network_bundle() -> String {
    fake_bundle_with_device_page_content()
        .replace(
            r#"rect.setAttribute("width", "100");"#,
            r#"rect.setAttribute("width", "300");"#,
        )
        .replace(
            r#"rect.setAttribute("height", "60");"#,
            r#"rect.setAttribute("height", "200");"#,
        )
}

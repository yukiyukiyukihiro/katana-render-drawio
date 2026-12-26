use super::*;

#[test]
fn fake_bundle_restores_object_label_with_parent_placeholder() {
    let path = temp_runtime_path("kdr-drawio-html-object-label-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxGraphModel><root><object label="TO DO" status="New" id="column"><mxCell parent="1" vertex="1" /></object><object label="Task 3&lt;br&gt;&lt;i&gt;%status%&lt;/i&gt;" placeholders="1" id="card"><mxCell style="whiteSpace=wrap;html=1;fontSize=16;fontColor=#FFFFFF;" parent="column" vertex="1" /></object></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered.as_ref().is_ok_and(|svg| svg.contains("Task 3")),
        "{rendered:?}"
    );
    assert!(
        rendered.as_ref().is_ok_and(|svg| svg.contains("New")),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("color: #121212")),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_preserves_plain_multiline_html_label() {
    let path = temp_runtime_path("kdr-drawio-html-plain-multiline-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxfile><diagram><mxGraphModel><root><mxCell id="math" value="$$A_{m,n} =&#xa; \begin{pmatrix}&#xa;  a_{1,1} &amp; a_{1,2} &amp; \cdots &amp; a_{1,n} \\&#xa;  a_{2,1} &amp; a_{2,2} &amp; \cdots &amp; a_{2,n} \\&#xa; \end{pmatrix}$$" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;" vertex="1" /></root></mxGraphModel></diagram></mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"a_{1,1} &amp; a_{1,2}"#)),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"\begin{pmatrix}"#)),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains(r#"\end{pmatrix}$$"#)),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_normalizes_html_label_block_boundaries_and_nbsp() {
    let path = temp_runtime_path("kdr-drawio-html-block-nbsp-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxfile><diagram><mxGraphModel><root><mxCell id="card" value="&lt;div&gt;Europe&nbsp;Oil Inc.&lt;/div&gt;&lt;div&gt;Auxiliary&nbsp;Oil Refining Plant&lt;/div&gt;" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;" vertex="1" /></root></mxGraphModel></diagram></mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg.contains("<tspan x=\"170\" dy=\"0\">Europe Oil Inc.</tspan>")),
        "{rendered:?}"
    );
    assert!(
        rendered
            .as_ref()
            .is_ok_and(|svg| svg
                .contains("<tspan x=\"170\" dy=\"15\">Auxiliary Oil Refining Plant</tspan>")),
        "{rendered:?}"
    );
}

#[test]
fn fake_bundle_trims_edge_breaks_before_markup_html_label() {
    let path = temp_runtime_path("krr-drawio-html-edge-breaks-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxfile><diagram><mxGraphModel><root><mxCell id="card" value="&lt;br&gt;First line&lt;br&gt;Second line&lt;br&gt;" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;" vertex="1" /></root></mxGraphModel></diagram></mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert_render_contains(&rendered, "First line<br/>Second line");
    assert_render_not_contains(&rendered, "<br/>First line");
    assert_render_not_contains(&rendered, "Second line<br/>");
}

#[test]
fn fake_bundle_trims_styled_edge_breaks_before_markup_html_label() {
    let path = temp_runtime_path("krr-drawio-html-styled-edge-breaks-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxfile><diagram><mxGraphModel><root><mxCell id="card" value="&lt;br style=&quot;font-size: 12px;&quot;&gt;First line&lt;br style=&quot;font-size: 12px;&quot;&gt;Second line&lt;br style=&quot;font-size: 12px;&quot;&gt;" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;" vertex="1" /></root></mxGraphModel></diagram></mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert_render_contains(
        &rendered,
        r#"First line<br style="font-size: 12px;"/>Second line"#,
    );
    assert_render_not_contains(&rendered, r#"<br style="font-size: 12px;"/>First line"#);
    assert_render_not_contains(&rendered, r#"Second line<br style="font-size: 12px;"/>"#);
}

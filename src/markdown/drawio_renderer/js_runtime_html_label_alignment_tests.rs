use super::*;

#[test]
fn fake_bundle_repositions_html_label_fallback_for_all_vertical_alignments() {
    let path = temp_runtime_path("krr-drawio-html-fallback-vertical-align-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxfile><diagram><mxGraphModel><root><mxCell id="topcard" value="First line&#xa;Second line" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;verticalAlign=top;" vertex="1" /><mxCell id="middlecard" value="Line 1&#xa;Line 2&#xa;Line 3&#xa;Line 4" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;verticalAlign=middle;" vertex="1" /><mxCell id="bottomcard" value="Line 1&#xa;Line 2&#xa;Line 3" style="text;html=1;whiteSpace=wrap;overflow=hidden;fontSize=12;verticalAlign=bottom;" vertex="1" /><mxCell id="m11_note" value="⑪ LibreChat Backend (openidStrategy.js) が id_token 検証&#xa;・iss / aud / exp / sig (JWKS) / nonce&#xa;・roles claim を抽出 → OPENID_REQUIRED_ROLE と照合&#xa;・未割当者は 403 で拒否 (OPENID_REQUIRED_ROLE_TOKEN_KIND=id 前提)" style="text;html=1;fontSize=10;align=left;fontColor=#0d47a1;fillColor=#e3f2fd;strokeColor=#1976d2;verticalAlign=middle;" vertex="1" /></root></mxGraphModel></diagram></mxfile>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert_render_contains(&rendered, r#"<text x="170" y="120""#);
    assert_render_contains(&rendered, r#"<text x="370" y="124""#);
    assert_render_contains(&rendered, r#"<text x="570" y="148""#);
    assert_render_contains(&rendered, r#"<text x="730" y="631" font-size="10px""#);
    assert_render_not_contains(&rendered, r#"<text x="370" y="180""#);
    assert_render_not_contains(&rendered, r#"<text x="570" y="180""#);
    assert_render_not_contains(&rendered, r#"<text x="730" y="638" font-size="10px""#);
}
#[test]
fn fake_bundle_restores_overflow_fill_table_alignment() {
    let path = temp_runtime_path("krr-drawio-html-overflow-fill-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxGraphModel><root><mxCell id="fillcard" value="&lt;table&gt;&lt;tr&gt;&lt;td&gt;Table&lt;/td&gt;&lt;/tr&gt;&lt;/table&gt;" style="html=1;overflow=fill;whiteSpace=wrap;" vertex="1"><mxGeometry x="10" y="10" width="100" height="40" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert_render_contains(&rendered, "align-items: unsafe flex-start");
    assert_render_contains(&rendered, "padding-top: 10px");
    assert_render_contains(&rendered, "width: 102px; height: 40px");
    assert_render_contains(&rendered, "width: 100%; height: 100%; white-space: nowrap");
    assert_render_contains(&rendered, "<table");
    assert_render_contains(&rendered, "<td>Table</td>");
    assert_render_not_contains(&rendered, "align-items: unsafe center");
}

#[test]
fn fake_bundle_keeps_complete_native_multiline_html_label() {
    let path = temp_runtime_path("krr-drawio-html-complete-native-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let source = r#"<mxGraphModel><root><mxCell id="complete" value="First line&#xa;Second line" style="html=1;whiteSpace=wrap;" vertex="1" /></root></mxGraphModel>"#;
    let rendered = DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark());

    assert_render_contains(&rendered, r#"data-native-complete="1""#);
    assert_render_contains(&rendered, "First line<br/>Second line");
}

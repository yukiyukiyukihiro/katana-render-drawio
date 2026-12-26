use super::*;

#[test]
fn fake_bundle_decodes_double_encoded_named_html_entities() -> Result<(), String> {
    for (case, (assignment, text, serialized)) in
        HTML_ENTITY_SINGLE_DECODE_CASES.into_iter().enumerate()
    {
        let path = temp_runtime_path(&format!("kdr-drawio-html-entity-unit-{case}"));
        let expected_text = serde_json::to_string(text).map_err(|error| error.to_string())?;
        let setup = format!(
            r#"{assignment}
if (div.textContent !== {expected_text}) throw new Error("HTML entity text mismatch");
div.setAttribute("data-entity-text", div.textContent);"#,
        );
        let bundle =
            FAKE_BUNDLE_WITH_FOREIGN_OBJECT.replace(r#"div.textContent = "html label";"#, &setup);
        assert!(std::fs::write(&path, bundle).is_ok());

        let rendered =
            DrawioJsRuntimeOps::render("<mxGraphModel />", &path, DiagramColorPreset::light());
        let expected_attribute = format!(r#"data-entity-text="{serialized}""#);
        let expected_body = format!(">{serialized}<br/>");
        assert!(
            rendered.as_ref().is_ok_and(|svg| {
                svg.contains(&expected_attribute) && svg.contains(&expected_body)
            }),
            "assignment={assignment}: {rendered:?}"
        );
    }
    Ok(())
}

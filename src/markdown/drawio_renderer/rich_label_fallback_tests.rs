use super::*;

#[test]
fn invalid_rich_geometry_or_fallback_is_not_silently_dropped() {
    for source in [
        RICH_LABEL.replace("viewBox=\"0 0 240 120\"", "viewBox=\"0 0 240\""),
        RICH_LABEL.replace("width=\"100%\"", "width=\"0\""),
        RICH_LABEL
            .replace("<switch>", "<g>")
            .replace("</switch>", "</g>"),
        RICH_LABEL.replace("<text id=\"old-fallback\">Fallback</text>", "<path/>"),
    ] {
        assert!(materialize_rich_labels(source).is_err());
    }
}

#[test]
fn malformed_foreign_object_svg_returns_a_parse_error() {
    let result = materialize_rich_labels("<svg><foreignObject>".to_owned());
    assert!(matches!(result, Err(error) if !error.trim().is_empty()));
}

#[test]
fn plain_label_rejects_ambiguous_fallback_siblings() -> TestResult {
    let source = r#"<svg><switch><foreignObject><div><div><div>Label</div></div></div></foreignObject><text><tspan>Label</tspan></text></switch></svg>"#;
    for changed in [
        source.replace("<text><tspan>", "<text>unexpected<tspan>"),
        source.replace("<tspan>Label</tspan>", "<path/>"),
        source.replace("<foreignObject>", "<path/><foreignObject>"),
        source
            .replace("<switch>", "<g>")
            .replace("</switch>", "</g>"),
        source.replace("<text><tspan>Label</tspan></text>", "<path/>"),
    ] {
        assert_eq!(materialize_rich_labels(changed.clone())?, changed);
    }
    Ok(())
}

#[test]
fn rich_label_rejects_non_text_after_fallback_and_overlapping_edits() {
    let malformed = RICH_LABEL.replace("</text></switch>", "</text><path/></switch>");
    assert!(materialize_rich_labels(malformed).is_err());
    let edits = vec![(0..3, "a".into()), (2..4, "b".into())];
    assert!(super::super::apply_edits("abcd".into(), edits).is_err());
}

#[test]
fn rich_label_replaces_all_text_fallback_siblings() -> TestResult {
    let source = RICH_LABEL.replace(
        "</text></switch>",
        "</text><text id=\"second-fallback\">Other</text></switch>",
    );
    let rendered = materialize_rich_labels(source)?;
    assert!(rendered.contains("data-katana-native-rich-label=\"true\""));
    assert!(!rendered.contains("old-fallback"));
    assert!(!rendered.contains("second-fallback"));
    Ok(())
}

#[test]
fn plain_label_ignores_comments_when_matching_fallback() -> TestResult {
    let source = r#"<svg width="120" height="40"><switch><foreignObject width="120" height="40"><div><div><div>Label<!-- ignored --></div></div></div></foreignObject><text>Label</text></switch></svg>"#;
    let rendered = materialize_rich_labels(source.into())?;
    assert!(rendered.contains("data-katana-native-rich-label=\"true\""));
    Ok(())
}

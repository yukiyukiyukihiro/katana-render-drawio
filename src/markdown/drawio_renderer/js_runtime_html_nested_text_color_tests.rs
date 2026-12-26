use super::*;

#[test]
fn fake_bundle_restores_nested_default_html_text_source_color() {
    assert_restored_nested_html_text_source_color("whiteSpace=wrap;html=1;");
}
#[test]
fn fake_bundle_restores_nested_fill_html_text_source_color() {
    assert_restored_nested_html_text_source_color("whiteSpace=wrap;html=1;fillColor=#f8cecc;");
}

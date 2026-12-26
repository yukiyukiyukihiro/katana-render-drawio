use super::DrawioJsRuntimeOps;
use super::test_support::{assert_render_contains, assert_render_not_contains, temp_runtime_path};
use crate::markdown::color_preset::DiagramColorPreset;

#[path = "js_runtime_html_label_alignment_tests.rs"]
mod alignment_tests;
#[path = "js_runtime_html_label_markup_tests.rs"]
mod markup_tests;

fn fake_bundle() -> &'static str {
    static BUNDLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BUNDLE
        .get_or_init(|| {
            let marker = "  group.appendChild(shape);\n";
            let group_tail = super::html_label_tests::FAKE_BUNDLE_TAIL;
            assert_eq!(group_tail.matches(marker).count(), 1);
            let group_tail =
                group_tail.replacen(marker, &format!("{FAKE_GROUP_TEXT_STYLE}{marker}"), 1);
            let body = [super::html_label_tests::FAKE_BUNDLE_BODY, FAKE_BUNDLE_BODY].concat();
            let tail = [FAKE_BUNDLE_AFTER_CALLBACK, &group_tail].concat();
            super::test_support::fake_html_label_bundle("960", "720", &body, &tail)
        })
        .as_str()
}

const FAKE_BUNDLE_BODY: &str = r#"  svg.appendChild(createGroup("topcard", 100, 100, 140, 80));
  svg.appendChild(createGroup("middlecard", 300, 100, 140, 80));
  svg.appendChild(createGroup("bottomcard", 500, 100, 140, 80));
  svg.appendChild(createGroup("m11_note", 540, 600, 380, 90));
  svg.appendChild(createOverflowFillGroup());
  svg.appendChild(createCompleteNativeLabelGroup());
"#;

const FAKE_BUNDLE_AFTER_CALLBACK: &str = r#"function createCompleteNativeLabelGroup() {
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "complete");
  const shape = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  shape.setAttribute("x", "10");
  shape.setAttribute("y", "10");
  shape.setAttribute("width", "120");
  shape.setAttribute("height", "60");
  group.appendChild(shape);
  const foreignObject = document.createElementNS("http://www.w3.org/2000/svg", "foreignObject");
  const div = document.createElement("div");
  div.setAttribute("data-native-complete", "1");
  div.innerHTML = "First line<br>Second line";
  foreignObject.appendChild(div);
  group.appendChild(foreignObject);
  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.textContent = "First line\nSecond line";
  group.appendChild(text);
  return group;
}
function createOverflowFillGroup() {
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "fillcard");
  const shape = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  shape.setAttribute("x", "10");
  shape.setAttribute("y", "10");
  shape.setAttribute("width", "100");
  shape.setAttribute("height", "40");
  group.appendChild(shape);
  const foreignObject = document.createElementNS("http://www.w3.org/2000/svg", "foreignObject");
  const outer = document.createElement("div");
  outer.setAttribute("style", "display: flex; align-items: unsafe flex-start; padding-top: 10px");
  const box = document.createElement("div");
  const content = document.createElement("div");
  content.setAttribute("style", "white-space: nowrap");
  content.textContent = "Table";
  box.appendChild(content);
  outer.appendChild(box);
  foreignObject.appendChild(outer);
  group.appendChild(foreignObject);
  return group;
}
"#;

const FAKE_GROUP_TEXT_STYLE: &str = r#"  if (["topcard", "middlecard", "bottomcard", "m11_note"].includes(id)) {
    text.setAttribute("x", String(x + width / 2));
    text.setAttribute("y", "180");
    text.setAttribute("font-size", id === "m11_note" ? "10px" : "12px");
    text.setAttribute("text-anchor", "middle");
  }
"#;

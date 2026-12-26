use super::*;

pub(super) fn fake_bundle_with_shifted_page_origin() -> &'static str {
    FAKE_BUNDLE_WITH_SHIFTED_PAGE_ORIGIN
}

const FAKE_BUNDLE_WITH_SHIFTED_PAGE_ORIGIN: &str = concat!(
    r#"
function Graph() {}
const Editor = {
  convertHtmlToText(value) {
    return String(value);
  },
};
function GraphViewer() {}
GraphViewer.createViewerForElement = function createViewerForElement(_container, callback) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("width", "1507px");
  svg.setAttribute("height", "299px");
  svg.setAttribute("viewBox", "0 0 1507 299");
  svg.appendChild(createRectGroup("arrow", 43, 188.44, 120, 62.17));
  svg.appendChild(createRectGroup("image", 133, 160, 160.03, 119.05));
  svg.appendChild(createLabelGroup());
  callback({
    graph: {
      getSvg() {
        return svg;
      },
    },
  });
};
"#,
    create_rect_group_js!(),
    r#"function createLabelGroup() {
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "label");
  group.setAttribute("font-size", "18px");
  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.setAttribute("x", "1364.42");
  text.setAttribute("y", "294");
  text.textContent = "Cells on membrane";
  /* WHY: 原点回帰は文字のOS依存計測ではなく固定された描画境界を検査する。 */
  text.getBBox = () => ({ x: 1364.42, y: 276, width: 155, height: 22 });
  group.appendChild(text);
  return group;
}
"#
);

pub(super) fn fake_bundle_with_near_integer_path() -> &'static str {
    r#"
function Graph() {}
const Editor = {
  convertHtmlToText(value) {
    return String(value);
  },
};
function GraphViewer() {}
GraphViewer.createViewerForElement = function createViewerForElement(_container, callback) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("width", "600px");
  svg.setAttribute("height", "200px");
  svg.setAttribute("viewBox", "0 0 600 200");
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "shape");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", "M 10 20 L 512.99 117.99 L 190.01 167.95");
  group.appendChild(path);
  svg.appendChild(group);
  callback({
    graph: {
      getSvg() {
        return svg;
      },
    },
  });
};
"#
}

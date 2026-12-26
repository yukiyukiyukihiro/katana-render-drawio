use super::*;

pub(super) fn fake_bundle_with_wide_page_bounds() -> &'static str {
    FAKE_BUNDLE_WITH_WIDE_PAGE_BOUNDS
}

pub(super) fn fake_bundle_with_wrapped_html_fallback_text() -> &'static str {
    FAKE_BUNDLE_WITH_WRAPPED_HTML_FALLBACK_TEXT
}

const FAKE_BUNDLE_WITH_WIDE_PAGE_BOUNDS: &str = concat!(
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
  svg.setAttribute("width", "1848px");
  svg.setAttribute("height", "911px");
  svg.setAttribute("viewBox", "0 0 1848 911");
  svg.appendChild(createRectGroup("header", 0, 0, 1150, 40));
  svg.appendChild(createRectGroup("bottom", 0, 860, 330, 50));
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
    r#""#
);

const FAKE_BUNDLE_WITH_WRAPPED_HTML_FALLBACK_TEXT: &str = concat!(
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
  svg.setAttribute("width", "2000px");
  svg.setAttribute("height", "850px");
  svg.setAttribute("viewBox", "0 0 2000 850");
  svg.appendChild(createRectGroup("container", 0, 0, 1050, 820));
  svg.appendChild(createWrappedTextGroup("label"));
  callback({
    graph: {
      getSvg() {
        return svg;
      },
    },
  });
};
function createWrappedTextGroup(id) {
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", id);
  const foreignObject = document.createElementNS("http://www.w3.org/2000/svg", "foreignObject");
  foreignObject.setAttribute("x", "20");
  foreignObject.setAttribute("y", "370");
  foreignObject.setAttribute("width", "570");
  foreignObject.setAttribute("height", "240");
  group.appendChild(foreignObject);
  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.setAttribute("x", "20");
  text.setAttribute("y", "384");
  text.textContent = "This label is intentionally long and unwrapped in the SVG fallback ".repeat(80);
  group.appendChild(text);
  return group;
}
"#,
    create_rect_group_js!(),
    r#""#
);

pub(super) const FAKE_BUNDLE_WITH_EMPTY_RELATIVE_ANCHOR: &str = concat!(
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
  svg.setAttribute("width", "400px");
  svg.setAttribute("height", "80px");
  svg.setAttribute("viewBox", "0 0 400 80");
  const parent = createRectGroup("parent", 0, 0, 400, 80);
  const parentText = document.createElementNS("http://www.w3.org/2000/svg", "text");
  parentText.setAttribute("x", "12");
  parentText.setAttribute("y", "60");
  parentText.textContent = "Parent body";
  parent.appendChild(parentText);
  const heading = document.createElementNS("http://www.w3.org/2000/svg", "g");
  heading.setAttribute("data-cell-id", "heading");
  parent.appendChild(heading);
  svg.appendChild(parent);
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
    r#""#
);

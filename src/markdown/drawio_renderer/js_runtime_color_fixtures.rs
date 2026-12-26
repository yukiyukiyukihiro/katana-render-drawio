use super::*;

pub(super) fn temp_runtime_path(prefix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("{prefix}-{}.js", std::process::id()))
}

pub(super) fn fake_bundle() -> String {
    fake_color_bundle(FAKE_BUNDLE_MX_UTILS, FAKE_BUNDLE_SVG_BODY)
}

const FAKE_BUNDLE_MX_UTILS: &str = r###"var mxUtils = {
  lightDarkColorSupported: false,
  preferDarkColor: true,
};
"###;

const FAKE_BUNDLE_SVG_BODY: &str = r###"  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "cell");
  const shape = document.createElementNS("http://www.w3.org/2000/svg", "g");
  shape.setAttribute("transform", "translate(0.5,0.5)");
  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("x", "0");
  rect.setAttribute("y", "0");
  rect.setAttribute("width", "80");
  rect.setAttribute("height", "30");
  shape.appendChild(rect);
  const textGroup = document.createElementNS("http://www.w3.org/2000/svg", "g");
  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.textContent = "Label";
  textGroup.appendChild(text);
  group.appendChild(shape);
  group.appendChild(textGroup);
  svg.appendChild(group);
"###;

pub(super) fn fake_source_text_bundle() -> String {
    fake_color_bundle(FAKE_SOURCE_TEXT_MX_UTILS, FAKE_SOURCE_TEXT_SVG_BODY)
}

const FAKE_SOURCE_TEXT_MX_UTILS: &str = r###"var mxUtils = {
  getLightDarkColor(value) {
    const key = String(value).toLowerCase();
    const dark = ["#000000", "#ffffff"].includes(key) ? "#121212" : "#507a14";
    return {
      light: value,
      dark,
      cssText: `light-dark(${value}, ${dark})`,
    };
  },
};
"###;

const FAKE_SOURCE_TEXT_SVG_BODY: &str = r###"  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "cell");
  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("x", "0");
  rect.setAttribute("y", "0");
  rect.setAttribute("width", "80");
  rect.setAttribute("height", "30");
  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.setAttribute("x", "40");
  text.setAttribute("y", "18");
  text.textContent = "Label";
  group.appendChild(rect);
  group.appendChild(text);
  svg.appendChild(group);
"###;

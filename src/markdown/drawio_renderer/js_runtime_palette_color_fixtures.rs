use super::*;

pub(super) fn temp_runtime_path(prefix: &str) -> std::path::PathBuf {
    let counter = TEMP_RUNTIME_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("{prefix}-{}-{counter}.js", std::process::id()))
}

pub(super) fn fake_palette_fill_bundle() -> &'static str {
    FAKE_PALETTE_FILL_BUNDLE
}

const FAKE_PALETTE_FILL_BUNDLE: &str = palette_bundle!(
    "fill",
    "katanaSourceFillColor",
    "#A680B8",
    r##"  const rect = document.createElementNS("http://www.w3.org/2000/svg", "rect");
  rect.setAttribute("x", "0");
  rect.setAttribute("y", "0");
  rect.setAttribute("width", "80");
  rect.setAttribute("height", "30");
  rect.setAttribute("fill", katanaSourceFillColor());
  group.appendChild(rect);
"##
);

pub(super) fn fake_palette_text_bundle() -> &'static str {
    FAKE_PALETTE_TEXT_BUNDLE
}

pub(super) fn fake_palette_path_fill_bundle() -> &'static str {
    FAKE_PALETTE_PATH_FILL_BUNDLE
}

const FAKE_PALETTE_PATH_FILL_BUNDLE: &str = palette_bundle!(
    "fill",
    "katanaSourceFillColor",
    "white",
    r##"  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", "M 0 0 L 80 0 L 80 30 L 0 30 Z");
  path.setAttribute("fill", katanaSourceFillColor());
  group.appendChild(path);
"##
);

const FAKE_PALETTE_TEXT_BUNDLE: &str = palette_bundle!(
    "font",
    "katanaSourceFontColor",
    "#B85450",
    r##"  const text = document.createElementNS("http://www.w3.org/2000/svg", "text");
  text.setAttribute("x", "40");
  text.setAttribute("y", "18");
  text.setAttribute("fill", katanaSourceFontColor());
  text.textContent = "Label";
  group.appendChild(text);
"##
);

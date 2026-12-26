use super::*;

pub(super) fn render_path_fixture(
    prefix: &str,
    bundle: &str,
    source: &str,
) -> Result<String, String> {
    let path = temp_runtime_path(prefix);
    assert!(std::fs::write(&path, bundle).is_ok());
    DrawioJsRuntimeOps::render(source, &path, DiagramColorPreset::dark())
}

fn temp_runtime_path(prefix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("{prefix}-{}.js", std::process::id()))
}

pub(super) fn fake_black_path_bundle() -> &'static str {
    FAKE_BLACK_PATH_BUNDLE
}

macro_rules! path_bundle {
    ($body:literal) => {
        concat!(
            r##"
function Graph() {}
var mxUtils = {
  lightDarkColorSupported: false,
  preferDarkColor: true,
};
const Editor = {
  convertHtmlToText(value) {
    return String(value);
  },
};
function GraphViewer() {}
GraphViewer.createViewerForElement = function createViewerForElement(_container, callback) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
"##,
            $body
        )
    };
}

const FAKE_BLACK_PATH_BUNDLE: &str = path_bundle!(
    r##"  svg.setAttribute("width", "80");
  svg.setAttribute("height", "30");
  svg.setAttribute("viewBox", "0 0 80 30");
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "cell");
  const connector = document.createElementNS("http://www.w3.org/2000/svg", "path");
  connector.setAttribute("d", "M 0 0 L 80 0");
  connector.setAttribute("fill", "#000000");
  connector.setAttribute("stroke", "#000000");
  const overlay = document.createElementNS("http://www.w3.org/2000/svg", "path");
  overlay.setAttribute("d", "M 0 10 L 80 10 L 80 20 L 0 20 Z");
  overlay.setAttribute("fill", "#000000");
  overlay.setAttribute("fill-opacity", "0.1");
  group.appendChild(connector);
  group.appendChild(overlay);
  svg.appendChild(group);
  callback({
    graph: {
      getSvg() {
        return svg;
      },
    },
  });
};
"##
);

pub(super) fn fake_android_device_bundle() -> &'static str {
    FAKE_ANDROID_DEVICE_BUNDLE
}

const FAKE_ANDROID_DEVICE_BUNDLE: &str = path_bundle!(
    r##"  svg.setAttribute("width", "201");
  svg.setAttribute("height", "391");
  svg.setAttribute("viewBox", "0 0 201 391");
  const root = document.createElementNS("http://www.w3.org/2000/svg", "g");
  root.setAttribute("data-cell-id", "0");
  const layer = document.createElementNS("http://www.w3.org/2000/svg", "g");
  layer.setAttribute("data-cell-id", "1");
  const group = document.createElementNS("http://www.w3.org/2000/svg", "g");
  group.setAttribute("data-cell-id", "cell");
  const transform = document.createElementNS("http://www.w3.org/2000/svg", "g");
  transform.setAttribute("transform", "translate(0.5,0.5)");
  const body = document.createElementNS("http://www.w3.org/2000/svg", "path");
  body.setAttribute("d", "M 0 36 L 200 36 L 200 390 L 0 390 Z");
  body.setAttribute("fill", "#ffffff");
  const screen = document.createElementNS("http://www.w3.org/2000/svg", "path");
  screen.setAttribute("d", "M 8 35 L 8 355 L 193 355 L 193 35 Z");
  screen.setAttribute("fill", "#ededed");
  transform.appendChild(body);
  transform.appendChild(screen);
  group.appendChild(transform);
  layer.appendChild(group);
  root.appendChild(layer);
  svg.appendChild(root);
  callback({
    graph: {
      getSvg() {
        return svg;
      },
    },
  });
};
"##
);

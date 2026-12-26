use super::stencil_test_support::{
    fake_bundle_with_cisco_placeholders, fake_bundle_with_unresolved_stencil_color,
};
use super::test_support::{
    OFFICIAL_REFERENCE_VIEWPORT_BUNDLE_HOOK, fake_bundle, temp_runtime_path,
};
use super::{
    DrawioJsRuntimeOps, DrawioRenderRequest, ensure_svg, read_drawio_bundle, rendered_svg,
};
use crate::markdown::color_preset::DiagramColorPreset;
use crate::markdown::runtime_assets::RuntimeAsset;

const NAMESPACED_DESCENDANTS_BUNDLE: &str = r#"
function Graph() {}
const mxUtils = {};
const Editor = { convertHtmlToText(value) { return String(value); } };
function GraphViewer() {}
GraphViewer.createViewerForElement = function createViewerForElement(_container, callback) {
  const svgNamespace = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(svgNamespace, "svg");
  svg.setAttribute("width", "20");
  svg.setAttribute("height", "10");
  svg.setAttribute("viewBox", "0 0 20 10");
  const group = document.createElementNS(svgNamespace, "g");
  const foreignObject = document.createElementNS(svgNamespace, "foreignObject");
  const htmlForeignObject = document.createElement("foreignObject");
  group.appendChild(foreignObject);
  group.appendChild(htmlForeignObject);
  svg.appendChild(group);
  const xml = mxUtils.createXmlDocument();
  const xmlRoot = xml.createElementNS(svgNamespace, "svg");
  xmlRoot.appendChild(xml.createElementNS(svgNamespace, "foreignObject"));
  xmlRoot.appendChild(xml.createElement("foreignObject"));
  xml.appendChild(xmlRoot);
  svg.setAttribute("data-node-namespace-count", group.getElementsByTagNameNS(svgNamespace, "foreignObject").length);
  svg.setAttribute("data-document-namespace-count", xml.getElementsByTagNameNS(svgNamespace, "foreignObject").length);
  svg.setAttribute("data-any-namespace-count", group.getElementsByTagNameNS("*", "foreignObject").length);
  svg.setAttribute("data-any-local-name-count", group.getElementsByTagNameNS(svgNamespace, "*").length);
  svg.setAttribute("data-all-descendant-count", group.getElementsByTagNameNS("*", "*").length);
  callback({ graph: { getSvg() { return svg; } } });
};
"#;

const DETERMINISTIC_DATE_BUNDLE: &str = r#"
const Editor = { convertHtmlToText(value) { return String(value); } };
function GraphViewer() {}
GraphViewer.createViewerForElement = function createViewerForElement(_container, callback) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("width", "20");
  svg.setAttribute("height", "10");
  svg.setAttribute("viewBox", "0 0 20 10");
  const explicit = new Date("2024-02-03T04:05:06.000Z"); const invalid = new Date(undefined);
  svg.setAttribute("data-date-now", String(new Date().getTime()));
  svg.setAttribute("data-date-call", String(Date.parse(Date()))); svg.setAttribute("data-date-call-string", Date());
  svg.setAttribute("data-date-explicit", String(explicit.getTime())); svg.setAttribute("data-date-locale-string", explicit.toLocaleString()); svg.setAttribute("data-timestamp", new Date().toLocaleString());
  svg.setAttribute("data-date-string", String(explicit)); svg.setAttribute("data-date-parse", String(Date.parse("2024-02-03T04:05:06.000Z")));
  svg.setAttribute("data-date-utc", String(Date.UTC(2024, 1, 3, 4, 5, 6))); svg.setAttribute("data-date-invalid", String(Number.isNaN(invalid.getTime())));
  svg.setAttribute("data-date-prototype", String(Object.getPrototypeOf(explicit) === Date.prototype));
  svg.setAttribute("data-date-local-getters", [
    explicit.getFullYear(), explicit.getMonth(), explicit.getDate(), explicit.getDay(),
    explicit.getHours(),
    explicit.getMinutes(),
    explicit.getSeconds(), explicit.getMilliseconds(),
    explicit.getYear(),
    explicit.getTimezoneOffset(),
  ].join(","));
  callback({ graph: { getSvg() { return svg; } } });
};
"#;

#[test]
fn bundle_read_reflects_same_path_updates() {
    let path = temp_runtime_path("kdr-drawio-runtime-unit");
    assert!(std::fs::write(&path, "function GraphViewer() {}").is_ok());

    let first = read_drawio_bundle(&path);
    assert!(matches!(first.as_deref(), Ok("function GraphViewer() {}")));
    assert!(std::fs::write(&path, "changed").is_ok());
    let second = read_drawio_bundle(&path);
    assert!(matches!(second.as_deref(), Ok("changed")));
}

#[test]
fn bundle_reading_and_svg_validation_report_errors() {
    let path = temp_runtime_path("kdr-drawio-runtime-validation-unit");
    assert!(std::fs::write(&path, "function GraphViewer() {}").is_ok());
    assert!(read_drawio_bundle(&path).is_ok());
    assert!(read_drawio_bundle(&path).is_ok());
    assert!(ensure_svg("plain text").is_err());
    assert!(read_drawio_bundle(std::path::Path::new("target/kdr-tests/missing.js")).is_err());
}

#[test]
fn fake_bundle_renders_svg() {
    let path = temp_runtime_path("kdr-drawio-render-unit");
    assert!(std::fs::write(&path, fake_bundle()).is_ok());

    let rendered =
        DrawioJsRuntimeOps::render("<mxGraphModel />", &path, DiagramColorPreset::light());

    assert!(rendered.as_ref().is_ok_and(|svg| svg.contains("<svg")));
}

#[test]
fn generated_runtime_uses_deterministic_date_without_changing_date_apis() -> Result<(), String> {
    let path = temp_runtime_path("kdr-drawio-deterministic-date");
    assert!(std::fs::write(&path, DETERMINISTIC_DATE_BUNDLE).is_ok());

    let rendered =
        DrawioJsRuntimeOps::render("<mxGraphModel />", &path, DiagramColorPreset::light());

    let svg = rendered.map_err(|error| error.to_string())?;
    for expected in [
        r#"data-date-now="1767225600000""#,
        r#"data-date-call="1767225600000""#,
        r#"data-date-call-string="Thu Jan 01 2026 00:00:00 GMT+0000 (UTC)""#,
        r#"data-date-explicit="1706933106000""#,
        r#"data-date-locale-string="2024-02-03T04:05:06.000Z""#,
        r#"data-timestamp="2026-01-01T00:00:00.000Z""#,
        r#"data-date-string="Sat Feb 03 2024 04:05:06 GMT+0000 (UTC)""#,
        r#"data-date-parse="1706933106000""#,
        r#"data-date-utc="1706933106000""#,
        r#"data-date-invalid="true""#,
        r#"data-date-prototype="true""#,
        r#"data-date-local-getters="2024,1,3,6,4,5,6,0,124,0""#,
    ] {
        if !svg.contains(expected) {
            return Err(format!("missing {expected}: {svg}"));
        }
    }
    Ok(())
}

#[test]
fn fake_bundle_finds_namespaced_foreign_object_descendants() {
    let path = temp_runtime_path("krr-drawio-namespaced-descendants");
    assert!(std::fs::write(&path, NAMESPACED_DESCENDANTS_BUNDLE).is_ok());

    let rendered =
        DrawioJsRuntimeOps::render("<mxGraphModel />", &path, DiagramColorPreset::light());

    assert!(
        rendered.as_ref().is_ok_and(|svg| {
            svg.contains(r#"data-node-namespace-count="1""#)
                && svg.contains(r#"data-document-namespace-count="1""#)
                && svg.contains(r#"data-any-namespace-count="1""#)
                && svg.contains(r#"data-any-local-name-count="1""#)
                && svg.contains(r#"data-all-descendant-count="2""#)
        }),
        "{rendered:?}"
    );
}

#[path = "js_runtime_tests_runtime_contract_tests.rs"]
mod runtime_contract_tests;

function katanaDrawioHtmlTextColor(style) {
  const color = katanaDrawioTextColor(style);
  return (
    katanaDrawioHtmlTextDarkColor(style, color) ??
    katanaDrawioHtmlTextAdaptiveColor(color) ??
    katanaDrawioResolvedTextColor(color)
  );
}

function katanaDrawioHtmlTextDarkColor(style, color) {
  const value = katanaDrawioColorKey(color);
  return katanaDrawioKeepsLightHtmlTextOnDarkBackground(style, value)
    ? "#ffffff"
    : KATANA_DRAWIO_HTML_TEXT_DARK_COLOR.get(value);
}

function katanaDrawioKeepsLightHtmlTextOnDarkBackground(style, color) {
  return [
    katanaDrawioIsDarkMode(),
    !katanaDrawioHasExplicitHtmlTextFontColor(style),
    katanaDrawioHtmlTextUsesDarkBackground(style),
    KATANA_DRAWIO_HTML_TEXT_LIGHT_ON_DARK_BACKGROUND.has(color),
  ].every(Boolean);
}

function katanaDrawioHasExplicitHtmlTextFontColor(style) {
  const color = katanaDrawioColorKey(katanaDrawioStyleValue(style, "fontColor"));
  return !["", "default"].includes(color);
}

function katanaDrawioHtmlTextUsesDarkBackground(style) {
  return [katanaDrawioHtmlTextUsesTransparentFill(style), katanaDrawioIsTextShapeStyle(style)].some(
    Boolean,
  );
}

function katanaDrawioHtmlTextUsesTransparentFill(style) {
  return ["", "none"].includes(katanaDrawioColorKey(katanaDrawioStyleValue(style, "fillColor")));
}

function katanaDrawioHtmlTextAdaptiveColor(color) {
  const adaptiveColor = [
    katanaDrawioIsDarkMode(),
    katanaDrawioCanUseAdaptiveSourceColor(color),
  ].every(Boolean)
    ? katanaDrawioAdaptiveDarkColor(color)
    : "";
  return (
    katanaDrawioColorMapForTheme().get(katanaDrawioColorKey(color)) ||
    katanaDrawioColorMapForTheme().get(katanaDrawioColorKey(adaptiveColor)) ||
    adaptiveColor ||
    undefined
  );
}

function katanaDrawioCanUseAdaptiveSourceColor(color) {
  return [
    katanaDrawioParsedColor(katanaDrawioColorKey(color)),
    typeof katanaDrawioMxUtils()?.getLightDarkColor === "function",
  ].every(Boolean);
}

function katanaDrawioAdaptiveDarkColor(color) {
  const value = katanaDrawioColorKey(color);
  return katanaDrawioOfficialDarkColor(value) || katanaDrawioFallbackDarkColor(value);
}

const KATANA_DRAWIO_HTML_TEXT_TOP_PADDING = 8;
const KATANA_DRAWIO_HTML_TEXT_BOTTOM_PADDING = 3;
const KATANA_DRAWIO_HTML_TEXT_LEFT_PADDING = 1;

const KATANA_DRAWIO_HTML_TEXT_TOP_BY_ALIGNMENT = new Map([
  ["top", katanaDrawioTopHtmlTextTop],
  ["middle", katanaDrawioMiddleHtmlTextTop],
  ["bottom", katanaDrawioBottomHtmlTextTop],
]);

const KATANA_DRAWIO_HTML_TEXT_ALIGN_ITEMS = new Map([
  ["top", "flex-start"],
  ["middle", "center"],
  ["bottom", "flex-end"],
]);

const KATANA_DRAWIO_HTML_TEXT_JUSTIFY_CONTENT = new Map([
  ["left", "flex-start"],
  ["center", "center"],
  ["right", "flex-end"],
]);

const KATANA_DRAWIO_HTML_TEXT_DARK_COLOR = new Map([
  ["#000000", "light-dark(#000000, #ffffff)"],
  ["default", "light-dark(#000000, #ffffff)"],
]);
const KATANA_DRAWIO_HTML_TEXT_LIGHT_ON_DARK_BACKGROUND = new Set(["#000000", "#ffffff", "default"]);

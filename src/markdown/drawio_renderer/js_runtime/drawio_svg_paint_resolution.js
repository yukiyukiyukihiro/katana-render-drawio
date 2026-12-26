function katanaNormalizeDrawioColorAttribute(element, name) {
  if (element.getAttribute(katanaDrawioLightDarkAttributeName(name)) === "true") {
    return;
  }
  const color = element.getAttribute(name);
  if (color) {
    element.setAttribute(name, katanaDrawioResolvedAttributeColor(element, name, color));
  }
}

function katanaDrawioResolvedAttributeColor(element, name, color) {
  return katanaDrawioShouldResolveTextColor(element, name)
    ? katanaDrawioResolvedTextColor(color)
    : katanaDrawioResolvedColor(element, name, color);
}

function katanaDrawioShouldResolveTextColor(element, name) {
  return [element.localName === "text", name === "fill"].every(Boolean);
}

function katanaDrawioResolvedColor(element, name, color) {
  return (
    katanaDrawioPaintServerPassthrough(color) ||
    katanaDrawioResolvedNonPaintColor(element, name, color)
  );
}

function katanaDrawioPaintServerPassthrough(color) {
  return katanaDrawioIsPaintServer(color) ? color : "";
}

function katanaDrawioResolvedNonPaintColor(element, name, color) {
  const value = katanaDrawioColorKey(color);
  return (
    katanaDrawioSystemColor(value) ||
    katanaDrawioStencilPlaceholderColor(element, name, value) ||
    katanaDrawioShapeMappedColor(element, name, value) ||
    katanaDrawioContextMappedColor(element, name, value) ||
    katanaDrawioLightDarkExactColor(value) ||
    katanaDrawioThemeMappedColor(element, name, value)
  );
}

function katanaDrawioSystemColor(value) {
  return value === "accentcolor" ? "rgb(0, 117, 255)" : "";
}

function katanaDrawioLightDarkExactColor(value) {
  const colors = KATANA_DRAWIO_LIGHT_DARK_COLORS.get(value);
  return colors?.[Number(katanaDrawioIsDarkMode())] ?? "";
}

function katanaDrawioThemeMappedColor(element, name, value) {
  return (
    katanaDrawioColorMapForTheme().get(value) ||
    katanaDrawioFallbackThemeColor(element, name, value) ||
    value
  );
}

function katanaDrawioContextMappedColor(element, name, value) {
  return [
    katanaDrawioContextOriginalColor(element, name, value),
    katanaDrawioContextColorMapForTheme().get(katanaDrawioContextColorKey(element, name, value)),
  ]
    .filter(Boolean)
    .concat([""])[0];
}

function katanaDrawioShapeMappedColor(element, name, value) {
  return [katanaDrawioShapeColorMap(element).get(`${name}|${value}`)]
    .filter(Boolean)
    .concat([""])[0];
}

function katanaDrawioShapeColorMap(element) {
  return KATANA_DRAWIO_SHAPE_COLOR_MAPS[Number(katanaDrawioIsAws3dElement(element))];
}

function katanaDrawioIsAws3dElement(element) {
  return [
    katanaDrawioIsDarkMode(),
    katanaDrawioElementCellShape(element).startsWith("mxgraph.aws3d."),
  ].every(Boolean);
}

function katanaDrawioColorMapForTheme() {
  return KATANA_DRAWIO_COLOR_BY_THEME[Number(katanaDrawioIsDarkMode())];
}

function katanaDrawioContextColorMapForTheme() {
  return KATANA_DRAWIO_CONTEXT_COLOR_BY_THEME[Number(katanaDrawioIsDarkMode())];
}

function katanaDrawioColorKey(color) {
  return String(color).trim().toLowerCase();
}

function katanaDrawioContextColorKey(element, name, value) {
  return [element.tagName, name, value].map(katanaDrawioColorKey).join("|");
}

function katanaDrawioIsDarkMode() {
  return globalThis.__katanaDrawioRequest?.dark_mode === true;
}

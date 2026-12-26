const KATANA_DRAWIO_EXTERNAL_IMAGE_EXPORT_BOTTOM_PADDING = 11;
const KATANA_DRAWIO_SHADOW_EXPORT_RIGHT_PADDING = 10;
const KATANA_DRAWIO_SHADOW_EXPORT_BOTTOM_PADDING = 11;
const KATANA_DRAWIO_DEVICE_SHADOW_EXPORT_BOTTOM_PADDING = 7;
const KATANA_DRAWIO_SOURCE_TOP_PADDING_LIMIT = 12;
const KATANA_DRAWIO_PAINT_EDGE_TOLERANCE = 2;

function katanaRemoveOversizedDrawioLabelBackgrounds(svg) {
  const sourceGeometry = new Map(
    katanaDrawioAllSourceGeometryEntries().map((entry) => [entry.id, entry]),
  );
  Array.from(svg.querySelectorAll("rect"))
    .filter((rect) => !katanaDrawioIsSourceShapeRect(rect, sourceGeometry))
    .filter(
      (rect) =>
        katanaIsDrawioTextLabelBackground(rect) || katanaIsDrawioPageSizedLabelBackground(rect),
    )
    .forEach(katanaRemoveDrawioNode);
}

function katanaDrawioIsSourceShapeRect(rect, sourceGeometry) {
  const entry = sourceGeometry.get(katanaDrawioElementCellId(rect));
  const width = Number(rect.getAttribute("width"));
  const height = Number(rect.getAttribute("height"));
  return Boolean(
    entry?.vertex &&
      !entry.edge &&
      Math.abs(entry.width - width) < 0.01 &&
      Math.abs(entry.height - height) < 0.01,
  );
}

function katanaRemoveDrawioNode(node) {
  node.parentNode?.removeChild(node);
}

function katanaIsDrawioPageSizedLabelBackground(rect) {
  return [
    katanaDrawioColorValue(rect, "fill") === "#ffffff",
    rect.getAttribute("stroke") === "none",
    katanaDrawioNodeWidth(rect) > katanaDrawioSvgBox(rect.ownerSVGElement).width * 0.5,
    katanaDrawioRectBelongsToSourceLabel(rect),
  ].every(Boolean);
}

function katanaDrawioRectBelongsToSourceLabel(rect) {
  const id = katanaDrawioElementCellId(rect);
  return katanaDrawioSourceLabelEntries().some((entry) => entry.id === id);
}

function katanaIsDrawioTextLabelBackground(rect) {
  return [
    katanaDrawioColorValue(rect, "fill") === "#ffffff",
    rect.getAttribute("stroke") === "none",
    katanaDrawioNodeWidth(rect) > 16,
    katanaHasDrawioTextSibling(rect),
    !katanaDrawioIsEdgeLabelBackground(rect),
  ].every(Boolean);
}

function katanaDrawioIsEdgeLabelBackground(rect) {
  const id = katanaDrawioElementCellId(rect);
  return [
    katanaDrawioIsHtmlClassDiagramSource(),
    katanaDrawioSourceLabelEntries().some((entry) => entry.id === id && entry.edge),
  ].every(Boolean);
}

function katanaHasDrawioTextSibling(rect) {
  return Array.from(rect.parentNode?.querySelectorAll("text") ?? []).length > 0;
}

function katanaDrawioColorValue(node, name) {
  return String(node.getAttribute(name) ?? "").toLowerCase();
}

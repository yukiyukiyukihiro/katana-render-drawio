const KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT = 12;
function katanaDrawioSourceContentBox(svg) {
  return katanaDrawioSourceCropBox(svg, katanaDrawioSourceGeometryEntries());
}
function katanaDrawioSourcePaintBox(svg) {
  const entries = katanaDrawioSourceGeometryEntries();
  const offset = katanaDrawioSourceCropOffset(svg, entries);
  if (!offset) {
    return null;
  }
  const sourceBox = katanaDrawioSourceCropBox(svg, entries);
  const paintBox = katanaDrawioOutwardUnionBox(
    entries.map((entry) => katanaDrawioSourcePaintEntryBox(entry, offset)),
  );
  return [sourceBox, paintBox].every(Boolean)
    ? {
        x: katanaDrawioSourcePaintOrigin(sourceBox.x),
        y: sourceBox.y,
        width: paintBox.width,
        height: paintBox.height,
      }
    : null;
}
function katanaDrawioSourcePaintOrigin(value) {
  return value > 0 && value <= KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT ? 0 : value;
}
function katanaDrawioSourcePaintEntryBox(entry, offset) {
  const strokeRadius = katanaDrawioSourceGeometryStrokeWidth(entry) / 2;
  return {
    x: entry.x + offset.x - strokeRadius,
    y: entry.y + offset.y - strokeRadius,
    width: entry.width + strokeRadius * 2,
    height: entry.height + strokeRadius * 2,
  };
}
function katanaDrawioSourceGeometryStrokeWidth(entry) {
  const style = KATANA_DRAWIO_SOURCE_CELL_STYLE_CACHE.get(entry.id) ?? new Map();
  if (!katanaDrawioSourceGeometryHasStroke(style)) {
    return 0;
  }
  const width = Number(style.get("strokeWidth") ?? 1);
  return Number.isFinite(width) && width > 0 ? width : 1;
}
function katanaDrawioSourceGeometryHasStroke(style) {
  if (katanaDrawioColorKey(style.get("strokeColor")) === "none") {
    return false;
  }
  return [style.has("text"), style.get("shape") === "text"].some(Boolean)
    ? style.has("strokeColor")
    : true;
}
function katanaDrawioOutwardUnionBox(boxes) {
  if (boxes.length === 0) {
    return null;
  }
  const left = Math.floor(Math.min(...boxes.map((box) => box.x)));
  const top = Math.floor(Math.min(...boxes.map((box) => box.y)));
  const right = Math.ceil(Math.max(...boxes.map(katanaDrawioBoxRight)));
  const bottom = Math.ceil(Math.max(...boxes.map(katanaDrawioBoxBottom)));
  return { x: left, y: top, width: right - left, height: bottom - top };
}
function katanaDrawioSourceMinimumTop() {
  const entries = katanaDrawioSourceGeometryEntries();
  return entries.length === 0 ? Number.NaN : Math.min(...entries.map((entry) => entry.y));
}

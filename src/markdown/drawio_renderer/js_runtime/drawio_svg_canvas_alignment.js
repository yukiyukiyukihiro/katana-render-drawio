function katanaPadDrawioSvgForExportTopPadding(svg, contentCropApplied) {
  const box = katanaDrawioSvgBox(svg);
  const overflowPadding = [
    !contentCropApplied,
    katanaDrawioSourceIsDeviceTemplate(),
    katanaDrawioSourceHasPageBounds(),
    katanaDrawioRawRequestSource().includes("<mxfile"),
    katanaDrawioSourceMinimumTop() >= 0,
    katanaDrawioSourcePageScale() === 1,
  ].every(Boolean)
    ? katanaDrawioSignificantOverflow(box.y - katanaDrawioContentBox(svg).y)
    : 0;
  if (overflowPadding <= 0) return;
  katanaTranslateDrawioContent(svg, { x: 0, y: -overflowPadding });
  const height = box.height + overflowPadding;
  svg.setAttribute("viewBox", `${box.x} ${box.y} ${box.width} ${height}`);
  svg.setAttribute("height", `${height}px`);
}

function katanaNormalizeDrawioScaledWaypointTimelineCanvas(svg) {
  const source = katanaDrawioRequestSource();
  const model = source.match(/<mxGraphModel\b[^>]*>/)?.[0] ?? "";
  const pageScale = Number(model.match(/\bpageScale="([^"]+)"/)?.[1] ?? 1);
  if (
    ![
      source.includes("shape=cube;"),
      source.includes("shape=waypoint;"),
      Number.isFinite(pageScale),
      pageScale > 1,
    ].every(Boolean)
  ) {
    return;
  }
  const box = katanaDrawioSvgBox(svg);
  const width = box.width + 1;
  const height = box.height + Math.round(KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT * pageScale);
  svg.setAttribute("viewBox", `${box.x} ${box.y} ${width} ${height}`);
  svg.setAttribute("width", `${width}px`);
  svg.setAttribute("height", `${height}px`);
}

function katanaNormalizeDrawioFishboneCanvas(svg) {
  const source = katanaDrawioRequestSource();
  if (![katanaDrawioSourceHasRotatedShapes(), source.includes('value="PROBLEM"')].every(Boolean)) {
    return;
  }
  const box = katanaDrawioSvgBox(svg);
  const rightPadding = 14;
  const height = Math.max(1, box.height - 1);
  svg.setAttribute("viewBox", `${box.x} ${box.y} ${box.width + rightPadding} ${height}`);
  svg.setAttribute("width", `${box.width + rightPadding}px`);
  svg.setAttribute("height", `${height}px`);
}

function katanaNormalizeDrawioNetworkStencilCanvas(svg) {
  if (!katanaDrawioRequestSource().includes("mxgraph.networks.")) {
    return;
  }
  const box = katanaDrawioSvgBox(svg);
  const renderedBottom = Math.ceil(katanaDrawioBoxBottom(katanaDrawioContentBox(svg)) - box.y);
  const denseExportEdge = Number(katanaDrawioSourceCellCount() >= 100);
  katanaSetDrawioCanvasHeight(svg, box, Math.min(box.height - denseExportEdge, renderedBottom));
}

function katanaDrawioSourceCellCount() {
  return (katanaDrawioRequestSource().match(/<mxCell\b/g) ?? []).length;
}

function katanaNormalizeDrawioAwsTemplateCanvas(svg) {
  if (!katanaDrawioIsDeviceAwsTemplateSource()) {
    return;
  }
  const box = katanaDrawioSvgBox(svg);
  const contentBox = katanaDrawioContentBox(svg);
  if (katanaDrawioContentFillsPageCanvas(contentBox, box)) {
    const width = Math.ceil(Math.max(box.width, katanaDrawioBoxRight(contentBox)));
    const height = Math.ceil(Math.max(box.height, katanaDrawioBoxBottom(contentBox)));
    svg.setAttribute("viewBox", `${box.x} ${box.y} ${width} ${height}`);
    svg.setAttribute("width", `${width}px`);
    svg.setAttribute("height", `${height}px`);
    return;
  }
  const sourceBox = katanaDrawioSourceContentBox(svg);
  if (!sourceBox) {
    return;
  }
  katanaSetDrawioCanvasHeight(svg, box, sourceBox.height + 1);
}

function katanaAlignDrawioScaledFullPageBottom(svg) {
  const box = katanaDrawioSvgBox(svg);
  const sourcePaintBox = katanaDrawioSourcePaintBox(svg);
  if (!sourcePaintBox) {
    return;
  }
  if (
    ![
      katanaDrawioSourceIsDeviceTemplate(),
      katanaDrawioSourceHasPageBounds(),
      katanaDrawioSourcePageScale() > 1,
      sourcePaintBox.y > 0,
      Math.abs(sourcePaintBox.x - box.x) <= Number.EPSILON,
      Math.abs(katanaDrawioBoxRight(sourcePaintBox) - katanaDrawioBoxRight(box)) <= Number.EPSILON,
      Math.abs(katanaDrawioBoxBottom(sourcePaintBox) - katanaDrawioBoxBottom(box)) <=
        Number.EPSILON,
      katanaDrawioBoxBottom(katanaDrawioContentBox(svg)) > katanaDrawioBoxBottom(box),
    ].every(Boolean)
  ) {
    return;
  }
  katanaTranslateDrawioContent(svg, { x: 0, y: 1 });
}

function katanaDrawioHasDarkCubePageTop() {
  return [
    katanaDrawioSourceHasPageBounds(),
    /<mxGraphModel\b[^>]*\bbackground="#1A1A1A"/i.test(katanaDrawioRequestSource()),
    katanaDrawioRequestSource().includes("shape=cube;"),
  ].every(Boolean);
}

function katanaDrawioAppliedLeftPadding() {
  return Number(globalThis.__katanaDrawioAppliedLeftPadding ?? 0);
}

function katanaAlignDrawioPageSvgToSourceOrigin(svg) {
  if (!katanaDrawioSourceHasPageBounds()) {
    return false;
  }
  if (!katanaDrawioShouldAlignPageSourceOrigin()) {
    return false;
  }
  const entries = katanaDrawioSourceVertexGeometryEntries();
  const sourceBox = katanaDrawioUnionBox(entries);
  const origin = katanaDrawioMeasuredSourceOrigin(svg, entries);
  if (!katanaCanAlignDrawioPageSourceOrigin(sourceBox, origin)) {
    return false;
  }
  const offset = sourceBox.x - origin.x;
  const box = katanaDrawioSvgBox(svg);
  const width = Math.max(1, Math.round(box.width - offset));
  katanaTranslateDrawioContent(svg, { x: offset, y: 0 });
  svg.setAttribute("viewBox", `${box.x} ${box.y} ${width} ${box.height}`);
  svg.setAttribute("width", `${width}px`);
  return true;
}

function katanaDrawioShouldAlignPageSourceOrigin() {
  return [
    katanaDrawioSourceIsDeviceTemplate(),
    katanaDrawioSourceHasPageBounds(),
    katanaDrawioSourceHasTransparentPageBackground(),
    katanaDrawioSourceModelCount() === 1,
    katanaDrawioSourcePageScale() === 1,
    katanaDrawioSourceIncludesImageShape(),
  ].every(Boolean);
}

function katanaDrawioSourcePageScale() {
  const match = katanaDrawioRequestSource().match(/<mxGraphModel\b[^>]*\bpageScale="([^"]+)"/);
  return match ? Number(match[1]) : 1;
}

function katanaDrawioSourceIncludesImageShape() {
  return /(?:^|[;"])shape=image(?:;|")/.test(katanaDrawioRequestSource());
}

function katanaCanAlignDrawioPageSourceOrigin(sourceBox, origin) {
  return [
    sourceBox,
    origin,
    Number.isFinite(sourceBox?.x),
    Number.isFinite(origin?.x),
    sourceBox?.x > 0,
    sourceBox?.x - origin?.x > KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT,
  ].every(Boolean);
}

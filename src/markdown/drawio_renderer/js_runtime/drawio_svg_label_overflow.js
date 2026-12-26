function katanaPadDrawioSvgForSourceLabelOverflow(svg) {
  const box = katanaDrawioSvgBox(svg);
  const contentBox = katanaDrawioOverflowPaintBox(svg) ?? katanaDrawioEmptyContentBox();
  const overflowBox = katanaDrawioUnionBox(
    [contentBox, katanaDrawioPlainSourceLabelBox(svg)].filter(Boolean),
  );
  const sourcePadding = katanaDrawioSourceLeftLabelPadding(svg);
  const useRenderedOverflow = [
    !katanaDrawioRawRequestSource().includes("<mxfile"),
    katanaDrawioSourceDisablesPageBounds(),
    /<mxGraphModel\b[^>]*\bpageScale="(?!1(?:\.0+)?")[^"]+"/.test(katanaDrawioRequestSource()),
  ].some(Boolean);
  const leftPadding = Math.max(
    [sourcePadding > 0, contentBox.x < sourcePadding / 2].every(Boolean) ? sourcePadding : 0,
    useRenderedOverflow ? katanaDrawioSignificantOverflow(box.x - overflowBox.x) : 0,
  );
  const rightPadding = useRenderedOverflow
    ? katanaDrawioSignificantOverflow(katanaDrawioBoxRight(overflowBox) - katanaDrawioBoxRight(box))
    : 0;
  if ([leftPadding, rightPadding].some((padding) => padding > 0)) {
    katanaApplyDrawioHorizontalPadding(svg, leftPadding, rightPadding);
  }
}

function katanaPadDrawioPageSvgForLabelOverflow(svg) {
  if (
    ![
      katanaDrawioSourceIsDeviceTemplate(),
      katanaDrawioSourceHasPageBounds(),
      katanaDrawioRawRequestSource().includes("<mxfile"),
    ].every(Boolean)
  ) {
    return;
  }
  const box = katanaDrawioSvgBox(svg);
  const overflowBox = katanaDrawioUnionBox(
    [katanaDrawioOverflowPaintBox(svg), katanaDrawioPlainSourceLabelBox(svg)].filter(Boolean),
  );
  const leftPadding = katanaDrawioPageLabelOverflowPadding(box.x - overflowBox.x);
  const model = katanaDrawioRequestSource().match(/<mxGraphModel\b[^>]*>/)?.[0] ?? "";
  const rightPadding = !/\bbackground=/.test(model)
    ? katanaDrawioPageLabelOverflowPadding(
        katanaDrawioBoxRight(overflowBox) - katanaDrawioBoxRight(box),
      )
    : 0;
  if ([leftPadding, rightPadding].some((padding) => padding > 0)) {
    katanaApplyDrawioHorizontalPadding(svg, leftPadding, rightPadding);
  }
}

function katanaDrawioOverflowPaintBox(svg) {
  return katanaDrawioUnionBox(
    katanaDrawioContentElements(svg)
      .filter((element) => !katanaDrawioHasEquivalentHtmlAlternative(element))
      .map(katanaDrawioElementBox)
      .filter(katanaDrawioHasArea),
  );
}

function katanaDrawioPageLabelOverflowPadding(value) {
  const padding = katanaDrawioSignificantOverflow(value);
  return padding > 0 ? Math.ceil(padding * 1.15) : 0;
}

function katanaDrawioPlainSourceLabelBox(svg) {
  const ids = new Set(
    katanaDrawioSourceLabelEntries()
      .filter((entry) => !/<[^>]+>/.test(entry.value))
      .map((entry) => entry.id),
  );
  return katanaDrawioUnionBox(
    Array.from(svg.querySelectorAll("text"))
      .filter((text) => ids.has(katanaDrawioContentCellGroup(text)?.getAttribute("data-cell-id")))
      .map(katanaDrawioElementBox)
      .filter(katanaDrawioHasArea),
  );
}

function katanaDrawioSignificantOverflow(value) {
  return value > KATANA_DRAWIO_PAINT_EDGE_TOLERANCE ? Math.ceil(value) : 0;
}

function katanaDrawioSourceLeftLabelPadding(svg) {
  if (!katanaDrawioRequestSource().includes("mxgraph.aws")) {
    return 0;
  }
  return Math.ceil(
    Math.max(
      0,
      ...katanaDrawioSourceLabelEntries()
        .filter(katanaDrawioIsLeftSourceLabel)
        .filter((entry) => !katanaDrawioCellHasRenderedLabel(svg, entry.id))
        .map(katanaDrawioSourceLabelWidth),
    ),
  );
}

function katanaDrawioCellHasRenderedLabel(svg, id) {
  const group = katanaDrawioCellGroup(svg, id);
  return [group?.querySelector("text"), group?.querySelector("foreignObject")].some(Boolean);
}

function katanaDrawioIsLeftSourceLabel(entry) {
  return katanaDrawioStyleValue(entry.style, "labelPosition") === "left";
}

function katanaDrawioSourceLabelWidth(entry) {
  const fontSize = katanaDrawioFontSize(entry.style);
  return Math.max(
    0,
    ...katanaDrawioTextLines(entry.label).map((line) => {
      return String(line).trim().length * fontSize * 0.5;
    }),
  );
}

function katanaApplyDrawioHorizontalPadding(svg, leftPadding, rightPadding) {
  const box = katanaDrawioSvgBox(svg);
  globalThis.__katanaDrawioAppliedLeftPadding = leftPadding;
  if (leftPadding > 0) {
    katanaTranslateDrawioContent(svg, { x: -leftPadding, y: 0 });
  }
  const width = box.width + leftPadding + rightPadding;
  svg.setAttribute("viewBox", `0 0 ${width} ${box.height}`);
  svg.setAttribute("width", `${width}px`);
}

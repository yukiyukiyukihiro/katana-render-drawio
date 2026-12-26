function katanaPadDrawioSvgForTextBottomOverflow(svg, pageSourceOriginAligned) {
  const box = katanaDrawioSvgBox(svg);
  const renderedBottom = katanaDrawioBoxBottom(katanaDrawioContentBox(svg));
  if (
    !pageSourceOriginAligned &&
    renderedBottom <= katanaDrawioBoxBottom(box) + KATANA_DRAWIO_PAINT_EDGE_TOLERANCE
  ) {
    return;
  }
  const bottom = Math.ceil(
    Math.max(
      box.y + box.height,
      katanaDrawioRequestSource().includes("mxgraph.cisco") ? renderedBottom : box.y + box.height,
      ...katanaDrawioTextBottomEstimates(svg),
      ...katanaDrawioHtmlTextBottomEstimates(svg),
    ),
  );
  const height = bottom - box.y;
  if (height <= box.height) {
    return;
  }
  svg.setAttribute("viewBox", `${box.x} ${box.y} ${box.width} ${height}`);
  svg.setAttribute("height", `${height}px`);
}

function katanaDrawioTextBottomEstimates(svg) {
  return Array.from(svg.querySelectorAll("text"))
    .filter(katanaDrawioTextNeedsBottomEstimate)
    .map(katanaDrawioTextBottomEstimate)
    .filter(Number.isFinite);
}

function katanaDrawioTextBottomEstimate(text) {
  if (text.querySelectorAll("tspan").length > 1) {
    const box = katanaDrawioElementBox(text);
    const bottom = katanaDrawioBoxBottom(box);
    if (Number.isFinite(bottom)) {
      return bottom;
    }
  }
  const baselines = Array.from(text.querySelectorAll("tspan"))
    .map((tspan) => Number(tspan.getAttribute("y")))
    .filter(Number.isFinite);
  const baseline = Math.max(Number(text.getAttribute("y")) || 0, ...baselines);
  return baseline + katanaDrawioInheritedFontSize(text) + 3;
}

function katanaDrawioTextNeedsBottomEstimate(text) {
  if (katanaDrawioHasEquivalentHtmlAlternative(text)) {
    return false;
  }
  const group = katanaDrawioContentCellGroup(text);
  const hasMultipleNativeLines = text.querySelectorAll("tspan").length > 1;
  if (hasMultipleNativeLines) {
    return true;
  }
  return ![
    group?.querySelector("foreignObject"),
    katanaDrawioCellHasCompleteNativeText(group),
  ].every(Boolean);
}

function katanaDrawioHasEquivalentHtmlAlternative(text) {
  if (text.localName !== "text") {
    return false;
  }
  const parent = text.parentNode;
  if (parent?.localName !== "switch") {
    return false;
  }
  const foreignObject = Array.from(parent.children).find(
    (child) => child.localName === "foreignobject",
  );
  // WHY: span/brを含むHTMLはネイティブのrich-label経路で描画されるため、
  // 代替SVG文字列の仮折返しを実際の描画範囲へ加算しない。
  if (!foreignObject?.querySelector("span, br")) {
    return false;
  }
  const normalize = (value) => String(value ?? "").replace(/\s+/gu, "");
  const html = normalize(foreignObject.textContent);
  return html.length > 0 && html === normalize(text.textContent);
}

function katanaDrawioHtmlTextBottomEstimates(svg) {
  return Array.from(svg.querySelectorAll("foreignObject"))
    .filter(katanaDrawioHtmlTextNeedsBottomEstimate)
    .map(katanaDrawioHtmlTextBottomEstimate)
    .filter(Number.isFinite);
}

function katanaDrawioHtmlTextNeedsBottomEstimate(foreignObject) {
  const group = katanaDrawioContentCellGroup(foreignObject);
  return !katanaDrawioCellHasCompleteNativeText(group);
}

function katanaDrawioCellHasCompleteNativeText(group) {
  const id = group?.getAttribute("data-cell-id");
  const entry = katanaDrawioSourceLabelEntries().find((candidate) => candidate.id === id);
  if (!group || !entry) {
    return false;
  }
  const content = katanaDrawioCellLocalElements(group, "text")
    .map((text) => String(text.textContent ?? ""))
    .join(" ");
  return katanaDrawioTextLines(entry.label)
    .map((line) => line.trim())
    .filter(Boolean)
    .every((line) => content.includes(line));
}

function katanaDrawioHtmlTextBottomEstimate(foreignObject) {
  return (
    katanaDrawioHtmlTextOuterTop(foreignObject) +
    katanaDrawioHtmlTextContentFontSize(foreignObject) +
    3
  );
}

function katanaDrawioHtmlTextOuterTop(foreignObject) {
  return [...Array.from(foreignObject.querySelectorAll("div"))]
    .map((div) =>
      katanaDrawioStylePropertyValue(String(div.getAttribute("style") ?? ""), "padding-top"),
    )
    .filter(Boolean)
    .map(katanaDrawioCssPixels)
    .filter(Number.isFinite)
    .concat([Number.NaN])[0];
}

function katanaDrawioHtmlTextContentFontSize(foreignObject) {
  return [...Array.from(foreignObject.querySelectorAll("div"))]
    .filter((div) => div.getAttribute("data-katana-drawio-html-text") === "content")
    .map((div) =>
      katanaDrawioStylePropertyValue(String(div.getAttribute("style") ?? ""), "font-size"),
    )
    .filter(Boolean)
    .map(katanaDrawioCssPixels)
    .filter(Number.isFinite)
    .concat([Number.NaN])[0];
}

function katanaDrawioInheritedFontSize(node) {
  return [
    katanaDrawioElementCellFontSize(node),
    ...katanaDrawioElementAncestors(node).map(katanaDrawioNodeFontSize),
  ]
    .filter(Number.isFinite)
    .concat([0])[0];
}

function katanaDrawioElementCellFontSize(node) {
  return Number(katanaDrawioElementCellStyleValue(node, "fontSize"));
}

function katanaDrawioNodeFontSize(node) {
  return katanaDrawioCssPixels(node?.getAttribute?.("font-size"));
}

const KATANA_DRAWIO_CROP_BOX_READERS = [
  (svg) => katanaDrawioPreferredContentBox(svg),
  (svg) => katanaDrawioMeasuredContentBox(svg),
];

function katanaDrawioMeasuredContentBox(svg) {
  return katanaDrawioUnionBox(
    [katanaDrawioContentBox(svg), katanaDrawioPreferredSourceBox(svg)].filter(Boolean),
  );
}

function katanaDrawioPreferredContentBox(svg) {
  const sourceBox = katanaDrawioSourceBoxWithLeftLabelPadding(katanaDrawioPreferredSourceBox(svg));
  const contentBox = katanaDrawioContentBox(svg);
  if (
    katanaDrawioSourceDisablesPageBounds() &&
    katanaDrawioTextOverflowsSourceBox(svg, sourceBox)
  ) {
    return contentBox;
  }
  return katanaDrawioCanUseSourceContentBox(sourceBox) ? sourceBox : katanaDrawioContentBox(svg);
}

function katanaDrawioSourceBoxWithLeftLabelPadding(box) {
  const padding = katanaDrawioAppliedLeftPadding();
  return box && padding > 0
    ? {
        x: box.x - padding,
        y: box.y,
        width: box.width + padding,
        height: box.height,
      }
    : box;
}

function katanaDrawioPreferredSourceBox(svg) {
  return katanaDrawioUsesDevicePageContentCrop()
    ? katanaDrawioSourcePaintBox(svg)
    : katanaDrawioSourceContentBox(svg);
}

function katanaDrawioTextOverflowsSourceBox(svg, sourceBox) {
  if (!katanaDrawioCanUseSourceContentBox(sourceBox)) {
    return false;
  }
  return katanaDrawioContentElements(svg)
    .filter((element) => element.localName === "text")
    .map(katanaDrawioElementBox)
    .some((box) => katanaDrawioBoxOverflowsSourceBox(box, sourceBox));
}

function katanaDrawioBoxOverflowsSourceBox(box, sourceBox) {
  return [
    box.x < sourceBox.x,
    box.y < sourceBox.y,
    katanaDrawioBoxRight(box) > katanaDrawioBoxRight(sourceBox),
    katanaDrawioBoxBottom(box) > katanaDrawioBoxBottom(sourceBox),
  ].some(Boolean);
}

function katanaDrawioCanUseSourceContentBox(box) {
  return [
    box,
    Number.isFinite(box?.x),
    Number.isFinite(box?.y),
    box?.width > 0,
    box?.height > 0,
  ].every(Boolean);
}

function katanaDrawioShouldMeasureRenderedContent(svg) {
  return [
    katanaDrawioRequestSource().includes("mxgraph.aws3d."),
    katanaDrawioIsAwsSaasSource(),
    katanaDrawioRequestSource().includes("mxgraph.aws"),
    katanaDrawioNeedsMeasuredContentBox(svg),
  ].some(Boolean);
}

function katanaDrawioNeedsMeasuredContentBox(svg) {
  if (!katanaDrawioSourceIsDeviceTemplate()) {
    return false;
  }
  const sourceBox = katanaDrawioSourceContentBox(svg);
  const contentBox = katanaDrawioContentBox(svg);
  if (!sourceBox) {
    return true;
  }
  return [
    sourceBox,
    contentBox,
    sourceBox.width > 0,
    contentBox.width > 0,
    [contentBox.width > sourceBox.width * 1.03, contentBox.height > sourceBox.height * 1.03].some(
      Boolean,
    ),
  ].every(Boolean);
}

function katanaDrawioContentBox(svg) {
  return katanaDrawioOptionalContentBox(svg) ?? katanaDrawioEmptyContentBox();
}

function katanaDrawioOptionalContentBox(svg) {
  const boxes = katanaDrawioContentElements(svg).map(katanaDrawioElementBox);
  return katanaDrawioUnionBox(boxes.filter(katanaDrawioHasArea));
}

function katanaDrawioContentElements(svg) {
  return katanaDrawioContentTagNames()
    .flatMap((tagName) => Array.from(svg.querySelectorAll(tagName)))
    .filter((element) => !katanaShouldIgnoreDrawioContentElement(element));
}

function katanaDrawioContentTagNames() {
  return ["rect", "path", "ellipse", "circle", "line", "polygon", "polyline", "image", "text"];
}

function katanaShouldIgnoreDrawioContentElement(element) {
  return [
    katanaIsWrappedDrawioHtmlFallbackText(element),
    katanaDrawioElementAncestors(element).some((ancestor) => ancestor.localName === "defs"),
  ].some(Boolean);
}

function katanaIsWrappedDrawioHtmlFallbackText(element) {
  const style = katanaDrawioSourceStyleForElement(element);
  return [
    element.localName === "text",
    style.get("whiteSpace") === "wrap",
    Boolean(katanaDrawioContentCellGroup(element)?.querySelector("foreignObject")),
  ].every(Boolean);
}

function katanaDrawioContentCellGroup(element) {
  return katanaDrawioElementAncestors(element)
    .filter((node) => node.getAttribute?.("data-cell-id"))
    .concat([null])[0];
}

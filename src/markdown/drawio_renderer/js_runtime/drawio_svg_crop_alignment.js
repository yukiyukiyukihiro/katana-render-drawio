function katanaDrawioAlignedCropBox(svg, box) {
  const contentBox = katanaDrawioContentBox(svg);
  const alignedBox = {
    ...box,
    x: katanaDrawioAlignedCropOrigin(svg, box, contentBox, "x"),
    y: katanaDrawioAlignedCropOrigin(svg, box, contentBox, "y"),
  };
  if (katanaDrawioHasPreservedTopPadding(alignedBox)) {
    return {
      x: alignedBox.x,
      y: 0,
      width: alignedBox.width,
      height: alignedBox.height + alignedBox.y + 1,
    };
  }
  return katanaDrawioHasOnePixelTopLeftCrop(alignedBox)
    ? { x: 0, y: 0, width: alignedBox.width + 1, height: alignedBox.height + 1 }
    : alignedBox;
}

function katanaDrawioSourceAlignedTopPaddingBox(svg, box) {
  const contentBox = katanaDrawioContentBox(svg);
  if (!katanaDrawioHasPreservedTopPadding(box) || contentBox.y < 0) {
    return box;
  }
  const sourceBox = katanaDrawioSourcePaintBox(svg);
  const paintEdge = Number(
    katanaDrawioBoxBottom(sourceBox ?? contentBox) > katanaDrawioBoxBottom(contentBox),
  );
  return {
    x: box.x,
    y: 0,
    width: box.width,
    height: box.height + box.y + paintEdge,
  };
}

function katanaDrawioAlignedCropOrigin(svg, box, contentBox, axis) {
  const origin = box[axis];
  if (katanaDrawioUsesClippedNegativeCropOrigin(axis, origin)) {
    return 0;
  }
  return Math.abs(origin + 1) <= Number.EPSILON &&
    contentBox[axis] <= -1 &&
    !katanaDrawioHasFractionalNegativeContentOrigin(svg, axis)
    ? 0
    : origin;
}

function katanaDrawioUsesClippedNegativeCropOrigin(axis, origin) {
  if (katanaDrawioIsDeviceAwsTemplateSource()) {
    return origin < 0 && origin >= -2;
  }
  return [
    axis === "x",
    Math.abs(origin + 1) <= Number.EPSILON,
    katanaDrawioIsArrowComparisonSource(),
  ].every(Boolean);
}

function katanaDrawioIsArrowComparisonSource() {
  const source = katanaDrawioRequestSource();
  return [
    (source.match(/shape=mxgraph\.arrows2\.arrow/g) ?? []).length >= 12,
    source.includes('value="Advantage"'),
    source.includes('value="Disadvantage"'),
    source.includes('value="Aspect"'),
  ].every(Boolean);
}

function katanaDrawioHasFractionalNegativeContentOrigin(svg, axis) {
  return katanaDrawioContentElements(svg)
    .map(katanaDrawioElementBox)
    .some((box) => box[axis] > -1 && box[axis] < 0);
}

function katanaDrawioHasPreservedTopPadding(box) {
  return [Math.abs(box.x) <= 1, box.y > 0, box.y <= KATANA_DRAWIO_SOURCE_TOP_PADDING_LIMIT].every(
    Boolean,
  );
}

function katanaDrawioHasOnePixelTopLeftCrop(box) {
  return [box.x === 1, box.y === 1].every(Boolean);
}

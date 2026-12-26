function katanaShouldCropDrawioSvgToContent(svg) {
  if (katanaDrawioStackedSketchSwimlaneBoardEntry()) {
    return true;
  }
  if (katanaDrawioPaintFillsDevicePage(svg)) {
    return false;
  }
  const rawSourceIsAwsFragment = [
    katanaDrawioRequestSource().includes("mxgraph.aws"),
    !katanaDrawioRawRequestSource().includes("<mxfile"),
  ].every(Boolean);
  const awsDeviceTemplateNeedsCrop = [
    katanaDrawioIsAwsTemplateSource(),
    katanaDrawioUsesDevicePageContentCrop(),
    !katanaDrawioContentFillsPageCanvas(katanaDrawioContentBox(svg), katanaDrawioSvgBox(svg)),
  ].every(Boolean);
  if (rawSourceIsAwsFragment || awsDeviceTemplateNeedsCrop) {
    return true;
  }
  if (katanaDrawioPageBoundsNeedContentCrop(svg)) {
    return true;
  }
  if (katanaDrawioHasSymmetricImplicitPageMargin(svg)) {
    return true;
  }
  if (katanaDrawioHasSourceAlignedBottomPageMargin(svg)) {
    return true;
  }
  if (katanaDrawioSourceHasPageBounds()) {
    return false;
  }
  return katanaDrawioSourceDisablesPageBounds()
    ? katanaDrawioDisabledPageBoundsNeedCrop(svg)
    : true;
}

function katanaDrawioPaintFillsDevicePage(svg) {
  if (!katanaDrawioUsesDevicePageContentCrop()) {
    return false;
  }
  const paintBox = katanaDrawioUnionBox(
    [katanaDrawioContentBox(svg), katanaDrawioSourcePaintBox(svg)].filter(Boolean),
  );
  return katanaDrawioContentFillsPageCanvas(paintBox, katanaDrawioSvgBox(svg));
}

function katanaDrawioIsAwsTemplateSource() {
  return (katanaDrawioRequestSource().match(/mxgraph\.aws/g) ?? []).length >= 12;
}

function katanaDrawioIsDeviceAwsTemplateSource() {
  return [katanaDrawioIsAwsTemplateSource(), katanaDrawioSourceIsDeviceTemplate()].every(Boolean);
}

function katanaDrawioHasSymmetricImplicitPageMargin(svg) {
  const model = katanaDrawioRequestSource().match(/<mxGraphModel\b[^>]*>/)?.[0] ?? "";
  const box = katanaDrawioSvgBox(svg);
  const sourceBox = katanaDrawioSourcePaintBox(svg);
  if (
    ![
      katanaDrawioSourceIsDeviceTemplate(),
      katanaDrawioSourceHasPageBounds(),
      sourceBox,
      !/\bbackground=/.test(model),
      sourceBox?.y > 0,
      sourceBox?.y <= KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT,
      Math.abs(box.width - sourceBox?.width) <= KATANA_DRAWIO_PAINT_EDGE_TOLERANCE,
    ].every(Boolean)
  ) {
    return false;
  }
  const verticalMargin = box.height - sourceBox.height;
  return Math.abs(verticalMargin - sourceBox.y * 2) <= KATANA_DRAWIO_PAINT_EDGE_TOLERANCE;
}

function katanaDrawioHasSourceAlignedBottomPageMargin(svg) {
  const box = katanaDrawioSvgBox(svg);
  const sourceBox = katanaDrawioSourcePaintBox(svg);
  if (!sourceBox) {
    return false;
  }
  return [
    katanaDrawioSourceIsDeviceTemplate(),
    katanaDrawioSourceHasPageBounds(),
    sourceBox.y > KATANA_DRAWIO_PAINT_EDGE_TOLERANCE,
    sourceBox.y <= KATANA_DRAWIO_SOURCE_PAINT_PADDING_LIMIT,
    Math.abs(box.width - sourceBox.width) <= KATANA_DRAWIO_PAINT_EDGE_TOLERANCE,
    Math.abs(katanaDrawioBoxBottom(box) - katanaDrawioBoxBottom(sourceBox)) <=
      KATANA_DRAWIO_PAINT_EDGE_TOLERANCE,
  ].every(Boolean);
}

function katanaDrawioIsAwsSaasSource() {
  const source = katanaDrawioRequestSource();
  return [
    "RDS &lt;br&gt;Master",
    "Elastic Load Balancing",
    "CloudFront &lt;br",
    "Auto&lt;br&gt;Scaling",
  ].every((label) => source.includes(label));
}

function katanaDrawioSourceHasPageBounds() {
  return /<mxGraphModel\b[^>]*\bpage="1"/.test(katanaDrawioRequestSource());
}

function katanaDrawioSourceDisablesPageBounds() {
  return /<mxGraphModel\b[^>]*\bpage="0"/.test(katanaDrawioRequestSource());
}

function katanaDrawioDisabledPageBoundsNeedCrop(svg) {
  const sourceBox = katanaDrawioSourceContentBox(svg);
  const svgBox = katanaDrawioSvgBox(svg);
  return [
    katanaDrawioSourceModelCount() === 1,
    sourceBox,
    [svgBox.width > sourceBox?.width * 1.25, svgBox.height > sourceBox?.height * 1.25].some(
      Boolean,
    ),
  ].every(Boolean);
}

function katanaDrawioPageBoundsNeedContentCrop(svg) {
  if (katanaDrawioSourceHasRotatedShapes()) {
    return false;
  }
  const sourceBox = katanaDrawioSourceContentBox(svg);
  const svgBox = katanaDrawioSvgBox(svg);
  const overflowRatio = katanaDrawioSourceIsDeviceTemplate() ? 1.05 : 1.25;
  return [
    katanaDrawioSourceHasPageBounds(),
    katanaDrawioSourceIsDeviceTemplate(),
    katanaDrawioSourceHasTransparentPageBackground(),
    katanaDrawioSourceModelCount() === 1,
    sourceBox,
    !katanaDrawioContentFillsPageCanvas(katanaDrawioContentBox(svg), svgBox),
    [
      svgBox.width > sourceBox?.width * overflowRatio,
      svgBox.height > sourceBox?.height * overflowRatio,
    ].some(Boolean),
  ].every(Boolean);
}

function katanaDrawioContentFillsPageCanvas(contentBox, svgBox) {
  return [contentBox.width >= svgBox.width * 0.95, contentBox.height >= svgBox.height * 0.95].every(
    Boolean,
  );
}

function katanaDrawioSourceHasRotatedShapes() {
  return /\bstyle="[^"]*\brotation=(?!0(?:;|"))-?\d/.test(katanaDrawioRequestSource());
}

function katanaDrawioSourceIsDeviceTemplate() {
  return /<mxfile\b[^>]*\btype="device"/.test(katanaDrawioRawRequestSource());
}

function katanaDrawioSourceHasTransparentPageBackground() {
  const model = katanaDrawioRequestSource().match(/<mxGraphModel\b[^>]*>/)?.[0] ?? "";
  return !/\bbackground="/.test(model) || /\bbackground="none"/.test(model);
}

function katanaDrawioSourceModelCount() {
  return (katanaDrawioRequestSource().match(/<mxGraphModel\b/g) ?? []).length;
}

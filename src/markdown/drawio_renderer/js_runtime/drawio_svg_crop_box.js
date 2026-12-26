function katanaCropDrawioSvgToContent(svg) {
  const stackedSketchSwimlaneBox = katanaDrawioStackedSketchSwimlaneCropBox(svg);
  katanaApplyDrawioCrop(svg, stackedSketchSwimlaneBox ?? katanaDrawioCropBox(svg));
  return Boolean(stackedSketchSwimlaneBox);
}

function katanaDrawioCropBox(svg) {
  const box =
    KATANA_DRAWIO_CROP_BOX_READERS[Number(katanaDrawioShouldMeasureRenderedContent(svg))](svg);
  if (katanaDrawioHasSourceAlignedBottomPageMargin(svg) && !katanaDrawioIsArrowComparisonSource()) {
    return katanaDrawioSourceAlignedTopPaddingBox(svg, box);
  }
  return katanaDrawioHasSymmetricImplicitPageMargin(svg) && !katanaDrawioIsArrowComparisonSource()
    ? box
    : katanaDrawioAlignedCropBox(svg, box);
}

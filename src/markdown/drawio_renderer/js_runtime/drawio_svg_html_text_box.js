function katanaDrawioHtmlTextBoxSizeStyle(style, box) {
  if (katanaDrawioIsFillHtmlTextLabel(style)) {
    return [
      `width: ${Math.max(1, Math.round(box.width))}px`,
      `height: ${Math.max(1, Math.round(box.height))}px`,
      "overflow: hidden",
    ];
  }
  if (katanaDrawioStyleValue(style, "overflow") === "hidden") {
    return [`max-height: ${Math.max(1, Math.round(box.height))}px`, "overflow: hidden"];
  }
  return [];
}

function katanaDrawioHtmlTextWhiteSpace(style) {
  return [katanaDrawioIsFillHtmlTextLabel(style), katanaDrawioIsBottomHtmlTextLabel(style)].some(
    Boolean,
  )
    ? "nowrap"
    : "normal";
}

function katanaDrawioHtmlTextContentSizeStyle(style) {
  return katanaDrawioIsFillHtmlTextLabel(style) ? ["width: 100%", "height: 100%"] : [];
}

function katanaDrawioIsFillHtmlTextLabel(style) {
  return katanaDrawioStyleValue(style, "overflow") === "fill";
}

function katanaDrawioIsRightHtmlTextLabel(style) {
  return katanaDrawioStyleValue(style, "labelPosition") === "right";
}

function katanaDrawioIsLeftHtmlTextLabel(style) {
  return katanaDrawioStyleValue(style, "labelPosition") === "left";
}

function katanaDrawioIsSideHtmlTextLabel(style) {
  return [katanaDrawioIsLeftHtmlTextLabel(style), katanaDrawioIsRightHtmlTextLabel(style)].some(
    Boolean,
  );
}

function katanaDrawioIsBottomHtmlTextLabel(style) {
  return [
    [
      katanaDrawioStyleValue(style, "verticalLabelPosition") === "bottom",
      katanaDrawioUsesDefaultBottomImageHtmlTextLabel(style),
    ].some(Boolean),
    !katanaDrawioIsSideHtmlTextLabel(style),
  ].every(Boolean);
}

function katanaDrawioUsesDefaultBottomImageHtmlTextLabel(style) {
  return [
    katanaDrawioIsImageStyle(style),
    katanaDrawioStyleValue(style, "verticalLabelPosition") === "",
  ].every(Boolean);
}

function katanaDrawioIsImageStyle(style) {
  const styleMap = katanaDrawioStyleMap(style);
  return [styleMap.has("image"), styleMap.get("shape") === "image"].some(Boolean);
}

function katanaDrawioUsesExplicitLeftTopHtmlTextLabel(style) {
  return [
    katanaDrawioIsLeftHtmlTextLabel(style),
    katanaDrawioUsesExplicitHtmlTextSpacing(style),
    katanaDrawioStyleValue(style, "verticalLabelPosition") === "top",
  ].every(Boolean);
}

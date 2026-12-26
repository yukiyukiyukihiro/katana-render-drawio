function katanaDrawioHtmlTextOuterStyle(style, box) {
  return [
    "display: flex",
    `align-items: unsafe ${katanaDrawioHtmlTextAlignItems(style)}`,
    `justify-content: unsafe ${katanaDrawioHtmlTextJustifyContent(style)}`,
    `width: ${katanaDrawioHtmlTextWidth(style, box)}px`,
    `height: ${katanaDrawioHtmlTextHeight(style, box)}px`,
    `padding-top: ${katanaDrawioHtmlTextTop(style, box)}px`,
    `margin-left: ${katanaDrawioHtmlTextLeft(style, box)}px`,
  ].join("; ");
}

function katanaDrawioHtmlTextBoxStyle(style, box) {
  return [
    "box-sizing: border-box",
    "font-size: 0",
    `text-align: ${katanaDrawioTextAlign(style)}`,
    ...katanaDrawioHtmlTextBoxSizeStyle(style, box),
    `color: ${katanaDrawioTextColor(style)}`,
    "",
  ].join("; ");
}

function katanaDrawioHtmlTextContentStyle(style) {
  return [
    "display: inline-block",
    `font-size: ${katanaDrawioFontSize(style)}px`,
    `font-family: ${katanaDrawioHtmlFontFamily(style)}`,
    `color: ${katanaDrawioHtmlTextColor(style)}`,
    "line-height: 1.2",
    "pointer-events: all",
    ...katanaDrawioHtmlTextContentSizeStyle(style),
    `white-space: ${katanaDrawioHtmlTextWhiteSpace(style)}`,
    "word-wrap: normal",
    "",
  ].join("; ");
}

function katanaDrawioHtmlTextAlignItems(style) {
  return (
    KATANA_DRAWIO_HTML_TEXT_ALIGN_ITEMS.get(katanaDrawioHtmlTextVerticalAlign(style)) ?? "center"
  );
}

function katanaDrawioHtmlTextVerticalAlign(style) {
  return katanaDrawioStyleValueFromMap(
    style,
    "verticalAlign",
    katanaDrawioDefaultVerticalAlign(style),
  );
}

function katanaDrawioHtmlTextJustifyContent(style) {
  return (
    KATANA_DRAWIO_HTML_TEXT_JUSTIFY_CONTENT.get(
      katanaDrawioStyleValueFromMap(style, "align", katanaDrawioDefaultAlign(style)),
    ) ?? "center"
  );
}

function katanaDrawioTextAlign(style) {
  return katanaDrawioStyleValueFromMap(style, "align", katanaDrawioDefaultAlign(style));
}

function katanaDrawioDefaultAlign(style) {
  return katanaDrawioIsTextShapeStyle(style) ? "left" : "center";
}

function katanaDrawioDefaultVerticalAlign(style) {
  if (katanaDrawioUsesDefaultBottomImageHtmlTextLabel(style)) {
    return "top";
  }
  return katanaDrawioIsTextShapeStyle(style) ? "top" : "middle";
}

function katanaDrawioIsTextShapeStyle(style) {
  return [
    katanaDrawioStyleMap(style).has("text"),
    katanaDrawioStyleValue(style, "shape") === "text",
  ].some(Boolean);
}

function katanaDrawioHtmlFontFamily(style) {
  const family = katanaDrawioStyleValueFromMap(style, "fontFamily", "Helvetica");
  return family.includes(" ") ? `'${family}'` : family;
}

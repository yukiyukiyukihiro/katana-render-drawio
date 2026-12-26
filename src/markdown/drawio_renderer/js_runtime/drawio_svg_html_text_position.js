function katanaDrawioHtmlTextTop(style, box) {
  if (katanaDrawioIsFillHtmlTextLabel(style)) {
    return Math.round(box.y);
  }
  if (katanaDrawioIsBottomHtmlTextLabel(style)) {
    return Math.round(box.y + box.height + 7 + katanaDrawioHtmlTextSpacingTop(style));
  }
  if (katanaDrawioUsesExplicitLeftTopHtmlTextLabel(style)) {
    return Math.round(box.y - katanaDrawioHtmlTextSpacingBottom(style) - 3);
  }
  if (katanaDrawioUsesTextShapeWrapInsets(style)) {
    return Math.round(box.y + 2);
  }
  if (katanaDrawioUsesExplicitHtmlTextSpacing(style) && katanaDrawioHtmlTextAlignTop(style)) {
    return Math.round(
      box.y +
        katanaDrawioHtmlTextSpacing(style) +
        katanaDrawioHtmlTextSpacingTop(style) +
        5 +
        katanaDrawioHtmlTextOfficialTopOffset(),
    );
  }
  const alignment = katanaDrawioHtmlTextVerticalAlign(style);
  const textTop = (
    KATANA_DRAWIO_HTML_TEXT_TOP_BY_ALIGNMENT.get(alignment) ?? katanaDrawioMiddleHtmlTextTop
  )(box);
  return Math.round(textTop + katanaDrawioMiddleHtmlTextSpacingTop(style, alignment));
}

function katanaDrawioTopHtmlTextTop(box) {
  return box.y + KATANA_DRAWIO_HTML_TEXT_TOP_PADDING;
}

function katanaDrawioMiddleHtmlTextTop(box) {
  return box.y + box.height / 2;
}

function katanaDrawioMiddleHtmlTextSpacingTop(style, alignment) {
  return alignment === "middle" ? katanaDrawioHtmlTextSpacingTop(style) / 2 : 0;
}

function katanaDrawioBottomHtmlTextTop(box) {
  return box.y + box.height - KATANA_DRAWIO_HTML_TEXT_BOTTOM_PADDING;
}

function katanaDrawioHtmlTextOfficialTopOffset() {
  return katanaDrawioHasDarkCubePageTop() ? 3 : 0;
}

function katanaDrawioHtmlTextWidth(style, box) {
  if (katanaDrawioIsFillHtmlTextLabel(style)) {
    return Math.max(1, Math.round(box.width + 2));
  }
  if (katanaDrawioIsBottomHtmlTextLabel(style)) {
    return 1;
  }
  if (katanaDrawioUsesExplicitLeftTopHtmlTextLabel(style)) {
    return Math.max(1, Math.round(box.width + 2));
  }
  if (katanaDrawioUsesTextShapeWrapInsets(style)) {
    return Math.max(1, Math.round(box.width - 2));
  }
  if (katanaDrawioUsesExplicitHtmlTextSpacing(style)) {
    return Math.max(1, Math.round(box.width - katanaDrawioHtmlTextHorizontalSpacing(style) + 2));
  }
  return katanaDrawioIsSideHtmlTextLabel(style) ? 1 : Math.max(1, Math.round(box.width - 2));
}

function katanaDrawioHtmlTextHeight(style, box) {
  return katanaDrawioIsFillHtmlTextLabel(style) ? Math.max(1, Math.round(box.height)) : 1;
}

function katanaDrawioHtmlTextLeft(style, box) {
  if (katanaDrawioIsFillHtmlTextLabel(style)) {
    return Math.round(box.x - katanaDrawioAppliedLeftPadding());
  }
  if (katanaDrawioIsLeftHtmlTextLabel(style)) {
    if (katanaDrawioUsesExplicitLeftTopHtmlTextLabel(style)) {
      return Math.round(
        box.x -
          katanaDrawioHtmlTextWidth(style, box) -
          katanaDrawioHtmlTextSpacingRight(style) -
          katanaDrawioAppliedLeftPadding(),
      );
    }
    return Math.round(
      box.x - 2 - katanaDrawioHtmlTextSpacingRight(style) - katanaDrawioAppliedLeftPadding(),
    );
  }
  if (katanaDrawioUsesTextShapeWrapInsets(style)) {
    return Math.round(box.x + 2 - katanaDrawioAppliedLeftPadding());
  }
  if (katanaDrawioUsesExplicitHtmlTextSpacing(style)) {
    return Math.round(
      box.x +
        katanaDrawioHtmlTextSpacing(style) +
        katanaDrawioHtmlTextSpacingLeft(style) -
        katanaDrawioRightAlignedHtmlTextOffset(style) -
        katanaDrawioAppliedLeftPadding(),
    );
  }
  if (katanaDrawioIsBottomHtmlTextLabel(style)) {
    return Math.round(box.x + box.width / 2 - katanaDrawioAppliedLeftPadding());
  }
  return Math.round(
    (katanaDrawioIsRightHtmlTextLabel(style)
      ? box.x + box.width + 2 + katanaDrawioHtmlTextSpacingLeft(style)
      : box.x + KATANA_DRAWIO_HTML_TEXT_LEFT_PADDING) - katanaDrawioAppliedLeftPadding(),
  );
}

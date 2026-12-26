function katanaNormalizeDrawioNativeEdgeHtmlTextLabels(svg) {
  const geometryById = katanaDrawioSourceGeometryById();
  katanaDrawioNativeEdgeHtmlTextLabelEntries()
    .filter((entry) => katanaDrawioShouldShiftNegativeEdgeHtmlTextLabel(entry, geometryById))
    .map((entry) => katanaDrawioCellGroup(svg, entry.id))
    .filter(Boolean)
    .forEach(katanaShiftDrawioNativeEdgeTextLabels);
}

function katanaDrawioSourceGeometryById() {
  return new Map(katanaDrawioSourceGeometryEntries().map((entry) => [entry.id, entry]));
}

function katanaDrawioNativeEdgeHtmlTextLabelEntries() {
  return katanaDrawioSourceLabelEntries()
    .map(katanaDrawioHtmlTextLabelEntry)
    .filter(katanaHasDrawioNativeEdgeHtmlTextLabel);
}

function katanaHasDrawioNativeEdgeHtmlTextLabel(entry) {
  return [entry.id, entry.html, entry.label].every(Boolean);
}

function katanaDrawioShouldShiftNegativeEdgeHtmlTextLabel(entry, geometryById) {
  return [
    katanaDrawioShouldKeepNativeEdgeHtmlTextLabel(entry),
    geometryById.get(entry.id)?.x < 0,
  ].every(Boolean);
}

function katanaShiftDrawioNativeEdgeTextLabels(group) {
  Array.from(group.childNodes)
    .filter((node) => node.localName === "text")
    .forEach((node) => {
      node.setAttribute(
        "transform",
        `translate(${KATANA_DRAWIO_NEGATIVE_EDGE_MARKUP_LABEL_X_OFFSET},0)`,
      );
    });
}

function katanaInstallDrawioHtmlTextLabel(svg, entry) {
  [katanaDrawioCellGroup(svg, entry.id)]
    .filter(Boolean)
    .filter((group) => katanaCanInstallDrawioHtmlTextLabel(group, entry))
    .map((group) => katanaDrawioHtmlTextLabelContext(group, entry))
    .filter(katanaHasDrawioHtmlTextLabelContext)
    .forEach(katanaApplyDrawioHtmlTextLabel);
}

function katanaCanInstallDrawioHtmlTextLabel(group, entry) {
  if (
    entry.forceReplaceExisting &&
    katanaDrawioPreserveExportedHtmlLabel(
      katanaDrawioCellLocalElements(group, "foreignObject")[0],
      entry.label,
    )
  ) {
    return false;
  }
  if (
    entry.replaceExisting &&
    !entry.forceReplaceExisting &&
    katanaDrawioNativeTextContainsEveryLine(group, entry.label)
  ) {
    return false;
  }
  return [entry.replaceExisting, !katanaDrawioGroupHasForeignObject(group)].some(Boolean);
}

const KATANA_DRAWIO_PRESERVED_HTML_LABELS = new WeakSet();

function katanaDrawioPreserveExportedHtmlLabel(foreignObject, label) {
  if (!katanaDrawioHasCompleteExportedHtmlLabel(foreignObject, label)) return false;
  KATANA_DRAWIO_PRESERVED_HTML_LABELS.add(foreignObject);
  return true;
}

function katanaDrawioHasCompleteExportedHtmlLabel(foreignObject, label) {
  const outer = foreignObject?.children[0];
  const box = outer?.children[0];
  const content = box?.children[0];
  if (![outer, box, content].every((node) => node?.localName === "div")) {
    return false;
  }
  const normalized = (value) => String(value ?? "").replace(/\s+/gu, "");
  const expected = normalized(label);
  return expected.length > 0 && normalized(content.textContent) === expected;
}

function katanaDrawioNativeTextContainsEveryLine(group, label) {
  const content = [
    ...katanaDrawioCellLocalElements(group, "foreignObject"),
    ...katanaDrawioCellLocalElements(group, "text"),
  ]
    .map((foreignObject) => String(foreignObject.textContent ?? ""))
    .join(" ");
  let offset = 0;
  return katanaDrawioTextLines(label)
    .map((line) => line.trim())
    .filter(Boolean)
    .every((line) => {
      const index = content.indexOf(line, offset);
      offset = index < 0 ? offset : index + line.length;
      return index >= 0;
    });
}

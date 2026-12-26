function katanaDrawioHtmlTextLabelContext(group, entry) {
  return {
    group,
    entry,
    box: katanaDrawioCellShapeBox(group),
    fallback: katanaDrawioTextNodes(group),
  };
}

function katanaHasDrawioHtmlTextLabelContext(context) {
  return [context.box, context.fallback.length > 0].every(Boolean);
}

function katanaApplyDrawioHtmlTextLabel(context) {
  if (context.entry.replaceExisting) {
    katanaRemoveDrawioHtmlTextForeignObjects(context.group);
  }
  const label = katanaCreateDrawioHtmlTextLabel(context.entry, context.box, context.fallback);
  context.group.appendChild(label);
}

function katanaRemoveDrawioHtmlTextForeignObjects(group) {
  katanaDrawioCellLocalElements(group, "foreignObject").forEach(katanaRemoveDrawioNode);
}

function katanaCreateDrawioHtmlTextLabel(entry, box, fallback) {
  const group = katanaCreateDrawioSvgElement("g");
  const switchNode = katanaCreateDrawioSvgElement("switch");
  switchNode.appendChild(katanaCreateDrawioHtmlTextForeignObject(entry, box));
  const normalizedFallback = katanaNormalizedDrawioHtmlTextFallbackNodes(fallback, entry, box);
  normalizedFallback.forEach((node) => {
    switchNode.appendChild(node);
  });
  group.appendChild(switchNode);
  return group;
}

function katanaNormalizedDrawioHtmlTextFallbackNodes(nodes, entry, box) {
  const lines = String(entry.label)
    .split(/\n+/)
    .map((line) => line.trim())
    .filter(Boolean);
  if (lines.length === 0) {
    return nodes;
  }
  return nodes.map((node) => katanaNormalizedDrawioHtmlTextFallbackNode(node, lines, entry, box));
}

function katanaNormalizedDrawioHtmlTextFallbackNode(node, lines, entry, box) {
  if (node.tagName !== "text") {
    return node;
  }
  const tspans = Array.from(node.querySelectorAll("tspan"));
  if (tspans.length === 0) {
    node.replaceChildren(
      ...lines.map((line, index) => katanaDrawioLineBreakTspan(node, line, index)),
    );
    katanaRepositionDrawioHtmlTextFallbackNode(node, entry, box, lines.length);
    return node;
  }
  const mergedLines = lines.slice(0, tspans.length);
  if (lines.length > tspans.length) {
    const head = lines.slice(0, tspans.length - 1);
    const tail = lines.slice(tspans.length - 1).join(" ");
    mergedLines.splice(0, mergedLines.length, ...head, tail);
  }
  tspans.forEach((tspan, index) => {
    tspan.textContent = mergedLines[index] ?? "";
  });
  katanaRepositionDrawioHtmlTextFallbackNode(node, entry, box, mergedLines.length);
  return node;
}

function katanaRepositionDrawioHtmlTextFallbackNode(node, entry, box, lineCount) {
  const y = katanaDrawioHtmlTextFallbackY(entry.style, box, lineCount);
  node.setAttribute("y", String(Math.round(y)));
}

function katanaDrawioHtmlTextFallbackY(style, box, lineCount) {
  const top = katanaDrawioHtmlTextTop(style, box);
  const fontSize = katanaDrawioFontSize(style);
  const alignment = katanaDrawioHtmlTextVerticalAlign(style);
  const height = katanaDrawioHtmlTextHeight(style, box);
  const lineDy = Number(katanaDrawioTextLineDy(1, fontSize));
  const lineOffset = Math.max(0, lineCount - 1) * lineDy;
  if (alignment === "top") {
    return top + fontSize;
  }
  if (alignment === "bottom") {
    return top + height - lineOffset;
  }
  return top + height / 2 + fontSize / 2 - lineOffset / 2;
}

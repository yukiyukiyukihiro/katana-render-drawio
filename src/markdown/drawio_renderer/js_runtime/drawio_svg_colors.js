function katanaNormalizeDrawioSvgColors(svg) {
  [svg, ...svg.querySelectorAll("*")].forEach(katanaNormalizeDrawioElementColors);
  katanaRestoreDrawioHtmlTextSourceColors(svg);
}

function katanaNormalizeDrawioElementColors(element) {
  katanaResolveDrawioLightDarkStyleColors(element);
  ["fill", "stroke", "stop-color", "color", "background-color"].forEach((name) => {
    katanaNormalizeDrawioColorAttribute(element, name);
  });
  ["fill", "stroke", "color", "background-color"].forEach((name) => {
    katanaNormalizeDrawioAdaptivePaint(element, name);
  });
  katanaNormalizeDrawioStylePaintColors(element);
  katanaNormalizeDrawioStyleTextColor(element);
}

function katanaDrawioAdaptivePaintFallback(value) {
  const match = String(value ?? "").match(
    /^var\(\s*(--ge-adaptive-(?:bg|fg))\s*,\s*(#[\da-f]{6})\s*\)$/i,
  );
  return match ? { variable: match[1].toLowerCase(), fallback: match[2] } : null;
}

function katanaNormalizeDrawioAdaptivePaint(element, name) {
  const style = katanaDrawioElementStyleText(element);
  const attribute = element.getAttribute(name) ?? "";
  if (!style.includes("--ge-adaptive-") && !attribute.includes("--ge-adaptive-")) return;
  const styleFallback = katanaDrawioAdaptivePaintFallback(
    katanaDrawioStylePropertyValue(style, name),
  );
  const attributeFallback = katanaDrawioAdaptivePaintFallback(attribute);
  const paint = styleFallback ?? attributeFallback;
  if (!paint) return;

  // WHY: Draw.ioのCSS変数を公式のlight-dark()と同じ色に解決し、SVG属性にも反映する。
  const darkFallback = paint.variable === "--ge-adaptive-bg" ? Editor.darkColor : Editor.lightColor;
  const adaptive = katanaDrawioIsDarkMode() ? darkFallback : paint.fallback;
  const resolved = katanaDrawioParsedColor(attribute) ? attribute : adaptive;
  if (styleFallback) {
    element.setAttribute(name, resolved);
    element.setAttribute("style", katanaDrawioStyleWithProperty(style, name, resolved));
  } else {
    element.setAttribute(name, resolved);
  }
  if (name === "color") {
    // WHY: The adaptive variable has already selected the official paint. Do not remap
    // its concrete result as a second dark-theme text-color conversion.
    element.setAttribute(katanaDrawioLightDarkAttributeName("color"), "true");
  }
}

function katanaNormalizeDrawioStylePaintColors(element) {
  const style = katanaDrawioElementStyleText(element);
  const normalized = ["fill", "stroke", "stop-color", "color", "background-color"].reduce(
    (current, name) => {
      const value = katanaDrawioStylePropertyValue(current, name);
      // Concrete theme colors have already been resolved; only browser system
      // colors need conversion here, not a second theme mapping.
      const resolved = katanaDrawioSystemColor(katanaDrawioColorKey(value));
      return resolved && resolved !== value
        ? katanaDrawioStyleWithProperty(current, name, resolved)
        : current;
    },
    style,
  );
  if (normalized !== style) element.setAttribute("style", normalized);
}

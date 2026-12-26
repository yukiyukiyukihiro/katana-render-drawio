function katanaDrawioElementBox(element) {
  const box = element.getBBox();
  const matrix = katanaDrawioElementTransformMatrix(element);
  return ["ellipse", "circle"].includes(element.localName)
    ? katanaDrawioTransformedEllipseBox(box, matrix)
    : katanaDrawioTransformedBox(box, matrix);
}

function katanaDrawioElementTransformMatrix(element) {
  let matrix = katanaDrawioIdentityMatrix();
  let node = element;
  while (node && node !== element.ownerSVGElement) {
    matrix = katanaDrawioMultiplyMatrices(katanaDrawioNodeTransformMatrix(node), matrix);
    node = node.parentNode;
  }
  return matrix;
}

function katanaDrawioNodeTransformMatrix(node) {
  const transform = String(node?.getAttribute?.("transform") ?? "");
  const matches = Array.from(transform.matchAll(/([a-zA-Z]+)\s*\(([^)]*)\)/g));
  return matches.reduce((matrix, match) => {
    return katanaDrawioMultiplyMatrices(matrix, katanaDrawioTransformMatrix(match));
  }, katanaDrawioIdentityMatrix());
}

function katanaDrawioTransformMatrix(match) {
  const name = match[1].toLowerCase();
  const values = katanaDrawioTransformNumbers(match[2]);
  if (name === "matrix" && values.length >= 6) {
    return values.slice(0, 6);
  }
  if (name === "translate") {
    return [1, 0, 0, 1, values[0] ?? 0, values[1] ?? 0];
  }
  if (name === "scale") {
    const x = values[0] ?? 1;
    return [x, 0, 0, values[1] ?? x, 0, 0];
  }
  if (name === "rotate") {
    return katanaDrawioRotateMatrix(values);
  }
  if (name === "skewx") {
    return [1, 0, Math.tan(katanaDrawioRadians(values[0] ?? 0)), 1, 0, 0];
  }
  if (name === "skewy") {
    return [1, Math.tan(katanaDrawioRadians(values[0] ?? 0)), 0, 1, 0, 0];
  }
  return katanaDrawioIdentityMatrix();
}

function katanaDrawioTransformNumbers(value) {
  return Array.from(String(value).matchAll(/[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?/gi), (match) =>
    Number(match[0]),
  );
}

function katanaDrawioRotateMatrix(values) {
  const angle = katanaDrawioRadians(values[0] ?? 0);
  const cosine = Math.cos(angle);
  const sine = Math.sin(angle);
  const rotation = [cosine, sine, -sine, cosine, 0, 0];
  if (values.length < 3) {
    return rotation;
  }
  const center = [1, 0, 0, 1, values[1], values[2]];
  const inverseCenter = [1, 0, 0, 1, -values[1], -values[2]];
  return katanaDrawioMultiplyMatrices(
    katanaDrawioMultiplyMatrices(center, rotation),
    inverseCenter,
  );
}

function katanaDrawioRadians(degrees) {
  return (degrees * Math.PI) / 180;
}

function katanaDrawioIdentityMatrix() {
  return [1, 0, 0, 1, 0, 0];
}

function katanaDrawioMultiplyMatrices(left, right) {
  const [a1, b1, c1, d1, e1, f1] = left;
  const [a2, b2, c2, d2, e2, f2] = right;
  return [
    a1 * a2 + c1 * b2,
    b1 * a2 + d1 * b2,
    a1 * c2 + c1 * d2,
    b1 * c2 + d1 * d2,
    a1 * e2 + c1 * f2 + e1,
    b1 * e2 + d1 * f2 + f1,
  ];
}

function katanaDrawioTransformedEllipseBox(box, matrix) {
  const [a, b, c, d] = matrix;
  const center = katanaDrawioTransformPoint(
    { x: box.x + box.width / 2, y: box.y + box.height / 2 },
    matrix,
  );
  const radiusX = box.width / 2;
  const radiusY = box.height / 2;
  const extentX = Math.hypot(a * radiusX, c * radiusY);
  const extentY = Math.hypot(b * radiusX, d * radiusY);
  return {
    x: center.x - extentX,
    y: center.y - extentY,
    width: extentX * 2,
    height: extentY * 2,
  };
}

function katanaDrawioTransformedBox(box, matrix) {
  const points = [
    { x: box.x, y: box.y },
    { x: box.x + box.width, y: box.y },
    { x: box.x, y: box.y + box.height },
    { x: box.x + box.width, y: box.y + box.height },
  ].map((point) => katanaDrawioTransformPoint(point, matrix));
  const left = Math.min(...points.map((point) => point.x));
  const top = Math.min(...points.map((point) => point.y));
  const right = Math.max(...points.map((point) => point.x));
  const bottom = Math.max(...points.map((point) => point.y));
  return { x: left, y: top, width: right - left, height: bottom - top };
}

function katanaDrawioTransformPoint(point, matrix) {
  const [a, b, c, d, e, f] = matrix;
  return {
    x: a * point.x + c * point.y + e,
    y: b * point.x + d * point.y + f,
  };
}

function katanaDrawioUnionBox(boxes) {
  return boxes.length === 0 ? null : katanaDrawioUnionNonEmptyBox(boxes);
}

function katanaDrawioUnionNonEmptyBox(boxes) {
  const left = Math.min(...boxes.map((box) => box.x));
  const top = Math.min(...boxes.map((box) => box.y));
  const right = Math.max(...boxes.map(katanaDrawioBoxRight));
  const bottom = Math.max(...boxes.map(katanaDrawioBoxBottom));
  return {
    x: Math.floor(left),
    y: Math.floor(top),
    width: Math.ceil(right - left),
    height: Math.ceil(bottom - top),
  };
}

function katanaDrawioBoxRight(box) {
  return box.x + box.width;
}

function katanaDrawioBoxBottom(box) {
  return box.y + box.height;
}

function katanaDrawioHasArea(box) {
  return [box.width > 0, box.height > 0].every(Boolean);
}

function katanaDrawioEmptyContentBox() {
  return { x: 0, y: 0, width: 1, height: 1 };
}

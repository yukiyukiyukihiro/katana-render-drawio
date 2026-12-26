function katanaDrawioSourceGeometryEntries() {
  return katanaDrawioAllSourceGeometryEntries().filter(katanaDrawioIsTopLevelSourceGeometryEntry);
}
function katanaDrawioAllSourceGeometryEntries() {
  return [
    ...katanaDrawioSourceCellGeometryEntries(),
    ...katanaDrawioSourceUserObjectGeometryEntries(),
  ].filter(katanaHasDrawioSourceGeometryEntry);
}
function katanaDrawioSourceVertexGeometryEntries() {
  return katanaDrawioSourceGeometryEntries().filter(katanaDrawioIsSourceVertexGeometryEntry);
}
function katanaDrawioIsSourceVertexGeometryEntry(entry) {
  return entry.vertex;
}
function katanaDrawioSourceCellGeometryEntries() {
  return Array.from(
    katanaDrawioRequestSource().matchAll(/<mxCell\b([^>]*)>\s*<mxGeometry\b([^>]*)/g),
  ).map(katanaDrawioSourceGeometryEntry);
}
function katanaDrawioSourceUserObjectGeometryEntries() {
  return Array.from(
    katanaDrawioRequestSource().matchAll(
      /<(?:UserObject|object)\b([^>]*)>\s*<mxCell\b([^>]*)>\s*<mxGeometry\b([^>]*)/g,
    ),
  ).map(katanaDrawioSourceUserObjectGeometryEntry);
}
function katanaDrawioSourceGeometryEntry(match) {
  const cellAttributes = katanaDrawioXmlAttributes(match[1]);
  const geometryAttributes = katanaDrawioXmlAttributes(match[2]);
  return katanaDrawioSourceGeometry(cellAttributes, geometryAttributes);
}
function katanaDrawioSourceUserObjectGeometryEntry(match) {
  const userObjectAttributes = katanaDrawioXmlAttributes(match[1]);
  const cellAttributes = katanaDrawioXmlAttributes(match[2]);
  const geometryAttributes = katanaDrawioXmlAttributes(match[3]);
  return katanaDrawioSourceGeometry(userObjectAttributes, geometryAttributes, cellAttributes);
}
function katanaDrawioSourceGeometry(cellAttributes, geometryAttributes, fallbackAttributes) {
  return {
    id: katanaDrawioCellAttribute(cellAttributes, "id"),
    parent: katanaDrawioSourceParentAttribute(cellAttributes, fallbackAttributes),
    vertex: katanaDrawioBooleanSourceAttribute(cellAttributes, fallbackAttributes, "vertex"),
    edge: katanaDrawioBooleanSourceAttribute(cellAttributes, fallbackAttributes, "edge"),
    relative: katanaDrawioCellAttribute(geometryAttributes, "relative") === "1",
    x: katanaDrawioCoordinateAttribute(geometryAttributes, "x"),
    y: katanaDrawioCoordinateAttribute(geometryAttributes, "y"),
    width: katanaDrawioRequiredNumberAttribute(geometryAttributes, "width"),
    height: katanaDrawioRequiredNumberAttribute(geometryAttributes, "height"),
  };
}
function katanaDrawioBooleanSourceAttribute(attributes, fallbackAttributes, name) {
  return [
    katanaDrawioCellAttribute(attributes, name),
    katanaDrawioOptionalCellAttribute(fallbackAttributes, name),
  ].includes("1");
}
function katanaDrawioSourceParentAttribute(cellAttributes, fallbackAttributes) {
  return [
    katanaDrawioOptionalCellAttribute(cellAttributes, "parent"),
    katanaDrawioOptionalCellAttribute(fallbackAttributes, "parent"),
  ]
    .filter(Boolean)
    .concat([""])[0];
}
function katanaDrawioOptionalCellAttribute(attributes, name) {
  return attributes ? katanaDrawioCellAttribute(attributes, name) : "";
}
function katanaHasDrawioSourceGeometryEntry(entry) {
  return [
    entry.id,
    Number.isFinite(entry.x),
    Number.isFinite(entry.y),
    entry.width > 0,
    entry.height > 0,
  ].every(Boolean);
}
function katanaDrawioIsTopLevelSourceGeometryEntry(entry) {
  return [
    katanaDrawioIsRootLevelSourceParent(entry.parent),
    katanaDrawioSourceCellParentMap().get(entry.parent) === "0",
  ].some(Boolean);
}
function katanaDrawioIsRootLevelSourceParent(parent) {
  return ["", "1"].includes(parent);
}
function katanaDrawioSourceCellParentMap() {
  return new Map(
    Array.from(katanaDrawioRequestSource().matchAll(/<mxCell\b([^>]*)/g))
      .map((match) => katanaDrawioXmlAttributes(match[1]))
      .filter(katanaDrawioHasSourceCellParent)
      .map(katanaDrawioSourceCellParentEntry),
  );
}
function katanaDrawioHasSourceCellParent(attributes) {
  return [attributes.has("id"), attributes.has("parent")].every(Boolean);
}
function katanaDrawioSourceCellParentEntry(attributes) {
  return [
    katanaDrawioCellAttribute(attributes, "id"),
    katanaDrawioCellAttribute(attributes, "parent"),
  ];
}
function katanaDrawioCoordinateAttribute(attributes, name) {
  return katanaDrawioOptionalNumberAttribute(attributes, name, 0);
}
function katanaDrawioRequiredNumberAttribute(attributes, name) {
  return katanaDrawioOptionalNumberAttribute(attributes, name, Number.NaN);
}
function katanaDrawioOptionalNumberAttribute(attributes, name, fallback) {
  const value = katanaDrawioCellAttribute(attributes, name);
  return value === "" ? fallback : Number(value);
}

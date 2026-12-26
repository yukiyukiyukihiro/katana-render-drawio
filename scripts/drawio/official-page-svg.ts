import type { PageHandle } from "katana-render-validation/browser/browser-types";

interface DrawioGraph {
  getSvg(): SVGSVGElement;
  backgroundImage?: {
    src?: string;
    originalSrc?: string;
  } | null;
}

interface DrawioViewer {
  graph: DrawioGraph;
  diagrams: Element[];
  getIndexById(id: string): number;
  getImageForGraphModel(model: Element): { src: string };
}

interface DrawioGraphViewer {
  createViewerForElement(element: HTMLElement, callback: (viewer: DrawioViewer) => void): void;
}

interface DrawioWindow extends Window {
  GraphViewer?: DrawioGraphViewer;
  Editor?: {
    parseDiagramNode(diagram: Element): Element;
  };
}

export function renderDrawioSvg(page: PageHandle, source: string): Promise<string> {
  return page.evaluate(
    (input) =>
      new Promise<string>((resolve, reject) => {
        const diagram = document.getElementById("diagram") as HTMLElement;
        const container = document.createElement("div");
        container.setAttribute("class", "mxgraph");
        container.setAttribute(
          "data-mxgraph",
          JSON.stringify({
            xml: input.source,
            toolbar: "",
            "auto-fit": false,
            "auto-crop": false,
            "auto-origin": true,
            "check-visible-state": false,
          }),
        );
        diagram.appendChild(container);
        const requireGraphViewer = (runtime: DrawioWindow): DrawioGraphViewer => {
          if (runtime.GraphViewer === undefined) {
            throw new Error("Draw.io GraphViewer was not registered");
          }
          return runtime.GraphViewer;
        };
        const graphViewer = requireGraphViewer(window as DrawioWindow);
        graphViewer.createViewerForElement(container, (viewer) => {
          try {
            clearResolvedPageBackgroundSource(viewer.graph);
            const svg = viewer.graph.getSvg();
            const editor = (window as DrawioWindow).Editor;
            if (editor === undefined) {
              throw new Error("Draw.io Editor was not registered");
            }
            materializeLinkedPageImages(svg, viewer, editor);
            diagram.innerHTML = new XMLSerializer().serializeToString(svg);
            resolve(diagram.innerHTML);
          } catch (error) {
            reject(error);
          }
        });

        function materializeLinkedPageImages(
          svg: SVGSVGElement,
          viewer: DrawioViewer,
          editor: NonNullable<DrawioWindow["Editor"]>,
        ) {
          for (const image of Array.from(svg.querySelectorAll("image"))) {
            const href =
              image.getAttribute("href") ??
              image.getAttributeNS("http://www.w3.org/1999/xlink", "href") ??
              image.getAttribute("xlink:href");
            if (href === null || !href.startsWith("data:page/id,")) {
              continue;
            }
            const linkedImage = resolveLinkedPageImage(href, viewer, editor);
            image.setAttribute("href", linkedImage.src);
            image.setAttributeNS("http://www.w3.org/1999/xlink", "xlink:href", linkedImage.src);
          }

          function resolveLinkedPageImage(
            href: string,
            viewer: DrawioViewer,
            editor: NonNullable<DrawioWindow["Editor"]>,
          ) {
            const pageId = href.slice("data:page/id,".length);
            const pageIndex = viewer.getIndexById(pageId);
            if (pageIndex < 0 || viewer.diagrams[pageIndex] === undefined) {
              throw new Error(`Draw.io linked page was not found: ${pageId}`);
            }
            return viewer.getImageForGraphModel(
              editor.parseDiagramNode(viewer.diagrams[pageIndex]),
            );
          }
        }

        function clearResolvedPageBackgroundSource(graph: DrawioGraph) {
          const background = graph.backgroundImage;
          if (
            background?.originalSrc?.startsWith("data:page/id,") &&
            background.src?.startsWith("data:image/svg+xml")
          ) {
            delete background.originalSrc;
          }
        }
      }),
    {
      source,
    },
  );
}

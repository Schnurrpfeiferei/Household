// Knolle, the mascot. The core draws every frame; this plays them once and
// holds the last. It is decoration, so screen readers skip it.

import { mascotDuration, mascotFrame, mascotViewBox } from "./pkg/ffi_web.js";

export type Move = "hello" | "done";

interface Shape {
  d: string;
  fill: string;
  stroke: string;
  width: number;
  opacity: number;
}

const SVG = "http://www.w3.org/2000/svg";

function draw(svg: SVGSVGElement, move: Move, at: number) {
  const shapes = JSON.parse(mascotFrame(move, at)) as Shape[];
  svg.replaceChildren(
    ...shapes.map((shape) => {
      const path = document.createElementNS(SVG, "path");
      path.setAttribute("d", shape.d);
      // Style, not attributes, so that theme colours resolve.
      path.style.fill = shape.fill;
      path.style.stroke = shape.stroke;
      path.style.strokeWidth = String(shape.width);
      path.style.opacity = String(shape.opacity);
      return path;
    }),
  );
}

/** Plays a move in `stage`, replacing whatever it showed. */
export function playMascot(stage: HTMLElement, move: Move) {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("class", "mascot");
  svg.setAttribute("viewBox", mascotViewBox());
  svg.setAttribute("aria-hidden", "true");
  stage.replaceChildren(svg);

  const duration = mascotDuration(move);
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    draw(svg, move, duration);
    return;
  }
  let start: number | undefined;
  const step = (now: number) => {
    // Replaced by a later move.
    if (!svg.isConnected) return;
    start ??= now;
    const at = Math.min(Math.round(now - start), duration);
    draw(svg, move, at);
    if (at < duration) requestAnimationFrame(step);
  };
  draw(svg, move, 0);
  requestAnimationFrame(step);
}

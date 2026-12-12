import init, { WorldRenderer } from "./pkg/playground.js";

let initialized = false;
let renderer = null;
let rendererSeed = null;
const queue = [];
let busy = false;

function processNext() {
  if (!initialized || busy || queue.length === 0) return;
  busy = true;
  const request = queue.shift();
  const startedAt = performance.now();
  try {
    if (rendererSeed !== request.seed) {
      renderer = new WorldRenderer(BigInt(request.seed));
      rendererSeed = request.seed;
    }
    if (request.type === "inspect") {
      const overview = renderer.inspect_chunk(BigInt(request.cx), BigInt(request.cy));
      self.postMessage({ type: "inspection", id: request.id, key: request.key,
        overview, elapsedMs: performance.now() - startedAt });
    } else {
      const png = renderer.render_cartographic_chunk(BigInt(request.x), BigInt(request.y), request.scale, request.contours, request.rivers);
      const buffer = png.buffer.slice(png.byteOffset, png.byteOffset + png.byteLength);
      self.postMessage({ type: "chunk", id: request.id, key: request.key, x: request.x, y: request.y,
        scale: request.scale, elapsedMs: performance.now() - startedAt, png: buffer }, [buffer]);
    }
  } catch (error) {
    self.postMessage({ type: request.type === "inspect" ? "inspection-error" : "chunk-error",
      id: request.id, key: request.key,
      message: error instanceof Error ? error.message : String(error) });
  }
  busy = false;
  setTimeout(processNext, 0);
}

self.addEventListener("message", ({ data }) => {
  if (!initialized) return;
  if (data.type === "cancel-pending") {
    for (let index = queue.length - 1; index >= 0; index--) {
      if (queue[index].seed !== data.seed) queue.splice(index, 1);
    }
    return;
  }
  if (data.type !== "chunk" && data.type !== "inspect") return;
  queue.push(data);
  processNext();
});

try {
  await init();
  initialized = true;
  self.postMessage({ type: "ready" });
} catch (error) {
  self.postMessage({ type: "init-error", message: error instanceof Error ? error.message : String(error) });
}

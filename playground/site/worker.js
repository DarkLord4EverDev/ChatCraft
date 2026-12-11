import init, { render_map } from "./pkg/playground.js";

let initialized = false;
const queue = [];
let busy = false;

function processNext() {
  if (!initialized || busy || queue.length === 0) return;
  busy = true;
  const request = queue.shift();
  const startedAt = performance.now();
  try {
    const png = render_map(BigInt(request.seed), BigInt(request.x), BigInt(request.y), 64, 64);
    const buffer = png.buffer.slice(png.byteOffset, png.byteOffset + png.byteLength);
    self.postMessage({ type: "chunk", id: request.id, key: request.key, x: request.x, y: request.y,
      elapsedMs: performance.now() - startedAt, png: buffer }, [buffer]);
  } catch (error) {
    self.postMessage({ type: "chunk-error", id: request.id, key: request.key,
      message: error instanceof Error ? error.message : String(error) });
  }
  busy = false;
  setTimeout(processNext, 0);
}

self.addEventListener("message", ({ data }) => {
  if (!initialized || data.type !== "chunk") return;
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

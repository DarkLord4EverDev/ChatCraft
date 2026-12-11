import init, { render_map } from "./pkg/playground.js";

let initialized = false;

self.addEventListener("message", (event) => {
  const request = event.data;
  if (!initialized || request.type === "init") return;

  const startedAt = performance.now();
  try {
    const png = render_map(
      BigInt(request.seed),
      BigInt(request.x),
      BigInt(request.y),
      request.width,
      request.height
    );
    const buffer = png.buffer.slice(
      png.byteOffset,
      png.byteOffset + png.byteLength
    );
    self.postMessage({
      type: "result",
      id: request.id,
      seed: request.seed,
      x: request.x,
      y: request.y,
      width: request.width,
      height: request.height,
      elapsedMs: performance.now() - startedAt,
      png: buffer,
    }, [buffer]);
  } catch (error) {
    self.postMessage({
      type: "error",
      id: request.id,
      message: error instanceof Error ? error.message : String(error),
    });
  }
});

try {
  await init();
  initialized = true;
  self.postMessage({ type: "ready" });
} catch (error) {
  self.postMessage({
    type: "init-error",
    message: error instanceof Error ? error.message : String(error),
  });
}

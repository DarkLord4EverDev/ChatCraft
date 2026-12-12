import init, { WorldRenderer } from "./pkg/playground.js";

let initialized = false;
let renderer = null;
let rendererSeed = null;
const queue = [];
let busy = false;
const workerInitStartedAt = performance.now();

function processNext() {
  if (!initialized || busy || queue.length === 0) return;
  busy = true;
  const request = queue.shift();
  const startedAt = performance.now();
  try {
    if (rendererSeed !== request.seed || request.type === "benchmark-wasm") {
      const constructorStartedAt = performance.now();
      renderer = new WorldRenderer(BigInt(request.seed));
      rendererSeed = request.seed;
      if (request.type === "benchmark-wasm") request.constructorMs = performance.now() - constructorStartedAt;
    }
    if (request.type === "benchmark-wasm") {
      const warmupIterations = Math.max(0, Math.min(100, Number(request.warmupIterations) || 0));
      const iterations = Math.max(1, Math.min(1000, Number(request.iterations) || 120));
      for (let index = 0; index < warmupIterations; index++) {
        renderer.render_cartographic_chunk(BigInt(index * 64), BigInt((index % 3) * 64), 1, false, true);
      }
      const samples = [];
      for (let index = 0; index < iterations; index++) {
        const sampleStartedAt = performance.now();
        const coordinate = warmupIterations + index;
        renderer.render_cartographic_chunk(BigInt(coordinate * 64), BigInt((coordinate % 3) * 64), 1, false, true);
        samples.push(performance.now() - sampleStartedAt);
      }
      const elapsedMs = samples.reduce((sum, value) => sum + value, 0);
      const sorted = [...samples].sort((a, b) => a - b);
      const percentile = (fraction) => sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * fraction) - 1)];
      self.postMessage({ type: "benchmark-result", id: request.id, iterations: samples.length,
        warmupIterations, constructorMs: request.constructorMs ?? 0, elapsedMs,
        averageMs: samples.length ? elapsedMs / samples.length : 0,
        medianMs: percentile(.5), p95Ms: percentile(.95),
        minMs: sorted[0] ?? null, maxMs: sorted[sorted.length - 1] ?? null,
        chunksPerSecond: elapsedMs > 0 ? samples.length * 1000 / elapsedMs : 0,
        samples, workerTotalMs: performance.now() - startedAt });
    } else if (request.type === "inspect") {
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
    const message = error instanceof Error ? error.message : String(error);
    self.postMessage({ type: request.type === "benchmark-wasm" ? "benchmark-error" : request.type === "inspect" ? "inspection-error" : "chunk-error",
      id: request.id, key: request.key, message });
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
  if (data.type !== "chunk" && data.type !== "inspect" && data.type !== "benchmark-wasm") return;
  queue.push(data);
  processNext();
});

try {
  await init();
  initialized = true;
  self.postMessage({ type: "ready", wasmInitMs: performance.now() - workerInitStartedAt });
} catch (error) {
  self.postMessage({ type: "init-error", message: error instanceof Error ? error.message : String(error) });
}

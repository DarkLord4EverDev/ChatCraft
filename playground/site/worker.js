import init, { WorldRenderer } from "./pkg/playground.js";

let initialized = false;
let renderer = null;
let rendererSeed = null;
const queue = [];
let busy = false;
const workerInitStartedAt = performance.now();

function percentile(values, fraction) {
  if (!values.length) return null;
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * fraction) - 1)];
}

function summarize(values) {
  if (!values.length) return { samples: 0, averageMs: null, medianMs: null, p95Ms: null, minMs: null, maxMs: null };
  const total = values.reduce((sum, value) => sum + value, 0);
  return {
    samples: values.length,
    averageMs: total / values.length,
    medianMs: percentile(values, 0.5),
    p95Ms: percentile(values, 0.95),
    minMs: Math.min(...values),
    maxMs: Math.max(...values),
  };
}

// A fixed, spatially distributed set. Every pass visits the same coordinates
// in the same order, allowing coordinate cost to be compared across passes.
function benchmarkCoordinates() {
  const coordinates = [];
  for (let row = 0; row < 5; row++) {
    for (let column = 0; column < 6; column++) {
      coordinates.push({
        x: (column - 2) * 4096 + (row % 2) * 128,
        y: (row - 2) * 4096 + column * 192,
      });
    }
  }
  return coordinates;
}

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
      const requestedIterations = Math.max(1, Math.min(1000, Number(request.iterations) || 120));
      const coordinates = benchmarkCoordinates();
      const repetitions = Math.ceil(requestedIterations / coordinates.length);

      // Warm up at separate coordinates so measured coordinates begin from a
      // consistent state. Warm-up timings are deliberately not included.
      for (let index = 0; index < warmupIterations; index++) {
        const x = 1_000_000 + index * 4096;
        const y = -1_000_000 - index * 2048;
        renderer.render_cartographic_chunk(BigInt(x), BigInt(y), 1, false, true);
      }

      const samples = [];
      const byCoordinate = coordinates.map((coordinate, coordinateIndex) => ({
        coordinateIndex, ...coordinate, durations: [],
      }));
      const byPass = [];
      for (let pass = 0; pass < repetitions; pass++) {
        const passStartedAt = performance.now();
        const passDurations = [];
        for (let coordinateIndex = 0; coordinateIndex < coordinates.length; coordinateIndex++) {
          const coordinate = coordinates[coordinateIndex];
          const sampleStartedAt = performance.now();
          const png = renderer.render_cartographic_chunk(
            BigInt(coordinate.x), BigInt(coordinate.y), 1, false, true
          );
          const elapsedMs = performance.now() - sampleStartedAt;
          const renderDiagnostics = JSON.parse(renderer.last_render_diagnostics_json());
          const sample = {
            index: samples.length,
            pass,
            coordinateIndex,
            x: coordinate.x,
            y: coordinate.y,
            elapsedMs,
            pngBytes: png.length,
            renderDiagnostics,
          };
          samples.push(sample);
          passDurations.push(elapsedMs);
          byCoordinate[coordinateIndex].durations.push(elapsedMs);
        }
        byPass.push({ pass, ...summarize(passDurations), wallMs: performance.now() - passStartedAt });
      }

      const elapsedMs = samples.reduce((sum, sample) => sum + sample.elapsedMs, 0);
      const durations = samples.map((sample) => sample.elapsedMs);
      const diagnosticKeys = [
        "riverCacheHits", "riverCacheMisses", "riverCacheEvictions", "riverRegionsBuilt",
        "hydrologySamplingMs", "drainageSolveMs", "terrainSamplingMs",
        "colorAndRiverLookupMs", "pngEncodingMs",
      ];
      const renderDiagnostics = Object.fromEntries(diagnosticKeys.map((key) => [
        key, samples.reduce((sum, sample) => sum + sample.renderDiagnostics[key], 0),
      ]));
      renderDiagnostics.renderCount = samples.length;
      renderDiagnostics.averageHydrologySamplingMs = renderDiagnostics.hydrologySamplingMs / samples.length;
      renderDiagnostics.averageDrainageSolveMs = renderDiagnostics.drainageSolveMs / samples.length;
      renderDiagnostics.averageTerrainSamplingMs = renderDiagnostics.terrainSamplingMs / samples.length;
      renderDiagnostics.averageColorAndRiverLookupMs = renderDiagnostics.colorAndRiverLookupMs / samples.length;
      renderDiagnostics.averagePngEncodingMs = renderDiagnostics.pngEncodingMs / samples.length;
      const coordinateResults = byCoordinate.map(({ coordinateIndex, x, y, durations: values }) => ({
        coordinateIndex, x, y, ...summarize(values), passDurationsMs: values,
      }));
      self.postMessage({
        type: "benchmark-result",
        id: request.id,
        benchmarkSchemaVersion: 4,
        workload: "Rust/WASM cartographic chunk render including PNG encoding",
        iterations: samples.length,
        requestedIterations,
        warmupIterations,
        coordinateCount: coordinates.length,
        repetitions,
        constructorMs: request.constructorMs ?? 0,
        elapsedMs,
        ...summarize(durations),
        chunksPerSecond: elapsedMs > 0 ? samples.length * 1000 / elapsedMs : 0,
        samples,
        renderDiagnostics,
        coordinateResults,
        passResults: byPass,
        workerTotalMs: performance.now() - startedAt,
      });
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

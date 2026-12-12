import { createMapRenderer } from "./gpu-renderer.js";
import { runComputeComparison } from "./compute-benchmark.js";
const $ = (id) => document.getElementById(id);
const canvas = $("world-map");
const gpuCanvas = $("world-map-gpu");
const ctx = canvas.getContext("2d");
const gpuRenderer = createMapRenderer(gpuCanvas);
const viewport = $("map-viewport");
const CHUNK = 64;
const MAX_CACHE = 512;
let riversEnabled = true;
const MIN_ZOOM = 1 / 256;
const MAX_ZOOM = 8;
const MAX_LOD_SCALE = 256;
const MAX_SEED = 18_446_744_073_709_551_615n;
let seed = "42";
let centerX = 0;
let centerY = 0;
let zoom = 2;
let worker;
let workerReady = false;
let wasmBenchmarkId = 0;
const wasmBenchmarkRequests = new Map();
let wasmInitMs = null;
let requestId = 0;
let queue = [];
let pending = new Map();
const cache = new Map();
const sitesByChunk = new Map();
const structuresByChunk = new Map();
const activePointers = new Map();
let pinch = null;
let dirty = true;
let dragging = null;
let cursor = { x: 0, y: 0 };
let raf = 0;
let lastMapDrawMs = 0;
let mapRedraws = 0;
let chunksGenerated = 0;
let lastBitmapMs = 0;
let totalBitmapMs = 0;
let bitmapCreates = 0;
const requestStarted = new Map();
let chunkLatencySamples = [];
let chunkGenerationSamples = [];
let statsRaf = 0;
let statsLastUpdate = 0;
let statsWindowStart = 0;
let statsWindowFrames = 0;
let displayFps = 0;
const benchmark = { running: false, cancelled: false, failed: "", report: "", scenario: "", generationSamples: [], latencySamples: [], maxPending: 0, maxQueue: 0 };
let benchmarkLockedControls = [];

function validSeed() {
  const value = $("seed").value.trim();
  if (!/^\d+$/.test(value) || BigInt(value) > MAX_SEED) throw new Error("Seed must be an unsigned 64-bit integer.");
  return value;
}
function resize() {
  const rect = viewport.getBoundingClientRect();
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.max(1, Math.round(rect.width * dpr));
  const h = Math.max(1, Math.round(rect.height * dpr));
  if (canvas.width !== w || canvas.height !== h || gpuCanvas.width !== w || gpuCanvas.height !== h) {
    canvas.width = w; canvas.height = h;
    gpuCanvas.width = w; gpuCanvas.height = h;
    dirty = true;
  }
  zoom = Math.max(minimumZoom(), zoom);
  draw();
}
function worldAt(px, py) {
  return { x: centerX + (px - canvas.width / 2) / zoom, y: centerY + (py - canvas.height / 2) / zoom };
}
function lodScale() {
  if (zoom >= 1) return 1;
  return Math.min(MAX_LOD_SCALE, 2 ** Math.ceil(Math.log2(1 / zoom)));
}
function worldChunkSize(scale = lodScale()) { return CHUNK * scale; }
function chunkOrigin(cx, cy, scale) {
  const size = worldChunkSize(scale);
  return { x: cx * size, y: cy * size };
}
function keyFor(x, y, scale, contours = $("layer-biome-contours").checked) {
  return seed + ":" + (contours ? "contours:" : "plain:") + (riversEnabled ? "rivers:" : "dry:") + scale + ":" + x + ":" + y;
}
function visibleChunks() {
  const scale = lodScale(), size = worldChunkSize(scale);
  const halfW = canvas.width / zoom / 2, halfH = canvas.height / zoom / 2;
  const minX = Math.floor((centerX - halfW) / size) - 1;
  const maxX = Math.floor((centerX + halfW) / size) + 1;
  const minY = Math.floor((centerY - halfH) / size) - 1;
  const maxY = Math.floor((centerY + halfH) / size) + 1;
  const chunks = [];
  for (let cy = minY; cy <= maxY; cy++) for (let cx = minX; cx <= maxX; cx++) {
    const origin = chunkOrigin(cx, cy, scale);
    if (!Number.isSafeInteger(origin.x) || !Number.isSafeInteger(origin.y)) continue;
    chunks.push({ cx, cy, x: origin.x, y: origin.y, scale,
      key: keyFor(origin.x, origin.y, scale), contours: $("layer-biome-contours").checked,
      distance: (origin.x + size / 2 - centerX) ** 2 + (origin.y + size / 2 - centerY) ** 2 });
  }
  return chunks.sort((a, b) => a.distance - b.distance).slice(0, MAX_CACHE);
}
function enqueueVisible() {
  if (!workerReady) return;
  const visible = visibleChunks();
  const wanted = new Set(visible.map((item) => item.key));
  queue = queue.filter((item) => wanted.has(item.key));
  worker.postMessage({ type: "cancel-pending", seed });
  for (const item of visible) {
    if (cache.has(item.key) || pending.has(item.key) || queue.some((queued) => queued.key === item.key)) continue;
    queue.push({ ...item, id: ++requestId });
  }
  queue.sort((a, b) => a.distance - b.distance);
  if (benchmark.running) benchmark.maxQueue = Math.max(benchmark.maxQueue, queue.length);
  dispatch();
  $("chunk-count").textContent = visible.length + " chunks in view";
  $("render-readout").textContent = cache.size + " chunks cached";
  $("map-loading").hidden = pending.size === 0 && queue.length === 0;
}
function dispatch() {
  while (workerReady && pending.size < 2 && queue.length) {
    const item = queue.shift();
    pending.set(item.key, item.id);
    if (benchmark.running) benchmark.maxPending = Math.max(benchmark.maxPending, pending.size);
    requestStarted.set(item.id, performance.now());
    worker.postMessage({ type: "chunk", id: item.id, key: item.key, seed, x: item.x, y: item.y, scale: item.scale, contours: item.contours, rivers: riversEnabled });
  }
  $("map-loading").hidden = pending.size === 0 && queue.length === 0;
}
function markDirty() {
  dirty = true;
  if (!raf) raf = requestAnimationFrame(() => { raf = 0; draw(); enqueueVisible(); });
}
function formatZoom(value) {
  if (value >= 1) return Number(value.toFixed(2)).toString() + "×";
  return Number(value.toPrecision(3)).toString() + "×";
}
function draw() {
  if (!dirty) return;
  const drawStartedAt = performance.now();
  dirty = false;
  const w = canvas.width, h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  if (gpuRenderer.available) gpuRenderer.beginFrame(w, h);
  else { ctx.fillStyle = "#0b130e"; ctx.fillRect(0, 0, w, h); }
  const scale = lodScale(), chunkWorld = worldChunkSize(scale);
  const halfW = w / zoom / 2, halfH = h / zoom / 2;
  const left = centerX - halfW, top = centerY - halfH;
  const minX = Math.floor(left / chunkWorld) - 1, maxX = Math.floor((centerX + halfW) / chunkWorld) + 1;
  const minY = Math.floor(top / chunkWorld) - 1, maxY = Math.floor((centerY + halfH) / chunkWorld) + 1;
  for (let cy = minY; cy <= maxY; cy++) for (let cx = minX; cx <= maxX; cx++) {
    const x = cx * chunkWorld, y = cy * chunkWorld;
    const key = keyFor(x, y, scale), bitmap = cache.get(key);
    const sx = (x - left) * zoom, sy = (y - top) * zoom, size = chunkWorld * zoom;
    if (bitmap) {
      cache.delete(key); cache.set(key, bitmap);
      if (!gpuRenderer.drawTile(key, sx, sy, size + .5, size + .5)) {
        ctx.imageSmoothingEnabled = false;
        ctx.drawImage(bitmap, sx, sy, size + .5, size + .5);
      }
    } else if (!gpuRenderer.available) {
      ctx.fillStyle = "#18241b"; ctx.fillRect(sx, sy, size + .5, size + .5);
    }
    if ($("layer-chunks").checked && scale === 1 && zoom >= 1.25) {
      ctx.strokeStyle = "rgba(218,235,211,.23)"; ctx.lineWidth = 1;
      ctx.strokeRect(Math.round(sx) + .5, Math.round(sy) + .5, size, size);
    }
  }
  if ($("layer-sites").checked) {
    for (const sites of sitesByChunk.values()) for (const site of sites) {
      const markerX = (site.x - left) * zoom, markerY = (site.y - top) * zoom;
      ctx.fillStyle = "#f5e7a1"; ctx.strokeStyle = "#263326"; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.arc(markerX, markerY, Math.max(3, Math.min(7, 5 * zoom)), 0, Math.PI * 2);
      ctx.fill(); ctx.stroke();
    }
  }
  if ($("layer-structures").checked) {
    const categoryColors = {
      Settlement: "#f0c66e", Industry: "#d69b68", Maritime: "#78c8df",
      Landmark: "#c2a1ed", Dungeon: "#e58b8b", Wilderness: "#a7c98a"
    };
    for (const structures of structuresByChunk.values()) for (const structure of structures) {
      const x = (structure.x - left) * zoom, y = (structure.y - top) * zoom;
      const width = Math.max(4, Math.min(28, structure.width * zoom));
      const height = Math.max(4, Math.min(28, structure.height * zoom));
      const color = categoryColors[structure.category] || "#d5d9d1";
      ctx.fillStyle = color + "35"; ctx.strokeStyle = color; ctx.lineWidth = Math.max(1, Math.min(2, zoom));
      ctx.fillRect(x, y, width, height); ctx.strokeRect(x, y, width, height);
      ctx.fillStyle = color;
      ctx.beginPath(); ctx.arc(x + width / 2, y + height / 2, Math.max(2, Math.min(4, 3 * zoom)), 0, Math.PI * 2);
      ctx.fill();
    }
  }
  const center = worldAt(cursor.x, cursor.y);
  $("cursor-readout").textContent = "X " + Math.floor(center.x) + " · Y " + Math.floor(center.y);
  $("center-readout").textContent = "Center: " + Math.round(centerX) + ", " + Math.round(centerY);
  $("zoom-label").textContent = formatZoom(zoom);
  $("zoom-label").title = "Range " + formatZoom(minimumZoom()) + "–8× · +/− changes zoom by 1.5× per tap";
  lastMapDrawMs = performance.now() - drawStartedAt;
  mapRedraws++;
}
function invalidateSeed() {
  seed = validSeed();
  for (const [key, bitmap] of cache) {
    gpuRenderer.remove(key);
    bitmap.close();
  }
  cache.clear(); sitesByChunk.clear(); structuresByChunk.clear(); pending.clear(); requestStarted.clear(); queue = [];
  markDirty();
}
function updateUrl() {
  const url = new URL(location.href);
  url.searchParams.set("seed", seed); url.searchParams.set("x", Math.round(centerX));
  url.searchParams.set("y", Math.round(centerY)); url.searchParams.set("zoom", zoom);
  history.replaceState(null, "", url);
}
function panTo(x, y) {
  centerX = x; centerY = y;
  $("goto-x").value = Math.round(x); $("goto-y").value = Math.round(y);
  updateUrl(); markDirty();
}
function minimumZoom() {
  const targetChunkPixels = Math.sqrt((canvas.width * canvas.height) / (MAX_CACHE * 0.7));
  return Math.max(MIN_ZOOM, targetChunkPixels / (CHUNK * MAX_LOD_SCALE));
}
function setZoom(next, anchorX = canvas.width / 2, anchorY = canvas.height / 2) {
  const before = worldAt(anchorX, anchorY);
  zoom = Math.max(minimumZoom(), Math.min(MAX_ZOOM, next));
  centerX = before.x - (anchorX - canvas.width / 2) / zoom;
  centerY = before.y - (anchorY - canvas.height / 2) / zoom;
  updateUrl(); markDirty();
}
// Both real controls and the benchmark use this normalized input path.
function applyMapInput(action) {
  if (action.type === "zoom") setZoom(zoom * action.factor, action.anchorX, action.anchorY);
  else if (action.type === "pan-by") panTo(centerX + action.dx, centerY + action.dy);
  else if (action.type === "pan-to") panTo(action.x, action.y);
  else if (action.type === "view") {
    zoom = Math.max(minimumZoom(), Math.min(MAX_ZOOM, action.zoom));
    centerX = action.centerX; centerY = action.centerY;
    $("goto-x").value = Math.round(centerX); $("goto-y").value = Math.round(centerY);
    updateUrl(); markDirty();
  }
}
function handleWorker({ data }) {
  if (data.type === "ready") {
    workerReady = true;
    wasmInitMs = Number.isFinite(data.wasmInitMs) ? data.wasmInitMs : null;
    $("engine-status").textContent = gpuRenderer.available ? "Rust engine · WebGL2 map" : "Rust engine · Canvas2D fallback";
    markDirty(); return;
  }
  if (data.type === "benchmark-result" || data.type === "benchmark-error") {
    const resolve = wasmBenchmarkRequests.get(data.id);
    if (resolve) { wasmBenchmarkRequests.delete(data.id); resolve(data.type === "benchmark-error" ? { error: data.message } : data); }
    return;
  }
  if (data.type === "init-error") {
    $("map-error").textContent = data.message; $("map-error").hidden = false; return;
  }
  if (data.type === "inspection" || data.type === "inspection-error") {
    if (!data.key.startsWith(seed + ":inspect:")) return;
    if (data.type === "inspection-error") { $("inspect-description").textContent = data.message; return; }
    try {
      const overview = JSON.parse(data.overview);
      const chunkKey = overview.chunk.join(":");
      sitesByChunk.delete(chunkKey);
      sitesByChunk.set(chunkKey, overview.sites);
      structuresByChunk.delete(chunkKey);
      structuresByChunk.set(chunkKey, overview.structures || []);
      while (sitesByChunk.size > 64) {
        const oldest = sitesByChunk.keys().next().value;
        sitesByChunk.delete(oldest);
        structuresByChunk.delete(oldest);
      }
      $("inspect-title").textContent = "Chunk (" + overview.chunk.join(", ") + ")";
      const biomeSummary = Object.entries(overview.biomes)
        .map(([biome, count]) => biome + " " + count)
        .join(" · ");
      const siteSummary = overview.sites.length === 0
        ? "No generated sites"
        : overview.sites.map(site => site.kind + " [" + site.category + "] · (" + site.x + ", " + site.y + ") · " + site.activities.join(", ")).join(" | ");
      const structureSummary = (overview.structures || []).length === 0
        ? "No generated structures"
        : overview.structures.map(item => item.kind + " [" + item.category + "] · (" + item.x + ", " + item.y + ") · " + item.width + "×" + item.height).join(" | ");
      const activitySummary = (overview.activities || []).join(", ") || "None";
      $("inspect-description").textContent = "Biomes: " + biomeSummary + ". Sites: " + siteSummary +
        ". Structures: " + structureSummary + ". Activities: " + activitySummary + ".";
      markDirty();
    } catch (error) { $("inspect-description").textContent = "Could not read chunk overview: " + error.message; }
    return;
  }
  if (data.type !== "chunk" && data.type !== "chunk-error") return;
  if (pending.get(data.key) === data.id) pending.delete(data.key);
  const startedAt = requestStarted.get(data.id);
  if (startedAt !== undefined && (data.type === "chunk" || data.type === "chunk-error")) {
    const latency = performance.now() - startedAt;
    chunkLatencySamples.push(latency);
    if (benchmark.running) benchmark.latencySamples.push(latency);
    if (chunkLatencySamples.length > 30) chunkLatencySamples.shift();
    requestStarted.delete(data.id);
  }
  if (data.type === "chunk") {
    if (Number.isFinite(data.elapsedMs)) {
      chunkGenerationSamples.push(data.elapsedMs);
      if (benchmark.running) benchmark.generationSamples.push(data.elapsedMs);
      if (chunkGenerationSamples.length > 30) chunkGenerationSamples.shift();
    }
    const current = new URLSearchParams(location.search).get("seed") || $("seed").value;
    if (data.key.startsWith(current + ":")) {
      const blob = new Blob([data.png], { type: "image/png" });
      const bitmapStartedAt = performance.now();
      createImageBitmap(blob).then((bitmap) => {
        lastBitmapMs = performance.now() - bitmapStartedAt;
        totalBitmapMs += lastBitmapMs;
        bitmapCreates++;
        if (data.key.startsWith(seed + ":")) {
          const old = cache.get(data.key);
          if (old) { gpuRenderer.remove(data.key); old.close(); }
          cache.set(data.key, bitmap);
          chunksGenerated++;
          gpuRenderer.upload(data.key, bitmap);
          while (cache.size > MAX_CACHE) {
            const [oldKey, oldBitmap] = cache.entries().next().value;
            cache.delete(oldKey);
            gpuRenderer.remove(oldKey);
            oldBitmap.close();
          }
          markDirty();
        } else bitmap.close();
      }).catch(() => {});
    }
  } else {
    $("map-error").textContent = data.message; $("map-error").hidden = false;
  }
  dispatch();
  $("render-readout").textContent = cache.size + " chunks cached";
}

function formatBytes(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  const index = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  return (bytes / 1024 ** index).toFixed(index === 0 ? 0 : 1) + " " + units[index];
}
function setStat(id, value) {
  const element = $(id);
  if (element) element.textContent = String(value);
}
function updateStats() {
  const bitmapBytes = [...cache.values()].reduce((total, bitmap) => total + bitmap.width * bitmap.height * 4, 0);
  const gpuInfo = gpuRenderer.getInfo();
  const averageLatency = chunkLatencySamples.length
    ? chunkLatencySamples.reduce((sum, value) => sum + value, 0) / chunkLatencySamples.length
    : null;
  const averageGeneration = chunkGenerationSamples.length
    ? chunkGenerationSamples.reduce((sum, value) => sum + value, 0) / chunkGenerationSamples.length
    : null;
  const dpr = canvas.width / Math.max(1, canvas.getBoundingClientRect().width);
  setStat("stat-renderer", gpuInfo.available ? "WebGL 2 · textured tiles" : "Canvas 2D fallback");
  setStat("stat-gpu", gpuInfo.renderer || "Not exposed by browser");
  setStat("stat-fps", displayFps ? displayFps + " FPS (requestAnimationFrame)" : "Sampling…");
  setStat("stat-frame-time", lastMapDrawMs ? lastMapDrawMs.toFixed(2) + " ms" : "No redraw yet");
  setStat("stat-draw-calls", gpuInfo.frameDrawCalls);
  setStat("stat-redraws", mapRedraws);
  setStat("stat-uploads", gpuInfo.textureUploads + " total · " + gpuInfo.lastUploadMs.toFixed(2) + " ms last");
  setStat("stat-resolution", canvas.width + " × " + canvas.height + " · " + dpr.toFixed(2) + "×");
  setStat("stat-visible", visibleChunks().length);
  setStat("stat-cache", cache.size + " · " + gpuInfo.textureCount);
  setStat("stat-bitmap-memory", formatBytes(bitmapBytes));
  setStat("stat-gpu-memory", formatBytes(gpuInfo.textureBytes));
  setStat("stat-queue", pending.size + " active · " + queue.length + " waiting");
  setStat("stat-generated", chunksGenerated);
  setStat("stat-generation-time", averageGeneration === null ? "Waiting for chunks" : averageGeneration.toFixed(1) + " ms");
  setStat("stat-roundtrip", averageLatency === null ? "Waiting for chunks" : averageLatency.toFixed(1) + " ms");
  setStat("stat-world", "Seed " + seed + " · " + Math.round(centerX) + ", " + Math.round(centerY) + " · Zoom " + zoom.toFixed(2) + "×");
}
function sampleStats(now) {
  if ($("stats-panel").hidden) {
    statsRaf = 0;
    return;
  }
  statsWindowFrames++;
  if (!statsWindowStart) statsWindowStart = now;
  const elapsed = now - statsWindowStart;
  if (elapsed >= 1000) {
    displayFps = Math.round(statsWindowFrames * 1000 / elapsed);
    statsWindowFrames = 0;
    statsWindowStart = now;
  }
  if (now - statsLastUpdate >= 500) {
    updateStats();
    statsLastUpdate = now;
  }
  statsRaf = requestAnimationFrame(sampleStats);
}
function toggleStats() {
  const panel = $("stats-panel");
  panel.hidden = !panel.hidden;
  $("stats-toggle").setAttribute("aria-expanded", String(!panel.hidden));
  $("stats-toggle").setAttribute("aria-label", panel.hidden ? "Show performance statistics" : "Hide performance statistics");
  $("stats-toggle").setAttribute("aria-pressed", String(!panel.hidden));
  if (!panel.hidden) {
    statsWindowStart = 0;
    statsWindowFrames = 0;
    statsLastUpdate = 0;
    updateStats();
    if (!statsRaf) statsRaf = requestAnimationFrame(sampleStats);
  } else if (statsRaf) {
    cancelAnimationFrame(statsRaf);
    statsRaf = 0;
  }
}
async function copyStats() {
  updateStats();
  const rows = [...$("stats-panel").querySelectorAll("dl dt")].map((label) =>
    label.textContent + ": " + (label.nextElementSibling?.textContent || "—"));
  const text = ["ChatCraft · Stats for nerds", ...rows,
    ...(benchmark.report ? ["", benchmark.report] : [])].join("\n");
  const button = $("stats-copy");
  try {
    await navigator.clipboard.writeText(text);
    button.textContent = "Copied";
  } catch {
    const fallback = document.createElement("textarea");
    fallback.value = text;
    fallback.setAttribute("readonly", "");
    fallback.style.position = "fixed";
    fallback.style.opacity = "0";
    document.body.append(fallback);
    fallback.select();
    const copied = document.execCommand("copy");
    fallback.remove();
    button.textContent = copied ? "Copied" : "Copy failed";
  }
  window.setTimeout(() => { button.textContent = "Copy"; }, 1400);
}


function toggleBenchmark() {
  if (benchmark.running) return;
  const panel = $("benchmark-panel");
  panel.hidden = !panel.hidden;
  $("benchmark-toggle").setAttribute("aria-expanded", String(!panel.hidden));
  $("benchmark-toggle").setAttribute("aria-label", panel.hidden ? "Open benchmark" : "Close benchmark");
  $("benchmark-toggle").setAttribute("aria-pressed", String(!panel.hidden));
}
function lockBenchmarkInputs(locked) {
  if (locked) {
    benchmarkLockedControls = [...document.querySelectorAll(".toolbar button,.toolbar input,.map-tools button,.layers input")]
      .map((element) => ({ element, disabled: element.disabled }));
    for (const item of benchmarkLockedControls) item.element.disabled = true;
    viewport.classList.add("benchmark-running");
  } else {
    for (const item of benchmarkLockedControls) item.element.disabled = item.disabled;
    benchmarkLockedControls = [];
    viewport.classList.remove("benchmark-running");
  }
}
function clearChunkCache() {
  for (const [key, bitmap] of cache) {
    gpuRenderer.remove(key);
    bitmap.close();
  }
  cache.clear();
  sitesByChunk.clear();
  structuresByChunk.clear();
  pending.clear();
  requestStarted.clear();
  queue = [];
}
function waitForVisibleChunks(timeoutMs = 45000, redrawBaseline = mapRedraws) {
  return new Promise((resolve) => {
    const started = performance.now();
    const check = () => {
      const visible = visibleChunks();
      const ready = visible.length > 0 && visible.every((item) => cache.has(item.key));
      if (ready && pending.size === 0 && queue.length === 0 && mapRedraws > redrawBaseline) return resolve({ ready: true, visible: visible.length, redrawn: true });
      if (benchmark.cancelled || performance.now() - started >= timeoutMs) {
        return resolve({ ready: false, visible: visible.length, redrawn: mapRedraws > redrawBaseline, timedOut: !benchmark.cancelled });
      }
      requestAnimationFrame(check);
    };
    check();
  });
}
function percentile(values, fraction) {
  if (!values.length) return null;
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * fraction) - 1)];
}
function average(values) {
  return values.length ? values.reduce((sum, value) => sum + value, 0) / values.length : null;
}
function benchmarkSnapshot() {
  const gpu = gpuRenderer.getInfo();
  return { generated: chunksGenerated, uploads: gpu.textureUploads, redraws: mapRedraws,
    generation: [...benchmark.generationSamples], latency: [...benchmark.latencySamples],
    uploadMs: gpu.totalUploadMs || 0, bitmapMs: totalBitmapMs, bitmapCreates,
    cacheEntries: cache.size, pending: pending.size, queued: queue.length };
}
function formatMetric(value) {
  return value === null || value === undefined ? "n/a" : value.toFixed(2) + " ms";
}

function runWasmBenchmark(iterations = 120, warmupIterations = 12) {
  return new Promise((resolve) => {
    const id = ++wasmBenchmarkId;
    const timeout = window.setTimeout(() => {
      wasmBenchmarkRequests.delete(id);
      resolve({ error: "WASM worker benchmark timed out." });
    }, 120000);
    const sentAt = performance.now();
    wasmBenchmarkRequests.set(id, (result) => {
      window.clearTimeout(timeout);
      result.roundTripMs = performance.now() - sentAt;
      resolve(result);
    });
    worker.postMessage({ type: "benchmark-wasm", id, seed: "42424242", iterations, warmupIterations });
  });
}

function readRuntimeMemory() {
  try {
    const memory = performance.memory;
    return memory ? { usedJSHeapSize: memory.usedJSHeapSize, totalJSHeapSize: memory.totalJSHeapSize, jsHeapSizeLimit: memory.jsHeapSizeLimit } : null;
  } catch { return null; }
}
function startFramePacingSampler({ redrawMap = false } = {}) {
  const intervals = [];
  const drawDurations = [];
  let previous = 0, active = true, rafId = 0, stopped = false, result = null;
  const sample = (now) => {
    if (previous) intervals.push(now - previous);
    previous = now;
    if (redrawMap) {
      dirty = true;
      draw();
      drawDurations.push(lastMapDrawMs);
    }
    if (active) rafId = requestAnimationFrame(sample);
  };
  rafId = requestAnimationFrame(sample);
  return {
    stop() {
      if (stopped) return result;
      stopped = true;
      active = false;
      cancelAnimationFrame(rafId);
      const sorted = [...intervals].sort((a, b) => a - b);
      const sortedDraws = [...drawDurations].sort((a, b) => a - b);
      const at = (values, fraction) => values.length ? values[Math.min(values.length - 1, Math.ceil(values.length * fraction) - 1)] : null;
      result = { durationMs: intervals.length ? intervals.reduce((sum, value) => sum + value, 0) : 0,
        samples: intervals.length, medianMs: at(sorted, .5), p95Ms: at(sorted, .95), maxMs: sorted.length ? sorted[sorted.length - 1] : null,
        over16_7ms: intervals.filter((value) => value > 16.7).length,
        over33_3ms: intervals.filter((value) => value > 33.3).length,
        drawDuration: { samples: drawDurations.length,
          averageMs: drawDurations.length ? drawDurations.reduce((sum, value) => sum + value, 0) / drawDurations.length : null,
          medianMs: at(sortedDraws, .5), p95Ms: at(sortedDraws, .95),
          maxMs: sortedDraws.length ? sortedDraws[sortedDraws.length - 1] : null,
          over8ms: drawDurations.filter((value) => value > 8).length,
          over16_7ms: drawDurations.filter((value) => value > 16.7).length } };
      return result;
    }
  };
}
async function waitForFramePacing(durationMs) {
  const started = performance.now();
  return new Promise((resolve) => {
    const tick = () => {
      const elapsedMs = performance.now() - started;
      if (benchmark.cancelled || elapsedMs >= durationMs) {
        resolve({ elapsedMs, cancelled: benchmark.cancelled });
        return;
      }
      $("benchmark-status").textContent = "Sampling frame pacing… " + Math.min(durationMs, elapsedMs).toFixed(0) + " / " + durationMs + " ms";
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
}
function runtimeMemorySnapshot() {
  const gpu = gpuRenderer.getInfo();
  const bitmapBytes = [...cache.values()].reduce((total, bitmap) => total + bitmap.width * bitmap.height * 4, 0);
  return { jsHeap: readRuntimeMemory(), bitmapBytes, gpuTextureBytes: gpu.textureBytes, cachedChunks: cache.size };
}
async function runComputeLab() {
  if (benchmark.running || !workerReady) {
    if (!workerReady) $("benchmark-status").textContent = "World engine is still starting.";
    return;
  }
  benchmark.running = true;
  benchmark.cancelled = false;
  $("benchmark-run").disabled = true;
  $("benchmark-lab-run").disabled = true;
  $("benchmark-stop").disabled = false;
  $("benchmark-copy").disabled = true;
  $("benchmark-state").textContent = "RUNNING";
  $("benchmark-progress-bar").style.width = "0%";
  $("benchmark-results").textContent = "CPU / GPU lab in progress…";
  lockBenchmarkInputs(true);
  const startedAt = new Date().toISOString();
  const started = performance.now();
  const memoryBefore = runtimeMemorySnapshot();
  let frameSampler = null;
  try {
    $("benchmark-status").textContent = "Warming up, then measuring 30 fixed coordinates across 4 passes…";
    const wasm = await runWasmBenchmark(120, 12);
    if (wasm.error) throw new Error(wasm.error);
    $("benchmark-progress-bar").style.width = "30%";
    $("benchmark-status").textContent = "Running matched CPU and GPU shader workloads…";
    const comparison = await runComputeComparison({ width: 160, height: 160, iterations: 28, samples: 7 });
    $("benchmark-progress-bar").style.width = "65%";
    $("benchmark-status").textContent = "Starting a 30-second frame-pacing observation…";
    frameSampler = startFramePacingSampler({ redrawMap: true });
    const pacingWindow = await waitForFramePacing(30000);
    const framePacing = frameSampler.stop();
    const report = {
      schemaVersion: 4, suite: "CPU vs GPU lab", startedAt,
      durationMs: performance.now() - started,
      cancelled: pacingWindow.cancelled,
      environment: { userAgent: navigator.userAgent, viewport: canvas.width + "x" + canvas.height,
        dpr: canvas.width / Math.max(1, canvas.getBoundingClientRect().width),
        renderer: gpuRenderer.available ? "WebGL 2" : "Canvas 2D fallback", wasmInitMs },
      runtimeDiagnostics: { framePacing: { ...framePacing, targetDurationMs: 30000 }, memoryBefore, memoryAfter: runtimeMemorySnapshot() },
      wasm, comparison,
    };
    benchmark.report = renderComputeLabReport(report);
    benchmark.jsonReport = JSON.stringify(report, null, 2);
    $("benchmark-results").textContent = benchmark.report;
    $("benchmark-progress-bar").style.width = "100%";
    $("benchmark-state").textContent = report.cancelled ? "STOPPED" : "COMPLETE";
    $("benchmark-status").textContent = report.cancelled
      ? "Stopped early. Partial frame-pacing results are included."
      : "CPU / GPU lab completed, including 30 seconds of frame-pacing samples.";
    $("benchmark-copy").disabled = false;
  } catch (error) {
    benchmark.failed = error.message || "CPU / GPU lab failed.";
    $("benchmark-state").textContent = "FAILED";
    $("benchmark-status").textContent = benchmark.failed;
    $("benchmark-results").textContent = benchmark.failed;
  } finally {
    if (frameSampler) frameSampler.stop();
    lockBenchmarkInputs(false);
    benchmark.running = false;
    $("benchmark-run").disabled = false;
    $("benchmark-lab-run").disabled = false;
    $("benchmark-stop").disabled = true;
    updateStats();
  }
}
function renderComputeLabReport(report) {
  const wasm = report.wasm, cpu = report.comparison.cpu, gpu = report.comparison.gpu;
  return [
    "ChatCraft · CPU vs GPU Lab · schema v4",
    "Started: " + report.startedAt,
    "Device: " + report.environment.userAgent,
    "Viewport: " + report.environment.viewport + " · DPR " + report.environment.dpr.toFixed(2),
    "Map backend: " + report.environment.renderer,
    "WASM module initialization: " + formatMetric(report.environment.wasmInitMs),
    "",
    "RUST / WASM WORKER",
    "  Renderer construction: " + formatMetric(wasm.constructorMs),
    "  Warm-up renders (excluded): " + wasm.warmupIterations,
    "  Fixed coordinates / measured passes: " + wasm.coordinateCount + " / " + wasm.repetitions,
    "  Measured chunk renders: " + wasm.iterations + " · total " + formatMetric(wasm.elapsedMs),
    "  Per-pass avg / p95: " + wasm.passResults.map((pass) => "P" + (pass.pass + 1) + " " + formatMetric(pass.averageMs) + " / " + formatMetric(pass.p95Ms)).join(" · "),
    "  Slowest coordinate medians: " + [...wasm.coordinateResults].sort((a, b) => b.medianMs - a.medianMs).slice(0, 5).map((item) => "(" + item.x + ", " + item.y + ") " + formatMetric(item.medianMs)).join(" · "),
    "  Per chunk avg / median / p95: " + formatMetric(wasm.averageMs) + " / " + formatMetric(wasm.medianMs) + " / " + formatMetric(wasm.p95Ms),
    "  Min / max: " + formatMetric(wasm.minMs) + " / " + formatMetric(wasm.maxMs),
    "  Throughput: " + wasm.chunksPerSecond.toFixed(2) + " chunks/s · message round-trip " + formatMetric(wasm.roundTripMs),
    "  River cache hits / misses / evictions: " + wasm.renderDiagnostics.riverCacheHits + " / " + wasm.renderDiagnostics.riverCacheMisses + " / " + wasm.renderDiagnostics.riverCacheEvictions,
    "  Hydrology regions built: " + wasm.renderDiagnostics.riverRegionsBuilt,
    "  Avg terrain sampling / hydrology sampling / drainage solve: " + formatMetric(wasm.renderDiagnostics.averageTerrainSamplingMs) + " / " + formatMetric(wasm.renderDiagnostics.averageHydrologySamplingMs) + " / " + formatMetric(wasm.renderDiagnostics.averageDrainageSolveMs),
    "  Avg color + river lookup / PNG encoding: " + formatMetric(wasm.renderDiagnostics.averageColorAndRiverLookupMs) + " / " + formatMetric(wasm.renderDiagnostics.averagePngEncodingMs),
    "",
    "MATCHED CPU JAVASCRIPT SHADER WORKLOAD",
    "  Resolution: " + cpu.width + " × " + cpu.height + " · " + cpu.iterations + " iterations/pixel",
    "  Median / p95: " + formatMetric(cpu.medianMs) + " / " + formatMetric(cpu.p95Ms),
    "  Throughput: " + cpu.megapixelsPerSecond.toFixed(3) + " MPixel/s · checksum " + cpu.checksum,
    "",
    "GPU WEBGL2 SHADER WORKLOAD",
    "  Median GPU execution time: " + formatMetric(gpu.gpuMedianMs),
    "  Median CPU submission: " + formatMetric(gpu.submitMedianMs),
    "  GPU completion wall latency (fallback only): " + formatMetric(gpu.completionMedianMs) + " · p95 " + formatMetric(gpu.completionP95Ms),
    "  Fence poll count median: " + formatMetric(gpu.fencePollMedian),
    "  GPU throughput: " + (gpu.gpuMegapixelsPerSecond === null ? "n/a" : gpu.gpuMegapixelsPerSecond.toFixed(3) + " MPixel/s"),
    "  Timer queries: " + (gpu.timerQuerySupported ? "supported" : "unavailable; completion latency is not pure GPU execution time"),
    "  Completion samples: " + (gpu.completionSamples || 0) + " · disjoint samples discarded: " + gpu.disjointSamples,
    "",
    "RUNTIME DIAGNOSTICS DURING THIS SUITE",
    "  Frame-pacing window: " + (report.runtimeDiagnostics.framePacing.durationMs / 1000).toFixed(1) + "s observed / " + (report.runtimeDiagnostics.framePacing.targetDurationMs / 1000).toFixed(0) + "s target",
    "  Frame interval median / p95 / max: " + formatMetric(report.runtimeDiagnostics.framePacing.medianMs) + " / " + formatMetric(report.runtimeDiagnostics.framePacing.p95Ms) + " / " + formatMetric(report.runtimeDiagnostics.framePacing.maxMs),
    "  Frame intervals >16.7 / >33.3 ms: " + report.runtimeDiagnostics.framePacing.over16_7ms + " / " + report.runtimeDiagnostics.framePacing.over33_3ms,
    "  Map draw duration avg / median / p95 / max: " + formatMetric(report.runtimeDiagnostics.framePacing.drawDuration.averageMs) + " / " + formatMetric(report.runtimeDiagnostics.framePacing.drawDuration.medianMs) + " / " + formatMetric(report.runtimeDiagnostics.framePacing.drawDuration.p95Ms) + " / " + formatMetric(report.runtimeDiagnostics.framePacing.drawDuration.maxMs),
    "  Map draws >8 / >16.7 ms: " + report.runtimeDiagnostics.framePacing.drawDuration.over8ms + " / " + report.runtimeDiagnostics.framePacing.drawDuration.over16_7ms,
    "  Bitmap cache: " + formatBytes(report.runtimeDiagnostics.memoryAfter.bitmapBytes) + " · GPU textures: " + formatBytes(report.runtimeDiagnostics.memoryAfter.gpuTextureBytes),
    "  JS heap before / after: " + (report.runtimeDiagnostics.memoryBefore.jsHeap ? formatBytes(report.runtimeDiagnostics.memoryBefore.jsHeap.usedJSHeapSize) : "unavailable") + " / " + (report.runtimeDiagnostics.memoryAfter.jsHeap ? formatBytes(report.runtimeDiagnostics.memoryAfter.jsHeap.usedJSHeapSize) : "unavailable"),
    "",
    "GPU execution time is hardware query time only when EXT_disjoint_timer_query_webgl2 is supported. Without it, fence completion is wall-clock latency including queueing and is not pure GPU execution time. CPU submission time is not GPU execution time. CPU and GPU shader work use the same formula and dimensions; WASM chunk rendering is a separate real-engine workload, not a direct CPU/GPU equivalent.",
    "WASM v3 records each fixed coordinate and pass; the JSON includes per-coordinate and per-pass distributions. The measured WASM call includes cartographic generation and PNG encoding.",
    "Copy report copies the machine-readable JSON report."
  ].join("\n");
}

async function runBenchmarkScenario(name, action) {
  benchmark.scenario = name;
  $("benchmark-status").textContent = name + " · waiting for map to settle";
  benchmark.maxPending = 0; benchmark.maxQueue = 0;
  const before = benchmarkSnapshot();
  const viewBefore = { centerX, centerY, zoom };
  const started = performance.now();
  const actionResult = action ? await action() : null;
  const settled = await waitForVisibleChunks(45000, before.redraws);
  const elapsed = performance.now() - started;
  const after = benchmarkSnapshot();
  const generationSamples = after.generation.slice(Math.min(before.generation.length, after.generation.length));
  const latencySamples = after.latency.slice(Math.min(before.latency.length, after.latency.length));
  const generated = after.generated - before.generated;
  const viewChanged = centerX !== viewBefore.centerX || centerY !== viewBefore.centerY || zoom !== viewBefore.zoom;
  const requiresViewChange = /Zoom ladder|Zoom-out|Pan traversal|Rapid input burst|Cache churn|Return navigation/.test(name);
  const valid = settled.ready && (!requiresViewChange || viewChanged);
  if (settled.timedOut) benchmark.failed = name + " timed out while waiting for visible chunks.";
  else if (!benchmark.cancelled && !valid) benchmark.failed = name + " did not produce the expected visible view change.";
  const result = {
    name, elapsedMs: elapsed, chunks: generated,
    inputEvents: Number.isFinite(actionResult) ? actionResult : 0,
    chunksPerSecond: elapsed > 0 ? generated * 1000 / elapsed : 0,
    generationAvgMs: average(generationSamples) ?? average(after.generation),
    generationP95Ms: percentile(generationSamples.length ? generationSamples : after.generation, .95),
    roundTripAvgMs: average(latencySamples) ?? average(after.latency),
    roundTripP95Ms: percentile(latencySamples.length ? latencySamples : after.latency, .95),
    textureUploads: after.uploads - before.uploads,
    textureUploadMs: after.uploadMs - before.uploadMs,
    bitmapCreates: after.bitmapCreates - before.bitmapCreates,
    bitmapAvgMs: after.bitmapCreates > before.bitmapCreates
      ? (after.bitmapMs - before.bitmapMs) / (after.bitmapCreates - before.bitmapCreates) : null,
    redraws: after.redraws - before.redraws,
    cacheStart: before.cacheEntries, cacheEnd: after.cacheEntries,
    peakPending: benchmark.maxPending, peakQueued: benchmark.maxQueue,
    workerSamples: generationSamples.length, visibleChunks: settled.visible,
    viewChanged, completed: valid, timedOut: !!settled.timedOut,
    invalidReason: valid ? null : "Expected a changed map view and a completed redraw.",
  };
  return result;
}
function renderBenchmarkResults(report) {
  const lines = [
    "ChatCraft · Interactive benchmark",
    "Suite: Deep · Seed: 42424242 · Input path: shared map controls + layer controls",
    "User agent: " + navigator.userAgent,
    "Viewport: " + canvas.width + " × " + canvas.height + " · DPR " + (canvas.width / Math.max(1, canvas.getBoundingClientRect().width)).toFixed(2),
    "Renderer: " + (gpuRenderer.available ? "WebGL 2" : "Canvas 2D fallback"),
    "Started: " + report.startedAt,
    "Total duration: " + report.durationMs.toFixed(0) + " ms",
    "",
    ...report.scenarios.flatMap((item) => [
      item.name + (item.completed ? "" : " [INCOMPLETE]"),
      "  Duration: " + item.elapsedMs.toFixed(0) + " ms · Chunks: " + item.chunks +
        " · Throughput: " + item.chunksPerSecond.toFixed(2) + " chunks/s",
      "  Generation avg / p95: " + formatMetric(item.generationAvgMs) + " / " + formatMetric(item.generationP95Ms),
      "  Round-trip avg / p95: " + formatMetric(item.roundTripAvgMs) + " / " + formatMetric(item.roundTripP95Ms),
      "  Bitmap creation: " + item.bitmapCreates + " · avg " + formatMetric(item.bitmapAvgMs),
      "  Texture uploads: " + item.textureUploads + " · upload time " + formatMetric(item.textureUploadMs),
      "  Map redraws: " + item.redraws + " · Inputs issued: " + item.inputEvents + " · Visible chunks: " + item.visibleChunks,
      "  View changed: " + item.viewChanged + (item.invalidReason ? " · Invalid: " + item.invalidReason : ""),
      "  Cache entries: " + item.cacheStart + " → " + item.cacheEnd + " · Peak worker slots / queued: " + item.peakPending + " / " + item.peakQueued,
      "  Worker samples: " + item.workerSamples + " · Completed: " + item.completed,
    ]),
    "",
    "Zoom: +/− buttons change scale by 1.5× per tap; zoom range is viewport-dependent (minimum shown on the map) to 8×. " +
      "Workloads cover cold/warm cache, zoom and LOD transitions, pan traversal, burst input, cache churn, layer invalidation and return navigation. " +
      "Timings include normal worker, bitmap, cache and renderer work.",
  ];
  return lines.join("\n");
}
async function runBenchmark() {
  if (benchmark.running || !workerReady) {
    if (!workerReady) $("benchmark-status").textContent = "World engine is still starting.";
    return;
  }
  const original = {
    seed, centerX, centerY, zoom, riversEnabled,
    contours: $("layer-biome-contours").checked,
    chunks: $("layer-chunks").checked,
    sites: $("layer-sites").checked,
    structures: $("layer-structures").checked,
    inspectTitle: $("inspect-title").textContent,
    inspectDescription: $("inspect-description").textContent,
  };
  benchmark.running = true;
  benchmark.cancelled = false;
  benchmark.failed = "";
  benchmark.generationSamples = [];
  benchmark.latencySamples = [];
  $("benchmark-run").disabled = true;
  $("benchmark-stop").disabled = false;
  $("benchmark-copy").disabled = true;
  $("benchmark-state").textContent = "RUNNING";
  $("benchmark-progress-bar").style.width = "0%";
  $("benchmark-results").textContent = "Deep benchmark in progress…";
  lockBenchmarkInputs(true);
  const startedAt = new Date().toISOString();
  const started = performance.now();
  const scenarios = [];
  const fixedSeed = "42424242";
  const settle = async (action) => {
    if (benchmark.cancelled) return false;
    const before = { centerX, centerY, zoom };
    const redrawBaseline = mapRedraws;
    applyMapInput(action);
    const changed = centerX !== before.centerX || centerY !== before.centerY || zoom !== before.zoom;
    if (!changed) throw new Error("Navigation input was clamped or had no effect: " + action.type);
    const result = await waitForVisibleChunks(45000, redrawBaseline);
    if (result.timedOut) throw new Error("A navigation step timed out while waiting for visible chunks.");
    if (!result.ready) throw new Error("Navigation changed the view but did not complete its visible redraw.");
    return true;
  };
  const panDistance = (factor = 1) => ({
    dx: canvas.width / zoom * factor,
    dy: canvas.height / zoom * factor,
  });
  try {
    $("benchmark-status").textContent = "Preparing clean world and renderer cache…";
    $("seed").value = fixedSeed;
    seed = fixedSeed;
    centerX = 0; centerY = 0; zoom = 1;
    clearChunkCache();
    worker.postMessage({ type: "cancel-pending", seed: fixedSeed });
    updateUrl();
    markDirty();
    const suite = [
      ["Cold generation · 1×", null],
      ["Warm redraw · cached 1× view", async () => {
        markDirty();
        await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
      }],
      ["Zoom ladder · 1× → 8×", async () => {
        for (let step = 0; step < 6 && !benchmark.cancelled; step++) {
          const ready = await settle({ type: "zoom", factor: 1.5 });
          if (!ready) break;
        }
      }],
      ["Zoom-out / LOD sweep · 8× → minimum", async () => {
        let steps = 0;
        while (zoom > minimumZoom() * 1.001 && steps < 16 && !benchmark.cancelled) {
          const ready = await settle({ type: "zoom", factor: 0.5 });
          if (!ready) break;
          steps++;
        }
      }],
      ["Pan traversal · 3×3 neighborhood", async () => {
        const offsets = [
          [1.1, 0], [0, 1.1], [-1.1, 0], [-1.1, 0],
          [0, -1.1], [1.1, 0], [0, -1.1], [1.1, 1.1],
        ];
        for (const [x, y] of offsets) {
          if (benchmark.cancelled) break;
          const ready = await settle({ type: "pan-by", dx: canvas.width / zoom * x, dy: canvas.height / zoom * y });
          if (!ready) break;
        }
      }],
      ["Rapid input burst · pan and zoom", async () => {
        for (let step = 0; step < 12 && !benchmark.cancelled; step++) {
          if (step % 3 === 0) applyMapInput({ type: "zoom", factor: step % 2 ? 1.5 : 1 / 1.5 });
          else {
            const distance = panDistance(0.18);
            applyMapInput({ type: "pan-by", dx: distance.dx * 0.25, dy: distance.dy * 0.1 });
          }
        }
        return 12;
      }],
      ["Cache churn · distant world jumps", async () => {
        const jumps = [[4, 0], [0, 4], [-4, 0], [0, -4], [3, 3], [-3, -3]];
        for (const [x, y] of jumps) {
          if (benchmark.cancelled) break;
          const ready = await settle({ type: "pan-by", dx: canvas.width / zoom * x, dy: canvas.height / zoom * y });
          if (!ready) break;
        }
      }],
      ["Layer invalidation · contours and rivers", async () => {
        if (benchmark.cancelled) return;
        const contours = $("layer-biome-contours");
        let redrawBaseline = mapRedraws;
        contours.checked = !contours.checked;
        contours.dispatchEvent(new Event("change"));
        if (!(await waitForVisibleChunks(45000, redrawBaseline)).ready || benchmark.cancelled) return;
        redrawBaseline = mapRedraws;
        contours.checked = !contours.checked;
        contours.dispatchEvent(new Event("change"));
        if (!(await waitForVisibleChunks(45000, redrawBaseline)).ready || benchmark.cancelled) return;
        const rivers = $("layer-rivers");
        redrawBaseline = mapRedraws;
        rivers.checked = !rivers.checked;
        rivers.dispatchEvent(new Event("change"));
        if (!(await waitForVisibleChunks(45000, redrawBaseline)).ready || benchmark.cancelled) return;
        redrawBaseline = mapRedraws;
        rivers.checked = !rivers.checked;
        rivers.dispatchEvent(new Event("change"));
        if (!(await waitForVisibleChunks(45000, redrawBaseline)).ready || benchmark.cancelled) return;
      }],
      ["Return navigation · origin and 1×", async () => {
        if (!(await settle({ type: "view", zoom: 1, centerX: 0, centerY: 0 }))) return;
        await settle({ type: "zoom", factor: 1.5 });
        await settle({ type: "zoom", factor: 1 / 1.5 });
      }],
    ];
    for (let index = 0; index < suite.length && !benchmark.cancelled && !benchmark.failed; index++) {
      const [name, action] = suite[index];
      scenarios.push(await runBenchmarkScenario(name, action));
      $("benchmark-progress-bar").style.width = ((index + 1) / suite.length * 100).toFixed(0) + "%";
      $("benchmark-status").textContent = (index + 1) + " / " + suite.length + " workloads complete";
    }
  } catch (error) {
    benchmark.failed = error.message || "Benchmark failed.";
    $("benchmark-status").textContent = benchmark.failed;
  } finally {
    const report = {
      startedAt, durationMs: performance.now() - started,
      scenarios, cancelled: benchmark.cancelled,
    };
    benchmark.report = renderBenchmarkResults(report);
    benchmark.jsonReport = JSON.stringify({ schemaVersion: 1, suite: "Deep", ...report }, null, 2);
    $("benchmark-results").textContent = benchmark.report;
    $("benchmark-state").textContent = benchmark.failed ? "FAILED" : benchmark.cancelled ? "STOPPED" : "COMPLETE";
    $("benchmark-status").textContent = benchmark.failed
      ? benchmark.failed + " Original map view restored."
      : benchmark.cancelled ? "Stopped. The original map view has been restored."
      : "Deep suite finished. The original map view has been restored.";
    $("seed").value = original.seed;
    seed = original.seed;
    riversEnabled = original.riversEnabled;
    $("layer-rivers").checked = original.riversEnabled;
    $("layer-biome-contours").checked = original.contours;
    $("layer-chunks").checked = original.chunks;
    $("layer-sites").checked = original.sites;
    $("layer-structures").checked = original.structures;
    centerX = original.centerX; centerY = original.centerY; zoom = original.zoom;
    clearChunkCache();
    worker.postMessage({ type: "cancel-pending", seed: original.seed });
    $("inspect-title").textContent = original.inspectTitle;
    $("inspect-description").textContent = original.inspectDescription;
    updateUrl();
    markDirty();
    lockBenchmarkInputs(false);
    benchmark.running = false;
    $("benchmark-run").disabled = false;
    $("benchmark-stop").disabled = true;
    $("benchmark-copy").disabled = !scenarios.length;
    updateStats();
  }
}
async function copyBenchmarkReport() {
  if (!benchmark.report) return;
  const button = $("benchmark-copy");
  const copyText = benchmark.jsonReport || benchmark.report;
  try {
    await navigator.clipboard.writeText(copyText);
    button.textContent = "Copied";
  } catch {
    const fallback = document.createElement("textarea");
    fallback.value = copyText;
    fallback.setAttribute("readonly", "");
    fallback.style.position = "fixed";
    fallback.style.opacity = "0";
    document.body.append(fallback);
    fallback.select();
    button.textContent = document.execCommand("copy") ? "Copied" : "Copy failed";
    fallback.remove();
  }
  window.setTimeout(() => { button.textContent = "Copy JSON"; }, 1400);
}
$("benchmark-run").addEventListener("click", runBenchmark);
$("benchmark-lab-run").addEventListener("click", runComputeLab);
$("benchmark-stop").addEventListener("click", () => { benchmark.cancelled = true; $("benchmark-status").textContent = "Stopping after the current action…"; });
$("benchmark-copy").addEventListener("click", copyBenchmarkReport);

function inspectWorldAt(x, y) {
  if (!workerReady) {
    $("inspect-description").textContent = "The world engine is still starting. Try again in a moment.";
    return;
  }
  const cx = Math.floor(x / CHUNK), cy = Math.floor(y / CHUNK);
  $("inspect-title").textContent = "Chunk (" + cx + ", " + cy + ")";
  $("inspect-description").textContent = "Generating deterministic biome, hydrology, and site overview…";
  worker.postMessage({ type: "inspect", id: ++requestId, key: seed + ":inspect:" + cx + ":" + cy, seed, cx, cy });
}
function keyboardMap(event) {
  if (benchmark.running) { event.preventDefault(); return; }
  const key = event.key;
  if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(key)) {
    event.preventDefault();
    const step = Math.max(CHUNK, Math.round(Math.min(canvas.width, canvas.height) / zoom * 0.15));
    const dx = key === "ArrowLeft" ? -step : key === "ArrowRight" ? step : 0;
    const dy = key === "ArrowUp" ? -step : key === "ArrowDown" ? step : 0;
    applyMapInput({ type: "pan-by", dx, dy });
  } else if (key === "+" || key === "=") {
    event.preventDefault();
    applyMapInput({ type: "zoom", factor: 1.5 });
  } else if (key === "-" || key === "_") {
    event.preventDefault();
    applyMapInput({ type: "zoom", factor: 1 / 1.5 });
  } else if (key === "Home") {
    event.preventDefault();
    applyMapInput({ type: "pan-to", x: 0, y: 0 });
  } else if (key === "Enter" || key === " ") {
    event.preventDefault();
    inspectWorldAt(centerX, centerY);
  }
}
function pointerDown(event) {
  if (benchmark.running) return;
  viewport.setPointerCapture(event.pointerId);
  activePointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  if (activePointers.size === 2) {
    const points = [...activePointers.values()];
    const rect = canvas.getBoundingClientRect(), dpr = canvas.width / rect.width;
    const midX = ((points[0].x + points[1].x) / 2 - rect.left) * dpr;
    const midY = ((points[0].y + points[1].y) / 2 - rect.top) * dpr;
    pinch = { distance: Math.hypot(points[1].x - points[0].x, points[1].y - points[0].y),
      zoom, world: worldAt(midX, midY) };
    dragging = null;
    viewport.classList.remove("dragging");
    return;
  }
  if (activePointers.size === 1) {
    dragging = { id: event.pointerId, x: event.clientX, y: event.clientY, centerX, centerY };
    viewport.classList.add("dragging");
  }
}
function pointerMove(event) {
  if (benchmark.running) return;
  const rect = canvas.getBoundingClientRect();
  cursor = { x: (event.clientX - rect.left) * canvas.width / rect.width, y: (event.clientY - rect.top) * canvas.height / rect.height };
  if (activePointers.has(event.pointerId)) activePointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  if (pinch && activePointers.size >= 2) {
    const points = [...activePointers.values()].slice(0, 2);
    const distance = Math.hypot(points[1].x - points[0].x, points[1].y - points[0].y);
    const dpr = canvas.width / rect.width;
    const midX = ((points[0].x + points[1].x) / 2 - rect.left) * dpr;
    const midY = ((points[0].y + points[1].y) / 2 - rect.top) * dpr;
    const nextZoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, pinch.zoom * distance / Math.max(1, pinch.distance)));
    applyMapInput({ type: "view", zoom: nextZoom,
      centerX: pinch.world.x - (midX - canvas.width / 2) / nextZoom,
      centerY: pinch.world.y - (midY - canvas.height / 2) / nextZoom });
    return;
  }
  if (dragging && dragging.id === event.pointerId) {
    const dpr = canvas.width / rect.width;
    applyMapInput({ type: "pan-to",
      x: dragging.centerX - (event.clientX - dragging.x) * dpr / zoom,
      y: dragging.centerY - (event.clientY - dragging.y) * dpr / zoom });
  }
  markDirty();
}
function pointerUp(event) {
  if (benchmark.running) return;
  activePointers.delete(event.pointerId);
  if (pinch) {
    pinch = null;
    if (activePointers.size === 1) {
      const [id, point] = activePointers.entries().next().value;
      dragging = { id, x: point.x, y: point.y, centerX, centerY };
      viewport.classList.add("dragging");
    } else {
      dragging = null;
      viewport.classList.remove("dragging");
    }
    markDirty();
    return;
  }
  if (!dragging || dragging.id !== event.pointerId) return;
  const rect = canvas.getBoundingClientRect();
  cursor = { x: (event.clientX - rect.left) * canvas.width / rect.width, y: (event.clientY - rect.top) * canvas.height / rect.height };
  const moved = Math.abs(event.clientX - dragging.x) + Math.abs(event.clientY - dragging.y);
  dragging = null; viewport.classList.remove("dragging");
  if (moved < 5) {
    const point = worldAt(cursor.x, cursor.y);
    inspectWorldAt(point.x, point.y);
  }
  markDirty();
}
function loadUrl() {
  const params = new URLSearchParams(location.search);
  if (params.has("seed")) $("seed").value = params.get("seed");
  if (params.has("x")) centerX = Number(params.get("x")) || 0;
  if (params.has("y")) centerY = Number(params.get("y")) || 0;
  if (params.has("zoom")) zoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, Number(params.get("zoom")) || 2));
  seed = validSeed();
  $("goto-x").value = Math.round(centerX); $("goto-y").value = Math.round(centerY);
}
$("stats-toggle").addEventListener("click", toggleStats);
$("benchmark-toggle").addEventListener("click", toggleBenchmark);
$("stats-copy").addEventListener("click", copyStats);
// Keep overlay controls from turning their pointer gestures into map gestures.
for (const id of ["stats-toggle", "stats-copy", "benchmark-toggle", "benchmark-run", "benchmark-stop", "benchmark-copy"]) {
  for (const type of ["pointerdown", "pointerup", "click"]) {
    $(id).addEventListener(type, (event) => event.stopPropagation());
  }
}
$("go-to").addEventListener("click", () => {
  if (benchmark.running) return;
  const x = Number($("goto-x").value), y = Number($("goto-y").value);
  if (!Number.isSafeInteger(x) || !Number.isSafeInteger(y)) { $("map-error").textContent = "Coordinates must be safe whole numbers."; $("map-error").hidden = false; return; }
  panTo(x, y);
});
$("seed").addEventListener("change", () => { if (benchmark.running) return; try { invalidateSeed(); updateUrl(); $("map-error").hidden = true; } catch (error) { $("map-error").textContent = error.message; $("map-error").hidden = false; } });
$("random-seed").addEventListener("click", () => {
  if (benchmark.running) return;
  const words = new Uint32Array(2); crypto.getRandomValues(words);
  $("seed").value = ((BigInt(words[0]) << 32n) | BigInt(words[1])).toString();
  try { invalidateSeed(); updateUrl(); } catch (error) { $("map-error").textContent = error.message; $("map-error").hidden = false; }
});
$("zoom-in").addEventListener("click", () => { if (!benchmark.running) applyMapInput({ type: "zoom", factor: 1.5 }); });
$("zoom-out").addEventListener("click", () => { if (!benchmark.running) applyMapInput({ type: "zoom", factor: 1 / 1.5 }); });
$("recenter").addEventListener("click", () => { if (!benchmark.running) applyMapInput({ type: "pan-to", x: 0, y: 0 }); });
$("layer-biome-contours").addEventListener("change", () => { if (!benchmark.running) markDirty(); });
$("layer-rivers").addEventListener("change", (event) => { if (benchmark.running) return; riversEnabled = event.target.checked; invalidateSeed(); });
$("layer-chunks").addEventListener("change", () => { if (!benchmark.running) markDirty(); });
$("layer-sites").addEventListener("change", () => { if (!benchmark.running) markDirty(); });
$("layer-structures").addEventListener("change", () => { if (!benchmark.running) markDirty(); });
$("copy-link").addEventListener("click", async () => {
  updateUrl();
  try { await navigator.clipboard.writeText(location.href); $("copy-link").textContent = "Copied"; setTimeout(() => $("copy-link").textContent = "Share view", 1400); }
  catch { $("map-error").textContent = "Clipboard unavailable. Copy the address bar URL instead."; $("map-error").hidden = false; }
});
viewport.addEventListener("keydown", keyboardMap);
viewport.addEventListener("pointerdown", pointerDown);
viewport.addEventListener("pointermove", pointerMove);
viewport.addEventListener("pointerup", pointerUp);
viewport.addEventListener("pointercancel", pointerUp);
viewport.addEventListener("wheel", (event) => {
  event.preventDefault();
  if (benchmark.running) return;
  const rect = canvas.getBoundingClientRect(), dpr = canvas.width / rect.width;
  applyMapInput({ type: "zoom", factor: event.deltaY < 0 ? 1.2 : 1 / 1.2,
    anchorX: (event.clientX - rect.left) * dpr, anchorY: (event.clientY - rect.top) * dpr });
}, { passive: false });
window.addEventListener("resize", resize);
loadUrl();
worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
worker.addEventListener("message", handleWorker);
worker.addEventListener("error", (event) => { $("engine-status").textContent = "Worker failed"; $("map-error").textContent = event.message || "World worker stopped."; $("map-error").hidden = false; });
resize();

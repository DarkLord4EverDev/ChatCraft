import { createMapRenderer } from "./gpu-renderer.js";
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
const requestStarted = new Map();
let chunkLatencySamples = [];
let chunkGenerationSamples = [];
let statsRaf = 0;
let statsLastUpdate = 0;
let statsWindowStart = 0;
let statsWindowFrames = 0;
let displayFps = 0;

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
  dispatch();
  $("chunk-count").textContent = visible.length + " chunks in view";
  $("render-readout").textContent = cache.size + " chunks cached";
  $("map-loading").hidden = pending.size === 0 && queue.length === 0;
}
function dispatch() {
  while (workerReady && pending.size < 2 && queue.length) {
    const item = queue.shift();
    pending.set(item.key, item.id);
    requestStarted.set(item.id, performance.now());
    worker.postMessage({ type: "chunk", id: item.id, key: item.key, seed, x: item.x, y: item.y, scale: item.scale, contours: item.contours, rivers: riversEnabled });
  }
  $("map-loading").hidden = pending.size === 0 && queue.length === 0;
}
function markDirty() {
  dirty = true;
  if (!raf) raf = requestAnimationFrame(() => { raf = 0; draw(); enqueueVisible(); });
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
  $("zoom-label").textContent = zoom.toFixed(zoom % 1 ? 1 : 0) + "×";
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
function handleWorker({ data }) {
  if (data.type === "ready") {
    workerReady = true; $("engine-status").textContent = gpuRenderer.available ? "Rust engine · WebGL2 map" : "Rust engine · Canvas2D fallback";
    markDirty(); return;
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
    chunkLatencySamples.push(performance.now() - startedAt);
    if (chunkLatencySamples.length > 30) chunkLatencySamples.shift();
    requestStarted.delete(data.id);
  }
  if (data.type === "chunk") {
    if (Number.isFinite(data.elapsedMs)) {
      chunkGenerationSamples.push(data.elapsedMs);
      if (chunkGenerationSamples.length > 30) chunkGenerationSamples.shift();
    }
    const current = new URLSearchParams(location.search).get("seed") || $("seed").value;
    if (data.key.startsWith(current + ":")) {
      const blob = new Blob([data.png], { type: "image/png" });
      createImageBitmap(blob).then((bitmap) => {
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
  setStat("stat-fps", displayFps ? displayFps + " FPS (display)" : "Sampling…");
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
  const text = ["ChatCraft · Stats for nerds", ...rows].join("\n");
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
  const key = event.key;
  if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(key)) {
    event.preventDefault();
    const step = Math.max(CHUNK, Math.round(Math.min(canvas.width, canvas.height) / zoom * 0.15));
    if (key === "ArrowUp") centerY -= step;
    if (key === "ArrowDown") centerY += step;
    if (key === "ArrowLeft") centerX -= step;
    if (key === "ArrowRight") centerX += step;
    $("goto-x").value = Math.round(centerX);
    $("goto-y").value = Math.round(centerY);
    updateUrl();
    markDirty();
  } else if (key === "+" || key === "=") {
    event.preventDefault();
    setZoom(zoom * 1.5);
  } else if (key === "-" || key === "_") {
    event.preventDefault();
    setZoom(zoom / 1.5);
  } else if (key === "Home") {
    event.preventDefault();
    panTo(0, 0);
  } else if (key === "Enter" || key === " ") {
    event.preventDefault();
    inspectWorldAt(centerX, centerY);
  }
}
function pointerDown(event) {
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
  const rect = canvas.getBoundingClientRect();
  cursor = { x: (event.clientX - rect.left) * canvas.width / rect.width, y: (event.clientY - rect.top) * canvas.height / rect.height };
  if (activePointers.has(event.pointerId)) activePointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  if (pinch && activePointers.size >= 2) {
    const points = [...activePointers.values()].slice(0, 2);
    const distance = Math.hypot(points[1].x - points[0].x, points[1].y - points[0].y);
    const dpr = canvas.width / rect.width;
    const midX = ((points[0].x + points[1].x) / 2 - rect.left) * dpr;
    const midY = ((points[0].y + points[1].y) / 2 - rect.top) * dpr;
    zoom = Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, pinch.zoom * distance / Math.max(1, pinch.distance)));
    centerX = pinch.world.x - (midX - canvas.width / 2) / zoom;
    centerY = pinch.world.y - (midY - canvas.height / 2) / zoom;
    updateUrl();
    markDirty();
    return;
  }
  if (dragging && dragging.id === event.pointerId) {
    const dpr = canvas.width / rect.width;
    centerX = dragging.centerX - (event.clientX - dragging.x) * dpr / zoom;
    centerY = dragging.centerY - (event.clientY - dragging.y) * dpr / zoom;
    $("goto-x").value = Math.round(centerX); $("goto-y").value = Math.round(centerY);
    updateUrl();
  }
  markDirty();
}
function pointerUp(event) {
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
$("stats-copy").addEventListener("click", copyStats);
// Keep overlay controls from turning their pointer gestures into map gestures.
for (const id of ["stats-toggle", "stats-copy"]) {
  for (const type of ["pointerdown", "pointerup", "click"]) {
    $(id).addEventListener(type, (event) => event.stopPropagation());
  }
}
$("go-to").addEventListener("click", () => {
  const x = Number($("goto-x").value), y = Number($("goto-y").value);
  if (!Number.isSafeInteger(x) || !Number.isSafeInteger(y)) { $("map-error").textContent = "Coordinates must be safe whole numbers."; $("map-error").hidden = false; return; }
  panTo(x, y);
});
$("seed").addEventListener("change", () => { try { invalidateSeed(); updateUrl(); $("map-error").hidden = true; } catch (error) { $("map-error").textContent = error.message; $("map-error").hidden = false; } });
$("random-seed").addEventListener("click", () => {
  const words = new Uint32Array(2); crypto.getRandomValues(words);
  $("seed").value = ((BigInt(words[0]) << 32n) | BigInt(words[1])).toString();
  try { invalidateSeed(); updateUrl(); } catch (error) { $("map-error").textContent = error.message; $("map-error").hidden = false; }
});
$("zoom-in").addEventListener("click", () => setZoom(zoom * 1.5));
$("zoom-out").addEventListener("click", () => setZoom(zoom / 1.5));
$("recenter").addEventListener("click", () => panTo(0, 0));
$("layer-biome-contours").addEventListener("change", markDirty);
$("layer-rivers").addEventListener("change", (event) => { riversEnabled = event.target.checked; invalidateSeed(); });
$("layer-chunks").addEventListener("change", markDirty);
$("layer-sites").addEventListener("change", markDirty);
$("layer-structures").addEventListener("change", markDirty);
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
  const rect = canvas.getBoundingClientRect(), dpr = canvas.width / rect.width;
  setZoom(zoom * (event.deltaY < 0 ? 1.2 : 1 / 1.2), (event.clientX - rect.left) * dpr, (event.clientY - rect.top) * dpr);
}, { passive: false });
window.addEventListener("resize", resize);
loadUrl();
worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
worker.addEventListener("message", handleWorker);
worker.addEventListener("error", (event) => { $("engine-status").textContent = "Worker failed"; $("map-error").textContent = event.message || "World worker stopped."; $("map-error").hidden = false; });
resize();

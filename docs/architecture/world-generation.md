# World generation

**Status: Partial implementation.** The current world has deterministic terrain, climate, biome classification, local drainage, resource-placement foundations and environment-aware candidates. These systems are not yet a complete physical simulation.

## Purpose and contract

World generation creates stable world facts without requiring the entire world to be stored. For compatible rule versions, the same seed and absolute coordinate must produce the same result regardless of request order, process restart or requesting client.

A request is defined by world seed, absolute coordinate or bounded window, relevant subsystem versions and explicit configuration. Outputs may include elevation, temperature, moisture, biome, water context and generated-content descriptors. Results must not depend on hidden mutable process state.

## Generation pipeline

<div class="process-flow generation-flow" markdown>

<div class="process-step"><span class="step-index">01</span><strong>Shape the land</strong><p>Combine broad landmass variation with local elevation detail.</p></div>
<div class="process-step"><span class="step-index">02</span><strong>Derive climate</strong><p>Calculate independent temperature and moisture signals.</p></div>
<div class="process-step"><span class="step-index">03</span><strong>Classify biomes</strong><p>Use terrain and climate to assign an environment category.</p></div>
<div class="process-step"><span class="step-index">04</span><strong>Analyze drainage</strong><p>Estimate downhill flow and provisional river context.</p></div>
<div class="process-step"><span class="step-index">05</span><strong>Find candidates</strong><p>Locate positions that satisfy site, structure or resource rules.</p></div>
<div class="process-step"><span class="step-index">06</span><strong>Select content</strong><p>Apply versioned deterministic rules to choose generated content.</p></div>

</div>

A biome label must not substitute for a river, lake, cave or other feature that has not actually been generated.

## Multi-scale terrain

The current prototype combines a low-frequency continental signal with higher-frequency elevation detail:

    continental = broad_field(seed, position)
    detail      = local_field(seed, position)
    elevation   = combine(continental, detail, configured_weights)

The exact field algorithm and parameters are versioned choices. Sampling uses absolute coordinates so adjacent windows agree at shared positions.

## Climate and biomes

Temperature and moisture are independent signals. The current temperature model includes a broad latitude gradient, deterministic variation and cooling associated with positive elevation. Moisture is a procedural proxy, not a physical rainfall, evaporation or water-budget simulation.

The current classifier recognizes ocean, beach, desert, grassland, forest, taiga, tundra, swamp and mountain. Thresholds are provisional, and global sea-level calibration is unfinished. Classification rules need explicit ordering where conditions overlap.

## Independent deterministic decisions

Each subsystem derives decisions from the world seed and a stable subsystem identity. A decision must not consume a shared sequence whose output depends on which chunks were generated first.

    decision = deterministic_hash(seed, subsystem_id, rule_version, position, salt)

A cross-language compatibility specification must define the hash algorithm, canonical input encoding, byte order and integer behavior. Language-native hash functions are not an implicit contract.

## Coordinates and numeric compatibility

All samples are anchored to absolute coordinates. Negative coordinates require floor-based division and remainder semantics when mapped into chunks.

The current design uses floating-point sampling. Bit-for-bit identity across architectures has not been established. A cross-language specification must define numeric precision, conversion, rounding and supported coordinate bounds before promising identical output everywhere.

## Resource placement

Resource placement is a separate deterministic subsystem derived from seed, absolute position, resource kind, configuration and rule version. Each position/kind decision is independent. Current rules include density, reserve bounds and fixed yield; placement is not fully conditioned on elevation, biome, caves or structures.

## Guarantees and reproduction checklist

Current guarantees include repeatability for supported inputs, absolute-coordinate sampling and independent subsystem decisions. Moisture is not physical climate, biome thresholds are provisional, and drainage is not continent-scale hydrology.

An independent implementation must specify seed encoding, subsystem identifiers, derivation algorithm, field algorithms and parameters, coordinate precision, rounding, classification thresholds, generator-version semantics, rarity decisions and fixed test vectors. Until then this is a model description, not a complete bit-compatible reference specification.

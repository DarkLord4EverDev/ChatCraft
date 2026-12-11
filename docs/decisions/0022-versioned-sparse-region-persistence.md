# 0022: versioned sparse region persistence

- Status: Accepted
- Date: 2026-12-12

## Context

Chunks separate deterministic generated base tiles from sparse player-authored
overrides. The in-memory region model groups 32×32 chunks, but neither model
defines a durable representation. Persisting every generated tile would couple
save data to a particular terrain encoding and duplicate data that can be
reconstructed from the world seed, coordinates, and generator version.

## Decision

Define a versioned, deterministic binary region snapshot that stores only
player-authored tile overrides. A snapshot identifies its signed region
coordinates and stores non-empty chunk records in row-major region-slot order;
each chunk record stores tile overrides in row-major tile-index order.

The format uses an explicit magic value, a format version, reserved header
bits, little-endian fixed-width integers, and a CRC-32 checksum. Decoding
validates file-size bounds, version, checksum, region/chunk/tile bounds,
duplicate records, truncation, and trailing bytes before returning state.
The format is independent of the in-memory palette/direct chunk encoding.

The engine exposes byte encoding and decoding only. World identity, seed, and
generator versions belong to the world manifest/storage namespace; the storage
adapter must ensure a region snapshot is applied only to its owning world.
Filesystem paths, atomic replacement, fsync policy, compression, backup
rotation, and cache dirty-state acknowledgement belong to a future storage
adapter. Loading regenerates base chunks first and applies the saved overrides. The initial format does not yet
persist mutable resource depletion, character state, inventories, or other
gameplay state.

## Consequences

- Unmodified generated chunks require no region-file records.
- Save bytes are deterministic for equivalent region state.
- Format evolution is explicit and unsupported versions fail closed.
- Corruption is detected before state is exposed.
- The checksum detects accidental corruption; it is not an authenticity or
  tamper-resistance mechanism.
- A later migration can change the binary representation without changing
  world-coordinate or chunk in-memory semantics.

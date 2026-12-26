# VRCode's fork of wgpu

`vrcode-30` is wgpu 30.0.2 with one change: the WebGPU backend also compiles for wasm32 with `-Cpanic=unwind`, so a
page can catch a panic in Rust instead of losing the whole module. wasm-bindgen then asks that every closure given to
the browser is `UnwindSafe`; `wgpu/src/backend/webgpu.rs` asserts it for its four closures and says why it holds.

- Only the crate `wgpu` is the fork's. `wgpu/Cargo.toml` takes naga, wgpu-core, wgpu-hal and wgpu-types from crates.io.
- Upstream's workflows are deleted on this branch. `.github/workflows/unwind.yml` checks the change:
  `vrcode/libraries` compiles the libraries of VRCode's pages, and `vrcode/catch` catches a real panic in Node.
- `vrcode/wasmtimer` is wasmtimer 0.4.6 with the same change to its one closure (`src/timer/global.rs`). Drop it once
  a release of wasmtimer compiles with `-Cpanic=unwind`.
- For a new wgpu: branch from its tag, carry over the commits, and change the pinned versions in `wgpu/Cargo.toml`.

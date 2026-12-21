# Third-Party Open-Source Notices (`noiseX`)

`noiseX` incorporates the following permissively licensed open-source Rust crates and neural voice denoising model weights:

1. **`nnnoiseless`** (`BSD-3-Clause`, Copyright (c) Joe Neeman; derived from Xiph.Org Foundation **RNNoise**, `BSD-3-Clause`, Copyright (c) 2017-2018 Jean-Marc Valin / Mozilla).
2. **`DeepFilterNet3` (`DeepFilterNet3_ll_onnx` model weights & reference DSP math)** (`MIT OR Apache-2.0`, Copyright (c) 2022-2024 Hendrik Schröter / Friedrich-Alexander-Universität Erlangen-Nürnberg).
3. **`tract-onnx` & `tract-pulse`** (`MIT OR Apache-2.0`, Copyright (c) Sonos, Inc.).
4. **`cpal`** (`Apache-2.0`, RustAudio Contributors). *Note:* Optional `--features asio` builds compile against a user-supplied Steinberg ASIO SDK (`CPAL_ASIO_DIR`); no Steinberg ASIO SDK files are distributed in this repository.
5. **`rtrb`** (`MIT OR Apache-2.0`, Copyright (c) Matthias Geier).
6. **`rubato` & `realfft`** (`MIT OR Apache-2.0` / `MIT`, Copyright (c) Henrik Enquist).
7. **`biquad`** (`MIT OR Apache-2.0`, Copyright (c) Emil Fresk).
8. **`eframe` / `egui` & `epaint_default_fonts`** (`MIT OR Apache-2.0`, Copyright (c) Emil Ernerfeldt; embedded UI fonts licensed under `OFL-1.1` SIL Open Font License 1.1 and `Ubuntu-font-1.0` Ubuntu Font Licence 1.0).
9. **`tray-icon`** (`MIT OR Apache-2.0`, Copyright (c) Tauri Programme within The Commons Conservancy).
10. **`windows` (`windows-rs`)** (`MIT OR Apache-2.0`, Copyright (c) Microsoft Corporation).
11. **`hound`** (`Apache-2.0`, Copyright (c) Ruud van Asseldonk).
12. **`serde`, `serde_json`, `toml`, `thiserror`, `clap`, `tracing`, `dirs`, `sha2`** (`MIT OR Apache-2.0`).

Run `cargo deny check licenses` at any time to verify full license compliance across the dependency graph.

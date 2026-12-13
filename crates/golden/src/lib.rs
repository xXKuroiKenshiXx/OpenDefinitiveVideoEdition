//! Golden-image tests for Open Definitive Video Editor's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`openeditor-render`) and compares it with a committed PNG
//! in `goldens/` using `openeditor_testkit::golden`. The same scenes are composited on the GPU
//! (`openeditor-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `OPENEDITOR_BLESS=1 cargo test -p openeditor-golden`.

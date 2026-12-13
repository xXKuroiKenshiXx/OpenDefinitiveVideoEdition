# Vendored repositories

Everything FilmCraft used to fetch from other repositories lives here, so the project builds from this tree.
The crates are used through `path` dependencies and `[patch]` sections in the root `Cargo.toml`.

| Folder | Source | Revision |
| --- | --- | --- |
| `craft-libs` | github.com/storytold/craft-libs | `96d8442294` |
| `egui` | github.com/storytold/egui (LFS test snapshots removed) | `c4550042e0` |
| `winit` | github.com/storytold/winit | `3fd7ae6476` |
| `cpal` | github.com/storytold/cpal | `46a1628163` |
| `craft-ai-integrations` | github.com/storytold/craft-ai-integrations | `d94a3593ad` |
| `winprint` | github.com/storytold/winprint.rs | `64e7afd4d1` |
| `winprint-gdi` | github.com/storytold/winprint.rs | `ec99944368` |

Each folder keeps its own licence files. Update one with `git subtree pull --prefix=vendor/<folder> <url> <rev> --squash`
(for `egui`, copy the files again).

After merging upstream, take their `Cargo.toml` and `Cargo.lock`, pull any new revision, then run `python -I openeditor/tools/vendorize.py`.

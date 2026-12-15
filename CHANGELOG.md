# Changelog

## v0.1.12

### What's Changed

- Review added objects and removals from the default world in **Map Changes**. Click a loaded object to locate it in the scene.
- Export a Pawn filterscript to a `.pwn` file or copy its source. Choose SA-MP `CreateObject` or Streamer `CreateDynamicObject`, with `RemoveBuildingForPlayer` calls for the original world instances and linked LODs.

[Full changelog](https://github.com/just-deimos/SAMP-Eagle-Editor/compare/v0.1.11...v0.1.12)

## v0.1.11 — 2026-12-15

### What's Changed

- Use SAMP Eagle Editor branding in new project metadata, the Blender add-on, and the portable packages.
- Credit the original project and link each binary release to its matching source code.

[Full changelog](https://github.com/just-deimos/SAMP-Eagle-Editor/compare/v0.1.10...v0.1.11)

## v0.1.10

### What's Changed

- Choose English or Russian in the Project Manager or in **Preferences → General**. The language changes immediately and is remembered when you reopen the editor.
- Read the Russian documentation in the repository and in the Windows and Linux packages.

[Full changelog](https://github.com/just-deimos/SAMP-Eagle-Editor/compare/v0.1.9...v0.1.10)

## v0.1.9

### What's Changed

- Preview the standard SA-MP 0.3.7 client map from your GTA: San Andreas installation using **Default SA Map**.
- Load SA-MP placements, models, textures, and collisions, including the stock client model replacements.
- Show the seven Area 69 searchlight fixtures. Their animated beams are handled by the game client.
- Download portable Windows and Linux builds with SHA-256 checksums from GitHub Releases.

[Full changelog](https://github.com/just-deimos/SAMP-Eagle-Editor/compare/ae5e1a600868ee9d66d8f73cf5277ce9459c37e3...v0.1.9)

## v0.1.8 — 2026-10-07

- Added standard MTA:SA `.map` support, project-relative map registration, placement reassignment, and preservation of map metadata, comments, unsupported elements, and nested data when saving.
- Added Eagle zone creation and reassignment with undo/redo, plus automatic definition ownership based on each model's live instances.
- Added the default GTA:SA exterior world preview with streamed objects, LODs, and water. Standalone default-map changes are temporary and saving is disabled; resource projects support world removals and conversion to editable placements.
- Expanded DFF vehicle authoring with hierarchy validation, material and dummy presets, component parenting, body colors, embedded VLO generation, and vehicle collision generation.
- Added same-DFF internal element separation and pivot tools, with improved 2DFX placement from the active selection.
- Improved world edit and undo/redo performance by rebuilding affected render cells instead of the entire scene.
- Added resource-owned UV1 lightmap previews and the shader-only material plugin host with discovery, validation, and enable/disable controls in Preferences. Material plugins are separate installs.
- Added background scenery and camera-follow flag previews; improved alpha texture mipmaps, native SA flags, material cleanup, and LOD handling.
- Added Blender installation selection and search in Preferences, improved short-window preference scrolling, compact toolbar actions, project navigation, and placement on visible surfaces.
- Fixed Windows drag-and-drop handling for long paths and save/recovery checks for pending binary edits.

[Full changelog](https://github.com/BlueEagle12/MTA-Eagle-Editor/compare/v0.1.7...v0.1.8)

## v0.1.7 — 2026-09-10

- Added resizable side panels across all tabs, with widths remembered per tab during the session.

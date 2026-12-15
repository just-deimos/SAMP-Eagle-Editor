# SAMP Eagle Editor

[Документация на русском](README.ru.md)

**A native 3D world and asset editor with SA-MP 0.3.7 map preview.**

[![Release](https://img.shields.io/github/v/release/just-deimos/SAMP-Eagle-Editor)](https://github.com/just-deimos/SAMP-Eagle-Editor/releases)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-4b5563)](#download)
[![License](https://img.shields.io/badge/license-GPL--3.0-green)](LICENSE)

SAMP Eagle Editor previews the standard SA-MP 0.3.7 client map directly from
your GTA: San Andreas installation. Open an Eagle project to edit placements,
RenderWare assets, LODs, lighting, and physics. The editor is a GPL-3.0-only
fork of MTA Eagle Editor by Blue Eagle and its contributors.
[Original project](https://github.com/BlueEagle12/MTA-Eagle-Editor)

## SA-MP map preview and interface language

- Use **Default SA Map** to open the client map with SA-MP placements, model overrides, and the Area 69 searchlight fixtures.
- Switch between English and Russian in the Project Manager or in **Preferences → General → Language**.
- Read the [Russian documentation](README.ru.md) online or in the portable distribution.

> [!IMPORTANT]
> Eagle Editor is an early public release. Keep a backup or use version control for
> production resources, especially before running bulk repair or optimization.

## Highlights

- Native 3D preview of map placements, DFF geometry, textures, collisions, and
  IMG archives.
- Project Manager for opening an existing resource or creating a new one.
- DFF and COL editing, including editable collision boxes, spheres, capsules,
  rotated cuboids, materials, normals, UVs, and 2DFX lights.
- Automatic LOD generation with simplified geometry, a compact texture atlas,
  bounds collision, placement assignment, validation, and undo/redo.
- Background asset optimization, DFF repair, collision-bounds repair, and
  definition validation.
- Day/night lights, material emitters, shadow-casting controls, and vertex-light
  preview and evaluation tools.
- LOD coverage review with draw-distance preview, association overlays, density
  warnings, and one-click generation for uncovered objects.
- Physics authoring for breakable props, per-object overrides, and custom
  traffic-light behavior.
- Race radar generation for the full San Andreas map area.
- Non-destructive WIP snapshots and versioned project metadata in
  `EagleScene.eaglescne`.

## Download

Prebuilt Windows and Linux packages are available on the
[GitHub Releases page](https://github.com/just-deimos/SAMP-Eagle-Editor/releases).
Each release includes a `SHA256SUMS.txt` file for archive verification.
Maintainers should follow [RELEASING.md](RELEASING.md) when preparing a new
version.

## Getting started

### Windows

1. Download and extract the Windows archive.
2. Keep `EagleEditor.exe` and the included DLL files in the same folder.
3. Run `EagleEditor.exe`.
4. In the Project Manager, open the root folder of an existing Eagle resource,
   or choose **New Project**.

Windows may display a SmartScreen warning because the first release is not
code-signed. Verify the archive checksum below before choosing **Run anyway**.

### Linux

The Linux build requires an x86-64 desktop with X11 and OpenGL drivers.

```bash
tar -xzf EagleEditor-v0.1.12-linux-x86_64.tar.gz
cd EagleEditor-v0.1.12-linux-x86_64
chmod +x EagleEditor
./EagleEditor
```

Select the resource root in the Project Manager. You can also open a resource
directly from the command line on either platform:

```text
EagleEditor "/path/to/resource"
```

Choose **Default SA Map** in the Project Manager after setting the GTA: San
Andreas folder to your SA-MP 0.3.7 installation. The editor loads the exterior
world, including streamed objects and water, with SA-MP placements, assets, and
client map overrides when present in that installation. This preview covers
the built-in client map. Edits in this mode are temporary.

On first start, Eagle asks for the GTA: San Andreas installation folder and
verifies it by checking for `models/gta3.img`. The selected path is stored in
the user-local Eagle Editor preferences and can be changed later in the editor's
Preferences dialog.

English is the default interface language. Select **Русский** in the Project
Manager or open **Preferences → General**, select the language, and click
**Save**. The language changes immediately and is remembered for future sessions.

### Map changes and Pawn export

In **Default SA Map**, use `Delete` to remove a world object. To move or rotate
one, first use **Turn into placement** in its properties. Place new objects
from the asset browser. Open **Map Changes** in the toolbar or the **File
actions** menu to review additions and removals. Click a row for a loaded
object to locate it in the scene.

Choose **CreateObject** for standard global objects or **CreateDynamicObject**
for the Streamer plugin. **Export Pawn** saves a `.pwn` filterscript and **Copy
Pawn** copies the same source. The export includes both lists regardless of
the display filter. World removals use the original model and coordinates,
including any linked LODs the editor removed. Client-scripted searchlights and
models unavailable in stock SA-MP 0.3.7 are marked when they cannot be exported.

The filterscript creates objects at startup and applies removals when players
connect. If you integrate the code into a gamemode, put the creation calls in
its initialization callback and the `RemoveBuildingForPlayer` calls in
`OnPlayerConnect`. Export before closing the default-map preview.

Drag the divider beside a panel to adjust its width and the space available to
the viewport. Each tab remembers its widths during the editor session.

## Build from source

Eagle Editor requires Rust 1.85 or newer. Clone the repository, then build and
test it from the repository root:

```bash
git clone https://github.com/just-deimos/SAMP-Eagle-Editor.git
cd SAMP-Eagle-Editor
cargo test --locked
cargo build --release --locked
```

The executable is written to `target/release/eagle-editor` on Linux or
`target/release/eagle-editor.exe` on Windows. To build and immediately open a
resource:

```bash
./scripts/run.sh "/path/to/resource"
```

On Linux, install a native compiler toolchain, OpenGL development files, and
X11 development files if they are not already present. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the project conventions and local checks.

The LOD audit reads `eagleLoader/config.xml` relative to the working directory
when it is available. Set `EAGLE_LOADER_CONFIG` to an explicit `config.xml`
path when developing against a loader stored elsewhere.

## Project format

An existing project is a resource directory containing Eagle's map and asset layout.
The editor recognizes, among other files:

```text
resource/
├── meta.xml
├── EagleScene.eaglescne
├── eagleZones.txt
├── cull.map
├── eagle_cull.lua
├── imgs/*.img
└── zones/
    ├── **/*.map
    └── **/*.definition
```

The **CULL** workspace authors axis-aligned water hiding volumes. Eagle stores
them as `<cull type="water" ... />` entries in `cull.map` and installs the
client runtime reference in `meta.xml` on save. While the local player is
inside any volume, all map water elements are moved to dimension `65535`; on
exit, every water element is restored to its original dimension.

`EagleScene.eaglescne` stores editor-only, versioned project metadata such as
lights, material emitters, shadow overrides, and editable collision shapes. It
does not need to be listed in `meta.xml` and is not read by the runtime loader.

**Save WIP** writes an isolated snapshot under
`.light_mapper_wip/latest/`. A normal **Save** promotes the current work into
the resource and removes that snapshot.

### Changing Eagle zones

Click an element's **Zone** button or open **Scene → Placement files…**. Choose a
zone and click **Assign** to move the selected elements. Enter a plain zone name
and click **Add / Register** to create a zone; click its row to use it for new
objects. Zone changes and zone creation support undo and redo.

Each editable model definition is stored once, in the zone containing the most
undeleted instances of that model. Hidden instances count. On a tie, the current
owner stays; if it is no longer a candidate, the first zone alphabetically wins.
Unused definitions stay in their current zone. Saving removes the definition
from its previous zone file when ownership changes. Standard MTA `.map` files
do not own Eagle definitions.

### Standard XML map files

For compatibility with MTA:SA projects, the editor opens XML `.map` files
declared with `<map src="..." />` in `meta.xml`. Maps listed only as `<file>`
can be registered manually.

Use **Scene → Placement files…**, or click the selected element's Zone/Map line,
to register an existing or new project-relative map path such as `maps/main.map`.
Registration is saved in `eagleMaps.json` and leaves `meta.xml` unchanged, so
maps loaded by custom scripts can keep their existing loading method.

Click a destination to choose where new objects go. **Assign** moves selected
objects to that file. Standard maps use numeric GTA:SA model IDs; custom Eagle
model names use zone maps. **Save**, **Save As**, **Save WIP**, and autosave retain
map destinations. Saving preserves map metadata, comments, unsupported elements
(such as vehicles), and nested element data. Registered files must stay within
the project folder. GTA:SA assets still require a configured game installation.

## Viewport controls

| Input | Action |
| --- | --- |
| `W` `A` `S` `D` | Move camera |
| `Q` / `E` | Move down / up |
| Right mouse drag | Look around |
| `Shift` | Move faster |
| `C` | Toggle Freeroam / Focus camera |
| `.` | Focus the selected item |
| Right-click an object row | Move the camera to that object |

## Native Blender map builder

Importing a `.blend` scene requires **Blender 4.2 or newer**. The editor handles
mesh slicing, DFF serialization, TXD generation, IMG packing, definitions, and
map placements. The portable package includes `samp_eagle_toolkit.zip` for
authoring map metadata in Blender. RRW Material Tools remains optional for
advanced material authoring.

Eagle checks the Blender install directory configured in **Preferences** first,
then the `BLENDER_PATH` environment variable, `blender` on `PATH`, and common
installation locations. If more than one Blender version is installed, choose
its install directory in Preferences or set `BLENDER_PATH` to the executable.
Preferences can search the common install locations and lets you choose among
every Blender installation it finds.

After creating or opening an Eagle map, drag a saved `.blend` file onto the
editor window (or use **Import Blender**). A setup prompt lets you choose visual
chunk size, oversized-mesh splitting, and origin centering. Blender evaluates
modifiers, armatures, shape keys, normals, UV sets, and vertex colors once;
Eagle performs the expensive spatial clipping and asset build natively. Each
Blender definition's TXD setting is preserved (`texture` by default). Collision
generation is handled in Eagle after import. The full output is saved as
`logs/blender-import.log` inside the project.

## Documentation

The complete documentation is maintained in the
[Eagle Editor Wiki](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki):

- [EagleScene](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/EagleScene)
  — project metadata and saving
- [Lights](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Lights) —
  importing and exporting lights
- [Material Emitters](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Material-Emitters)
  and [Shadow Casters](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Shadow-Casters)
  — lighting controls
- [Collision Capsules](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Collision-Capsules)
  and [Collision Cuboids](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Collision-Cuboids)
  — collision authoring
- [Breakable Props](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Breakable-Props)
  — destructible object workflow
- [Custom Traffic Lights](https://github.com/BlueEagle12/MTA-Eagle-Editor/wiki/Custom-Traffic-Lights)
  — native GTA traffic-light setup

## Troubleshooting and feedback

- On Linux, make sure current OpenGL drivers and the system X11 libraries are
  installed if the editor does not open.
- On Windows, do not move the executable away from its bundled DLL files.
- For Blender import failures, verify `BLENDER_PATH`, Blender 4.2+, and the
  add-ons enabled in that exact Blender profile.
- Include the operating system, steps to reproduce, and relevant project/log
  details when filing an
  [issue](https://github.com/just-deimos/SAMP-Eagle-Editor/issues).

## License

SAMP Eagle Editor is distributed under the GNU General Public License version 3
only. Each official binary package includes `SOURCE.txt` with links to the
matching tagged sources. [License](LICENSE) · [Credits and third-party notices](THIRD_PARTY_NOTICES.md)

### Resource-owned UV1 lightmaps

A map declares `eagleLightMaps.xml` and stores its PNG atlases in its own `lightmaps/` folder:

```xml
<eagleLightMaps uvSet="1">
  <lightmap texture="terrain_lm00" file="lightmaps/terrain/lm_00.png" />
</eagleLightMaps>
```

Texture paths are relative to the opened map resource. The MTA lightmap loader
reads this descriptor and creates textures using `:mapResource/file` paths.
DFF diffuse coordinates use UV0;
the first secondary stream is UV1. Shaded world rendering and DFF previews
multiply the atlas using UV1, while unshaded texture mode shows diffuse only.
Each diffuse material/atlas pair needs a unique texture alias in its TXD.
Use neutral BSP prelight so lighting is not multiplied twice. The existing DFF
import/export pipeline preserves secondary UV streams through saves.


### Material shader plugins

Shader-only plugins use the `eagle-material-v1` API. Install a plugin folder in
`plugins/` beside the executable, in Eagle's config directory, or in the source
checkout's `plugins/` folder. Config plugins take precedence. Each folder
contains `plugin.json`, a compatibility GLSL vertex shader and a fragment shader;
there are no native libraries or scripts to execute.

A map binds material aliases through `eagleMaterials.xml`:

```xml
<eagleMaterials version="1" plugin="example-materials">
  <material texture="terrain_lm00" file="materials/terrain.json"
            lightmap="lightmaps/terrain/lm_00.png" />
</eagleMaterials>
```

Material JSON declares its plugin ID, named map-local samplers, float4 uniform
values and optional generated fragment snippet. The plugin manifest declares
the sampler/uniform names and shader files. Cubemap samplers declare six PNG
faces in DDS +X/-X/+Y/-Y/+Z/-Z order. A 2D sampler may declare a `mipmaps`
array of map-local images, ordered from the full-size level down, to preserve
authored detail fades rather than generating new mipmaps. The host supplies `Time`, `CameraToWorld`,
`FogEnabled`, and each binding's UV1 lightmap, and preserves vertex prelight.
Resource and plugin paths must remain inside their owning folder. Material
framebuffer blending takes precedence over a fallback bitmap's alpha classification,
so additive black placeholders remain transparent rather than becoming cutouts.

Material plugins are installed separately; no material plugin is bundled with
the public release. Use **Preferences → Plugins** to inspect installed plugins,
read validation errors, and enable or disable them. Save preferences to apply
changes. Unshaded texture mode continues to show the diffuse texture.

## Background scenery

Eagle `<scenery background="true" flags="follow_camera" ... />` placements
preview as a sky background. Their position is a camera-relative offset;
rotation and scale keep their usual meaning. Backgrounds draw before world
geometry, without fog, depth writes, distance culling, or static batching,
and preserve authored DFF material order. Omit `follow_camera` for a fixed
background placement. Ordinary scenery continues to render in world space.
Eagle Loader's Follow Camera flag translates objects, buildings and scenery
with the camera. Enable it in the model or placement Flags panel; the preview
supports named `follow_camera`, numeric `51`, and direct `followCamera="true"`
attributes. A placement's explicit `followCamera="false"` overrides a model
flag. Rotation remains authored and position acts as a camera offset. Followers
render dynamically instead of being baked into static world cells. Camera following uses Eagle Loader's flag directly.

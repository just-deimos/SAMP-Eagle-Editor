# Third-party notices

## Project origin and modifications

SAMP Eagle Editor is a modified version of MTA Eagle Editor by Blue Eagle
(`BlueEagle12`) and its contributors. The fork is maintained by `just-deimos`
and distributed under GNU GPL version 3 only. Original copyright and license
notices apply to the upstream work. [Original project](https://github.com/BlueEagle12/MTA-Eagle-Editor)
· [License](LICENSE)

The December 15, 2026 fork changes add SA-MP 0.3.7 map loading, an English and
Russian language selector, Russian documentation, and SAMP Eagle Editor
branding. Release packages list their matching source version in `SOURCE.txt`.
[Fork source and releases](https://github.com/just-deimos/SAMP-Eagle-Editor/releases)

## Bundled components

The original Blender authoring add-on credits the Blue Eagle Team. The fork
distributes it under GPL-3.0-only using the existing Blender extension ID.

SAMP Eagle Editor uses the Rust crates listed in `Cargo.lock`. Their license metadata
is available from crates.io and in each downloaded crate's package.

The repository vendors a narrowly patched copy of Miniquad 0.4.10 under
`vendor/miniquad` so Windows builds request an OpenGL compatibility context.
Miniquad is available under the MIT or Apache License 2.0; both license texts
are included in that directory and in binary release packages under `LICENSES`.

The bundled Noto Sans font files are provided under the SIL Open Font License
1.1. Noto is a trademark of Google LLC. See the
[Noto fonts repository](https://github.com/notofonts/notofonts.github.io) for
project information and [LICENSES/OFL-1.1.txt](LICENSES/OFL-1.1.txt) for the
license text.

Multi Theft Auto, SA-MP, Grand Theft Auto, RenderWare, Rockstar Games, and other
names identify their respective projects or owners. SAMP Eagle Editor is an
independent community project.

use super::super::*;
use super::mta_maps::{MapDocument, world_removals};
use super::sa_map::{SEARCHLIGHTS_ZONE, WORLD_REMOVAL_RADIUS, world_removal_id};
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PawnObjectMode {
    Native,
    Streamer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MapChangeKind {
    Added,
    Removed,
}

enum PawnOperation {
    Remove {
        model: i32,
        radius: f32,
    },
    Create {
        model: i32,
        rotation: V3,
        world: i32,
        interior: i32,
        draw_distance: f32,
    },
}

pub(crate) struct MapChange {
    pub(crate) kind: MapChangeKind,
    pub(crate) model_name: String,
    pub(crate) source: String,
    pub(crate) position: Option<V3>,
    pub(crate) placement: Option<usize>,
    operation: Option<PawnOperation>,
    note: Option<&'static str>,
}

impl MapChange {
    pub(crate) fn is_exportable(&self) -> bool {
        self.operation.is_some()
    }

    pub(crate) fn note(&self, mode: PawnObjectMode) -> Option<&'static str> {
        self.note.or_else(|| match self.operation {
            Some(PawnOperation::Create { world, interior, .. })
                if mode == PawnObjectMode::Native && (world >= 0 || interior >= 0) =>
            {
                Some("CreateObject ignores the virtual world and interior. Use Streamer to preserve them.")
            }
            _ => None,
        })
    }
}

fn is_finite(position: V3) -> bool {
    [position.x, position.y, position.z]
        .into_iter()
        .all(f32::is_finite)
}

fn model_id(id: &str) -> Option<i32> {
    id.trim()
        .parse()
        .ok()
        .filter(|id| (1..=19_999).contains(id))
}

fn coordinates(position: V3) -> String {
    format!(
        "{}, {}, {}",
        pawn_float(position.x),
        pawn_float(position.y),
        pawn_float(position.z)
    )
}

fn pawn_float(value: f32) -> String {
    if value == 0.0 {
        return "0.0".into();
    }
    let mut formatted = value.to_string();
    if !formatted.contains('.') {
        formatted.push_str(".0");
    }
    formatted
}

fn model_label(id: &str, name: &str) -> String {
    if name.is_empty() || id.eq_ignore_ascii_case(name) {
        id.into()
    } else {
        format!("{id} — {name}")
    }
}

fn world_or_interior(p: &Placement, keys: &[&str]) -> i32 {
    keys.iter()
        .find_map(|key| p.attrs.get(*key))
        .and_then(|value| value.parse::<i32>().ok())
        .filter(|value| *value >= 0)
        .unwrap_or(-1)
}

fn added_placement(
    index: usize,
    p: &Placement,
    definitions: &HashMap<String, Definition>,
    stock: &HashMap<String, Definition>,
) -> MapChange {
    let position = is_finite(p.pos).then_some(p.pos);
    let native_model = model_id(&p.id).filter(|id| {
        stock.is_empty()
            || stock.get(&id.to_string()).is_some_and(|definition| {
                let name = definition
                    .attrs
                    .get("dff")
                    .map(String::as_str)
                    .unwrap_or_default();
                p.dff == p.id
                    || p.dff.is_empty()
                    || asset_key(name, ".dff") == asset_key(&p.dff, ".dff")
            })
    });
    let operation = native_model
        .filter(|_| position.is_some() && is_finite(p.rot))
        .map(|model| {
            let draw_distance = p.attrs.get("lodDistance").or_else(|| {
                definitions
                    .get(&p.id)
                    .and_then(|definition| definition.attrs.get("lodDistance"))
            });
            PawnOperation::Create {
                model,
                rotation: p.rot,
                world: world_or_interior(p, &["virtualWorld", "worldid", "dimension"]),
                interior: world_or_interior(p, &["interior", "interiorid"]),
                draw_distance: draw_distance
                    .and_then(|distance| distance.parse::<f32>().ok())
                    .filter(|distance| distance.is_finite() && *distance > 0.0)
                    .unwrap_or(0.0),
            }
        });
    let note = if native_model.is_none() {
        Some("Model is unavailable as a stock SA-MP 0.3.7 object.")
    } else if operation.is_none() {
        Some("Invalid position or rotation.")
    } else if (placement_scale(p) - 1.0).abs() > 0.0001 {
        Some("Pawn exports this object at its original model scale.")
    } else {
        None
    };
    MapChange {
        kind: MapChangeKind::Added,
        model_name: model_label(&p.id, &p.dff),
        source: p.zone.clone(),
        position,
        placement: Some(index),
        operation,
        note,
    }
}

fn removed_placement(
    id: &str,
    position: Option<V3>,
    radius: Option<f32>,
    source: &str,
    scripted: bool,
) -> MapChange {
    let model = model_id(id).or_else(|| (id == "-1").then_some(-1));
    let note = if scripted {
        Some("Client-scripted searchlight. Removal with RemoveBuildingForPlayer is unverified.")
    } else if model.is_none() || position.is_none() || radius.is_none() {
        Some("Invalid world removal model, position or radius.")
    } else {
        None
    };
    MapChange {
        kind: MapChangeKind::Removed,
        model_name: id.into(),
        source: source.into(),
        position,
        placement: None,
        operation: if note.is_none() {
            model
                .zip(radius)
                .map(|(model, radius)| PawnOperation::Remove { model, radius })
        } else {
            None
        },
        note,
    }
}

fn position_in(attrs: &BTreeMap<String, String>) -> Option<V3> {
    let value = |key| attrs.get(key)?.parse().ok();
    let position = V3 {
        x: value("posX")?,
        y: value("posY")?,
        z: value("posZ")?,
    };
    is_finite(position).then_some(position)
}

fn push_removal(
    rows: &mut Vec<MapChange>,
    exported: &mut HashMap<(i32, [u32; 3]), usize>,
    row: MapChange,
) {
    if let (Some(PawnOperation::Remove { model, radius }), Some(p)) = (&row.operation, row.position)
    {
        let bits = [p.x, p.y, p.z].map(|value| if value == 0.0 { 0 } else { value.to_bits() });
        if let Some(&index) = exported.get(&(*model, bits)) {
            if let Some(PawnOperation::Remove {
                radius: existing, ..
            }) = &mut rows[index].operation
            {
                *existing = existing.max(*radius);
            }
            return;
        }
        exported.insert((*model, bits), rows.len());
    }
    rows.push(row);
}

fn collect_changes(
    placements: &[Placement],
    states: &[ElementState],
    documents: &[MapDocument],
    definitions: &HashMap<String, Definition>,
    stock: &HashMap<String, Definition>,
) -> Vec<MapChange> {
    let mut rows = Vec::new();
    let mut exported = HashMap::new();
    let mut scene_removal_ids = HashSet::new();
    for (index, placement) in placements.iter().enumerate() {
        let deleted = states.get(index).is_some_and(|state| state.deleted);
        match (is_default_world_placement(placement), deleted) {
            (true, true) => {
                scene_removal_ids.insert(world_removal_id(placement));
                let mut row = removed_placement(
                    &placement.id,
                    is_finite(placement.pos).then_some(placement.pos),
                    Some(WORLD_REMOVAL_RADIUS),
                    &placement.zone,
                    placement
                        .attrs
                        .get("saIpl")
                        .is_some_and(|ipl| ipl == SEARCHLIGHTS_ZONE),
                );
                row.model_name = model_label(&placement.id, &placement.dff);
                row.placement = Some(index);
                push_removal(&mut rows, &mut exported, row);
            }
            (false, false) => rows.push(added_placement(index, placement, definitions, stock)),
            _ => {}
        }
    }
    for document in documents {
        let removals = match world_removals(document) {
            Ok(removals) => removals,
            Err(_) => {
                let mut row = removed_placement("", None, None, &document.path, false);
                row.note = Some("Unable to read world removals from this XML map.");
                rows.push(row);
                continue;
            }
        };
        for attrs in removals {
            // The editor writes a matching tag for each deleted world placement.
            // Its row above retains the selected object and its original transform.
            if attrs
                .get("id")
                .is_some_and(|id| scene_removal_ids.contains(id))
            {
                continue;
            }
            let position = position_in(&attrs);
            let radius = attrs
                .get("radius")
                .map_or(Some(WORLD_REMOVAL_RADIUS), |value| {
                    value
                        .parse::<f32>()
                        .ok()
                        .filter(|r| r.is_finite() && *r > 0.0)
                });
            let scripted = attrs
                .get("id")
                .is_some_and(|id| id.starts_with("removed_area69_searchlights_"));
            let row = removed_placement(
                attrs.get("model").map(String::as_str).unwrap_or_default(),
                position,
                radius,
                &document.path,
                scripted,
            );
            push_removal(&mut rows, &mut exported, row);
            if let Some(lod) = attrs
                .get("lodModel")
                .filter(|value| !matches!(value.as_str(), "0" | "-1"))
            {
                let row = removed_placement(lod, position, radius, &document.path, scripted);
                push_removal(&mut rows, &mut exported, row);
            }
        }
    }
    rows
}

pub(crate) fn current_map_changes(app: &AppState) -> Vec<MapChange> {
    let has_added = app.placements.iter().enumerate().any(|(index, placement)| {
        !is_default_world_placement(placement)
            && !app
                .element_states
                .get(index)
                .is_some_and(|state| state.deleted)
    });
    let stock = if has_added && app.gta_sa_dir.is_dir() {
        load_gta_sa_definitions(&app.gta_sa_dir)
    } else {
        HashMap::new()
    };
    collect_changes(
        &app.placements,
        &app.element_states,
        &app.map_documents,
        &app.definitions,
        &stock,
    )
}

fn pawn_comment(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_graphic() && ch != '\\' || ch == ' ' {
                ch
            } else {
                '?'
            }
        })
        .collect()
}

pub(crate) fn generate_pawn_map(rows: &[MapChange], mode: PawnObjectMode) -> String {
    let mut text = String::new();
    let objects = rows
        .iter()
        .filter(|row| matches!(row.operation, Some(PawnOperation::Create { .. })))
        .count();
    let removals = rows
        .iter()
        .filter(|row| matches!(row.operation, Some(PawnOperation::Remove { .. })))
        .count();
    text.push_str("// SAMP Eagle Editor map export for SA-MP 0.3.7.\n");
    text.push_str("// Compile as a filterscript, or move the creation and removal calls into your existing callbacks.\n");
    if removals != 0 {
        text.push_str("// Load before players connect. Apply removals only once per connection.\n");
        if removals > 1000 {
            text.push_str(
                "// This export exceeds the usual SA-MP client limit for building removals.\n",
            );
        }
    }
    if mode == PawnObjectMode::Native && objects > 1000 {
        text.push_str("// This export exceeds the SA-MP global object pool. Use Streamer.\n");
    }
    for row in rows {
        if let Some(note) = row.note(mode) {
            let kind = if row.is_exportable() {
                "Note"
            } else {
                "Skipped"
            };
            let model = pawn_comment(&row.model_name);
            let source = pawn_comment(&row.source);
            let location = row
                .position
                .map(coordinates)
                .unwrap_or_else(|| "unknown location".into());
            let _ = writeln!(text, "// {kind}: {model} at {location} ({source}). {note}");
        }
    }
    text.push_str("\n#define FILTERSCRIPT\n#include <a_samp>\n");
    if mode == PawnObjectMode::Streamer && objects != 0 {
        text.push_str("#include <streamer>\n");
    }
    if objects != 0 {
        if mode == PawnObjectMode::Streamer {
            let _ = write!(
                text,
                "\n#if defined STREAMER_ENABLE_TAGS\nnew DynamicObject:EagleMapObjects[{objects}];\n#else\nnew EagleMapObjects[{objects}];\n#endif\n"
            );
        } else {
            let _ = writeln!(text, "\nnew EagleMapObjects[{objects}];");
        }
    }
    text.push_str("\npublic OnFilterScriptInit()\n{\n");
    let creates = rows
        .iter()
        .filter_map(|row| match (&row.operation, row.position) {
            (
                Some(PawnOperation::Create {
                    model,
                    rotation,
                    world,
                    interior,
                    draw_distance,
                }),
                Some(position),
            ) => Some((
                model,
                coordinates(position),
                coordinates(*rotation),
                world,
                interior,
                *draw_distance,
            )),
            _ => None,
        });
    for (index, (model, pos, rot, world, interior, draw_distance)) in creates.enumerate() {
        let draw = pawn_float(draw_distance);
        match mode {
            PawnObjectMode::Native => {
                let _ = writeln!(
                    text,
                    "    EagleMapObjects[{index}] = CreateObject({model}, {pos}, {rot}, {draw});"
                );
            }
            PawnObjectMode::Streamer => {
                let stream = if draw_distance == 0.0 {
                    "STREAMER_OBJECT_SD".into()
                } else {
                    format!("({draw} > STREAMER_OBJECT_SD ? {draw} : STREAMER_OBJECT_SD)")
                };
                let _ = writeln!(
                    text,
                    "    EagleMapObjects[{index}] = CreateDynamicObject({model}, {pos}, {rot}, {world}, {interior}, -1, {stream}, {draw});"
                );
            }
        }
    }
    text.push_str("    return 1;\n}\n");
    if objects != 0 {
        let (valid, destroy) = match mode {
            PawnObjectMode::Native => ("IsValidObject", "DestroyObject"),
            PawnObjectMode::Streamer => ("IsValidDynamicObject", "DestroyDynamicObject"),
        };
        let _ = write!(
            text,
            "\npublic OnFilterScriptExit()\n{{\n    for (new i = 0; i < sizeof EagleMapObjects; i++)\n    {{\n        if ({valid}(EagleMapObjects[i]))\n            {destroy}(EagleMapObjects[i]);\n    }}\n    return 1;\n}}\n"
        );
    }
    if removals != 0 {
        text.push_str("\npublic OnPlayerConnect(playerid)\n{\n");
        for row in rows {
            if let (Some(PawnOperation::Remove { model, radius }), Some(pos)) =
                (&row.operation, row.position)
            {
                let _ = writeln!(
                    text,
                    "    RemoveBuildingForPlayer(playerid, {model}, {}, {});",
                    coordinates(pos),
                    pawn_float(*radius)
                );
            }
        }
        text.push_str("    return 1;\n}\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placement(id: &str, x: f32, attrs: &[(&str, &str)]) -> Placement {
        Placement {
            id: id.into(),
            dff: id.into(),
            zone: "example".into(),
            tag: "object".into(),
            attrs: attrs
                .iter()
                .map(|(key, value)| ((*key).into(), (*value).into()))
                .collect(),
            pos: V3 { x, y: -2.0, z: 3.0 },
            rot: V3 {
                x: 0.0,
                y: 0.0,
                z: 90.0,
            },
        }
    }

    fn removal_doc(text: &str) -> MapDocument {
        MapDocument {
            path: "maps/world_edits.map".into(),
            text: text.into(),
        }
    }

    fn example_changes() -> Vec<MapChange> {
        let live_world = placement("1000", 1.0, &[("saIpl", "example"), ("saInstance", "2")]);
        let removed = placement("3279", 10.25, &[("saIpl", "example"), ("saInstance", "1")]);
        let lod = placement("3278", 19.0, &[("saIpl", "example"), ("saInstance", "3")]);
        let placed = placement("3279", 16.0, &[("dimension", "7"), ("interior", "2")]);
        let discarded = placement("1655", 12.0, &[]);
        let docs = [removal_doc(
            "<map><removeWorldObject id=\"removed_example_1\" model=\"3279\" posX=\"10.25\" posY=\"-2\" posZ=\"3\" radius=\"0.1\"/></map>",
        )];
        collect_changes(
            &[live_world, removed, lod, placed, discarded],
            &[
                ElementState::default(),
                ElementState {
                    deleted: true,
                    hidden: false,
                },
                ElementState {
                    deleted: true,
                    hidden: false,
                },
                ElementState {
                    deleted: false,
                    hidden: true,
                },
                ElementState {
                    deleted: true,
                    hidden: false,
                },
            ],
            &docs,
            &HashMap::new(),
            &HashMap::new(),
        )
    }

    #[test]
    fn stock_removals_and_placements_export_as_net_map_changes() {
        let rows = example_changes();
        assert_eq!(rows.len(), 3);
        let native = generate_pawn_map(&rows, PawnObjectMode::Native);
        assert_eq!(native.matches("RemoveBuildingForPlayer(").count(), 2);
        assert!(native.contains("RemoveBuildingForPlayer(playerid, 3279, 10.25, -2.0, 3.0, 0.1);"));
        assert!(native.contains("RemoveBuildingForPlayer(playerid, 3278, 19.0, -2.0, 3.0, 0.1);"));
        assert!(native.contains("CreateObject(3279, 16.0, -2.0, 3.0, 0.0, 0.0, 90.0, 0.0);"));
        assert!(native.contains("CreateObject ignores the virtual world and interior"));
        assert!(!native.contains("1655"));
        let streamer = generate_pawn_map(&rows, PawnObjectMode::Streamer);
        assert!(streamer.contains("#include <streamer>"));
        assert!(streamer.contains("CreateDynamicObject(3279, 16.0, -2.0, 3.0, 0.0, 0.0, 90.0, 7, 2, -1, STREAMER_OBJECT_SD, 0.0);"));
        assert!(streamer.contains("DestroyDynamicObject(EagleMapObjects[i]);"));
    }

    #[test]
    fn saved_removals_include_lods_and_deduplicate_the_same_position() {
        let docs = [removal_doc(
            "<map><removeWorldObject model=\"3279\" lodModel=\"3278\" posX=\"10\" posY=\"0\" posZ=\"3\" radius=\"0.1\"/><removeWorldObject model=\"3279\" posX=\"10\" posY=\"-0\" posZ=\"3\" radius=\"0.2\"/></map>",
        )];
        let rows = collect_changes(&[], &[], &docs, &HashMap::new(), &HashMap::new());
        let code = generate_pawn_map(&rows, PawnObjectMode::Native);
        assert_eq!(rows.len(), 2);
        assert_eq!(code.matches("RemoveBuildingForPlayer(").count(), 2);
        assert!(code.contains("3279, 10.0, 0.0, 3.0, 0.2);"));
        assert!(code.contains("3278, 10.0, 0.0, 3.0, 0.1);"));
    }

    #[test]
    fn client_scripted_and_custom_models_are_listed_without_unsafe_calls() {
        let scripted = placement(
            "2887",
            1.0,
            &[("saIpl", SEARCHLIGHTS_ZONE), ("saInstance", "1")],
        );
        let custom = placement("custom\nCall()", 2.0, &[]);
        let invalid = placement("3279", f32::INFINITY, &[]);
        let rows = collect_changes(
            &[scripted, custom, invalid],
            &[ElementState {
                deleted: true,
                hidden: false,
            }],
            &[],
            &HashMap::new(),
            &HashMap::new(),
        );
        let code = generate_pawn_map(&rows, PawnObjectMode::Native);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| !row.is_exportable()));
        assert!(code.contains("Client-scripted searchlight"));
        assert!(code.contains("custom?Call()"));
        assert!(!code.contains("RemoveBuildingForPlayer("));
        assert!(!code.contains("CreateObject("));
    }

    #[test]
    #[ignore = "requires pawncc and the SA-MP and Streamer headers; set EAGLE_PAWNCC and EAGLE_STREAMER_INCLUDE"]
    fn generated_filterscripts_compile_with_pawncc() {
        let compiler = PathBuf::from(env::var_os("EAGLE_PAWNCC").unwrap());
        let native_include = compiler.parent().unwrap().join("include");
        let streamer_include = PathBuf::from(env::var_os("EAGLE_STREAMER_INCLUDE").unwrap());
        let dir = env::temp_dir().join(format!("eagle_pawn_test_{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::copy(streamer_include, dir.join("streamer.inc")).unwrap();
        for (name, mode) in [
            ("native", PawnObjectMode::Native),
            ("streamer", PawnObjectMode::Streamer),
        ] {
            let source = dir.join(format!("{name}.pwn"));
            fs::write(&source, generate_pawn_map(&example_changes(), mode)).unwrap();
            let output = Command::new(&compiler)
                .current_dir(&dir)
                .arg(&source)
                .arg(format!("-i{}", native_include.display()))
                .arg(format!("-i{}", dir.display()))
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                output.status.success() && dir.join(format!("{name}.amx")).is_file(),
                "{name}: {stdout}\n{stderr}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

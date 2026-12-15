use super::*;

// These are the three models attached by ATTACH_SEARCHLIGHT_TO_SEARCHLIGHT_OBJECT,
// in attachment order: stand, housing, bulb.
const PARTS: [(&[u8], &str); 3] = [
    (b"A51_SPOTBASE", "2889"),
    (b"A51_SPOTHOUSING", "2888"),
    (b"A51_SPOTBULB", "2887"),
];

fn object_table(script: &[u8]) -> Option<(&[u8], usize)> {
    // The first jump skips the variables; the next skips the SCM model table.
    fn jump_target(bytes: &[u8]) -> Option<usize> {
        let target = bytes.strip_prefix(&[2, 0, 1])?.get(..4)?;
        Some(u32::from_le_bytes(target.try_into().ok()?) as usize)
    }

    let start = jump_target(script)?;
    let end = jump_target(script.get(start..)?)?;
    let table = script.get(start..end)?;
    let models = table.get(12..)?;
    (models.len() / 24 == rd32(table, 8) as usize && models.len() % 24 == 0)
        .then_some((models, end))
}

fn create_object(bytes: &[u8]) -> Option<(i16, V3, u16, &[u8])> {
    let bytes = bytes.strip_prefix(&[0x9b, 0x02])?;
    let (model, row) = match *bytes.first()? {
        4 => (*bytes.get(1)? as i8 as i16, bytes.get(2..)?),
        5 => (rd16(bytes.get(..3)?, 1) as i16, bytes.get(3..)?),
        _ => return None,
    };
    let args = row.get(..18)?;
    if [args[0], args[5], args[10], args[15]] != [6, 6, 6, 3] {
        return None;
    }
    let pos = V3 {
        x: rdf32(args, 1),
        y: rdf32(args, 6),
        z: rdf32(args, 11),
    };
    [pos.x, pos.y, pos.z]
        .into_iter()
        .all(f32::is_finite)
        .then_some((model, pos, rd16(args, 16), &row[18..]))
}

fn scripted_fixture_origins(script: &[u8]) -> Option<Vec<V3>> {
    let (models, code_start) = object_table(script)?;
    let mut model_ids = [0; PARTS.len()];
    for (index, (name, _)) in PARTS.iter().enumerate() {
        let slot = models.chunks_exact(24).position(|row| {
            let end = row.iter().position(|&b| b == 0).unwrap_or(row.len());
            row[..end].eq_ignore_ascii_case(name)
        })?;
        model_ids[index] = i16::try_from(slot).ok()?.checked_neg()?;
    }

    // The stock script issues three consecutive CREATE_OBJECT_NO_OFFSET
    // commands with literal coordinates, then attaches their local handles.
    // Read only that pattern; other mission instructions are never executed.
    let mut matches = Vec::new();
    for (offset, start) in script[code_start..].windows(2).enumerate() {
        if start != [0x9b, 0x02] {
            continue;
        }
        let mut block = &script[code_start + offset..];
        let mut positions = [V3::default(); 3];
        let mut handles = [0; 3];
        let mut found = [false; 3];
        if !positions.iter_mut().all(|position| {
            let Some((id, pos, handle, next)) = create_object(block) else {
                return false;
            };
            let Some(part) = model_ids.iter().position(|&part| part == id) else {
                return false;
            };
            if found[part] {
                return false;
            }
            found[part] = true;
            *position = pos;
            handles[part] = handle;
            block = next;
            true
        }) {
            continue;
        }
        let Some(attach) = block.get(..14) else {
            continue;
        };
        if positions[0] == positions[1]
            && positions[0] == positions[2]
            && attach.starts_with(&[0xca, 0x06, 3])
            && [5, 8, 11]
                .into_iter()
                .zip(handles)
                .all(|(offset, handle)| attach[offset] == 3 && rd16(attach, offset + 1) == handle)
            && handles[0] != handles[1]
            && handles[0] != handles[2]
            && handles[1] != handles[2]
            && !matches.contains(&positions[0])
        {
            matches.push(positions[0]);
        }
    }
    Some(matches)
}

fn on_tower(tower: V3, fixture: V3) -> bool {
    // The point is slightly off the tower's origin in XY and on its upper
    // platform. Matching real towers keeps the other missions' props out.
    (fixture.x - tower.x).hypot(fixture.y - tower.y) < 0.25
        && (17.0..=22.0).contains(&(fixture.z - tower.z))
}

pub(super) fn area69_instances(
    root: &Path,
    bundled_script: Option<&[u8]>,
    placements: &[Placement],
) -> Vec<Instance> {
    let Some(script) = bundled_script.map(std::borrow::Cow::Borrowed).or_else(|| {
        fs::read(root.join("data").join("script").join("main.scm"))
            .ok()
            .map(std::borrow::Cow::Owned)
    }) else {
        return Vec::new();
    };
    let Some(origins) = scripted_fixture_origins(&script) else {
        return Vec::new();
    };
    let mut fixtures = Vec::new();
    for tower in placements.iter().filter(|tower| tower.id == "3279") {
        let Some(&pos) = origins.iter().find(|&&pos| on_tower(tower.pos, pos)) else {
            continue;
        };
        for (_, model) in PARTS {
            if placements
                .iter()
                .any(|p| p.id == model && on_tower(tower.pos, p.pos))
            {
                continue;
            }
            fixtures.push(Instance {
                model: model.into(),
                interior: 0,
                pos,
                quaternion: [0.0, 0.0, 0.0, 1.0],
                lod: -1,
            });
        }
    }
    fixtures
}

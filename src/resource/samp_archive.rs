use std::{collections::HashMap, fs, path::Path};

/// Read map data shipped in SA-MP's bundled PE32 archive. The DLL is only read
/// as a file: the archive directory and its initializer are never executed.
pub(super) struct SampArchive {
    files: HashMap<&'static str, Vec<u8>>,
}

const MAP_FILES: &[(&str, &str)] = &[
    ("gta.dat", "data/gta.dat"),
    ("default.dat", "data/default.dat"),
    ("default.ide", "data/default.ide"),
    ("lan2.ide", "data/maps/la/lan2.ide"),
    ("laxref.ide", "data/maps/la/laxref.ide"),
    ("law2.ide", "data/maps/la/law2.ide"),
    ("main.scm", "data/script/main.scm"),
];

impl SampArchive {
    pub(super) fn open(root: &Path) -> Option<Self> {
        let path = root.join("samparc.dll");
        if !root.join("samp.dll").is_file() || fs::metadata(&path).ok()?.len() > 16 * 1024 * 1024 {
            return None;
        }
        Self::parse(&fs::read(path).ok()?)
    }

    pub(super) fn get(&self, relative: &str) -> Option<&[u8]> {
        let relative = relative.replace('\\', "/");
        self.files
            .iter()
            .find(|(path, _)| path.eq_ignore_ascii_case(&relative))
            .map(|(_, bytes)| bytes.as_slice())
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let pe = Pe::parse(bytes)?;
        let code = pe.section(b".text")?;
        let names = pe.section(b".rdata")?;
        let data = pe.section(b".data")?;
        let first = names
            .bytes
            .windows(b"ar_stats.dat\0".len())
            .position(|window| window == b"ar_stats.dat\0")?;
        let name_address = names.address.checked_add(first as u32)?;
        let directory = data
            .bytes
            .windows(4)
            .step_by(4)
            .position(|window| window == name_address.to_le_bytes())?
            * 4;
        let mut file_ids = HashMap::new();
        for (index, word) in data.bytes[directory..].chunks_exact(4).take(64).enumerate() {
            let Some(name) = names
                .tail(word32(word, 0)?)
                .and_then(|tail| tail.iter().position(|&b| b == 0).map(|end| &tail[..end]))
            else {
                break;
            };
            if let Some((_, relative)) = MAP_FILES.iter().find(|(key, _)| key.as_bytes() == name) {
                file_ids.insert(*relative, index as u32);
            }
        }
        if file_ids.len() != MAP_FILES.len() {
            return None;
        }

        // The 0.3.7 archive initializes parallel entries (data pointer, size)
        // with two consecutive MOV [abs32], imm32 instructions.
        let table_base = code.bytes.windows(20).find_map(|pair| {
            let (slot, content, len) = initializer(pair)?;
            let bytes = data.tail(content)?.get(..len as usize)?;
            (content == data.address && bytes.starts_with(b"####")).then_some(slot)
        })?;
        let entries: HashMap<_, _> = code
            .bytes
            .windows(20)
            .filter_map(|pair| {
                let (slot, content, len) = initializer(pair)?;
                Some((slot, data.tail(content)?.get(..len as usize)?))
            })
            .collect();
        let mut files = HashMap::new();
        for (relative, index) in file_ids {
            let slot = table_base.checked_add(index * 8)?;
            files.insert(relative, entries.get(&slot)?.to_vec());
        }
        if !files["data/gta.dat"]
            .windows(8)
            .any(|line| line.eq_ignore_ascii_case(b"SAMP\\sam"))
            || !files["data/script/main.scm"].starts_with(&[2, 0, 1])
        {
            return None;
        }
        Some(Self { files })
    }
}

fn initializer(pair: &[u8]) -> Option<(u32, u32, u32)> {
    if pair.get(..2)? != [0xc7, 0x05] || pair.get(10..12)? != [0xc7, 0x05] {
        return None;
    }
    let dest = word32(pair, 2)?;
    let len = word32(pair, 16)?;
    (word32(pair, 12)? == dest.checked_add(4)? && len != 0).then_some((dest, word32(pair, 6)?, len))
}

fn word32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}

struct Section<'a> {
    address: u32,
    bytes: &'a [u8],
}

impl<'a> Section<'a> {
    fn tail(&self, address: u32) -> Option<&'a [u8]> {
        let offset = address.checked_sub(self.address)? as usize;
        self.bytes.get(offset..)
    }
}

struct Pe<'a> {
    bytes: &'a [u8],
    base: u32,
    section_headers: &'a [u8],
}

impl<'a> Pe<'a> {
    fn parse(bytes: &'a [u8]) -> Option<Self> {
        if !bytes.starts_with(b"MZ") {
            return None;
        }
        let nt = word32(bytes, 0x3c)? as usize;
        let header = bytes.get(nt..)?;
        if !header.starts_with(b"PE\0\0\x4c\x01") || header.get(24..26)? != [0x0b, 1] {
            return None;
        }
        let count = u16::from_le_bytes(header.get(6..8)?.try_into().ok()?) as usize;
        let optional_len = u16::from_le_bytes(header.get(20..22)?.try_into().ok()?) as usize;
        let start = 24 + optional_len;
        Some(Self {
            bytes,
            base: word32(header, 24 + 28)?,
            section_headers: header.get(start..start + count * 40)?,
        })
    }

    fn section(&self, name: &[u8]) -> Option<Section<'a>> {
        let header = self.section_headers.chunks_exact(40).find(|row| {
            let end = row[..8].iter().position(|&byte| byte == 0).unwrap_or(8);
            &row[..end] == name
        })?;
        let start = word32(header, 20)? as usize;
        let size = word32(header, 16)? as usize;
        Some(Section {
            address: self.base.checked_add(word32(header, 12)?)?,
            bytes: self.bytes.get(start..start.checked_add(size)?)?,
        })
    }
}

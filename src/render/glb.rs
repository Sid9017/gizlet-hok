//! Lightweight zero-dependency GLB geometry reader (adapted from `Sid9017/element/src/bin/hero3d/glb.rs`).
//!
//! Reads POSITION, NORMAL, TEXCOORD_0 and triangle indices directly from normalized Tripo GLBs
//! without redundantly decoding embedded textures — albedo RGB + Cycles baked AO Alpha are loaded
//! from the companion `<stem>_rgba.png` file.

use raylib_sys as r;
use std::ffi::c_void;
use std::path::Path;

pub struct RawMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u16>,
}

/// Upload a `RawMesh` to GPU as a raylib `Mesh` (safe for GL 3.3, GLES 3.0 & WebGL 2).
pub fn upload_raw_mesh(raw: &RawMesh, colors: Option<&[[u8; 4]]>) -> r::Mesh {
    let vcount = raw.positions.len();
    let tcount = raw.indices.len() / 3;
    unsafe {
        let mut mesh: r::Mesh = std::mem::zeroed();
        mesh.vertexCount = vcount as i32;
        mesh.triangleCount = tcount as i32;

        let v_bytes = vcount * 3 * std::mem::size_of::<f32>();
        let verts = r::MemAlloc(v_bytes as u32) as *mut f32;
        for (i, p) in raw.positions.iter().enumerate() {
            *verts.add(i * 3) = p[0];
            *verts.add(i * 3 + 1) = p[1];
            *verts.add(i * 3 + 2) = p[2];
        }
        mesh.vertices = verts;

        let norms = r::MemAlloc(v_bytes as u32) as *mut f32;
        for (i, n) in raw.normals.iter().enumerate() {
            *norms.add(i * 3) = n[0];
            *norms.add(i * 3 + 1) = n[1];
            *norms.add(i * 3 + 2) = n[2];
        }
        mesh.normals = norms;

        let uv_bytes = vcount * 2 * std::mem::size_of::<f32>();
        let uvs = r::MemAlloc(uv_bytes as u32) as *mut f32;
        for (i, uv) in raw.uvs.iter().enumerate() {
            *uvs.add(i * 2) = uv[0];
            *uvs.add(i * 2 + 1) = uv[1];
        }
        mesh.texcoords = uvs;

        if let Some(cols) = colors {
            let c_bytes = vcount * 4;
            let cb = r::MemAlloc(c_bytes as u32) as *mut u8;
            for (i, c) in cols.iter().enumerate() {
                *cb.add(i * 4) = c[0];
                *cb.add(i * 4 + 1) = c[1];
                *cb.add(i * 4 + 2) = c[2];
                *cb.add(i * 4 + 3) = c[3];
            }
            mesh.colors = cb;
        }

        let i_bytes = raw.indices.len() * std::mem::size_of::<u16>();
        let idx = r::MemAlloc(i_bytes as u32) as *mut u16;
        std::ptr::copy_nonoverlapping(raw.indices.as_ptr(), idx, raw.indices.len());
        mesh.indices = idx;

        r::UploadMesh(&mut mesh, false);
        let _ = std::ptr::null::<c_void>();
        mesh
    }
}

pub fn load_glb_file(path: &Path) -> Option<RawMesh> {
    let bytes = std::fs::read(path).ok()?;
    parse_glb(&bytes)
}

pub fn parse_glb(file: &[u8]) -> Option<RawMesh> {
    let u32_at = |at: usize| -> Option<usize> {
        Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    if file.get(..4)? != b"glTF" {
        return None;
    }
    let json_len = u32_at(12)?;
    let json_end = 20 + json_len;
    let about = Reader {
        text: file.get(20..json_end)?,
        at: 0,
    }
    .value()?;
    let bin_len = u32_at(json_end)?;
    let numbers = file.get(json_end + 8..json_end + 8 + bin_len)?;

    let meshes = about.get("meshes")?.list()?;
    let prim = meshes.first()?.get("primitives")?.list()?.first()?;

    const FLOATS: usize = 5126;
    const USHORTS: usize = 5123;
    const UINTS: usize = 5125;

    let column = |accessor_idx: usize, expected_type: usize, width: usize| -> Option<&[u8]> {
        let accessor = &about.get("accessors")?.list()?[accessor_idx];
        let view = &about.get("bufferViews")?.list()?[accessor.get("bufferView")?.whole()?];
        if accessor.get("componentType")?.whole()? != expected_type
            || view
                .get("byteStride")
                .is_some_and(|s| s.whole() != Some(width))
        {
            return None;
        }
        let off = |j: &Json| j.get("byteOffset").map_or(Some(0), Json::whole);
        let first = off(accessor)? + off(view)?;
        numbers.get(first..first + accessor.get("count")?.whole()? * width)
    };

    let attrs = prim.get("attributes")?;
    let floats = |name: &str, width: usize| -> Option<Vec<f32>> {
        let acc = attrs.get(name)?.whole()?;
        let bytes = column(acc, FLOATS, width * 4)?;
        Some(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
        )
    };

    let positions: Vec<[f32; 3]> = floats("POSITION", 3)?.as_chunks::<3>().0.to_vec();
    let normals: Vec<[f32; 3]> = floats("NORMAL", 3)
        .map(|v| v.as_chunks::<3>().0.to_vec())
        .unwrap_or_else(|| vec![[0.0, 1.0, 0.0]; positions.len()]);
    let uvs: Vec<[f32; 2]> = floats("TEXCOORD_0", 2)
        .map(|v| v.as_chunks::<2>().0.to_vec())
        .unwrap_or_else(|| vec![[0.0, 0.0]; positions.len()]);

    let idx_acc = prim.get("indices")?.whole()?;
    let indices: Vec<u16> = if let Some(bytes) = column(idx_acc, USHORTS, 2) {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .collect()
    } else {
        let bytes = column(idx_acc, UINTS, 4)?;
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b) as u16)
            .collect()
    };

    Some(RawMesh {
        positions,
        normals,
        uvs,
        indices,
    })
}

enum Json {
    Map(Vec<(String, Json)>),
    List(Vec<Json>),
    Text,
    Number(f64),
    Word,
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        let Self::Map(entries) = self else {
            return None;
        };
        entries.iter().find(|e| e.0 == key).map(|e| &e.1)
    }
    fn list(&self) -> Option<&[Json]> {
        let Self::List(items) = self else {
            return None;
        };
        Some(items)
    }
    fn whole(&self) -> Option<usize> {
        let Self::Number(n) = self else {
            return None;
        };
        Some(*n as usize)
    }
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.at)?.is_ascii_whitespace() {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }
    fn skip(&mut self, expected: u8) -> Option<()> {
        (self.peek()? == expected).then(|| self.at += 1)
    }
    fn entries(&mut self, end: u8, mut f: impl FnMut(&mut Self) -> Option<()>) -> Option<()> {
        self.at += 1;
        let mut first = true;
        while self.peek()? != end {
            if !std::mem::take(&mut first) {
                self.skip(b',')?;
            }
            f(self)?;
        }
        self.skip(end)
    }
    fn text(&mut self) -> Option<String> {
        self.skip(b'"')?;
        let start = self.at;
        while *self.text.get(self.at)? != b'"' {
            self.at += if self.text[self.at] == b'\\' { 2 } else { 1 };
        }
        self.at += 1;
        Some(String::from_utf8_lossy(&self.text[start..self.at - 1]).into_owned())
    }
    fn value(&mut self) -> Option<Json> {
        match self.peek()? {
            b'{' => {
                let mut map = Vec::new();
                self.entries(b'}', |r| {
                    let k = r.text()?;
                    r.skip(b':')?;
                    map.push((k, r.value()?));
                    Some(())
                })?;
                Some(Json::Map(map))
            }
            b'[' => {
                let mut list = Vec::new();
                self.entries(b']', |r| {
                    list.push(r.value()?);
                    Some(())
                })?;
                Some(Json::List(list))
            }
            b'"' => self.text().map(|_| Json::Text),
            _ => {
                let rest = &self.text[self.at..];
                let len = rest
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c))
                    .count();
                self.at += len;
                let word = std::str::from_utf8(&rest[..len]).ok()?;
                match word {
                    "true" | "false" | "null" => Some(Json::Word),
                    _ => word.parse().ok().map(Json::Number),
                }
            }
        }
    }
}

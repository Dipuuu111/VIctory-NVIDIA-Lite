//! Everything specific to the title: its container formats, build
//! identities, and the hooks we place in its code (located by per-build
//! offsets or byte-pattern signatures). What may and may not be stored here
//! is defined in docs/asset-policy.md.

pub mod sgd5;

/// A single byte-checked code patch applied to a mapped title image before execution.
#[derive(Debug, Clone, Copy)]
pub struct CodePatch {
    pub name: &'static str,
    pub rva: u32,
    pub expect: &'static [u8],
    pub write: &'static [u8],
}

/// How the title asks for its graphics heap: one reservation below 4 GiB of
/// `total` bytes with allocation type `kind`, later split into parts whose
/// first `prefix` bytes stay as they are and whose rest gets the twin in the
/// card's memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphicsHeap {
    pub total: usize,
    pub prefix: usize,
    pub kind: u32,
}

/// A change to title code that goes through code of ours: at `rva`, the
/// bytes `expect` become a jump to `body`, which jumps back after them.
#[derive(Debug, Clone, Copy)]
pub struct CodeDetour {
    pub name: &'static str,
    pub rva: u32,
    pub expect: &'static [u8],
    pub body: &'static [u8],
}

/// Places `VICTORY_CBV_ALIGN` changes so constant buffers start on 256 bytes
/// instead of 16. Each is checked against `expect` before anything is written.
#[derive(Debug, Clone, Copy)]
pub struct CbvAlign {
    pub pool: &'static [CodePatch],
    pub view_block: CodePatch,
    pub heap_shifts: &'static [CodePatch],
    pub heap_rounds: &'static [CodeDetour],
}

const MOV_R8D_16: &[u8] = &[0x41, 0xb8, 0x10, 0x00, 0x00, 0x00];
const MOV_R8D_256: &[u8] = &[0x41, 0xb8, 0x00, 0x01, 0x00, 0x00];

const fn pool_site(name: &'static str, rva: u32) -> CodePatch {
    CodePatch { name, rva, expect: MOV_R8D_16, write: MOV_R8D_256 }
}

/// A specific build of the title executable we know how to run.
#[derive(Debug, Clone, Copy)]
pub struct KnownBuild {
    /// Our own label, e.g. "1.0.0 retail".
    pub label: &'static str,
    /// BLAKE3 of the original executable, hex.
    pub blake3: &'static str,
    /// The title's graphics heap, for `VICTORY_HEAP_TWIN`.
    pub graphics_heap: Option<GraphicsHeap>,
    /// The changes `VICTORY_CBV_ALIGN` makes.
    pub cbv_align: Option<CbvAlign>,
}

/// Known executable builds.
pub const KNOWN_BUILDS: &[KnownBuild] = &[KnownBuild {
    label: "Xbox Series master",
    blake3: "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93",
    graphics_heap: Some(GraphicsHeap { total: 0xb90_0000, prefix: 0xb0_0000, kind: 0x4_2000 }),
    cbv_align: Some(CbvAlign {
        pool: &[
            pool_site("graphics constants, copied", 0x3_78dd),
            pool_site("graphics constants, written by a callback", 0x248_d6ed),
            pool_site("graphics constants, copied (second form)", 0x4d9_f530),
            pool_site("compute constants, copied", 0x4_c11d),
            pool_site("compute constants, written by a callback", 0x248_d79d),
            pool_site("compute constants, copied (second form)", 0x4ee_ccd0),
        ],
        view_block: CodePatch {
            name: "per-view constant block",
            rva: 0x2bd_271a,
            expect: &[0x41, 0xb8, 0x01, 0x00, 0x00, 0x00],
            write: MOV_R8D_256,
        },
        heap_shifts: &[
            CodePatch {
                name: "material heap: units",
                rva: 0x5ac_f120,
                expect: &[0x48, 0xc1, 0xea, 0x04],
                write: &[0x48, 0xc1, 0xea, 0x08],
            },
            CodePatch {
                name: "material heap: address of a unit",
                rva: 0xf_a08f,
                expect: &[0x48, 0xc1, 0xe0, 0x04],
                write: &[0x48, 0xc1, 0xe0, 0x08],
            },
            CodePatch {
                name: "material heap: first unit given back",
                rva: 0x4fb_0356,
                expect: &[0x48, 0xc1, 0xe8, 0x04],
                write: &[0x48, 0xc1, 0xe8, 0x08],
            },
        ],
        heap_rounds: &[
            CodeDetour {
                name: "material heap: units taken",
                rva: 0xf_9f11,
                expect: &[0x48, 0x83, 0xc2, 0x0f, 0x48, 0xc1, 0xea, 0x04],
                body: &[0x48, 0x81, 0xc2, 0xff, 0x00, 0x00, 0x00, 0x48, 0xc1, 0xea, 0x08],
            },
            CodeDetour {
                name: "material heap: units given back",
                rva: 0x4fb_033b,
                expect: &[0x49, 0x83, 0xc0, 0x0f, 0x49, 0xc1, 0xe8, 0x04],
                body: &[0x49, 0x81, 0xc0, 0xff, 0x00, 0x00, 0x00, 0x49, 0xc1, 0xe8, 0x08],
            },
        ],
    }),
}];

/// Looks up a build by the BLAKE3 hash of its executable.
pub fn identify(blake3_hex: &str) -> Option<&'static KnownBuild> {
    KNOWN_BUILDS
        .iter()
        .find(|b| b.blake3.eq_ignore_ascii_case(blake3_hex))
}

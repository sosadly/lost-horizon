//! Skinned meshes the game keeps for a client mod (`DrawClientHost::keep_skinned_mesh`,
//! `free_skinned_mesh`, and `BlockEntityDrawContext::skinned_mesh`): vertices weighted to bones,
//! handed over once and drawn by a small handle with this frame's bone transforms. A `ModelPart`
//! tree bends only at its parts' edges; here a joint bends smoothly, and a wasm mod sends some
//! bones a frame instead of thousands of quads.
//!
//! Added by the LOST HORIZON fork.

/// The most bones one mesh has ([`SkinnedMeshError::TooManyBones`]).
pub const SKINNED_MESH_MAX_BONES: u32 = 128;
/// The most vertices one mesh has ([`SkinnedMeshError::TooManyVertices`]).
pub const SKINNED_MESH_MAX_VERTICES: u32 = 32_768;
/// The most quads one mesh has, all groups together ([`SkinnedMeshError::TooManyQuads`]).
pub const SKINNED_MESH_MAX_QUADS: u32 = 32_768;
/// The most groups one mesh has: a draw picks them with the bits of a `u64`
/// ([`SkinnedMeshError::TooManyGroups`]).
pub const SKINNED_MESH_MAX_GROUPS: u32 = 64;
/// The most meshes one mod keeps at once ([`SkinnedMeshError::OverBudget`]).
pub const SKINNED_MESH_MOD_MESHES: u32 = 256;
/// The most quads all the meshes of one mod hold together ([`SkinnedMeshError::OverBudget`]).
pub const SKINNED_MESH_MOD_QUADS: u32 = 262_144;

/// A vertex at rest: its place in the mesh's own space, in blocks, and the bones that move it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct SkinnedVertex {
    /// Where it lies in the rest pose, in blocks.
    pub pos: [f32; 3],
    /// Up to four bones, by index. A bone of weight 0 is not read.
    pub bones: [u8; 4],
    /// How much each bone moves it: none negative, and 1 together.
    pub weights: [f32; 4],
}

impl SkinnedVertex {
    /// A vertex at `pos` moved by `bones` as `weights` says.
    pub const fn new(pos: [f32; 3], bones: [u8; 4], weights: [f32; 4]) -> Self {
        Self {
            pos,
            bones,
            weights,
        }
    }
}

/// One corner of a quad: its vertex, texture coordinates from 0 to 1 across the texture, and the
/// normal at rest it is lit by (unit length; corners sharing one look rounded).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct SkinnedCorner {
    /// The vertex, by its index in [`SkinnedMesh::vertices`].
    pub vertex: u32,
    /// Texture coordinates, 0 to 1 across the texture the draw names.
    pub uv: [f32; 2],
    /// The normal in the rest pose.
    pub normal: [f32; 3],
}

impl SkinnedCorner {
    /// Corner of `vertex` at `uv`, lit by `normal`.
    pub const fn new(vertex: u32, uv: [f32; 2], normal: [f32; 3]) -> Self {
        Self { vertex, uv, normal }
    }
}

/// A mesh to keep. Its quads lie in groups (a sleeve, a level of detail) a draw shows or hides.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct SkinnedMesh {
    /// How many bones a draw gives.
    pub bones: u32,
    /// Every group's vertices.
    pub vertices: Vec<SkinnedVertex>,
    /// Each group's quads, corners in order round the quad.
    pub groups: Vec<Vec<[SkinnedCorner; 4]>>,
}

impl SkinnedMesh {
    /// A mesh of `bones` bones.
    pub const fn new(
        bones: u32,
        vertices: Vec<SkinnedVertex>,
        groups: Vec<Vec<[SkinnedCorner; 4]>>,
    ) -> Self {
        Self {
            bones,
            vertices,
            groups,
        }
    }
}

/// How a bone moves this frame what lies on it at rest: turned about the mesh's origin by the unit
/// quaternion `rotation` (`[x, y, z, w]`), then moved by `translation`, in blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct BoneTransform {
    /// The turn, `[x, y, z, w]`.
    pub rotation: [f32; 4],
    /// The move after the turn, in blocks.
    pub translation: [f32; 3],
}

impl BoneTransform {
    /// A bone at rest.
    pub const REST: Self = Self::new([0.0, 0.0, 0.0, 1.0], [0.0; 3]);

    /// Turned by `rotation`, then moved by `translation`.
    pub const fn new(rotation: [f32; 4], translation: [f32; 3]) -> Self {
        Self {
            rotation,
            translation,
        }
    }
}

/// A kept mesh: its handle, and how many bones and groups it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct KeptSkinnedMesh {
    /// The handle; never 0, and never given to another mesh in the same game session.
    pub handle: u32,
    /// How many bones a draw gives.
    pub bones: u32,
    /// How many groups it has.
    pub groups: u32,
}

impl KeptSkinnedMesh {
    /// A handle `handle` to a mesh of `bones` bones and `groups` groups.
    pub const fn new(handle: u32, bones: u32, groups: u32) -> Self {
        Self {
            handle,
            bones,
            groups,
        }
    }
}

/// How one `skinned_mesh` draw looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct SkinnedMeshLook {
    /// The groups drawn: bit `n` shows group `n`.
    pub groups: u64,
    /// `0xRRGGBB`, multiplied into the texture.
    pub tint: u32,
    /// Shows the red of a hurt or dying entity (`LivingRenderState::has_red_overlay`).
    pub hurt: bool,
}

impl SkinnedMeshLook {
    /// The groups of `groups`' bits, untinted.
    pub const fn new(groups: u64) -> Self {
        Self {
            groups,
            tint: 0xFF_FFFF,
            hurt: false,
        }
    }
    /// The same with `tint` (`0xRRGGBB`).
    pub const fn tinted(mut self, tint: u32) -> Self {
        self.tint = tint;
        self
    }
    /// The same, red when `hurt`.
    pub const fn hurt(mut self, hurt: bool) -> Self {
        self.hurt = hurt;
        self
    }
}

/// Why a skinned-mesh call changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum SkinnedMeshError {
    /// The id is not in a namespace owned by the calling mod, is `minecraft:`, names another
    /// mod's mesh, or no mod is calling.
    NotOwned,
    /// No bone, or more than [`SKINNED_MESH_MAX_BONES`].
    TooManyBones,
    /// More than [`SKINNED_MESH_MAX_VERTICES`] vertices.
    TooManyVertices,
    /// More than [`SKINNED_MESH_MAX_QUADS`] quads.
    TooManyQuads,
    /// More than [`SKINNED_MESH_MAX_GROUPS`] groups.
    TooManyGroups,
    /// A position, weight, texture coordinate or normal is not finite.
    NotFinite,
    /// A vertex names a bone the mesh lacks, or its weights are negative or not 1 together.
    BadWeights,
    /// A corner names a vertex the mesh lacks.
    BadVertex,
    /// The mod would keep more than [`SKINNED_MESH_MOD_MESHES`] meshes or
    /// [`SKINNED_MESH_MOD_QUADS`] quads: free some first.
    OverBudget,
    /// `free_skinned_mesh` of an id that names no kept mesh.
    Unknown,
    /// Nothing draws here: a server, or a game without a client.
    Unavailable,
}

impl std::fmt::Display for SkinnedMeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotOwned => "the id is not in the calling mod's namespace",
            Self::TooManyBones => "the mesh has no bone or more than SKINNED_MESH_MAX_BONES",
            Self::TooManyVertices => "the mesh has more than SKINNED_MESH_MAX_VERTICES vertices",
            Self::TooManyQuads => "the mesh has more than SKINNED_MESH_MAX_QUADS quads",
            Self::TooManyGroups => "the mesh has more than SKINNED_MESH_MAX_GROUPS groups",
            Self::NotFinite => "a number of the mesh is not finite",
            Self::BadWeights => "a vertex's bones or weights are not valid",
            Self::BadVertex => "a corner names a vertex the mesh lacks",
            Self::OverBudget => "the calling mod's kept meshes would pass its budget",
            Self::Unknown => "no kept mesh has this id",
            Self::Unavailable => "no client keeps meshes here",
        })
    }
}

impl std::error::Error for SkinnedMeshError {}

impl crate::NoBackend for SkinnedMeshError {
    fn no_backend() -> Self {
        Self::Unavailable
    }
}

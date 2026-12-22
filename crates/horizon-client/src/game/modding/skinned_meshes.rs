//! The skinned meshes the game keeps for client mods (`DrawClientHost::keep_skinned_mesh` and
//! `free_skinned_mesh`), and how their vertices follow the bones. Pure: no texture and no GPU
//! data (`native_skinned_meshes` draws them). Owned and budgeted as `kept_models` are.
//!
//! Added by the LOST HORIZON fork.
use glam::{Quat, Vec3};
use mod_api::{
    BoneTransform, Identifier, KeptSkinnedMesh, SKINNED_MESH_MAX_BONES, SKINNED_MESH_MAX_GROUPS,
    SKINNED_MESH_MAX_QUADS, SKINNED_MESH_MAX_VERTICES, SKINNED_MESH_MOD_MESHES,
    SKINNED_MESH_MOD_QUADS, SkinnedCorner, SkinnedMesh, SkinnedMeshError,
};
use std::collections::HashMap;

/// How far from 1 the weights of a vertex may add up to.
const WEIGHT_SLACK: f32 = 0.001;

/// Bones and weights shared by many vertices, so each blend is worked out once a draw.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blend {
    bones: [u8; 4],
    weights: [f32; 4],
}

/// A mesh checked by [`Skin::new`]: every index in it is in range.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Skin {
    pub(crate) bones: usize,
    blends: Vec<Blend>,
    /// Each vertex's place at rest and its blend.
    vertices: Vec<(Vec3, u32)>,
    /// Each group's quads.
    pub(crate) groups: Vec<Vec<[SkinnedCorner; 4]>>,
    /// The vertices each group's quads use, once each.
    used: Vec<Vec<u32>>,
}

/// A turn then a move, as a unit dual quaternion: `dual` is twice the dual part, so the factor of
/// two cancels when the move is read back.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rigid {
    turn: Quat,
    shift: Vec3,
    dual: Quat,
}

impl Rigid {
    /// None for a number that is not finite or a turn too short to be one.
    pub(crate) fn new(bone: &BoneTransform) -> Option<Self> {
        let turn = Quat::from_array(bone.rotation);
        let shift = Vec3::from_array(bone.translation);
        let length = turn.length_squared();
        if !shift.is_finite() || !length.is_finite() || length < 1.0e-6 {
            return None;
        }
        Some(Self::of(turn.normalize(), shift))
    }

    fn of(turn: Quat, shift: Vec3) -> Self {
        let dual = Quat::from_xyzw(shift.x, shift.y, shift.z, 0.0) * turn;
        Self { turn, shift, dual }
    }

    fn point(&self, at: Vec3) -> Vec3 {
        self.turn * at + self.shift
    }

    /// The bones of `blend` mixed (dual quaternion linear blending), each turn taken the short way
    /// round from the first.
    fn blend(bones: &[Self], blend: &Blend) -> Self {
        let first = bones[blend.bones[0] as usize];
        if blend.weights[0] >= 1.0 {
            return first;
        }
        let (mut turn, mut dual) = (glam::Vec4::ZERO, glam::Vec4::ZERO);
        for (bone, weight) in blend.bones.into_iter().zip(blend.weights) {
            if weight == 0.0 {
                continue;
            }
            let bone = &bones[bone as usize];
            let weight = if first.turn.dot(bone.turn) < 0.0 {
                -weight
            } else {
                weight
            };
            turn += glam::Vec4::from(bone.turn) * weight;
            dual += glam::Vec4::from(bone.dual) * weight;
        }
        let length = turn.length();
        if length < 1.0e-6 {
            return first;
        }
        let turn = Quat::from_vec4(turn / length);
        let shift = Quat::from_vec4(dual / length) * turn.conjugate();
        Self {
            turn,
            shift: Vec3::new(shift.x, shift.y, shift.z),
            dual: Quat::from_vec4(dual / length),
        }
    }
}

/// A mesh's vertices where this draw's bones put them.
pub(crate) struct Posed {
    points: Vec<Vec3>,
    turns: Vec<Quat>,
}

impl Skin {
    pub(crate) fn new(mesh: &SkinnedMesh) -> Result<Self, SkinnedMeshError> {
        use SkinnedMeshError as E;
        if mesh.bones == 0 || mesh.bones > SKINNED_MESH_MAX_BONES {
            return Err(E::TooManyBones);
        }
        if mesh.vertices.len() > SKINNED_MESH_MAX_VERTICES as usize {
            return Err(E::TooManyVertices);
        }
        if mesh.groups.len() > SKINNED_MESH_MAX_GROUPS as usize {
            return Err(E::TooManyGroups);
        }
        if mesh.groups.iter().map(Vec::len).sum::<usize>() > SKINNED_MESH_MAX_QUADS as usize {
            return Err(E::TooManyQuads);
        }
        let mut blends = Vec::new();
        let mut known = HashMap::new();
        let mut vertices = Vec::with_capacity(mesh.vertices.len());
        for vertex in &mesh.vertices {
            if !vertex.pos.iter().chain(&vertex.weights).all(|n| n.is_finite()) {
                return Err(E::NotFinite);
            }
            let blend = sorted(vertex.bones, vertex.weights);
            let total: f32 = blend.weights.iter().sum();
            let valid = blend
                .bones
                .iter()
                .zip(blend.weights)
                .all(|(&bone, weight)| weight == 0.0 || (weight > 0.0 && u32::from(bone) < mesh.bones));
            if !valid || (total - 1.0).abs() > WEIGHT_SLACK {
                return Err(E::BadWeights);
            }
            let key = (blend.bones, blend.weights.map(f32::to_bits));
            let index = *known.entry(key).or_insert_with(|| {
                blends.push(blend);
                blends.len() as u32 - 1
            });
            vertices.push((Vec3::from_array(vertex.pos), index));
        }
        let mut used = Vec::with_capacity(mesh.groups.len());
        for group in &mesh.groups {
            let mut seen = Vec::with_capacity(group.len());
            for corner in group.iter().flatten() {
                if corner.vertex as usize >= vertices.len() {
                    return Err(E::BadVertex);
                }
                if !corner.uv.iter().chain(&corner.normal).all(|n| n.is_finite()) {
                    return Err(E::NotFinite);
                }
                seen.push(corner.vertex);
            }
            seen.sort_unstable();
            seen.dedup();
            used.push(seen);
        }
        Ok(Self {
            bones: mesh.bones as usize,
            blends,
            vertices,
            groups: mesh.groups.clone(),
            used,
        })
    }

    pub(crate) fn quads(&self) -> usize {
        self.groups.iter().map(Vec::len).sum()
    }

    /// The groups `mask` shows.
    pub(crate) fn shown(&self, mask: u64) -> impl Iterator<Item = &Vec<[SkinnedCorner; 4]>> {
        (0..).zip(&self.groups).filter(move |(i, _)| mask >> i & 1 == 1).map(|(_, group)| group)
    }

    /// The vertices of the groups `mask` shows, moved by `bones`: None for a wrong number of
    /// bones or one that is not a turn and a move.
    pub(crate) fn pose(&self, bones: &[BoneTransform], mask: u64) -> Option<Posed> {
        if bones.len() != self.bones {
            return None;
        }
        let bones = bones.iter().map(Rigid::new).collect::<Option<Vec<_>>>()?;
        let blends: Vec<_> = self.blends.iter().map(|blend| Rigid::blend(&bones, blend)).collect();
        let mut posed = Posed {
            points: vec![Vec3::ZERO; self.vertices.len()],
            turns: vec![Quat::IDENTITY; self.vertices.len()],
        };
        for (_, used) in (0..).zip(&self.used).filter(|(i, _): &(u32, _)| mask >> i & 1 == 1) {
            for &index in used {
                let (at, blend) = self.vertices[index as usize];
                let blend = &blends[blend as usize];
                posed.points[index as usize] = blend.point(at);
                posed.turns[index as usize] = blend.turn;
            }
        }
        Some(posed)
    }
}

impl Posed {
    /// Where `corner` is and the way it faces.
    pub(crate) fn corner(&self, corner: &SkinnedCorner) -> (Vec3, Vec3) {
        let index = corner.vertex as usize;
        (
            self.points[index],
            self.turns[index] * Vec3::from_array(corner.normal),
        )
    }
}

/// The heaviest bone first, unused ones as bone 0, so equal blends compare equal.
fn sorted(bones: [u8; 4], weights: [f32; 4]) -> Blend {
    let mut pairs: [(u8, f32); 4] = std::array::from_fn(|i| {
        if weights[i] == 0.0 {
            (0, 0.0)
        } else {
            (bones[i], weights[i])
        }
    });
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Blend {
        bones: pairs.map(|p| p.0),
        weights: pairs.map(|p| p.1),
    }
}

struct Entry {
    owner: Box<str>,
    skin: Skin,
}

/// Every client mod's kept skinned meshes, by handle.
#[derive(Default)]
pub(crate) struct SkinnedMeshes {
    by_handle: HashMap<u32, Entry>,
    /// Handles by id, `namespace:path`.
    by_id: HashMap<String, u32>,
    /// The last handle given; handles start at 1 and are never given again.
    last: u32,
}

impl SkinnedMeshes {
    /// Mod `owner` (none outside a mod's call) keeps `mesh` under `id`: the same handle as before
    /// for an id it kept already.
    pub(crate) fn keep(
        &mut self,
        owner: Option<&str>,
        id: &Identifier,
        mesh: &SkinnedMesh,
    ) -> Result<KeptSkinnedMesh, SkinnedMeshError> {
        let owner = owned(owner, id)?;
        let key = id.to_string();
        let old = self.by_id.get(&key).copied();
        if old.is_some_and(|handle| self.by_handle[&handle].owner.as_ref() != owner) {
            return Err(SkinnedMeshError::NotOwned);
        }
        let skin = Skin::new(mesh)?;
        let (meshes, quads) = self
            .by_handle
            .iter()
            .filter(|(handle, entry)| entry.owner.as_ref() == owner && Some(**handle) != old)
            .fold((0, 0), |(n, quads), (_, entry)| (n + 1, quads + entry.skin.quads()));
        if meshes + 1 > SKINNED_MESH_MOD_MESHES as usize
            || quads + skin.quads() > SKINNED_MESH_MOD_QUADS as usize
        {
            return Err(SkinnedMeshError::OverBudget);
        }
        let handle = match old {
            Some(handle) => handle,
            None => {
                self.last = self.last.checked_add(1).ok_or(SkinnedMeshError::OverBudget)?;
                self.last
            }
        };
        let kept = KeptSkinnedMesh::new(handle, skin.bones as u32, skin.groups.len() as u32);
        self.by_id.insert(key, handle);
        self.by_handle.insert(handle, Entry { owner: owner.into(), skin });
        Ok(kept)
    }

    /// Mod `owner` frees its mesh `id`.
    pub(crate) fn free(
        &mut self,
        owner: Option<&str>,
        id: &Identifier,
    ) -> Result<(), SkinnedMeshError> {
        let owner = owned(owner, id)?;
        let key = id.to_string();
        let handle = *self.by_id.get(&key).ok_or(SkinnedMeshError::Unknown)?;
        if self.by_handle[&handle].owner.as_ref() != owner {
            return Err(SkinnedMeshError::NotOwned);
        }
        self.by_id.remove(&key);
        self.by_handle.remove(&handle);
        Ok(())
    }

    /// The mesh of `handle`, if it is kept.
    pub(crate) fn skin(&self, handle: u32) -> Option<&Skin> {
        self.by_handle.get(&handle).map(|entry| &entry.skin)
    }
}

fn owned<'a>(owner: Option<&'a str>, id: &Identifier) -> Result<&'a str, SkinnedMeshError> {
    owner
        .filter(|owner| {
            id.namespace() != "minecraft"
                && mod_api::__private::owns_namespace(owner, id.namespace())
        })
        .ok_or(SkinnedMeshError::NotOwned)
}

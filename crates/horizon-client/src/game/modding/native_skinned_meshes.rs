//! `DrawClientHost::keep_skinned_mesh` and `free_skinned_mesh`, and
//! `BlockEntityDrawContext::skinned_mesh`: a client mod's skinned mesh (`skinned_meshes`), kept for
//! the mod whose hook is running and drawn by its handle with this frame's bones.
//!
//! Added by the LOST HORIZON fork.
use super::Game;
use super::native_block_entity_draw::BlockEntityDraw;
use mod_api::{
    AtlasRegion, BoneTransform, Identifier, KeptSkinnedMesh, SkinnedMesh, SkinnedMeshError,
    SkinnedMeshLook,
};

impl Game<'_> {
    /// The calling mod keeps `mesh` under `id`: the handle that draws it.
    pub(in crate::game) fn keep_skinned_mesh(
        &mut self,
        id: &Identifier,
        mesh: &SkinnedMesh,
    ) -> Result<KeptSkinnedMesh, SkinnedMeshError> {
        let owner = mod_api::content::crash::current_native_mod();
        self.skinned_meshes.keep(owner, id, mesh)
    }
    /// The calling mod frees its kept mesh `id`.
    pub(in crate::game) fn free_skinned_mesh(
        &mut self,
        id: &Identifier,
    ) -> Result<(), SkinnedMeshError> {
        let owner = mod_api::content::crash::current_native_mod();
        self.skinned_meshes.free(owner, id)
    }
    /// Draws `mesh` under `draw`'s pose with `bones`. False, with nothing drawn, for an unknown
    /// handle, a wrong number of bones, or a number that is not finite.
    pub(super) fn native_draw_skinned_mesh(
        &self,
        draw: &mut BlockEntityDraw,
        mesh: KeptSkinnedMesh,
        bones: &[BoneTransform],
        texture: AtlasRegion,
        look: SkinnedMeshLook,
    ) -> bool {
        let Some(skin) = self.skinned_meshes.skin(mesh.handle) else {
            return false;
        };
        if !texture.uv.iter().all(|n| n.is_finite()) {
            return false;
        }
        let Some(posed) = skin.pose(bones, look.groups) else {
            return false;
        };
        let start = draw.vertices_mut().len();
        for quad in skin.shown(look.groups).flatten() {
            let corners = quad.each_ref().map(|c| posed.corner(c));
            draw.smooth_quad(corners, quad.map(|c| c.uv), texture.uv, look.tint, look.hurt);
        }
        draw.glint_from(start);
        true
    }
}

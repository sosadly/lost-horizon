//! `DrawClientHost::keep_skinned_mesh` and `free_skinned_mesh`, and
//! `BlockEntityDrawContext::skinned_mesh`, from a wasm mod: the mesh crosses once, then each draw's
//! bones and look, and each refusal comes back by name.
//!
//! Added by the LOST HORIZON fork.
use super::*;
use mod_api::prelude::*;
use mod_api::{
    AtlasRegion, BlockEntityDrawContext, BoneTransform, Identifier, KeptSkinnedMesh, SkinnedCorner,
    SkinnedMesh, SkinnedMeshError, SkinnedMeshLook, SkinnedVertex,
};
use std::cell::RefCell;

/// A client that keeps meshes under handle 7, and frees nothing.
#[derive(Default)]
struct Client {
    kept: RefCell<Vec<(Identifier, SkinnedMesh)>>,
}
impl mod_api::Host for Client {}
mod_api::impl_host_areas!(Client);
impl mod_api::ClientHost for Client {}
mod_api::impl_client_host_areas!(Client, except(draw));
impl DrawClientHost for Client {
    fn keep_skinned_mesh(
        &mut self,
        id: &Identifier,
        mesh: &SkinnedMesh,
    ) -> Result<KeptSkinnedMesh, SkinnedMeshError> {
        if id.namespace() != "wire_test" {
            return Err(SkinnedMeshError::NotOwned);
        }
        self.kept.borrow_mut().push((id.clone(), mesh.clone()));
        Ok(KeptSkinnedMesh::new(7, mesh.bones, mesh.groups.len() as u32))
    }
    fn free_skinned_mesh(&mut self, _: &Identifier) -> Result<(), SkinnedMeshError> {
        Err(SkinnedMeshError::Unknown)
    }
}

/// A draw that keeps each call and draws only handle 7.
#[derive(Default)]
struct Draw(Vec<(KeptSkinnedMesh, Vec<BoneTransform>, AtlasRegion, SkinnedMeshLook)>);
impl BlockEntityDrawContext for Draw {
    fn skinned_mesh(
        &mut self,
        mesh: KeptSkinnedMesh,
        bones: &[BoneTransform],
        texture: AtlasRegion,
        look: SkinnedMeshLook,
    ) -> bool {
        self.0.push((mesh, bones.to_vec(), texture, look));
        mesh.handle == 7
    }
}

#[test]
fn a_wasm_mods_skinned_mesh_crosses_once_and_draws_by_handle_with_its_bones() {
    mod_api::__private::initialize().unwrap();
    let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
    let mut client = Client::default();
    let mut draw = Draw::default();
    let mut frame = boundary::Frame::default();
    frame.set_client_host_mut(&mut client);
    frame.set_block_entity_draw_context_mut(&mut draw);
    let mut cx = boundary::Cx::default();
    cx.frames.push(frame);
    let cx = RefCell::new(cx);
    guest::set_transport(Some(Rc::new(move |id, bytes| {
        let mut out = Writer::new();
        // SAFETY: client, draw and their frame remain live for this synchronous transport.
        unsafe { boundary::serve(id, &mut *cx.borrow_mut(), bytes, &mut out) }.unwrap();
        out.into_bytes()
    })));
    let corner = |vertex, u, v| SkinnedCorner::new(vertex, [u, v], [0.0, 0.0, -1.0]);
    let mesh = SkinnedMesh::new(
        2,
        vec![
            SkinnedVertex::new([0.0, 0.0, 0.0], [0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
            SkinnedVertex::new([1.0, 0.0, 0.0], [0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
            SkinnedVertex::new([1.0, 1.0, 0.0], [0, 1, 0, 0], [0.25, 0.75, 0.0, 0.0]),
            SkinnedVertex::new([0.0, 1.0, 0.0], [1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]),
        ],
        vec![
            vec![[
                corner(0, 0.0, 0.0),
                corner(1, 1.0, 0.0),
                corner(2, 1.0, 1.0),
                corner(3, 0.0, 1.0),
            ]],
            vec![],
        ],
    );
    let id = Identifier::parse("wire_test:body").unwrap();
    let kept = guest::Guest.keep_skinned_mesh(&id, &mesh).unwrap();
    assert_eq!(kept, KeptSkinnedMesh::new(7, 2, 2));
    assert_eq!(
        guest::Guest.keep_skinned_mesh(&Identifier::parse("other:body").unwrap(), &mesh),
        Err(SkinnedMeshError::NotOwned)
    );
    assert_eq!(
        guest::Guest.free_skinned_mesh(&id),
        Err(SkinnedMeshError::Unknown)
    );
    let bones = [
        BoneTransform::REST,
        BoneTransform::new([0.0, 0.6, 0.0, 0.8], [1.0, -2.0, 0.5]),
    ];
    let texture = AtlasRegion::new([0.25, 0.5, 0.375, 0.75], [64, 64]);
    let look = SkinnedMeshLook::new(1 << 63 | 1).tinted(0xFF8080).hurt(true);
    let mut draws = |mesh| {
        BlockEntityDrawContext::skinned_mesh(&mut guest::Guest, mesh, &bones, texture, look)
    };
    let other = KeptSkinnedMesh::new(8, 2, 2);
    assert!(draws(kept));
    assert!(!draws(other));
    guest::set_transport(None);
    assert_eq!(*client.kept.borrow(), [(id, mesh)]);
    assert_eq!(
        draw.0,
        [kept, other].map(|mesh| (mesh, bones.to_vec(), texture, look))
    );
}

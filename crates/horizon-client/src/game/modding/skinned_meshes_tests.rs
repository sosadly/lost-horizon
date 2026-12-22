//! The kept skinned meshes (`skinned_meshes`): handles, owners, limits, and how vertices follow
//! their bones.
//!
//! Added by the LOST HORIZON fork.
use super::skinned_meshes::{Skin, SkinnedMeshes};
use glam::{Quat, Vec3};
use mod_api::{
    BoneTransform, Identifier, SKINNED_MESH_MAX_BONES, SKINNED_MESH_MAX_GROUPS,
    SKINNED_MESH_MAX_QUADS, SKINNED_MESH_MOD_MESHES, SkinnedCorner, SkinnedMesh, SkinnedMeshError,
    SkinnedVertex,
};
use std::f32::consts::FRAC_PI_2;

fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

fn corner(vertex: u32) -> SkinnedCorner {
    SkinnedCorner::new(vertex, [0.25, 0.75], [0.0, 0.0, -1.0])
}

/// A strip of two bones: vertices 0 and 1 on the first, 2 on both, 3 on the second.
fn strip() -> SkinnedMesh {
    let vertex = |y: f32, b: f32| SkinnedVertex::new([1.0, y, 0.0], [0, 1, 0, 0], [1.0 - b, b, 0.0, 0.0]);
    let quad = [corner(0), corner(1), corner(2), corner(3)];
    SkinnedMesh::new(
        2,
        vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(2.0, 0.5), vertex(3.0, 1.0)],
        vec![vec![quad], vec![[corner(0); 4], [corner(1); 4]]],
    )
}

fn turned(turn: Quat, shift: Vec3) -> BoneTransform {
    BoneTransform::new(turn.to_array(), shift.to_array())
}

fn at(skin: &Skin, bones: &[BoneTransform], vertex: u32) -> Vec3 {
    skin.pose(bones, u64::MAX).unwrap().corner(&corner(vertex)).0
}

fn close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1.0e-5, "{a} != {b}");
}

#[test]
fn at_rest_nothing_moves() {
    let mesh = strip();
    let skin = Skin::new(&mesh).unwrap();
    let posed = skin.pose(&[BoneTransform::REST; 2], u64::MAX).unwrap();
    for (i, vertex) in (0..).zip(&mesh.vertices) {
        let (place, normal) = posed.corner(&corner(i));
        close(place, Vec3::from_array(vertex.pos));
        close(normal, Vec3::NEG_Z);
    }
}

#[test]
fn a_vertex_of_one_bone_follows_it_and_its_normal_turns_with_it() {
    let skin = Skin::new(&strip()).unwrap();
    let shift = Vec3::new(0.5, -2.0, 4.0);
    let bones = [BoneTransform::REST, turned(Quat::from_rotation_y(FRAC_PI_2), shift)];
    let posed = skin.pose(&bones, u64::MAX).unwrap();
    close(posed.corner(&corner(0)).0, Vec3::new(1.0, 0.0, 0.0));
    let (place, normal) = posed.corner(&corner(3));
    close(place, Vec3::new(0.0, 3.0, -1.0) + shift);
    close(normal, Vec3::NEG_X);
}

/// Half way between two bones twisted apart, a vertex keeps its distance from the axis: a plain
/// blend of positions would pull it in (the "candy wrapper").
#[test]
fn a_twisted_joint_keeps_its_thickness() {
    let skin = Skin::new(&strip()).unwrap();
    for degrees in [30.0_f32, 90.0, 150.0] {
        let twist = Quat::from_rotation_y(degrees.to_radians());
        let place = at(&skin, &[BoneTransform::REST, turned(twist, Vec3::ZERO)], 2);
        assert!((place.y - 2.0).abs() < 1.0e-5, "{place}");
        assert!((Vec3::new(place.x, 0.0, place.z).length() - 1.0).abs() < 1.0e-5, "{place}");
    }
}

#[test]
fn a_turn_and_its_opposite_quaternion_are_the_same_bone() {
    let skin = Skin::new(&strip()).unwrap();
    let turn = Quat::from_rotation_x(0.8);
    let shift = Vec3::new(0.1, 0.2, 0.3);
    let first = turned(Quat::from_rotation_x(0.3), Vec3::ZERO);
    let plain = at(&skin, &[first, turned(turn, shift)], 2);
    close(at(&skin, &[first, turned(-turn, shift)], 2), plain);
}

#[test]
fn a_draw_shows_only_its_groups() {
    let skin = Skin::new(&strip()).unwrap();
    let count = |mask| skin.shown(mask).map(Vec::len).sum::<usize>();
    assert_eq!([count(0), count(1), count(2), count(3), count(u64::MAX)], [0, 1, 2, 3, 3]);
}

#[test]
fn a_wrong_number_of_bones_or_a_bad_one_refuses_the_draw() {
    let skin = Skin::new(&strip()).unwrap();
    let rest = BoneTransform::REST;
    assert!(skin.pose(&[rest], u64::MAX).is_none());
    assert!(skin.pose(&[rest; 3], u64::MAX).is_none());
    let nan = BoneTransform::new([0.0, 0.0, 0.0, 1.0], [f32::NAN, 0.0, 0.0]);
    assert!(skin.pose(&[rest, nan], u64::MAX).is_none());
    let no_turn = BoneTransform::new([0.0; 4], [0.0; 3]);
    assert!(skin.pose(&[rest, no_turn], u64::MAX).is_none());
}

#[test]
fn a_mesh_that_is_not_whole_is_refused_by_name() {
    use SkinnedMeshError as E;
    let refused = |change: &dyn Fn(&mut SkinnedMesh)| {
        let mut mesh = strip();
        change(&mut mesh);
        Skin::new(&mesh).unwrap_err()
    };
    assert_eq!(refused(&|m| m.bones = 0), E::TooManyBones);
    assert_eq!(refused(&|m| m.bones = SKINNED_MESH_MAX_BONES + 1), E::TooManyBones);
    assert_eq!(refused(&|m| m.bones = 1), E::BadWeights);
    assert_eq!(refused(&|m| m.vertices[1].weights = [0.5, 0.0, 0.0, 0.0]), E::BadWeights);
    assert_eq!(refused(&|m| m.vertices[1].weights = [1.5, -0.5, 0.0, 0.0]), E::BadWeights);
    assert_eq!(refused(&|m| m.vertices[1].pos[2] = f32::INFINITY), E::NotFinite);
    assert_eq!(refused(&|m| m.groups[1][0][2].normal[0] = f32::NAN), E::NotFinite);
    assert_eq!(refused(&|m| m.groups[0][0][3].vertex = 4), E::BadVertex);
    assert_eq!(
        refused(&|m| m.groups = vec![Vec::new(); SKINNED_MESH_MAX_GROUPS as usize + 1]),
        E::TooManyGroups
    );
    assert_eq!(
        refused(&|m| m.groups[0] = vec![[corner(0); 4]; SKINNED_MESH_MAX_QUADS as usize]),
        E::TooManyQuads
    );
}

#[test]
fn an_id_keeps_its_handle_and_a_freed_one_never_comes_back() {
    let mut store = SkinnedMeshes::default();
    let first = store.keep(Some("a"), &id("a:body"), &strip()).unwrap();
    assert_eq!((first.bones, first.groups), (2, 2));
    let mut smaller = strip();
    smaller.groups.pop();
    let again = store.keep(Some("a"), &id("a:body"), &smaller).unwrap();
    assert_eq!((again.handle, again.groups), (first.handle, 1));
    assert_eq!(store.skin(first.handle), Some(&Skin::new(&smaller).unwrap()));
    store.free(Some("a"), &id("a:body")).unwrap();
    assert!(store.skin(first.handle).is_none());
    assert_eq!(store.free(Some("a"), &id("a:body")), Err(SkinnedMeshError::Unknown));
    let next = store.keep(Some("a"), &id("a:body"), &strip()).unwrap();
    assert_ne!(next.handle, first.handle);
}

#[test]
fn a_mod_keeps_and_frees_only_its_own_and_within_its_budget() {
    let mut store = SkinnedMeshes::default();
    for (owner, name) in [(Some("a"), "b:body"), (Some("a"), "minecraft:body"), (None, "a:body")] {
        assert_eq!(store.keep(owner, &id(name), &strip()), Err(SkinnedMeshError::NotOwned));
    }
    let kept = store.keep(Some("a"), &id("a:m0"), &strip()).unwrap();
    assert_eq!(store.free(Some("b"), &id("a:m0")), Err(SkinnedMeshError::NotOwned));
    for n in 1..SKINNED_MESH_MOD_MESHES {
        store.keep(Some("a"), &id(&format!("a:m{n}")), &strip()).unwrap();
    }
    assert_eq!(
        store.keep(Some("a"), &id("a:more"), &strip()),
        Err(SkinnedMeshError::OverBudget)
    );
    // Replacing one it has, and another mod's first, still fit.
    assert_eq!(store.keep(Some("a"), &id("a:m0"), &strip()), Ok(kept));
    assert!(store.keep(Some("b"), &id("b:m0"), &strip()).is_ok());
}

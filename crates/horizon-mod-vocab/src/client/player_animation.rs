//! What a player does this tick, as the client's own player model is posed by it
//! (`ClientRenderHost::player_animation`), and the armour it wears as that model shows it
//! (`player_armor`): for a client mod that animates and draws the player itself.
//!
//! Added by the LOST HORIZON fork.

/// A player or mannequin this client shows, as its last tick left it: the same for this window's
/// player and for others, whose equipment and item use the handles do not read on a client.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PlayerAnimation {
    /// `yBodyRot`: the way its body faces, in degrees (0 is south, 90 west).
    pub body_yaw: f32,
    /// `yHeadRot`: the way its head faces, in degrees.
    pub head_yaw: f32,
    /// `swimAmount`: how far it lies in the swimming pose, 0 to 1.
    pub swim_amount: f32,
    /// `isVisuallySwimming`: swims, or crawls out of water.
    pub swimming: bool,
    /// Glides on an elytra.
    pub gliding: bool,
    /// `onClimbable`: on a ladder, a vine or the like.
    pub climbing: bool,
    /// `getAttackAnim`: how far the running swing is, 0 to 1; 0 without one.
    pub swing: f32,
    /// The arm the swing moves: whether it is the right one.
    pub swing_right: bool,
    /// Ticks the item in use has been used, 0 when none is.
    pub using_ticks: i32,
    /// The item in use is the off hand's.
    pub using_off_hand: bool,
    /// How the item in use is used (`ItemStack.getUseAnimation`).
    pub use_animation: crate::UseAnimation,
    /// Holds a loaded crossbow.
    pub charged: bool,
    /// Spins with a riptide trident (`isAutoSpinAttack`).
    pub spinning: bool,
    /// In spectator mode: only its head shows.
    pub spectator: bool,
    /// The skin layers it hides, `PlayerModelPart`'s bits: 0 the cape, 1 the jacket, 2 the left
    /// and 3 the right sleeve, 4 the left and 5 the right trouser leg, 6 the hat.
    pub hidden_layers: u8,
    /// The item in its main hand, by id.
    pub main_hand: Option<crate::Identifier>,
    /// The item in its off hand, by id.
    pub off_hand: Option<crate::Identifier>,
}

/// One texture of the armour a player wears, as `HumanoidArmorLayer` draws it: a layer of the
/// piece's equipment asset, its trim, or an emissive overlay. Drawn in order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct PlayerArmorLayer {
    /// The slot it is worn in: leggings take the inner armour model, the others the outer.
    pub slot: crate::ArmorLayerSlot,
    /// Its 64x32 texture in the atlas entity quads sample. Plain data for this frame.
    pub texture: crate::AtlasRegion,
    /// `0xRRGGBB`, multiplied into the texture: a dye.
    pub tint: u32,
    /// Shows the enchanted armour glint.
    pub glint: bool,
    /// Drawn full bright.
    pub emissive: bool,
}

impl PlayerArmorLayer {
    /// A layer of `slot` drawn from `texture`, with no dye, glint or glow.
    pub const fn new(slot: crate::ArmorLayerSlot, texture: crate::AtlasRegion) -> Self {
        Self {
            slot,
            texture,
            tint: 0xFF_FFFF,
            glint: false,
            emissive: false,
        }
    }
}

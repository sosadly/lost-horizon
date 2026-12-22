//! `player_animation`, `player_armor` and `player_held`: what a player does this tick, what it
//! wears and what it holds, read from the model this client poses.
//!
//! Added by the LOST HORIZON fork.
use super::Game;
use horizon_client::mobs::Part;
use mod_api::{ArmorLayerSlot, AtlasRegion, EntityRef, Hand, PlayerAnimation, PlayerArmorLayer};
use std::collections::HashMap;

impl Game<'_> {
    /// For a client mod: the player or mannequin `entity` as its model's last tick left it. None
    /// for any other entity, one this client does not show, and a stale handle.
    pub(in crate::game) fn player_animation(&self, entity: EntityRef) -> Option<PlayerAnimation> {
        use super::commands::Target;
        let (mob, climbing) = match self.native_client_entity_target(entity)? {
            Target::Player => (self.player_model.as_ref()?, self.player_on_climbable()),
            Target::Mob(id) => {
                let mob = self
                    .mobs
                    .iter()
                    .find(|m| m.id == id && !m.removed && m.skin.is_some())?;
                (mob, self.native_mob_is_climbing(mob))
            }
            _ => return None,
        };
        let mut animation = horizon_client::mobs::player_animation::of(mob);
        animation.climbing = climbing;
        Some(animation)
    }
    /// For a client mod: the armour textures of the player or mannequin `entity`, in the order the
    /// vanilla model draws them. None as `player_animation`.
    pub(in crate::game) fn player_armor(&self, entity: EntityRef) -> Option<Vec<PlayerArmorLayer>> {
        use super::commands::Target;
        let worn = match self.native_client_entity_target(entity)? {
            Target::Player => self.player_armor_layers(),
            Target::Mob(id) => self.worn_armor_layers(
                self.mobs
                    .iter()
                    .find(|m| m.id == id && !m.removed && m.skin.is_some())?,
            ),
            _ => return None,
        };
        Some(armor_layers(worn, &self.armor_stand_assets.player))
    }
    /// For a client mod: the stack the player or mannequin `entity` holds in `hand`, as this client
    /// was told it. None for an empty hand, and as `player_animation`.
    pub(in crate::game) fn player_held(
        &self,
        entity: EntityRef,
        hand: Hand,
    ) -> Option<&horizon_client::items::ItemStack> {
        use super::commands::Target;
        match self.native_client_entity_target(entity)? {
            Target::Player => self.local_held_stack(hand),
            Target::Mob(id) => self
                .mobs
                .iter()
                .find(|m| m.id == id && !m.removed && m.skin.is_some())?
                .extra
                .slot_stack(match hand {
                    Hand::Main => horizon_items::equipment::MAINHAND,
                    Hand::Off => horizon_items::equipment::OFFHAND,
                }),
            _ => None,
        }
    }
}

/// The drawn armour layers `worn` (model, atlas rectangle, ABGR colour, overlay, full bright) as a
/// mod reads them. Each names its piece by its model in `models`.
fn armor_layers(
    worn: Vec<(&Part, [f32; 4], u32, u32, bool)>,
    models: &HashMap<&'static str, Part>,
) -> Vec<PlayerArmorLayer> {
    let slots = [
        ("helmet", ArmorLayerSlot::Head),
        ("chestplate", ArmorLayerSlot::Chest),
        ("leggings", ArmorLayerSlot::Legs),
        ("boots", ArmorLayerSlot::Feet),
    ];
    let layer = |(part, uv, color, overlay, glows): (&Part, _, u32, u32, bool)| {
        let (_, slot) = slots.into_iter().find(|(model, _)| {
            models
                .get(model)
                .is_some_and(|model| std::ptr::eq(model, part))
        })?;
        let mut layer = PlayerArmorLayer::new(slot, AtlasRegion::new(uv, [64, 32]));
        let [r, g, b, _] = color.to_le_bytes();
        layer.tint = u32::from_be_bytes([0, r, g, b]);
        layer.glint = overlay == horizon_client::mobs::render::ARMOR_GLINT;
        layer.emissive = glows;
        Some(layer)
    };
    worn.into_iter().filter_map(layer).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worn_layers_tell_their_slot_dye_glint_and_glow() {
        let part = |name: &str| Part {
            name: name.into(),
            pose: Default::default(),
            polygons: Default::default(),
            children: Default::default(),
        };
        let models: HashMap<_, _> = ["helmet", "chestplate", "leggings", "boots", "elytra"]
            .map(|name| (name, part(name)))
            .into();
        let uv = [0.25, 0.5, 0.375, 0.75];
        let glint = horizon_client::mobs::render::ARMOR_GLINT;
        let worn = vec![
            (&models["leggings"], uv, 0xFF33_2211, glint, false),
            (&models["helmet"], uv, 0xFFFF_FFFF, 0, true),
            (&models["elytra"], uv, 0xFFFF_FFFF, 0, false),
        ];
        let told: Vec<_> = armor_layers(worn, &models)
            .into_iter()
            .map(|l| (l.slot, l.texture.uv, l.tint, l.glint, l.emissive))
            .collect();
        assert_eq!(
            told,
            [
                (ArmorLayerSlot::Legs, uv, 0x11_2233, true, false),
                (ArmorLayerSlot::Head, uv, 0xFF_FFFF, false, true),
            ],
            "the wings are no armour piece"
        );
    }
}

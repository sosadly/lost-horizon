//! What a player's model is posed by, told to client mods (`player_animation`).
//!
//! Added by the LOST HORIZON fork.
use super::Mob;
use mod_api::{Identifier, PlayerAnimation};

/// `mob`, a player or a mannequin, as its last tick left it. `climbing` is the caller's to set: it
/// takes the world.
pub fn of(mob: &Mob) -> PlayerAnimation {
    let held = |slot| {
        mob.extra
            .slot_id(slot)
            .and_then(|id| Identifier::parse(id).ok())
    };
    let mut animation = PlayerAnimation::default();
    animation.body_yaw = mob.body_yaw;
    animation.head_yaw = mob.head_yaw;
    animation.swim_amount = mob.extra.swim.amount;
    animation.swimming = mob.extra.swim.visually;
    animation.gliding = mob.extra.fall_flying;
    animation.swing = mob.anim.attack_anim;
    animation.swing_right = mob.extra.swing_right_arm.unwrap_or(!mob.main_arm_left());
    animation.using_ticks = mob.extra.using_item;
    animation.using_off_hand = mob.extra.using_off_hand;
    animation.use_animation = mob.extra.use_animation;
    animation.charged = mob.extra.charged;
    animation.spinning = mob.extra.auto_spin_attack;
    animation.spectator = mob.extra.spectator;
    animation.hidden_layers = mob.extra.hidden_model_parts;
    animation.main_hand = held(horizon_items::equipment::MAINHAND);
    animation.off_hand = held(horizon_items::equipment::OFFHAND);
    animation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_s_state_is_told_as_it_is_posed() {
        let kind = crate::mobs::sensor_scan_tests::kind();
        let mut mob = Mob::new(4, kind, horizon_core::geometry::Vec3::ZERO, 0.0);
        let idle = of(&mob);
        assert_eq!((idle.swing, idle.using_ticks, idle.hidden_layers), (0.0, 0, 0));
        assert!(idle.swing_right && idle.main_hand.is_none());
        mob.anim.attack_anim = 0.5;
        mob.extra.swing_right_arm = Some(false);
        mob.extra.using_item = 7;
        mob.extra.hidden_model_parts = 1 << 6;
        mob.extra.set_slot_id(
            horizon_items::equipment::MAINHAND,
            Some("minecraft:stick".into()),
        );
        let busy = of(&mob);
        assert_eq!((busy.swing, busy.swing_right), (0.5, false));
        assert_eq!((busy.using_ticks, busy.hidden_layers), (7, 64));
        assert_eq!(busy.main_hand.unwrap().to_string(), "minecraft:stick");
    }
}

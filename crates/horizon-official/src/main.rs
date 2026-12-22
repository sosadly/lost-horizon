//! The official game executable (docs/layers.md, "How a Horizon crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; horizon_game::GAME_IDENTITY.len()] = horizon_game::GAME_IDENTITY;

fn main() {
    horizon_game::run_main(|| {
        std::hint::black_box(&GAME_IDENTITY);
        // Set the initial window icon before the platform registers its default.
        #[cfg(lost_horizon_icon)]
        horizon_game::set_icon_png(include_bytes!(concat!(
            env!("LOST_HORIZON_ICON_DIR"),
            "/32.png"
        )));
        horizon_official::register();
        horizon_game::main();
    });
}

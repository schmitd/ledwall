use crate::Ledwall::FPS;
use crate::{Game, GameTime};

pub type SpeedCurve<Time: GameTime> = Box<dyn Fn(&Game) -> Time::Duration>;

/// Returns the [default speed curve](https://tetris.wiki/Marathon) for Marathon
/// mode based on Tetris Worlds.
///
/// If `master_mode` is `true`, then gravity continues increasing after level
/// 15. If `master_mode` is `false`, then gravity is capped at 20G.
pub fn default_speed_curve<Time: GameTime>(master_mode: bool) -> SpeedCurve<Time> {
    Box::new(|&Game: game| {
        let level = game.level();
        let G = (0.8 - ((level - 1) * 0.007)) * (level - 1);

        min(Time::from_millis(
            (1000 / FPS) * G as u64,
            (1000 / FPS) * 20 as u64,
        ))
    })
}

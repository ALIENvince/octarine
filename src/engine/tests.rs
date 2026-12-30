//! Unit tests for the state kept between searches.

use super::*;

#[test]
fn decay_shrinks_every_score_towards_zero() {
    let mut engine = Engine::new();
    engine.quiet_history[0][12][28] = 1024;
    engine.quiet_history[1][63][0] = -1024;
    engine.quiet_history[1][0][63] = 1;
    engine.decay_history();
    let decayed = 1024 * HISTORY_DECAY_NUM / HISTORY_DECAY_DEN;
    assert!((1..1024).contains(&decayed));
    assert_eq!(engine.quiet_history[0][12][28], decayed);
    assert_eq!(engine.quiet_history[1][63][0], -decayed);
    assert_eq!(engine.quiet_history[1][0][63], 0, "small scores disappear");
}

#[test]
fn an_old_score_ends_up_forgotten() {
    let mut engine = Engine::new();
    engine.quiet_history[0][12][28] = 1024;
    engine.quiet_history[1][12][28] = -1024;
    for _ in 0..100 {
        engine.decay_history();
    }
    assert!(
        engine
            .quiet_history
            .iter()
            .flatten()
            .flatten()
            .all(|&s| s == 0)
    );
}

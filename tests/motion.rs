use provider_tui::motion::frame;
use std::time::Duration;

#[test]
fn frames_are_deterministic_and_linear() {
    assert_eq!(frame(Duration::ZERO, false), "⠋");
    assert_eq!(frame(Duration::from_millis(100), false), "⠙");
    assert_eq!(frame(Duration::from_millis(900), false), "⠏");
    assert_eq!(frame(Duration::from_millis(1000), false), "⠋");
    assert_eq!(frame(Duration::from_millis(1250), false), "⠹");
}

#[test]
fn reduced_motion_is_a_static_running_indicator() {
    for elapsed in [
        Duration::ZERO,
        Duration::from_millis(100),
        Duration::from_secs(60),
    ] {
        assert_eq!(frame(elapsed, true), "●");
    }
}

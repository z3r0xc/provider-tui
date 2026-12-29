const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn frame(elapsed: std::time::Duration, reduced_motion: bool) -> &'static str {
    if reduced_motion {
        return "●";
    }
    FRAMES[(elapsed.as_millis() / 100) as usize % FRAMES.len()]
}

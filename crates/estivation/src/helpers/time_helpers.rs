use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_current_time_as_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time should move forward")
        .as_secs()
}

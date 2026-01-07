pub mod ai;
pub mod capture;
pub mod dpi;
pub mod keyboard;
pub mod mouse;
pub mod timer;
pub mod types;
pub mod window;

// 重新导出公共API以保持向后兼容性
pub use ai::perform_inference;
pub use capture::{save_image, take_screenshot, take_window_screenshot, CaptureRegion, CaptureFormat};
pub use dpi::init_dpi;
pub use keyboard::{key_down, key_up, press_key};
pub use mouse::{click_mouse, move_mouse};
pub use timer::schedule_at;
pub use types::WindowInfo;
pub use window::{click_window, find_windows, keydown_window, keyup_window, make_long};

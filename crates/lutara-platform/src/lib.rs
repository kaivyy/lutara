//! Linux desktop window lifecycle, softbuffer CPU presenter, clipboard, and accessibility bridge.
#![forbid(unsafe_code)]

#[cfg(all(feature = "desktop-gpu", not(target_os = "linux")))]
compile_error!("The desktop-gpu profile is approved for Linux only.");
#[cfg(all(feature = "desktop-cpu", not(target_os = "linux")))]
compile_error!("The desktop-cpu profile is approved for Linux only.");
#[cfg(all(feature = "accessibility", not(target_os = "linux")))]
compile_error!("The accessibility profile is approved for Linux only.");

#[cfg(all(feature = "accessibility", target_os = "linux"))]
mod accessibility;
#[cfg(feature = "native-clipboard")]
mod clipboard;
#[cfg(all(
    any(feature = "desktop-gpu", feature = "desktop-cpu"),
    target_os = "linux"
))]
mod platform;
#[cfg(all(
    feature = "native-clipboard",
    not(all(
        any(
            feature = "desktop-gpu",
            feature = "desktop-cpu",
            feature = "accessibility"
        ),
        target_os = "linux"
    ))
))]
use lutara_ui as _;

#[cfg(all(feature = "desktop-cpu", target_os = "linux"))]
mod soft;

#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    target_os = "linux"
))]
pub use platform::platform_chrome_capabilities;
#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    target_os = "linux"
))]
pub use platform::windows::WindowRequest;
#[cfg(all(feature = "desktop-cpu", target_os = "linux"))]
pub use platform::windows::{CpuWindow, run_cpu_windows};
#[cfg(all(feature = "desktop-gpu", target_os = "linux"))]
pub use platform::windows::{GpuWindow, run_gpu_windows};
#[cfg(all(feature = "desktop-cpu", target_os = "linux"))]
pub use platform::{run_cpu_window, run_cpu_window_with_chrome, run_responsive_cpu_window};
#[cfg(all(feature = "desktop-gpu", target_os = "linux"))]
pub use platform::{run_responsive_window, run_window, run_window_with_chrome};

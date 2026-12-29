//! Desktop window lifecycle (Linux & Windows), softbuffer CPU presenter, clipboard, and accessibility bridge.
#![forbid(unsafe_code)]

#[cfg(all(
    feature = "desktop-gpu",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The desktop-gpu profile is approved for Linux and Windows only.");
#[cfg(all(
    feature = "desktop-cpu",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The desktop-cpu profile is approved for Linux and Windows only.");
#[cfg(all(
    feature = "accessibility",
    not(any(target_os = "linux", target_os = "windows"))
))]
compile_error!("The accessibility profile is approved for Linux and Windows only.");

#[cfg(all(
    feature = "accessibility",
    any(target_os = "linux", target_os = "windows")
))]
mod accessibility;
#[cfg(feature = "native-clipboard")]
mod clipboard;
#[cfg(all(
    any(feature = "desktop-gpu", feature = "desktop-cpu"),
    any(target_os = "linux", target_os = "windows")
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
        any(target_os = "linux", target_os = "windows")
    ))
))]
use lutara_ui as _;

#[cfg(all(
    feature = "desktop-cpu",
    any(target_os = "linux", target_os = "windows")
))]
mod soft;

#[cfg(all(
    feature = "desktop-cpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::multi_window::{
    CpuWindow, run_cpu_windows, run_cpu_windows_with_decorations, run_cpu_windows_with_placement,
    run_cpu_windows_with_policy,
};
#[cfg(all(
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::multi_window::{
    GpuWindow, run_gpu_windows, run_gpu_windows_with_decorations, run_gpu_windows_with_placement,
    run_gpu_windows_with_policy,
};
#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::multi_window::{WindowPlacement, WindowRequest};
#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::placement::MonitorWorkArea;
#[cfg(all(
    any(feature = "desktop-cpu", feature = "desktop-gpu"),
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::platform_chrome_capabilities;
#[cfg(all(
    feature = "desktop-cpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::{
    run_cpu_window, run_cpu_window_with_chrome, run_cpu_window_with_lifecycle,
    run_responsive_cpu_window,
};
#[cfg(all(
    feature = "desktop-gpu",
    any(target_os = "linux", target_os = "windows")
))]
pub use platform::{
    run_responsive_window, run_window, run_window_with_chrome, run_window_with_lifecycle,
};

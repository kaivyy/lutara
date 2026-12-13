//! The Lutara UI and ordered 2D scene foundation.
#![forbid(unsafe_code)]

// Allow qualification tests to import the same shared fixtures as examples.
#[cfg(test)]
extern crate self as lutara;

mod image;
pub use image::RgbaImage;
mod scene;
mod style;
mod ui;

#[cfg(all(feature = "accessibility", target_os = "linux"))]
mod accessibility;
#[cfg(feature = "native-clipboard")]
mod clipboard;
#[cfg(feature = "cpu-headless")]
mod cpu;
#[cfg(all(feature = "desktop-gpu", target_os = "linux"))]
mod gpu;
#[cfg(all(
    any(feature = "desktop-gpu", feature = "desktop-cpu"),
    target_os = "linux"
))]
mod platform;
#[cfg(all(feature = "desktop-cpu", target_os = "linux"))]
mod soft;
#[cfg(any(
    feature = "cpu-headless",
    all(
        any(feature = "desktop-gpu", feature = "desktop-cpu"),
        target_os = "linux"
    )
))]
mod text;

#[cfg(all(feature = "desktop-gpu", not(target_os = "linux")))]
compile_error!("The desktop-gpu profile is approved for Linux only.");
#[cfg(all(feature = "desktop-cpu", not(target_os = "linux")))]
compile_error!("The desktop-cpu profile is approved for Linux only.");
#[cfg(all(feature = "accessibility", not(target_os = "linux")))]
compile_error!("The accessibility profile is approved for Linux only.");

pub use scene::{Color, Gradient, Rect, Scene};
pub use style::{ButtonStyle, ButtonVariant, LabelTone, Palette, Spacing, Theme, Typography};
pub use ui::{
    Accordion, Action, Align, Avatar, Badge, Button, Card, Checkbox, CollectionItem,
    CollectionNavigation, CollectionStep, Column, EditableText, ElementId, Icon, IconKind, Image,
    Input, Justify, Key, KeyState, Label, LayoutGroup, List, LoadingIndicator, MenuChange,
    MenuItem, NumericInput, Overlay, OverlayLayer, PasswordInput, PreeditState, ProgressBar,
    RadioChange, RadioGroup, RadioOption, RadioState, Role, Row, ScrollArea, ScrollState,
    SemanticNode, SemanticTree, SemanticTreeNode, Separator, Skeleton, Slider, SliderState,
    Spinner, SplitPane, SplitState, Switch, Target, TextArea, TextChange, TextInput, TextStyle, Ui,
    Width,
};

#[cfg(feature = "cpu-headless")]
pub use cpu::CpuSurface;
#[cfg(all(feature = "desktop-cpu", target_os = "linux"))]
pub use platform::{run_cpu_window, run_responsive_cpu_window};
#[cfg(all(feature = "desktop-gpu", target_os = "linux"))]
pub use platform::{run_responsive_window, run_window};
#[cfg(any(
    feature = "cpu-headless",
    all(
        any(feature = "desktop-gpu", feature = "desktop-cpu"),
        target_os = "linux"
    )
))]
pub use text::TextEngine;

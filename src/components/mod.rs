//! UI components.
//!
//! Every component is a small builder: configure it, then call `show(ui)`.

mod ai;
mod button;
mod choice;
mod controls;
mod disclosure;
mod display;
mod liquid;
mod notice;
mod text_input;

/// Clamp to `0.0..=1.0`, treating NaN as zero.
fn unit(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 1.0)
    }
}

pub use ai::{
    AgentStep, AgentSteps, ChatBubble, CodeBlock, Orb, PromptBar, PromptResponse, Status,
    Suggestions, Thinking, ToolCall, TypingDots, VoiceWave,
};
pub use button::{Button, ButtonSize, ButtonStyle, IconButton};
pub use choice::{RadioGroup, Stepper, Tabs};
pub use controls::{Checkbox, Segmented, Slider, Toggle};
pub use disclosure::Accordion;
pub use display::{Avatar, Badge, ProgressBar, ProgressRing, Skeleton, Spinner, Toasts};
pub use liquid::{Dock, LiquidTabs};
pub use notice::{Alert, Kbd};
pub use text_input::TextField;

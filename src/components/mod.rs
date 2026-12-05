//! UI components.
//!
//! Every component is a small builder: configure it, then call `show(ui)`.

mod ai;
mod button;
mod controls;
mod display;
mod liquid;
mod text_input;

pub use ai::{
    AgentStep, AgentSteps, ChatBubble, CodeBlock, Orb, PromptBar, PromptResponse, Status,
    Suggestions, Thinking, ToolCall, TypingDots, VoiceWave,
};
pub use button::{Button, ButtonSize, ButtonStyle, IconButton};
pub use controls::{Checkbox, Segmented, Slider, Toggle};
pub use display::{Avatar, Badge, ProgressBar, ProgressRing, Skeleton, Spinner, Toasts};
pub use liquid::{Dock, LiquidTabs};
pub use text_input::TextField;

use std::{collections::HashMap, sync::Arc};

use wayle_config::ConfigService;
use wayle_hyprland::{Address, HyprlandService, WorkspaceAddress, WorkspaceId};
use wayle_widgets::prelude::BarSettings;

use super::filtering::ActiveWorkspace;

pub(crate) struct WorkspacesInit {
    pub settings: BarSettings,
    pub hyprland: Option<Arc<HyprlandService>>,
    pub config: Arc<ConfigService>,
}

#[derive(Debug)]
pub(crate) enum WorkspacesMsg {
    WorkspaceClicked(WorkspaceAddress),
    ScrollUp,
    ScrollDown,
    // --- Preview lifecycle ---
    /// Pointer entered a workspace button.
    ButtonHoverEnter(WorkspaceAddress),
    /// Pointer left a workspace button.
    ButtonHoverLeave(WorkspaceAddress),
    /// Pointer entered the preview popover content.
    PopoverEnter,
    /// Pointer left the preview popover content.
    PopoverLeave,
    /// Dwell timer fired — open preview for this workspace.
    PreviewDwellFired(WorkspaceAddress),
    /// Close timer fired — close the popover if pointer is gone.
    PreviewCloseTimerFired,
    /// Immediate show (right-click path, no dwell).
    WorkspacePreviewRequest(WorkspaceAddress),
    /// Popover's `connect_closed` signal — cleanup.
    WorkspacePreviewClosed,
    /// Preview component requested close (e.g., window clicked).
    WorkspacePreviewDismiss,
    FocusWindow(String),
}

#[derive(Debug)]
pub(crate) enum WorkspacesCmd {
    WorkspacesChanged,
    ClientsChanged,
    ActiveWorkspaceChanged(ActiveWorkspace),
    MonitorFocused {
        monitor: String,
        workspace: Option<ActiveWorkspace>,
    },
    TitleChanged,
    ConfigChanged,
    HyprlandConfigReloaded,
    UrgentWindow(Address),
    WindowFocused(Address),
    BlinkTick,
    WorkspaceRulesLoaded(HashMap<WorkspaceId, String>),
}

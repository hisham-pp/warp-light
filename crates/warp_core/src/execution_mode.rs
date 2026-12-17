use std::sync::OnceLock;

use warpui_core::{Entity, ModelContext, SingletonEntity};

static GLOBAL_EXECUTION_MODE: OnceLock<ExecutionMode> = OnceLock::new();

/// Execution mode that Warp is running under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Warp is running as a normal desktop app.
    App,
    /// Warp is running as a CLI/worker invocation.
    Sdk,
    /// Warp is running as the remote server daemon.
    RemoteServerDaemon,
}

impl ExecutionMode {
    pub fn client_id(&self) -> &'static str {
        match self {
            ExecutionMode::App => "warp-app",
            ExecutionMode::Sdk => "warp-cli",
            ExecutionMode::RemoteServerDaemon => "warp-remote-server-daemon",
        }
    }
}

/// Model tracking the mode that Warp is running in.
#[derive(Clone, Debug)]
pub struct AppExecutionMode {
    mode: ExecutionMode,
    is_headless: bool,
}

impl AppExecutionMode {
    pub fn new(mode: ExecutionMode, ctx: &mut ModelContext<Self>) -> Self {
        let is_headless = match mode {
            ExecutionMode::App => false,
            ExecutionMode::Sdk | ExecutionMode::RemoteServerDaemon => true,
        };
        Self::new_with_headlessness(mode, is_headless, ctx)
    }

    pub fn new_with_headlessness(
        mode: ExecutionMode,
        is_headless: bool,
        _ctx: &mut ModelContext<Self>,
    ) -> Self {
        let _ = GLOBAL_EXECUTION_MODE.set(mode);
        Self { mode, is_headless }
    }

    fn is_app(&self) -> bool {
        matches!(self.mode, ExecutionMode::App)
    }

    pub fn can_save_session(&self) -> bool {
        self.is_app()
    }

    pub fn is_autonomous(&self) -> bool {
        matches!(
            self.mode,
            ExecutionMode::Sdk | ExecutionMode::RemoteServerDaemon
        )
    }

    pub fn client_id(&self) -> &'static str {
        self.mode.client_id()
    }

    pub fn is_headless(&self) -> bool {
        self.is_headless
    }
}

impl Entity for AppExecutionMode {
    type Event = ();
}

impl SingletonEntity for AppExecutionMode {}

pub fn current_client_id() -> Option<&'static str> {
    GLOBAL_EXECUTION_MODE.get().map(|mode| mode.client_id())
}

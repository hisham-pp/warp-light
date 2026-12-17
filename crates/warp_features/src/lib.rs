use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use enum_iterator::{Sequence, cardinality};
#[cfg(feature = "test-util")]
pub use overrides::{get_overrides, set_overrides};

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Sequence)]
pub enum FeatureFlag {
    DebugMode,
    ThinStrokes,
    RuntimeFeatureFlags,

    /// Does grid storage go forwards or backwards.
    SequentialStorage,

    /// If set, generators are executed in-band in all SSH sessions.
    InBandGeneratorsForSSH,

    /// If set, generators are executed using cmd.exe on Windows.
    RunGeneratorsWithCmdExe,

    /// Gates a bindable keyboard action for accepting command corrections.
    CommandCorrectionKey,

    /// If `true`, the "Show Initialization Block" menu item is added to the Blocks menu.
    ToggleBootstrapBlock,

    /// Enabling context chips functionality for prompt.
    ContextChips,

    /// Ligature support in the Editor and Grid.
    Ligatures,

    /// When enabled, the `History` rule from `command_corrections` is enabled.
    CommandCorrectionsHistoryRule,

    /// Enables a setting on Intel Dual-GPU Macs to prefer the integrated GPU.
    IntegratedGPU,

    /// A setting to enable a traditional completions experience.
    ClassicCompletions,

    /// Force enable classic completions.
    ForceClassicCompletions,

    /// If enabled, autosuggestions are hidden when the tab completions menu is open.
    RemoveAutosuggestionDuringTabCompletions,

    /// Feature flag for cursor reflow fix.
    ResizeFix,

    /// Enable multiselect in Notebooks and Warp Text.
    RichTextMultiselect,

    /// If enabled, the default input mode is set to waterfall for new users.
    DefaultWaterfallMode,

    /// Makes the input editor's prompt selectable.
    SelectablePrompt,

    /// Enables the settings file feature.
    SettingsFile,

    /// Enables rect selection.
    RectSelection,

    /// Adds Alacritty as a supported terminal to import settings from.
    AlacrittySettingsImport,

    /// Enable dynamic enum parameter types for workflow arguments.
    DynamicWorkflowEnums,

    /// Enables the shell selector.
    ShellSelector,

    /// Lazily builds scenes at render time instead of eagerly when a view changes.
    LazySceneBuilding,

    /// Enables full-screen "zen mode" where the tab bar hides with a single tab.
    FullScreenZenMode,

    /// Reduces Warp UI clutter.
    MinimalistUI,

    /// Enables support for using native shell completions.
    NativeShellCompletions,

    /// Adds aliases for executing workflows.
    WorkflowAliases,

    SshDragAndDrop,
    DragTabsToWindows,

    /// Enables multi-workspace selection.
    MultiWorkspace,

    /// Maximizes data in flat storage to reduce memory usage.
    MaximizeFlatStorage,

    /// Recognizes OSC 8 hyperlinks and makes linked text clickable.
    OscHyperlinks,

    ImeMarkedText,

    /// Enables iTerm image rendering.
    ITermImages,

    /// Enables validation of autosuggestions.
    ValidateAutosuggestions,

    /// Enables using `esc` to clear autosuggestions.
    ClearAutosuggestionOnEscape,

    /// If enabled, the default theme is set to Adeberry for new users.
    DefaultAdeberryTheme,

    /// Enables Kitty image rendering.
    KittyImages,

    /// UNIX shells running on Windows via MSYS2.
    MSYS2Shells,

    /// If enabled, command palette searches use Tantivy search instead of default fuzzy search.
    UseTantivySearch,

    /// Enables find/replace in the code editor.
    CodeFindReplace,

    /// Enables file search functionality in command palette.
    CommandPaletteFileSearch,

    /// Enables close button on left side of tabs.
    TabCloseButtonOnLeft,

    /// Enables the tabbed file viewer.
    TabbedEditorView,

    /// Enables Projects and Project management.
    Projects,

    /// Allows opening file links using the `$EDITOR` environment variable.
    AllowOpeningFileLinksUsingEditorEnv,

    /// Enables the ability to undo closed panes.
    UndoClosedPanes,

    /// Enables revert button for diff hunks in the gutter.
    RevertDiffHunk,

    /// Enables saving code review pane changes.
    CodeReviewSaveChanges,

    /// A context chip that shows when PWD is inside a git repository.
    CodeModeChip,

    /// A button on the homepage for easily creating new projects.
    CreateProjectFlow,

    /// Enables vim keybindings in the code editor.
    VimCodeEditor,

    /// Enables the file tree.
    FileTree,

    /// Enables ignoring input suggestions.
    AllowIgnoringInputSuggestions,

    /// Enables discarding per-file and all changes in code review.
    DiscardPerFileAndAllChanges,

    /// Enables UI zoom support.
    UIZoom,

    /// Enables find/search in code review pane.
    CodeReviewFind,

    /// Enables asynchronous find in terminal.
    AsyncFind,

    /// Enables auto-opening code review pane and its setting UI.
    AutoOpenCodeReviewPane,

    /// Enables inline code review functionality.
    InlineCodeReview,

    /// Enables rendering of images in markdown files.
    MarkdownImages,

    /// Enables rendering Mermaid diagrams in markdown notebooks.
    MarkdownMermaid,

    /// Enables editable Mermaid diagrams in notebook editors.
    EditableMarkdownMermaid,

    /// Enables zoom and two-axis scrolling in the full-screen image viewer.
    LightboxZoom,

    /// Enables rendering markdown tables in notebooks.
    MarkdownTables,

    /// Renders `.ipynb` files in the notebook viewer.
    JupyterNotebookRendering,

    /// Enables global search.
    GlobalSearch,

    /// Enables embedded code review comments.
    EmbeddedCodeReviewComments,

    /// Enables file- and diff set-level comments in the code review header.
    FileAndDiffSetComments,

    /// Enables pluggable notifications via OSC 9 and OSC 777 escape sequences.
    PluggableNotifications,

    /// Updated tab styling.
    NewTabStyling,

    /// Enables incremental (diff-based) buffer updates for auto-reload.
    IncrementalAutoReload,

    /// Enables scroll position preservation in the code review pane.
    CodeReviewScrollPreservation,

    /// Enables Kitty keyboard protocol support.
    KittyKeyboardProtocol,

    /// Enables header rows on all inline menus.
    InlineMenuHeaders,

    /// Enables associating a tab color with a directory.
    DirectoryTabColors,

    /// Enables vertical tab layout.
    VerticalTabs,

    /// Enables summary mode in vertical tabs.
    VerticalTabsSummaryMode,

    /// Enables tab configs — user-definable TOML templates.
    TabConfigs,

    /// Enables Grouped Tabs.
    GroupedTabs,

    /// Enables Pinned Tabs.
    PinnedTabs,

    /// Enables Warp local control through the standalone `warpctrl` CLI.
    WarpControlCli,

    /// Enables commit, push, and create-PR actions in the code review panel.
    GitOperationsInCodeReview,

    /// Gates the SSH remote server flow that installs and connects to a daemon.
    SshRemoteServer,

    /// Enables the code review view for remote sessions.
    RemoteCodeReview,

    /// Renders supported solid box-drawing characters procedurally.
    BoxDrawingGlyphs,

    /// Uses fzf or atuin for history search instead of Warp's command search.
    ShellWidgetHandoff,

    /// Gates Ctrl+R / Command Search history ranking v2.
    HistorySearchRankingV2,

    /// Enables state-mutating recovery for abnormal terminal lifecycle sequences.
    TerminalLifecycleRecovery,

    /// Enables configuring header toolbar item order, side placement, and visibility.
    ConfigurableToolbar,
}

static FLAG_STATES: [AtomicBool; cardinality::<FeatureFlag>()] =
    [const { AtomicBool::new(false) }; { cardinality::<FeatureFlag>() }];

static USER_PREFERENCE_MAP: [AtomicTriState; cardinality::<FeatureFlag>()] =
    [const { AtomicTriState::new() }; { cardinality::<FeatureFlag>() }];

#[cfg(debug_assertions)]
static FEATURES_INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Features used in debugging.
pub const DEBUG_FLAGS: &[FeatureFlag] = &[FeatureFlag::DebugMode, FeatureFlag::RuntimeFeatureFlags];

/// Features enabled for all release builds.
pub const RELEASE_FLAGS: &[FeatureFlag] = &[
    FeatureFlag::ImeMarkedText,
    #[cfg(not(windows))]
    FeatureFlag::SshRemoteServer,
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    FeatureFlag::DragTabsToWindows,
];

/// Flags that we allow to switch at runtime (assuming `RuntimeFeatureFlags` is set).
pub const RUNTIME_FEATURE_FLAGS: &[FeatureFlag] = &[];

impl FeatureFlag {
    pub fn is_enabled(&self) -> bool {
        #[cfg(all(debug_assertions, not(feature = "test-util")))]
        {
            use std::sync::atomic::Ordering;
            assert!(
                FEATURES_INITIALIZED.load(Ordering::Relaxed),
                "Tried to check FeatureFlag::{self:?} before feature flags were initialized"
            );
        }

        overrides::get_override(*self)
            .or(USER_PREFERENCE_MAP[*self as usize].get())
            .or(Some(FLAG_STATES[*self as usize].load(Ordering::Relaxed)))
            .unwrap_or(false)
    }

    #[allow(dead_code)]
    pub fn set_enabled(self, enabled: bool) {
        if cfg!(test) {
            panic!(
                "Tried to globally enable {self:?} in a test. Use FeatureFlag::{self:?}.override_enabled instead"
            );
        }
        FLAG_STATES[self as usize].store(enabled, Ordering::Relaxed);
    }

    pub fn set_user_preference(self, enabled: bool) {
        USER_PREFERENCE_MAP[self as usize].set(enabled);
    }

    #[cfg(feature = "test-util")]
    pub fn override_enabled(self, enabled: bool) -> overrides::OverrideGuard {
        overrides::override_flag(self, enabled)
    }

    pub fn flag_description(&self) -> Option<&'static str> {
        use FeatureFlag::*;

        match self {
            CodeReviewFind => Some("Enables the find bar in the code review pane."),
            GlobalSearch => Some("Enables global search in the left panel"),
            MarkdownTables => {
                Some("Enables rendering and interaction support for markdown tables in notebooks.")
            }
            SettingsFile => Some(
                "Enables configuring Warp via a user-editable `settings.toml` file, with hot reload and error reporting for invalid values.",
            ),
            GitOperationsInCodeReview => Some(
                "Enables commit, push, and create-PR actions directly from the code review panel.",
            ),
            _ => None,
        }
    }
}

pub fn mark_initialized() {
    #[cfg(debug_assertions)]
    FEATURES_INITIALIZED.store(true, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(not(feature = "test-util"))]
mod overrides {
    #[inline(always)]
    pub fn get_override(_flag: super::FeatureFlag) -> Option<bool> {
        None
    }
}

#[cfg(feature = "test-util")]
mod overrides {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::FeatureFlag;

    thread_local! {
        static FLAG_OVERRIDES: RefCell<HashMap<FeatureFlag,bool>> = RefCell::new(HashMap::new());
    }

    #[must_use = "if unused the override will be immediately cleared"]
    pub struct OverrideGuard {
        flag: FeatureFlag,
    }

    pub fn get_override(flag: FeatureFlag) -> Option<bool> {
        FLAG_OVERRIDES.with(|overrides| overrides.borrow().get(&flag).copied())
    }

    pub fn get_overrides() -> HashMap<FeatureFlag, bool> {
        FLAG_OVERRIDES.with(|overrides| overrides.borrow().clone())
    }

    pub fn set_overrides(new_overrides: HashMap<FeatureFlag, bool>) {
        FLAG_OVERRIDES.with(|overrides| *overrides.borrow_mut() = new_overrides);
    }

    pub fn override_flag(flag: FeatureFlag, enabled: bool) -> OverrideGuard {
        set_override(flag, enabled);
        OverrideGuard { flag }
    }

    fn set_override(flag: FeatureFlag, enabled: bool) {
        FLAG_OVERRIDES.with(|overrides| {
            let previous = overrides.borrow_mut().insert(flag, enabled);
            if previous.is_some() {
                panic!("Multiple overrides set for {flag:?}");
            }
        });
    }

    fn clear_override(flag: FeatureFlag) {
        FLAG_OVERRIDES.with(|overrides| {
            let previous = overrides.borrow_mut().remove(&flag);
            if previous.is_none() {
                panic!("Cleared override for {flag:?}, but none was set");
            }
        });
    }

    impl Drop for OverrideGuard {
        fn drop(&mut self) {
            clear_override(self.flag);
        }
    }
}

struct AtomicTriState(AtomicU8);

impl AtomicTriState {
    const fn new() -> Self {
        Self(AtomicU8::new(TriState::Unset as u8))
    }

    fn get(&self) -> Option<bool> {
        TriState::from(self.0.load(Ordering::Relaxed)).into()
    }

    fn set(&self, value: bool) {
        self.0.store(TriState::from(value) as u8, Ordering::Relaxed);
    }
}

enum TriState {
    Unset = 0,
    False = 1,
    True = 2,
}

impl From<bool> for TriState {
    fn from(value: bool) -> Self {
        if value {
            TriState::True
        } else {
            TriState::False
        }
    }
}

impl From<u8> for TriState {
    fn from(value: u8) -> Self {
        match value {
            0 => TriState::Unset,
            1 => TriState::False,
            2 => TriState::True,
            _ => unreachable!(),
        }
    }
}

impl From<TriState> for Option<bool> {
    fn from(value: TriState) -> Self {
        match value {
            TriState::Unset => None,
            TriState::False => Some(false),
            TriState::True => Some(true),
        }
    }
}

#[cfg(test)]
#[path = "features_tests.rs"]
mod tests;

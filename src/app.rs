pub mod agents;
pub mod artifacts;
pub mod browser;
pub mod carryover;
pub mod commands;
pub mod composer;
mod context_tools;
pub mod cooperation;
pub(crate) mod cooperation_journal;
pub mod cooperation_ui;
pub mod delegation;
pub mod execution;
pub mod execution_relays;
pub mod external_editor;
pub mod formations;
pub mod game;
pub mod habits;
pub mod handoff;
pub mod held;
pub mod memory;
pub mod moves;
pub mod pairings;
pub mod parked_drafts;
pub mod party;
pub mod planning;
pub mod progress;
pub mod records;
pub mod relays;
pub mod retained;
pub mod sources;
pub mod suggestions;
pub mod tool_catalog;
pub mod tool_plans;
pub mod updates;
pub mod workflows;

mod arrival;
mod autosave;
mod cooperation_execution;
mod density;
mod editing;
mod events;
pub mod evolution;
mod evolution_motion;
mod form_profiles;
mod keys;
mod mcp;
mod meter;
mod motion;
mod move_staging;
mod overlays;
mod rules;
mod steering;
mod tasks;
mod usage;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::text::Span;
use unicode_segmentation::UnicodeSegmentation;

use crate::domain::FORMS;
use crate::store;
use crate::workspace::repo;

pub const MAX_GOAL_BYTES: usize = 4096;
pub const DELETE_PREVIEW_PAGE: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Companion,
    Workspace,
    Inspector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlay {
    Forms,
    Help,
    Inspector,
    Companion,
    Preview,
    Tasks,
    Criteria,
    Repository,
    Sources,
    Execution,
    Agents,
    Planning,
    Handoff,
    Images,
    Workflows,
    Party,
    PartyBoard,
    Memory,
    Moves,
    Records,
    Held,
    Formations,
    Updates,
    ExternalEditor,
    Artifacts,
    ToolCatalog,
    Receipts,
    EvolutionPreview,
    Journey,
    ToolPlans,
    ParkedDrafts,
    Retained,
    Bag,
    Usage,
    Rules,
    Mcp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmationKind {
    DiscardDraft,
    Quit,
    Complete,
    Reopen(store::EditorField),
    DeleteTasks,
    ResetTask,
    ReplaceWithInit,
    ReturnToEevee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Confirmation {
    pub kind: ConfirmationKind,
    /// False is the neutral Keep/Stay choice; only navigation selects destruction.
    pub destructive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollSurface {
    Companion,
    Workspace,
    Inspector,
    Help,
    Preview,
}

impl ScrollSurface {
    fn index(self) -> usize {
        match self {
            Self::Companion => 0,
            Self::Workspace => 1,
            Self::Inspector => 2,
            Self::Help => 3,
            Self::Preview => 4,
        }
    }
}

#[derive(Clone, Copy)]
struct OverlayFrame {
    overlay: Overlay,
    selected: usize,
    focus: Pane,
    preview_form: usize,
    form_return_selected: bool,
}

#[derive(Clone, Copy)]
struct EditorReturn {
    task: i64,
    partner: i64,
    field: store::EditorField,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StorageState {
    Loading,
    Saved,
    /// Local changes are retained in memory until the debounce deadline.
    Pending,
    Saving,
    Failed(String),
}

pub struct App {
    /// The active task's lead partner; its form is the active form.
    lead: store::Partner,
    /// The committed party roster; `lead` is the live copy of the task's
    /// lead partner, so `App::partners()` overlays it onto these rows.
    party: Vec<store::Partner>,
    /// Queued party mutation for the store worker (`/party` Add).
    pub party_request: Option<store::PartyRequest>,
    /// A party mutation was handed to the store and awaits its committed roster.
    pub party_inflight: bool,
    pub formations: formations::State,
    /// Independent local identity editor; never borrows the task composer.
    pub nickname_editor: Option<party::NicknameEditor>,
    nickname_pending: Option<i64>,
    pub selected: usize,
    /// Preferred focus, retained even when its pane is temporarily hidden.
    pub focus: Pane,
    pub overlay: Option<Overlay>,
    pub browser: Option<browser::Panel>,
    pub goal: String,
    pub input: String,
    /// UTF-8 byte offset at a grapheme boundary in the local goal draft.
    pub cursor: usize,
    pub input_truncated: bool,
    pub confirmation: Option<Confirmation>,
    pub confirmation_reviewed: bool,
    pub editing: bool,
    pub composer_menu: Option<composer::Menu>,
    /// Full explanations instead of first-sentence summaries (`/verbose`).
    pub verbose: bool,
    pub command_popup: Option<commands::Popup>,
    /// Transient activity animation; never persisted as task navigation.
    pub activity_frame: u8,
    /// Explicit process-only motion choice; never persisted as a preference.
    pub motion_override: Option<bool>,
    pub motion_choice: Option<bool>,
    /// Latest explicit store-global approval policy, retained through hydration.
    pub approval_choice: Option<store::ApprovalMode>,
    /// Latest explicit store-global text density, retained through hydration.
    pub density_choice: Option<store::TextDensity>,
    pub motion_visuals: bool,
    pub(super) composer_catalogue: bool,
    composer_return: Option<store::EditorField>,
    composer_return_owner: Option<(i64, i64)>,
    temporary_editor_return: Option<EditorReturn>,
    pending_memory_action: Option<(i64, i64, &'static str)>,
    pending_source_action: Option<(i64, i64, &'static str)>,
    pending_provider_picker: Option<(
        i64,
        i64,
        crate::providers::Agent,
        crate::providers::Agent,
        &'static str,
    )>,
    pending_native_selection: Option<(i64, i64, crate::providers::Agent)>,
    direct_sheet_return: Option<(i64, i64, Overlay)>,
    pub images_pending: Option<crate::ui::artwork::Request>,
    pub images_busy: bool,
    pub images_cancel: bool,
    pub images_selected: usize,
    pub images_notice: String,
    pub images_enabled: bool,
    pub images_reviewed: bool,
    pub linear: bool,
    pub cwd: String,
    pub width: u16,
    pub height: u16,
    pub quit: bool,
    pub storage: StorageState,
    pub revision: u64,
    pub saved_revision: u64,
    pub save_requested: bool,
    /// Caret/view state rides the next content save or the explicit exit flush.
    pub(super) view_dirty: bool,
    autosave: Option<autosave::Window>,
    save_inflight: Option<u64>,
    pub retry_storage: bool,
    pub quit_after_save: bool,
    pub reset_after_save: bool,
    pub task_id: i64,
    pub tasks: Vec<store::Snapshot>,
    pub criteria: Vec<store::Criterion>,
    pub next_action: String,
    pub complete: bool,
    pub updated_at: i64,
    pub editor_field: store::EditorField,
    pub drafts: Vec<store::Draft>,
    pub partner_drafts: std::collections::BTreeMap<i64, store::PartnerDrafts>,
    pub task_selection: usize,
    pub criterion_selection: usize,
    pub notice: String,
    pub form_return_selected: bool,
    pub transitioning: bool,
    /// Ready store selection only; never submit a target still waiting for saves.
    pub switch_task: Option<i64>,
    task_switch_after_save: Option<i64>,
    pub launch_session: Option<crate::config::LaunchSession>,
    pub policy: store::Policy,
    pub usage_bytes: u64,
    pub archived: bool,
    pub archived_at: i64,
    pub redacted: bool,
    pub show_archived: bool,
    pub management: Option<store::Management>,
    pub delete_targets: Vec<i64>,
    pub delete_expired_before: Option<i64>,
    pub repository: Option<std::sync::Arc<repo::Report>>,
    pub repo_text: String,
    pub repo_status: String,
    pub repo_error: String,
    pub repo_loading: bool,
    pub repo_refresh: bool,
    pub sources: sources::State,
    pub held: held::State,
    pub bag: game::Bag,
    pub meter: meter::State,
    pub rules: crate::workspace::rules::Store,
    pub rule_state: rules::State,
    pub mcp: mcp::State,
    pub steering: steering::State,
    pub delegation: delegation::State,
    pub form_profiles: crate::workspace::form_profiles::Store,
    pub profile_skip: std::collections::BTreeSet<i64>,
    profile_handoff: Option<(i64, i64, usize, crate::workspace::form_profiles::Packet)>,
    pub item_notice: Option<game::Notice>,
    berry_removals: Vec<i64>,
    pub execution: execution::State,
    pub suggestion: Option<suggestions::Suggestion>,
    pub dismissed_suggestion: Option<String>,
    suggestion_cache: suggestions::Cache,
    carry_over: carryover::State,
    pub evolution: evolution::State,
    pub agents: agents::State,
    pub planning: planning::State,
    pub cooperation: cooperation::State,
    pub cooperation_ui: cooperation_ui::State,
    pub handoff: handoff::State,
    pub workflows: crate::workspace::workflows::State,
    pub workflow: workflows::State,
    pub updates: updates::State,
    pub external_editor: external_editor::State,
    pub artifacts: artifacts::State,
    pub tool_catalog: tool_catalog::State,
    pub tool_plans: tool_plans::State,
    pub parked_drafts: parked_drafts::State,
    pub retained: retained::State,
    pub memory: memory::State,
    pub moves: moves::State,
    pub records: records::State,
    move_runtime: move_staging::State,
    pub memory_request: Option<store::MemoryRequest>,
    pub memory_loading: bool,
    pub command: String,
    pub delete_preview: Vec<store::DeletionTarget>,
    pub delete_page: usize,
    deletion_preview_pending: bool,
    /// Saved command text plus the partner that asked for it (PT06A).
    pending_command: Option<(String, store::Attribution)>,
    /// Enter's save barrier: revision and whether to resume owned transport.
    /// Never restored from disk or triggered by autosave.
    pending_request: Option<(u64, bool)>,
    pending_request_owner: Option<i64>,
    /// Explicit cancellation intent, bound to the task and lead that requested it.
    return_after_cancel: Option<(i64, i64)>,
    edit_original: String,
    form_selection: usize,
    overlay_history: Vec<OverlayFrame>,
    edit_return: Option<OverlayFrame>,
    preview_form: usize,
    /// Lead partner's prior form, retained in `tasks.partner_drafts`.
    previous_form: Option<usize>,
    preferred_column: Option<usize>,
    // Companion, workspace, inspector, help, and local preview respectively.
    surface_scroll: [u16; 5],
    surface_scroll_max: [u16; 5],
    surface_scroll_page: [u16; 5],
}

impl App {
    pub fn new(cwd: String, width: u16, height: u16) -> Self {
        let mut app = Self {
            lead: store::Partner::default(),
            party: Vec::new(),
            evolution: evolution::State::default(),
            motion_override: None,
            motion_choice: None,
            approval_choice: None,
            density_choice: None,
            motion_visuals: false,
            party_request: None,
            party_inflight: false,
            formations: formations::State::default(),
            updates: updates::State::default(),
            external_editor: external_editor::State::default(),
            artifacts: artifacts::State::default(),
            tool_catalog: tool_catalog::State::default(),
            tool_plans: tool_plans::State::default(),
            parked_drafts: parked_drafts::State::default(),
            retained: retained::State::default(),
            nickname_editor: None,
            nickname_pending: None,
            selected: 0,
            focus: Pane::Workspace,
            overlay: None,
            browser: None,
            goal: String::new(),
            input: String::new(),
            cursor: 0,
            input_truncated: false,
            confirmation: None,
            confirmation_reviewed: false,
            editing: true,
            composer_menu: None,
            verbose: false,
            command_popup: None,
            activity_frame: 0,
            composer_catalogue: false,
            composer_return: None,
            composer_return_owner: None,
            temporary_editor_return: None,
            pending_memory_action: None,
            pending_source_action: None,
            pending_provider_picker: None,
            pending_native_selection: None,
            direct_sheet_return: None,
            images_pending: None,
            images_busy: false,
            images_cancel: false,
            images_selected: 0,
            images_notice: String::new(),
            images_enabled: true,
            images_reviewed: false,
            linear: false,
            cwd,
            width,
            height,
            quit: false,
            storage: StorageState::Loading,
            revision: 0,
            saved_revision: 0,
            save_requested: false,
            view_dirty: false,
            autosave: None,
            save_inflight: None,
            retry_storage: false,
            quit_after_save: false,
            reset_after_save: false,
            task_id: 0,
            tasks: Vec::new(),
            criteria: Vec::new(),
            next_action: String::new(),
            complete: false,
            updated_at: 0,
            editor_field: store::EditorField::Request,
            drafts: Vec::new(),
            task_selection: 0,
            criterion_selection: 0,
            notice: String::new(),
            form_return_selected: false,
            transitioning: false,
            switch_task: None,
            task_switch_after_save: None,
            launch_session: None,
            policy: store::Policy::default(),
            usage_bytes: 0,
            archived: false,
            archived_at: 0,
            redacted: false,
            show_archived: false,
            management: None,
            delete_targets: Vec::new(),
            delete_expired_before: None,
            repository: None,
            repo_text: String::new(),
            repo_status: "Repository: loading baseline".into(),
            repo_error: String::new(),
            repo_loading: true,
            repo_refresh: false,
            sources: sources::State::default(),
            held: held::State::default(),
            bag: game::Bag::default(),
            meter: meter::State::default(),
            rules: crate::workspace::rules::Store::default(),
            rule_state: rules::State::default(),
            mcp: mcp::State::default(),
            steering: steering::State::default(),
            delegation: delegation::State::default(),
            form_profiles: crate::workspace::form_profiles::Store::default(),
            profile_skip: std::collections::BTreeSet::new(),
            profile_handoff: None,
            item_notice: None,
            berry_removals: Vec::new(),
            execution: execution::State::default(),
            suggestion: None,
            dismissed_suggestion: None,
            suggestion_cache: suggestions::Cache::default(),
            carry_over: carryover::State::default(),
            agents: agents::State::new(),
            planning: planning::State::new(),
            cooperation: cooperation::State::default(),
            cooperation_ui: cooperation_ui::State::default(),
            handoff: handoff::State::new(),
            workflows: crate::workspace::workflows::State::default(),
            workflow: workflows::State::default(),
            memory: memory::State::default(),
            moves: moves::State::default(),
            records: records::State::default(),
            move_runtime: move_staging::State::default(),
            memory_request: None,
            memory_loading: false,
            command: String::new(),
            delete_preview: Vec::new(),
            delete_page: 0,
            deletion_preview_pending: false,
            pending_command: None,
            pending_request: None,
            pending_request_owner: None,
            return_after_cancel: None,
            edit_original: String::new(),
            form_selection: 0,
            overlay_history: Vec::new(),
            edit_return: None,
            preview_form: 0,
            previous_form: None,
            partner_drafts: std::collections::BTreeMap::new(),
            preferred_column: None,
            surface_scroll: [0; 5],
            surface_scroll_max: [0; 5],
            surface_scroll_page: [1; 5],
        };
        app.sync_front();
        app
    }

    pub fn storage_label(&self) -> &str {
        match &self.storage {
            StorageState::Loading => "Storage: loading",
            StorageState::Saved if self.draft_dirty() || !self.drafts.is_empty() => {
                "Storage: saved · draft kept"
            }
            StorageState::Saved => "Storage: saved",
            StorageState::Pending if self.planning.holds_committed_input() => {
                "Storage: draft pending · request active"
            }
            StorageState::Pending => "Storage: autosave pending",
            StorageState::Saving if self.quit_after_save => {
                "Storage: saving before exit · Esc stay"
            }
            StorageState::Saving => "Storage: saving",
            StorageState::Failed(_) => "Storage: save failed | /storage-retry | /inspect",
        }
    }

    pub fn effective_focus(&self) -> Pane {
        if self.linear
            || self.width < 90
            || self.height < 18
            || (self.width < 120 && self.focus == Pane::Inspector)
        {
            Pane::Workspace
        } else {
            self.focus
        }
    }

    pub fn draft_dirty(&self) -> bool {
        self.editing && self.input != self.edit_original
    }

    /// The picker preview is independent of the committed role.
    pub fn preview_form(&self) -> usize {
        if self.overlay == Some(Overlay::Preview) {
            self.preview_form
        } else {
            self.form()
        }
    }

    /// The active form is the lead partner's form; persisted per task as
    /// `Snapshot.form` / `tasks.lead_partner`.
    pub fn form(&self) -> usize {
        self.lead.form
    }

    /// The lead partner record loaded from the store.
    pub fn lead(&self) -> &store::Partner {
        &self.lead
    }

    /// The lead's evidence attribution as of now (PT06A).
    pub fn attribution(&self) -> store::Attribution {
        store::Attribution::of(&self.lead)
    }

    /// Header identity: nickname when set (PK01), else `Eevee #<id>`.
    /// More than one partner can own drafts, so surfaces must name the owner.
    pub fn has_party(&self) -> bool {
        self.party.len() > 1
    }

    pub fn lead_label(&self) -> String {
        format!(
            "{} ({})",
            Self::partner_label(&self.lead),
            crate::domain::FORMS[self.form().min(8)].name
        )
    }

    /// The only writer of the active form. Callers invoke `changed_task()`
    /// when the switch should persist. Every change records the prior form so
    /// Backspace / `/back-form` can return to it (PT03B), and the picker's
    /// selection follows so it opens on the form that is actually active.
    pub(super) fn set_form(&mut self, form: usize) {
        self.evolution.motion = None;
        if self.lead.form != form {
            self.invalidate_held_review();
            self.evolution.transition = Some(evolution::Transition {
                from: self.lead.form,
                to: form,
                reason: crate::messages::Message::CoreEvolutionPopupManualReason,
                fresh: false,
            });
            self.evolution.popup_shown = false;
            if self.overlay == Some(Overlay::Forms)
                && self.selected == form
                && let Some(trigger) = self
                    .visible_suggestion()
                    .filter(|suggestion| suggestion.form == form)
                    .map(|suggestion| suggestion.trigger.clone())
            {
                self.record_suggested_form_switch(self.lead.form, form, trigger);
            } else {
                self.record_form_switch(self.lead.form, form);
            }
            self.carry_over.pending = Some((self.lead.form, form));
            self.carry_over.pending_visible = true;
            self.previous_form = Some(self.lead.form);
            self.form_selection = form;
        }
        self.lead.form = form;
        if let Some(partner) = self
            .party
            .iter_mut()
            .find(|partner| partner.id == self.lead.id)
        {
            partner.form = form;
            partner.auto_form = self.lead.auto_form;
        }
        self.sync_front();
    }

    /// Point the planning slot binder at the current lead; a request that is
    /// already prepared keeps the owner it bound (PT06A).
    pub(super) fn sync_front(&mut self) {
        let owner = self.attribution();
        self.sources.set_producer(Some(owner.clone()));
        self.planning.front = Some(owner);
        self.reconcile_held();
        self.sources.clear_wire_request();
    }

    /// Flip the lead partner back to the form it left (Backspace / `/back-form`).
    /// The toggle routes through the same persisted navigation path as the
    /// picker; no previous form leaves a notice instead of switching.
    pub(super) fn previous_form_toggle(&mut self) {
        match self.previous_form {
            Some(previous) if previous != self.form() => {
                self.request_navigation(execution::Action::SelectForm(previous));
            }
            _ => self.notice = "No previous form yet; switch once before toggling back.".into(),
        }
    }

    /// Saved line offset for the currently visible, non-selecting surface.
    pub fn scroll(&self) -> u16 {
        self.scroll_for(self.scroll_surface())
    }

    pub fn scroll_for(&self, surface: ScrollSurface) -> u16 {
        self.surface_scroll[surface.index()]
    }

    /// Cache the measured offset bound and visible rows; paging overlaps one row.
    /// Layout supplies both values without IO or persistence.
    pub fn set_scroll_viewport(&mut self, surface: ScrollSurface, maximum: u16, rows: u16) {
        let index = surface.index();
        self.surface_scroll_max[index] = maximum;
        self.surface_scroll_page[index] = rows.saturating_sub(1).max(1);
        self.surface_scroll[index] = self.surface_scroll[index].min(maximum);
    }
}

fn safe_character(character: char) -> bool {
    (character == '\n' || !character.is_control())
        && !matches!(character, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests;

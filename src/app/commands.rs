use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use unicode_segmentation::UnicodeSegmentation;

use super::{App, Overlay, StorageState};

#[derive(Clone, Copy)]
struct RoleSend {
    action: &'static str,
    target: i64,
}

#[derive(Clone)]
pub struct Choice {
    pub command: &'static str,
    pub label: String,
    pub reason: Option<String>,
    role_send: Option<RoleSend>,
}

impl Choice {
    pub fn new(command: &'static str, label: impl Into<String>) -> Self {
        Self {
            command,
            label: label.into(),
            reason: None,
            role_send: None,
        }
    }

    pub fn disabled(
        command: &'static str,
        label: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            command,
            label: label.into(),
            reason: Some(reason.into()),
            role_send: None,
        }
    }
    fn send_role(action: &'static str, target: i64, label: String) -> Self {
        Self {
            command: "send-role",
            label,
            reason: None,
            role_send: Some(RoleSend { action, target }),
        }
    }
}

pub struct Popup {
    pub query: String,
    pub selected: Option<usize>,
    pub choices: Vec<Choice>,
    pub scope: Option<Overlay>,
    /// An empty query lists only everyday commands; Ctrl+K (or typing) shows all.
    pub everyday: bool,
}

/// What a normal session needs; everything else is found by typing or Ctrl+K.
/// Sized to one compact (60×18) palette page.
const EVERYDAY: &[&str] = &[
    "provider", "model", "effort", "files", "new", "resume", "forms", "help",
];

impl Popup {
    pub fn argument(&self) -> Option<(&str, &str)> {
        let query = self
            .query
            .trim()
            .strip_prefix('/')
            .unwrap_or(self.query.trim());
        let (name, argument) = query.split_once(char::is_whitespace)?;
        let argument = argument.trim();
        (matches!(
            name,
            "lead"
                | "browser"
                | "model"
                | "effort"
                | "connect"
                | "formation"
                | "formation-save"
                | "optimize"
                | "compact"
                | "tools"
                | "mcp"
                | "form-profile"
                | "tool-setup"
                | "tool-plan"
                | "todo"
                | "todo-edit"
                | "todo-eager"
                | "usage-meter"
                | "usage-budget"
                | "rule-allow"
                | "rule-deny"
                | "rule-revoke"
        ) && !argument.is_empty())
        .then_some((name, argument))
    }

    pub fn candidates(&self) -> impl Iterator<Item = &Choice> {
        let query = self
            .query
            .trim()
            .strip_prefix('/')
            .unwrap_or(self.query.trim());
        let argument = self.argument().map(|(name, _)| name);
        let exact = self
            .choices
            .iter()
            .any(|choice| choice.command.eq_ignore_ascii_case(query));
        let everyday = self.everyday && self.scope.is_none() && query.is_empty();
        self.choices.iter().filter(move |choice| {
            if everyday && !EVERYDAY.contains(&choice.command) {
                return false;
            }
            if let Some(name) = argument {
                return choice.command == name;
            }
            if exact {
                return choice.command.eq_ignore_ascii_case(query);
            }
            let canonical = canonical_command(choice.command);
            if canonical != choice.command
                && self.choices.iter().any(|entry| entry.command == canonical)
            {
                return false;
            }
            // Match original identities and borrowed English descriptions.
            // Keep catalogue order stable without allocating search copies.
            query.split_whitespace().all(|term| {
                let matches = |text: &str| {
                    text.as_bytes()
                        .windows(term.len())
                        .any(|part| part.eq_ignore_ascii_case(term.as_bytes()))
                };
                matches(choice.command)
                    || matches(choice.label.as_str())
                    || search_terms(choice.command).is_some_and(|key| matches(key.text()))
                    || FORM_COMMANDS
                        .iter()
                        .any(|(name, alias)| *name == choice.command && matches(alias))
                    || crate::command_help::key(choice.command)
                        .is_some_and(|key| matches(key.text()))
            })
        })
    }
}

/// Slash commands that switch the lead partner's form without opening the
/// picker: the form name plus one element alias per form (`/water`…).
const FORM_COMMANDS: [(&str, &str); 9] = [
    ("eevee", "normal"),
    ("vaporeon", "water"),
    ("jolteon", "electric"),
    ("flareon", "fire"),
    ("espeon", "psychic"),
    ("umbreon", "dark"),
    ("leafeon", "grass"),
    ("glaceon", "ice"),
    ("sylveon", "fairy"),
];

const ROLE_FORM_COMMANDS: [&str; 9] = [
    "role-eevee",
    "role-vaporeon",
    "role-jolteon",
    "role-flareon",
    "role-espeon",
    "role-umbreon",
    "role-leafeon",
    "role-glaceon",
    "role-sylveon",
];

fn form_command_index(name: &str) -> Option<usize> {
    FORM_COMMANDS
        .iter()
        .position(|(form, alias)| name == *form || name == *alias)
}

fn canonical_command(command: &str) -> &str {
    if command == "connect" {
        return "provider";
    }
    FORM_COMMANDS
        .iter()
        .find_map(|(name, alias)| (*alias == command).then_some(*name))
        .unwrap_or(command)
}

fn search_terms(command: &str) -> Option<crate::messages::Message> {
    use crate::messages::Message;
    Some(match command {
        "provider" => Message::CmdSearchProvider,
        "files" => Message::CmdSearchFiles,
        "cancel-all" => Message::CmdSearchCancellation,
        "history" => Message::CmdSearchEvidence,
        _ => return None,
    })
}

// A direct action reuses the owning workspace's handler and permission gates.
// Selection-dependent entries only open their chooser when invoked elsewhere.
const DIRECT_ACTIONS: &[(&str, Overlay, &str, &str, bool)] = &[
    (
        "command-edit",
        Overlay::Execution,
        "command-edit",
        "Edit explicit local command",
        false,
    ),
    (
        "commit-edit",
        Overlay::Execution,
        "commit-edit",
        "Author a selected local Git commit; nothing committed",
        false,
    ),
    (
        "execute",
        Overlay::Execution,
        "execute",
        "Review exact prepared command; nothing executed yet",
        false,
    ),
    (
        "runs",
        Overlay::Execution,
        "runs",
        "Inspect retained local run history",
        false,
    ),
    (
        "run-details",
        Overlay::Execution,
        "run-details",
        "Inspect command identity and execution diagnostics",
        false,
    ),
    (
        "output-search",
        Overlay::Execution,
        "search",
        "Search local execution output literally",
        false,
    ),
    (
        "create-memory",
        Overlay::Memory,
        "create-memory",
        "Author a memory note",
        false,
    ),
    (
        "remember",
        Overlay::Memory,
        "remember",
        "Review saved next action as a memory",
        false,
    ),
    (
        "edit-memory",
        Overlay::Memory,
        "edit-memory",
        "Choose an approved memory to edit",
        true,
    ),
    (
        "select-memory",
        Overlay::Memory,
        "select-memory",
        "Choose memory for request context",
        true,
    ),
    (
        "delete-memory",
        Overlay::Memory,
        "delete-memory",
        "Choose memory for deletion review",
        true,
    ),
    (
        "memory-help",
        Overlay::Memory,
        "memory-help",
        "Inspect memory scope policy",
        false,
    ),
    (
        "export-json",
        Overlay::Handoff,
        "export-json",
        "Review JSON handoff export",
        false,
    ),
    (
        "export-markdown",
        Overlay::Handoff,
        "export-markdown",
        "Review Markdown handoff export",
        false,
    ),
    (
        "import-handoff",
        Overlay::Handoff,
        "import-handoff",
        "Read and review a local handoff",
        false,
    ),
    (
        "copy-decision",
        Overlay::Handoff,
        "copy-decision",
        "Choose an imported unverified decision to copy into editor",
        true,
    ),
    (
        "screenshot",
        Overlay::Sources,
        "screenshot",
        "Review one project PNG/JPEG screenshot attachment",
        false,
    ),
    (
        "screenshot-show",
        Overlay::Sources,
        "screenshot-show",
        "Inspect this partner's retained screenshot metadata",
        false,
    ),
    (
        "screenshot-remove",
        Overlay::Sources,
        "screenshot-remove",
        "Remove the selected screenshot from future requests",
        false,
    ),
    (
        "screenshot-purge",
        Overlay::Sources,
        "screenshot-purge",
        "Review purging locally retained screenshot bytes",
        false,
    ),
    (
        "screenshot-retry",
        Overlay::Sources,
        "screenshot-retry",
        "Retry only the exact failed screenshot storage operation",
        false,
    ),
    (
        "search",
        Overlay::Sources,
        "search",
        "Edit literal source filename filter",
        false,
    ),
    (
        "basket",
        Overlay::Sources,
        "basket",
        "Inspect source files / pinned context basket",
        false,
    ),
    (
        "range",
        Overlay::Sources,
        "range",
        "Choose a source file and exact line range",
        true,
    ),
    (
        "source-inspect",
        Overlay::Sources,
        "inspect",
        "Choose a source file to inspect",
        true,
    ),
    (
        "attach",
        Overlay::Sources,
        "attach",
        "Review source capture before attaching",
        true,
    ),
    (
        "assemble",
        Overlay::Sources,
        "assemble",
        "Inspect assembled source context",
        false,
    ),
    (
        "dispatch-preview",
        Overlay::Sources,
        "dispatch-preview",
        "Validate source context for provider dispatch",
        false,
    ),
    (
        "unpin",
        Overlay::Sources,
        "unpin",
        "Choose pinned source context to remove",
        true,
    ),
    (
        "source-purge",
        Overlay::Sources,
        "purge",
        "Choose captured source bytes for purge review",
        true,
    ),
];

const SPECIALIST_ACTIONS: &[(&str, &str, &str)] = &[
    (
        "edit-hypothesis",
        "Edit diagnosis hypothesis / explanation",
        "workflow-diagnosis",
    ),
    (
        "add-hypothesis",
        "Record diagnosis hypothesis",
        "workflow-diagnosis",
    ),
    (
        "next-hypothesis",
        "Choose next diagnosis hypothesis",
        "workflow-diagnosis",
    ),
    (
        "hypothesis-evidence",
        "Choose diagnosis evidence",
        "workflow-diagnosis",
    ),
    (
        "edit-contract",
        "Edit refactor behavior contract",
        "workflow-refactor",
    ),
    (
        "refactor-hotspot",
        "Choose bounded refactor source hotspot",
        "workflow-refactor",
    ),
    (
        "refactor-baseline",
        "Choose refactor baseline run",
        "workflow-refactor",
    ),
    (
        "fresh-baseline",
        "Review fresh refactor baseline handoff",
        "workflow-refactor",
    ),
    (
        "record-refactor",
        "Record refactor contract / hotspot / baseline",
        "workflow-refactor",
    ),
    (
        "refactor-post",
        "Choose post-change refactor run",
        "workflow-refactor",
    ),
    (
        "compare-refactor",
        "Compare refactor baseline / post-change",
        "workflow-refactor",
    ),
    (
        "open-baseline",
        "Inspect refactor baseline output",
        "workflow-refactor",
    ),
    (
        "open-post",
        "Inspect post-change refactor output",
        "workflow-refactor",
    ),
    (
        "next-criterion",
        "Choose review acceptance criterion",
        "workflow-review",
    ),
    ("edit-finding", "Edit review finding", "workflow-review"),
    (
        "edit-recommendation",
        "Edit review recommendation / resolution",
        "workflow-review",
    ),
    (
        "finding-evidence",
        "Choose review finding evidence",
        "workflow-review",
    ),
    (
        "record-finding",
        "Record actionable review finding",
        "workflow-review",
    ),
    (
        "next-finding",
        "Choose next recorded review finding",
        "workflow-review",
    ),
    (
        "criterion-evidence",
        "Choose acceptance criterion evidence",
        "workflow-review",
    ),
    (
        "resolve-finding",
        "Review resolving selected finding",
        "workflow-review",
    ),
    (
        "managed-review",
        "Review independent provider review request",
        "workflow-review",
    ),
    (
        "verdict-inconclusive",
        "Record inconclusive review verdict",
        "workflow-review",
    ),
    (
        "verdict-changes",
        "Review request-changes verdict",
        "workflow-review",
    ),
    (
        "verdict-accept",
        "Review acceptance verdict",
        "workflow-review",
    ),
    ("recipe-path", "Edit literal recipe path", "workflow-recipe"),
    (
        "load-recipe",
        "Read local recipe for review",
        "workflow-recipe",
    ),
    (
        "preview-recipe",
        "Review recipe proposal",
        "workflow-recipe",
    ),
    (
        "decision-criteria",
        "Review proposed decision criteria",
        "workflow-recipe",
    ),
    (
        "edit-criteria-proposal",
        "Edit proposed decision criteria",
        "workflow-recipe",
    ),
    (
        "confirm-decision-criteria",
        "Review applying decision criteria",
        "workflow-recipe",
    ),
    (
        "relay-decision",
        "Review decision handoff",
        "workflow-recipe",
    ),
];

impl App {
    pub fn command_choices(&self) -> Vec<Choice> {
        let mut choices = match self.overlay {
            Some(Overlay::Held) => self.held_command_choices(),
            Some(Overlay::Records) => self.record_command_choices(),
            Some(Overlay::Planning) => self.planning.command_choices(),
            Some(Overlay::Execution) => self.execution.command_choices(),
            Some(Overlay::Sources) => self.sources.command_choices(),
            Some(Overlay::Agents) => self.agents.command_choices(),
            Some(Overlay::Handoff) => self.handoff.command_choices(),
            Some(Overlay::Workflows) => self.workflow_command_choices(),
            Some(Overlay::Memory) => self.memory_command_choices(),
            Some(Overlay::Moves) => self.moves.command_choices(),
            Some(Overlay::Tasks) => vec![
                Choice::new("archive", "Archive selected task"),
                Choice::new("restore", "Restore selected task"),
                Choice::new("archived", "Show/hide archived tasks"),
                Choice::new("delete", "Review selected task deletion"),
                Choice::new("prune", "Review expired archived task deletion"),
            ],
            Some(Overlay::Criteria) => vec![
                Choice::new("criteria-edit", "Edit acceptance criteria"),
                Choice::new("criterion-toggle", "Check/uncheck selected criterion"),
            ],
            Some(Overlay::Party) => self.party_command_choices(),
            None if self.planning.busy() => self.planning.command_choices(),
            _ => Vec::new(),
        };
        choices.retain(|choice| {
            !matches!(
                choice.command,
                "provider"
                    | "connect"
                    | "new"
                    | "resume"
                    | "run"
                    | "history"
                    | "search"
                    | "inspect"
            ) && !DIRECT_ACTIONS
                .iter()
                .any(|(name, _, _, _, _)| *name == choice.command)
                && !SPECIALIST_ACTIONS
                    .iter()
                    .any(|(name, _, _)| *name == choice.command)
        });
        for (name, label) in [
            ("provider", "Connect or switch AI provider"),
            ("connect", "Provider connections; nothing sent"),
            ("model", "Choose model"),
            ("effort", "Reasoning level"),
            ("files", "Attach files"),
            ("tasks", "Saved tasks"),
            ("todo", "Todo steps that guide the next evolution"),
            ("bag", "Bag: Potions, Berries, TMs and held items"),
            (
                "usage",
                "Tokens and estimated cost: request, task, this launch",
            ),
            ("usage-meter", "Show or hide the status-row usage meter"),
            (
                "usage-budget",
                "One notice at a launch estimate in USD; never blocks",
            ),
            ("prices", "Reload user prices (usage.toml); estimates only"),
            ("rules", "Project approval rules: list, disable, revoke"),
            (
                "mcp",
                "Review unmanaged stdio MCP registration, connection and selected tools",
            ),
            (
                "form-profile",
                "Inspect, edit or disable neutral form behavior profiles",
            ),
            (
                "queue-cancel",
                "Return the queued next Send to the composer",
            ),
            (
                "rule-allow",
                "Allow requests like the one under review (N = keep N args, launch = until exit)",
            ),
            (
                "rule-deny",
                "Always deny requests like the one under review",
            ),
            ("rule-revoke", "Revoke a rule by id"),
            ("berry", "Make an attachment one-shot for the next Send"),
            ("learn-move", "Learn the repeated request Eevee proposed"),
            (
                "learn-dismiss",
                "Don't offer that repeated request as a move",
            ),
            (
                "evolution-preview",
                "Explain next evolution and operation; nothing sent",
            ),
            ("forms", "Choose evolution (specialist form)"),
            (
                "browser",
                "Preview a local web app or read web documentation in Chromium",
            ),
            ("help", "Keys and how to use Eevee"),
            (
                "response",
                "Read continuous response / inspect pending request",
            ),
            ("approvals", "Focus oldest pending approval or question"),
            ("new", "Start a new session"),
            ("resume", "Open a saved session"),
            (
                "chat-new",
                "Reset local native conversation; keep draft and journal",
            ),
            ("cancel-all", "Review cancellation of all owned work"),
            (
                "context-compare",
                "Compare exact context selection bytes for this turn",
            ),
            (
                "park-draft",
                "Park the exact Request locally without sending",
            ),
            ("drafts", "Inspect, restore or discard parked unsent drafts"),
            (
                "external-edit",
                "Review external plaintext Request editing; never sends",
            ),
            (
                "optimize",
                "Preview ranked context under a local token budget",
            ),
            (
                "compact",
                "Preview an evidence-linked local continuation ledger",
            ),
            (
                "context-apply",
                "Apply the reviewed context packet; nothing sent",
            ),
            (
                "context-cancel",
                "Cancel the context preview; nothing changed",
            ),
            ("context-clear", "Clear the applied local context packet"),
            (
                "context-cache-retry",
                "Retry only the failed local cache operation",
            ),
            (
                "context-cache-discard",
                "Discard the failed local cache operation",
            ),
            (
                "context-cache-purge",
                "Purge the local revision and token cache",
            ),
            (
                "remember-source",
                "Adopt the selected capture as a reviewed memory note",
            ),
            ("receipts", "Inspect retained outgoing request receipts"),
            (
                "tools",
                "Inspect tool availability, builds and optional catalog aliases",
            ),
            ("tool-setup", "Review explicit local tool catalog setup"),
            ("tool-clear", "Clear outgoing tool schema selection"),
            ("tool-plan", "Inspect or author a typed local tool plan"),
            ("plan-start", "Preview starting the exact staged plan"),
            (
                "plan-resume",
                "Preview safely resuming failed/unstarted nodes",
            ),
            ("plan-cancel", "Cancel plan admission and queued nodes"),
            (
                "plan-reconcile",
                "Reconcile unknown outcomes with durable run evidence",
            ),
            (
                "plan-serial",
                "Preview an actual all-read serial comparison",
            ),
            (
                "plan-history",
                "Inspect retained plans without execution authority",
            ),
            (
                "impact-checks",
                "Recommend impact-directed verification checks",
            ),
            (
                "stage-impact-plan",
                "Stage recommended checks without execution",
            ),
            ("artifacts", "Inspect owned immutable tool output"),
            ("artifact-search", "Search retained tool output"),
            ("artifact-locations", "Inspect retained failure locations"),
            (
                "session-new",
                "Advanced: review exact fresh-session payload",
            ),
            (
                "session-resume",
                "Advanced: review exact owned-session payload",
            ),
            ("reset", "Fresh local task; keep old task and drafts"),
            ("init", "Draft project guide request; review before sending"),
            ("role", "Choose Plan / Implement / Review role"),
            ("back-form", "Return to the previous form (Backspace)"),
            (
                "suggestion-dismiss",
                "Dismiss this task's current suggestion; no work",
            ),
            ("carry-over", "Reopen the last form carry-over; no work"),
            (
                "journey",
                "Inspect canonical request steps and route disclosures",
            ),
            ("party", "Party roster"),
            (
                "formation",
                "Load / map a saved party formation; no work starts",
            ),
            (
                "formation-save",
                "Review saving current forms and request drafts as a new formation file",
            ),
            ("move", "This partner's four quick moves; nothing executed"),
            (
                "move-library",
                "All learned moves (up to 32); Enter opens ordinary use review",
            ),
            ("teach-move", "Review teaching the current approved action"),
            (
                "move-import",
                "Import a portable TM file; review local learning",
            ),
            ("move-export", "Review exporting a move to a new TM file"),
            (
                "move-reminder",
                "Forgotten and postponed moves for this partner/form",
            ),
            (
                "move-details",
                "Inspect selected move steps, usage and local actions",
            ),
            ("move-retry", "Retry the exact failed local move operation"),
            (
                "move-discard",
                "Review discarding an unsaved move operation",
            ),
            ("nickname", "Edit a local-only partner nickname"),
            (
                "lead",
                "Front a partner: /lead <name> or pick in the roster",
            ),
            ("party-board", "Working partners and owned requests"),
            ("release-partner", "Review releasing an idle partner"),
            ("run", "Inspect local execution evidence; never execute"),
            ("rerun", "Rerun with Jolteon (new approval)"),
            ("history", "Provider history / journal evidence"),
            ("project-search", "Search retained facts in this project"),
            ("landmarks", "Named retained-response landmarks"),
            (
                "retained-responses",
                "Inspect durable responses and add landmarks",
            ),
            (
                "journal-discard",
                "Review exact failed observation writes after terminal",
            ),
            ("handoff", "Portable task handoff"),
            ("goal", "Edit goal"),
            ("criteria", "Acceptance criteria"),
            ("criteria-edit", "Edit acceptance criteria"),
            ("todo-adopt", "Adopt the inspected current todo revision"),
            ("todo-edit", "Edit proposed todo JSON steps"),
            (
                "todo-eager",
                "Native phased todo prelude on|off (default on)",
            ),
            ("next", "Edit next action"),
            ("complete", "Review task completion"),
            ("diff", "Repository diff / change evidence"),
            ("inspect", "Task and storage details"),
            ("companion", "Show companion"),
            ("preview", "Local role preview"),
            ("reduced-motion", "Toggle persistent reduced motion"),
            (
                "auto-approve",
                "Run agent file changes and commands automatically (saved preference)",
            ),
            (
                "auto-approve-off",
                "Ask before agent file changes and commands (saved preference)",
            ),
            ("motion-off", "Keep all motion static, persistently"),
            ("motion-on", "Allow optional motion, persistently"),
            ("density", "Toggle compact / comfortable text density"),
            ("density-compact", "Use compact text density, persistently"),
            (
                "density-comfortable",
                "Use comfortable text density, persistently",
            ),
            ("layout", "Toggle linear layout"),
            ("images", "Evolution artwork setup"),
            ("workflows", "Specialist workflows"),
            (
                "recipe-save",
                "Author and review a portable workflow from reviewed work",
            ),
            ("memory", "Approved memories"),
            ("refresh", "Refresh repository inspection"),
            ("storage-retry", "Retry failed storage"),
            ("verbose", "Toggle brief / full explanations"),
            ("quit", "Leave Eevee"),
            ("task-new", "Create local task"),
            ("update", "Review an application update; no replacement yet"),
            (
                "rollback",
                "Review a retained package and proven data compatibility",
            ),
        ] {
            if !choices.iter().any(|choice| choice.command == name) {
                choices.push(Choice::new(name, label));
            }
        }
        for (name, _, _, label, _) in DIRECT_ACTIONS {
            choices.push(Choice::new(name, *label));
        }
        for (name, label, _) in SPECIALIST_ACTIONS {
            choices.push(Choice::new(name, *label));
        }
        for (name, label) in [
            (
                "diagnostic",
                "Review a diagnostic run handoff from the specialist desk",
            ),
            (
                "specialist-fix",
                "Review a source-fix handoff from the specialist desk",
            ),
            ("refresh-evidence", "Refresh specialist evidence"),
            ("next-link", "Choose next specialist evidence link"),
            ("open-link", "Open selected specialist evidence link"),
        ] {
            if !choices.iter().any(|choice| choice.command == name) {
                choices.push(Choice::new(name, label));
            }
        }
        // Named form switches keep the picker's persisted SelectForm path.
        // Element aliases (`/water`…) are their own commands so typed input
        // resolves exactly like a form name.
        for (index, (name, alias)) in FORM_COMMANDS.iter().enumerate() {
            if !choices.iter().any(|choice| choice.command == *name) {
                choices.push(Choice::new(
                    name,
                    format!("Switch to {} form", crate::domain::FORMS[index].name),
                ));
            }
            if !choices.iter().any(|choice| choice.command == *alias) {
                choices.push(Choice::new(
                    alias,
                    format!("{} alias for /{name}", crate::domain::FORMS[index].element),
                ));
            }
        }
        for choice in self
            .planning
            .command_choices()
            .into_iter()
            .filter(|choice| {
                choice.command.starts_with("provider-")
                    || choice.command.starts_with("role-")
                    || matches!(
                        choice.command,
                        "sessions" | "paths" | "models-refresh" | "decision"
                    )
            })
        {
            if !choices
                .iter()
                .any(|existing| existing.command == choice.command)
            {
                choices.push(choice);
            }
        }
        for choice in self
            .workflow_command_choices()
            .into_iter()
            .filter(|choice| choice.command.starts_with("workflow-"))
        {
            if !choices
                .iter()
                .any(|existing| existing.command == choice.command)
            {
                choices.push(choice);
            }
        }
        if self.overlay == Some(Overlay::Forms) {
            for (index, name) in ROLE_FORM_COMMANDS.iter().enumerate() {
                choices.push(Choice::new(
                    name,
                    format!("Choose {}", crate::domain::FORMS[index].name),
                ));
            }
        }
        for choice in self.record_command_choices() {
            if !choices
                .iter()
                .any(|existing| existing.command == choice.command)
            {
                choices.push(choice);
            }
        }
        for choice in self.held_command_choices() {
            if !choices
                .iter()
                .any(|existing| existing.command == choice.command)
            {
                choices.push(choice);
            }
        }
        choices
    }

    pub(crate) fn command_disabled_reason(&self, name: &str) -> Option<String> {
        if name == "quit" {
            return None;
        }
        if self.transitioning
            || self.quit_after_save
            || self.reset_after_save
            || self.task_switch_after_save.is_some()
            || self.confirmation.is_some()
        {
            return Some("Finish the current confirmation or storage operation first.".into());
        }
        if self.recipe_export_busy()
            && !matches!(
                name,
                "quit"
                    | "help"
                    | "close"
                    | "verbose"
                    | "density"
                    | "density-compact"
                    | "density-comfortable"
                    | "reduced-motion"
                    | "motion-off"
                    | "motion-on"
            )
        {
            return Some(
                (crate::messages::Message::RecipeAuthoringBusy)
                    .text()
                    .into(),
            );
        }
        if (self.sources.confirmation.is_some()
            || self.execution.confirmation.is_some()
            || self.agents.preview
            || self.agents.auth_preview.is_some())
            && !matches!(
                name,
                "close"
                    | "cancel"
                    | "deny"
                    | "quit"
                    | "verbose"
                    | "auto-approve"
                    | "auto-approve-off"
            )
        {
            return Some(
                "Resolve the visible neutral review before opening another action.".into(),
            );
        }
        if (self.width < 60 || self.height < 18)
            && !matches!(
                name,
                "quit"
                    | "cancel"
                    | "cancel-all"
                    | "approvals"
                    | "party-board"
                    | "close"
                    | "storage-retry"
                    | "verbose"
            )
        {
            return Some("Enlarge the terminal to review this action.".into());
        }
        if name == "browser" && (self.overlay.is_some() || self.approval_count() > 0) {
            return Some(
                "Return to the workspace and resolve pending reviews before browsing.".into(),
            );
        }
        if name == "suggestion-dismiss" && self.visible_suggestion().is_none() {
            return Some("No visible suggestion to dismiss.".into());
        }
        if name == "carry-over" && self.last_carry_over().is_none() {
            return Some("No form carry-over yet; switch forms first.".into());
        }
        if name == "journal-discard" {
            return self.planning.journal_discard_reason();
        }
        if name == "storage-retry"
            && !matches!(self.storage, StorageState::Failed(_))
            && !self.planning_storage_failed()
        {
            return Some("No failed task save to retry.".into());
        }
        if name == "archive" && self.show_archived {
            return Some("This task is already archived; use /restore.".into());
        }
        if name == "restore" && !self.show_archived {
            return Some("Choose the archived task view before restoring a task.".into());
        }
        if (self.planning_any_busy() || self.execution_any_busy())
            && matches!(
                name,
                "archive"
                    | "restore"
                    | "delete"
                    | "prune"
                    | "complete"
                    | "criterion-toggle"
                    | "criteria-edit"
                    | "goal"
                    | "next"
            )
        {
            return Some("Finish owned work before changing committed task facts or task ownership; your draft is kept.".into());
        }
        if name == "complete"
            && (self.complete
                || self.criteria.is_empty()
                || self.criteria.iter().any(|criterion| !criterion.met))
        {
            return Some("Completion requires an open task with every nonempty acceptance criterion checked.".into());
        }
        if (matches!(
            name,
            "workflow-diagnosis" | "workflow-refactor" | "workflow-review" | "workflow-recipe"
        ) || SPECIALIST_ACTIONS
            .iter()
            .any(|(command, _, _)| *command == name))
            && !self
                .workflow_command_choices()
                .iter()
                .any(|choice| choice.command == "workflow-diagnosis")
        {
            return Some(
                "Finish or close the current specialist editor, evidence chooser, or review first."
                    .into(),
            );
        }
        let local_preview_choice = self.planning.preview.is_some()
            && (matches!(name, "model" | "effort" | "role" | "chat-new")
                || name.starts_with("role-")
                || name.starts_with("provider-"));
        let local_picker_refresh = name == "models-refresh"
            && self.planning.picker.is_some()
            && !self.planning.busy_except_picker();
        let local_callback_denial = name == "deny" && self.current_callback_command_deniable();
        if self.planning.busy()
            && !local_preview_choice
            && !local_picker_refresh
            && !local_callback_denial
            && !matches!(
                name,
                "cancel"
                    | "quit"
                    | "provider"
                    | "connect"
                    | "response"
                    | "runs"
                    | "receipts"
                    | "artifacts"
                    | "screenshot-show"
                    | "screenshot-retry"
                    | "project-search"
                    | "retained-responses"
                    | "landmarks"
                    | "park-draft"
                    | "drafts"
                    | "artifact-search"
                    | "artifact-locations"
                    | "run-details"
                    | "answer"
                    | "answers-review"
                    | "verbose"
                    | "reduced-motion"
                    | "motion-off"
                    | "auto-approve"
                    | "auto-approve-off"
                    | "motion-on"
                    | "density"
                    | "density-compact"
                    | "density-comfortable"
                    | "reset"
                    | "lead"
                    | "party"
                    | "eevee"
                    | "normal"
                    | "party-board"
                    | "release-partner"
                    | "approvals"
                    | "cancel-all"
                    | "run"
                    | "files"
                    | "tasks"
                    | "resume"
                    | "help"
                    | "history"
                    | "provider-journal"
                    | "journal-retry"
                    | "journal-discard"
                    | "journal-close"
                    | "storage-retry"
            )
        {
            return Some("Finish or cancel the active provider request first.".into());
        }
        if name == "init" && self.execution_any_pending() {
            return Some(
                "Finish or cancel the local command before preparing an initialization request."
                    .into(),
            );
        }
        if matches!(
            name,
            "session-new" | "session-resume" | "task-new" | "archive" | "restore"
        ) && (!matches!(self.storage, StorageState::Saved)
            || self.save_requested
            || self.sources.persistence_pending()
            || self.sources.store_failed)
        {
            return Some("Wait for saved task/context acknowledgement, or retry storage.".into());
        }
        if self.execution_any_pending()
            && matches!(
                name,
                "new" | "task-new" | "archive" | "restore" | "delete" | "prune"
            )
        {
            return Some(
                "Finish or cancel the active local command before changing task ownership.".into(),
            );
        }
        if matches!(name, "new" | "resume") {
            return None;
        }
        if (matches!(name, "model" | "effort" | "models-refresh")
            || name.starts_with("provider-")
            || matches!(name, "role-plan" | "role-implement" | "role-review"))
            && self.execution.busy()
            && self.command_owner() == Some(self.lead.id)
        {
            return Some("Finish or cancel the active local command first.".into());
        }
        if name == "session-resume"
            && (self.planning.operation == crate::providers::Operation::Review
                || self.planning.thread_id.is_none())
        {
            return Some(
                "This provider/role has no owned resumable session; choose /session-new.".into(),
            );
        }
        if matches!(name, "session-new" | "session-resume" | "sessions") && self.task_id <= 0 {
            return Some("Create /task-new or save a local task before inspecting or submitting provider work.".into());
        }
        if matches!(name, "session-new" | "session-resume") && self.goal.trim().is_empty() {
            return Some("Save a nonempty goal before preparing a provider prompt.".into());
        }
        let planning_name = match name {
            "session-new" => "new",
            "session-resume" => "resume",
            _ => name,
        };
        if self.planning.needs_saved_command(planning_name)
            && !matches!(name, "role-plan" | "role-implement" | "role-review")
            && !self.planning_input_ready()
        {
            return Some("Save task/context first and wait for storage acknowledgement; no request was prepared.".into());
        }
        if name == "chat-new" {
            return self.planning.command_choices().into_iter()
                .find(|choice| choice.command == name)
                .map_or_else(
                    || Some("Finish the current provider interaction before resetting local conversation.".into()),
                    |choice| choice.reason,
                );
        }
        if self.role_owner(name).is_none()
            && let Some((_, overlay, local, _, selection)) = DIRECT_ACTIONS
                .iter()
                .find(|(command, _, _, _, _)| *command == name)
        {
            if *selection && self.overlay != Some(*overlay) {
                return None;
            }
            if *overlay == Overlay::Sources
                && self.overlay != Some(Overlay::Sources)
                && matches!(
                    *local,
                    "search"
                        | "basket"
                        | "assemble"
                        | "dispatch-preview"
                        | "screenshot"
                        | "screenshot-show"
                        | "screenshot-retry"
                        | "screenshot-remove"
                        | "screenshot-purge"
                )
                && self.sources.editor.is_none()
                && self.sources.confirmation.is_none()
                && !self.sources.store_failed
            {
                return None;
            }
            let choices = match overlay {
                Overlay::Execution => self.execution.command_choices(),
                Overlay::Sources => self.sources.command_choices(),
                Overlay::Handoff => self.handoff.command_choices(),
                Overlay::Memory
                    if self.memory_loading && matches!(*local, "create-memory" | "remember") =>
                {
                    return None;
                }
                Overlay::Memory => self.memory_command_choices(),
                _ => Vec::new(),
            };
            return choices.into_iter().find(|choice| choice.command == *local)
                .map_or_else(
                    || Some("Finish the current workspace editor, storage operation, or review first.".into()),
                    |choice| choice.reason,
                );
        }
        self.role_owner(name).map(|owner| {
            let form = crate::domain::FORMS[owner].name;
            format!(
                "{form} {} Choose Switch to {form}; nothing was started.",
                if owner == 2 {
                    "runs commands."
                } else {
                    "edits source."
                }
            )
        })
    }

    /// Local command authoring belongs to Jolteon. Project context and guarded
    /// file coding are available in every form; form choice is not permission.
    fn role_owner(&self, name: &str) -> Option<usize> {
        match name {
            "command-edit" if self.form() != 2 => Some(2),
            _ => None,
        }
    }

    /// An out-of-role action offers a non-replaying switch and reference-only
    /// relays to idle partners already in that owning form (PT10).
    fn offer_owner(&mut self, name: &str) {
        if let Some(owner) = self.role_owner(name)
            && self
                .command_disabled_reason(FORM_COMMANDS[owner].0)
                .is_none()
        {
            let action = match name {
                "command-edit" => "command-edit",
                _ => return,
            };
            let mut choices = vec![Choice::new(
                FORM_COMMANDS[owner].0,
                format!("Switch to {}", crate::domain::FORMS[owner].name),
            )];
            for partner in self.partners() {
                if partner.id == self.lead().id
                    || partner.form != owner
                    || self.partner_busy(partner.id)
                {
                    continue;
                }
                let mut choice = Choice::send_role(
                    action,
                    partner.id,
                    format!(
                        "Send to {} ({})",
                        Self::partner_label(&partner),
                        crate::domain::FORMS[owner].name
                    ),
                );
                if self.task_id <= 0 || self.complete {
                    choice.reason =
                        Some("Save an open task before sending role references.".into());
                }
                choices.push(choice);
            }
            self.command_popup = Some(Popup {
                query: String::new(),
                selected: Some(0),
                choices,
                scope: self.overlay,
                everyday: false,
            });
        }
    }

    pub(super) fn open_commands(&mut self) {
        if self.formation_inspector_active() || self.held_inspection_active() {
            return;
        }
        self.updates.leave();
        self.external_editor.leave();
        self.parked_drafts.invalidate();
        self.workflow.authoring.invalidate();
        self.moves.invalidate_review();
        self.sources.invalidate_screenshot_exposure();
        self.execution.invalidate_review_exposure();
        self.invalidate_held_review();
        self.command_popup = Some(Popup {
            query: String::new(),
            selected: None,
            choices: self.command_choices(),
            scope: self.overlay,
            everyday: true,
        });
    }
    pub(super) fn command_popup_key(&mut self, key: KeyEvent) -> bool {
        if key.kind != KeyEventKind::Press {
            return false;
        }
        if key.code == KeyCode::Char('k') && key.modifiers == KeyModifiers::CONTROL {
            // First Ctrl+K reveals every command; a second reopens the palette.
            if let Some(popup) = self.command_popup.as_mut().filter(|popup| popup.everyday) {
                popup.everyday = false;
                popup.selected = None;
            } else {
                self.open_commands();
            }
            return true;
        }
        let backspace = key.code == KeyCode::Char('h') && key.modifiers == KeyModifiers::CONTROL;
        if !backspace
            && key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
        {
            return false;
        }
        let popup = self.command_popup.as_mut().expect("open command popup");
        match if backspace {
            KeyCode::Backspace
        } else {
            key.code
        } {
            KeyCode::Esc => {
                self.command_popup = None;
            }
            KeyCode::Up | KeyCode::BackTab => {
                popup.selected = match popup.selected {
                    Some(index) => Some(index.saturating_sub(1)),
                    None => popup.candidates().count().checked_sub(1),
                };
            }
            KeyCode::Down | KeyCode::Tab => {
                let count = popup.candidates().count();
                popup.selected = (count > 0)
                    .then(|| popup.selected.map_or(0, |index| (index + 1).min(count - 1)));
            }
            KeyCode::Home => popup.selected = (popup.candidates().count() > 0).then_some(0),
            KeyCode::End => popup.selected = popup.candidates().count().checked_sub(1),
            KeyCode::Backspace => {
                let Some((start, _)) = popup.query.grapheme_indices(true).next_back() else {
                    self.command_popup = None;
                    return true;
                };
                popup.query.truncate(start);
                popup.selected =
                    (!popup.query.is_empty() && popup.candidates().next().is_some()).then_some(0);
            }
            KeyCode::Char(character) if super::safe_character(character) => {
                popup.query.push(character);
                let matched = popup.candidates().next().is_some();
                popup.selected = matched.then_some(0);
            }
            KeyCode::Enter => {
                if popup.scope != self.overlay {
                    popup.selected = None;
                    self.notice = "The workspace changed while commands were open. Reopen / commands before choosing an action.".into();
                    return true;
                }
                // A literal argument owns dispatch even if its words also match
                // a catalogue label (for example, a partner named "partner").
                let query = popup
                    .query
                    .trim()
                    .strip_prefix('/')
                    .unwrap_or(popup.query.trim());
                if popup.argument().is_some() {
                    let query = query.to_owned();
                    return self.command_with_argument(&query);
                }
                let choice = popup
                    .selected
                    .and_then(|index| popup.candidates().nth(index))
                    .cloned();
                let Some(choice) = choice else {
                    let query = popup.query.clone();
                    return self.command_with_argument(&query);
                };
                if let Some(reason) = choice
                    .reason
                    .or_else(|| self.command_disabled_reason(choice.command))
                {
                    self.notice = reason;
                    self.offer_owner(choice.command);
                    return true;
                }
                if let Some(send) = choice.role_send {
                    self.command_popup = None;
                    if let Err(error) = self.stage_role_action(send.action, send.target) {
                        self.notice = error;
                    }
                    return true;
                }
                let name = choice.command;
                self.command_popup = None;
                self.command(name);
            }
            _ => return false,
        }
        true
    }

    /// Literal local arguments share the same selection and permission gates
    /// as their corresponding interactive controls.
    pub(super) fn command_with_argument(&mut self, query: &str) -> bool {
        let query = query.trim().strip_prefix('/').unwrap_or(query.trim());
        let (name, argument) = match query.split_once(char::is_whitespace) {
            Some((name, argument)) => (name, argument.trim()),
            None => (query, ""),
        };
        if name == "browser" {
            if let Some(reason) = self.command_disabled_reason(name) {
                self.notice = reason;
            } else {
                self.browser = Some(super::browser::Panel::new(argument));
            }
            self.command_popup = None;
            return true;
        }
        if name == "mcp" {
            return self.mcp_command(argument);
        }
        if name == "form-profile" {
            self.command_popup = None;
            return self.form_profile_command(argument);
        }
        if self.progress_command(name, argument) {
            return true;
        }
        if matches!(name, "rule-allow" | "rule-deny" | "rule-revoke") {
            self.command_popup = None;
            return self.rules_command(name, argument);
        }
        if matches!(name, "usage-meter" | "usage-budget") {
            self.command_popup = None;
            return self.usage_command(name, (!argument.is_empty()).then_some(argument));
        }
        if matches!(name, "project-search" | "landmarks" | "retained-responses") {
            self.command_popup = None;
            return self.retained_command(name, argument);
        }
        if name == "tool-plan" {
            self.command_popup = None;
            return self.tool_plan_command(query);
        }
        if matches!(name, "optimize" | "compact" | "tools" | "tool-setup") {
            if let Some(reason) = self.command_disabled_reason(name) {
                self.notice = reason;
                self.offer_owner(name);
                return true;
            }
            return self.command(query);
        }
        if self.formation_command(name, argument) {
            return true;
        }
        if name == "lead" {
            self.command_popup = None;
            return self.lead_command(argument);
        }
        if name == "release-partner" {
            self.command_popup = None;
            return self.release_partner_command(argument);
        }
        if name == "connect" && !argument.is_empty() {
            if let Some(reason) = self.command_disabled_reason(name) {
                self.notice = reason;
                return true;
            }
            let agent = crate::providers::Agent::ALL.into_iter().find(|agent| {
                argument == agent.command()
                    || agent.command().strip_prefix("provider-") == Some(argument)
            });
            let Some(agent) = agent else {
                self.notice = "Choose OpenAI family: /connect openai. Exact methods: chatgpt (account), provider-openai (API key), compatible (custom), codex (advanced CLI); or claude, opencode, gemini, devin, anthropic, google. Nothing changed.".into();
                return true;
            };
            if !self.authentication_ready() {
                self.notice = "Finish or retry task/context/journal saves and active work before connection setup. Your request is kept; nothing sent.".into();
                return true;
            }
            self.command_popup = None;
            if self.editing {
                self.pending_request = None;
                self.retain_action_editor();
            }
            self.open_overlay(Overlay::Agents);
            self.agents.active = self.planning.agent.index();
            if argument == "openai" {
                self.agents.begin_openai_family();
            } else {
                self.agents.begin_connection(agent);
            }
            return true;
        }
        if matches!(name, "model" | "effort") && !argument.is_empty() {
            if let Some(reason) = self.command_disabled_reason(name) {
                self.notice = reason;
                return true;
            }
            self.command_popup = None;
            if self.editing {
                self.pending_request = None;
                self.retain_action_editor();
            }
            self.open_overlay(Overlay::Planning);
            if self.overlay != Some(Overlay::Planning) {
                return true;
            }
            let accepted = if name == "model" {
                self.planning.select_model_id(argument)
            } else {
                self.planning.select_effort_value(argument)
            };
            if !accepted
                || (self.planning.picker.is_none() && self.planning.selection_change.is_none())
            {
                self.close_overlay();
            }
            self.notice.clone_from(&self.planning.notice);
            return true;
        }
        false
    }

    pub fn command(&mut self, name: &str) -> bool {
        if name == "quit" {
            self.request_quit();
            return true;
        }
        if (self.formation_inspector_active() || self.held_inspection_active())
            && !matches!(name, "cancel" | "cancel-all" | "quit")
        {
            self.notice = (crate::messages::Message::FormationReadonly).text().into();
            return true;
        }
        if let Some(reason) = self.command_disabled_reason(name) {
            self.notice = reason;
            self.offer_owner(name);
            return true;
        }
        self.command_popup = None;
        if name == "browser" {
            self.browser = Some(super::browser::Panel::new(""));
            return true;
        }
        if name == "mcp" {
            return self.mcp_command("");
        }
        if name == "form-profile" {
            return self.form_profile_command("");
        }
        if self.progress_command(name, "") {
            return true;
        }
        if self.retained_command(name, "") {
            return true;
        }
        if self.parked_draft_command(name) {
            return true;
        }
        if self.context_tool_command(name) {
            return true;
        }
        if matches!(name, "cancel" | "cancel-all") {
            self.workflow.authoring.invalidate();
        }
        if name == "recipe-save" {
            self.recipe_save();
            return true;
        }
        if self.motion_command(name) {
            return true;
        }
        if self.auto_approve_command(name) {
            return true;
        }
        if self.density_command(name) {
            return true;
        }
        if self.formation_command(name, "") {
            return true;
        }
        if self.held_command(name) {
            return true;
        }
        if self.record_command(name) {
            return true;
        }
        if name == "deny" && self.current_callback_command_deniable() {
            self.move_run_denied();
            self.execution.command("deny");
            self.refresh_approvals();
            if self.overlay == Some(Overlay::Execution) && !self.execution.visible() {
                self.close_overlay();
            }
            return true;
        }
        if name == "deny"
            && self.overlay == Some(Overlay::Execution)
            && matches!(
                self.execution.confirmation,
                Some(super::execution::Confirmation::Approval)
            )
        {
            self.move_run_denied();
        }
        if matches!(
            name,
            "move"
                | "move-library"
                | "teach-move"
                | "move-import"
                | "move-export"
                | "move-reminder"
                | "move-details"
                | "move-retry"
                | "move-discard"
        ) || self.overlay == Some(Overlay::Moves) && name.starts_with("move-")
        {
            return self.move_command(name);
        }
        match name {
            "journal-discard" => {
                self.request_journal_discard();
                return true;
            }
            "approvals" => {
                self.focus_approvals();
                return true;
            }
            "cancel-all" => {
                self.request_cancel_all();
                return true;
            }
            "cancel" => {
                self.cancel_lead();
                return true;
            }
            "party-board" => {
                self.open_party_board();
                return true;
            }
            "release-partner" => {
                self.request_partner_release();
                return true;
            }
            _ => {}
        }
        if name == "journey" {
            self.open_overlay(Overlay::Journey);
            return true;
        }
        if self.usage_command(name, None) || self.rules_command(name, "") {
            return true;
        }
        if name == "queue-cancel" {
            return self.queue_cancel();
        }
        match name {
            "bag" | "berry" => {
                self.open_bag();
                return true;
            }
            "learn-move" => {
                self.learn_proposed_move();
                return true;
            }
            "learn-dismiss" => {
                self.dismiss_proposed_move();
                return true;
            }
            _ => {}
        }
        if name == "evolution-preview" {
            self.open_evolution_preview();
            return true;
        }
        if name == "carry-over" {
            // A display-only action must not retain/hide the Request editor.
            self.reopen_carry_over();
            return true;
        }
        if name == "suggestion-dismiss" {
            self.dismiss_suggestion();
            return true;
        }
        if name == "nickname" {
            let partner = if self.overlay == Some(Overlay::Party) {
                self.partners()
                    .get(self.selected)
                    .map_or(self.lead().id, |p| p.id)
            } else {
                self.lead().id
            };
            self.open_nickname(partner);
            return true;
        }
        if name == "new" {
            self.request_navigation(super::execution::Action::ResetTask);
            return true;
        }
        if name == "resume" {
            if self.editing {
                self.pending_request = None;
                self.retain_action_editor();
            }
            self.open_overlay(Overlay::Tasks);
            return true;
        }
        if name == "chat-new" {
            self.pending_request = None;
            self.pending_request_owner = None;
            return self.planning_command(name);
        }
        if name == "role" {
            // This is a local chooser, not a provider workspace or request.
            // Keep the invoking editor alive so Back needs no extra drawer.
            self.command_popup = Some(Popup {
                query: String::new(),
                selected: None,
                choices: self
                    .planning
                    .command_choices()
                    .into_iter()
                    .filter(|choice| {
                        matches!(
                            choice.command,
                            "role-plan" | "role-implement" | "role-review"
                        )
                    })
                    .collect(),
                scope: self.overlay,
                everyday: false,
            });
            return true;
        }
        if name == "reset" {
            self.confirmation_reviewed = false;
            self.confirmation = Some(super::Confirmation {
                kind: super::ConfirmationKind::ResetTask,
                destructive: false,
            });
            return true;
        }
        if name == "init" {
            self.prepare_init();
            return true;
        }
        if matches!(name, "eevee" | "normal" | "role-eevee") && self.planning.busy() {
            self.request_return_to_eevee();
            return true;
        }
        if self.editing && name != "quit" {
            self.pending_request = None;
            // Opening an action retains the actual draft without applying it.
            self.retain_action_editor();
        }
        if let Some((_, overlay, local, _, selection)) = DIRECT_ACTIONS
            .iter()
            .find(|(command, _, _, _, _)| *command == name)
        {
            if matches!(*local, "command-edit" | "commit-edit") {
                self.execution.open(self.task_id);
                if let Some(action) = self.execution.command(local) {
                    self.apply_execution_action(action);
                }
                if *local == "commit-edit"
                    && self.editing
                    && self.editor_field == crate::store::EditorField::Command
                {
                    if self.input.is_empty() && self.command.is_empty() {
                        self.input = "{\"selected_commit\":[],\"message\":\"\"}".into();
                        self.cursor = self.input.len();
                        self.changed_task();
                    }
                    self.notice = "Selected commit JSON: {\"selected_commit\":[\"path\"],\"message\":\"exact message\"}. Existing command/draft is retained. Enter saves locally; /execute prepares a separate exact review.".into();
                }
                return true;
            }
            if self.overlay != Some(*overlay) && !*selection {
                self.direct_sheet_return = Some((self.task_id, self.lead.id, *overlay));
            }
            let selecting = *selection && self.overlay != Some(*overlay);
            if *overlay == Overlay::Sources
                && matches!(
                    *local,
                    "screenshot"
                        | "screenshot-show"
                        | "screenshot-remove"
                        | "screenshot-purge"
                        | "screenshot-retry"
                )
            {
                self.open_context_sources();
            } else {
                self.open_overlay(*overlay);
            }
            if selecting {
                if *overlay == Overlay::Sources && matches!(*local, "inspect" | "attach" | "range")
                {
                    // The source footer already offers Enter/r;
                    // these actions do not need a second command invocation.
                    self.notice.clear();
                } else {
                    self.notice = "Choose the exact item on this surface, then invoke the action again. Nothing applied or sent.".into();
                }
                return true;
            }
            return match overlay {
                Overlay::Execution => {
                    if let Some(action) = self.execution.command(local) {
                        self.apply_execution_action(action);
                    }
                    true
                }
                Overlay::Sources => {
                    if self.sources.busy()
                        && matches!(
                            *local,
                            "search"
                                | "basket"
                                | "assemble"
                                | "dispatch-preview"
                                | "screenshot"
                                | "screenshot-show"
                                | "screenshot-retry"
                                | "screenshot-remove"
                                | "screenshot-purge"
                        )
                    {
                        self.pending_source_action = Some((self.task_id, self.lead.id, local));
                        return true;
                    }
                    let action =
                        self.sources
                            .command(local, self.task_id, self.repository.as_ref());
                    self.apply_source_action(action)
                }
                Overlay::Handoff => self.handoff_command(local),
                Overlay::Memory => {
                    if self.memory_loading && matches!(*local, "create-memory" | "remember") {
                        self.pending_memory_action = Some((self.task_id, self.lead.id, local));
                        true
                    } else {
                        self.memory_command(local)
                    }
                }
                _ => false,
            };
        }
        if let Some((_, _, desk)) = SPECIALIST_ACTIONS
            .iter()
            .find(|(command, _, _)| *command == name)
        {
            if self.overlay != Some(Overlay::Workflows) {
                self.direct_sheet_return = Some((self.task_id, self.lead.id, Overlay::Workflows));
            }
            self.open_overlay(Overlay::Workflows);
            self.workflow_command(desk);
            return self.workflow_command(name);
        }
        if matches!(name, "impact-checks" | "stage-impact-plan") {
            if self.editing {
                self.retain_action_editor();
            }
            return self.workflow_command(name);
        }
        if matches!(
            name,
            "diagnostic" | "specialist-fix" | "refresh-evidence" | "next-link" | "open-link"
        ) {
            if self.overlay != Some(Overlay::Workflows) {
                self.direct_sheet_return = Some((self.task_id, self.lead.id, Overlay::Workflows));
            }
            self.open_overlay(Overlay::Workflows);
            return self.workflow_command(name);
        }
        // Stable globals must precede workspace-local spellings.
        match name {
            "external-edit" => return self.external_editor_command(),
            "update" => {
                return self.lifecycle_command(crate::platform::distribution::Operation::Update);
            }
            "rollback" => {
                return self.lifecycle_command(crate::platform::distribution::Operation::Rollback);
            }
            "context-compare" => return self.open_context_comparison(),
            "provider" | "connect" => {
                self.open_overlay(Overlay::Agents);
                self.agents.active = self.planning.agent.index();
                self.agents.focus_active();
                return true;
            }
            "response" => {
                self.open_overlay(Overlay::Planning);
                return true;
            }
            "run" => {
                self.open_overlay(Overlay::Execution);
                return true;
            }
            "history" => {
                self.open_overlay(Overlay::Planning);
                return self.planning_command("provider-journal");
            }
            "session-new" | "session-resume" => {
                self.planning.prepare_session_operation();
                self.open_overlay(Overlay::Planning);
                self.planning.prepare_fresh_chat(name == "session-new");
                return self.planning_command(if name == "session-new" {
                    "new"
                } else {
                    "resume"
                });
            }
            "inspect" => {
                self.open_overlay(Overlay::Inspector);
                return true;
            }
            _ => {}
        }
        let contextual = match self.overlay {
            Some(Overlay::Planning) => self.planning.command_choices(),
            Some(Overlay::Execution) => self.execution.command_choices(),
            Some(Overlay::Sources) => self.sources.command_choices(),
            Some(Overlay::Agents) => self.agents.command_choices(),
            Some(Overlay::Handoff) => self.handoff.command_choices(),
            Some(Overlay::Workflows) => self.workflow_command_choices(),
            Some(Overlay::Memory) => self.memory_command_choices(),
            Some(Overlay::Moves) => self.moves.command_choices(),
            Some(Overlay::Party) => self.party_command_choices(),
            _ => Vec::new(),
        };
        if let Some(choice) = contextual.iter().find(|choice| choice.command == name) {
            if let Some(reason) = &choice.reason {
                self.notice.clone_from(reason);
                return true;
            }
            return match self.overlay {
                Some(Overlay::Planning) => self.planning_command(name),
                Some(Overlay::Execution) => {
                    if let Some(action) = self.execution.command(name) {
                        self.apply_execution_action(action);
                    }
                    if !self.execution.visible() && self.overlay == Some(Overlay::Execution) {
                        self.close_overlay();
                    }
                    true
                }
                Some(Overlay::Sources) => {
                    let action = self
                        .sources
                        .command(name, self.task_id, self.repository.as_ref());
                    self.apply_source_action(action)
                }
                Some(Overlay::Agents) => {
                    self.agents.active = self.planning.agent.index();
                    let changed = self
                        .agents
                        .command(name, self.width >= 60 && self.height >= 18);
                    self.use_selected_provider();
                    changed
                }
                Some(Overlay::Handoff) => self.handoff_command(name),
                Some(Overlay::Workflows) => self.workflow_command(name),
                Some(Overlay::Memory) => self.memory_command(name),
                Some(Overlay::Moves) => self.move_command(name),
                Some(Overlay::Party) => self.party_command(name),
                _ => false,
            };
        }
        if let Some(index) = form_command_index(name).or_else(|| {
            ROLE_FORM_COMMANDS
                .iter()
                .position(|command| *command == name)
        }) {
            if index == 0 {
                self.request_return_to_eevee();
            } else {
                self.request_navigation(super::execution::Action::SelectForm(index));
            }
            return true;
        }
        if matches!(name, "role-plan" | "role-implement" | "role-review") {
            let changed = self.planning_command(name);
            if self.overlay.is_none() {
                self.close_overlay();
            }
            return changed;
        }
        if name.starts_with("provider-") {
            self.open_overlay(Overlay::Planning);
            if self.overlay == Some(Overlay::Planning) {
                let changed = self.planning_command(name);
                if !self.planning.busy() {
                    self.close_overlay();
                    self.notice.clone_from(&self.planning.notice);
                }
                return changed;
            }
            return false;
        }
        match name {
            "deny" | "answer" | "answers-review" if self.planning.busy() => {
                self.open_overlay(Overlay::Planning);
                return self.planning_command(name);
            }
            "task-new" => self.new_task(),
            "tasks" => self.open_overlay(Overlay::Tasks),
            "party" => self.open_overlay(Overlay::Party),
            "lead" => {
                self.lead_command("");
            }
            "model" | "effort" | "sessions" | "paths" | "models-refresh" | "decision" => {
                self.open_overlay(Overlay::Planning);
                if self.overlay == Some(Overlay::Planning) {
                    return self.planning_command(name);
                }
            }
            "forms" => self.open_overlay(Overlay::Forms),
            "back-form" => self.previous_form_toggle(),
            "files" => self.open_overlay(Overlay::Sources),
            "rerun" => self.rerun_stale_check(),
            "handoff" => self.open_overlay(Overlay::Handoff),
            "goal" => self.begin_edit(),
            "criteria" => self.open_overlay(Overlay::Criteria),
            "criteria-edit" => self.begin_edit_field(crate::store::EditorField::Criteria),
            "criterion-toggle" => self.toggle_criterion(),
            "next" => self.begin_edit_field(crate::store::EditorField::NextAction),
            "complete" => self.request_complete(),
            "diff" => self.open_overlay(Overlay::Repository),
            "companion" => self.open_overlay(Overlay::Companion),
            "preview" => self.open_overlay(Overlay::Preview),
            "layout" => self.linear = !self.linear,
            "images" => self.open_overlay(Overlay::Images),
            "workflows" => self.open_overlay(Overlay::Workflows),
            "workflow-diagnosis" | "workflow-refactor" | "workflow-review" | "workflow-recipe" => {
                self.open_overlay(Overlay::Workflows);
                if self.overlay == Some(Overlay::Workflows) {
                    return self.workflow_command(name);
                }
            }
            "memory" => self.open_overlay(Overlay::Memory),
            "refresh" => {
                self.repo_refresh = true;
                self.repo_loading = true;
            }
            "storage-retry" => {
                self.retry_storage = true;
                self.storage = StorageState::Loading;
            }
            "help" => self.open_overlay(Overlay::Help),
            "verbose" => {
                self.verbose = !self.verbose;
                self.notice = if self.verbose {
                    "Full explanations on. /verbose again for brief.".into()
                } else {
                    "Brief explanations on. /verbose shows full text.".into()
                };
            }
            "archive" => self.archive_selected(true),
            "restore" => self.archive_selected(false),
            "archived" => {
                self.show_archived = !self.show_archived;
                self.task_selection = 0;
            }
            "delete" => self.preview_delete(false),
            "prune" => self.preview_delete(true),
            _ => {
                self.notice =
                    format!("/{name} is unavailable on this surface; open its workspace first.");
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::store;

    use super::*;
    use crossterm::event::Event;

    fn key(app: &mut App, code: KeyCode) -> bool {
        app.update(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
    }

    fn query(app: &mut App, name: &str) {
        for character in name.chars() {
            key(app, KeyCode::Char(character));
        }
    }

    #[test]
    fn empty_palette_lists_everyday_commands_and_ctrl_k_reveals_all() {
        let mut app = App::new("/workspace".into(), 60, 18);
        app.open_commands();
        let popup = app.command_popup.as_ref().unwrap();
        let visible: Vec<_> = popup.candidates().map(|choice| choice.command).collect();
        assert!(visible.len() <= 8, "one compact page: {visible:?}");
        let total = popup.choices.len();
        app.update(Event::Key(KeyEvent::new(
            KeyCode::Char('k'),
            KeyModifiers::CONTROL,
        )));
        let popup = app.command_popup.as_ref().unwrap();
        assert!(popup.candidates().count() > visible.len());
        assert_eq!(popup.choices.len(), total);
        // Typing still searches every command, everyday or not.
        app.open_commands();
        query(&mut app, "rollback");
        assert!(
            app.command_popup
                .as_ref()
                .unwrap()
                .candidates()
                .any(|choice| choice.command == "rollback")
        );
        // Aliases collapse to the canonical row.
        app.open_commands();
        query(&mut app, "connect");
        let popup = app.command_popup.as_ref().unwrap();
        assert!(
            popup.candidates().all(|choice| choice.command != "connect")
                || popup.candidates().count() == 1
        );
    }

    #[test]
    fn browsing_does_not_send_or_edit_the_invoking_request() {
        let mut app = App::new("/workspace".into(), 60, 18);
        app.update(Event::Paste("검토 suffix".into()));
        app.cursor = "검토 ".len();
        app.open_commands();
        query(&mut app, "browser https://example.org");
        key(&mut app, KeyCode::Enter);
        assert!(app.browser.as_ref().is_some_and(|panel| !panel.loading()));
        assert!(!app.approval_shortcut_available());
        app.update(Event::Paste("/quit".into()));
        key(&mut app, KeyCode::Esc);
        assert!(app.browser.is_none() && !app.quit);
        assert_eq!(
            (app.input.as_str(), app.cursor),
            ("검토 suffix", "검토 ".len())
        );
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
    }

    #[test]
    fn direct_model_and_effort_arguments_preserve_drafts_and_do_not_send() {
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = App::new("/workspace".into(), width, height);
            app.update(Event::Paste("before suffix".into()));
            app.cursor = 6;
            app.planning.catalogues.insert(
                app.planning.agent,
                crate::providers::ModelCatalogue {
                    models: vec![crate::providers::ModelOption {
                        id: "vendor/Exact:v1".into(),
                        name: "Version 1".into(),
                        description: String::new(),
                        efforts: vec!["low".into(), "high".into()],
                        default_effort: None,
                    }],
                    current: None,
                    source: "local metadata".into(),
                    effort_note: None,
                },
            );
            key(&mut app, KeyCode::Char('/'));
            query(&mut app, "model vendor/Exact:v1");
            key(&mut app, KeyCode::Enter);
            assert!(matches!(
                app.planning.picker,
                Some(super::super::planning::Picker::Effort)
            ));
            assert!(app.planning.selection.model.is_none());
            key(&mut app, KeyCode::Down);
            key(&mut app, KeyCode::Enter);
            assert_eq!(
                app.planning.selection.model.as_deref(),
                Some("vendor/Exact:v1")
            );
            assert_eq!(app.planning.selection.effort.as_deref(), Some("low"));
            assert!(app.editing && app.overlay.is_none());
            assert_eq!((&*app.input, app.cursor), ("before suffix", 6));

            key(&mut app, KeyCode::Char('/'));
            query(&mut app, "effort high");
            key(&mut app, KeyCode::Enter);
            assert_eq!(app.planning.selection.effort.as_deref(), Some("high"));
            assert!(app.editing && app.overlay.is_none());
            assert_eq!((&*app.input, app.cursor), ("before suffix", 6));

            key(&mut app, KeyCode::Char('/'));
            query(&mut app, "effort unsupported");
            key(&mut app, KeyCode::Enter);
            assert_eq!(app.planning.selection.effort.as_deref(), Some("high"));
            assert!(app.editing && app.overlay.is_none());

            key(&mut app, KeyCode::Char('/'));
            query(&mut app, "model provider");
            key(&mut app, KeyCode::Enter);
            assert!(app.planning.picker == Some(super::super::planning::Picker::Effort));
            key(&mut app, KeyCode::Enter);
            assert_eq!(app.planning.selection.model.as_deref(), Some("provider"));
            assert!(app.planning.selection.effort.is_none());
            assert_eq!((&*app.input, app.cursor), ("before suffix", 6));
            assert!(app.editing && app.overlay.is_none());
            assert!(app.planning.pending.is_none());
            assert!(app.pending_request.is_none());
        }
    }

    #[test]
    fn command_search_is_isolated_from_draft_caret_and_suffix() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("before suffix".into()));
        app.cursor = 6;
        let revision = app.revision;
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "help");
        assert_eq!(app.input, "before suffix");
        assert_eq!(app.cursor, 6);
        assert_eq!(app.revision, revision);
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.input, "before suffix");
        assert_eq!(app.cursor, 6);
        assert!(app.editing);
        assert!(app.planning.pending.is_none());
    }

    #[test]
    fn palette_backspace_erases_one_grapheme_then_returns_to_the_draft() {
        let mut app = App::new("/workspace".into(), 60, 18);
        app.update(Event::Paste("요청 suffix".into()));
        app.cursor = "요청 ".len();
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "한e\u{301}");
        key(&mut app, KeyCode::Backspace);
        assert_eq!(app.command_popup.as_ref().unwrap().query, "한");
        app.update(Event::Key(KeyEvent::new(
            KeyCode::Char('h'),
            KeyModifiers::CONTROL,
        )));
        assert_eq!(app.command_popup.as_ref().unwrap().query, "");
        key(&mut app, KeyCode::Backspace);
        assert!(app.command_popup.is_none() && app.editing);
        assert_eq!(
            (app.input.as_str(), app.cursor),
            ("요청 suffix", "요청 ".len())
        );
        assert!(app.pending_request.is_none());
    }

    #[test]
    fn literal_slash_paste_and_unselected_enter_never_dispatch() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("/new\n/run unsafe".into()));
        assert!(app.command_popup.is_none());
        assert_eq!(app.input, "/new\n/run unsafe");
        key(&mut app, KeyCode::Char('/'));
        assert!(!key(&mut app, KeyCode::Enter));
        assert!(app.execution.active.is_none());
        assert!(app.planning.pending.is_none());
        assert!(app.editing);
        app.update(Event::Paste("\n/jolteon stays literal".into()));
        assert_eq!(app.form(), 0);
        app.update(Event::Paste("\n/quit pasted literally".into()));
        assert!(app.command_popup.is_none());
        assert_eq!(
            app.input,
            "/new\n/run unsafe\n/jolteon stays literal\n/quit pasted literally"
        );
        assert!(!app.quit);
        assert_eq!(app.form(), 0);
    }

    #[test]
    fn typed_named_form_command_switches_and_retains_draft_and_caret() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("draft stays 漢字".into()));
        app.cursor = 6;
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "jolteon");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.form(), 2);
        assert!(app.command_popup.is_none());
        assert!(app.editing);
        assert!(app.overlay.is_none());
        assert_eq!(app.input, "draft stays 漢字");
        assert_eq!(app.cursor, 6);
        assert_eq!(app.goal, "");
        assert_eq!(app.drafts.len(), 1);
        assert_eq!(app.drafts[0].text, "draft stays 漢字");
        assert_eq!(app.drafts[0].cursor, 6);
        assert!(app.planning.pending.is_none());
        assert!(app.execution.active.is_none());
    }

    #[test]
    fn popup_context_does_not_change_underlying_surface_or_selection() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.editing = false;
        app.overlay = Some(Overlay::Forms);
        app.selected = 7;
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "role-glaceon");
        assert_eq!(app.command_popup.as_ref().unwrap().candidates().count(), 1);
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.overlay, Some(Overlay::Forms));
        assert_eq!(app.selected, 7);
        app.overlay = Some(Overlay::Help);
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "role-glaceon");
        assert_eq!(app.command_popup.as_ref().unwrap().candidates().count(), 0);
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.form(), 0);
    }

    #[test]
    fn request_enter_prepares_once_after_matching_save_without_a_chooser() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.agents.pending = None;
        app.agent_event(crate::providers::agent::Event::Discovered(Vec::new()));
        app.update(Event::Paste("Saved prompt".into()));
        key(&mut app, KeyCode::Enter);
        let revision = app.revision;
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.revision, revision);
        assert!(app.command_popup.is_none());
        assert!(app.planning.pending.is_none());
        assert!(!app.settle_planning());
        let mut snapshot = app.snapshot("/workspace");
        snapshot.id = 7;
        assert_eq!(snapshot.request_text(), "Saved prompt");
        app.save_submitted();
        app.store_event(crate::store::Event::Saved(snapshot.clone()));
        assert!(app.settle_planning());
        assert!(
            app.overlay.is_none(),
            "preparation must not open a request popup"
        );
        assert!(matches!(app.planning.work_pending.as_ref(),
            Some(crate::store::WorkRequest::Acquire { task, .. })
                if task.request_text() == "Saved prompt"));
        assert!(
            app.planning.pending.is_none(),
            "provider preparation waits for durable ownership"
        );
        assert!(app.pending_request.is_none());
        app.store_event(crate::store::Event::Saved(snapshot));
        app.settle_planning();
        assert!(app.pending_request.is_none());
        assert!(!app.planning.affirmative);
    }

    #[test]
    fn resize_neutralizes_popup_and_blocks_stale_affirmation() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.editing = false;
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "images");
        app.update(Event::Resize(39, 10));
        assert!(app.command_popup.as_ref().unwrap().selected.is_none());
        assert!(!key(&mut app, KeyCode::Enter));
        query(&mut app, "x");
        app.command("images");
        assert!(app.images_pending.is_none());
        assert!(app.overlay.is_none());
        assert!(app.notice.contains("Enlarge"));
        key(&mut app, KeyCode::Esc);
        assert!(app.command_popup.is_none());
    }

    #[test]
    fn busy_request_rechecks_global_prefix_commands_without_dispatch() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.editing = false;
        app.planning.paths_editor = Some(Default::default());
        assert!(app.planning.busy());
        for name in [
            "provider-codex",
            "role-plan",
            "model",
            "effort",
            "models-refresh",
            "task-new",
        ] {
            app.command(name);
            assert!(app.planning.pending.is_none());
            assert_eq!(app.task_id, 0);
        }
    }

    #[test]
    fn explicit_quit_retires_local_confirmation_without_discarding_the_draft() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.storage = StorageState::Saved;
        app.update(Event::Paste("retained unsaved request".into()));
        key(&mut app, KeyCode::Esc);
        assert!(app.confirmation.is_some());
        assert!(app.command_disabled_reason("quit").is_none());
        app.command("quit");
        assert!(app.confirmation.is_none());
        assert!(app.quit_after_save && !app.quit);
        assert_eq!(app.input, "retained unsaved request");
        assert!(app.planning.pending.is_none());
        let revision = app.revision;
        app.command("quit");
        assert_eq!(app.revision, revision);
        assert!(app.quit_after_save);
    }

    #[test]
    fn ordinary_home_typing_resumes_editor_not_action_dispatch() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.editing = false;
        key(&mut app, KeyCode::Char('n'));
        key(&mut app, KeyCode::Char('e'));
        key(&mut app, KeyCode::Char('w'));
        assert_eq!(app.input, "new");
        assert!(app.editing);
        assert!(app.planning.pending.is_none());
        assert!(app.overlay.is_none());
    }

    #[test]
    fn local_model_picker_can_prepare_inspection_but_pending_work_cannot_repeat_it() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("Inspect available models".into()));
        key(&mut app, KeyCode::Enter);
        app.command_popup = None;
        app.command("model");
        let mut snapshot = app.snapshot("/workspace");
        snapshot.id = 7;
        app.save_requested = false;
        app.store_event(crate::store::Event::Saved(snapshot));
        assert!(app.planning.picker.is_some());
        assert!(!app.authentication_ready());
        app.command("models-refresh");
        assert!(matches!(app.planning.pending.as_ref(),
            Some(crate::providers::Request::Preview(input)) if input.inspect_models && input.resume.is_none()));
        app.command("models-refresh");
        assert!(app.notice.contains("active provider"));
    }

    #[test]
    fn model_then_reasoning_returns_to_original_draft_and_caret_without_sending() {
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = App::new("/workspace".into(), width, height);
            app.update(Event::Paste("before suffix".into()));
            app.cursor = 6;
            app.planning.catalogues.insert(
                crate::providers::Agent::Codex,
                crate::providers::ModelCatalogue {
                    models: vec![crate::providers::ModelOption {
                        id: "exact-model".into(),
                        name: "exact-model".into(),
                        description: String::new(),
                        efforts: vec!["high".into()],
                        default_effort: Some("high".into()),
                    }],
                    current: Some("exact-model".into()),
                    source: "Test metadata".into(),
                    effort_note: None,
                },
            );
            app.command("model");
            key(&mut app, KeyCode::Down);
            key(&mut app, KeyCode::Enter);
            assert!(app.planning.picker == Some(super::super::planning::Picker::Effort));
            assert_eq!(app.overlay, Some(Overlay::Planning));
            assert!(app.planning.selection.model.is_none());
            key(&mut app, KeyCode::Down);
            key(&mut app, KeyCode::Enter);
            assert!(app.overlay.is_none() && app.editing);
            assert_eq!(app.input, "before suffix");
            assert_eq!(app.cursor, 6);
            assert_eq!(app.planning.selection.model.as_deref(), Some("exact-model"));
            assert_eq!(app.planning.selection.effort.as_deref(), Some("high"));
            assert!(app.planning.pending.is_none());
            assert!(app.pending_request.is_none());
            app.command("effort");
            key(&mut app, KeyCode::Home);
            key(&mut app, KeyCode::Esc);
            assert!(app.overlay.is_none() && app.editing);
            assert_eq!(app.planning.selection.effort.as_deref(), Some("high"));
            assert_eq!(app.input, "before suffix");
            assert_eq!(app.cursor, 6);
        }
    }

    #[test]
    fn failed_request_save_keeps_draft_without_opening_provider_work() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("Uncommitted goal".into()));
        key(&mut app, KeyCode::Enter);
        assert!(app.command_popup.is_none());
        app.store_event(crate::store::Event::Failed {
            revision: Some(app.revision),
            message: "disk full".into(),
        });
        assert!(app.command_popup.is_none());
        assert!(matches!(app.storage, StorageState::Failed(_)));
        assert!(!app.settle_planning());
        assert_eq!(app.input, "Uncommitted goal");
        assert!(app.planning.pending.is_none());
    }

    #[test]
    fn slash_layout_selection_defers_view_write_until_explicit_save() {
        let mut app = App::new("/workspace".into(), 120, 36);
        let mut task = crate::store::Snapshot::empty("/workspace".into());
        task.id = 7;
        task.goal = "Saved task".into();
        app.store_event(crate::store::Event::Loaded(crate::store::Project {
            tasks: vec![task],
            partners: vec![crate::store::Partner::default()],
            active_id: Some(7),
            usage_bytes: 0,
        }));
        let revision = app.revision;
        key(&mut app, KeyCode::Char('/'));
        query(&mut app, "layout");
        key(&mut app, KeyCode::Enter);
        assert!(app.linear);
        assert_eq!(app.revision, revision);
        let now = std::time::Instant::now();
        assert!(!app.save_due(now + std::time::Duration::from_secs(60)));
        app.update(Event::Key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL,
        )));
        assert!(app.save_due(now));
        let snapshot = app.snapshot("/workspace");
        assert!(snapshot.navigation.linear);
        assert_eq!(snapshot.goal, "Saved task");
        assert!(app.planning.pending.is_none());
    }
    #[test]
    fn role_chooser_and_selection_return_directly_to_unchanged_composer() {
        let mut app = App::new("/workspace".into(), 120, 36);
        let identity = (app.form(), app.lead.auto_form);
        app.update(Event::Paste("before suffix".into()));
        app.cursor = 6;
        app.command("role");
        assert!(app.overlay.is_none());
        assert!(app.editing);
        key(&mut app, KeyCode::Esc);
        assert_eq!(app.input, "before suffix");
        assert_eq!(app.cursor, 6);
        app.command("role");
        query(&mut app, "role-review");
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.planning.operation, crate::providers::Operation::Review);
        assert_eq!((app.form(), app.lead.auto_form), identity);
        assert!(app.overlay.is_none());
        assert!(app.command_popup.is_none());
        assert!(app.editing);
        assert_eq!(app.input, "before suffix");
        assert_eq!(app.cursor, 6);
        assert!(app.planning.pending.is_none());
    }

    #[test]
    fn local_picker_returns_to_its_invoker_without_an_empty_planning_drawer() {
        for from_hub in [false, true] {
            for (command, finish) in [
                ("model", KeyCode::Esc),
                ("model", KeyCode::Enter),
                ("effort", KeyCode::Esc),
                ("effort", KeyCode::Enter),
            ] {
                let mut app = App::new("/workspace".into(), 120, 36);
                app.update(Event::Paste("before suffix".into()));
                app.cursor = 6;
                app.planning.catalogues.insert(
                    crate::providers::Agent::Codex,
                    crate::providers::ModelCatalogue {
                        models: Vec::new(),
                        current: None,
                        source: "Inspected metadata".into(),
                        effort_note: None,
                    },
                );
                if from_hub {
                    app.command("provider");
                }
                app.command(command);
                assert!(app.planning.picker.is_some());
                key(&mut app, finish);
                assert!(app.planning.picker.is_none());
                assert!(app.planning.pending.is_none());
                if from_hub {
                    assert_eq!(app.overlay, Some(Overlay::Agents));
                    key(&mut app, KeyCode::Esc);
                }
                assert!(app.overlay.is_none());
                assert!(app.editing);
                assert_eq!(app.input, "before suffix");
                assert_eq!(app.cursor, 6);
            }
        }
    }

    #[test]
    fn fresh_manual_model_refresh_prepares_review_without_saving_request_text() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("private unsaved request".into()));
        assert!(app.command("models-refresh"));
        assert!(matches!(
            app.planning.pending.as_ref(),
            Some(crate::providers::Request::Preview(input))
                if input.inspect_models && input.task.request_text().is_empty()
        ));
        assert_eq!(app.overlay, Some(Overlay::Planning));
        assert!(!app.planning.reviewed);
    }
    fn role_relay_app(width: u16, height: u16, sender_form: usize) -> App {
        let mut app = App::new("/workspace".into(), width, height);
        let partners = vec![
            crate::store::Partner {
                id: 1,
                form: sender_form,
                ..Default::default()
            },
            crate::store::Partner {
                id: 2,
                form: 2,
                nickname: Some("Bolt".into()),
                ..Default::default()
            },
            crate::store::Partner {
                id: 3,
                form: 3,
                nickname: Some("Ember".into()),
                ..Default::default()
            },
            crate::store::Partner {
                id: 4,
                form: 2,
                nickname: Some("Scout".into()),
                ..Default::default()
            },
        ];
        let mut task = crate::store::Snapshot::empty("/workspace".into());
        task.id = 7;
        task.goal = "Keep task references and permissions separate".into();
        task.form = sender_form;
        task.partner_drafts.insert(
            1,
            crate::store::PartnerDrafts {
                drafts: vec![crate::store::Draft {
                    field: crate::store::EditorField::Request,
                    text: "sender 漢字 suffix".into(),
                    cursor: 7,
                }],
                editor_field: crate::store::EditorField::Request,
                editing: true,
                previous_form: None,
            },
        );
        app.store_event(crate::store::Event::Loaded(crate::store::Project {
            tasks: vec![task],
            partners,
            active_id: Some(7),
            usage_bytes: 0,
        }));
        app
    }

    fn choose_role_recipient(app: &mut App, action: &str, target: i64) {
        assert!(app.command(action));
        let popup = app.command_popup.as_ref().expect("owning-form choices");
        assert!(
            popup.choices[0].role_send.is_none(),
            "switch remains first and non-replaying"
        );
        let index = popup
            .choices
            .iter()
            .position(|choice| {
                choice
                    .role_send
                    .is_some_and(|send| send.target == target && send.action == action)
            })
            .expect("idle matching recipient choice");
        app.command_popup.as_mut().unwrap().selected = Some(index);
        assert!(app.command_popup_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
    }

    fn recipient_request(app: &App, partner: i64) -> Option<&crate::store::Draft> {
        app.partner_drafts
            .get(&partner)?
            .drafts
            .iter()
            .find(|draft| draft.field == crate::store::EditorField::Request)
    }

    #[test]
    fn owning_role_send_stages_only_reviewed_references_at_both_sizes() {
        for (width, height) in [(120, 36), (60, 18)] {
            let (action, sender_form, target) = ("command-edit", 4, 2);
            let mut app = role_relay_app(width, height, sender_form);
            let before = (
                app.input.clone(),
                app.cursor,
                app.drafts.clone(),
                app.goal.clone(),
                app.form(),
            );
            let operation = app.planning.operation;
            let paths = app.planning.edit_paths.clone();
            choose_role_recipient(&mut app, action, target);
            assert!(
                app.workflow
                    .relay
                    .as_ref()
                    .is_some_and(|relay| relay.confirm && !relay.reviewed)
            );
            assert!(recipient_request(&app, target).is_none());
            app.relay_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert!(
                recipient_request(&app, target).is_none(),
                "neutral Enter never stages"
            );
            app.relay_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
            assert!(app.workflow.relay.is_none());
            assert_eq!(
                (
                    app.input.clone(),
                    app.cursor,
                    app.drafts.clone(),
                    app.goal.clone(),
                    app.form()
                ),
                before
            );
            choose_role_recipient(&mut app, action, target);
            app.workflow.relay.as_mut().unwrap().reviewed = true;
            app.relay_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
            let draft = recipient_request(&app, target).expect("references staged after review");
            assert!(draft.text.contains(action) && draft.text.contains('7'));
            assert_eq!(
                (
                    app.input.clone(),
                    app.cursor,
                    app.drafts.clone(),
                    app.goal.clone(),
                    app.form()
                ),
                before
            );
            assert_eq!(app.lead().id, 1);
            assert_eq!(app.planning.operation, operation);
            assert_eq!(app.planning.edit_paths, paths);
            assert!(app.planning.pending.is_none());
            assert!(app.execution.prepared.is_none() && app.execution.active.is_none());
            assert!(app.command.is_empty());
            let relay = app
                .workflows
                .draft_relays
                .iter()
                .find(|relay| relay.partner == target)
                .unwrap();
            assert!(relay.paths.is_empty());
            // Fronting a reference-only recipient never replays role/scope selection.
            app.request_lead(target);
            assert_eq!(app.planning.operation, operation);
            assert_eq!(app.planning.edit_paths, paths);
            assert!(app.planning.pending.is_none() && app.execution.prepared.is_none());
        }
    }

    #[test]
    fn owning_role_send_excludes_busy_or_wrong_form_recipients() {
        let mut app = role_relay_app(120, 36, 4);
        let owner = crate::store::Attribution::of(&app.party[1]);
        assert!(app.execution_state_mut(2).prepare_command_for(
            7,
            Some(owner),
            r#"["echo","explicitly prepared but never dispatched"]"#,
        ));
        app.command("command-edit");
        let choices = &app.command_popup.as_ref().unwrap().choices;
        assert!(
            !choices
                .iter()
                .any(|choice| choice.role_send.is_some_and(|send| send.target == 2))
        );
        assert!(
            choices
                .iter()
                .any(|choice| choice.role_send.is_some_and(|send| send.target == 4))
        );
        assert!(
            !choices
                .iter()
                .any(|choice| choice.role_send.is_some_and(|send| send.target == 3))
        );
        assert!(app.planning.pending.is_none() && app.execution.active.is_none());
    }

    #[test]
    fn owning_role_send_rechecks_nonempty_target_and_changed_task() {
        let mut app = role_relay_app(120, 36, 7);
        choose_role_recipient(&mut app, "command-edit", 2);
        app.partner_drafts
            .entry(2)
            .or_default()
            .drafts
            .push(crate::store::Draft {
                field: crate::store::EditorField::Request,
                text: "keep recipient draft".into(),
                cursor: 4,
            });
        app.workflow.relay.as_mut().unwrap().reviewed = true;
        app.relay_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        assert!(app.workflow.notice.contains("nonempty"));
        assert_eq!(
            recipient_request(&app, 2).unwrap().text,
            "keep recipient draft"
        );
        app.relay_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        app.partner_drafts.remove(&2);
        choose_role_recipient(&mut app, "command-edit", 2);
        app.goal.push_str(" changed after review");
        app.workflow.relay.as_mut().unwrap().reviewed = true;
        app.relay_key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
        assert!(recipient_request(&app, 2).is_none());
        assert!(app.workflow.notice.contains("changed"));
        assert!(app.execution.prepared.is_none() && app.planning.pending.is_none());
    }
    #[test]
    fn owning_role_switch_remains_nonreplaying_when_send_choices_exist() {
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = role_relay_app(width, height, 4);
            let before = (app.input.clone(), app.cursor);
            app.command("command-edit");
            assert_eq!(app.command_popup.as_ref().unwrap().selected, Some(0));
            app.command_popup_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            assert_eq!(app.form(), 2);
            assert_eq!((app.input.clone(), app.cursor), before);
            assert!(app.command.is_empty());
            assert!(app.workflow.relay.is_none());
            assert!(app.execution.prepared.is_none() && app.execution.active.is_none());
            assert!(app.planning.pending.is_none() && app.planning.paths_editor.is_none());
        }
    }

    #[test]
    fn stable_inspection_commands_do_not_change_meaning_with_the_surface() {
        for (width, height) in [(120, 36), (60, 18)] {
            for surface in [
                None,
                Some(Overlay::Execution),
                Some(Overlay::Planning),
                Some(Overlay::Sources),
                Some(Overlay::Agents),
                Some(Overlay::Workflows),
            ] {
                for command in ["run", "history", "provider", "connect", "response", "runs"] {
                    let mut app = App::new("/workspace".into(), width, height);
                    app.editing = false;
                    app.overlay = surface;
                    assert!(app.command(command));
                    match command {
                        "run" => {
                            assert_eq!(app.overlay, Some(Overlay::Execution));
                            assert!(app.execution.confirmation.is_none());
                        }
                        "runs" => {
                            assert_eq!(app.overlay, Some(Overlay::Execution));
                            assert_eq!(app.execution.view, super::super::execution::View::History);
                        }
                        "history" => {
                            assert_eq!(app.overlay, Some(Overlay::Planning));
                            assert!(app.planning.journal_mode);
                        }
                        "provider" | "connect" => {
                            assert_eq!(app.overlay, Some(Overlay::Agents));
                            assert_eq!(app.agents.page, super::super::agents::Page::Providers);
                            assert_eq!(app.agents.selected, app.planning.agent.index());
                        }
                        "response" => assert_eq!(app.overlay, Some(Overlay::Planning)),
                        _ => unreachable!(),
                    }
                    assert!(app.execution.active.is_none());
                    assert!(app.planning.pending.is_none());
                }
            }
        }
    }

    #[test]
    fn global_author_actions_open_their_editor_without_a_workspace_step() {
        for (command, overlay) in [
            ("search", Overlay::Sources),
            ("create-memory", Overlay::Memory),
            ("export-json", Overlay::Handoff),
            ("export-markdown", Overlay::Handoff),
            ("import-handoff", Overlay::Handoff),
            ("edit-hypothesis", Overlay::Workflows),
            ("edit-contract", Overlay::Workflows),
            ("edit-finding", Overlay::Workflows),
            ("recipe-path", Overlay::Workflows),
        ] {
            let mut app = App::new("/workspace".into(), 60, 18);
            app.task_id = 7;
            app.storage = StorageState::Saved;
            app.memory.reset(7, "/workspace");
            app.repository = Some(source_report());
            let mut task = crate::store::Snapshot::empty("/workspace".into());
            task.id = 7;
            app.tasks.push(task);
            app.update(Event::Paste("before suffix".into()));
            app.cursor = 6;
            assert!(
                app.command_choices()
                    .iter()
                    .any(|choice| choice.command == command)
            );
            assert!(app.command(command), "{command}");
            assert_eq!(app.overlay, Some(overlay));
            if app.pending_source_action.is_some() {
                app.sources.pending.take();
                app.sources.event(
                    7,
                    crate::workspace::context::Event {
                        task_id: 7,
                        result: Ok(crate::workspace::context::Response::Catalogue(Vec::new())),
                    },
                );
                app.settle_planning();
            }
            if app.memory_loading {
                app.store_event(crate::store::Event::Memory {
                    task_id: 7,
                    result: Ok(Vec::new()),
                });
            }
            match command {
                "search" => assert!(app.sources.editor.is_some()),
                "create-memory" => assert_eq!(app.memory.mode, super::super::memory::Mode::Edit),
                "export-json" | "export-markdown" => {
                    // The unsaved Request still has to pass the saved-input barrier.
                    assert!(app.handoff.pending.is_none());
                }
                "import-handoff" => {
                    assert_eq!(app.handoff.mode, super::super::handoff::Mode::Import)
                }
                _ => assert!(app.workflow.editor.is_some()),
            }
            let draft = app
                .drafts
                .iter()
                .find(|draft| draft.field == crate::store::EditorField::Request)
                .unwrap();
            assert_eq!((draft.text.as_str(), draft.cursor), ("before suffix", 6));
            assert!(app.planning.pending.is_none());
            assert!(app.execution.active.is_none());
        }
    }

    #[test]
    fn loaded_memory_actions_select_the_visible_record_without_reopening_or_reloading() {
        use crate::workspace::memory::{Proposal, Provenance, Record, Scope, SourceKind};
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = App::new("/workspace".into(), width, height);
            app.task_id = 7;
            app.storage = StorageState::Saved;
            app.memory.reset(7, "/workspace");
            app.command("memory");
            app.memory_request.take();
            app.store_event(crate::store::Event::Memory {
                task_id: 7,
                result: Ok(vec![Record {
                    id: 11,
                    revision: 3,
                    project: "/workspace".into(),
                    task_id: Some(7),
                    proposal: Proposal {
                        scope: Scope::Task,
                        content: "Keep regression evidence with each change.".into(),
                        provenance: Provenance {
                            kind: SourceKind::UserAuthored,
                            reference: "task:7/user-authored-memory-note".into(),
                            task_id: 7,
                        },
                    },
                }]),
            });
            app.command("select-memory");
            assert_eq!(app.memory.selected_ids, vec![11]);
            assert_eq!(app.memory.selected_snapshot().unwrap()[0].id, 11);
            assert!(!app.memory_loading && app.memory_request.is_none());
            app.command("select-memory");
            assert!(app.memory.selected_snapshot().unwrap().is_empty());
            app.command("edit-memory");
            assert_eq!(app.memory.mode, super::super::memory::Mode::Edit);
            assert_eq!(
                app.memory.draft,
                "Keep regression evidence with each change."
            );
            assert!(!app.memory_loading && app.memory_request.is_none());
            assert!(app.memory.pending.is_none(), "editing is not approval");
        }
    }

    #[test]
    fn temporary_field_save_and_back_restore_exact_request_draft_and_caret() {
        for (width, height) in [(120, 36), (60, 18)] {
            for field in ["goal", "criteria-edit", "next"] {
                let mut app = App::new("/workspace".into(), width, height);
                app.update(Event::Paste("before 漢字 suffix".into()));
                app.cursor = 7;
                app.command(field);
                app.input = "Saved task fact".into();
                app.cursor = app.input.len();
                assert!(app.apply_editor());
                assert!(app.composer_is_request());
                assert_eq!((app.input.as_str(), app.cursor), ("before 漢字 suffix", 7));
                assert!(app.pending_request.is_none());
                app.command(field);
                key(&mut app, KeyCode::Esc);
                assert!(app.composer_is_request());
                assert_eq!((app.input.as_str(), app.cursor), ("before 漢字 suffix", 7));
            }
        }
    }

    #[test]
    fn temporary_editor_return_cannot_replace_a_new_visible_review_or_owner() {
        for changed_owner in [false, true] {
            let mut app = App::new("/workspace".into(), 120, 36);
            app.update(Event::Paste("kept request".into()));
            app.command("goal");
            if changed_owner {
                app.lead.id += 1;
            } else {
                app.planning.switch_to = Some(crate::providers::Agent::Claude);
                app.open_overlay(Overlay::Planning);
            }
            app.finish_edit();
            assert!(!app.composer_is_request());
            if !changed_owner {
                assert_eq!(app.overlay, Some(Overlay::Planning));
                assert_eq!(
                    app.planning.switch_to,
                    Some(crate::providers::Agent::Claude)
                );
            }
        }
    }

    #[test]
    fn session_navigation_never_submits_the_request() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.planning.preference_event(Ok(None));
        let mut saved = store::Snapshot::empty("/workspace".into());
        saved.id = 7;
        saved.goal = "old task facts".into();
        app.party = vec![store::Partner::default()];
        app.load_task(saved.clone());
        // The ordinary store worker settles initial history before navigation.
        app.execution.take_store_request();
        app.execution
            .store_event(7, None, None, Ok(store::RunResponse::Runs(Vec::new())));
        app.tasks.push(saved);
        app.command("resume");
        assert_eq!(app.overlay, Some(Overlay::Tasks));
        assert!(!app.editing, "the saved-work picker must own Escape");
        assert_eq!(app.task_id, 7);
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
        app.close_overlay();
        app.command("new");
        assert_eq!(app.task_id, 0, "{}", app.notice);
        assert!(app.goal.is_empty() && app.input.is_empty());
        assert_eq!(app.tasks[0].goal, "old task facts");
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
        app.command("resume");
        app.select_task();
        assert_eq!(app.switch_task, Some(7));
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
    }

    #[test]
    fn new_session_waits_for_the_old_draft_save_without_sending() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.planning.preference_event(Ok(None));
        app.store_event(store::Event::Loaded(store::Project {
            tasks: Vec::new(),
            partners: vec![store::Partner::default()],
            active_id: None,
            usage_bytes: 0,
        }));
        app.update(Event::Paste("Retained 요청 before new".into()));
        app.command("new");
        assert!(app.reset_after_save);
        assert_eq!(app.input, "Retained 요청 before new");
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
        let mut committed = app.snapshot("/workspace");
        committed.id = 7;
        app.save_submitted();
        app.store_event(store::Event::Saved(committed));
        assert!(!app.reset_after_save);
        assert_eq!(app.task_id, 0);
        assert!(app.input.is_empty());
        assert_eq!(app.tasks[0].request_text(), "Retained 요청 before new");
        assert!(app.pending_request.is_none() && app.planning.pending.is_none());
    }

    #[test]
    fn named_connection_setup_refuses_unsaved_input_without_losing_request() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("kept request".into()));
        app.cursor = 4;
        app.command_with_argument("/connect openai");
        assert!(app.composer_is_request());
        assert_eq!((app.input.as_str(), app.cursor), ("kept request", 4));
        assert!(app.overlay.is_none());
        assert!(!app.agents.connection_editing());
        assert!(app.planning.pending.is_none());
    }

    #[test]
    fn blocked_connection_recovery_keeps_frozen_request_future_draft_and_explicit_plan() {
        use crate::providers::{Agent, Operation, Outcome, Preview, Request};
        for (width, height, draft_text, cursor) in [
            (60, 18, "", 0),
            (120, 36, "", 0),
            (60, 18, "Future 界 draft suffix", "Future ".len()),
            (120, 36, "Future 界 draft suffix", "Future ".len()),
        ] {
            for agent in [Agent::ChatGPT, Agent::OpenAI] {
                let mut app = App::new("/workspace".into(), width, height);
                app.task_id = 7;
                app.goal = "Saved recovery task".into();
                app.agents.pending.take();
                app.agents
                    .event(crate::providers::agent::Event::Discovered(Vec::new()));
                app.planning.preference_event(Ok(None));
                app.planning.agent = agent;
                app.planning.set_operation(Operation::Plan);
                app.update(Event::Paste("Frozen 界 request\nexact spacing  ".into()));
                let task = app.snapshot("/workspace");
                app.planning.command("new", true, &task, &[], None);
                assert!(matches!(
                    app.planning.pending.take(),
                    Some(Request::Preview(_))
                ));
                let frozen = app.planning.submitted_request.clone();
                assert!(frozen.contains("Frozen 界 request\nexact spacing  "));
                app.planning
                    .event(crate::providers::Event::Preview(Preview {
                        transport: None,
                        comparison_scope: None,
                        arrival: crate::providers::approval_arrival(),
                        destination: None,
                        requires_connection_review: false,
                        generation: 11,
                        task_id: 7,
                        thread_id: None,
                        trust: Vec::new(),
                        payload: "{}".into(),
                        blockers: vec![
                            "Cannot read user provider config safely: actual remedy".into(),
                        ],
                    }));
                app.input = draft_text.into();
                app.cursor = cursor;
                let draft = (app.input.clone(), app.cursor);
                app.open_overlay(Overlay::Planning);
                app.update(Event::Key(KeyEvent::new_with_kind(
                    KeyCode::Char('c'),
                    KeyModifiers::NONE,
                    KeyEventKind::Repeat,
                )));
                assert_eq!(app.overlay, Some(Overlay::Planning));
                assert!(app.planning.pending.is_none());
                key(&mut app, KeyCode::Char('c'));
                assert_eq!(app.overlay, Some(Overlay::Agents));
                assert_eq!(app.agents.selected, agent.index());
                if agent == Agent::ChatGPT {
                    assert_eq!(app.agents.page, super::super::agents::Page::Account);
                } else {
                    assert!(app.agents.connection_editing());
                }
                assert_eq!((app.input.clone(), app.cursor), draft);
                assert_eq!(app.planning.submitted_request, frozen);
                assert_eq!(app.planning.operation, Operation::Plan);
                assert!(matches!(
                    app.planning.pending.take(),
                    Some(Request::Cancel { generation: 11 })
                ));
                assert!(app.pending_request.is_none() && app.agents.pending.is_none());
                app.planning.event(crate::providers::Event::Finished {
                    generation: 11,
                    task_id: 7,
                    outcome: Outcome::Cancelled,
                    message: "Local preview discarded".into(),
                });
                app.planning.invalidate_connection(agent);
                app.settle_planning();
                assert_eq!((app.input.clone(), app.cursor), draft);
                assert_eq!(app.planning.submitted_request, frozen);
                assert_eq!(app.planning.operation, Operation::Plan);
                assert!(app.planning.pending.is_none() && app.pending_request.is_none());
                assert!(!app.planning.send_after_prepare);
                assert!(!app.planning.failed_request);
                assert_eq!(app.planning.inspection.as_deref(), Some(frozen.as_ref()));
            }
        }
    }

    #[test]
    fn unavailable_repository_after_sources_does_not_trap_saved_connection_admission() {
        fn save_request(app: &mut App) {
            app.update(Event::Key(KeyEvent::new(
                KeyCode::Char('s'),
                KeyModifiers::CONTROL,
            )));
            let snapshot = app.snapshot("/workspace");
            app.save_submitted();
            app.store_event(crate::store::Event::Saved(snapshot));
            assert_eq!(app.storage, StorageState::Saved);
            assert!(app.authentication_ready());
        }

        for (width, height) in [(120, 36), (60, 18)] {
            for unsupported in [true, false] {
                let mut app = App::new("/workspace".into(), width, height);
                app.task_id = 7;
                app.storage = StorageState::Saved;
                app.planning.preference_event(Ok(None));
                app.repo_event(if unsupported {
                    crate::workspace::repo::Event::Unsupported {
                        path: "/workspace".into(),
                        reason: "not a repository".into(),
                    }
                } else {
                    crate::workspace::repo::Event::Failed {
                        operation: "discover",
                        message: "repository inspection unavailable".into(),
                    }
                });
                app.sources.observed_repository(app.task_id, None);
                let request = "Draft界e\u{301}Z-end";
                app.update(Event::Paste(request.into()));
                for _ in 0..3 {
                    key(&mut app, KeyCode::Left);
                }
                let cursor = request.len() - 3;
                save_request(&mut app);

                app.update(Event::Key(KeyEvent::new(
                    KeyCode::Char('k'),
                    KeyModifiers::CONTROL,
                )));
                query(&mut app, "files");
                key(&mut app, KeyCode::Enter);
                assert_eq!(app.overlay, Some(Overlay::Sources));
                assert!(!app.sources.busy());
                assert!(
                    app.sources
                        .error
                        .contains("Repository inspection unavailable")
                );
                assert!(app.sources.status.contains("unavailable"));
                assert!(app.sources.pending.is_none() && app.sources.pending_store.is_none());
                key(&mut app, KeyCode::Esc);
                assert!(app.composer_is_request());
                assert_eq!((app.input.as_str(), app.cursor), (request, cursor));
                save_request(&mut app);

                app.update(Event::Key(KeyEvent::new(
                    KeyCode::Char('k'),
                    KeyModifiers::CONTROL,
                )));
                query(&mut app, "connect compatible");
                assert!(app.command_popup.is_some());
                assert!(app.authentication_ready());
                key(&mut app, KeyCode::Enter);
                assert!(app.command_popup.is_none());
                assert_eq!(app.overlay, Some(Overlay::Agents));
                assert_eq!(
                    app.agents.selected,
                    crate::providers::Agent::Compatible.index()
                );
                let draft = app
                    .drafts
                    .iter()
                    .find(|draft| draft.field == crate::store::EditorField::Request)
                    .unwrap();
                assert_eq!((draft.text.as_str(), draft.cursor), (request, cursor));
                // Discovery has not been delivered: admission must not read a
                // real credential source or submit provider/authentication work.
                assert!(!app.agents.connection_editing());
                assert!(app.agents.pending_auth.is_none() && app.agents.auth_preview.is_none());
                assert!(app.planning.pending.is_none() && app.pending_request.is_none());
                assert!(app.execution.active.is_none());
                key(&mut app, KeyCode::Esc);
                assert!(app.composer_is_request());
                assert_eq!((app.input.as_str(), app.cursor), (request, cursor));
            }
        }
    }

    #[test]
    fn source_and_output_search_keep_explicit_distinct_owners() {
        for surface in [None, Some(Overlay::Execution), Some(Overlay::Sources)] {
            let mut app = App::new("/workspace".into(), 120, 36);
            app.editing = false;
            app.overlay = surface;
            app.command("search");
            assert_eq!(app.overlay, Some(Overlay::Sources));
            assert!(app.sources.editor.is_some());
            assert!(!app.execution.searching);

            let mut app = App::new("/workspace".into(), 120, 36);
            app.editing = false;
            app.overlay = surface;
            app.command("output-search");
            assert_eq!(app.overlay, Some(Overlay::Execution));
            assert!(app.execution.searching);
            assert!(app.sources.editor.is_none());
        }
    }

    #[test]
    fn saved_handoff_exports_start_path_editor_without_dispatch() {
        for command in ["export-json", "export-markdown"] {
            let mut app = App::new("/workspace".into(), 120, 36);
            app.task_id = 7;
            app.storage = StorageState::Saved;
            app.editing = false;
            let mut task = crate::store::Snapshot::empty("/workspace".into());
            task.id = 7;
            app.tasks.push(task);
            app.command(command);
            assert_eq!(app.overlay, Some(Overlay::Handoff));
            assert!(app.handoff.editing);
            assert!(matches!(
                app.handoff.mode,
                super::super::handoff::Mode::Export(_)
            ));
            assert!(app.handoff.pending.is_none());
            assert!(!app.handoff.affirmative);
        }
    }

    #[test]
    fn direct_sheet_back_returns_without_an_extra_workspace_escape() {
        for command in ["search", "output-search", "import-handoff", "edit-contract"] {
            let mut app = App::new("/workspace".into(), 60, 18);
            app.update(Event::Paste("before suffix".into()));
            app.cursor = 6;
            app.command(command);
            let back = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
            app.update(Event::Key(back));
            app.settle_direct_action(back, false);
            assert!(app.composer_is_request(), "{command}");
            assert_eq!((app.input.as_str(), app.cursor), ("before suffix", 6));
            assert!(app.planning.pending.is_none());
            assert!(app.execution.active.is_none());
        }
    }

    #[test]
    fn first_task_save_preserves_temporary_editor_return_identity() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.update(Event::Paste("exact request".into()));
        app.cursor = 4;
        app.command("goal");
        let mut snapshot = app.snapshot("/workspace");
        snapshot.id = 7;
        app.store_event(crate::store::Event::Saved(snapshot));
        app.input = "Local goal".into();
        app.cursor = app.input.len();
        app.apply_editor();
        assert_eq!(app.task_id, 7);
        assert!(app.composer_is_request());
        assert_eq!((app.input.as_str(), app.cursor), ("exact request", 4));
    }

    #[test]
    fn local_native_chat_reset_preserves_editor_and_never_prepares_a_request() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.planning.agent = crate::providers::Agent::OpenAI;
        app.update(Event::Paste("exact native follow-up".into()));
        app.cursor = 5;
        app.command("chat-new");
        assert!(app.composer_is_request());
        assert_eq!(
            (app.input.as_str(), app.cursor),
            ("exact native follow-up", 5)
        );
        assert!(app.planning.pending.is_none());
        assert!(app.pending_request.is_none());
        assert!(app.overlay.is_none());
    }

    #[test]
    fn advanced_session_entry_prepares_review_without_ordinary_send_intent() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.task_id = 7;
        app.editing = false;
        app.storage = StorageState::Saved;
        app.goal = "Saved task".into();
        let mut task = crate::store::Snapshot::empty("/workspace".into());
        task.id = 7;
        task.goal = app.goal.clone();
        app.tasks.push(task);
        app.command("session-new");
        assert_eq!(app.overlay, Some(Overlay::Planning));
        assert!(app.planning.busy());
        assert!(app.planning.pending.is_none());
        let claim = app.planning.work.as_ref().unwrap();
        assert_eq!((claim.task_id, claim.owner.partner), (7, app.lead.id));
        assert_eq!(app.planning.immutable_task().unwrap().goal, "Saved task");
        assert!(!app.planning.send_after_prepare);
        assert!(app.pending_request.is_none());
    }

    fn source_report() -> std::sync::Arc<crate::workspace::repo::Report> {
        use crate::workspace::repo;
        let snapshot = std::sync::Arc::new(repo::Snapshot {
            head: None,
            files: Default::default(),
            working_diff: repo::WorkingDiff::default(),
            complete: true,
            stable: true,
            warnings: Vec::new(),
        });
        std::sync::Arc::new(repo::Report {
            repository: repo::RepositoryIdentity {
                root: "/workspace".into(),
                git_root: Some("/workspace".into()),
                git_dir: Some("/workspace/.git".into()),
                storage_root: None,
            },
            baseline: std::sync::Arc::clone(&snapshot),
            current: snapshot,
            changes: Vec::new(),
            initial: true,
        })
    }

    fn source_capture() -> crate::workspace::context::Excerpt {
        crate::workspace::context::Excerpt {
            origin_run: None,
            id: 1,
            task_id: 7,
            root: "/workspace".into(),
            path: "sample.rs".into(),
            start_line: 1,
            end_line: 1,
            source_sha256: [7; 32],
            text: "exact captured context".into(),
            available: true,
        }
    }

    #[test]
    fn direct_source_actions_wait_for_catalogue_and_context_without_reinvocation() {
        use crate::workspace::context;
        for (width, height) in [(120, 36), (60, 18)] {
            for command in ["search", "basket", "assemble", "dispatch-preview"] {
                let mut app = App::new("/workspace".into(), width, height);
                app.task_id = 7;
                app.repository = Some(source_report());
                app.sources.reset(7);
                app.update(Event::Paste("before 漢字 suffix".into()));
                app.cursor = 7;
                app.command(command);
                assert!(app.pending_source_action.is_some());
                assert!(app.sources.editor.is_none());
                assert!(matches!(
                    app.sources.pending.take().unwrap().operation,
                    context::Operation::Catalogue { .. }
                ));
                app.sources.event(
                    7,
                    context::Event {
                        task_id: 7,
                        result: Ok(context::Response::Catalogue(Vec::new())),
                    },
                );
                app.settle_planning();
                assert!(app.pending_source_action.is_some());
                app.store_event(crate::store::Event::Context {
                    task_id: 7,
                    result: Ok(vec![source_capture()]),
                });
                app.settle_planning();
                assert!(app.pending_source_action.is_none());
                match command {
                    "search" => assert!(app.sources.editor.is_some()),
                    "basket" => assert!(matches!(
                        app.sources.mode,
                        super::super::sources::Mode::Basket
                    )),
                    _ => {
                        assert!(
                            matches!(app.sources.pending.as_ref().map(|request| &request.operation),
                            Some(context::Operation::Assemble { excerpts, dispatch, .. })
                            if excerpts == &vec![source_capture()] && *dispatch == (command == "dispatch-preview"))
                        );
                    }
                }
                let draft = app
                    .drafts
                    .iter()
                    .find(|draft| draft.field == crate::store::EditorField::Request)
                    .unwrap();
                assert_eq!(
                    (draft.text.as_str(), draft.cursor),
                    ("before 漢字 suffix", 7)
                );
                assert!(app.planning.pending.is_none());
            }
        }
    }

    #[test]
    fn pending_source_action_does_not_outlive_owner_back_failure_or_late_review() {
        use crate::workspace::context;
        for interruption in ["task", "partner", "back", "failure", "review"] {
            let mut app = App::new("/workspace".into(), 60, 18);
            app.task_id = 7;
            app.repository = Some(source_report());
            app.update(Event::Paste("retained request".into()));
            app.cursor = 4;
            app.command("search");
            assert!(app.pending_source_action.is_some());
            app.sources.pending.take();
            match interruption {
                "task" => app.task_id = 8,
                "partner" => app.lead.id += 1,
                "back" => app.close_overlay(),
                "review" => {
                    app.confirmation = Some(crate::app::Confirmation {
                        kind: crate::app::ConfirmationKind::Complete,
                        destructive: false,
                    });
                }
                _ => {}
            }
            app.sources.event(
                app.task_id,
                context::Event {
                    task_id: 7,
                    result: if interruption == "failure" {
                        Err("source evidence unavailable".into())
                    } else {
                        Ok(context::Response::Catalogue(Vec::new()))
                    },
                },
            );
            app.settle_planning();
            assert!(app.pending_source_action.is_none());
            assert!(app.sources.editor.is_none());
            if interruption == "review" {
                assert_eq!(
                    app.confirmation.unwrap().kind,
                    crate::app::ConfirmationKind::Complete
                );
            }
            if interruption == "failure" {
                assert_eq!(app.overlay, Some(Overlay::Sources));
                assert!(!app.sources.error.is_empty());
            }
            let draft = app
                .drafts
                .iter()
                .find(|draft| draft.field == crate::store::EditorField::Request)
                .unwrap();
            assert_eq!((draft.text.as_str(), draft.cursor), ("retained request", 4));
        }
    }

    #[test]
    fn initiating_enter_keeps_specialist_failure_and_its_explanation_visible() {
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = App::new("/workspace".into(), width, height);
            app.update(Event::Paste("before suffix".into()));
            app.cursor = 6;
            app.open_commands();
            app.command_popup.as_mut().unwrap().query = "add-hypothesis".into();
            app.command_popup.as_mut().unwrap().selected = Some(0);
            key(&mut app, KeyCode::Enter);
            assert_eq!(app.overlay, Some(Overlay::Workflows));
            assert!(!app.workflow.notice.is_empty());
            assert!(app.workflows.hypotheses.is_empty());
            assert!(app.workflow.editor.is_none());
            assert!(app.planning.pending.is_none());
            assert!(app.execution.active.is_none());
            key(&mut app, KeyCode::Esc);
            assert!(app.composer_is_request());
            assert_eq!((app.input.as_str(), app.cursor), ("before suffix", 6));
        }
    }

    #[test]
    fn restoring_another_tasks_overlay_binds_its_own_request_return() {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.task_id = 7;
        app.update(Event::Paste("task A request".into()));
        app.command("help");
        assert_eq!(app.composer_return_owner, Some((7, app.lead.id)));
        let mut task = crate::store::Snapshot::empty("/workspace".into());
        task.id = 8;
        task.lead_partner = 2;
        task.navigation.overlay = Some(2);
        task.partner_drafts.insert(
            2,
            crate::store::PartnerDrafts {
                drafts: vec![crate::store::Draft {
                    field: crate::store::EditorField::Request,
                    text: "task B 漢字 request".into(),
                    cursor: 7,
                }],
                editor_field: crate::store::EditorField::Request,
                editing: true,
                ..Default::default()
            },
        );
        app.load_task(task);
        assert_eq!(app.composer_return_owner, Some((8, 2)));
        assert_eq!(app.overlay, Some(Overlay::Help));
        key(&mut app, KeyCode::Esc);
        assert!(app.composer_is_request());
        assert_eq!((app.input.as_str(), app.cursor), ("task B 漢字 request", 7));
        assert_eq!(app.lead.id, 2);
    }

    fn deferred_picker_app() -> App {
        let mut app = App::new("/workspace".into(), 120, 36);
        app.task_id = 7;
        app.goal = "Saved task".into();
        app.update(Event::Paste("before suffix".into()));
        app.cursor = 6;
        let snapshot = app.snapshot("/workspace");
        app.save_submitted();
        app.store_event(crate::store::Event::Saved(snapshot));
        app.planning.reset(7);
        app.planning.thread_id = Some("owned-session".into());
        app.planning.catalogues.insert(
            crate::providers::Agent::OpenAI,
            crate::providers::ModelCatalogue {
                models: vec![crate::providers::ModelOption {
                    id: "exact-model".into(),
                    name: "Exact model".into(),
                    description: String::new(),
                    efforts: Vec::new(),
                    default_effort: None,
                }],
                current: None,
                source: "local metadata".into(),
                effort_note: None,
            },
        );
        app.command("provider");
        app.agents.use_for_task = Some(crate::providers::Agent::OpenAI.index());
        app.agents.pick = Some("model");
        app.use_selected_provider();
        app
    }

    #[test]
    fn ready_provider_selection_opens_model_picker_only_after_accepted_switch_review() {
        let mut app = deferred_picker_app();
        assert_eq!(app.planning.agent, crate::providers::Agent::Codex);
        assert_eq!(
            app.planning.switch_to,
            Some(crate::providers::Agent::OpenAI)
        );
        assert!(app.pending_provider_picker.is_some());
        assert!(app.planning.picker.is_none());
        app.planning.reviewed = true;
        app.planning.affirmative = true;
        key(&mut app, KeyCode::Enter);
        assert_eq!(app.planning.agent, crate::providers::Agent::OpenAI);
        assert!(app.pending_provider_picker.is_none());
        assert!(matches!(
            app.planning.picker,
            Some(super::super::planning::Picker::Model)
        ));
        assert!(app.planning.selection.model.is_none());
        assert!(app.planning.pending.is_none());
        key(&mut app, KeyCode::Esc);
        assert!(app.composer_is_request());
        assert_eq!((app.input.as_str(), app.cursor), ("before suffix", 6));
    }

    #[test]
    fn rejected_or_stale_provider_switch_never_launches_its_picker() {
        for interruption in ["reject", "back", "task", "partner", "route"] {
            let mut app = deferred_picker_app();
            assert!(app.pending_provider_picker.is_some());
            match interruption {
                "reject" => {
                    app.planning.reviewed = true;
                    app.planning.affirmative = false;
                    key(&mut app, KeyCode::Enter);
                }
                "back" => {
                    key(&mut app, KeyCode::Esc);
                }
                "task" => app.task_id = 8,
                "partner" => app.lead.id += 1,
                "route" => {
                    app.planning.agent = crate::providers::Agent::Anthropic;
                    app.planning.switch_to = None;
                }
                _ => unreachable!(),
            }
            app.settle_planning();
            assert!(app.pending_provider_picker.is_none());
            assert!(app.planning.picker.is_none());
            assert!(app.planning.pending.is_none());
            if matches!(interruption, "reject" | "back") {
                assert_eq!(app.planning.agent, crate::providers::Agent::Codex);
                assert!(app.composer_is_request());
                assert_eq!((app.input.as_str(), app.cursor), ("before suffix", 6));
            }
        }
    }

    #[test]
    fn selected_commit_authoring_preserves_owner_and_nonempty_command_draft() {
        for (width, height) in [(120, 36), (60, 18)] {
            let mut app = role_relay_app(width, height, 4);
            let owner = app.lead.clone();
            let request = (app.input.clone(), app.cursor);
            app.command = "[\"old-command\"]".into();
            let draft = crate::store::Draft {
                field: crate::store::EditorField::Command,
                text: "{\"selected_commit\":[\"새 파일.rs\"],\"message\":\"exact suffix\"}".into(),
                cursor: 8,
            };
            app.drafts.push(draft.clone());
            assert!(app.command("commit-edit"));
            assert_eq!(app.lead, owner);
            assert_eq!(app.command, "[\"old-command\"]");
            assert_eq!(
                (app.input.as_str(), app.cursor),
                (draft.text.as_str(), draft.cursor)
            );
            assert_eq!(app.editor_field, crate::store::EditorField::Command);
            assert!(app.drafts.iter().any(|saved| {
                saved.field == crate::store::EditorField::Request
                    && (saved.text.as_str(), saved.cursor) == (request.0.as_str(), request.1)
            }));
            assert!(app.execution.prepared.is_none());
            assert!(app.pending_command.is_none());
        }
    }

    #[test]
    fn command_and_alias_namespace_has_no_duplicates() {
        let mut seen = std::collections::HashSet::new();
        for (name, alias) in FORM_COMMANDS {
            assert!(seen.insert(name), "form command /{name} repeats");
            assert!(seen.insert(alias), "element alias /{alias} repeats");
        }
        let mut app = App::new("/workspace".into(), 120, 36);
        app.editing = false;
        for overlay in [
            None,
            Some(Overlay::Forms),
            Some(Overlay::Help),
            Some(Overlay::Inspector),
            Some(Overlay::Companion),
            Some(Overlay::Preview),
            Some(Overlay::Tasks),
            Some(Overlay::Criteria),
            Some(Overlay::Repository),
            Some(Overlay::Sources),
            Some(Overlay::Execution),
            Some(Overlay::Agents),
            Some(Overlay::Planning),
            Some(Overlay::Handoff),
            Some(Overlay::Images),
            Some(Overlay::Workflows),
            Some(Overlay::Memory),
            Some(Overlay::Party),
        ] {
            app.overlay = overlay;
            let choices = app.command_choices();
            let mut names = std::collections::HashSet::new();
            for choice in &choices {
                assert!(
                    names.insert(choice.command),
                    "duplicate command /{} on {overlay:?}",
                    choice.command
                );
            }
            for name in &seen {
                assert!(
                    names.contains(name),
                    "form command /{name} missing on {overlay:?}"
                );
            }
        }
    }
}

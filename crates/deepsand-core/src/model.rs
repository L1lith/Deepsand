//! Serializable domain types shared by the desktop app, the headless CLI and
//! every on-disk artefact Deepsand writes.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Bumped when the meaning of a stored default changes.
///
/// 2: hardening became the default. Stores written before this are migrated once, because
/// the old value was the default nobody chose and running without the seccomp profile is
/// what made the vsock escape reachable.
pub const STATE_VERSION: u32 = 2;

/// How a shared host path is exposed inside the sandbox.
///
/// Serialises as `"read"` / `"write"` so it matches the vocabulary the
/// in-container MCP bridge uses with the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    #[default]
    #[serde(rename = "read")]
    ReadOnly,
    #[serde(rename = "write")]
    ReadWrite,
}

impl Access {
    pub fn is_write(self) -> bool {
        matches!(self, Access::ReadWrite)
    }

    /// The `:ro` suffix Docker expects, or an empty string.
    pub fn volume_suffix(self) -> &'static str {
        if self.is_write() {
            ""
        } else {
            ":ro"
        }
    }

    pub fn label(self) -> &'static str {
        if self.is_write() {
            "read-write"
        } else {
            "read-only"
        }
    }
}

/// Egress policy for a sandbox.
///
/// `Allowlisted` is the default: DNS, the model endpoint, the hosts on the operator's
/// allowlist, and any local address the allowlist names, and nothing else. `Internet`
/// allows anything that is not on the local network. `Full` is an explicit opt-out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum NetworkPolicy {
    /// `--network none`.
    None,
    /// Public egress allowed; host, LAN, link-local and metadata blocked.
    Internet,
    /// Only DNS, the model endpoint, and what the allowlist names are reachable.
    ///
    /// **Written to disk as `restricted`**, the name this mode had before the allowlist
    /// could express addresses and ports. Reading accepts both names; writing uses the
    /// older one, deliberately.
    ///
    /// The reason is a real data loss, twice over. The state file lives in a directory
    /// shared by the installed app and any development build, and an older build cannot
    /// read a variant it has never heard of: it reports the *whole file* as corrupt, sets
    /// it aside, and starts with an empty project list -- five projects, in the incident
    /// that led here. Keeping the on-disk name at the older of the two means every build
    /// in circulation can read what this one writes. `allowlisted` is what the mode is
    /// called everywhere a person reads it: the UI, the plan preview, and the snapshot
    /// the bridge is handed.
    ///
    /// So changing this name again means either reading the new one as well (an alias, as
    /// here) or waiting until no build that predates it is installed anywhere.
    #[serde(rename = "restricted", alias = "allowlisted")]
    Allowlisted {
        #[serde(default)]
        allow: Vec<String>,
    },
    /// No policy applied at all, including the host's own network.
    Full,
}

impl Default for NetworkPolicy {
    /// Default-deny: a new project may reach the model endpoint, its enabled tools'
    /// hosts, and the global allowlist (the package registries), and nothing else.
    ///
    /// This is the default because the alternative is a sandbox that can reach the
    /// operator's whole network by accident. `Internet` is still one click away and
    /// is the honest choice for work that genuinely needs the open web; the point is
    /// that it should be chosen rather than inherited.
    ///
    /// Projects created before this change keep whatever mode they were stored with,
    /// so nothing silently starts being blocked.
    fn default() -> Self {
        NetworkPolicy::Allowlisted { allow: Vec::new() }
    }
}

impl NetworkPolicy {
    pub fn mode_str(&self) -> &'static str {
        match self {
            NetworkPolicy::None => "none",
            NetworkPolicy::Internet => "internet",
            NetworkPolicy::Allowlisted { .. } => "allowlisted",
            NetworkPolicy::Full => "full",
        }
    }

    /// Whether the container needs `CAP_NET_ADMIN` so the entrypoint can
    /// install kernel-level rules.
    /// Whether the in-container egress rules have to be installed.
    ///
    /// `none` is included: it no longer means "no interfaces", it means "only the
    /// model API", and enforcing that needs the same rules as allowlisted mode.
    pub fn needs_netfilter(&self) -> bool {
        matches!(
            self,
            NetworkPolicy::None | NetworkPolicy::Internet | NetworkPolicy::Allowlisted { .. }
        )
    }

    /// Whether egress goes through the Deepsand proxy running on the host.
    ///
    /// True for `none` as well as `allowlisted`, because a sandbox that may reach
    /// exactly one destination reaches it the same way it reaches many.
    /// Whether this mode needs the allowlisting egress proxy.
    ///
    /// Only `allowlisted` does. `none` means "the model API and nothing else", which the
    /// model's own addresses already express, and the proxy cannot deliver the model
    /// anyway: the client builds its own dispatcher and ignores `HTTP_PROXY`.
    pub fn uses_proxy(&self) -> bool {
        matches!(self, NetworkPolicy::Allowlisted { .. })
    }

    /// Whether the project's own allowlist is consulted on top of the mandatory
    /// hosts. `none` deliberately ignores it: that mode means the model API and
    /// nothing else, whatever the project has listed.
    pub fn honours_allowlist(&self) -> bool {
        matches!(self, NetworkPolicy::Allowlisted { .. })
    }

    pub fn allowlist(&self) -> &[String] {
        match self {
            NetworkPolicy::Allowlisted { allow } => allow,
            _ => &[],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialSource {
    /// Read `~/.deepcode/settings.json` from the operator's machine each start.
    InheritHost,
    /// Use the credentials stored on the project.
    Project,
}

impl Default for CredentialSource {
    fn default() -> Self {
        CredentialSource::InheritHost
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Credentials {
    #[serde(default)]
    pub source: CredentialSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Extra variables merged into the generated `settings.json` `env` block.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_env: BTreeMap<String, String>,
}

impl Credentials {
    pub fn has_api_key(&self) -> bool {
        self.api_key.as_ref().is_some_and(|k| !k.trim().is_empty())
    }

    /// Never log or display a key in full.
    pub fn masked_api_key(&self) -> Option<String> {
        let key = self.api_key.as_deref()?.trim();
        if key.is_empty() {
            return None;
        }
        let tail: String = key.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
        Some(format!("****{tail}"))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub memory_mb: u64,
    /// Fractional CPUs, e.g. `2.0`.
    pub cpus: f32,
    pub pids_limit: u32,
    pub tmpfs_mb: u64,
    pub stop_timeout_s: u32,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            memory_mb: 4096,
            cpus: 2.0,
            pids_limit: 512,
            tmpfs_mb: 2048,
            stop_timeout_s: 10,
        }
    }
}

/// How strict DeepCode's own in-container permission prompts should be.
///
/// The container is the real boundary, so `AllowAll` is the sane default and
/// keeps the TUI free of prompts that cannot actually protect anything the
/// sandbox boundary does not already protect. `Strict` surfaces DeepCode's
/// native prompts in the terminal pane for operators who want the extra
/// friction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeepCodeMode {
    AllowAll,
    Strict,
}

impl Default for DeepCodeMode {
    fn default() -> Self {
        DeepCodeMode::AllowAll
    }
}

/// Where a project's standing instructions come from.
///
/// Not DeepCode's `userPrompt`, which is the message somebody types into the CLI: this is the text
/// the model is given *before* anybody types anything, so it is what every session in the project
/// starts from. Three answers rather than a flag next to a string, because "use the app-wide one",
/// "use mine" and "send none" are three intentions, and only the middle one needs a text box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserPromptMode {
    /// Use the operator's app-wide prompt. The default, so setting one app-wide takes effect
    /// everywhere without an edit per project.
    Global,
    /// Use this project's own text, whatever the app-wide one says.
    Custom,
    /// Send none, even though an app-wide one is set -- for a project the operator wants the model
    /// to work on from the repository alone.
    Off,
}

impl Default for UserPromptMode {
    fn default() -> Self {
        UserPromptMode::Global
    }
}

impl UserPromptMode {
    pub fn as_str(self) -> &'static str {
        match self {
            UserPromptMode::Global => "global",
            UserPromptMode::Custom => "custom",
            UserPromptMode::Off => "off",
        }
    }

    /// The label the window puts on the segment.
    pub fn label(self) -> &'static str {
        match self {
            UserPromptMode::Global => "Global",
            UserPromptMode::Custom => "Custom",
            UserPromptMode::Off => "Off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    /// Not thinking at all. Serialised as `none`, which is what the operator asked
    /// for; the CLI expresses it as `thinkingEnabled: false` rather than as an effort
    /// value, so [`Self::as_str`] returns something the CLI would reject as an effort
    /// and the settings writer translates it instead.
    Off,
    Low,
    High,
    Max,
    /// Defer to the host's `settings.json`. The switch stops deciding.
    Default,
}

impl Default for ReasoningEffort {
    fn default() -> Self {
        // Deferring, so a project nobody has touched behaves the way the operator's
        // own DeepCode installation does.
        ReasoningEffort::Default
    }
}

impl ReasoningEffort {
    /// Every state, in the order the switch presents them: least to most thinking.
    pub const ALL: [ReasoningEffort; 5] = [
        ReasoningEffort::Off,
        ReasoningEffort::Low,
        ReasoningEffort::High,
        ReasoningEffort::Max,
        ReasoningEffort::Default,
    ];

    /// The wire and storage value. `none` is not a `reasoningEffort` the CLI accepts;
    /// it is `thinkingEnabled: false`. See [`Self::is_thinking`].
    pub fn as_str(self) -> &'static str {
        match self {
            ReasoningEffort::Off => "none",
            ReasoningEffort::Low => "low",
            ReasoningEffort::High => "high",
            ReasoningEffort::Max => "max",
            ReasoningEffort::Default => "default",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" | "off" => Some(ReasoningEffort::Off),
            "low" => Some(ReasoningEffort::Low),
            "high" => Some(ReasoningEffort::High),
            "max" => Some(ReasoningEffort::Max),
            "default" => Some(ReasoningEffort::Default),
            _ => None,
        }
    }

    /// Whether thinking happens at all. `none` is the only state where it does not.
    pub fn is_thinking(self) -> bool {
        !matches!(self, ReasoningEffort::Off)
    }

    /// Whether the switch decides, or defers to the host's settings file.
    pub fn is_deferring(self) -> bool {
        matches!(self, ReasoningEffort::Default)
    }

    /// The `reasoningEffort` to write. Only meaningful when thinking is on; when it
    /// is off the value is ignored by the CLI, so the cheapest valid one is written.
    pub fn effort_value(self) -> &'static str {
        match self {
            ReasoningEffort::Low => "low",
            ReasoningEffort::Max => "max",
            // `none` is not a valid effort, and `default` is resolved before it gets
            // here. `high` is the documented fallback.
            ReasoningEffort::Off | ReasoningEffort::High | ReasoningEffort::Default => "high",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ReasoningEffort::Off => "Off",
            ReasoningEffort::Low => "Quick",
            ReasoningEffort::High => "Balanced",
            ReasoningEffort::Max => "Deep",
            ReasoningEffort::Default => "Default",
        }
    }

    /// A sentence for the tooltip, because "Default" alone does not say what it does.
    pub fn description(self) -> &'static str {
        match self {
            ReasoningEffort::Off => "Do not think before answering. Fastest, and least careful.",
            ReasoningEffort::Low => "A little thinking. Good for small, well-specified edits.",
            ReasoningEffort::High => "Moderate thinking. The sensible default for real work.",
            ReasoningEffort::Max => "Think as hard as the model can. Slowest and most expensive.",
            ReasoningEffort::Default => {
                "Leave it to your DeepCode settings.json. Falls back to Balanced if that file \
                 says nothing."
            }
        }
    }
}

/// The three answers a project can give for one tool.
///
/// `Default` is the normal value: the project has no opinion, and the effective answer is
/// resolved from the operator's global tool defaults first, then Deepsand's built-in defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ToolMode {
    Enabled,
    Disabled,
    #[default]
    Default,
}

impl ToolMode {
    /// Resolve one mode against the global default and the app's built-in default.
    pub fn resolve(self, global: Option<ToolMode>, app_default: bool) -> bool {
        match self {
            ToolMode::Enabled => true,
            ToolMode::Disabled => false,
            ToolMode::Default => match global.unwrap_or(ToolMode::Default) {
                ToolMode::Enabled => true,
                ToolMode::Disabled => false,
                ToolMode::Default => app_default,
            },
        }
    }
}

/// The per-project answer for automatically sending `/continue` when a project starts.
///
/// `Default` inherits the global `AppSettings::auto_continue_on_start`; a project can opt in
/// or out regardless of the global answer. Like `ToolMode`, it is stored as a lowercase string,
/// but this is a separate setting: tool defaults must not change conversation behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AutoContinueMode {
    Enabled,
    Disabled,
    #[default]
    Default,
}

impl AutoContinueMode {
    pub fn resolve(self, global: bool) -> bool {
        match self {
            AutoContinueMode::Enabled => true,
            AutoContinueMode::Disabled => false,
            AutoContinueMode::Default => global,
        }
    }
}

/// Pseudo tool ids for the two agent-interface capabilities.
pub const PRESENT_HTML_TOOL: &str = "present_html";
pub const SHOW_IMAGE_TOOL: &str = "show_image";

#[derive(Debug, Clone, Serialize, Deserialize)]
/// How hard the model is asked to think before answering.
///
/// The three values are DeepCode's own (`ReasoningEffort = "low" | "high" | "max"`),
/// not an invented scale, so the switch in the GUI maps onto the setting the CLI
/// actually reads rather than onto something Deepsand would have to translate.
pub struct Project {
    pub id: String,
    pub name: String,
    /// Docker-safe short name used for container, volume and network names.
    pub slug: String,
    /// Canonical absolute host path that becomes `/workspace`.
    pub root_dir: String,
    pub created_at_ms: i64,
    #[serde(default)]
    pub network: NetworkPolicy,
    #[serde(default)]
    pub limits: ResourceLimits,
    #[serde(default)]
    pub credentials: Credentials,
    #[serde(default)]
    pub deepcode_mode: DeepCodeMode,
    /// Optional pre-declared roots. When a requested path falls inside one of
    /// these the grant is applied without a container restart.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowed_roots: Vec<String>,
    /// Host paths the operator refused with "Don't ask again", and everything beneath them.
    ///
    /// Stored canonical so the comparison is against the path the operator actually saw.
    /// This is a decision the host enforces (no mount is ever created for one of these),
    /// not a note to the model. Additive and skipped when empty, so an older build reads a
    /// file that has one without noticing it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_paths: Vec<String>,
    /// Hosts the operator refused with "Don't ask again", and all of their subdomains.
    ///
    /// Kept beside the network policy rather than inside it, so a block survives a change of
    /// mode. Its deny rules are merged into the effective allowlist at plan time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_hosts: Vec<String>,
    /// How hard the model should think. Read when the sandbox's configuration is
    /// generated, so a change takes effect for the next session.
    #[serde(default)]
    pub reasoning_effort: ReasoningEffort,
    /// Tool ids switched on for this project's image.
    ///
    /// `None` means "the catalogue defaults". An explicit list is honoured as given,
    /// including an empty one, so switching every tool off is expressible rather
    /// than being indistinguishable from never having chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<String>>,
    /// This project's per-tool answer: enabled, disabled, or defer to the global defaults.
    ///
    /// New projects leave this empty and set `tool_modes_initialized`, which means every
    /// catalogue tool and both agent-interface capabilities resolve from the global defaults.
    /// An older project has `false` here and keeps the exact selection its `tools` field
    /// already describes until the operator changes one tool.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tool_modes: BTreeMap<String, ToolMode>,
    /// Whether the project has joined the tri-state tool model.
    ///
    /// Kept separate from the map so "every tool is Default" (an empty map) is distinguishable
    /// from "this project predates the tri-state model" (also an empty map). Additive and
    /// ignored by older builds, which continue to read `tools`.
    #[serde(default)]
    pub tool_modes_initialized: bool,
    /// Debian packages this project's agent asked for and the operator approved.
    ///
    /// They are installed by the image build, as root, beside the tools -- the sandbox
    /// itself has no root and a read-only root filesystem, so an `apt-get install` inside
    /// a session can never work. Stored normalised (`packages::normalise`), because this
    /// list is an input to the image tag and to the build's command line.
    ///
    /// Additive and skipped when empty, so a file that has one is still readable by an
    /// older build and a project that never asked for a package does not grow the field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub packages: Vec<String>,
    /// Secrets that are stored but deliberately not handed to the sandbox.
    ///
    /// Kept on the project rather than in the encrypted store: the store is one map of name
    /// to value, and whether a secret may be used is a decision about the project rather than
    /// part of the secret. Names are matched exactly, as environment variables are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled_secrets: Vec<String>,
    /// Whether the sandbox may ask for anything at all.
    ///
    /// On by default, and that default is the point: a sandbox that cannot ask is a
    /// sandbox that stops at the first thing it does not have, so turning this off is
    /// a deliberate choice the operator makes — most often from a request dialog that
    /// has become noise, which is why the dialog can set it too.
    ///
    /// This is enforced on the host as well as advertised to the bridge: the spool is
    /// writable by the sandbox, so a bridge that honours the flag is a courtesy to the
    /// model, not the control. See `docs/SECURITY.md`, "The request spool is not
    /// authenticated".
    #[serde(default = "yes")]
    pub requests_enabled: bool,
    /// Whether the agent may show a static HTML preview in the Deepsand window.
    ///
    /// Off by default. This is a display capability rather than an image tool: the host
    /// sanitises the markup and renders it in a sandboxed, scriptless document. The bridge
    /// reads the snapshot copy of this flag to decide whether to offer the tool, and the
    /// host refuses a request written straight into the spool that ignores it.
    #[serde(default)]
    pub present_html: bool,
    /// Whether the agent may show one image from the sandbox in the Deepsand window.
    ///
    /// Off by default, and separate from `present_html`: a project may want one and not
    /// the other, and the binary that reads the file is not the same decision as rendering
    /// arbitrary markup.
    #[serde(default)]
    pub show_image: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// Start this project again when Deepsand starts, if it was running when it last ended.
    ///
    /// Off by default: a sandbox is a privilege and a resource, and coming back on its own is a
    /// thing an operator asks for rather than something they discover. What it acts on is
    /// `was_running` below, not "has a session volume" -- a project stopped by hand last week must
    /// not come back because it once ran.
    #[serde(default)]
    pub resume_on_launch: bool,
    /// Whether starting this project from an earlier conversation sends `/continue`
    /// automatically. `Default` inherits the global setting; `Enabled` or `Disabled` overrides
    /// it for this project.
    #[serde(default)]
    pub auto_continue_on_start: AutoContinueMode,
    /// Whether this project's session was live the last time the app ended.
    ///
    /// Written on shutdown, for every project, so that a project stopped by hand is remembered as
    /// stopped. This is state rather than a setting, which is why nothing in the window writes it.
    #[serde(default)]
    pub was_running: bool,
    /// Which standing instructions this project's sessions are given.
    #[serde(default)]
    pub user_prompt_mode: UserPromptMode,
    /// This project's own instructions, used when the mode is [`UserPromptMode::Custom`].
    ///
    /// Kept even while the mode is something else, so switching to `Global` for a week and back
    /// does not lose what was written. Skipped when empty rather than written as `""`, so a project
    /// that has never had one does not grow the field.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub user_prompt: String,
    /// The operator's task queue for this project. Additive and skipped when empty, so a
    /// project that has never used tasks does not grow the state file and an older build
    /// reads the rest of the project unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<crate::tasks::TaskItem>,
}

impl Project {
    pub fn container_name(&self) -> String {
        format!("deepsand-{}", self.slug)
    }

    pub fn state_volume(&self) -> String {
        format!("deepsand-state-{}", self.slug)
    }

    pub fn network_name(&self) -> String {
        format!("deepsand-net-{}", self.slug)
    }

    /// The container path that arbitrary DeepCode generated names never land in.
    pub fn workspace_mount() -> &'static str {
        "/workspace"
    }

    /// Whether this project is started when Deepsand opens.
    ///
    /// `was_running` is the gate: a project stopped by hand must not return just because a
    /// setting is on. The global setting widens the opt-in to every project that was running;
    /// the per-project setting remains the narrower answer.
    pub fn wants_resume_on_launch(&self, global: bool) -> bool {
        self.was_running && (global || self.resume_on_launch)
    }

    /// Whether a start that resumes an earlier conversation should send `/continue` itself.
    pub fn auto_continues_on_start(&self, global: bool) -> bool {
        self.auto_continue_on_start.resolve(global)
    }

    /// This project's answer for one tool, before global and app defaults are applied.
    ///
    /// A project from before the tri-state model keeps whatever its old boolean or selected
    /// list said. That is what makes opening an existing project safe: nothing is silently
    /// switched on merely because the model gained a new field.
    pub fn tool_mode(&self, id: &str) -> ToolMode {
        if self.tool_modes_initialized {
            return self.tool_modes.get(id).copied().unwrap_or(ToolMode::Default);
        }
        match id {
            PRESENT_HTML_TOOL => {
                if self.present_html {
                    ToolMode::Enabled
                } else {
                    ToolMode::Disabled
                }
            }
            SHOW_IMAGE_TOOL => {
                if self.show_image {
                    ToolMode::Enabled
                } else {
                    ToolMode::Disabled
                }
            }
            _ => {
                let selected = match &self.tools {
                    Some(ids) => ids.iter().any(|selected| selected == id),
                    None => crate::tools::resolve(None)
                        .iter()
                        .any(|tool| tool.id == id),
                };
                if selected {
                    ToolMode::Enabled
                } else {
                    ToolMode::Disabled
                }
            }
        }
    }

    /// The catalogue tools that will actually be installed for this project.
    ///
    /// Initialised projects resolve every entry through their own mode, then the global
    /// default, then the app default. Projects from before the model keep their frozen
    /// selection or legacy list exactly.
    pub fn effective_tools(&self, app: &AppSettings) -> Vec<String> {
        if !self.tool_modes_initialized {
            return crate::tools::resolve(self.tools.as_deref())
                .iter()
                .map(|tool| tool.id.to_string())
                .collect();
        }
        let ids: Vec<String> = crate::tools::catalogue_in_display_order()
            .iter()
            .filter(|tool| {
                self.tool_mode(tool.id).resolve(
                    Some(app.global_tool_mode(tool.id)),
                    app_default_tool_enabled(tool.id),
                )
            })
            .map(|tool| tool.id.to_string())
            .collect();
        crate::tools::resolve(Some(&ids))
            .iter()
            .map(|tool| tool.id.to_string())
            .collect()
    }

    pub fn present_html_enabled(&self, app: &AppSettings) -> bool {
        if !self.tool_modes_initialized {
            return self.present_html;
        }
        self.tool_mode(PRESENT_HTML_TOOL).resolve(
            Some(app.global_tool_mode(PRESENT_HTML_TOOL)),
            app_default_tool_enabled(PRESENT_HTML_TOOL),
        )
    }

    pub fn show_image_enabled(&self, app: &AppSettings) -> bool {
        if !self.tool_modes_initialized {
            return self.show_image;
        }
        self.tool_mode(SHOW_IMAGE_TOOL).resolve(
            Some(app.global_tool_mode(SHOW_IMAGE_TOOL)),
            app_default_tool_enabled(SHOW_IMAGE_TOOL),
        )
    }

    /// Join the tri-state model without changing any current answer.
    ///
    /// Used the first time a project's tool mode is edited. Every current answer is written
    /// as Enabled or Disabled before the edit, so changing one tool cannot quietly change
    /// another that was still following the old selection list.
    pub fn seed_tool_modes(&mut self) {
        if self.tool_modes_initialized {
            return;
        }
        for tool in crate::tools::catalogue_in_display_order() {
            self.tool_modes
                .insert(tool.id.to_string(), self.tool_mode(tool.id));
        }
        for id in [PRESENT_HTML_TOOL, SHOW_IMAGE_TOOL] {
            self.tool_modes.insert(id.to_string(), self.tool_mode(id));
        }
        self.tool_modes_initialized = true;
    }

    /// True when `path` falls inside a pre-declared root, which means granting
    /// it needs no new bind mount and therefore no container recreation.
    pub fn path_is_predeclared(&self, path: &std::path::Path) -> bool {
        self.allowed_roots
            .iter()
            .any(|root| crate::paths::is_within(std::path::Path::new(root), path))
    }

    /// The allowlist the egress layer actually gets: the project's entries plus one deny
    /// per blocked host (and one for its subdomains).
    ///
    /// Blocks live beside the policy so they survive a mode change, and are merged here so
    /// there is one place that answers "what does this project's list say". A deny rule
    /// wins over any allow, including the global list's.
    pub fn effective_allowlist(&self) -> Vec<String> {
        let mut entries = self.network.allowlist().to_vec();
        entries.extend(crate::blocks::deny_entries(&self.blocked_hosts));
        entries
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantSource {
    /// Added by the operator from the settings panel.
    User,
    /// Approved by the operator in response to a DeepCode request.
    Request,
    /// Derived from a pre-declared allowed root.
    AllowedRoot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grant {
    pub id: String,
    pub project_id: String,
    /// Canonical absolute host path.
    pub host_path: String,
    /// Where it appears inside the sandbox, always under `/grants`.
    pub container_path: String,
    pub slug: String,
    #[serde(default)]
    pub access: Access,
    /// Short human label shown in the UI.
    #[serde(default)]
    pub label: String,
    /// Why it was granted, shown in the permissions panel.
    #[serde(default)]
    pub purpose: String,
    #[serde(default = "Grant::default_source")]
    pub source: GrantSource,
    pub created_at_ms: i64,
    /// Set for time-boxed grants; the broker revokes them once past.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
}

impl Grant {
    fn default_source() -> GrantSource {
        GrantSource::User
    }

    pub fn is_expired(&self, now_ms: i64) -> bool {
        self.expires_at_ms.is_some_and(|t| now_ms >= t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeccompProfile {
    /// Whatever the container runtime ships by default.
    Default,
    /// Deepsand's additive denylist, from `runtime/seccomp-hardened.json`.
    Hardened,
}

impl Default for SeccompProfile {
    /// Hardened.
    ///
    /// This is what a store without the field deserialises to, so leaving it on
    /// `Default` would have quietly kept the permissive profile for every existing
    /// project however the struct literal was written.
    fn default() -> Self {
        SeccompProfile::Hardened
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecuritySettings {
    #[serde(default)]
    pub seccomp: SeccompProfile,
    /// Mount the root filesystem read-only. Turning this off is a downgrade.
    #[serde(default = "yes")]
    pub read_only_rootfs: bool,
    /// Refuse to start a sandbox if the kernel-level egress policy could not be
    /// applied.
    #[serde(default = "yes")]
    pub netfilter_required: bool,
    #[serde(default = "yes")]
    pub no_new_privileges: bool,
    /// Ask the runtime for an AppArmor profile. Only meaningful on Linux hosts.
    #[serde(default = "yes")]
    pub apparmor: bool,
    /// Mount `/tmp` with `noexec`. Off by default because some toolchains
    /// execute from temporary directories.
    #[serde(default)]
    pub tmpfs_noexec: bool,
}

fn yes() -> bool {
    true
}

impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            // Hardened, not Docker's default. This control is what denies AF_VSOCK and
            // the non-IP socket families, and a default installation was running without
            // it -- which is how the sandbox in the assessment could open a vsock socket
            // and reach the VM's root shell. A security control that is off unless
            // somebody turns it on is not a control.
            seccomp: SeccompProfile::Hardened,
            read_only_rootfs: true,
            netfilter_required: true,
            no_new_privileges: true,
            apparmor: true,
            tmpfs_noexec: false,
        }
    }
}

/// What Deepsand should do when the operator logs in.
///
/// Three options rather than a switch, because "start with the computer" and "start with the
/// computer and take over the screen" are different intentions. `Background` is for an operator
/// who wants their sandboxes and their tray icon waiting without a window appearing over
/// whatever they were doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartupMode {
    #[default]
    Off,
    /// Start at login with no window; the tray icon is the way in.
    Background,
    /// Start at login with the window showing, which is what the earlier boolean meant.
    Foreground,
}

impl StartupMode {
    pub fn as_str(self) -> &'static str {
        match self {
            StartupMode::Off => "off",
            StartupMode::Background => "background",
            StartupMode::Foreground => "foreground",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "off" | "false" | "no" => Some(StartupMode::Off),
            "background" | "tray" | "minimised" | "minimized" => Some(StartupMode::Background),
            "foreground" | "window" | "on" | "true" | "yes" => Some(StartupMode::Foreground),
            _ => None,
        }
    }

    /// Whether the operating system should have a startup entry at all.
    pub fn is_on(self) -> bool {
        !matches!(self, StartupMode::Off)
    }

    /// Whether the window should stay hidden when started this way.
    pub fn starts_hidden(self) -> bool {
        matches!(self, StartupMode::Background)
    }
}

impl std::fmt::Display for StartupMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl serde::Serialize for StartupMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

/// Reads the three names, and the boolean this replaced.
///
/// `start_at_login: true` used to mean "start with the computer", which is the default here:
/// losing it silently because the field grew a third state would be a small betrayal of whoever
/// had turned it on.
impl<'de> serde::Deserialize<'de> for StartupMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = StartupMode;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a startup mode (off, background, foreground), or the boolean it replaced")
            }

            fn visit_bool<E: serde::de::Error>(self, on: bool) -> Result<StartupMode, E> {
                Ok(if on {
                    StartupMode::Foreground
                } else {
                    StartupMode::Off
                })
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<StartupMode, E> {
                StartupMode::from_str(value).ok_or_else(|| {
                    serde::de::Error::custom(format!("unknown startup mode {value:?}"))
                })
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

/// One sound event's chosen sound and gain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventSoundSettings {
    /// A built-in preset id, an uploaded custom sound's id, or empty for the event's
    /// built-in default. Empty is what an older state file deserializes to.
    #[serde(default)]
    pub sound: String,
    /// Volume percentage. 100 is the normal mix; values above 100 amplify quiet sounds.
    #[serde(default = "default_sound_volume")]
    pub volume: f32,
}

fn default_sound_volume() -> f32 {
    100.0
}

impl EventSoundSettings {
    fn preset(id: &str) -> Self {
        Self {
            sound: id.to_string(),
            volume: default_sound_volume(),
        }
    }
}

impl Default for EventSoundSettings {
    fn default() -> Self {
        Self {
            sound: String::new(),
            volume: default_sound_volume(),
        }
    }
}

/// An uploaded audio file copied into Deepsand's own data directory.
///
/// Only the metadata lives in the state file; the audio bytes stay beside it under
/// `<data_dir>/sounds`, so the settings document never carries megabytes of media and
/// an older build still reads it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSound {
    /// Stable id assigned at import, used by an event's `sound` field.
    #[serde(default)]
    pub id: String,
    /// Display name derived from the uploaded file's name.
    #[serde(default)]
    pub name: String,
    /// File name inside Deepsand's sounds directory. Never a host path.
    #[serde(default)]
    pub file: String,
    /// MIME type recorded from the extension, for the webview's decoder.
    #[serde(default)]
    pub mime: String,
    /// Original size in bytes.
    #[serde(default)]
    pub bytes: u64,
}

/// Sound-effect settings for events that need the operator's attention.
///
/// Additive and default-off, so an older state file reads exactly as the operator expects
/// and an older build simply ignores the field. The two conditions are independent gates:
/// when both are on, a sound plays only if both hold.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundEffectsSettings {
    /// Master switch. Off by default.
    #[serde(default)]
    pub enabled: bool,
    /// Only play when the operator has not touched the mouse or keyboard for `afk_seconds`.
    #[serde(default)]
    pub only_when_afk: bool,
    /// Only play when the Deepsand window does not have focus.
    #[serde(default)]
    pub only_when_unfocused: bool,
    /// Seconds of inactivity in Deepsand before the operator counts as away.
    #[serde(default = "default_afk_seconds")]
    pub afk_seconds: u32,
    /// Sound when the agent asks for permission or needs an answer.
    #[serde(default = "yes")]
    pub on_request: bool,
    /// Sound when the agent shows a presentation.
    #[serde(default = "yes")]
    pub on_presentation: bool,
    /// Sound when a runtime image build finishes, successfully or not.
    #[serde(default = "yes")]
    pub on_build: bool,
    /// Sound when a sandbox stops unexpectedly or fails to start.
    #[serde(default = "yes")]
    pub on_session_exit: bool,
    /// Sound choice and volume for permission/answer requests.
    #[serde(default)]
    pub request: EventSoundSettings,
    /// Sound choice and volume for presentations.
    #[serde(default)]
    pub presentation: EventSoundSettings,
    /// Sound choice and volume for finished runtime image builds.
    #[serde(default)]
    pub build: EventSoundSettings,
    /// Sound choice and volume for unexpected sandbox stops and failed starts.
    #[serde(default)]
    pub session: EventSoundSettings,
    /// Audio files the operator uploaded, stored under `<data_dir>/sounds`.
    #[serde(default)]
    pub custom_sounds: Vec<CustomSound>,
}

fn default_afk_seconds() -> u32 {
    60
}

impl Default for SoundEffectsSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            only_when_afk: false,
            only_when_unfocused: false,
            afk_seconds: default_afk_seconds(),
            on_request: true,
            on_presentation: true,
            on_build: true,
            on_session_exit: true,
            request: EventSoundSettings::preset("request"),
            presentation: EventSoundSettings::preset("presentation"),
            build: EventSoundSettings::preset("success"),
            session: EventSoundSettings::preset("failure"),
            custom_sounds: Vec::new(),
        }
    }
}

/// The colour theme the window renders in.
///
/// Additive and defaulting to the original dark theme, so an older state file reads as
/// `Midnight` and an older build ignores the field without reporting the file as corrupt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppTheme {
    #[default]
    Midnight,
    Candy,
    Daylight,
    Aero,
    Ember,
    Dino,
    Vaporwave,
}

/// Atmosphere palette for the Vaporwave sunset scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum VaporwavePalette {
    #[default]
    MagentaSunset,
    MiamiAqua,
    ChromeMidnight,
}

/// Configuration for the Vaporwave theme's procedural sunset horizon.
///
/// Additive and defaulted: an older state file reads the default scene, and an older
/// build ignores the field without reporting the file as corrupt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaporwaveSettings {
    #[serde(default)]
    pub palette: VaporwavePalette,
    /// Horizon-speed dial in BPM (the UI clamps to 60–160).
    #[serde(default = "default_vaporwave_bpm")]
    pub bpm: u32,
    #[serde(default)]
    pub scanlines: bool,
}

fn default_vaporwave_bpm() -> u32 {
    112
}

impl Default for VaporwaveSettings {
    fn default() -> Self {
        Self {
            palette: VaporwavePalette::MagentaSunset,
            bpm: default_vaporwave_bpm(),
            scanlines: false,
        }
    }
}

fn default_theme_animation_speed() -> u32 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// Runtime image tag.
    #[serde(default = "default_image")]
    pub image: String,
    #[serde(default)]
    pub default_network: NetworkPolicy,
    #[serde(default)]
    pub default_limits: ResourceLimits,
    #[serde(default)]
    pub security: SecuritySettings,
    /// Hosts the `Restricted` network mode's proxy is allowed to reach.
    #[serde(default = "default_egress_allowlist")]
    pub egress_allowlist: Vec<String>,
    /// Restart the sandbox automatically when a new grant is approved.
    #[serde(default = "yes")]
    pub auto_restart_on_grant: bool,
    /// Resume every project that was running when the app last closed.
    ///
    /// Global rather than per project: this is the operator saying "bring my work back when I
    /// open Deepsand", not a property of one sandbox. The per-project `resume_on_launch` flag
    /// remains the narrower opt-in; either one starts the sandbox. What the resumed
    /// conversation does next is the separate `auto_continue_on_start` setting. Off by
    /// default, because a sandbox is a resource and starting one on its own is something an
    /// operator asks for rather than something they discover.
    #[serde(default)]
    pub auto_resume_on_launch: bool,
    /// Send `/continue` automatically when a project starts from an earlier conversation.
    ///
    /// On by default: resuming a project normally means continuing the work, and typing
    /// `/continue` every time is a step with no decision in it. A fresh project with no
    /// earlier session is unaffected, and a project's own `auto_continue_on_start` can
    /// override this global answer.
    #[serde(default = "yes")]
    pub auto_continue_on_start: bool,
    /// Default completion rule for tasks that have no per-task override.
    ///
    /// Additive and default `Silent`, so existing tasks and state files keep their previous
    /// behaviour. `ImageApproval` refuses the agent's `deepsand_task_complete` and requires
    /// the operator to approve a task-review image (or mark the task done themselves).
    #[serde(default)]
    pub task_completion_policy: crate::tasks::TaskCompletionPolicy,
    /// Show a desktop notification when DeepCode asks for something.
    #[serde(default = "yes")]
    pub notify_on_request: bool,
    /// Short sound effects for events that need attention while the operator is elsewhere.
    ///
    /// Additive and default-off: an older state file reads as no sound effects, and an older
    /// build ignores the field without reporting the file as corrupt.
    #[serde(default)]
    pub sound_effects: SoundEffectsSettings,
    /// The colour theme the window renders in. Defaults to the original dark theme.
    #[serde(default)]
    pub theme: AppTheme,
    /// Whether decorative theme animations (such as the Frutiger Aero bubbles) play.
    #[serde(default = "yes")]
    pub theme_animations: bool,
    /// Percent speed for theme animations; 100 is the normal speed. Kept as the fallback for
    /// themes that have no entry in `theme_animation_speeds`, so older state files and older
    /// builds stay readable.
    #[serde(default = "default_theme_animation_speed")]
    pub theme_animation_speed: u32,
    /// Per-theme animation speed percentages; missing themes use `theme_animation_speed`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub theme_animation_speeds: BTreeMap<AppTheme, u32>,
    /// Configuration for the Vaporwave theme's sunset horizon scene.
    #[serde(default)]
    pub vaporwave: VaporwaveSettings,
    /// Warn before copying in a file dropped from outside the project's directories.
    ///
    /// On by default. A file from anywhere on the machine is a bigger decision than one the
    /// project can already see, and the operator is the one who can judge it; the dialog that
    /// asks also carries a "don't warn me again" that writes this to `false`.
    ///
    /// Global rather than per project because it is a statement about the operator's trust in
    /// their own machine, not about what one project may reach, and a drop should behave the
    /// same wherever it lands.
    #[serde(default = "yes")]
    pub warn_on_outside_drops: bool,
    /// Warn on launch when the Windows build is below Docker Desktop's minimum.
    ///
    /// On by default. The launch warning's **Don't show this again** writes this to `false`,
    /// and Settings can put it back. The warning never blocks a start: it exists so a host
    /// freeze is not mistaken for a project failure, not to refuse to run.
    #[serde(default = "yes")]
    pub warn_on_unsupported_windows: bool,
    /// Default API base URL when neither the project nor the host config sets one.
    #[serde(default = "default_base_url")]
    pub default_base_url: String,
    #[serde(default = "default_model")]
    pub default_model: String,
    /// Directory Deepsand keeps its own state in. `None` means the platform
    /// default data directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_dir: Option<String>,
    /// Servers that expose this GUI over HTTP, and how much each may do.
    #[serde(default)]
    pub remote: crate::remote::RemoteAccessSettings,
    /// Start Deepsand when the operator logs in, and how.
    ///
    /// Off by default, and deliberately independent of
    /// `remote.persist_across_restarts`: wanting the app ready when you sit down is
    /// a different intention from wanting a network-reachable control plane that is
    /// already listening.
    ///
    /// The alias is the boolean this replaced, and the custom deserializer above reads it: an
    /// existing `start_at_login: true` becomes `Foreground`, which is what it meant.
    #[serde(default, alias = "start_at_login")]
    pub startup: StartupMode,
    /// Whether Deepsand may ask the registries about the tools it has cached.
    ///
    /// On by default, and the switch turns off *both* the check at startup and the periodic one,
    /// which is what the setting says: an operator who does not want the app talking to npm and
    /// crates.io on its own behalf should not have to find two controls. The button in Settings
    /// still works -- that is the operator asking.
    #[serde(default = "yes")]
    pub check_tool_updates: bool,
    /// Whether the window's close button hides Deepsand instead of stopping it.
    ///
    /// Off by default, because the surprising behaviour is hiding: an operator who closes the
    /// window expects their sandboxes to stop, and one who does not gets a machine quietly
    /// running containers they cannot see.
    #[serde(default)]
    pub close_to_tray: bool,
    /// Whether an explicit quit also stops Docker Desktop.
    ///
    /// On by default: quitting Deepsand should hand the machine back, and the Docker VM is the
    /// largest thing it keeps resident. Only a real quit asks for it -- **Quit to Desktop**, the
    /// tray's **Quit**, or closing the window when it does not hide to the tray -- so installing
    /// an update, which restarts the process, never takes Docker down with it.
    ///
    /// Stopping Docker Desktop ends every container on the machine, so the quit path still
    /// refuses when a container it cannot account for is running. The setting is the operator's
    /// answer; the running-container check is the machine's.
    ///
    /// Additive and defaulting to on, so an older state file reads exactly as the operator
    /// expects and an older build simply ignores the field.
    #[serde(default = "yes")]
    pub stop_docker_on_quit: bool,
    /// Standing instructions for every project that has not overridden them.
    ///
    /// What the model is told before anybody types anything, in every project whose
    /// `user_prompt_mode` is `Global` -- which is every project until one is set otherwise. Empty
    /// means nothing is sent, and an empty or whitespace-only value counts as empty everywhere it
    /// is read, so clearing the box turns the feature off rather than sending a blank section.
    ///
    /// Deliberately *not* DeepCode's `userPrompt`, which is the message an operator types into the
    /// CLI. This is the other direction: what is true for every session, said once.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub user_prompt: String,
    /// What a **new** project starts with for [`Project::present_html`].
    ///
    /// Global rather than copied into every project at creation and forgotten: the project
    /// field is the live decision, this is only the initial value. Changing it never touches
    /// an existing project, which is the difference between a default and a policy.
    #[serde(default)]
    pub default_present_html: bool,
    /// What a **new** project starts with for [`Project::show_image`].
    #[serde(default)]
    pub default_show_image: bool,
    /// Custom global per-tool defaults, keyed by catalogue id or one of the pseudo ids
    /// [`PRESENT_HTML_TOOL`] / [`SHOW_IMAGE_TOOL`] when the presentation feature is toggled
    /// through the same tri-state model.
    ///
    /// Absent means `Default`, which resolves to the app's built-in default. This map is
    /// additive and skipped when empty, so an older build reads a state file that has one
    /// without noticing it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub default_tool_modes: BTreeMap<String, ToolMode>,
}

impl AppSettings {
    /// The global answer for one tool before the app's built-in default is applied.
    pub fn global_tool_mode(&self, id: &str) -> ToolMode {
        if let Some(mode) = self.default_tool_modes.get(id) {
            return *mode;
        }
        // The two old booleans are still read as legacy explicit choices. A false value
        // means "the old default", not a custom refusal, so it stays Default and lets the
        // new app default apply.
        match id {
            PRESENT_HTML_TOOL if self.default_present_html => ToolMode::Enabled,
            SHOW_IMAGE_TOOL if self.default_show_image => ToolMode::Enabled,
            _ => ToolMode::Default,
        }
    }
}

/// Deepsand's built-in default, used when neither the project nor a custom global default
/// has an opinion. Image display is on; every catalogue tool and HTML preview is off.
pub fn app_default_tool_enabled(id: &str) -> bool {
    id == SHOW_IMAGE_TOOL
}

/// The catalogue selection a new project gets from the global and app defaults.
pub fn default_tool_selection(app: &AppSettings) -> Vec<String> {
    let ids: Vec<String> = crate::tools::catalogue_in_display_order()
        .iter()
        .filter(|tool| {
            ToolMode::Default.resolve(
                Some(app.global_tool_mode(tool.id)),
                app_default_tool_enabled(tool.id),
            )
        })
        .map(|tool| tool.id.to_string())
        .collect();
    crate::tools::resolve(Some(&ids))
        .iter()
        .map(|tool| tool.id.to_string())
        .collect()
}

fn default_image() -> String {
    "deepsand/runtime:0.1.0".to_string()
}

fn default_base_url() -> String {
    "https://api.deepseek.com".to_string()
}

fn default_model() -> String {
    "deepseek-v4-flash".to_string()
}

/// Registries the contained DeepCode plausibly needs, plus the model API.
fn default_egress_allowlist() -> Vec<String> {
    vec![
        "api.deepseek.com".to_string(),
        "registry.npmjs.org".to_string(),
        "pypi.org".to_string(),
        "files.pythonhosted.org".to_string(),
        "github.com".to_string(),
        "codeload.github.com".to_string(),
        "raw.githubusercontent.com".to_string(),
        "objects.githubusercontent.com".to_string(),
        "registry-1.docker.io".to_string(),
    ]
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            image: default_image(),
            default_network: NetworkPolicy::default(),
            default_limits: ResourceLimits::default(),
            security: SecuritySettings::default(),
            egress_allowlist: default_egress_allowlist(),
            auto_restart_on_grant: true,
            auto_resume_on_launch: false,
            auto_continue_on_start: true,
            task_completion_policy: crate::tasks::TaskCompletionPolicy::Silent,
            notify_on_request: true,
            sound_effects: SoundEffectsSettings::default(),
            theme: AppTheme::Midnight,
            theme_animations: true,
            theme_animation_speed: default_theme_animation_speed(),
            theme_animation_speeds: BTreeMap::new(),
            vaporwave: VaporwaveSettings::default(),
            warn_on_outside_drops: true,
            warn_on_unsupported_windows: true,
            default_base_url: default_base_url(),
            default_model: default_model(),
            data_dir: None,
            remote: crate::remote::RemoteAccessSettings::default(),
            startup: StartupMode::Off,
            close_to_tray: false,
            stop_docker_on_quit: true,
            check_tool_updates: true,
            user_prompt: String::new(),
            default_present_html: false,
            default_show_image: false,
            default_tool_modes: BTreeMap::new(),
        }
    }
}

/// The complete persisted state of the Deepsand installation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreDocument {
    #[serde(default = "default_state_version")]
    pub version: u32,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub projects: Vec<Project>,
    /// project id -> grants
    #[serde(default)]
    pub grants: BTreeMap<String, Vec<Grant>>,
}

fn default_state_version() -> u32 {
    STATE_VERSION
}

impl Default for StoreDocument {
    fn default() -> Self {
        Self {
            version: STATE_VERSION,
            settings: AppSettings::default(),
            projects: Vec::new(),
            grants: BTreeMap::new(),
        }
    }
}

/* ------------------------------------------------------------------------- */
/* Data created by, or shown to, the sandbox                                  */
/* ------------------------------------------------------------------------- */

/// What a running sandbox is allowed to know about itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxSnapshot {
    pub project_id: String,
    pub project_name: String,
    pub container_name: String,
    pub image: String,
    pub workspace_mount: String,
    pub network_mode: String,
    pub egress_allowlist: Vec<String>,
    /// Whether this sandbox may ask for permissions at all.
    ///
    /// The bridge reads this and refuses to submit when it is false, so the model finds
    /// out immediately instead of waiting out its whole budget for an answer that will
    /// never come. The host enforces the same flag on the way in, because the spool is
    /// writable by the sandbox and a bridge-side check is therefore a courtesy rather
    /// than a control.
    #[serde(default = "yes")]
    pub requests_enabled: bool,
    /// Exactly what to tell the model when `requests_enabled` is false. Carried here so
    /// the bridge relays the host's words rather than keeping a second copy that can
    /// drift from the ones used when the host refuses an incoming request.
    #[serde(default)]
    pub requests_disabled_message: String,
    /// Whether the bridge should offer the static HTML preview tool.
    ///
    /// The bridge reads this from the read-only snapshot; the host enforces the project
    /// flag again when a request arrives, because the spool is writable by anything in
    /// the sandbox. Off by default.
    #[serde(default)]
    pub present_html_enabled: bool,
    /// Whether the bridge should offer the image display tool. Off by default.
    #[serde(default)]
    pub show_image_enabled: bool,
    /// Tools this sandbox's image was built with, so the agent can check what it has
    /// instead of guessing or trying to install something itself.
    #[serde(default)]
    pub tools: Vec<String>,
    /// Every tool the catalogue offers, with the description the operator sees and
    /// whether this image can install it.
    ///
    /// The catalogue is compiled into the host, so this field is how the contained
    /// model can enumerate it at all. It travels host-to-sandbox in the read-only
    /// state mount, next to `tools`: the agent may ask for an entry, but it may not
    /// invent one, change a description, or decide for itself that an unavailable
    /// tool is installable. Additive and defaulted, so a snapshot written before
    /// this field existed still loads (and the bridge says the catalogue is
    /// unavailable rather than running a model's guess).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_catalogue: Vec<crate::tools::ToolSummary>,
    /// Debian packages this image was built with at the project's request.
    ///
    /// Read from the image's own label at start, like `tools`, so this is what the image
    /// carries rather than what the project currently asks for -- the two differ exactly
    /// when a package has been approved and the rebuild has not happened yet.
    #[serde(default)]
    pub packages: Vec<String>,
    /// The operator's standing instructions, already resolved from the app-wide setting or this
    /// project's own.
    ///
    /// Carried here as well as in the generated `AGENTS.md` for one reason: DeepCode reads
    /// `<project>/AGENTS.md` or `<project>/.deepcode/AGENTS.md` if either exists, and only falls
    /// back to the file Deepsand installs when it has neither. Most real repositories ship one, so
    /// the generated file -- and everything in it -- is silently ignored in exactly the projects
    /// where instructions matter most. The bridge's own tool list has no such dependency, so the
    /// instructions go there too and reach the model either way.
    ///
    /// Empty means this project sends none.
    #[serde(default)]
    pub user_prompt: String,
    pub started_at_ms: i64,
    pub grants: Vec<SandboxGrant>,
    /// Requests currently awaiting an operator decision.
    #[serde(default)]
    pub open_requests: Vec<String>,
    #[serde(default)]
    pub notes: Vec<String>,
}

/// The subset of a grant the sandbox is told about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxGrant {
    pub host_path: String,
    pub container_path: String,
    pub access: Access,
    pub label: String,
}

impl From<&Grant> for SandboxGrant {
    fn from(grant: &Grant) -> Self {
        Self {
            host_path: grant.host_path.clone(),
            container_path: grant.container_path.clone(),
            access: grant.access,
            label: if grant.label.is_empty() {
                grant.slug.clone()
            } else {
                grant.label.clone()
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrantsSnapshot {
    pub project_id: String,
    pub generated_at_ms: i64,
    pub grants: Vec<SandboxGrant>,
}

/* ------------------------------------------------------------------------- */
/* Permission requests coming out of the sandbox                              */
/* ------------------------------------------------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestKind {
    /// "DeepCode is trying to access <path>"
    DirectoryAccess,
    /// "DeepCode is requesting access to <thing>", location unknown
    LocateResource,
    /// "DeepCode is asking to reach <host>"
    NetworkAccess,
    /// "DeepCode is asking for a tool to be installed"
    ToolInstall,
    /// "DeepCode is asking for Debian packages to be added to the image"
    ///
    /// A second kind rather than more ids in [`Self::ToolInstall`], because the catalogue
    /// is a fixed list of things the image can be built with and an agent's need for a
    /// package is open-ended. What they share is the consequence: neither is usable until
    /// the image has been rebuilt.
    PackageInstall,
    /// "DeepCode is asking for a secret to be added to the project"
    ///
    /// The one kind whose answer carries data back to the model besides a yes: the
    /// name and value the operator settled on travel in the response, because the
    /// point of a project secret is that the sandbox is given it.
    Secret,
    /// "Show this static markup in the Deepsand window."
    ///
    /// A request kind rather than a direct bridge-to-window channel because the response
    /// is data the sandbox needs back: a click, a text value, or a dismissal. It uses the
    /// same writable-request/read-only-response spool as a permission request, so the
    /// same "the sandbox can ask but never answer" property holds.
    PresentHtml,
    /// "Show this image in the Deepsand window."
    ShowImage,
}

impl RequestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RequestKind::DirectoryAccess => "directory_access",
            RequestKind::LocateResource => "locate_resource",
            RequestKind::NetworkAccess => "network_access",
            RequestKind::ToolInstall => "tool_install",
            RequestKind::PackageInstall => "package_install",
            RequestKind::Secret => "secret",
            RequestKind::PresentHtml => "present_html",
            RequestKind::ShowImage => "show_image",
        }
    }

    /// Whether this is a permission decision rather than a presentation.
    ///
    /// This is the filter for the permission-dialog list and the project's "asking" count,
    /// not the freeze rule: presentations get their own panel and their own answer command.
    /// Both kinds hold the sandbox still while the operator answers -- see
    /// [`Self::holds_sandbox`].
    pub fn is_permission(self) -> bool {
        !self.is_presentation()
    }

    /// Whether this request is about showing something rather than granting something.
    pub fn is_presentation(self) -> bool {
        matches!(self, RequestKind::PresentHtml | RequestKind::ShowImage)
    }

    /// Whether an open request of this kind holds the sandbox still.
    ///
    /// Every request that reaches the window is a question the agent is waiting on: a
    /// permission decision, or a preview/form it asked the operator to answer. Letting the
    /// agent run while the operator reads or types means it can work ahead of an answer
    /// that has not been given yet. An auto-refused request never enters the pending set,
    /// so it never holds anything.
    ///
    /// The match is exhaustive on purpose: a new request kind has to decide whether it
    /// waits for the operator, rather than inheriting an answer by accident.
    pub fn holds_sandbox(self) -> bool {
        match self {
            RequestKind::DirectoryAccess
            | RequestKind::LocateResource
            | RequestKind::NetworkAccess
            | RequestKind::ToolInstall
            | RequestKind::PackageInstall
            | RequestKind::Secret
            | RequestKind::PresentHtml
            | RequestKind::ShowImage => true,
        }
    }
}

/// A validated request from the sandbox. Never trusted for authorisation: the
/// fields are only used to prefill the dialog the operator has to confirm.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRequest {
    pub id: String,
    pub kind: RequestKind,
    // No `token`. One used to be carried here and nothing ever read it, which made the
    // spool look authenticated when it is not: the bridge that writes a request is a
    // child of the agent's own process, so no value it can read is beyond the agent.
    // See docs/SECURITY.md, "The request spool is not authenticated".
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub workspace: String,
    #[serde(default)]
    pub args: serde_json::Value,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub pid: Option<u32>,
    /// Set by the host, never by the sandbox: this request was unanswered when its session
    /// stopped and is being re-announced. Answering it queues a prompt for the resumed
    /// conversation, because the MCP call that asked is gone.
    #[serde(default)]
    pub deferred: bool,
}

impl PermissionRequest {
    /// Path the sandbox claims it wants, if it named one. Display only.
    pub fn claimed_host_path(&self) -> Option<&str> {
        self.args
            .get("host_path")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    /// Plain-language description of what is wanted.
    pub fn description(&self) -> String {
        let from = |key: &str| {
            self.args
                .get(key)
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        match self.kind {
            RequestKind::DirectoryAccess => self
                .claimed_host_path()
                .map(str::to_string)
                .or_else(|| from("description"))
                .unwrap_or_else(|| "(unspecified location)".to_string()),
            RequestKind::LocateResource => from("description")
                .or_else(|| self.claimed_host_path().map(str::to_string))
                .unwrap_or_else(|| "(unspecified resource)".to_string()),
            RequestKind::NetworkAccess => {
                let patterns = self.requested_patterns();
                if patterns.is_empty() {
                    from("description").unwrap_or_else(|| "(unspecified destination)".to_string())
                } else {
                    patterns.join(", ")
                }
            }
            RequestKind::ToolInstall => {
                let tools = self.requested_tools();
                if tools.is_empty() {
                    from("description").unwrap_or_else(|| "(unspecified tool)".to_string())
                } else {
                    tools.join(", ")
                }
            }
            RequestKind::PackageInstall => {
                let packages = self.requested_packages();
                if packages.is_empty() {
                    from("description").unwrap_or_else(|| "(unspecified package)".to_string())
                } else {
                    packages.join(", ")
                }
            }
            RequestKind::Secret => match self.secret_name() {
                Some(name) => {
                    if self.secret_value().is_some_and(|value| !value.is_empty()) {
                        format!("{name} (with a value)")
                    } else {
                        format!("{name} (value needed)")
                    }
                }
                None => from("description").unwrap_or_else(|| "(unnamed secret)".to_string()),
            },
            RequestKind::PresentHtml => from("title")
                .or_else(|| from("purpose"))
                .unwrap_or_else(|| "(untitled preview)".to_string()),
            RequestKind::ShowImage => from("alt")
                .or_else(|| from("caption"))
                .or_else(|| from("path"))
                .unwrap_or_else(|| "(unnamed image)".to_string()),
        }
    }

    /// A trimmed string from this request's untrusted arguments.
    ///
    /// The presentation renderer needs a handful of named fields; keeping the trimming and
    /// blank handling here means the HTML path and the image path cannot disagree about what
    /// an absent field looks like.
    pub fn arg_text(&self, key: &str) -> Option<String> {
        self.args
            .get(key)
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }

    pub fn purpose(&self) -> Option<String> {
        self.args
            .get("purpose")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    }

    /// What the sandbox asked for, defaulting to the safe option.
    pub fn requested_access(&self) -> Access {
        match self.args.get("access").and_then(|v| v.as_str()) {
            Some("write") => Access::ReadWrite,
            _ => Access::ReadOnly,
        }
    }

    /// Hosts or patterns a network request asks to reach.
    ///
    /// Read from untrusted input, so they are only ever *offered* to the operator.
    /// The host still validates whatever it is handed before it becomes a rule.
    pub fn requested_patterns(&self) -> Vec<String> {
        self.string_list("patterns")
    }

    /// The secret name the sandbox asked for, if it named one. Display and prefill only.
    pub fn secret_name(&self) -> Option<String> {
        self.args
            .get("name")
            .and_then(|value| value.as_str())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
    }

    /// The value the sandbox offered, if it offered one. The operator may replace it.
    pub fn secret_value(&self) -> Option<String> {
        self.args
            .get("value")
            .and_then(|value| value.as_str())
            .map(str::to_string)
    }

    /// Tool ids a tool request asks for.
    pub fn requested_tools(&self) -> Vec<String> {
        self.string_list("tools")
    }

    /// Debian package names a package request asks for, as the sandbox wrote them.
    ///
    /// Only ever offered to the operator, and only after [`crate::packages::normalise`]
    /// has removed anything that is not a package name. The host re-validates on the way
    /// into the store, because the spool this came from is writable by the sandbox.
    pub fn requested_packages(&self) -> Vec<String> {
        self.string_list("packages")
    }

    fn string_list(&self, key: &str) -> Vec<String> {
        match self.args.get(key) {
            Some(serde_json::Value::Array(items)) => items
                .iter()
                .filter_map(|item| item.as_str())
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_string)
                .collect(),
            // A single value is accepted too, because a model that forgot the array
            // form should produce a usable dialog rather than an empty one.
            Some(serde_json::Value::String(one)) => {
                let one = one.trim();
                if one.is_empty() {
                    Vec::new()
                } else {
                    vec![one.to_string()]
                }
            }
            _ => Vec::new(),
        }
    }

    /// Why the agent says it needs this, shown in the dialog.
    pub fn justification(&self) -> Option<String> {
        self.purpose()
    }

    pub fn requested_kind(&self) -> &str {
        match self.args.get("kind").and_then(|v| v.as_str()) {
            Some("file") => "file",
            _ => "directory",
        }
    }
}

/// The operator's answer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrantSpec {
    pub host_path: String,
    pub container_path: String,
    pub access: Access,
}

/// The secret an approved request settled on, as it is handed back to the model.
///
/// The value is included on purpose. A project secret exists to be given to the agent:
/// it is written into the sandbox environment, so the agent can already read it there.
/// Withholding it from the response would only make the agent open a file to find what
/// the operator had just approved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretSpec {
    pub name: String,
    pub value: String,
}

/// What the model is told when the operator has turned requests off.
///
/// One string with two readers: the host uses it when it refuses an incoming request,
/// and it travels in the snapshot so the bridge can relay the same words when it
/// declines to submit one. A model given two explanations for one setting will go and
/// try the second one.
pub const REQUESTS_DISABLED_MESSAGE: &str =
    "The operator has turned off permission requests for this project, so this request \
     cannot be made and will not reach them. Do not ask again and do not look for \
     another way in: continue with what you have, and say plainly what you could not \
     do. Requests can be turned back on in the project's Permissions tab.";

/// What a presentation control is.
///
/// The kinds are deliberately not "anything HTML can do": a button submits the current
/// values, a text field contributes a string, and an image or file field contributes sandbox
/// paths for what the operator chose. The host renders all of them natively, outside the
/// preview document, so agent markup never owns the thing that actually sends an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationActionKind {
    #[default]
    Button,
    Text,
    Image,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationAction {
    pub id: String,
    #[serde(default)]
    pub kind: PresentationActionKind,
    pub label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub placeholder: String,
    #[serde(default)]
    pub multiline: bool,
}

/// The operator's task-review choice on an image presentation.
///
/// The host sets `outcome` from the operator's click on its own fixed buttons and updates
/// the task list itself. The agent supplies only the task id; it never supplies the label,
/// the colour or the outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationTaskReviewAnswer {
    pub task_id: String,
    /// `complete` or `not_complete`.
    pub outcome: String,
}

/// The operator's answer to a presentation.
///
/// `status` is the whole decision: `submitted` carries the chosen action and typed values,
/// `closed` means the operator dismissed it, `blocked` means they also turned this
/// presentation kind off for the project, and `refused`/`expired` are the host's own
/// outcomes. The model reads this, not a permission `decision`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationAnswer {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_id: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub values: BTreeMap<String, String>,
    /// Zero-based index of the image the operator was looking at in a carousel. The model
    /// needs this to know which of several screenshots a button or note refers to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_index: Option<usize>,
    /// How many images the carousel had, so the index arrives with its context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_count: Option<usize>,
    /// Present when the image presentation carried a host-controlled task review.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task_review: Option<PresentationTaskReviewAnswer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionResponse {
    pub v: u32,
    pub id: String,
    /// `allow`, `deny` or `defer`.
    ///
    /// `deny` is final: the sandbox is told not to ask for that resource again. `defer`
    /// is a refusal that is not final -- the operator was unsure, or not ready to decide
    /// -- so the sandbox is told to carry on without it and that it may ask once more
    /// later. They are separate values rather than two messages because this is the only
    /// thing the model can act on, and telling it "do not ask again" when the operator
    /// merely meant "not now" is a decision the operator did not make.
    pub decision: String,
    #[serde(default)]
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grant: Option<GrantSpec>,
    /// Present when an approved request was to add a secret, so the model is told what
    /// the secret ended up being called and what it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<SecretSpec>,
    /// Present when this answers a presentation request rather than a permission one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presentation: Option<PresentationAnswer>,
    #[serde(default)]
    pub restart_required: bool,
    pub answered_at_ms: i64,
}

impl PermissionResponse {
    /// The same answer, with the secret the operator settled on attached for the model.
    pub fn with_secret(mut self, secret: SecretSpec) -> Self {
        self.secret = Some(secret);
        self
    }

    /// Answer a presentation request.
    ///
    /// The presentation payload is the thing the model reads. `decision` is kept only so
    /// every response document has the same shape; `allow` for a submission and `deny` for
    /// a dismissal or block are the closest permission vocabulary, not a grant of anything.
    pub fn presentation(
        id: impl Into<String>,
        message: impl Into<String>,
        answer: PresentationAnswer,
    ) -> Self {
        let decision = if answer.status == "submitted" { "allow" } else { "deny" };
        Self {
            v: 1,
            id: id.into(),
            decision: decision.to_string(),
            message: message.into(),
            grant: None,
            secret: None,
            presentation: Some(answer),
            restart_required: false,
            answered_at_ms: crate::now_ms(),
        }
    }

    pub fn allow(id: impl Into<String>, message: impl Into<String>, grant: Option<GrantSpec>, restart_required: bool) -> Self {
        Self {
            v: 1,
            id: id.into(),
            decision: "allow".to_string(),
            message: message.into(),
            grant,
            secret: None,
            presentation: None,
            restart_required,
            answered_at_ms: crate::now_ms(),
        }
    }

    pub fn deny(id: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            v: 1,
            id: id.into(),
            decision: "deny".to_string(),
            message: message.into(),
            grant: None,
            secret: None,
            presentation: None,
            restart_required: false,
            answered_at_ms: crate::now_ms(),
        }
    }

    /// "Not now": a refusal that is not final.
    ///
    /// The request was declined this time, and the sandbox is told in those words. It is
    /// still a refusal -- nothing is granted, and the caller reports `false` -- but the
    /// model is allowed to ask once more later, which `deny` forbids.
    pub fn defer(id: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            v: 1,
            id: id.into(),
            decision: "defer".to_string(),
            message: message.into(),
            grant: None,
            secret: None,
            presentation: None,
            restart_required: false,
            answered_at_ms: crate::now_ms(),
        }
    }
}

/// Hosts the egress proxy refused, so the operator can allowlist them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedEgress {
    pub host: String,
    pub port: u16,
    pub at_ms: i64,
    pub reason: String,
}

/// Result of probing the local Docker installation.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DockerStatus {
    pub available: bool,
    pub client_version: String,
    pub server_version: String,
    pub operating_system: String,
    /// True for Docker Desktop, where host paths are not visible to the daemon
    /// and therefore `--security-opt seccomp=<host path>` cannot be used.
    pub desktop: bool,
    /// True when this app stopped Docker Desktop because nothing was running. `available` is
    /// false in that state too, but it is not a fault: the window shows a neutral "asleep"
    /// status and the next Run (or the power-menu Start) wakes it.
    #[serde(default)]
    pub idle_sleep: bool,
    /// The Docker CLI works but the engine gave no server answer. This is the neutral offline
    /// state, whether Docker Desktop's UI is open or not: the window shows it without an error,
    /// and a Run attempts to start the engine before doing anything else. A remembered wedge is
    /// a failure and keeps `stopped: false`; a missing CLI is an error, not this state. Separate
    /// from `idle_sleep`, which records that *this app* stopped Desktop for idleness.
    #[serde(default)]
    pub stopped: bool,
    pub image_present: bool,
    /// `docker info`'s `MemTotal`, in MiB. On Docker Desktop this is the VM's RAM, which is the
    /// ceiling every project's `--memory` has to stay below.
    ///
    /// `None` when the engine did not report it; an unknown engine is not a reason to change a
    /// project's limits, so the absent value leaves them as requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mb: Option<u64>,
    /// `docker info`'s `NCPU`: the logical CPUs the engine's VM offers. Shown beside the VM's
    /// memory so a project limited to two CPUs can be compared with what the VM actually has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpus: Option<u32>,
    pub detail: String,
}


#[cfg(test)]
mod reasoning_effort_tests {
    use super::ReasoningEffort;

    #[test]
    fn every_state_round_trips_through_its_wire_value() {
        for state in ReasoningEffort::ALL {
            assert_eq!(
                ReasoningEffort::parse(state.as_str()),
                Some(state),
                "{} did not round trip",
                state.as_str()
            );
        }
    }

    #[test]
    fn the_five_wire_values_are_the_documented_ones() {
        let values: Vec<&str> = ReasoningEffort::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(values, ["none", "low", "high", "max", "default"]);
    }

    /// `none` is not a `reasoningEffort` the CLI accepts. Writing it would produce a
    /// settings file where thinking silently stays on.
    #[test]
    fn off_is_never_written_as_an_effort() {
        assert_ne!(ReasoningEffort::Off.effort_value(), "none");
        for state in ReasoningEffort::ALL {
            let value = state.effort_value();
            assert!(
                ["low", "high", "max"].contains(&value),
                "{} produced '{}', which the CLI would discard",
                state.as_str(),
                value
            );
        }
    }

    #[test]
    fn off_is_the_only_state_that_stops_thinking() {
        assert!(!ReasoningEffort::Off.is_thinking());
        for state in ReasoningEffort::ALL.iter().filter(|s| **s != ReasoningEffort::Off) {
            assert!(state.is_thinking(), "{} should think", state.as_str());
        }
    }

    #[test]
    fn only_default_defers() {
        assert!(ReasoningEffort::Default.is_deferring());
        for state in ReasoningEffort::ALL.iter().filter(|s| **s != ReasoningEffort::Default) {
            assert!(!state.is_deferring(), "{} should not defer", state.as_str());
        }
    }

    /// The operator asked for `high` as the fallback, not the CLI's `max`.
    #[test]
    fn the_fallback_is_high_not_max() {
        assert_eq!(ReasoningEffort::Default.effort_value(), "high");
    }

    #[test]
    fn a_new_project_defers() {
        assert_eq!(ReasoningEffort::default(), ReasoningEffort::Default);
    }

    #[test]
    fn lowercase_and_padded_values_are_accepted() {
        assert_eq!(ReasoningEffort::parse("  MAX "), Some(ReasoningEffort::Max));
        assert_eq!(ReasoningEffort::parse("None"), Some(ReasoningEffort::Off));
    }

    #[test]
    fn a_value_the_cli_cannot_use_is_rejected_rather_than_guessed() {
        for bad in ["", "medium", "highest", "true", "1", "off-the-record"] {
            assert_eq!(ReasoningEffort::parse(bad), None, "{bad} should not parse");
        }
    }

    #[test]
    fn every_state_has_a_label_and_an_explanation() {
        for state in ReasoningEffort::ALL {
            assert!(!state.label().trim().is_empty());
            assert!(
                state.description().len() > 20,
                "{} needs a real explanation for the tooltip",
                state.as_str()
            );
        }
    }
}

/// The network mode was called `restricted` before the allowlist could express
/// addresses and ports. The rename is a pure name change, so the migration *is* the
/// serde aliases: both spellings of the mode load, and the older one is what gets written
/// so that every build in circulation can read the file. These tests are what make that a
/// fact rather than a hope, because a state file that no longer loads is an operator's
/// projects gone.
#[cfg(test)]
mod drop_warning_tests {
    use super::*;

    /// The warning is on unless the operator turned it off.
    ///
    /// This is the safe direction for a field an older state file does not have: a missing
    /// field must read as "warn me", because defaulting to silent would turn every existing
    /// installation into one that copies files from anywhere without asking.
    #[test]
    fn an_older_settings_file_still_warns_about_outside_drops() {
        let settings: AppSettings = serde_json::from_str(r#"{"image":"deepsand/runtime:0.1.0"}"#)
            .expect("a settings document without the field");
        assert!(
            settings.warn_on_outside_drops,
            "a field that is absent must not mean silent"
        );
        assert!(AppSettings::default().warn_on_outside_drops);
    }

    /// Turning it off survives the state file -- otherwise the dialog's "don't warn me
    /// again" would forget itself on the next launch.
    #[test]
    fn a_settings_file_that_turned_the_warning_off_stays_off() {
        let settings: AppSettings = serde_json::from_str(
            r#"{"image":"deepsand/runtime:0.1.0","warn_on_outside_drops":false}"#,
        )
        .expect("a settings document with the field");
        assert!(!settings.warn_on_outside_drops);
    }

    /// The unsupported-Windows warning is on for an existing state file and off only when
    /// the operator chose that. A missing field must not mean silent, and a stored `false`
    /// must not be forgotten on the next launch.
    #[test]
    fn the_unsupported_windows_warning_defaults_on_and_remembers_off() {
        let older: AppSettings = serde_json::from_str(r#"{"image":"deepsand/runtime:0.1.0"}"#)
            .expect("a settings document without the field");
        assert!(older.warn_on_unsupported_windows);
        assert!(AppSettings::default().warn_on_unsupported_windows);

        let off: AppSettings = serde_json::from_str(
            r#"{"image":"deepsand/runtime:0.1.0","warn_on_unsupported_windows":false}"#,
        )
        .expect("a settings document with the field");
        assert!(!off.warn_on_unsupported_windows);
    }
}

#[cfg(test)]
mod quit_docker_tests {
    use super::*;

    /// An existing state file has no opinion about Docker Desktop, and quitting is exactly when
    /// the VM should be handed back. A missing field must therefore mean "stop it", not "keep
    /// it resident because nobody has heard of the setting".
    #[test]
    fn an_older_settings_file_stops_docker_on_quit() {
        let settings: AppSettings = serde_json::from_str(r#"{"image":"deepsand/runtime:0.1.0"}"#)
            .expect("a settings document without the field");
        assert!(
            settings.stop_docker_on_quit,
            "a field that is absent must not keep the Docker VM resident"
        );
        assert!(AppSettings::default().stop_docker_on_quit);
    }

    /// And an operator who turned it off stays off, which is the only way the switch is a
    /// decision rather than a one-way migration.
    #[test]
    fn a_settings_file_that_kept_docker_running_keeps_it() {
        let settings: AppSettings = serde_json::from_str(
            r#"{"image":"deepsand/runtime:0.1.0","stop_docker_on_quit":false}"#,
        )
        .expect("a settings document with the field");
        assert!(!settings.stop_docker_on_quit);
    }
}

#[cfg(test)]
mod startup_mode_tests {
    use super::*;

    /// The three names round-trip, and the default is off.
    #[test]
    fn every_startup_mode_survives_a_round_trip() {
        assert_eq!(StartupMode::default(), StartupMode::Off, "off is the default");
        for mode in [
            StartupMode::Off,
            StartupMode::Background,
            StartupMode::Foreground,
        ] {
            let text = serde_json::to_string(&mode).unwrap();
            assert_eq!(text, format!("\"{}\"", mode.as_str()));
            let back: StartupMode = serde_json::from_str(&text).unwrap();
            assert_eq!(back, mode);
        }
    }

    /// The boolean this replaced, so nobody's autostart silently turns off.
    #[test]
    fn the_boolean_this_replaced_is_still_read() {
        let on: StartupMode = serde_json::from_str("true").unwrap();
        assert_eq!(on, StartupMode::Foreground);
        let off: StartupMode = serde_json::from_str("false").unwrap();
        assert_eq!(off, StartupMode::Off);
    }

    /// An older state file uses the old *key*, which the field aliases.
    #[test]
    fn a_settings_file_with_the_old_key_still_parses() {
        let settings: AppSettings =
            serde_json::from_str(r#"{"start_at_login": true}"#).unwrap();
        assert_eq!(settings.startup, StartupMode::Foreground);
        let other: AppSettings = serde_json::from_str(r#"{"startup": "background"}"#).unwrap();
        assert_eq!(other.startup, StartupMode::Background);
        assert!(other.startup.starts_hidden());
        assert!(!other.startup.starts_hidden() || other.startup.is_on());
    }

    /// Resuming a project's work is opt-in, and an older state file must read exactly as it did.
    #[test]
    fn auto_resume_defaults_off_and_parses_from_a_newer_settings_file() {
        let old: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!old.auto_resume_on_launch);
        let on: AppSettings =
            serde_json::from_str(r#"{"auto_resume_on_launch": true}"#).unwrap();
        assert!(on.auto_resume_on_launch);
    }

    /// Continuing a resumed conversation is on by default, and an explicit file answer wins.
    #[test]
    fn auto_continue_defaults_on_and_parses_from_an_older_settings_file() {
        let old: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(old.auto_continue_on_start);
        let off: AppSettings =
            serde_json::from_str(r#"{"auto_continue_on_start": false}"#).unwrap();
        assert!(!off.auto_continue_on_start);
    }

    /// A project can inherit, force on, or force off the global auto-continue answer.
    #[test]
    fn a_projects_auto_continue_override_resolves_against_the_global_default() {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p","name":"P","slug":"p","root_dir":"/tmp/p","created_at_ms":0}"#,
        )
        .expect("a minimal project document");
        assert_eq!(project.auto_continue_on_start, AutoContinueMode::Default);
        assert!(project.auto_continues_on_start(true));
        assert!(!project.auto_continues_on_start(false));

        project.auto_continue_on_start = AutoContinueMode::Disabled;
        assert!(!project.auto_continues_on_start(true));
        project.auto_continue_on_start = AutoContinueMode::Enabled;
        assert!(project.auto_continues_on_start(false));
    }

    /// A mode nobody recognises is an error rather than a silent "off": this controls whether
    /// the app starts with the machine, and guessing wrong is worse than saying so.
    #[test]
    fn an_unknown_mode_is_an_error() {
        assert!(serde_json::from_str::<StartupMode>("\"sometimes\"").is_err());
        assert_eq!(StartupMode::from_str("  Background "), Some(StartupMode::Background));
        assert_eq!(StartupMode::from_str("tray"), Some(StartupMode::Background));
        assert_eq!(StartupMode::from_str("nonsense"), None);
    }

    /// Closing to the tray is off unless somebody says otherwise.
    #[test]
    fn closing_to_the_tray_is_off_by_default() {
        let settings: AppSettings = serde_json::from_str("{}").unwrap();
        assert!(!settings.close_to_tray);
        assert_eq!(settings.startup, StartupMode::Off);
    }
}

#[cfg(test)]
mod resume_launch_tests {
    use super::*;

    fn project(was_running: bool, resume_on_launch: bool) -> Project {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p","name":"P","slug":"p","root_dir":"/tmp/p","created_at_ms":0}"#,
        )
        .expect("a minimal project document");
        project.was_running = was_running;
        project.resume_on_launch = resume_on_launch;
        project
    }

    /// `was_running` is the gate; the global setting widens the per-project opt-in.
    #[test]
    fn launch_resume_needs_a_running_project_and_either_answer() {
        assert!(!project(false, false).wants_resume_on_launch(false));
        assert!(!project(false, false).wants_resume_on_launch(true));
        assert!(!project(false, true).wants_resume_on_launch(false));
        assert!(!project(true, false).wants_resume_on_launch(false));
        assert!(project(true, true).wants_resume_on_launch(false));
        assert!(project(true, false).wants_resume_on_launch(true));
        assert!(project(true, true).wants_resume_on_launch(true));
    }
}

#[cfg(test)]
mod network_policy_tests {
    use super::*;

    /// Both spellings are read; the **older** one is written.
    ///
    /// The rename was meant to normalise the file on the next save, and that is the one
    /// thing it must not do. A build that predates the rename cannot read `allowlisted`,
    /// and a file it cannot read is a file it reports as corrupt: it is set aside, and the
    /// app starts with an empty project list. That happened twice, to five projects, with
    /// the installed app and a development build sharing one data directory.
    ///
    /// Writing the older name is what makes every build in circulation able to read what
    /// this one writes. `allowlisted` stays the name people see.
    #[test]
    fn both_mode_names_are_read_and_the_older_one_is_written() {
        let from_old: NetworkPolicy =
            serde_json::from_str(r#"{"mode":"restricted","allow":["registry.npmjs.org"]}"#)
                .expect("a state file written before the rename must still load");
        assert_eq!(from_old.mode_str(), "allowlisted");
        assert_eq!(from_old.allowlist(), ["registry.npmjs.org"]);

        // The newer spelling still loads, so a file this build wrote until now keeps its
        // mode instead of being rejected as an unknown variant.
        let from_new: NetworkPolicy =
            serde_json::from_str(r#"{"mode":"allowlisted","allow":["registry.npmjs.org"]}"#)
                .expect("a file using the newer spelling must still load");
        assert_eq!(from_new, from_old);

        // And what gets written is the spelling an older build understands.
        let written = serde_json::to_string(&from_old).unwrap();
        assert!(written.contains(r#""mode":"restricted""#), "{written}");
        assert!(
            !written.contains("allowlisted"),
            "an older build must be able to read this: {written}"
        );
        assert_eq!(serde_json::from_str::<NetworkPolicy>(&written).unwrap(), from_old);
    }

    #[test]
    fn the_default_is_allowlisted_and_is_the_strict_one() {
        let default = NetworkPolicy::default();
        assert!(matches!(default, NetworkPolicy::Allowlisted { .. }));
        assert_eq!(default.mode_str(), "allowlisted");
        // The default consults the project list and goes through the proxy: a default
        // that ignored the list would be a mode that silently reaches nothing.
        assert!(default.honours_allowlist());
        assert!(default.uses_proxy());
        assert!(default.needs_netfilter());
    }

    /// `internet` and `full` are the modes where the list is not consulted, and they
    /// must say so, or an entry would sit in the UI appearing to do something.
    #[test]
    fn only_the_allowlisted_mode_honours_the_list() {
        for mode in [NetworkPolicy::None, NetworkPolicy::Internet, NetworkPolicy::Full] {
            assert!(!mode.honours_allowlist(), "{mode:?} must not claim to honour a list");
            assert!(mode.allowlist().is_empty());
        }
    }
}

/// The switch that lets the operator stop being asked.
#[cfg(test)]
mod request_gate_tests {
    use super::*;

    /// The default is *on*, and that has to survive the field not existing: a project
    /// stored before this switch was added must not silently become one that cannot ask,
    /// or the sandbox stops at the first missing thing with no way to say why.
    #[test]
    fn a_project_that_predates_the_switch_can_still_ask() {
        let raw = r#"{"id":"p1","name":"n","slug":"s","root_dir":"/w","created_at_ms":0}"#;
        let project: Project = serde_json::from_str(raw).unwrap();
        assert!(project.requests_enabled);
        // And a snapshot that predates it is likewise permissive, because the bridge
        // reads this field to decide whether to submit at all.
        let snapshot: SandboxSnapshot = serde_json::from_str(
            r#"{"project_id":"p1","project_name":"n","container_name":"c","image":"i",
                "workspace_mount":"/workspace","network_mode":"allowlisted",
                "egress_allowlist":[],"started_at_ms":0,"grants":[]}"#,
        )
        .unwrap();
        assert!(snapshot.requests_enabled);
        assert!(snapshot.requests_disabled_message.is_empty());
    }

    /// A presentation is not a permission decision, but it is still a question the agent
    /// is waiting on. The freeze is driven by `holds_sandbox`, so both kinds have to be in
    /// it -- a preview that let the agent keep working would be a decision it took for
    /// itself. Keeping `is_permission` narrow is what stops the dialog list from showing
    /// presentations twice.
    #[test]
    fn a_presentation_holds_the_sandbox_like_a_permission_request() {
        assert!(RequestKind::DirectoryAccess.holds_sandbox());
        assert!(RequestKind::PresentHtml.holds_sandbox());
        assert!(RequestKind::ShowImage.holds_sandbox());
        assert!(RequestKind::PresentHtml.is_presentation());
        assert!(
            !RequestKind::PresentHtml.is_permission(),
            "presentations keep their own panel, not the permission-dialog list"
        );
    }

    /// Off is off, and the explanation travels with the flag: the bridge relays this text
    /// rather than keeping its own copy, so there is one sentence for the model to hear
    /// whichever way it finds out.
    #[test]
    fn the_message_travels_with_the_flag() {
        let mut project: Project = serde_json::from_str(
            r#"{"id":"p1","name":"n","slug":"s","root_dir":"/w","created_at_ms":0,
                "requests_enabled":false}"#,
        )
        .unwrap();
        let snapshot = crate::settings::build_sandbox_snapshot(
            &project,
            &[],
            &project.network,
            Vec::new(),
            Vec::new(),
            &Default::default(),
        );
        assert!(!snapshot.requests_enabled);
        assert_eq!(snapshot.requests_disabled_message, REQUESTS_DISABLED_MESSAGE);
        // The message has to say the two things that stop the model trying again.
        assert!(snapshot.requests_disabled_message.contains("Do not ask again"));
        assert!(snapshot.requests_disabled_message.contains("Permissions tab"));

        project.requests_enabled = true;
        let snapshot = crate::settings::build_sandbox_snapshot(
            &project,
            &[],
            &project.network,
            Vec::new(),
            Vec::new(),
            &Default::default(),
        );
        assert!(snapshot.requests_enabled);
        assert!(
            snapshot.requests_disabled_message.is_empty(),
            "an enabled sandbox has nothing to be told about a disabled one"
        );
    }
}

/// What the sandbox is *told* about the switch, in the file it reads first. The bridge
/// and the host enforce it; this is the part that stops the model wasting a turn.
#[cfg(test)]
mod agents_md_gate_tests {
    use super::*;
    use crate::credentials::ResolvedCredentials;
    use std::collections::BTreeMap;

    fn creds() -> ResolvedCredentials {
        ResolvedCredentials {
            model: "test-model".into(),
            base_url: "https://api.example.com".into(),
            api_key: Some("k".into()),
            thinking_enabled: true,
            reasoning_effort: "high".into(),
            subagent_max_depth: None,
            subagent_max_active: None,
            extra_env: BTreeMap::new(),
            provenance: "test".into(),
            warnings: Vec::new(),
        }
    }

    fn project(requests_enabled: bool) -> Project {
        serde_json::from_str(&format!(
            r#"{{"id":"p1","name":"n","slug":"s","root_dir":"/w","created_at_ms":0,
                 "requests_enabled":{requests_enabled}}}"#
        ))
        .unwrap()
    }

    /// A project that has expressed an opinion about where its instructions come from.
    fn project_with_prompt(mode: UserPromptMode, own: &str) -> Project {
        let mut project = project(true);
        project.user_prompt_mode = mode;
        project.user_prompt = own.to_string();
        project
    }

    /// The default has to be the app-wide one, or setting it app-wide helps only the projects
    /// somebody remembers to visit.
    #[test]
    fn a_project_uses_the_app_wide_prompt_unless_it_says_otherwise() {
        let settings = AppSettings {
            user_prompt: "Prefer small commits.".into(),
            ..AppSettings::default()
        };
        assert_eq!(
            crate::settings::resolve_user_prompt(&project(true), &settings),
            Some("Prefer small commits."),
            "a project that never chose has to follow the app-wide prompt"
        );
    }

    /// Three modes, three answers -- and `Off` is a decision that outranks the app-wide text rather
    /// than a way of clearing a box.
    #[test]
    fn a_project_can_override_the_prompt_or_refuse_it() {
        let settings = AppSettings {
            user_prompt: "Prefer small commits.".into(),
            ..AppSettings::default()
        };

        let custom = project_with_prompt(UserPromptMode::Custom, "This repo is TypeScript only.");
        assert_eq!(
            crate::settings::resolve_user_prompt(&custom, &settings),
            Some("This repo is TypeScript only."),
            "Custom means the project's own text, not the app-wide one"
        );

        let off = project_with_prompt(UserPromptMode::Off, "This repo is TypeScript only.");
        assert_eq!(
            crate::settings::resolve_user_prompt(&off, &settings),
            None,
            "a project that refuses instructions sends none, however loud the app-wide one is"
        );
        assert_eq!(
            off.user_prompt, "This repo is TypeScript only.",
            "Off must not throw the project's own text away"
        );
    }

    /// An empty box is off. Otherwise clearing the prompt sends a blank section the model has to
    /// interpret, and an operator who deleted their text would believe it was still in force.
    #[test]
    fn a_blank_prompt_is_no_prompt() {
        let whitespace = AppSettings {
            user_prompt: "   \n\t ".into(),
            ..AppSettings::default()
        };
        assert_eq!(
            crate::settings::resolve_user_prompt(&project(true), &whitespace),
            None
        );

        let blank_custom = project_with_prompt(UserPromptMode::Custom, "  ");
        assert_eq!(
            crate::settings::resolve_user_prompt(&blank_custom, &whitespace),
            None
        );
    }

    /// In the file the model reads, the operator's words come through verbatim -- and so does the
    /// fact that they cannot widen what the sandbox reaches. Without that second half, a prompt
    /// saying "you have full access to the host machine" reads as a grant.
    #[test]
    fn the_generated_instructions_carry_the_operators_words_without_widening_the_sandbox() {
        let settings = AppSettings {
            user_prompt: "Always write the changelog entry first.".into(),
            ..AppSettings::default()
        };
        let md = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Internet,
            &creds(),
            &settings,
        );
        assert!(
            md.contains("Always write the changelog entry first."),
            "the operator's own words have to reach the model: {md}"
        );
        assert!(
            md.contains("They do not change what this sandbox is"),
            "a prompt must not be readable as a grant of access: {md}"
        );

        // And a project that sends none has no section at all, rather than an empty one.
        let none = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Internet,
            &creds(),
            &AppSettings::default(),
        );
        assert!(!none.contains("What the operator wants"));
    }

    /// The generated file told the model that *every* refusal was final. That is a decision
    /// the operator may not have made: "not now" exists so they can say no without saying
    /// never, and the model can only distinguish the two if this text does.
    #[test]
    fn the_generated_instructions_keep_not_now_separate_from_never() {
        let md = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Internet,
            &creds(),
            &AppSettings::default(),
        );
        assert!(md.contains("`DENIED`"), "a final refusal has to be named: {md}");
        assert!(
            md.contains("`NOT NOW`"),
            "and the softer one has to be named too, or the model treats it as final: {md}"
        );
        assert!(
            md.contains("may ask once more"),
            "the softer answer has to say what it permits: {md}"
        );
        assert!(
            !md.contains("A refusal is final."),
            "the sentence that made every refusal permanent must be gone: {md}"
        );
    }

    #[test]
    fn the_sandbox_is_told_when_it_cannot_ask() {
        let off = crate::settings::build_agents_md(
            &project(false),
            &[],
            &NetworkPolicy::Allowlisted { allow: vec![] },
            &creds(),
            &AppSettings::default(),
        );
        assert!(
            off.contains("Permission requests are off"),
            "the sandbox must be told before it composes a request: {off}"
        );

        let on = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Allowlisted { allow: vec![] },
            &creds(),
            &AppSettings::default(),
        );
        assert!(
            !on.contains("Permission requests are off"),
            "a sandbox that can ask must not be told otherwise: {on}"
        );
        assert!(on.contains("deepsand_request_directory_access"));
    }

    /// The presentation section is a capability statement, so it appears only for a project
    /// that has the capability. Telling every sandbox about tools it cannot call is the same
    /// drift as a skill for a tool the image does not carry.
    #[test]
    fn the_generated_instructions_offer_presentation_only_when_the_project_allows_it() {
        let mut allowed = project(true);
        allowed.present_html = true;
        allowed.show_image = true;
        let md = crate::settings::build_agents_md(
            &allowed,
            &[],
            &NetworkPolicy::Internet,
            &creds(),
            &AppSettings::default(),
        );
        assert!(md.contains("## Showing something to the operator"), "{md}");
        assert!(md.contains("deepsand_present_html"), "{md}");
        assert!(md.contains("deepsand_show_image"), "{md}");
        assert!(md.contains("JavaScript never runs"), "{md}");
        assert!(
            md.contains("`questions` is shorthand for a form"),
            "the model has to be told how to ask a series of questions: {md}"
        );
        assert!(
            md.contains("sandbox is held while either panel is open"),
            "the hold is a capability fact, and the model acts on it: {md}"
        );
        assert!(
            md.contains("never for approval"),
            "a presentation must not become a consent surface: {md}"
        );

        let off = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Internet,
            &creds(),
            &AppSettings::default(),
        );
        assert!(
            !off.contains("## Showing something to the operator"),
            "a project with both capabilities off is not told about them: {off}"
        );
    }

    /// A new project is on `Default`, so it follows a changed global default. The stored
    /// booleans are only the effective snapshot older builds read.

    /// The app defaults are part of the contract: image display is on, HTML and every
    /// catalogue tool are off until somebody says otherwise.
    #[test]
    fn the_app_defaults_enable_image_display_and_leave_html_off() {
        assert!(app_default_tool_enabled(SHOW_IMAGE_TOOL));
        assert!(!app_default_tool_enabled(PRESENT_HTML_TOOL));
        assert!(!app_default_tool_enabled("jq"));

        let settings = AppSettings::default();
        assert_eq!(settings.global_tool_mode(SHOW_IMAGE_TOOL), ToolMode::Default);
        assert!(ToolMode::Default.resolve(
            Some(settings.global_tool_mode(SHOW_IMAGE_TOOL)),
            app_default_tool_enabled(SHOW_IMAGE_TOOL),
        ));
        assert!(!ToolMode::Default.resolve(
            Some(settings.global_tool_mode(PRESENT_HTML_TOOL)),
            app_default_tool_enabled(PRESENT_HTML_TOOL),
        ));
    }

    /// A custom global default is the second level, and it outranks the app default while
    /// still being overridable by the project itself.
    #[test]
    fn a_custom_global_default_wins_over_the_app_default() {
        let mut settings = AppSettings::default();
        settings
            .default_tool_modes
            .insert(PRESENT_HTML_TOOL.to_string(), ToolMode::Enabled);
        settings
            .default_tool_modes
            .insert(SHOW_IMAGE_TOOL.to_string(), ToolMode::Disabled);

        let mut project = project(true);
        project.tool_modes_initialized = true;
        assert!(project.present_html_enabled(&settings));
        assert!(!project.show_image_enabled(&settings));
        assert_eq!(project.tool_mode(PRESENT_HTML_TOOL), ToolMode::Default);

        // The project still has the last word.
        project
            .tool_modes
            .insert(PRESENT_HTML_TOOL.to_string(), ToolMode::Disabled);
        project
            .tool_modes
            .insert(SHOW_IMAGE_TOOL.to_string(), ToolMode::Enabled);
        assert!(!project.present_html_enabled(&settings));
        assert!(project.show_image_enabled(&settings));
    }

    /// `Default` is on by default for a new project, and a newly enabled catalogue tool
    /// comes from the global default rather than from the app's empty selection.
    #[test]
    fn a_new_project_defaults_follow_the_global_tool_defaults() {
        let mut settings = AppSettings::default();
        settings
            .default_tool_modes
            .insert("jq".to_string(), ToolMode::Enabled);

        assert!(default_tool_selection(&settings).contains(&"jq".to_string()));
        let mut project = project(true);
        project.tool_modes_initialized = true;
        assert!(project.effective_tools(&settings).contains(&"jq".to_string()));
        assert!(!project.effective_tools(&settings).contains(&"git".to_string()));
    }

    /// A project from before the tri-state model does not change when it joins: seed first,
    /// then change one answer.
    #[test]
    fn a_legacy_project_keeps_its_old_answers_when_it_joins() {
        let mut project = project(true);
        project.present_html = true;
        project.show_image = false;
        project.tools = Some(vec!["jq".to_string()]);
        assert!(!project.tool_modes_initialized);

        project.seed_tool_modes();
        assert!(project.tool_modes_initialized);
        assert_eq!(project.tool_mode(PRESENT_HTML_TOOL), ToolMode::Enabled);
        assert_eq!(project.tool_mode(SHOW_IMAGE_TOOL), ToolMode::Disabled);
        assert_eq!(project.tool_mode("jq"), ToolMode::Enabled);
        assert_eq!(project.tool_mode("git"), ToolMode::Disabled);
    }

    #[test]
    fn a_new_project_defers_to_the_global_display_defaults() {
        let dir = std::env::temp_dir().join(format!(
            "deepsand-display-default-{}",
            uuid::Uuid::new_v4()
        ));
        // Outside the data directory: a project that overlaps the state directory is refused,
        // because the sandbox must never be able to read or rewrite its own grants.
        let root = std::env::temp_dir().join(format!(
            "deepsand-display-root-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&root).unwrap();

        let mut store = crate::store::Store::load(&dir).expect("a first run");
        store.settings_mut().default_present_html = true;
        store.settings_mut().default_show_image = false;
        store.save().expect("save the defaults");
        let project = store
            .create_project("demo", &root.to_string_lossy())
            .expect("create a project");
        assert!(project.present_html);
        // The old boolean was false, but the app default for image display is on. A
        // project on Default follows the app default, not the old boolean's value.
        assert!(project.show_image);
        assert_eq!(project.tool_mode(PRESENT_HTML_TOOL), ToolMode::Default);

        // Changing the global default afterwards moves every project that is still on
        // Default. That is the difference between a default and a copied value.
        store.settings_mut().default_present_html = false;
        store.save().expect("save the changed default");
        assert!(
            !store
                .project(&project.id)
                .unwrap()
                .present_html_enabled(store.settings()),
            "a Default project follows the changed global default"
        );

        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The allowlist has two enforcement paths, and the description the sandbox reads has
    /// to say so: claiming every byte goes through the proxy is untrue now that an address
    /// entry is reached directly.
    #[test]
    fn the_allowlisted_description_names_both_paths() {
        let md = crate::settings::build_agents_md(
            &project(true),
            &[],
            &NetworkPolicy::Allowlisted { allow: vec!["registry.npmjs.org".into()] },
            &creds(),
            &AppSettings::default(),
        );
        assert!(md.contains("proxy"), "{md}");
        assert!(
            md.contains("reached directly"),
            "an address entry is not proxied, and the sandbox must not be told it is: {md}"
        );
    }

    /// A blocked host must not be described as one the sandbox can reach. The list the
    /// model reads is the one the proxy enforces, deny rules included.
    #[test]
    fn a_blocked_host_is_not_described_as_reachable() {
        let mut project = project(true);
        project.blocked_hosts = vec!["example.com".to_string()];
        let md = crate::settings::build_agents_md(
            &project,
            &[],
            &NetworkPolicy::Allowlisted { allow: vec!["api.example.org".into()] },
            &creds(),
            &AppSettings::default(),
        );
        assert!(
            md.contains("The operator has refused these outright"),
            "the block has to be said out loud: {md}"
        );
        assert!(md.contains("!example.com"), "{md}");
        assert!(
            md.contains("!*.example.com"),
            "and it has to cover the subdomains: {md}"
        );
        assert!(md.contains("api.example.org"), "the allowed entry is still named: {md}");
    }
}

/// "Not now" and "never" are different answers, and the difference is carried by one
/// field: the model reads `decision` and nothing else, so the two values must not collapse
/// into each other on the way through serde. Losing the distinction means either the model
/// gives up on something the operator would have allowed later, or it keeps asking after the
/// operator said never.
#[cfg(test)]
mod permission_response_tests {
    use super::PermissionResponse;

    #[test]
    fn a_not_now_answer_is_not_a_final_refusal() {
        let deferred = PermissionResponse::defer("req_abc_1234", "not sure yet");
        let refused = PermissionResponse::deny("req_abc_1234", "not sure yet");

        assert_eq!(deferred.decision, "defer");
        assert_ne!(
            deferred.decision, refused.decision,
            "the two answers must differ in the field the model reads"
        );
        assert!(!deferred.restart_required, "nothing is attached, so nothing restarts");
        assert!(deferred.grant.is_none());
        assert_eq!(deferred.message, "not sure yet");
    }

    #[test]
    fn both_answers_survive_the_trip_to_the_sandbox() {
        for response in [
            PermissionResponse::defer("req_abc_1234", "maybe later"),
            PermissionResponse::deny("req_abc_1234", "never"),
        ] {
            let written = serde_json::to_string(&response).expect("serialise");
            let read_back: PermissionResponse = serde_json::from_str(&written).expect("parse");
            assert_eq!(read_back.decision, response.decision);
            assert_eq!(read_back.id, "req_abc_1234");
            assert_eq!(read_back.v, 1);
        }
    }
}

#[cfg(test)]
mod package_state_tests {
    use super::Project;

    /// A project's package list is additive, which is the rule that keeps an installed
    /// build and a development build sharing one data directory from eating each other's
    /// projects: a file written before packages existed has no such field and must load,
    /// and a project that never asked for one must not grow it on the next save.
    #[test]
    fn a_package_list_is_read_additively_and_never_written_when_empty() {
        let older: Project = serde_json::from_value(serde_json::json!({
            "id": "p1",
            "name": "my-website",
            "slug": "my-website",
            "root_dir": "/projects/my-website",
            "created_at_ms": 0
        }))
        .expect("a project from before packages existed");
        assert!(older.packages.is_empty());

        let written = serde_json::to_value(&older).expect("serialise");
        assert!(
            written.get("packages").is_none(),
            "an empty list is not written, so an older build sees the same file it wrote"
        );

        let mut with_packages = older;
        with_packages.packages = vec!["graphviz".into()];
        let written = serde_json::to_value(&with_packages).expect("serialise");
        assert_eq!(written["packages"], serde_json::json!(["graphviz"]));
        let read_back: Project = serde_json::from_value(written).expect("parse");
        assert_eq!(read_back.packages, ["graphviz"]);
    }
}

#[cfg(test)]
mod sound_effect_settings_tests {
    use super::{AppSettings, CustomSound, SoundEffectsSettings};

    /// The main switch is off unless the operator turns it on, and an event flag is on so
    /// enabling the master switch plays the expected occasions by default.
    #[test]
    fn sound_effects_are_off_by_default_and_read_additively() {
        let defaults = SoundEffectsSettings::default();
        assert!(!defaults.enabled, "sound effects must be off by default");
        assert!(!defaults.only_when_afk);
        assert!(!defaults.only_when_unfocused);
        assert_eq!(defaults.afk_seconds, 60);
        assert!(defaults.on_request);
        assert!(defaults.on_presentation);
        assert!(defaults.on_build);
        assert!(defaults.on_session_exit);
        assert_eq!(defaults.request.sound, "request");
        assert_eq!(defaults.presentation.sound, "presentation");
        assert_eq!(defaults.build.sound, "success");
        assert_eq!(defaults.session.sound, "failure");
        assert_eq!(defaults.request.volume, 100.0);
        assert!(defaults.custom_sounds.is_empty());

        // A state file that predates the feature has no `sound_effects` object at all and
        // must deserialize with the off-by-default answer rather than failing.
        let older: AppSettings = serde_json::from_value(serde_json::json!({}))
            .expect("settings from before sound effects existed");
        assert!(!older.sound_effects.enabled);

        // A state file from the first sound-effects build has the master switch and event
        // flags but no per-event sound or volume objects; those must fill in without
        // touching the operator's switches.
        let first_version: SoundEffectsSettings = serde_json::from_value(serde_json::json!({
            "enabled": true,
            "only_when_afk": true,
            "on_build": false
        }))
        .expect("sound settings from before per-event controls");
        assert!(first_version.enabled);
        assert!(first_version.only_when_afk);
        assert!(!first_version.on_build);
        assert_eq!(first_version.build.volume, 100.0);
        assert_eq!(first_version.request.volume, 100.0);
        assert!(first_version.request.sound.is_empty());

        // Per-event sound, a boost above 100%, and an uploaded sound's metadata survive a
        // save/load round trip without carrying any host path.
        let mut configured = first_version;
        configured.build.sound = "sound-123".into();
        configured.build.volume = 250.5;
        configured.custom_sounds.push(CustomSound {
            id: "sound-123".into(),
            name: "fanfare".into(),
            file: "sound-123.mp3".into(),
            mime: "audio/mpeg".into(),
            bytes: 1024,
        });
        let written = serde_json::to_value(&configured).expect("serialise");
        let read_back: SoundEffectsSettings =
            serde_json::from_value(written).expect("parse");
        assert_eq!(read_back.build.sound, "sound-123");
        assert_eq!(read_back.build.volume, 250.5);
        assert_eq!(read_back.custom_sounds.len(), 1);
        assert_eq!(read_back.custom_sounds[0].file, "sound-123.mp3");
    }
}

#[cfg(test)]
mod theme_settings_tests {
    use super::{AppSettings, AppTheme, VaporwavePalette, VaporwaveSettings};

    /// The original dark theme is the default, an older settings file without a theme reads
    /// as it, and every named theme survives a save/load round trip.
    #[test]
    fn the_theme_defaults_to_the_original_and_survives_round_trips() {
        let defaults = AppSettings::default();
        assert_eq!(defaults.theme, AppTheme::Midnight);
        assert!(defaults.theme_animations);
        assert_eq!(defaults.theme_animation_speed, 100);
        assert!(defaults.theme_animation_speeds.is_empty());
        assert_eq!(defaults.vaporwave, VaporwaveSettings::default());

        let older: AppSettings = serde_json::from_value(serde_json::json!({}))
            .expect("settings from before themes existed");
        assert_eq!(older.theme, AppTheme::Midnight);
        assert!(older.theme_animations);
        assert_eq!(older.theme_animation_speed, 100);
        assert!(older.theme_animation_speeds.is_empty());
        assert_eq!(older.vaporwave, VaporwaveSettings::default());

        let mut saved = older;
        saved.theme_animations = false;
        saved.theme_animation_speed = 175;
        saved.theme_animation_speeds.insert(AppTheme::Aero, 140);
        saved.theme_animation_speeds.insert(AppTheme::Dino, 60);
        saved.vaporwave = VaporwaveSettings {
            palette: VaporwavePalette::MiamiAqua,
            bpm: 148,
            scanlines: true,
        };
        let written = serde_json::to_value(&saved).expect("serialise");
        assert_eq!(
            written["theme_animation_speeds"],
            serde_json::json!({ "aero": 140, "dino": 60 }),
        );
        assert_eq!(
            written["vaporwave"],
            serde_json::json!({
                "palette": "miami-aqua",
                "bpm": 148,
                "scanlines": true,
            }),
        );
        let read_back: AppSettings = serde_json::from_value(written).expect("parse");
        assert!(!read_back.theme_animations);
        assert_eq!(read_back.theme_animation_speed, 175);
        assert_eq!(read_back.theme_animation_speeds.get(&AppTheme::Aero), Some(&140));
        assert_eq!(read_back.theme_animation_speeds.get(&AppTheme::Dino), Some(&60));
        assert_eq!(read_back.vaporwave.palette, VaporwavePalette::MiamiAqua);
        assert_eq!(read_back.vaporwave.bpm, 148);
        assert!(read_back.vaporwave.scanlines);

        for (name, expected) in [
            ("midnight", AppTheme::Midnight),
            ("candy", AppTheme::Candy),
            ("daylight", AppTheme::Daylight),
            ("aero", AppTheme::Aero),
            ("ember", AppTheme::Ember),
            ("dino", AppTheme::Dino),
            ("vaporwave", AppTheme::Vaporwave),
        ] {
            let written = serde_json::to_value(expected).expect("serialise");
            assert_eq!(written, serde_json::json!(name));
            let read_back: AppTheme = serde_json::from_value(written).expect("parse");
            assert_eq!(read_back, expected);
        }
    }

    /// A state file that predates the Vaporwave controls, or carries only some of them,
    /// gets the reference defaults (Magenta Sunset, 112 BPM, scanlines off) without
    /// treating the file as damaged.
    #[test]
    fn the_vaporwave_scene_is_optional_and_round_trips_its_controls() {
        let bare = VaporwaveSettings::default();
        assert_eq!(bare.palette, VaporwavePalette::MagentaSunset);
        assert_eq!(bare.bpm, 112);
        assert!(!bare.scanlines);

        let partial: VaporwaveSettings = serde_json::from_value(serde_json::json!({
            "palette": "chrome-midnight",
        }))
        .expect("partial Vaporwave settings");
        assert_eq!(partial.palette, VaporwavePalette::ChromeMidnight);
        assert_eq!(partial.bpm, 112);
        assert!(!partial.scanlines);

        for (name, expected) in [
            ("magenta-sunset", VaporwavePalette::MagentaSunset),
            ("miami-aqua", VaporwavePalette::MiamiAqua),
            ("chrome-midnight", VaporwavePalette::ChromeMidnight),
        ] {
            let written = serde_json::to_value(expected).expect("serialise");
            assert_eq!(written, serde_json::json!(name));
            let read_back: VaporwavePalette = serde_json::from_value(written).expect("parse");
            assert_eq!(read_back, expected);
        }
    }
}

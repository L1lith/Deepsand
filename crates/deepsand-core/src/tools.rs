//! The catalogue of tools a sandbox can be given.
//!
//! A "tool" here is something installed into the runtime image, not something the
//! agent runs: the image is built per project, and the tools a project asked for are
//! baked in. That is why the catalogue is data rather than code -- the Dockerfile,
//! the GUI and the request broker all read the same table, so a tool cannot be
//! offered in one place and unavailable in another.
//!
//! # Two things worth knowing
//!
//! * **The container is always Linux**, even when Deepsand runs on Windows or macOS.
//!   So "incompatible with the host operating system" is not the useful test;
//!   what matters is the *base image*. `apk` is unavailable because the image is
//!   Debian, not because of the operator's platform. Availability is reported with
//!   its reason rather than hidden, so a greyed-out entry explains itself.
//! * **Latest versions are requested, not pinned.** Every provider asks for the
//!   newest release. That is what "up to date" means here, and the cost is that two
//!   builds a week apart need not produce the same image. The image records what it
//!   resolved to (see `TOOLS_MANIFEST`) so drift is visible rather than mysterious.
//!
//! # Network
//!
//! A tool may declare hosts it needs to reach. Those are added to the sandbox's
//! effective egress allowlist while the tool is enabled and removed when it is
//! switched off, so turning a capability on and off changes what the sandbox can
//! reach rather than leaving a door propped open.

use serde::{Deserialize, Serialize};

/// Which package mechanism installs a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Provider {
    /// `apt-get install`
    Apt,
    /// `apt-get install` after adding a third-party repository.
    AptRepo,
    /// `npm install -g`
    Npm,
    /// `pip install`
    Pip,
    /// `cargo install`
    Cargo,
    /// `go install`
    Go,
    /// `brew install` (Homebrew on Linux)
    Brew,
    /// `nix profile install`
    Nix,
    /// `apk add` (Alpine only)
    Apk,
    /// Already in the base image; enabling only asserts a minimum version.
    BuiltIn,
    /// Built by a dedicated step in the Dockerfile, because there is no package to install.
    /// The plan records the id; the image step is what fetches the source and its dependencies.
    Source,
}

impl Provider {
    pub fn label(self) -> &'static str {
        match self {
            Provider::Apt => "apt",
            Provider::AptRepo => "apt (third-party repo)",
            Provider::Npm => "npm",
            Provider::Pip => "pip",
            Provider::Cargo => "cargo",
            Provider::Go => "go",
            Provider::Brew => "brew",
            Provider::Nix => "nix",
            Provider::Apk => "apk",
            Provider::BuiltIn => "built in",
            Provider::Source => "source build",
        }
    }
}

/// The base image a tool needs. Kept separate from the host platform on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    /// Works on the Debian-based runtime image, which is the one Deepsand builds.
    Debian,
    /// Alpine only. Nothing Deepsand builds today uses it.
    Alpine,
    /// Any Linux base.
    Any,
}

impl Base {
    /// What to show the operator when a tool cannot be installed here.
    ///
    /// Naming the base rather than the host operating system is deliberate: Deepsand
    /// runs the same Linux container on Windows and macOS, so a tool is never
    /// unavailable because of the operator's platform. It is unavailable because the
    /// image is not the one it needs.
    pub fn label(self) -> &'static str {
        match self {
            Base::Debian => "Debian",
            Base::Alpine => "Alpine",
            Base::Any => "any Linux",
        }
    }

    /// The other base, for a sentence like "Alpine only; this image is Debian".
    fn is_other_image(self) -> bool {
        !matches!(self, Base::Any) && self != RUNTIME_BASE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolCategory {
    /// Switched on for every new project unless the operator says otherwise.
    Utility,
    /// A language runtime or compiler.
    Language,
    /// Something that installs other things.
    PackageManager,
    /// Something the agent gains the ability to do, rather than a tool it runs to do
    /// something else: connectivity it can use, or a screen it can draw on.
    Capability,
    /// Tools whose job is to take an artifact apart: decompilers and reverse-engineering
    /// workbenches. Kept as its own group because they are chosen for a different reason
    /// from the utilities and capabilities around them, and an operator looking for one
    /// should not have to scan the package managers to find it.
    ReverseEngineering,
    /// Tools whose question is about a device or a person rather than an artifact: is there
    /// evidence this machine or this phone was tampered with, and what could not be checked.
    /// Separate from Reverse Engineering because the two are chosen at different moments and
    /// read differently -- a decompiler's output is a program, a triage report's output is a
    /// decision about what to do next.
    CyberSecurity,
}

impl ToolCategory {
    pub fn label(self) -> &'static str {
        match self {
            ToolCategory::Utility => "Utilities",
            ToolCategory::Language => "Languages",
            ToolCategory::PackageManager => "Package managers",
            ToolCategory::Capability => "Capabilities",
            ToolCategory::ReverseEngineering => "Reverse Engineering",
            ToolCategory::CyberSecurity => "Cyber Security",
        }
    }

    /// A stable identifier for the wire, so the sandbox can filter on a category
    /// without having to match the English label a person reads.
    pub fn as_str(self) -> &'static str {
        match self {
            ToolCategory::Utility => "utility",
            ToolCategory::Language => "language",
            ToolCategory::PackageManager => "package_manager",
            ToolCategory::Capability => "capability",
            ToolCategory::ReverseEngineering => "reverse_engineering",
            ToolCategory::CyberSecurity => "cyber_security",
        }
    }

    /// The order the Tools panel puts these sections in.
    ///
    /// Stated rather than inherited from the catalogue: sections used to appear in the order
    /// their first tool happened to be appended, which is the history of the file rather than a
    /// decision. Capabilities lead because they are what an operator comes here to add -- a
    /// browser, a screen, the web; utilities and the two analysis sections close, because they
    /// are chosen for one job and usually already known by name. Cyber Security follows Reverse
    /// Engineering: an operator who has an artifact to understand looks above it, and one who is
    /// worried about a device looks below it, and the two answers are not interchangeable.
    ///
    /// A category missing from this list sorts last rather than disappearing, so adding one
    /// shows up as a section in the wrong place instead of a section nobody ever sees.
    pub const DISPLAY_ORDER: [ToolCategory; 6] = [
        ToolCategory::Capability,
        ToolCategory::Language,
        ToolCategory::PackageManager,
        ToolCategory::Utility,
        ToolCategory::ReverseEngineering,
        ToolCategory::CyberSecurity,
    ];

    /// Where this category sits in the panel.
    pub fn display_rank(self) -> usize {
        Self::DISPLAY_ORDER
            .iter()
            .position(|category| *category == self)
            .unwrap_or(usize::MAX)
    }
}

/// The catalogue in the order the Tools panel shows it.
///
/// By section, and inside a section in the order the tools are written in `CATALOG`. The panel
/// groups consecutive entries by category, so this is the whole of the ordering rule -- there is
/// no second list in the frontend to drift from it.
pub fn catalogue_in_display_order() -> Vec<&'static Tool> {
    let mut tools: Vec<((usize, usize), &'static Tool)> = CATALOG
        .iter()
        .enumerate()
        .map(|(index, tool)| ((tool.category.display_rank(), index), tool))
        .collect();
    tools.sort_by_key(|(key, _)| *key);
    tools.into_iter().map(|(_, tool)| tool).collect()
}

impl Default for ToolCategory {
    fn default() -> Self {
        ToolCategory::Utility
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tool {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub category: ToolCategory,
    pub provider: Provider,
    /// What the provider is asked to install. A space-separated list for `apt`.
    pub package: &'static str,
    /// Hosts the tool needs to reach while it is enabled.
    pub hosts: &'static [&'static str],
    /// What switching this on costs, when that is more than a moment.
    ///
    /// The operator turns these on with a switch, next to a description and a category, and sees
    /// no bill: the browser is about 850 MB and a couple of minutes of building, and `cargo
    /// install` compiles for minutes, and neither is visible from the row that causes it. This is
    /// for those. `None` everywhere else -- a note on every row is noise, and the point of this
    /// one is that it appears only where somebody would have wanted to know first.
    pub cost: Option<&'static str>,
    pub base: Base,
}

/// An MCP server a tool ships, described the way DeepCode's `settings.json` wants it.
///
/// This is deliberately attached to the tool rather than to the settings writer: whether a
/// server exists and whether the image contains it are the same question, and the catalogue is
/// where that question is already answered. A tool with a server registered but not installed
/// turns into a startup error inside the sandbox, which is exactly the kind of claim-about-the-
/// image this project has learned to keep checkable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpServer {
    pub name: &'static str,
    pub command: &'static str,
    pub args: &'static [&'static str],
    /// Environment the server needs inside the sandbox. Kept with the server rather than in the
    /// settings writer, because a path the image pre-populates and a path the server reads have to
    /// be the same string; `runtime/Dockerfile` and the test beside it is what keeps them so.
    pub env: &'static [(&'static str, &'static str)],
}

/// Where the image pre-populates the JAR that the `dejared-mcp` wrapper looks for.
///
/// The wrapper computes `$XDG_CACHE_HOME/dejared-mcp/dejared-mcp-<version>.jar` on first run and
/// downloads it from GitHub if it is absent. In this sandbox that download would have to happen at
/// startup, under an egress policy that may have no route to GitHub at all -- so the build writes
/// the file here instead, and the sandbox only reads it.
pub const DEJARED_CACHE_HOME: &str = "/usr/local/share/dejared-mcp/cache";
/// A writable directory for the decompiler's own file log. `/tmp` is writable even when the
/// sandbox's root filesystem is read-only, and a log written there cannot touch the project.
pub const DEJARED_LOG_DIR: &str = "/tmp/dejared-mcp-logs";

/// The Java runtime the ffdec image build unpacks. It is not the system `java`: ffdec-mcp is
/// compiled for release 25, and the Debian package is older.
pub const FFDEC_JAVA: &str = "/opt/java25/bin/java";
/// The shaded ffdec-mcp server JAR the image build produces.
pub const FFDEC_MCP_JAR: &str = "/usr/local/share/ffdec-mcp/ffdec-mcp.jar";
/// The JPEXS FFDec command-line JAR, installed beside the MCP server for the operations the
/// MCP surface does not expose (bulk exports, SWF/XML conversion).
pub const FFDEC_CLI_JAR: &str = "/usr/local/share/ffdec/ffdec-cli.jar";

/// Where the image installs the `mcp-reverse` server: the compiled JavaScript, the skill
/// database it searches and the signatures it starts from. This tree is image content and is
/// never written to; the wrapper below copies it into the state volume, because the server
/// writes beside its own code and the root filesystem is read-only.
pub const MCP_REVERSE_ROOT: &str = "/usr/local/share/mcp-reverse";
/// The Node runtime the server runs on. It is deliberately *not* the image's `node`:
/// mcp-reverse 5.x requires Node 24, where `node:sqlite` is stable, and the base image is
/// Node 22, where opening the skills database needs an experimental flag. Pinning the second
/// runtime keeps the requirement local to the tool the way ffdec pins its JDK.
pub const MCP_REVERSE_NODE: &str = "/opt/node24/bin/node";
/// The server's entry point, as the pinned source build leaves it.
pub const MCP_REVERSE_ENTRY: &str = "/usr/local/share/mcp-reverse/dist/index.js";
/// The launcher the generated settings name. It materialises the working copy and then execs
/// the pinned runtime, so `mcpServers.mcp-reverse` has one command to start.
pub const MCP_REVERSE_LAUNCHER: &str = "/usr/local/bin/mcp-reverse";
/// Where the launcher puts the working copy: the per-project state volume, not `/tmp`, because
/// the server's decompile cache, memory store and agent mesh are meant to outlive a container.
pub const MCP_REVERSE_STATE_DIR: &str = "/home/deepcode/.deepcode/mcp-reverse";

impl Tool {
    /// The MCP server this tool provides, or `None` when it only installs a program.
    ///
    /// None of the commands is `npx` or a fresh download: the image already carries one exact
    /// version of each server, and a server that pulls "latest" on every sandbox start would be
    /// a different version from the one the tools label names.
    pub fn mcp_server(&self) -> Option<McpServer> {
        match self.id {
            "rea" => Some(McpServer {
                name: "rea",
                command: "rea",
                args: &["mcp"],
                env: &[],
            }),
            "dejared" => Some(McpServer {
                name: "dejared",
                command: "dejared-mcp",
                args: &[],
                env: &[
                    ("XDG_CACHE_HOME", DEJARED_CACHE_HOME),
                    ("DEJARED_LOG_DIR", DEJARED_LOG_DIR),
                ],
            }),
            "ffdec" => Some(McpServer {
                name: "ffdec",
                command: FFDEC_JAVA,
                args: &["-Djava.awt.headless=true", "-jar", FFDEC_MCP_JAR],
                env: &[],
            }),
            // The launcher, not the pinned runtime: it is what puts the server's writable
            // working copy in the state volume before exec'ing, and settings only get one
            // command. Its environment is set there for the same reason -- the paths it
            // prepares and the paths the server reads have to be the same string.
            "mcp-reverse" => Some(McpServer {
                name: "mcp-reverse",
                command: MCP_REVERSE_LAUNCHER,
                args: &[],
                env: &[],
            }),
            _ => None,
        }
    }

    /// The project page the Tools panel links to, or `None` when there is nowhere useful to
    /// send an operator. This is a table rather than a field on every entry because the URL is
    /// presentation, not an installation input -- and one list is easier to keep correct than
    /// twenty scattered string literals. A test asserts every catalogue entry has one.
    pub fn homepage(&self) -> Option<&'static str> {
        match self.id {
            "jq" => Some("https://jqlang.github.io/jq/"),
            "ripgrep" => Some("https://github.com/BurntSushi/ripgrep"),
            "curl" => Some("https://curl.se/"),
            "zip" => Some("https://infozip.sourceforge.net/"),
            "htmlq" => Some("https://github.com/mgdm/htmlq"),
            "git" => Some("https://git-scm.com/"),
            "web-search" => Some("https://www.deepcodeplus.com/"),
            "rea" => Some("https://github.com/morluto/rea"),
            "dejared" => Some("https://github.com/hqkh4nh/dejared-mcp"),
            "ffdec" => Some("https://github.com/Xeleron/ffdec-mcp"),
            "mcp-reverse" => Some("https://github.com/1llu50ry/mcp-reverse"),
            "zero-breach" => Some("https://github.com/interplains/Zero-Breach-Toolkit"),
            "node" => Some("https://nodejs.org/"),
            "npm" => Some("https://www.npmjs.com/"),
            "xvfb" => Some("https://www.x.org/"),
            "puppeteer" => Some("https://pptr.dev/"),
            "wrangler" => Some("https://developers.cloudflare.com/workers/wrangler/"),
            "python" => Some("https://www.python.org/"),
            "cargo" => Some("https://doc.rust-lang.org/cargo/"),
            "go" => Some("https://go.dev/"),
            "apk" => Some("https://wiki.alpinelinux.org/wiki/Alpine_Package_Keeper"),
            "brew" => Some("https://brew.sh/"),
            "nix" => Some("https://nixos.org/"),
            _ => None,
        }
    }
}

/// The base image Deepsand builds against. Changing this changes what is available.
pub const RUNTIME_BASE: Base = Base::Debian;

/// Every tool the GUI may offer.
pub const CATALOG: &[Tool] = &[
    /* --- default utilities ------------------------------------------------ */
    Tool {
        id: "jq",
        label: "jq",
        description: "Command-line JSON processor, for reading and reshaping API responses.",
        category: ToolCategory::Utility,
        provider: Provider::Apt,
        package: "jq",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "ripgrep",
        label: "ripgrep",
        description: "Very fast recursive search. What the agent reaches for instead of grep -r.",
        category: ToolCategory::Utility,
        provider: Provider::Apt,
        package: "ripgrep",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "curl",
        label: "curl",
        description: "HTTP client, for fetching a URL the agent has been allowed to reach.",
        category: ToolCategory::Utility,
        provider: Provider::Apt,
        package: "curl",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "zip",
        label: "zip / unzip",
        description: "Archive creation and extraction.",
        category: ToolCategory::Utility,
        provider: Provider::Apt,
        package: "zip unzip",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "htmlq",
        label: "htmlq",
        description: "CSS-selector queries over HTML, like jq for markup. Useful for scraping.",
        category: ToolCategory::Utility,
        provider: Provider::Cargo,
        package: "htmlq",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "git",
        label: "Git",
        description:
            "Version control. On by default because a development sandbox without git is hard to              use, but it is a tool like any other: switch it off and neither the binary nor the              git config ships.",
        category: ToolCategory::Utility,
        provider: Provider::Apt,
        package: "git",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    /* --- reverse engineering --------------------------------------------- */
    Tool {
        id: "rea",
        label: "REA (reverse engineering)",
        description: "Reverse-engineering analysis for shipped applications and binaries: Electron and JavaScript bundles, .NET assemblies, Go and Rust binaries, archives and PE resources. All analysis runs inside this sandbox.",
        category: ToolCategory::ReverseEngineering,
        provider: Provider::Npm,
        package: "rea-agents",
        // Deliberately empty. REA reads local files; enabling it must not open a network path,
        // and the agent's existing egress policy is what governs a target that needs one.
        hosts: &[],
        cost: Some("Adds about 330 MB and a minute to the next build. Native decompilation needs Ghidra, Hopper or IDA, which this image does not carry."),
        base: Base::Debian,
    },
    Tool {
        id: "dejared",
        label: "Dejared (Java decompiler)",
        description: "Explore and decompile Java `.jar` archives: list packages and resources, search classes and strings, read class metadata, and decompile to Java with CFR, Vineflower or Procyon. Runs inside this sandbox with its own Java 17 runtime. A Spring Boot fat-jar, WAR, EAR or AAR stores classes under a nested prefix and should be unpacked first.",
        category: ToolCategory::ReverseEngineering,
        provider: Provider::Npm,
        package: "dejared-mcp",
        // Deliberately empty. The JAR is pre-downloaded during the image build, so a sandbox with
        // this tool never needs a route to GitHub at run time. A target JAR is a local file.
        hosts: &[],
        cost: Some("Adds a Java 17 runtime and about 25 MB of decompiler JAR, and a minute to the next build."),
        base: Base::Debian,
    },
    Tool {
        id: "ffdec",
        label: "FFDec (Flash decompiler)",
        description: "Analyze, decompile and patch Shockwave Flash (SWF) files: tags, classes, symbols, ActionScript, bytecode, constants and traits, then save the modified SWF. The JPEXS FFDec CLI is included for exports the MCP surface does not cover.",
        category: ToolCategory::ReverseEngineering,
        // No package manager carries ffdec-mcp. The image builds it from source and also installs
        // the upstream JPEXS FFDec CLI, which is why the plan records an id and the Dockerfile
        // owns the install.
        provider: Provider::Source,
        package: "",
        // Deliberately empty. The build downloads what it needs; at run time the server only
        // reads local SWF files and writes the output paths the operator asks for.
        hosts: &[],
        cost: Some("Adds a Java 25 runtime, the FFDec MCP server and the JPEXS FFDec CLI: about 230 MB and a minute to the next build."),
        base: Base::Debian,
    },
    Tool {
        id: "mcp-reverse",
        label: "mcp-reverse (RE workbench)",
        description: "A reverse-engineering workbench behind one MCP server: native PE, ELF, Mach-O, DEX, .NET, Unity and Unreal parsers, entropy and packer triage, YARA rules, x86-64 and ARM64 disassembly and emulation, string decryption, function diffing, and a searchable 4,200-skill knowledge base with an agent mesh and a decompiler hub. The native parsers run inside this sandbox; the Ghidra, IDA, Binary Ninja, x64dbg and Frida bridges need tools running on the operator's machine and report themselves unavailable here.",
        category: ToolCategory::ReverseEngineering,
        // No package registry carries this project: the name on npm is an unrelated, much
        // older package, so the image builds the pinned GitHub tag and owns the install.
        provider: Provider::Source,
        package: "",
        // Deliberately empty. Target binaries are local files, and the decompiler bridges
        // point at `localhost` inside the sandbox; enabling this tool must not widen egress.
        hosts: &[],
        cost: Some("Adds a pinned Node 24 runtime, the server and its 18 MB skill database: about 170 MB and two minutes to the next build."),
        base: Base::Debian,
    },
    /* --- cyber security --------------------------------------------------- */
    Tool {
        id: "zero-breach",
        label: "Zero Breach (spyware triage)",
        description: "Offline triage for published mercenary-spyware indicators -- Pegasus, Predator, Graphite, Candiru and others. Given access to a computer it checks that computer as a whole: browser history, cookies and caches, file SHA-256 against published sample hashes, hosts entries, DNS records and startup entries; pointed at a phone it reads an AndroidQF collection, an iPhone backup, an extracted file system or a sysdiagnose, and pointed at a folder it checks only those files. It reports what it could not check as a gap rather than as clean. Scans are read-only, need no administrator and make no network request, and the indicator sets are downloaded when this image is built. In this sandbox it can only read what is mounted, so a whole-computer scan is one the operator runs on that computer. Made by @archive.genocide on Instagram.",
        category: ToolCategory::CyberSecurity,
        // No package on any index: the image builds the pinned GitHub tag. The indicator
        // sets are downloaded during the build, which is why they are recorded in the image.
        provider: Provider::Source,
        package: "",
        // Deliberately empty, and load-bearing: a scan must never resolve or contact an
        // indicator, and the toolkit refuses to. The sets it searches are downloaded at
        // build time, so enabling this tool opens nothing at run time.
        hosts: &[],
        cost: Some("Adds Python 3, the toolkit and its downloaded indicator sets: about 50 MB, and a minute to the next build."),
        base: Base::Debian,
    },
    /* --- capabilities ----------------------------------------------------- */
    Tool {
        id: "web-search",
        label: "Web search",
        description:
            "DeepCode's own web search. Needs the vendor's API, so it also opens that API in the \
             network filter while it is on.",
        category: ToolCategory::Capability,
        provider: Provider::BuiltIn,
        package: "",
        // The three hosts DeepCode resolves its search API to. Allowed only while
        // this tool is on, so switching search off closes them again.
        hosts: &[
            "deepcode.vegamo.cn",
            "www.deepcodeplus.com",
            "chat.deepcodeplus.com",
        ],
        cost: None,
        base: Base::Any,
    },
    /* --- languages -------------------------------------------------------- */
    Tool {
        id: "node",
        label: "Node.js",
        description: "JavaScript runtime. Already in the base image; enabling asserts the newest line.",
        category: ToolCategory::Language,
        provider: Provider::AptRepo,
        package: "nodejs",
        hosts: &["deb.nodesource.com"],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "npm",
        label: "npm",
        description: "JavaScript package manager, updated to the newest release.",
        category: ToolCategory::PackageManager,
        provider: Provider::Npm,
        package: "npm",
        hosts: &["registry.npmjs.org"],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "xvfb",
        label: "Virtual display (Xvfb)",
        description: "A screen that exists only inside this container, for programs that want one. Nothing appears on the operator's screen, and screenshots are taken of the display itself.",
        category: ToolCategory::Capability,
        provider: Provider::Apt,
        package: "xvfb x11-utils x11-apps",
        hosts: &[],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "puppeteer",
        label: "Puppeteer",
        description: "A browser controlled from Node, with its own copy of Chromium. Renders into the virtual display when one is enabled, so pages behave as they do for a person.",
        category: ToolCategory::Capability,
        provider: Provider::Npm,
        package: "puppeteer",
        hosts: &["registry.npmjs.org", "storage.googleapis.com"],
        cost: Some("Adds about 850 MB to this project's image, and a couple of minutes to the next build: a browser, unpacked, plus the libraries it links against."),
        base: Base::Debian,
    },
    Tool {
        id: "wrangler",
        label: "Wrangler",
        description: "Cloudflare's CLI for Workers, Pages and their KV, R2 and D1 stores.",
        category: ToolCategory::PackageManager,
        provider: Provider::Npm,
        package: "wrangler",
        hosts: &["registry.npmjs.org", "api.cloudflare.com"],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "python",
        label: "Python 3",
        description: "Python runtime with pip and a virtualenv module.",
        category: ToolCategory::Language,
        provider: Provider::Apt,
        package: "python3 python3-pip python3-venv",
        hosts: &["pypi.org", "files.pythonhosted.org"],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "cargo",
        label: "Rust / cargo",
        description: "Rust toolchain via rustup, in the sandbox user's home.",
        category: ToolCategory::Language,
        provider: Provider::AptRepo,
        package: "cargo",
        hosts: &["sh.rustup.rs", "static.rust-lang.org", "crates.io", "static.crates.io"],
        cost: Some("Minutes of compiling the first time this image is built, plus the Rust toolchain."),
        base: Base::Debian,
    },
    Tool {
        id: "go",
        label: "Go",
        description: "Go toolchain, installed from the official tarball.",
        category: ToolCategory::Language,
        provider: Provider::AptRepo,
        package: "golang-go",
        hosts: &["go.dev", "proxy.golang.org", "sum.golang.org"],
        cost: None,
        base: Base::Debian,
    },
    /* --- package managers ------------------------------------------------- */
    // There is deliberately no `apt` entry here. The sandbox has no root and a read-only
    // root filesystem, so `apt-get install` cannot run inside it: a row that offers that
    // is a promise the image cannot keep. Packages an agent needs are requested by name
    // (`deepsand_request_packages`), approved by the operator, and installed by the build;
    // see `crate::packages`.
    Tool {
        id: "apk",
        label: "apk",
        description: "Alpine's package manager.",
        category: ToolCategory::PackageManager,
        provider: Provider::Apk,
        package: "",
        hosts: &["dl-cdn.alpinelinux.org"],
        cost: None,
        base: Base::Alpine,
    },
    Tool {
        id: "brew",
        label: "Homebrew",
        description: "Homebrew on Linux. Self-contained under the sandbox user's home.",
        category: ToolCategory::PackageManager,
        provider: Provider::Brew,
        package: "",
        hosts: &["brew.sh", "github.com", "*.githubusercontent.com"],
        cost: None,
        base: Base::Debian,
    },
    Tool {
        id: "nix",
        label: "Nix",
        description:
            "Nix with flakes. Gives reproducible per-project toolchains, at the cost of a large \
             image and a slower first build.",
        category: ToolCategory::PackageManager,
        provider: Provider::Nix,
        package: "",
        hosts: &["nixos.org", "cache.nixos.org", "releases.nixos.org"],
        cost: None,
        base: Base::Debian,
    },
];

/// Why a tool cannot be installed, or `None` when it can.
pub fn unavailable_reason(tool: &Tool) -> Option<String> {
    if tool.base == Base::Any || tool.base == RUNTIME_BASE {
        return None;
    }
    if tool.base.is_other_image() {
        return Some(format!(
            "'{}' needs a {} image. The Deepsand runtime image is {}, so it cannot be installed \
             here and is switched off.",
            tool.label,
            tool.base.label(),
            RUNTIME_BASE.label()
        ));
    }
    None
}

pub fn is_available(tool: &Tool) -> bool {
    unavailable_reason(tool).is_none()
}

pub fn find(id: &str) -> Option<&'static Tool> {
    CATALOG.iter().find(|tool| tool.id == id)
}

/// What the sandbox is told about one catalogue entry.
///
/// The catalogue itself is compiled in, so the only way the contained model can
/// see it is if the host writes it into the read-only snapshot the bridge reads.
/// That direction matters: the agent may *ask* for a tool, but it may never be the
/// authority on which tools exist or which of them this image can install. The
/// availability verdict is therefore computed here, from the same
/// [`unavailable_reason`] the operator's Tools panel uses, and not accepted from
/// the sandbox.
///
/// `installed` deliberately is **not** a field: which tools the running image
/// carries is already in [`crate::model::SandboxSnapshot::tools`], refreshed from
/// the image's own `deepsand.tools` label. Two answers to that question would
/// eventually disagree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolSummary {
    pub id: String,
    pub label: String,
    pub description: String,
    /// Stable category id, for filtering ("capability", "language", ...).
    pub category: String,
    /// The category as a person reads it ("Capabilities", "Languages", ...).
    pub category_label: String,
    /// What switching this on costs, when that is more than a moment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// Hosts the tool opens in the egress filter while it is enabled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hosts: Vec<String>,
    /// Why this image cannot install it, or `None` when it can.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable: Option<String>,
}

/// The whole catalogue, in the order the Tools panel shows it.
///
/// This is what `build_sandbox_snapshot` puts in `state/sandbox.json`, so
/// `deepsand_list_tools` can enumerate the same catalogue the operator sees,
/// descriptions included, without a second hand-written copy drifting from it.
pub fn summaries() -> Vec<ToolSummary> {
    catalogue_in_display_order()
        .into_iter()
        .map(|tool| ToolSummary {
            id: tool.id.to_string(),
            label: tool.label.to_string(),
            description: tool.description.to_string(),
            category: tool.category.as_str().to_string(),
            category_label: tool.category.label().to_string(),
            cost: tool.cost.map(str::to_string),
            hosts: tool.hosts.iter().map(|host| (*host).to_string()).collect(),
            unavailable: unavailable_reason(tool),
        })
        .collect()
}

/// The tools a new project starts with.
///
/// Empty, deliberately. A tool is minutes of build time and a larger image, and most of the
/// catalogue is only needed by some projects; a sandbox that starts with nothing installs
/// exactly what its project asked for and no more. The catalogue is one dialog away, and an
/// empty selection is a first-class choice everywhere else, so this is not a special case.
pub fn default_selection() -> Vec<String> {
    Vec::new()
}

/// The tools a project from before the tool system is given.
///
/// This list used to be "whatever the catalogue marked `default_on`". It is written out here
/// instead, and frozen: a project with no stored selection has to keep resolving to the image
/// it already has -- the one its tools were built into -- so changing what a *new* project gets
/// must never change what an old one gets. New projects see `default_selection`, which is
/// empty, and there is no per-tool default flag any more: one flag answered both questions,
/// and the answers were already different.
fn legacy_selection() -> Vec<String> {
    const LEGACY_DEFAULTS: &[&str] = &["git", "jq", "ripgrep", "curl", "zip", "htmlq"];
    LEGACY_DEFAULTS
        .iter()
        .filter_map(|id| find(id))
        .filter(|tool| is_available(tool))
        .map(|tool| tool.id.to_string())
        .collect()
}

/// The set of tools that will actually be installed for a project.
///
/// `None` means the project predates the tool system, so it keeps the tools that were
/// the default when it was created -- which is what its image already contains. An
/// explicit list is honoured as given, including an empty one, so "no tools" is
/// expressible, and it is now what a new project starts with.
pub fn resolve(selection: Option<&[String]>) -> Vec<&'static Tool> {
    let ids: Vec<String> = match selection {
        Some(ids) => ids.to_vec(),
        None => legacy_selection(),
    };
    let mut tools: Vec<&'static Tool> = ids
        .iter()
        .filter_map(|id| find(id))
        .filter(|tool| is_available(tool))
        .collect();
    tools.sort_by_key(|tool| tool.id);
    tools.dedup_by_key(|tool| tool.id);
    tools
}

/// The concrete work needed to install a selection.
///
/// This is the single place the catalogue's `provider`/`package` pair is translated
/// into the commands the image build runs. Keeping it here means a tool cannot be
/// listed in the GUI as installable while the Dockerfile quietly does nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallPlan {
    /// Passed to one `apt-get install`.
    pub apt: Vec<String>,
    /// Installed globally with npm, at `@latest`.
    pub npm: Vec<String>,
    /// Installed with `cargo install`.
    pub cargo: Vec<String>,
    /// A toolchain that needs a bespoke installer rather than a package.
    pub rustup: bool,
    pub go: bool,
    pub brew: bool,
    pub nix: bool,
    /// Add the NodeSource repository so `nodejs` is a current line, not Debian's.
    pub node_repo: bool,
    /// The ids this plan came from, for the image label.
    pub ids: Vec<String>,
}

impl InstallPlan {
    /// Whether anything at all will be installed.
    pub fn is_empty(&self) -> bool {
        self.apt.is_empty()
            && self.npm.is_empty()
            && self.cargo.is_empty()
            && !self.rustup
            && !self.go
            && !self.brew
            && !self.nix
            && !self.node_repo
    }
}

pub fn install_plan(selection: Option<&[String]>) -> InstallPlan {
    let mut plan = InstallPlan::default();
    for tool in resolve(selection) {
        plan.ids.push(tool.id.to_string());
        match tool.provider {
            Provider::Apt => {
                for package in tool.package.split_whitespace() {
                    plan.apt.push(package.to_string());
                }
            }
            Provider::Npm => plan.npm.push(tool.package.to_string()),
            Provider::Cargo => plan.cargo.push(tool.package.to_string()),
            // `AptRepo` means "not a plain Debian package". Which bespoke installer
            // is needed depends on the tool, so the ids are matched explicitly here
            // rather than guessed from the package name.
            Provider::AptRepo => match tool.id {
                "node" => plan.node_repo = true,
                "cargo" => plan.rustup = true,
                "go" => plan.go = true,
                other => {
                    debug_assert!(false, "{other} uses AptRepo with no installer mapped");
                    for package in tool.package.split_whitespace() {
                        plan.apt.push(package.to_string());
                    }
                }
            },
            Provider::Pip => {
                for package in tool.package.split_whitespace() {
                    plan.apt.push(format!("python3-{package}"));
                }
            }
            Provider::Go => plan.go = true,
            Provider::Brew => plan.brew = true,
            Provider::Nix => plan.nix = true,
            // Unavailable on this base image, so `resolve` already dropped it.
            Provider::Apk => {}
            // Already in the image: enabling it only documents the intent, which the
            // label records. Nothing is installed.
            Provider::BuiltIn => {}
            // A source build is a dedicated Dockerfile step gated on the tool id. The plan
            // records the id and contributes no package list; the step fetches and verifies
            // the source, then removes its build toolchain from the image.
            Provider::Source => {}
        }
    }
    plan.apt.sort();
    plan.apt.dedup();
    plan.npm.sort();
    plan.npm.dedup();
    plan.cargo.sort();
    plan.cargo.dedup();
    plan
}

/// Hosts contributed by the enabled tools, for the egress allowlist.
///
/// Derived rather than stored, so it cannot fall out of step with the selection:
/// switching a tool off removes its hosts in the same operation.
pub fn hosts_for(selection: Option<&[String]>) -> Vec<String> {
    let mut hosts: Vec<String> = resolve(selection)
        .iter()
        .flat_map(|tool| tool.hosts.iter().map(|host| (*host).to_string()))
        .collect();
    hosts.sort();
    hosts.dedup();
    hosts
}

/// The image tag that carries a tool selection.
///
/// Tools are installed into the image, and projects want different tools, so a single
/// shared tag would mean the last project built decided everyone else's toolchain --
/// a bug that would look like "my tools vanished" and be very hard to explain. The
/// selection is folded into the tag instead, so each distinct selection gets its own
/// image and Docker's layer cache still does the right thing.
///
/// FNV-1a, chosen because it is short, deterministic and dependency-free; this is a
/// cache key, not a security boundary.
pub fn image_for(base: &str, selection: Option<&[String]>) -> String {
    let argument = build_argument(selection);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in argument.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{base}-t{hash:08x}")
}

/// The ids to pass to the image build, in a stable order so identical selections
/// produce identical build arguments (and therefore reuse cache).
pub fn build_argument(selection: Option<&[String]>) -> String {
    resolve(selection)
        .iter()
        .map(|tool| tool.id)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(tools: &[&Tool]) -> Vec<String> {
        tools.iter().map(|tool| tool.id.to_string()).collect()
    }

    #[test]
    fn the_catalogue_has_unique_ids_and_no_blank_labels() {
        let mut seen = std::collections::HashSet::new();
        for tool in CATALOG {
            assert!(seen.insert(tool.id), "duplicate tool id: {}", tool.id);
            assert!(!tool.label.trim().is_empty(), "{} has no label", tool.id);
            assert!(
                !tool.description.trim().is_empty(),
                "{} has no description, so the GUI cannot explain it",
                tool.id
            );
        }
    }

    /// The sandbox's enumeration is derived from the same catalogue, so it cannot offer a
    /// tool the panel does not or omit one the panel has. Descriptions matter as much as
    /// ids here: the model chooses what to ask for from this text.
    #[test]
    fn the_summaries_are_the_catalogue_with_its_descriptions_and_verdicts() {
        let summaries = summaries();
        assert_eq!(
            summaries.len(),
            CATALOG.len(),
            "every catalogue entry has to reach the sandbox"
        );
        let displayed = catalogue_in_display_order();
        assert_eq!(
            summaries.iter().map(|tool| tool.id.as_str()).collect::<Vec<_>>(),
            displayed.iter().map(|tool| tool.id).collect::<Vec<_>>(),
            "display order, the same list the operator's Tools panel shows"
        );

        for (summary, tool) in summaries.iter().zip(displayed) {
            assert_eq!(summary.description, tool.description);
            assert_eq!(summary.category, tool.category.as_str());
            assert_eq!(summary.category_label, tool.category.label());
            assert!(
                !summary.description.trim().is_empty(),
                "{} reaches the sandbox with no description",
                tool.id
            );
        }

        let apk = summaries
            .iter()
            .find(|tool| tool.id == "apk")
            .expect("apk is still in the catalogue");
        assert!(
            apk.unavailable
                .as_deref()
                .is_some_and(|reason| reason.contains("Alpine") && reason.contains("Debian")),
            "an unavailable tool has to carry the reason, or the model will ask for it anyway"
        );
        let jq = summaries
            .iter()
            .find(|tool| tool.id == "jq")
            .expect("jq is still in the catalogue");
        assert_eq!(jq.unavailable, None);
    }

    /// A summary crosses the host/sandbox boundary as JSON. A rename on either side
    /// would leave `deepsand_list_tools` reading fields that are no longer there, so
    /// the names it depends on are asserted rather than assumed.
    #[test]
    fn a_tool_summary_keeps_the_wire_names_the_bridge_reads() {
        let summary = find("puppeteer")
            .map(|tool| {
                summaries()
                    .into_iter()
                    .find(|summary| summary.id == tool.id)
                    .expect("puppeteer is in the catalogue")
            })
            .expect("puppeteer is in the catalogue");
        let json = serde_json::to_value(&summary).unwrap();
        for key in ["id", "label", "description", "category", "categoryLabel", "cost"] {
            assert!(
                json.get(key).is_some(),
                "the bridge reads {key}, and the payload no longer has it: {json}"
            );
        }
        assert!(
            json["cost"].as_str().is_some_and(|cost| cost.contains("MB")),
            "the cost note is what lets the model warn the operator before asking: {json}"
        );
        let back: ToolSummary = serde_json::from_value(json).unwrap();
        assert_eq!(back, summary);
    }

    /// The one tool that adds most of a gigabyte says so, before it is switched on.
    ///
    /// Measured, not estimated: the same image built with and without this tool is 489 MB and
    /// 1.32 GB, and 669 MB of that difference is the browser sitting in the sandbox user's cache.
    /// An operator choosing tools sees a switch and a one-line description, so without this note
    /// the first news of the cost is the next build.
    #[test]
    fn the_browser_tool_says_what_it_costs() {
        let tool = find("puppeteer").expect("the puppeteer tool is in the catalogue");
        let cost = tool.cost.expect("puppeteer has to say what it costs");
        assert!(
            cost.contains("MB") || cost.contains("GB"),
            "the note has to give a size, because that is the part nobody can guess: {cost}"
        );
        assert!(
            cost.to_lowercase().contains("build") || cost.to_lowercase().contains("minute"),
            "and it has to say that the build gets slower, which is the other half: {cost}"
        );
    }

    /// A cost note is shown on a row, so it stays a sentence rather than becoming a paragraph.
    #[test]
    fn every_cost_note_is_a_sentence_short_enough_to_render() {
        for tool in CATALOG {
            let Some(cost) = tool.cost else { continue };
            assert!(
                cost.trim().ends_with('.'),
                "{}'s cost note is not a sentence: {cost}",
                tool.id
            );
            assert!(
                cost.len() <= 160,
                "{}'s cost note is {} characters, which is a paragraph on a tool row",
                tool.id,
                cost.len()
            );
        }
    }

    /// Nothing is installed unless the operator asked for it.
    #[test]
    fn no_tool_is_on_by_default() {
        assert!(
            default_selection().is_empty(),
            "a new project should start with no tools"
        );
        // The ones that used to be on are still there to be chosen -- the default changed,
        // the catalogue did not.
        for id in ["git", "jq", "ripgrep", "curl", "zip", "htmlq"] {
            assert!(find(id).is_some(), "{id} left the catalogue");
        }
    }

    /// A project created before the tool system has no stored selection, and has to keep
    /// resolving to the tools its image already contains. That list is frozen in
    /// `legacy_selection` precisely so "nothing is on by default" for a new project cannot
    /// quietly move an old project onto a different image.
    #[test]
    fn a_project_from_before_the_tool_system_keeps_the_tools_its_image_has() {
        let resolved: Vec<&str> = resolve(None).iter().map(|tool| tool.id).collect();
        assert_eq!(resolved, ["curl", "git", "htmlq", "jq", "ripgrep", "zip"]);
        assert!(
            default_selection().is_empty(),
            "and a new project still gets nothing"
        );
    }

    /// The Tools panel's section order is a decision, not the order tools happened to be added
    /// to the catalogue. The frontend groups consecutive entries, so this is the whole rule.
    #[test]
    fn the_tool_sections_are_listed_in_the_order_the_operator_asked_for() {
        let shown = catalogue_in_display_order();
        assert_eq!(shown.len(), CATALOG.len(), "reordering must not lose a tool");

        let mut sections: Vec<ToolCategory> = shown.iter().map(|tool| tool.category).collect();
        sections.dedup();
        assert_eq!(
            sections,
            ToolCategory::DISPLAY_ORDER.to_vec(),
            "every section present, in this order: capabilities, languages, package managers, \
             utilities, reverse engineering, cyber security"
        );

        // Inside a section, the catalogue's own order is kept.
        let package_managers: Vec<&str> = shown
            .iter()
            .filter(|tool| tool.category == ToolCategory::PackageManager)
            .map(|tool| tool.id)
            .collect();
        assert_eq!(package_managers, ["npm", "wrangler", "apk", "brew", "nix"]);
    }

    /// `apt` is not a tool this image can be built with, and the catalogue must not offer
    /// it. Selecting it used to install nothing, advertise it in the image label and open
    /// the Debian mirrors, while `apt-get install` inside the sandbox could only fail --
    /// no root, read-only root filesystem. Packages are requested by name instead.
    #[test]
    fn apt_is_not_a_tool_because_the_sandbox_cannot_install_anything() {
        assert!(find("apt").is_none());
        assert!(
            crate::packages::is_valid("curl"),
            "the replacement path has to accept real package names"
        );
    }

    /// `tree` was explicitly excluded from the defaults.
    #[test]
    fn tree_is_not_in_the_catalogue() {
        assert!(find("tree").is_none());
        assert!(!default_selection().contains(&"tree".to_string()));
    }

    #[test]
    fn every_tool_the_operator_asked_for_exists() {
        for id in [
            "git", "npm", "node", "python", "cargo", "go", "brew", "nix", "apk", "wrangler",
            "xvfb", "puppeteer", "rea", "dejared", "ffdec", "mcp-reverse", "zero-breach",
        ] {
            assert!(find(id).is_some(), "{id} is missing from the catalogue");
        }
    }

    /// The reverse-engineering tools are one group, not scattered through the capabilities.
    /// The Tools panel groups by category, so this is what makes the section the operator
    /// asked for exist at all.
    #[test]
    fn the_reverse_engineering_tools_share_one_group() {
        let ids: Vec<&str> = CATALOG
            .iter()
            .filter(|tool| tool.category == ToolCategory::ReverseEngineering)
            .map(|tool| tool.id)
            .collect();
        assert_eq!(ids, ["rea", "dejared", "ffdec", "mcp-reverse"]);
        assert_eq!(ToolCategory::ReverseEngineering.label(), "Reverse Engineering");
    }

    /// The Cyber Security section is its own group, it sits after Reverse Engineering, and its
    /// one tool is a read-only scanner that opens no network path. The last part is not a
    /// preference: the toolkit's own rule is that a scanner must never resolve or contact an
    /// indicator, and the sets it searches are downloaded when the image is built.
    #[test]
    fn the_cyber_security_section_follows_reverse_engineering_and_opens_no_egress() {
        let ids: Vec<&str> = CATALOG
            .iter()
            .filter(|tool| tool.category == ToolCategory::CyberSecurity)
            .map(|tool| tool.id)
            .collect();
        assert_eq!(ids, ["zero-breach"]);
        assert_eq!(ToolCategory::CyberSecurity.label(), "Cyber Security");

        let ranks: Vec<usize> = [
            ToolCategory::ReverseEngineering,
            ToolCategory::CyberSecurity,
        ]
        .iter()
        .map(|category| category.display_rank())
        .collect();
        assert!(
            ranks[0] < ranks[1],
            "Cyber Security is asked for after Reverse Engineering, so its rank has to be larger"
        );

        let tool = find("zero-breach").expect("zero-breach is in the catalogue");
        assert_eq!(tool.provider, Provider::Source);
        assert_eq!(tool.package, "", "the source step owns the install");
        assert!(
            tool.hosts.is_empty(),
            "a scan must never resolve an indicator; the indicator sets are built into the image"
        );
        assert!(
            tool.mcp_server().is_none(),
            "zero-breach is a CLI the agent runs, not an MCP server"
        );
        assert_eq!(tool.base, Base::Debian);
        assert!(
            tool.description.contains("as a whole"),
            "the row has to say the toolkit checks a whole computer when it has access to one; \
             it is built for that, and the sandbox's narrower view is a limit of the sandbox"
        );
        assert!(
            tool.description.contains("@archive.genocide"),
            "the author is named in the row: the attribution is theirs, not a nicety"
        );
    }

    /// REA is a reverse-engineering toolkit, and the whole point of putting it in this
    /// catalogue is that it is installed into the sandbox image and nowhere else. Two
    /// properties make that true rather than aspirational: it is an npm global (so the
    /// tools layer installs it), and it contributes no hosts (so enabling it cannot be
    /// mistaken for permission to reach a network).
    #[test]
    fn rea_is_a_local_reverse_engineering_tool_that_installs_into_the_image() {
        let tool = find("rea").expect("rea is in the catalogue");
        assert_eq!(tool.provider, Provider::Npm);
        assert_eq!(tool.package, "rea-agents");
        assert!(
            tool.hosts.is_empty(),
            "REA analyses local files; enabling it must not widen the sandbox's egress"
        );
        assert_eq!(tool.category, ToolCategory::ReverseEngineering);
        assert_eq!(tool.base, Base::Debian);
    }

    /// Dejared is the same shape as REA: an npm global that is installed into the image,
    /// needs no runtime egress, and is off until the operator asks for it. Its Java runtime
    /// and decompiler JAR are added by the image build, not by the agent.
    #[test]
    fn dejared_is_a_local_java_reverse_engineering_tool() {
        let tool = find("dejared").expect("dejared is in the catalogue");
        assert_eq!(tool.provider, Provider::Npm);
        assert_eq!(tool.package, "dejared-mcp");
        assert!(
            tool.hosts.is_empty(),
            "the JAR is pre-downloaded at build time; enabling the tool must not widen egress"
        );
        assert_eq!(tool.category, ToolCategory::ReverseEngineering);
        assert_eq!(tool.base, Base::Debian);
    }

    /// FFDec has no package to install: the image builds ffdec-mcp from source and installs
    /// the upstream JPEXS CLI beside it. It is still a local reverse-engineering tool, and
    /// the agent gets it only when the operator selects it.
    #[test]
    fn ffdec_is_a_source_built_reverse_engineering_tool() {
        let tool = find("ffdec").expect("ffdec is in the catalogue");
        assert_eq!(tool.provider, Provider::Source);
        assert_eq!(tool.package, "", "the source step owns the install, not a provider");
        assert!(
            tool.hosts.is_empty(),
            "the build downloads the source; the running sandbox needs no network"
        );
        assert_eq!(tool.category, ToolCategory::ReverseEngineering);
        assert_eq!(tool.base, Base::Debian);

        let server = tool.mcp_server().expect("ffdec is an MCP server");
        assert_eq!(server.name, "ffdec");
        assert_eq!(server.command, FFDEC_JAVA);
        assert_eq!(
            server.args,
            ["-Djava.awt.headless=true", "-jar", FFDEC_MCP_JAR]
        );
    }

    /// mcp-reverse is another source build, and it has one requirement the image does not
    /// meet: the server opens its skills database through `node:sqlite`, which needs Node 24
    /// to be stable. The base image is Node 22, so the tool brings its own runtime rather
    /// than making every image newer for a tool most projects will not select. The launcher
    /// is the single command settings get, and it is the thing that materialises the
    /// writable working copy -- the server writes its database's side files, its caches and
    /// its audit log beside its own code, and the root filesystem is read-only.
    #[test]
    fn mcp_reverse_is_a_source_build_with_its_own_runtime_and_a_writable_copy() {
        let tool = find("mcp-reverse").expect("mcp-reverse is in the catalogue");
        assert_eq!(tool.provider, Provider::Source);
        assert_eq!(tool.package, "", "the source step owns the install, not a provider");
        assert!(
            tool.hosts.is_empty(),
            "target binaries are local files; enabling this tool must not widen egress"
        );
        assert_eq!(tool.category, ToolCategory::ReverseEngineering);
        assert_eq!(tool.base, Base::Debian);

        let server = tool.mcp_server().expect("mcp-reverse ships a server");
        assert_eq!(server.name, "mcp-reverse");
        assert_eq!(
            server.command, MCP_REVERSE_LAUNCHER,
            "settings name the launcher; it is what prepares the writable copy before exec"
        );
        assert!(server.args.is_empty(), "the launcher takes the entry point from the image");
        assert!(
            server.env.is_empty(),
            "the launcher sets the paths it also creates, so the two cannot disagree"
        );

        // The pinned runtime is not the image's node, and the entry point is inside the
        // image tree the launcher copies from.
        assert_eq!(MCP_REVERSE_NODE, "/opt/node24/bin/node");
        assert!(MCP_REVERSE_ENTRY.starts_with(MCP_REVERSE_ROOT));
        assert!(
            MCP_REVERSE_STATE_DIR.starts_with("/home/deepcode/.deepcode/"),
            "the working copy belongs in the per-project state volume, which outlives a container"
        );
    }

    /// Every tool has a project page, because the Tools panel puts a link beside every name.
    /// A missing entry would render as a row with no link, which is the one thing the operator
    /// asked not to have.
    #[test]
    fn every_tool_links_to_its_project_page() {
        for tool in CATALOG {
            let homepage = tool
                .homepage()
                .unwrap_or_else(|| panic!("{} has no project page", tool.id));
            assert!(
                homepage.starts_with("https://"),
                "{}'s project page is not an https URL: {homepage}",
                tool.id
            );
        }
        assert_eq!(
            find("ffdec").and_then(Tool::homepage),
            Some("https://github.com/Xeleron/ffdec-mcp")
        );
    }

    /// A tool's MCP server is part of the tool, not a second list that can fall behind it.
    /// The settings writer asks the catalogue, so a server cannot be registered for an image
    /// that was not built with it.
    #[test]
    fn only_tools_that_ship_a_server_advertise_one() {
        let rea = find("rea").expect("rea is in the catalogue");
        let server = rea
            .mcp_server()
            .expect("rea is an MCP server as well as a CLI");
        assert_eq!(server.name, "rea");
        assert_eq!(server.command, "rea");
        assert_eq!(server.args, ["mcp"]);
        assert!(server.env.is_empty(), "rea needs no special environment here");

        let dejared = find("dejared").expect("dejared is in the catalogue");
        let server = dejared
            .mcp_server()
            .expect("dejared is an MCP server");
        assert_eq!(server.name, "dejared");
        assert_eq!(server.command, "dejared-mcp");
        assert!(server.args.is_empty(), "dejared-mcp takes no arguments");
        assert!(
            server
                .env
                .iter()
                .any(|(key, value)| *key == "XDG_CACHE_HOME" && *value == DEJARED_CACHE_HOME),
            "the wrapper has to read the JAR from the path the image populated"
        );
        assert!(
            server
                .env
                .iter()
                .any(|(key, value)| *key == "DEJARED_LOG_DIR" && *value == DEJARED_LOG_DIR),
            "the wrapper writes a log, so it needs a writable directory"
        );

        for id in ["jq", "puppeteer", "git", "python"] {
            assert!(
                find(id).and_then(Tool::mcp_server).is_none(),
                "{id} does not ship an MCP server and must not claim to"
            );
        }

        // The permission bridge is always called `deepsand`; a tool that used that name
        // would replace it in the settings map and silently take the request tools away.
        for tool in CATALOG {
            if let Some(server) = tool.mcp_server() {
                assert_ne!(
                    server.name, "deepsand",
                    "{} must not shadow the permission bridge",
                    tool.id
                );
                assert!(!server.command.is_empty(), "{} has no server command", tool.id);
            }
        }
    }

    /* --- availability ----------------------------------------------------- */

    #[test]
    fn an_alpine_package_manager_is_unavailable_on_a_debian_image() {
        let apk = find("apk").expect("apk exists");
        let reason = unavailable_reason(apk).expect("apk should be unavailable");
        // The reason has to say why, not just refuse.
        assert!(reason.contains("Alpine"), "{reason}");
        assert!(reason.contains("Debian"), "{reason}");
        assert!(!is_available(apk));
    }

    #[test]
    fn everything_else_is_available_on_the_runtime_image() {
        for tool in CATALOG.iter().filter(|tool| tool.id != "apk") {
            assert!(
                is_available(tool),
                "{} should be installable: {:?}",
                tool.id,
                unavailable_reason(tool)
            );
        }
    }

    #[test]
    fn an_unavailable_tool_is_never_installed_even_if_selected() {
        let selection = vec!["apk".to_string(), "jq".to_string()];
        assert_eq!(ids(&resolve(Some(&selection))), ["jq"]);
    }

    /* --- selection -------------------------------------------------------- */

    /// A project from before the tool system keeps the tools its image was built with.
    #[test]
    fn no_selection_means_the_tools_from_before_the_tool_system() {
        let kept = ids(&resolve(None));
        assert_eq!(kept, {
            let mut legacy = legacy_selection();
            legacy.sort();
            legacy
        });
        assert!(!kept.is_empty(), "an older project must not lose the tools it has");
    }

    #[test]
    fn an_explicit_empty_selection_installs_nothing() {
        // "No tools" has to be expressible, or the defaults could never be removed.
        assert!(resolve(Some(&[])).is_empty());
    }

    #[test]
    fn an_unknown_id_is_ignored_rather_than_failing_the_build() {
        let selection = vec!["jq".to_string(), "not-a-tool".to_string()];
        assert_eq!(ids(&resolve(Some(&selection))), ["jq"]);
    }

    #[test]
    fn duplicates_are_collapsed() {
        let selection = vec!["jq".to_string(), "jq".to_string()];
        assert_eq!(ids(&resolve(Some(&selection))), ["jq"]);
    }

    #[test]
    fn the_build_argument_is_stable_for_the_same_selection() {
        let a = vec!["ripgrep".to_string(), "jq".to_string()];
        let b = vec!["jq".to_string(), "ripgrep".to_string()];
        assert_eq!(build_argument(Some(&a)), build_argument(Some(&b)));
        assert_eq!(build_argument(Some(&a)), "jq,ripgrep");
    }

    /* --- the install plan -------------------------------------------------- */

    #[test]
    fn the_default_plan_installs_the_default_utilities() {
        let plan = install_plan(None);
        for package in ["git", "jq", "ripgrep", "curl", "zip", "unzip"] {
            assert!(plan.apt.contains(&package.to_string()), "apt is missing {package}");
        }
        // htmlq is a Rust binary, so it comes from cargo rather than apt.
        assert_eq!(plan.cargo, ["htmlq"]);
        assert!(!plan.is_empty());
    }

    /// Each bespoke toolchain has to map to its own installer, or the image would
    /// silently install the wrong (or no) thing.
    #[test]
    fn the_bespoke_toolchains_map_to_their_installers() {
        let plan = install_plan(Some(&[
            "node".to_string(),
            "cargo".to_string(),
            "go".to_string(),
            "brew".to_string(),
            "nix".to_string(),
        ]));
        assert!(plan.node_repo, "node needs the NodeSource repository");
        assert!(plan.rustup, "cargo needs rustup");
        assert!(plan.go, "go needs its own installer");
        assert!(plan.brew, "brew needs its own installer");
        assert!(plan.nix, "nix needs its own installer");
        // None of them should have leaked into the plain apt list.
        assert!(plan.apt.is_empty(), "unexpected apt packages: {:?}", plan.apt);
    }

    #[test]
    fn an_empty_selection_produces_an_empty_plan() {
        assert!(install_plan(Some(&[])).is_empty());
    }

    /// A built-in capability installs nothing but still has to be recorded.
    #[test]
    fn a_builtin_capability_records_its_id_without_installing() {
        let plan = install_plan(Some(&["web-search".to_string()]));
        assert!(plan.is_empty(), "web search has nothing to install");
        assert_eq!(plan.ids, ["web-search"]);
    }

    #[test]
    fn the_plan_is_deduplicated_and_stable() {
        let a = install_plan(Some(&["jq".to_string(), "ripgrep".to_string()]));
        let b = install_plan(Some(&["ripgrep".to_string(), "jq".to_string()]));
        assert_eq!(a.apt, b.apt);
        assert_eq!(a.ids, b.ids);
    }

    /* --- image tags -------------------------------------------------------- */

    #[test]
    fn different_selections_get_different_images() {
        let a = image_for("deepsand/runtime:0.1.0", Some(&["jq".to_string()]));
        let b = image_for("deepsand/runtime:0.1.0", Some(&["jq".to_string(), "go".to_string()]));
        assert_ne!(a, b, "two selections must not share one image");
        assert!(a.starts_with("deepsand/runtime:0.1.0-t"), "{a}");
    }

    #[test]
    fn the_same_selection_always_maps_to_the_same_tag() {
        // Order must not matter, or a project would rebuild its image on every save.
        let a = image_for("base", Some(&["go".to_string(), "jq".to_string()]));
        let b = image_for("base", Some(&["jq".to_string(), "go".to_string()]));
        assert_eq!(a, b);
        assert_eq!(a, image_for("base", Some(&["go".to_string(), "jq".to_string()])));
    }

    #[test]
    fn an_empty_selection_and_the_defaults_differ() {
        assert_ne!(image_for("base", None), image_for("base", Some(&[])));
    }

    /* --- the bulk selections ---------------------------------------------- */

    /// What the "Enable all tools" button sends: every tool this image can hold.
    #[test]
    fn every_available_tool_together_produces_a_usable_plan() {
        let all: Vec<String> = CATALOG
            .iter()
            .filter(|tool| is_available(tool))
            .map(|tool| tool.id.to_string())
            .collect();

        let plan = install_plan(Some(&all));
        // Nothing silently dropped: a button that says "all" must install all.
        assert_eq!(plan.ids.len(), all.len());
        // `apk` cannot be installed here, so it must not be in the list at all.
        assert!(!plan.ids.contains(&"apk".to_string()));

        // The heavy installers are all requested, which is what makes this the largest
        // image Deepsand can build -- and why the UI warns about it.
        assert!(plan.brew, "brew should be requested");
        assert!(plan.nix, "nix should be requested");
        assert!(plan.rustup, "rustup should be requested");
        assert!(plan.go, "go should be requested");
        assert!(plan.node_repo, "the node repository should be requested");

        // No duplicate packages: apt would accept them, but the build argument would
        // change for no reason and invalidate the cache layer.
        let mut sorted = plan.apt.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(plan.apt, sorted, "apt packages must be deduplicated");

        // And it is a different image from the defaults, so switching to it builds
        // rather than silently reusing the default image.
        assert_ne!(image_for("base", Some(&all)), image_for("base", None));
    }

    /// What "Disable all tools" sends: an explicit empty list.
    #[test]
    fn switching_everything_off_is_expressed_and_distinct_from_the_defaults() {
        let off = image_for("base", Some(&[]));
        assert_ne!(off, image_for("base", None), "off must not look like the defaults");
        assert!(install_plan(Some(&[])).is_empty());
        assert!(hosts_for(Some(&[])).is_empty());
    }

    /* --- network ---------------------------------------------------------- */

    #[test]
    fn the_search_tool_contributes_the_vendor_domains() {
        let hosts = hosts_for(Some(&["web-search".to_string()]));
        assert_eq!(
            hosts,
            ["chat.deepcodeplus.com", "deepcode.vegamo.cn", "www.deepcodeplus.com"]
        );
    }

    /// The behaviour the operator asked for: switching search off closes the door
    /// again, rather than leaving it propped open from an earlier session.
    #[test]
    fn switching_search_off_removes_its_hosts() {
        let on = hosts_for(Some(&["web-search".to_string()]));
        let off = hosts_for(Some(&[]));
        assert!(!on.is_empty());
        assert!(off.is_empty());
        for host in on {
            assert!(!off.contains(&host), "{host} lingered after search was switched off");
        }
    }

    #[test]
    fn a_default_utility_contributes_no_hosts() {
        assert!(hosts_for(Some(&["jq".to_string(), "ripgrep".to_string()])).is_empty());
    }

    #[test]
    fn tool_hosts_are_deduplicated() {
        let hosts = hosts_for(Some(&["brew".to_string(), "go".to_string()]));
        let mut sorted = hosts.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(hosts, sorted);
    }

    /* --- serialisation ---------------------------------------------------- */

    #[test]
    fn a_project_without_a_tool_selection_still_loads() {
        // An older project has no `tools` key at all; it must resolve to defaults
        // rather than to nothing, or every existing image would silently lose jq.
        let selection: Option<Vec<String>> = None;
        assert!(!resolve(selection.as_deref()).is_empty());
    }
}

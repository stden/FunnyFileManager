//! Purpose: The Commands drop-down table of the F9 menu bar.

use crate::action::Action::Menu;
use crate::action::{Action, ToolCommand};

use super::super::{Entry, MenuCommand};

/// Everything that is not about one file.
pub(in crate::menu) const COMMANDS: &[Entry] = &[
    Entry::item(
        "Action statistics (stats)",
        "",
        Menu(MenuCommand::Performance),
    ),
    Entry::item(
        "Language servers (LSP)",
        "",
        Menu(MenuCommand::LanguageServers),
    ),
    Entry::item(
        "Data&base explorer",
        "",
        Menu(MenuCommand::DatabaseExplorer),
    ),
    Entry::item("Update pac&kages", "", Menu(MenuCommand::UpdatePackages)),
    Entry::item(
        "Edit PATH (current user)",
        "",
        Menu(MenuCommand::Path(crate::path_env::Scope::User)),
    ),
    Entry::item(
        "Edit PATH (all users)",
        "",
        Menu(MenuCommand::Path(crate::path_env::Scope::System)),
    ),
    Entry::item("&Find file", "Alt+F7", Action::Tool(ToolCommand::FindFile)),
    Entry::item("&History", "Alt+F8", Action::Tool(ToolCommand::History)),
    Entry::item(
        "&Video mode",
        "Alt+F9",
        Action::Tool(ToolCommand::VideoMode),
    ),
    Entry::item(
        "Fi&nd folder",
        "Alt+F10",
        Action::Tool(ToolCommand::FindFolder),
    ),
    Entry::item(
        "File view histor&y",
        "Alt+F11",
        Action::Tool(ToolCommand::ViewHistory),
    ),
    Entry::item(
        "F&olders history",
        "Alt+F12",
        Action::Tool(ToolCommand::FolderHistory),
    ),
    Entry::Separator,
    Entry::item("&Swap panels", "Ctrl+U", Action::SwapPanels),
    Entry::item("&Panels On/Off", "Ctrl+O", Action::ToggleConsole),
    Entry::item("&Compare folders", "", Menu(MenuCommand::Compare)),
    Entry::Separator,
    Entry::item("Edit user &menu", "", Menu(MenuCommand::UserMenu)),
    Entry::item("File &associations", "", Menu(MenuCommand::Associations)),
    Entry::item("Fol&der shortcuts", "", Menu(MenuCommand::Shortcuts)),
    Entry::item(
        "Find duplicate blocks",
        "",
        Menu(MenuCommand::FindDuplicates),
    ),
    Entry::item(
        "F&ile panel filter",
        "Ctrl+I",
        Action::Tool(ToolCommand::Filter),
    ),
    Entry::Separator,
    Entry::item("Pl&ugin commands", "F11", Action::PluginCommands),
    Entry::item("Install MCP s&erver", "", Menu(MenuCommand::McpInstall)),
    Entry::item("Sc&reens list", "F12", Action::Tool(ToolCommand::Screens)),
    Entry::item("Task &list", "Ctrl+W", Action::Tool(ToolCommand::Tasks)),
    Entry::item("Ho&tplug devices list", "", Menu(MenuCommand::Devices)),
    Entry::Separator,
    Entry::item("&Go to root", "Ctrl+\\", Action::GoRoot),
    #[cfg(windows)]
    Entry::item("&WSL manager", "Ctrl+Alt+W", Action::WslManagement),
    Entry::item(
        "Git pull for all repositories",
        "",
        Menu(MenuCommand::GitPullAll),
    ),
    Entry::item("Space analysis", "", Menu(MenuCommand::SpaceAnalysis)),
    Entry::item("Token usage", "", Menu(MenuCommand::TokenUsage)),
    Entry::item("Cloudflare DNS", "", Menu(MenuCommand::CloudflareDns)),
    Entry::item("Things catalog", "", Menu(MenuCommand::ThingsCatalog)),
    Entry::item(
        "Clean temporary files",
        "",
        Menu(MenuCommand::SystemTempCleanup),
    ),
    Entry::item("Disk cleanup", "", Menu(MenuCommand::DiskCleanup)),
    Entry::item(
        "Update and rebase Git branch",
        "",
        Menu(MenuCommand::SyncGitBranch),
    ),
    #[cfg(windows)]
    Entry::item("Optimize volume", "", Menu(MenuCommand::VolumeMaintenance)),
    #[cfg(windows)]
    Entry::item(
        "Windows optimizations",
        "",
        Menu(MenuCommand::WindowsOptimizations),
    ),
    #[cfg(windows)]
    Entry::item(
        "Windows bottlenecks",
        "",
        Menu(MenuCommand::WindowsBottlenecks),
    ),
    #[cfg(windows)]
    Entry::item(
        "Windows OpenSource alternatives",
        "",
        Menu(MenuCommand::WindowsFoss),
    ),
    #[cfg(windows)]
    Entry::item("Start Print Spooler", "", Menu(MenuCommand::StartSpooler)),
    Entry::item(
        "Connect all network drives",
        "",
        Menu(MenuCommand::ConnectNetworkDrives),
    ),
    Entry::item(
        "Edit network drives (ffm.yml)",
        "",
        Menu(MenuCommand::EditNetworkDrives),
    ),
    Entry::item("Connect to FTP server", "", Menu(MenuCommand::FtpConnect)),
    Entry::item("Jira issues", "", Menu(MenuCommand::JiraIssues)),
    Entry::item("MCP services", "", Menu(MenuCommand::McpServices)),
    Entry::item("AI assistant", "", Menu(MenuCommand::AiAssistant)),
    Entry::item(
        "Christmas & New Year effects",
        "",
        Menu(MenuCommand::HolidayEffects),
    ),
];

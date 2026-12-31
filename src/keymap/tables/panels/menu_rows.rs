//! Purpose: the `panels` rows no key runs by default — the F9 rows Far
//! gives no key and this program's own, then the pages of the Options
//! menu. Each is an action like any other and can be given a key.

use crate::action::Action;
use crate::keymap::Origin::{FarNoKey, Ffm};
use crate::keymap::{row, Group};
use crate::menu::{MenuCommand, SettingsPage as Page};
use crate::path_env::Scope;

use Action::Menu;
use MenuCommand::Settings;

pub(super) const KEYLESS: Group<Action> = Group {
    title: "F9 commands without a default key",
    rows: &[
        row(
            "system_temp_cleanup",
            Menu(MenuCommand::SystemTempCleanup),
            &[],
        )
        .note(Ffm, "Clean old temporary files"),
        row("token_usage", Menu(MenuCommand::TokenUsage), &[])
            .note(Ffm, "Provider token usage reports"),
        row("things_catalog", Menu(MenuCommand::ThingsCatalog), &[])
            .note(Ffm, "Import Things catalog machines as sessions"),
        row("cloudflare_dns", Menu(MenuCommand::CloudflareDns), &[])
            .note(Ffm, "Cloudflare DNS records: edit A records, TTL and proxy"),
        row("compare_folders", Menu(MenuCommand::Compare), &[]).note(FarNoKey, "Compare folders"),
        row("edit_user_menu", Menu(MenuCommand::UserMenu), &[])
            .note(FarNoKey, "Edit the user menu"),
        row("file_associations", Menu(MenuCommand::Associations), &[])
            .note(FarNoKey, "File associations"),
        row("folder_shortcuts", Menu(MenuCommand::Shortcuts), &[])
            .note(FarNoKey, "Folder shortcuts"),
        row("find_duplicates", Menu(MenuCommand::FindDuplicates), &[])
            .note(Ffm, "Find repeated blocks of source text"),
        row("hotplug_devices", Menu(MenuCommand::Devices), &[])
            .note(FarNoKey, "Hotplug devices list"),
        row("install_mcp_server", Menu(MenuCommand::McpInstall), &[])
            .note(Ffm, "Install the MCP server for AI clients"),
        row("language_servers", Menu(MenuCommand::LanguageServers), &[])
            .note(Ffm, "Language servers of the editor"),
        row(
            "database_explorer",
            Menu(MenuCommand::DatabaseExplorer),
            &[],
        )
        .note(Ffm, "Browse databases: connections, tables, rows"),
        row("update_packages", Menu(MenuCommand::UpdatePackages), &[])
            .note(Ffm, "Update the system's packages"),
        row("action_statistics", Menu(MenuCommand::Performance), &[])
            .note(Ffm, "How long each action took"),
        row("edit_path_user", Menu(MenuCommand::Path(Scope::User)), &[])
            .note(Ffm, "Edit PATH of the current user"),
        row(
            "edit_path_system",
            Menu(MenuCommand::Path(Scope::System)),
            &[],
        )
        .note(Ffm, "Edit PATH of all users"),
        row("sync_git_branch", Menu(MenuCommand::SyncGitBranch), &[]).note(
            Ffm,
            "Pull the current branch, update main and rebase on origin/main",
        ),
        row("git_pull_all", Menu(MenuCommand::GitPullAll), &[])
            .note(Ffm, "Git pull for all repositories"),
        row("space_analysis", Menu(MenuCommand::SpaceAnalysis), &[])
            .note(Ffm, "Space analysis of the active folder"),
        #[cfg(windows)]
        row("optimize_volume", Menu(MenuCommand::VolumeMaintenance), &[])
            .note(Ffm, "TRIM or defragment the local volume"),
        #[cfg(windows)]
        row(
            "windows_optimizations",
            Menu(MenuCommand::WindowsOptimizations),
            &[],
        )
        .note(Ffm, "Windows performance and power optimizations"),
        #[cfg(windows)]
        row(
            "windows_bottlenecks",
            Menu(MenuCommand::WindowsBottlenecks),
            &[],
        )
        .note(Ffm, "Find and fix Windows performance bottlenecks"),
        #[cfg(windows)]
        row("windows_foss", Menu(MenuCommand::WindowsFoss), &[]).note(
            Ffm,
            "List installed Windows apps and OpenSource replacements",
        ),
        #[cfg(windows)]
        row("start_spooler", Menu(MenuCommand::StartSpooler), &[])
            .note(Ffm, "Start the local Print Spooler"),
        row("disk_cleanup", Menu(MenuCommand::DiskCleanup), &[])
            .note(Ffm, "Temporary files and tool caches, as a checklist"),
        row(
            "connect_network_drives",
            Menu(MenuCommand::ConnectNetworkDrives),
            &[],
        )
        .note(Ffm, "Connect all network drives from ffm.yml"),
        row(
            "edit_network_drives",
            Menu(MenuCommand::EditNetworkDrives),
            &[],
        )
        .note(Ffm, "Edit network drives in ffm.yml"),
        row("ftp_connect", Menu(MenuCommand::FtpConnect), &[])
            .note(Ffm, "Connect to an FTP or FTPS server"),
        row("jira_issues", Menu(MenuCommand::JiraIssues), &[])
            .note(Ffm, "Browse and export Jira stories"),
        row("mcp_services", Menu(MenuCommand::McpServices), &[])
            .note(Ffm, "Browse Streamable HTTP MCP services and tools"),
        row("ai_assistant", Menu(MenuCommand::AiAssistant), &[])
            .note(Ffm, "Open the AI assistant (Anthropic, OpenAI, Codex)"),
        row("holiday_effects", Menu(MenuCommand::HolidayEffects), &[])
            .note(Ffm, "Christmas & New Year festive effects studio"),
    ],
};

/// A page of the Options menu, under the title its dialog shows.
const fn page(name: &'static str, page: Page) -> crate::keymap::Row<Action> {
    row(name, Menu(Settings(page)), &[]).note(FarNoKey, page.title())
}

pub(super) const OPTIONS: Group<Action> = Group {
    title: "Options pages without a default key",
    rows: &[
        page("settings_system", Page::System),
        page("settings_panel", Page::Panel),
        page("settings_tree", Page::Tree),
        page("settings_interface", Page::Interface),
        page("settings_language", Page::Language),
        page("settings_plugins", Page::Plugins),
        page("settings_plugin_manager", Page::PluginManager),
        page("settings_dialog", Page::Dialog),
        page("settings_menu", Page::Menu),
        page("settings_command_line", Page::CommandLine),
        page("settings_auto_complete", Page::AutoComplete),
        page("settings_information", Page::Information),
        page("settings_masks", Page::Masks),
        page("settings_confirmations", Page::Confirmations),
        page("settings_panel_modes", Page::PanelModes),
        page("settings_descriptions", Page::Descriptions),
        page("settings_folder_descriptions", Page::FolderDescriptions),
        page("settings_viewer", Page::Viewer),
        page("settings_editor", Page::Editor),
        page("settings_code_pages", Page::CodePages),
        page("settings_colors", Page::Colors),
        row("settings_font_size", Menu(Settings(Page::FontSize)), &[])
            .note(Ffm, Page::FontSize.title()),
        page("settings_highlighting", Page::Highlighting),
        page("settings_images", Page::Images),
    ],
};

#[cfg(test)]
mod tests;

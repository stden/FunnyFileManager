<!-- Purpose: Index of user and developer tutorials. -->

# FFM tutorials

These pages describe what FunnyFileManager does today. They are not a general
Amazon Web Services course.

## User tutorials

| Page                                                    | What it covers                                                                                   |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| [FFM application sessions over MCP](mcp-application.md) | Stateful panels, editor, dialogs, background jobs and private external terminals                 |
| [Connecting AI clients to FFM](mcp-clients.md)          | Local stdio installer and Streamable HTTP setup for ChatGPT, Claude, Grok, Codex, Junie and Kiro |
| [Clean temporary files](system-temp-cleanup.md)         | Preview and confirm removal of temporary files older than seven days                             |
| [Token usage](token-usage.md)                           | Automatic usage reports for OpenAI, Anthropic and OpenRouter                                     |
| [Network drives](network-drives.md)                     | Private ffm.yml mappings discovered on Windows and Linux                                         |
| [Local filesystems](filesystems.md)                     | Drives, panel listings, hidden names, links, and copies that ask before overwriting              |
| [AWS profiles](aws.md)                                  | The credentials file, the profile list, and which region the client uses                         |
| [S3](s3.md)                                             | Object keys versus folders, the path syntax, library operations, and the MCP tools               |
| [Jira, remote MCP, and AI assistant](jira-mcp-ai.md)    | Jira browser, external MCP client tools, and AI assistant configuration                          |

Read them in that order. The local filesystem is what both panels show. AWS is
only how a profile is named and authenticated. S3 is a separate object store:
the library and the MCP server can list, copy, upload, download, and delete
objects. The panels do not browse a bucket yet. Choosing an S3 row in the
drive menu leaves the panel on its local directory and says so in the status
line.

## Developer tutorials

| Guide                                                  | Language | What it covers                                                                                        |
| ------------------------------------------------------ | -------- | ----------------------------------------------------------------------------------------------------- |
| [Rust в FFM: практический учебник](rust/README.md)     | RU       | Enums, newtypes, ownership, errors, background work, performance and testing around `TokenUsagePanel` |
| [Rust best practices tutorial](rust-best-practices.md) | EN       | Standalone `rustdoc`-verified design, error handling, testing and verification examples from FFM      |

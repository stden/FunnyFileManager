<!-- Purpose: Describes how to report a vulnerability. -->

**English** | [Русский](SECURITY.ru.md)

# Security policy

## Reporting a vulnerability

Report it privately: open the repository's **Security** tab and choose **Report a vulnerability** (GitHub Security Advisories). Do not open a public issue or pull request for it.

Include the version or commit, the operating system, the steps to reproduce and what an attacker gains. For the MCP server also give the `FFM_MCP_*` settings, without tokens.

If the **Report a vulnerability** button is absent, open an issue that only asks for a private channel, without details.

## Supported versions

No release has been published; fixes go to the `main` branch.

## What the MCP server may do

`ffm-mcp` can change and delete files unless `FFM_MCP_READONLY=1` is set. The settings and their limits are described in the [README](README.md#mcp-server) and the [server reference](mcp/MCP.md#-security). Behaviour described there as allowed is not a vulnerability; getting past those limits is.

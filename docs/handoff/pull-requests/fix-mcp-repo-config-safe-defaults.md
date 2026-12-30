<!-- Purpose: Pull request description, English and Russian. -->

# Disable privileged MCP tools in the repository config

## English

**What was wrong.** The `.mcp.json` at the repository root set `FFM_MCP_ALLOW_APPLICATION=1` and `FFM_MCP_ALLOW_KDBX=1`. Any agent that opened the repository got application sessions (commands and server connections with the user's permissions) and KeePass export.

**How it is checked.** The test reads `.mcp.json` and requires that no server enables either permission. `cargo test --locked --bins -- tests::repository_config` (run in `mcp/`).

**What changed.** Both variables are now `0`. Whoever needs these tools enables them in their own client configuration.

**Not verified.** Client configurations outside the repository were not examined.

## Русский

**Что было не так.** Файл `.mcp.json` в корне репозитория задавал `FFM_MCP_ALLOW_APPLICATION=1` и `FFM_MCP_ALLOW_KDBX=1`. Любой агент, открывший репозиторий, получал сеансы приложения (выполнение команд и подключения к серверам с правами пользователя) и экспорт из KeePass.

**Как проверяется.** Тест читает `.mcp.json` и требует, чтобы ни один сервер не включал эти два разрешения. `cargo test --locked --bins -- tests::repository_config` (из каталога `mcp/`).

**Что изменено.** Обе переменные получили значение `0`. Кому эти инструменты нужны, включает их в собственной настройке клиента.

**Что не проверено.** Настройки клиентов вне репозитория не проверялись.

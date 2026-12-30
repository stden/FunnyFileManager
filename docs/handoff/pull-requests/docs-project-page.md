<!-- Purpose: Pull request description, English and Russian. -->

# [+] Add a bilingual project page with real screenshots

## English

**Added.** README in English and Russian with screenshots of the two panels, viewer, editor, menu and copy dialog, the MCP server settings, numbers with their sources and an editor redraw chart. The detail removed from README is in `docs/user-guide.md` and `CONTRIBUTING.md`. Also: changelog, security policy, issue forms and a pull request template.

**How the screenshots are made.** `sh scripts/screenshots.sh` runs three examples that draw invented data with the program's own UI code. The clock and the login name are pinned, and Colorer is off. The `Screenshots` workflow renders them again on a pull request and compares byte for byte.

**How it is checked.** `sh scripts/screenshots.sh <directory>` twice with a different `HOME`, `USER` and `TZ` gives identical files; `python3 ffm.py lint markdown`; `sh scripts/check_translations.sh` (runs in the Lint workflow); `actionlint`; `shellcheck -S warning`; `cargo clippy --no-default-features --example …`.

**Not checked.** How GitHub renders the page, the badges and the Mermaid chart. The workflows have not run on GitHub, so it is not confirmed that Linux renders the same bytes as macOS. `typos`, yamllint and the private data test were not run.

**For the author to decide.** `Cargo.toml` says MIT, but there is no `LICENSE` file.

## Русский

**Добавлено.** README на английском и русском со снимками двух панелей, просмотрщика, редактора, меню и диалога копирования, настройками MCP-сервера, цифрами с источниками и графиком перерисовки редактора. Подробности, убранные из README, перенесены в `docs/user-guide.md` и `CONTRIBUTING.md`. Также добавлены история изменений, политика безопасности, формы issue и шаблон pull request.

**Как получаются снимки.** `sh scripts/screenshots.sh` запускает три примера, которые рисуют вымышленные данные кодом интерфейса самой программы. Часы и имя пользователя закреплены, Colorer выключен. Workflow `Screenshots` на pull request получает снимки заново и сравнивает побайтово.

**Как проверяется.** `sh scripts/screenshots.sh <каталог>` дважды с разными `HOME`, `USER` и `TZ` даёт одинаковые файлы; `python3 ffm.py lint markdown`; `sh scripts/check_translations.sh` (выполняется в workflow Lint); `actionlint`; `shellcheck -S warning`; `cargo clippy --no-default-features --example …`.

**Не проверено.** Как GitHub показывает страницу, badges и диаграмму Mermaid. Workflows на GitHub не запускались, поэтому не подтверждено, что в Linux получаются те же байты, что в macOS. `typos`, yamllint и тест на личные данные не запускались.

**Решение автора.** В `Cargo.toml` указана лицензия MIT, но файла `LICENSE` нет.

<!-- Purpose: Объясняет, как собирать, проверять и предлагать изменения. -->

[English](CONTRIBUTING.md) | **Русский**

# Участие в разработке

## Сборка

Версия Rust закреплена в `rust-toolchain.toml`. [mise](https://mise.jdx.dev/) выбирает toolchain и запускает задачи проекта; он же устанавливает заданные версии Python и RTK. Команды выполняются из корня репозитория:

```sh
rtk proxy mise trust
rtk proxy mise install --locked
rtk proxy mise tasks ls
rtk proxy mise run fmt:check
rtk proxy mise run test
rtk proxy mise run build
rtk proxy mise run ci
```

Задача `ci` запускает все статические проверки, затем тесты features и BDD. Личные настройки задаются в `mise.local.toml`; Git не отслеживает этот файл и его lockfile. После смены версии инструмента просмотрите изменения `mise.lock`.

Обычные `cargo build` и `cargo run` используют инкрементный профиль разработки: код проекта не оптимизируется, зависимости оптимизируются. Для рабочего файла используйте `cargo build --release`. MCP package устроен так же; см. [руководство по сборке](docs/knowledge-base/04-development-workflow/build-run-test.md).

## Проверки

```bash
cargo test                         # Unit and integration tests
./ffm.py lint                      # Format, spelling, Markdown, complexity, duplication, Clippy and coverage
./ffm.py lint self-test            # Script unit tests, then readability limits
./ffm.py coverage                  # Require 100% of production Rust and Python lines
cargo mutants                      # Targeted mutation testing
cargo bench --bench utils_bench    # Criterion benchmarks for basic helpers and models
```

Проверка покрытия охватывает все Rust packages, наборы features и сценарии сборки, а также инструменты на Python и их дочерние процессы. Строки считаются точно, отчёты остаются в `target/coverage-full`. Установите `cargo-llvm-cov`, компонент Rust `llvm-tools` и зависимость Python из `requirements-coverage.txt`; запускайте `ffm.py` этим интерпретатором. Подготовка окружения и измерения Windows и native Colorer, обязательные в CI, описаны в [руководстве по сборке](docs/knowledge-base/04-development-workflow/build-run-test.md).

## Что требует CI

Workflows: [`tests.yml`](.github/workflows/tests.yml), [`lint.yml`](.github/workflows/lint.yml) и [`screenshots.yml`](.github/workflows/screenshots.yml).

- 100 % покрытия строк рабочего кода Rust, отдельно в Linux и в Windows, и сценариев на Python. Тесты сценариев лежат в `scripts/tests/`.
- `./ffm.py lint`: форматирование, орфография (`typos`), таблицы Markdown, сложность, дублирование, матрица features для Clippy и архитектурные проверки.
- Ruff и mypy для Python, `shellcheck -S warning` для shell, yamllint для YAML, actionlint для workflows.
- `cargo deny` для зависимостей, mutation testing изменённых строк и пределы размера release-файлов.
- Отсутствие личных данных в отслеживаемых файлах: тест отклоняет адреса почты, пути домашних каталогов, публичные IP-адреса и строки, похожие на ключи.
- Снимки в `docs/screenshots/` соответствуют интерфейсу. После видимого изменения выполните `sh scripts/screenshots.sh` и добавьте результат в commit.
- Английские и русские документы соответствуют друг другу: `sh scripts/check_translations.sh`.

## Документация на двух языках

`README`, `CHANGELOG`, `CONTRIBUTING`, `SECURITY` и `docs/user-guide` существуют парами `X.md` и `X.ru.md`. Меняйте оба файла в одном pull request и сохраняйте одинаковые заголовки.

## Сообщения commit

Формат записан в [`.gitmessage`](.gitmessage); `git config commit.template .gitmessage` подставляет его в редактор.

```text
[MARKER] Brief summary (50 characters or less)

[+] Added feature, file or test
[-] Removed code, file or dependency
[!] Refactored, fixed or changed behavior
```

## Архитектура

Исполняемый файл передаёт работу тонкому фасаду библиотеки. За управление приложением, состояние, отображение и действия с файловой системой отвечают разные модули:

```mermaid
flowchart LR
    Main[main and bootstrap] --> App[application: event loop and dispatch]
    App --> Input[Input routing and typed command DSLs]
    Input --> Commands[Action, EditorCommand, WslCommand and Command]
    Commands --> Interpret[Interpreters for each input context]
    App --> Ops[ops: canonical operations]
    Interpret --> Ops
    Ops --> Adapters[directory, file, shell and optional adapters]
    Ops --> State[models: application state]
    App --> UI[ui: ratatui rendering]
    State -->|entries and cached metadata| UI
```

Открытый overlay получает клавиши раньше, чем разбираются действия основного экрана. Панели рисуются по данным, собранным при загрузке и обновлении; жизненным циклом терминала управляют RAII guards. Существующие публичные точки входа и пути совместимости `handlers` сохраняются. Unit-тесты лежат в отдельных файлах рядом с кодом, тесты публичного API и сценариев — в `tests/`.

Декларативные keymaps и разбор команд превращают ввод в типизированные значения `Action`, `EditorCommand`, `WslCommand` и `Command`. Их интерпретаторы меняют состояние и выполняют операции; запросы подтверждения и поиска в редакторе сохраняют приоритет ввода.

См. [схемы архитектуры](docs/knowledge-base/02-architecture/system-architecture.md), включая границы выполнения, кодировок и записи, [карту модулей](docs/knowledge-base/02-architecture/module-structure.md) и [стратегию тестирования](docs/knowledge-base/05-testing/testing-strategy.md) (на английском).

## Что ещё прочитать

- [Руководство по тестированию и TDD](TESTING_TDD_GUIDE.md) и [checklist для Rust](TESTING_CHECKLIST_RUST.md)
- [Правила репозитория](docs/best-practices.md): соглашения о тестах и команды для тестов с helpers
- [Практики Rust](docs/tutorials/rust-best-practices.md) с примерами из кода FFM
- Базовые измерения: [autocomplete](docs/autocomplete-benchmarks.md), [перерисовка редактора](docs/editor-performance.md); [отчёт mutation testing](docs/mutation-results.md)
- [Качество терминального интерфейса](docs/ui-quality.md)

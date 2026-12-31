<!-- Purpose: Навигация и карта практического курса по Rust на примере TokenUsagePanel в FFM. -->

# Rust в FFM: практический учебник

Этот курс учит идиоматичному Rust на реальных правилах FunnyFileManager. Вместо
разрозненных абстрактных сниппетов мы через все четыре главы собираем один
сквозной мини-модуль — **`TokenUsagePanel`** (панель расхода токенов AI-провайдера,
упрощённая модель реальной подсистемы FFM).

Все примеры кода в главах опираются только на стандартную библиотеку `std` и
проверяются командой `rustdoc --edition 2021 --test`.

## Маршрут курса: сквозной проект `TokenUsagePanel`

```mermaid
flowchart LR
    C1["1. Типы и инварианты"] --> C2["2. Владение и ошибки"]
    C2 --> C3["3. Эффекты и скорость"]
    C3 --> C4["4. Тесты и ворота FFM"]
```

Каждая глава устроена одинаково: **симптом проблемы**, **сравнение «было → стало»**,
**рабочий шаг проекта**, **связь с файлами и линтерами FFM** и **задание с проверкой**.

| Глава                                                                  | Шаг проекта `TokenUsagePanel`                                           | Главный навык                                                                 | Страховка компилятора и линтеров                                        |
| ---------------------------------------------------------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| [01. Типы, инварианты и видимость](01-types.md)                        | `Tokens`, `ProviderId`, `ApiKey`, `UsageState`                          | Моделировать домены типами без нелегальных состояний                          | Exhaustive `match`, `struct_excessive_bools`, `as_conversions`          |
| [02. Заимствование, ошибки и файлы](02-ownership-errors.md)            | `ConfigError`, `load_provider_timeout`, `upsert_key_preserving_unknown` | Разделять заимствования, типизировать ошибки и писать конфиг атомарно         | Borrow checker, `unwrap_used`, `expect_used`, `unused_result_ok`        |
| [03. Побочные эффекты и производительность](03-effects-performance.md) | `UsageController`, счётчик `generation`, лимиты пагинации               | Отделять чистое решение от I/O и отсекать устаревшие ответы                   | Границы модулей `tests/module_boundaries_test.rs`, `too_many_lines`     |
| [04. Тестирование и порядок в модулях](04-testing.md)                  | Виртуальный экран `ScreenBuffer`, тесты в temp-каталоге и самопроверка  | Писать детерминированные TDD/TUI-тесты без моков и держать код в рамках ворот | `mod_module_files`, лимит 200 строк/файл, `cargo test`, `./ffm.py lint` |

## Куда смотреть в кодовой базе FFM

| Слой                        | За что отвечает                                             | Примеры файлов в FFM                                                                                                                                                    |
| --------------------------- | ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Намерения и горячие клавиши | Преобразование клавиш в `Action` и диспетчеризация          | [action.rs](../../../src/action.rs), [dispatch.rs](../../../src/application/dispatch.rs)                                                                                |
| Чистое состояние и модели   | Панели, оверлеи, закладки, состояние расхода токенов        | [models.rs](../../../src/models.rs), [overlay.rs](../../../src/models/overlay.rs), [token_usage.rs](../../../src/models/token_usage.rs)                                 |
| Значения и валидация        | Общие доменные типы на границе ядра и UI                    | [session.rs](../../../src/values/session.rs), [bookmarks.rs](../../../src/models/bookmarks.rs)                                                                          |
| Побочные эффекты и конфиг   | HTTP/CLI/FS-операции, фоновые задачи, атомарная запись TOML | [token_usage.rs](../../../src/ops/token_usage.rs), [token_usage_jobs.rs](../../../src/application/token_usage_jobs.rs), [save.rs](../../../src/config/document/save.rs) |
| Рендеринг и границы crates  | Отрисовка `ratatui`, правила изоляции, `mcp/src/`           | [ui.rs](../../../src/ui.rs), [module_boundaries_test.rs](../../../tests/module_boundaries_test.rs), [file_line_limit_test.rs](../../../tests/file_line_limit_test.rs)   |

## Шпаргалка на один экран: симптом → глава → линтер

| Симптом в коде                                                   | Куда идти                                        | Что поймает в FFM                                                                     |
| ---------------------------------------------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------- |
| Несколько `bool` вроде `is_loading`, `has_error`, `is_ready`     | [Глава 1](01-types.md)                           | `struct_excessive_bools`, пропуск ветки в `match`                                     |
| Смешение чисел и строк или усечение через `as`                   | [Глава 1](01-types.md)                           | `as_conversions`, `cast_possible_truncation`                                          |
| Секрет может попасть в лог или паникует слайс `[i]`              | [Глава 1](01-types.md), [Глава 4](04-testing.md) | `use_debug`, `indexing_slicing`, кастомный `fmt::Debug`                               |
| Конфликт `&mut app` при вызове хелпера или лишние `.clone()`     | [Глава 2](02-ownership-errors.md)                | Borrow checker, `clone_on_ref_ptr`                                                    |
| Вызов `.unwrap()`, `.expect()` или проигнорированный `Result`    | [Глава 2](02-ownership-errors.md)                | `unwrap_used`, `expect_used`, `unused_result_ok`                                      |
| Поздний ответ воркера перезатирает открытую пользователем панель | [Глава 3](03-effects-performance.md)             | Поле `generation`, разделение pure state и `ops`                                      |
| Медленный обход дерева или случайный порядок ключей в `HashMap`  | [Глава 3](03-effects-performance.md)             | `iter_over_hash_type`, `cognitive_complexity`, `too_many_lines`                       |
| Файл вырос длиннее 200 строк или появился `mod.rs`               | [Глава 4](04-testing.md)                         | `mod_module_files`, [file_line_limit_test.rs](../../../tests/file_line_limit_test.rs) |

## Как проверять примеры из глав локально

Запускайте doctest по главам в корне репозитория:

```bash
rustdoc --edition 2021 --test docs/tutorials/rust/01-types.md
rustdoc --edition 2021 --test docs/tutorials/rust/02-ownership-errors.md
rustdoc --edition 2021 --test docs/tutorials/rust/03-effects-performance.md
rustdoc --edition 2021 --test docs/tutorials/rust/04-testing.md
```

Для полной проверки проекта перед коммитом:

```bash
./ffm.py lint
cargo test --features test-helpers
```

## Что почитать рядом

- [Полная архитектура и правила репозитория](../../../AGENTS_FULL.md)
- [Практические примеры Rust best practices (EN)](../rust-best-practices.md)
- [Справочник по лучшим практикам Rust в базе знаний](../../knowledge-base/03-rust-best-practices/tutorial.md)
- [Политика линтеров проекта](../../../scripts/lint_policy.py)
- [Индекс всех руководств FFM](../README.md)

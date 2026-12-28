<!-- Purpose: Глава 4 — детерминированные TDD/TUI-тесты без моков, изоляция FS и модульные правила FFM. -->

[← Глава 3](03-effects-performance.md) | [К оглавлению](README.md)

# Глава 4. Тестирование и порядок в модулях

## 1. Симптом

Даже работающий код теряет надёжность перед мержем из-за трёх ошибок:

1. **Тесты проверяют моки вместо реального результата.** Если тест подменяет
   файловую систему заглушкой, он не поймает оборвавшуюся запись, неверные права
   или забытый временный файл.
2. **Общие пути в `/tmp` вызывают гонки.** Два параллельных теста читают один и
   тот же путь — поодиночке зелёные, под `cargo test` случайно падают.
3. **Модули нарушают архитектуру и лимиты.** Появляется файл `mod.rs`, функция
   разрастается на 60 строк, файл превышает 200 строк или падают ворота
   `./ffm.py lint`.

## 2. Наглядно: Было → Стало

Рабочий цикл изменения в FFM замыкается обязательными воротами качества:

```mermaid
flowchart LR
    R["1. Red: падающий тест"] --> G["2. Green: минимальный код"]
    G --> F["3. Refactor: функции до 30 строк"]
    F --> L["4. Ворота: fmt, lint и coverage"]
```

Внутри TUI-теста терминал заменяет буфер экрана в памяти (в FFM это
`ratatui::backend::TestBackend`), поэтому мы буквально проверяем видимые
символы и рамки:

```text
+------------------------------------------+
| Token Usage [openai]                     |
| Prompt:     1200                         |
| Completion:  340                         |
| Total:      1540   Key: [REDACTED]       |
+------------------------------------------+
```

Какие граничные случаи нужно проверять на реальных временных каталогах и буфере:

| Граничный случай                       | ❌ Хрупкая проверка                   | ✅ Что проверяет тест                                   |
| -------------------------------------- | ------------------------------------- | ------------------------------------------------------- |
| Сбой при записи конфига                | Мок `save()` вернул `Ok(())`          | Старый файл цел, временный `.tmp` не остался            |
| Комментарии и чужие ключи              | Сериализация только своих 2 полей     | После обновления `# comment` и чужие ключи на месте     |
| Скрытые записи и спецсимволы           | Проверка только на `"abc.txt"`        | Имена с `.`, пробелами и `=` не теряются                |
| Ошибки прав и битый UTF-8              | `.unwrap()` в тесте вместо `Err`      | Возвращается типизированная ошибка без паники           |
| Симлинк-петли и глубина                | Пропуск проверки симлинков            | Обход проверяет `symlink_metadata` и не зацикливается   |
| Секретный `ApiKey` на экране и в логах | Проверка только положительного случая | Полный текст буфера и `Debug` не содержат исходный ключ |
| Уникальность тестовой среды            | Жёсткий путь `/tmp/test.toml`         | Уникальный каталог на каждый тест с удалением в `Drop`  |

## 3. Шаг проекта: E2E-проверка буфера экрана и сохранения конфига `TokenUsagePanel`

Ниже — законченный пример проверки двух границ на чистом `std`:

1. `ScreenBuffer` рендерит панель в фиксированную сетку и гарантирует, что
   замаскированный ключ никогда не попадёт на экран;
2. `TestSandbox` создаёт уникальный каталог в `std::env::temp_dir()`,
   атомарно обновляет файл конфигурации через временный файл-сосед и убирает за
   собой в `Drop`.

```rust
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SANDBOX_SEQ: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, PartialEq, Eq)]
pub struct ScreenBuffer {
    pub lines: Vec<String>,
}

pub fn render_panel_screen(
    provider: &str,
    prompt: u64,
    completion: u64,
    masked_key: &str,
) -> ScreenBuffer {
    let total = prompt.saturating_add(completion);
    ScreenBuffer {
        lines: vec![
            format!("Token Usage [{provider}]"),
            format!("Prompt: {prompt}"),
            format!("Completion: {completion}"),
            format!("Total: {total} | Key: {masked_key}"),
        ],
    }
}

pub struct TestSandbox {
    root: PathBuf,
}

impl TestSandbox {
    pub fn new(prefix: &str) -> Self {
        let seq = SANDBOX_SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let name = format!("{prefix}-{}-{seq}-{nanos}", std::process::id());
        let root = std::env::temp_dir().join(name);
        fs::create_dir_all(&root).expect("create isolated temp dir");
        Self { root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }
}

impl Drop for TestSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub fn atomic_write_config(target: &Path, content: &str) -> std::io::Result<()> {
    let parent = target.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing parent dir")
    })?;
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("config.toml");
    let tmp_path = parent.join(format!(".{file_name}.tmp"));

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&tmp_path, target)
}

fn main() {
    // 1. Проверка виртуального экрана без настоящего TTY.
    let secret = "sk-live-do-not-render";
    let screen = render_panel_screen("openai", 1_200, 340, "[REDACTED]");
    let joined = screen.lines.join("\n");
    assert_eq!(screen.lines[0], "Token Usage [openai]");
    assert!(joined.contains("Total: 1540"));
    assert!(!joined.contains(secret));

    // 2. Проверка записи на реальный диск в уникальном каталоге.
    let sandbox = TestSandbox::new("ffm-doc-chapter4");
    let cfg_path = sandbox.path().join("usage.toml");
    let tmp_path = sandbox.path().join(".usage.toml.tmp");

    atomic_write_config(&cfg_path, "# keep\nopenai.timeout_secs = 20\n")
        .expect("atomic write succeeds");

    let saved = fs::read_to_string(&cfg_path).expect("read written config");
    assert_eq!(saved, "# keep\nopenai.timeout_secs = 20\n");
    assert!(!tmp_path.exists());
}
```

## 4. Как это устроено в FFM и каких линтеров ждать

Перед тем как открывать PR, любой новый модуль в FFM обязан вписываться в
следующие правила из [AGENTS.md](../../../AGENTS.md) и [AGENTS_FULL.md](../../../AGENTS_FULL.md):

1. **Компоновка Rust 2018 (без `mod.rs`).** Подмодули кладутся в пару
   `usage.rs` и каталог `usage/`. Нарушение блокирует `clippy::mod_module_files`.
2. **Жёсткие лимиты размера.** Не более **200 строк на файл**
   ([tests/file_line_limit_test.rs](../../../tests/file_line_limit_test.rs)) и
   рекомендованный потолок **30 строк на функцию** (`clippy::too_many_lines`).
3. **Минимальная видимость.** `pub(crate)` по умолчанию; `pub` ставится только
   для публичного API библиотеки и интеграционных тестов в `tests/`.
4. **Чистые границы и `unsafe`.** Импорты между слоями проверяет
   [tests/module_boundaries_test.rs](../../../tests/module_boundaries_test.rs);
   в `mcp/` `unsafe` запрещён полностью, а в корневом крейте допустимые
   FFI-файлы перечислены в [tests/unsafe_boundary_test.rs](../../../tests/unsafe_boundary_test.rs).

Финальная последовательность команд перед коммитом:

```bash
cargo fmt --all
./ffm.py lint
cargo test
cargo test --features test-helpers
./ffm.py coverage
```

Команда `./ffm.py coverage` в CI проверяет **100% строчного покрытия** всего
production-кода на Rust и Python (через `cargo-llvm-cov` и `pytest`). Если вы
правили Python-скрипты или манифесты, также запускайте `python scripts/lint.py python`
и `python scripts/lint.py config`.

## 5. Практика с самопроверкой и финальный чек-лист

Напишите функцию `sanitize_diagnostic_line(raw: &str, secret: &str) -> String`,
которая безопасно очищает строку статуса или ошибки перед показом пользователю и
записью в отчёт:

1. Если `secret` не пустой — заменяет все вхождения `secret` в `raw` на
   `"[REDACTED]"`.
2. Если `secret` пустой — возвращает `raw.to_owned()` без изменений (чтобы
   пустая строка не вставляла маркер между каждым символом!).

Стартовый каркас:

```rust,no_run
#[allow(unused_variables)]
pub fn sanitize_diagnostic_line(raw: &str, secret: &str) -> String {
    todo!("замените непустой secret на [REDACTED]")
}

fn main() {}
```

<details>
<summary>Показать эталонное решение (проверяется через rustdoc)</summary>

```rust
pub fn sanitize_diagnostic_line(raw: &str, secret: &str) -> String {
    if secret.is_empty() {
        return raw.to_owned();
    }
    raw.replace(secret, "[REDACTED]")
}

fn main() {
    let raw = "auth failed for sk-live-999 using header sk-live-999";
    let clean = sanitize_diagnostic_line(raw, "sk-live-999");
    assert_eq!(clean, "auth failed for [REDACTED] using header [REDACTED]");
    assert!(!clean.contains("sk-live-999"));

    // Пустой секрет не должен портить строку.
    assert_eq!(sanitize_diagnostic_line("ok", ""), "ok");
}
```

</details>

### Чек-лист готовности `TokenUsagePanel` к PR в FFM

- [ ] Состояния панели заданы через `enum`, значения — через newtypes с приватным
  полем и `TryFrom`, а `ApiKey` редактирует свой `Debug`.
- [ ] Ошибки описаны явным `enum` и проброшены через `?`, без `.unwrap()` и
  `.expect()` в рабочем коде, с лимитом чтения `.take(...)`.
- [ ] Обновление конфига не стирает чужие ключи и комментарии и пишется атомарно.
- [ ] Контроллер отделяет чистый `dispatch` от I/O и отсекает устаревшие ответы
  счётчиком `generation`.
- [ ] Тесты используют уникальный временный каталог с очисткой в `Drop` и
  проверяют текстовый буфер экрана целиком.
- [ ] Все файлы укладываются в 200 строк без `mod.rs`, а `./ffm.py lint` и
  `cargo test` проходят без предупреждений.

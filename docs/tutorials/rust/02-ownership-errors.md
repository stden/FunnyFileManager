<!-- Purpose: Глава 2 — заимствование, типизированные ошибки и безопасное обновление конфигов в TokenUsagePanel. -->

[← Глава 1](01-types.md) | [К оглавлению](README.md) | [Глава 3 →](03-effects-performance.md)

# Глава 2. Заимствование, ошибки и работа с файлами

## 1. Симптом

После того как типы данных готовы, код обычно спотыкается о три бытовые ошибки:

1. **Конфликт `&mut self` с собственным полем.** Метод берёт `&mut self`, хотя
   нужно только прочитать одно поле структуры и изменить другое: компилятор
   отказывает из-за одновременного `&` и `&mut` на всю структуру.
2. **Лишние `.clone()` и паники на `.unwrap()`.** Новичок передаёт `String`
   по значению ради простоты, глушит borrow checker клонированием или ставит
   `.unwrap()` на чтении конфига и ловит панику на битой строке.
3. **Потеря настроек и битый файл при записи.** Вызов `fs::write(path, new_text)`
   поверх живого конфига при сбое питания оставляет пустой файл, а пересборка
   текста из структуры стирает комментарии пользователя и незнакомые ключи.

## 2. Наглядно: Было → Стало

Первое правило — не просить владение там, где достаточно заимствования:

| Задача функции                    | ❌ Тяжёлый параметр                 | ✅ Лёгкий параметр               | Зачем так                                             |
| --------------------------------- | ----------------------------------- | -------------------------------- | ----------------------------------------------------- |
| Проверить имя провайдера          | `name: String`                      | `name: &str`                     | Подходит и `String`, и литерал без аллокации          |
| Прочитать путь к конфигу          | `path: PathBuf`                     | `path: &Path`                    | Вызывающий код не отдаёт путь и не клонирует его      |
| Посчитать сумму элементов         | `items: Vec<u64>`                   | `items: &[u64]`                  | Работает со срезом, массивом и `Vec` одинаково        |
| Изменить только статус панели     | `panel: &mut Panel`                 | `status: &mut String, cfg: &Cfg` | Раздельные поля не конфликтуют при заимствовании      |
| Сохранить строку внутри структуры | `name: &str` + ручной `.to_owned()` | `name: String`                   | Сразу видно в сигнатуре, что функция заберёт владение |

Второе правило — безопасный цикл обновления файла конфигурации:

```mermaid
flowchart LR
    R["1. Прочитать с лимитом или Missing"] --> U["2. Обновить ключ, не трогая чужие строки"]
    U --> T["3. Записать временный файл рядом и sync"]
    T --> N["4. Атомарно переименовать в целевой путь"]
```

| Ситуация                                  | ❌ Было                                                 | ✅ Стало                                      | Эффект                                              |
| ----------------------------------------- | ------------------------------------------------------- | --------------------------------------------- | --------------------------------------------------- |
| Метод редактирует одно поле, читая другое | `self.refresh()` на `&mut self` с ссылкой на `self.cfg` | `apply_refresh(&self.cfg, &mut self.message)` | Компилятор видит раздельные области памяти          |
| Чтение файла без потолка                  | `fs::read_to_string(path)`                              | Чтение через `.take(MAX_BYTES + 1)`           | Защита от OOM на внезапно огромном файле            |
| Сбойная ошибка при парсинге               | `Result<u64, String>` и `.unwrap()`                     | `enum ConfigError` + `?`                      | Ясные ветки обработки без паник                     |
| Отсутствие необязательного ключа          | `Err("missing")` на штатный случай                      | `Result<Option<u64>, ConfigError>`            | `Ok(None)` означает отсутствие, `Err` — поломку     |
| Запись настроек                           | `fs::write(path, generated_from_struct)`                | Построчное обновление + temp file + rename    | Комментарии и неизвестные поля целы, файл не рвётся |

## 3. Шаг проекта: чтение и точечное обновление конфига `TokenUsagePanel`

Добавим к `TokenUsagePanel` работу с конфигурацией:

- раздельное заимствование полей (`&panel.default_provider` и `&mut panel.banner`);
- ограничение объёма чтения через `std::io::Read::take` (включая защиту от превышения лимита);
- типизированный `ConfigError` и `Result<Option<u64>, ConfigError>`;
- точечное обновление строки вида `provider.timeout_secs = ...`, сохраняющее
  комментарии и неизвестные настройки.

```rust
use std::error::Error;
use std::fmt;
use std::io::{self, Read};

const MAX_CONFIG_BYTES: usize = 64 * 1024;

#[derive(Debug)]
pub enum ConfigError {
    EmptyInput,
    TooLarge { max_bytes: usize },
    InvalidTimeout { key: String, raw: String },
    Io(io::Error),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str("пустое имя провайдера"),
            Self::TooLarge { max_bytes } => {
                write!(f, "конфиг превышает лимит {max_bytes} байт")
            }
            Self::InvalidTimeout { key, raw } => {
                write!(f, "некорректный таймаут для {key}: {raw}")
            }
            Self::Io(err) => write!(f, "ошибка ввода-вывода: {err}"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::EmptyInput | Self::TooLarge { .. } | Self::InvalidTimeout { .. } => None,
        }
    }
}

impl From<io::Error> for ConfigError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

pub struct PanelShell {
    pub default_provider: String,
    pub banner: String,
}

fn format_banner(provider: &str, banner: &mut String, timeout: Option<u64>) {
    banner.clear();
    match timeout {
        Some(secs) => banner.push_str(&format!("{provider}: таймаут {secs}с")),
        None => banner.push_str(&format!("{provider}: таймаут по умолчанию")),
    }
}

impl PanelShell {
    pub fn apply_timeout(&mut self, timeout: Option<u64>) {
        // Раздельное заимствование полей избавляет от клонирования default_provider.
        format_banner(&self.default_provider, &mut self.banner, timeout);
    }
}

pub fn read_bounded<R: Read>(reader: R, max_bytes: usize) -> Result<String, ConfigError> {
    let mut bytes = Vec::new();
    let limit = u64::try_from(max_bytes).unwrap_or(u64::MAX).saturating_add(1);
    reader.take(limit).read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(ConfigError::TooLarge { max_bytes });
    }
    String::from_utf8(bytes)
        .map_err(|err| ConfigError::Io(io::Error::new(io::ErrorKind::InvalidData, err)))
}

pub fn load_provider_timeout(doc: &str, provider: &str) -> Result<Option<u64>, ConfigError> {
    let provider = provider.trim();
    if provider.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let expected_key = format!("{provider}.timeout_secs");

    for line in doc.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, raw_value)) = trimmed.split_once('=') else {
            continue;
        };
        if key.trim() == expected_key {
            let value = raw_value.trim();
            let parsed = value.parse::<u64>().map_err(|_| ConfigError::InvalidTimeout {
                key: expected_key.clone(),
                raw: value.to_owned(),
            })?;
            return Ok(Some(parsed));
        }
    }
    Ok(None)
}

pub fn upsert_key_preserving_unknown(doc: &str, key: &str, value: &str) -> String {
    let mut lines = Vec::new();
    let mut replaced = false;

    for line in doc.lines() {
        let trimmed = line.trim();
        let is_target = !trimmed.starts_with('#')
            && trimmed.split_once('=').is_some_and(|(k, _)| k.trim() == key);
        if is_target {
            lines.push(format!("{key} = {value}"));
            replaced = true;
        } else {
            lines.push(line.to_owned());
        }
    }

    if !replaced {
        lines.push(format!("{key} = {value}"));
    }

    let mut out = lines.join("\n");
    if doc.ends_with('\n') || !out.is_empty() {
        out.push('\n');
    }
    out
}

fn main() {
    let sample_cfg = concat!(
        "# пользовательский комментарий\n",
        "theme = nord\n",
        "openai.timeout_secs = 15\n",
    );
    let bounded = read_bounded(sample_cfg.as_bytes(), MAX_CONFIG_BYTES).expect("fits");
    let timeout = load_provider_timeout(&bounded, "openai").expect("valid");
    assert_eq!(timeout, Some(15));

    let missing = load_provider_timeout(&bounded, "anthropic").expect("missing is Ok(None)");
    assert_eq!(missing, None);

    let bad_cfg = "openai.timeout_secs = soon\n";
    let err = load_provider_timeout(bad_cfg, "openai").unwrap_err();
    assert!(matches!(err, ConfigError::InvalidTimeout { .. }));

    let too_big = read_bounded(b"123456".as_slice(), 4);
    assert!(matches!(too_big, Err(ConfigError::TooLarge { max_bytes: 4 })));

    let updated = upsert_key_preserving_unknown(sample_cfg, "openai.timeout_secs", "30");
    assert!(updated.contains("# пользовательский комментарий"));
    assert!(updated.contains("theme = nord"));
    assert!(updated.contains("openai.timeout_secs = 30"));

    let mut panel = PanelShell {
        default_provider: String::from("openai"),
        banner: String::new(),
    };
    panel.apply_timeout(timeout);
    assert_eq!(panel.banner, "openai: таймаут 15с");
}
```

Внутри самого FFM вручную писать `impl Display` и `impl From<io::Error>` не
приходится — эту рутину берёт на себя крейт `thiserror`:

```rust,ignore
#[derive(Debug, thiserror::Error)]
pub(crate) enum ConfigError {
    #[error("конфиг превышает лимит {max_bytes} байт")]
    TooLarge { max_bytes: usize },
    #[error("ошибка ввода-вывода")]
    Io(#[from] std::io::Error),
}
```

## 4. Как это устроено в FFM и каких линтеров ждать

- **Безопасное сохранение конфига:** [src/config/document/save.rs](../../../src/config/document/save.rs)
  читает файл с жёстким лимитом размера, сохраняет неизвестные ключи и
  комментарии, записывает временный файл в тот же каталог, вызывает `sync_all`
  и переименовывает его в целевой путь.
- **Запросы и ошибки расхода токенов:** [src/ops/token_usage.rs](../../../src/ops/token_usage.rs)
  ограничивает размер ответа и пробрасывает типизированные ошибки вверх через `?`.
- **Обработка команд приложения:** [src/application/dispatch.rs](../../../src/application/dispatch.rs)
  разделяет заимствования полей состояния при диспетчеризации действий.
- **Свод правил по ошибкам и I/O:** [AGENTS_FULL.md](../../../AGENTS_FULL.md).

Линтеры и проверки проекта, страхующие эту главу:

- `clippy::unwrap_used` и `clippy::expect_used` — запрещают `.unwrap()` и
  `.expect()` вне модулей с тестами;
- `clippy::panic` — не даёт ронять приложение паникой в рабочем коде;
- `clippy::unused_result_ok` и `let_underscore_must_use` — ловят проглоченные `Result`;
- `clippy::clone_on_ref_ptr` — напоминает не делать лишних клонирований, а передавать ссылки.

## 5. Практика с самопроверкой

Напишите функцию `update_timeout_document`, которая принимает `doc: &str`,
`provider: &str` и `timeout_secs: u64`:

1. Обрезает пробелы вокруг `provider`. Если имя пустое — возвращает
   `Err(ConfigError::EmptyInput)`.
2. Если `timeout_secs == 0`, возвращает `Err(ConfigError::InvalidTimeout)` с
   ключом `"<provider>.timeout_secs"` и значением `"0"`.
3. Обновляет `"<provider>.timeout_secs"` через `upsert_key_preserving_unknown` и
   возвращает `Ok(updated)`.

Стартовый каркас:

```rust,no_run
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyInput,
    InvalidTimeout { key: String, raw: String },
}

pub fn upsert_key_preserving_unknown(doc: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in doc.lines() {
        let trimmed = line.trim();
        let is_target = !trimmed.starts_with('#')
            && trimmed.split_once('=').is_some_and(|(k, _)| k.trim() == key);
        if is_target {
            lines.push(format!("{key} = {value}"));
            replaced = true;
        } else {
            lines.push(line.to_owned());
        }
    }
    if !replaced {
        lines.push(format!("{key} = {value}"));
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[allow(unused_variables)]
pub fn update_timeout_document(
    doc: &str,
    provider: &str,
    timeout_secs: u64,
) -> Result<String, ConfigError> {
    todo!("проверьте provider, timeout_secs > 0 и обновите документ")
}

fn main() {}
```

<details>
<summary>Показать эталонное решение (проверяется через rustdoc)</summary>

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyInput,
    InvalidTimeout { key: String, raw: String },
}

pub fn upsert_key_preserving_unknown(doc: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in doc.lines() {
        let trimmed = line.trim();
        let is_target = !trimmed.starts_with('#')
            && trimmed.split_once('=').is_some_and(|(k, _)| k.trim() == key);
        if is_target {
            lines.push(format!("{key} = {value}"));
            replaced = true;
        } else {
            lines.push(line.to_owned());
        }
    }
    if !replaced {
        lines.push(format!("{key} = {value}"));
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

pub fn update_timeout_document(
    doc: &str,
    provider: &str,
    timeout_secs: u64,
) -> Result<String, ConfigError> {
    let provider = provider.trim();
    if provider.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let key = format!("{provider}.timeout_secs");
    if timeout_secs == 0 {
        return Err(ConfigError::InvalidTimeout {
            key,
            raw: String::from("0"),
        });
    }
    Ok(upsert_key_preserving_unknown(doc, &key, &timeout_secs.to_string()))
}

fn main() {
    assert_eq!(
        update_timeout_document("", " ", 10),
        Err(ConfigError::EmptyInput)
    );
    assert_eq!(
        update_timeout_document("", "openai", 0),
        Err(ConfigError::InvalidTimeout {
            key: String::from("openai.timeout_secs"),
            raw: String::from("0"),
        })
    );

    let initial = "# header\nmodel = gpt\nopenai.timeout_secs = 5\n";
    let updated = update_timeout_document(initial, " openai ", 25).expect("valid");
    assert_eq!(updated, "# header\nmodel = gpt\nopenai.timeout_secs = 25\n");
}
```

</details>

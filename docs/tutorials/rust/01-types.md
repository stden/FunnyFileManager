<!-- Purpose: Глава 1 — моделирование состояний, newtypes, секреты и видимость в TokenUsagePanel. -->

[← К оглавлению](README.md) | [Глава 2 →](02-ownership-errors.md)

# Глава 1. Типы, инварианты и видимость

## 1. Симптом

Типичная первая версия панели статистики в терминале выглядит примерно так:

```rust,ignore
struct TokenUsagePanel {
    is_loading: bool,
    error_message: Option<String>,
    prompt_tokens: Option<u64>,
    provider: String,
    api_key: String,
}
```

У этой структуры сразу четыре скрытых дефекта:

1. **Невозможные комбинации.** Три булевых/опциональных поля допускают состояние,
   где панель одновременно «загружается», «упала с ошибкой» и «показывает ответ».
   Каждому обработчику приходится гадать, какое поле главнее.
2. **Примитивная одержимость.** `provider: String` спокойно хранит пустую строку,
   а `u64` для токенов легко сложить с `u64` для таймаута в секундах.
3. **Тихая потеря при приведении `as`.** Перевод `usize as u16` отбрасывает старшие
   биты без ошибки, а переполнение `+` в release-сборке тихо заворачивается.
4. **Автоматический `#[derive(Debug)]` печатает секрет.** Любой `{:?}` при отладке
   выльет `api_key` в лог или терминал.

## 2. Наглядно: Было → Стало

Вместо набора флагов панель `TokenUsagePanel` имеет ровно четыре взаимоисключающих
состояния:

```mermaid
stateDiagram-v2
    [*] --> Hidden
    Hidden --> Loading: RequestStarted
    Loading --> Ready: UsageLoaded
    Loading --> Failed: RequestFailed
    Ready --> Loading: RefreshRequested
    Failed --> Loading: RefreshRequested
    Loading --> Hidden: Dismissed
    Ready --> Hidden: Dismissed
    Failed --> Hidden: Dismissed
```

| Проблема               | ❌ Было                                                            | ✅ Стало                                                             | Что выигрываем                                        |
| ---------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------- | ----------------------------------------------------- |
| Состояния панели       | `is_loading: bool`, `error: Option<String>`, `data: Option<Usage>` | `enum UsageState` с ветками `Hidden`, `Loading`, `Ready`, `Failed`   | Невозможные комбинации не компилируются               |
| Независимые настройки  | Один `enum` на все сочетания сортировки и фильтра                  | Отдельные поля `sort` и `filter` в структуре                         | Нет комбинаторного взрыва вариантов                   |
| Числа разного смысла   | Обычный `u64` для токенов, секунд и байт                           | Newtype `Tokens(u64)` с `checked_add`                                | Нельзя перепутать единицы и тихо переполнить счётчик  |
| Строки и секреты       | Публичные `String` + `#[derive(Debug)]`                            | Приватное поле + `TryFrom<&str>`, ручной `fmt::Debug` с `[REDACTED]` | Невалидный идентификатор не создать, секрет не утечёт |
| Сужение типов          | `len as u16`                                                       | `u16::try_from(len)`                                                 | Переполнение обрабатывается явно как `Result`         |
| Отсутствие против сбоя | `Option` или `Result` наугад                                       | `Option<T>` — штатно нет; `Result<T, E>` — операция сломалась        | Вызывающий код видит разницу в типе возврата          |

## 3. Шаг проекта: доменная модель `TokenUsagePanel`

Соберём модуль `domain` для `TokenUsagePanel`. Обратите внимание на две границы:

- `ProviderId` и `ApiKey` прячут внутреннюю строку в приватном поле. Создать
  их в обход проверки `TryFrom` извне модуля не получится.
- `ApiKey` намеренно **не реализует `Display`**, а его `fmt::Debug` всегда печатает
  `ApiKey([REDACTED])`.

```rust
mod domain {
    use std::fmt;

    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
    pub struct Tokens(u64);

    impl Tokens {
        pub const fn new(raw: u64) -> Self {
            Self(raw)
        }

        pub const fn get(self) -> u64 {
            self.0
        }

        pub fn checked_add(self, rhs: Self) -> Option<Self> {
            self.0.checked_add(rhs.0).map(Self)
        }

        pub fn checked_sub(self, rhs: Self) -> Option<Self> {
            self.0.checked_sub(rhs.0).map(Self)
        }
    }

    #[derive(Clone, PartialEq, Eq, Debug)]
    pub struct ProviderId(String);

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum DomainError {
        EmptyValue,
        TooLong,
    }

    impl TryFrom<&str> for ProviderId {
        type Error = DomainError;

        fn try_from(raw: &str) -> Result<Self, Self::Error> {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(DomainError::EmptyValue);
            }
            if trimmed.len() > 32 {
                return Err(DomainError::TooLong);
            }
            Ok(Self(trimmed.to_owned()))
        }
    }

    impl ProviderId {
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    #[derive(Clone, PartialEq, Eq)]
    pub struct ApiKey(String);

    impl TryFrom<&str> for ApiKey {
        type Error = DomainError;

        fn try_from(raw: &str) -> Result<Self, Self::Error> {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(DomainError::EmptyValue);
            }
            Ok(Self(trimmed.to_owned()))
        }
    }

    impl fmt::Debug for ApiKey {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("ApiKey([REDACTED])")
        }
    }

    #[derive(Clone, PartialEq, Eq, Debug)]
    pub struct UsageSummary {
        pub provider: ProviderId,
        pub prompt: Tokens,
        pub completion: Tokens,
    }

    impl UsageSummary {
        pub fn total(&self) -> Option<Tokens> {
            self.prompt.checked_add(self.completion)
        }
    }

    #[derive(Clone, PartialEq, Eq, Debug)]
    pub enum UsageState {
        Hidden,
        Loading(ProviderId),
        Ready(UsageSummary),
        Failed {
            provider: ProviderId,
            message: String,
        },
    }

    impl UsageState {
        pub fn status_line(&self) -> String {
            match self {
                Self::Hidden => String::from("Панель скрыта"),
                Self::Loading(provider) => {
                    format!("Загрузка: {}", provider.as_str())
                }
                Self::Ready(summary) => match summary.total() {
                    Some(total) => format!(
                        "{}: {} токенов",
                        summary.provider.as_str(),
                        total.get()
                    ),
                    None => format!(
                        "{}: переполнение счётчика",
                        summary.provider.as_str()
                    ),
                },
                Self::Failed { provider, message } => {
                    format!("{}: ошибка ({message})", provider.as_str())
                }
            }
        }
    }
}

use domain::{ApiKey, DomainError, ProviderId, Tokens, UsageState, UsageSummary};

fn main() {
    assert_eq!(ProviderId::try_from("   "), Err(DomainError::EmptyValue));
    let provider = ProviderId::try_from("openai").expect("valid provider");
    let key = ApiKey::try_from("sk-live-secret-123").expect("non-empty key");

    let debug_line = format!("{key:?}");
    assert_eq!(debug_line, "ApiKey([REDACTED])");
    assert!(!debug_line.contains("sk-live"));

    let loading = UsageState::Loading(provider.clone());
    assert_eq!(loading.status_line(), "Загрузка: openai");

    let ready = UsageState::Ready(UsageSummary {
        provider,
        prompt: Tokens::new(120),
        completion: Tokens::new(45),
    });
    assert_eq!(ready.status_line(), "openai: 165 токенов");

    let overflow = Tokens::new(u64::MAX).checked_add(Tokens::new(1));
    assert_eq!(overflow, None);
}
```

Благодаря приватному полю `ProviderId(String)` компилятор запрещает обойти
проверку за пределами модуля `domain`:

```rust,compile_fail
mod domain {
    pub struct ProviderId(String);
}

fn main() {
    let _broken = domain::ProviderId(String::new());
}
```

Два важных нюанса дизайна:

- **Не скрещивайте независимые оси в один `enum`.** Если у окна статистики
  независимо выбираются сортировка и фильтр по дате, держите два отдельных
  поля `sort: SortOrder` и `window: TimeWindow`, а не `enum SortAndWindow` с
  квадратом комбинаций.
- **Валидация при десериализации.** В рабочем коде поверх `TryFrom<&str>`
  удобно подключить `#[serde(try_from = "String")]`, чтобы битые конфиги
  отсекались сразу на границе чтения:

```rust,ignore
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct ProviderId(String);
```

## 4. Как это устроено в FFM и каких линтеров ждать

- **Оверлеи и диалоги:** [src/models/overlay.rs](../../../src/models/overlay.rs)
  моделирует все активные окна единым `enum Overlay`, чтобы два диалога не могли
  открыться одновременно.
- **Состояние расхода токенов:** [src/models/token_usage.rs](../../../src/models/token_usage.rs)
  держит типизированные значения провайдеров и счётчики токенов.
- **Идентификаторы и значения:** [src/models/bookmarks.rs](../../../src/models/bookmarks.rs)
  и [src/values/session.rs](../../../src/values/session.rs) используют newtypes
  и проверяемые преобразования.
- **Состояния удалённых данных:** [src/remote/metadata.rs](../../../src/remote/metadata.rs)
  явно разделяет ожидание, успех и сбой без флагов `is_loading`.

Линтеры из [scripts/lint_policy.py](../../../scripts/lint_policy.py), которые
страхуют правила этой главы:

- `clippy::struct_excessive_bools` — ругается на 3+ `bool` в одной структуре;
- `clippy::as_conversions` и `clippy::cast_possible_truncation` — не дают
  незаметно обрезать числа через `as`;
- `clippy::indexing_slicing` — запрещает `slice[i]`, требуя безопасного `.get(...)`;
- `clippy::use_debug` — отлавливает случайную печать `{:?}` в продакшен-коде.

## 5. Практика с самопроверкой

Добавьте в доменную модель новый тип `QuotaLimit(u64)` и метод
`UsageState::remaining_quota(&self, limit: QuotaLimit) -> Option<Tokens>`.

Требования:

1. Если состояние не `UsageState::Ready`, вернуть `None`.
2. Вычислить общую сумму токенов через `checked_add`.
3. Вычесть сумму из `limit` через `checked_sub`: при превышении квоты
   метод должен вернуть `None`, а не запаниковать и не уйти в переполнение.

Стартовый каркас (проверьте компиляцию через `rustdoc --edition 2021 --test`):

```rust,no_run
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tokens(u64);

impl Tokens {
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.0.checked_add(rhs.0).map(Self)
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.0.checked_sub(rhs.0).map(Self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuotaLimit(u64);

impl QuotaLimit {
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }
}

pub enum UsageState {
    Hidden,
    Ready { prompt: Tokens, completion: Tokens },
}

impl UsageState {
    #[allow(unused_variables)]
    pub fn remaining_quota(&self, limit: QuotaLimit) -> Option<Tokens> {
        todo!("верните оставшуюся квоту только для Ready и без переполнения")
    }
}

fn main() {}
```

<details>
<summary>Показать эталонное решение (проверяется через rustdoc)</summary>

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tokens(u64);

impl Tokens {
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        self.0.checked_add(rhs.0).map(Self)
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.0.checked_sub(rhs.0).map(Self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct QuotaLimit(u64);

impl QuotaLimit {
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn as_tokens(self) -> Tokens {
        Tokens::new(self.0)
    }
}

pub enum UsageState {
    Hidden,
    Ready { prompt: Tokens, completion: Tokens },
}

impl UsageState {
    pub fn remaining_quota(&self, limit: QuotaLimit) -> Option<Tokens> {
        let Self::Ready { prompt, completion } = *self else {
            return None;
        };
        let spent = prompt.checked_add(completion)?;
        limit.as_tokens().checked_sub(spent)
    }
}

fn main() {
    let limit = QuotaLimit::new(1_000);
    assert_eq!(UsageState::Hidden.remaining_quota(limit), None);

    let within = UsageState::Ready {
        prompt: Tokens::new(600),
        completion: Tokens::new(150),
    };
    assert_eq!(within.remaining_quota(limit), Some(Tokens::new(250)));

    let exceeded = UsageState::Ready {
        prompt: Tokens::new(900),
        completion: Tokens::new(200),
    };
    assert_eq!(exceeded.remaining_quota(limit), None);
}
```

</details>

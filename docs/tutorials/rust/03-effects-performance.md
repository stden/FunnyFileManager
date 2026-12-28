<!-- Purpose: Глава 3 — разделение логики и I/O, счётчик generation и алгоритмы в TokenUsagePanel. -->

[← Глава 2](02-ownership-errors.md) | [К оглавлению](README.md) | [Глава 4 →](04-testing.md)

# Глава 3. Побочные эффекты и производительность

## 1. Симптом

Даже идеально типизированный код ломается в продакшене из-за трёх архитектурных
проблем:

1. **Гонка позднего ответа (stale worker response).** Пользователь открыл
   статистику `openai`, тут же переключился на `anthropic`, но медленный HTTP-ответ
   от `openai` пришёл позже и перезаписал экран чужими цифрами.
2. **Ядро знает слишком много о внешнем мире.** Чистая логика панели напрямую
   дёргает сеть, файловую систему или терминал. Такой код невозможно прогнать
   быстрым юнит-тестом без имитации сокетов и диска.
3. **Тормоза и бесконечные циклы на больших данных.** Перебор всех 50 000 записей
   при каждой перерисовке кадра, рекурсивный обход симлинков с петлёй или
   бесконечная пагинация, если сервер вернул повторяющийся `next_cursor`.

## 2. Наглядно: Было → Стало

Отсекать запоздалые фоновые ответы в FFM помогает монотонно растущий счётчик
поколения `generation`:

```mermaid
sequenceDiagram
    participant UI as UI и UsageController
    participant W as Фоновый воркер
    UI->>UI: Выбор openai, gen = 1
    UI->>W: Эффект StartFetch для openai с gen = 1
    UI->>UI: Смена на anthropic, gen = 2
    UI->>W: Эффект StartFetch для anthropic с gen = 2
    W-->>UI: Ответ openai с gen = 1
    Note over UI: gen 1 != 2, ответ отброшен
    W-->>UI: Ответ anthropic с gen = 2
    Note over UI: gen 2 == 2, экран обновлён
```

Выбор структуры данных и границы обхода определяет скорость терминального UI:

| Задача                     | ❌ Узкое место                             | ✅ Правильный выбор                                                   | Почему быстрее и безопаснее                          |
| -------------------------- | ------------------------------------------ | --------------------------------------------------------------------- | ---------------------------------------------------- |
| Чистая логика против I/O   | `panel.refresh()` сам шлёт HTTP и рисует   | `dispatch()` меняет состояние и возвращает `Vec<Effect>`              | Ядро детерминировано, эффекты проверяются отдельно   |
| Поиск и порядок ключей     | `HashMap` с прямым обходом в отчёте        | `HashSet` для `O(1)` проверки, `BTreeMap` для отсортированного вывода | Порядок ключей предсказуем и не зависит от seed хеша |
| Поиск по префиксу в списке | Полный скан `.iter().filter(...)` (`O(n)`) | `partition_point` по отсортированному списку (`O(log n)`)             | Нет задержек при наборе быстрого фильтра             |
| Рендер длинного списка     | Обход всех `N` строк в цикле `draw()`      | Срез видимого окна `[offset..offset + height]` (`O(H)`)               | Скорость кадра зависит только от высоты терминала    |
| Обход дерева файлов        | Рекурсивная функция + `metadata()`         | Явный стек `Vec<PathBuf>` и `symlink_metadata()`                      | Нет переполнения стека и захода в петли симлинков    |
| Суммы, метрики панели      | Пересчёт `O(n)` на каждый кадр             | Пересчёт только при мутации данных                                    | Считывание при отрисовке всегда за `O(1)`            |
| Постраничный опрос API     | `loop` пока есть `cursor`                  | Лимит `MAX_PAGES` + `HashSet` увиденных курсоров                      | Сломанный API не повесит воркер навсегда             |

## 3. Шаг проекта: контроллер `UsageController` и ограниченная пагинация

Соберём диспетчер `TokenUsagePanel`:

- `dispatch(&mut self, action)` не делает сетевых вызовов, а возвращает список
  намерений `Vec<Effect>`;
- каждый новый запрос или закрытие панели сдвигает `generation` (`wrapping_add(1)`),
  отменяя все более старые ответы в полёте;
- `collect_pages` ограничивает число страниц константой `MAX_PAGES` и ловит
  повторяющийся курсор через `HashSet`.

```rust
use std::collections::HashSet;

const MAX_PAGES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    SelectProvider(&'static str),
    Refresh,
    Dismiss,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    StartFetch { generation: u64, provider: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PanelView {
    Hidden,
    Loading { provider: String },
    Ready { provider: String, total_tokens: u64 },
}

#[derive(Debug)]
pub struct UsageController {
    generation: u64,
    active_provider: Option<String>,
    pub view: PanelView,
}

impl UsageController {
    pub fn new() -> Self {
        Self {
            generation: 0,
            active_provider: None,
            view: PanelView::Hidden,
        }
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn dispatch(&mut self, action: Action) -> Vec<Effect> {
        match action {
            Action::SelectProvider(name) => {
                self.active_provider = Some(String::from(name));
                self.start_fetch(name)
            }
            Action::Refresh => {
                let Some(provider) = self.active_provider.clone() else {
                    return Vec::new();
                };
                self.start_fetch(&provider)
            }
            Action::Dismiss => {
                self.generation = self.generation.wrapping_add(1);
                self.active_provider = None;
                self.view = PanelView::Hidden;
                Vec::new()
            }
        }
    }

    fn start_fetch(&mut self, provider: &str) -> Vec<Effect> {
        self.generation = self.generation.wrapping_add(1);
        self.view = PanelView::Loading {
            provider: String::from(provider),
        };
        vec![Effect::StartFetch {
            generation: self.generation,
            provider: String::from(provider),
        }]
    }

    pub fn apply_fetch_result(&mut self, generation: u64, total_tokens: u64) -> bool {
        if generation != self.generation {
            return false;
        }
        let Some(provider) = self.active_provider.clone() else {
            return false;
        };
        self.view = PanelView::Ready {
            provider,
            total_tokens,
        };
        true
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PageError {
    DuplicateCursor(String),
    PageLimitExceeded { max_pages: usize },
}

pub struct Page {
    pub tokens: u64,
    pub next_cursor: Option<String>,
}

pub fn collect_pages<F>(mut fetch: F) -> Result<u64, PageError>
where
    F: FnMut(Option<&str>) -> Page,
{
    let mut total: u64 = 0;
    let mut cursor: Option<String> = None;
    let mut seen_cursors: HashSet<String> = HashSet::new();

    for _page_index in 0..MAX_PAGES {
        let page = fetch(cursor.as_deref());
        total = total.saturating_add(page.tokens);

        let Some(next) = page.next_cursor else {
            return Ok(total);
        };
        if !seen_cursors.insert(next.clone()) {
            return Err(PageError::DuplicateCursor(next));
        }
        cursor = Some(next);
    }

    Err(PageError::PageLimitExceeded {
        max_pages: MAX_PAGES,
    })
}

fn main() {
    let mut ctrl = UsageController::new();
    let eff1 = ctrl.dispatch(Action::SelectProvider("openai"));
    assert_eq!(
        eff1,
        vec![Effect::StartFetch {
            generation: 1,
            provider: String::from("openai"),
        }]
    );

    let eff2 = ctrl.dispatch(Action::SelectProvider("anthropic"));
    assert_eq!(eff2[0], Effect::StartFetch {
        generation: 2,
        provider: String::from("anthropic"),
    });

    // Поздний ответ первого запроса (generation = 1) отвергается.
    assert!(!ctrl.apply_fetch_result(1, 500));
    assert_eq!(
        ctrl.view,
        PanelView::Loading {
            provider: String::from("anthropic"),
        }
    );

    // Актуальный ответ (generation = 2) применяется.
    assert!(ctrl.apply_fetch_result(2, 1_250));
    assert_eq!(
        ctrl.view,
        PanelView::Ready {
            provider: String::from("anthropic"),
            total_tokens: 1_250,
        }
    );

    // Повторяющийся курсор не зацикливает пагинацию.
    let loop_err = collect_pages(|_cursor| Page {
        tokens: 10,
        next_cursor: Some(String::from("same-token")),
    });
    assert_eq!(loop_err, Err(PageError::DuplicateCursor(String::from("same-token"))));
}
```

## 4. Как это устроено в FFM и каких линтеров ждать

- **Координация фоновых задач через `generation`:**
  [src/application/token_usage_jobs.rs](../../../src/application/token_usage_jobs.rs)
  и [src/application/remote_jobs.rs](../../../src/application/remote_jobs.rs)
  проверяют поколение запроса при возврате результата из потока-воркера.
- **Слой побочных эффектов (`ops`):**
  [src/ops/token_usage.rs](../../../src/ops/token_usage.rs) и
  [src/ops/remote.rs](../../../src/ops/remote.rs) выполняют bounded I/O отдельно
  от моделей состояния.
- **Диспетчер намерений:** [src/action.rs](../../../src/action.rs) и
  [src/application/dispatch.rs](../../../src/application/dispatch.rs) переводят
  события интерфейса в обновлённое состояние и эффекты.
- **Проверка границ модулей:** [tests/module_boundaries_test.rs](../../../tests/module_boundaries_test.rs)
  контролирует допустимые направления импортов между слоями, чтобы чистое ядро
  не тянуло зависимости от UI или терминального бэкенда.

Линтеры из [scripts/lint_policy.py](../../../scripts/lint_policy.py), защищающие эту
главу:

- `clippy::iter_over_hash_type` — ловит недетерминированный обход `HashMap`/`HashSet`;
- `clippy::cognitive_complexity` и `clippy::too_many_lines` — не дают диспетчерам
  разрастаться выше 30 строк на функцию;
- `clippy::infinite_loop` и [tests/module_boundaries_test.rs](../../../tests/module_boundaries_test.rs)
  — удерживают циклы ограниченными, а слои изолированными.

## 5. Практика с самопроверкой

Реализуйте два чистых хелпера для `TokenUsagePanel`:

1. `visible_slice(entries: &[u64], offset: usize, viewport_rows: usize) -> &[u64]`
   — возвращает срез только видимых строк без паники при `offset >= entries.len()`,
   без `as`-кастов и без прямой индексации `entries[..]`. Подсказка: используйте
   `.get(start..end)` и `saturating_add`.
2. `close_panel(controller: &mut PanelSliceState)` — очищает `active_provider`,
   переводит экран в `Hidden` и увеличивает `generation`, чтобы запоздавший ответ
   воркера не смог снова показать закрытую панель.

Стартовый каркас:

```rust,no_run
#[derive(Debug, PartialEq, Eq)]
pub struct PanelSliceState {
    pub generation: u64,
    pub active_provider: Option<String>,
    pub visible: bool,
}

#[allow(unused_variables)]
pub fn visible_slice(entries: &[u64], offset: usize, viewport_rows: usize) -> &[u64] {
    todo!("верните безопасный срез видимого окна через .get(...)")
}

#[allow(unused_variables)]
pub fn close_panel(state: &mut PanelSliceState) {
    todo!("увеличьте generation, сбросьте active_provider и visible = false")
}

fn main() {}
```

<details>
<summary>Показать эталонное решение (проверяется через rustdoc)</summary>

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct PanelSliceState {
    pub generation: u64,
    pub active_provider: Option<String>,
    pub visible: bool,
}

impl PanelSliceState {
    pub fn apply_late_result(&mut self, gen_token: u64) -> bool {
        if gen_token != self.generation || self.active_provider.is_none() {
            return false;
        }
        self.visible = true;
        true
    }
}

pub fn visible_slice(entries: &[u64], offset: usize, viewport_rows: usize) -> &[u64] {
    let start = offset.min(entries.len());
    let end = start.saturating_add(viewport_rows).min(entries.len());
    entries.get(start..end).unwrap_or(&[])
}

pub fn close_panel(state: &mut PanelSliceState) {
    state.generation = state.generation.wrapping_add(1);
    state.active_provider = None;
    state.visible = false;
}

fn main() {
    let data = [10, 20, 30, 40, 50];
    assert_eq!(visible_slice(&data, 1, 2), &[20, 30]);
    assert_eq!(visible_slice(&data, 4, 10), &[50]);
    assert_eq!(visible_slice(&data, 99, 5), &[]);
    assert_eq!(visible_slice(&data, 2, 0), &[]);

    let mut state = PanelSliceState {
        generation: 3,
        active_provider: Some(String::from("openai")),
        visible: true,
    };
    close_panel(&mut state);
    assert_eq!(state.generation, 4);
    assert_eq!(state.active_provider, None);
    assert!(!state.visible);
    assert!(!state.apply_late_result(3));
}
```

</details>

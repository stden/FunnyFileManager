<!-- Purpose: Research handed over with the review branches. -->

# Покажите программу на первом экране и докажите цифры

Лучшие страницы терминальных программ устроены одинаково: имя или логотип, одна строка о назначении, несколько badges, строка ссылок и одно крупное изображение самой программы, а длинная документация вынесена по ссылкам. Для двухпанельного файлового менеджера с MCP server это означает: настоящий снимок двух панелей вверху, короткое и честное описание того, что может менять AI agent и кто это подтверждает, установка в несколько строк и цифры только вместе с условиями измерения. Научные данные о влиянии оформления на популярность слабее, чем принято думать: длинные, структурированные и обновляемые README сопутствуют большому числу звёзд, но это correlation, а влияние GIF или social preview никто не доказал. Две языковые версии удерживаются от расхождения небольшой проверкой в CI: её 13 тестовых случаев проходят локально, на GitHub она не запускалась. Почти все остальные commands и workflow в отчёте не запускались вовсе и помечены как непроверенные.

## 1. Краткая сводка

1. **Первый экран:** переключатель языка, название, одна строка пользы, не больше четырёх badges, строка ссылок, один снимок двух панелей.
2. **README средней длины.** Ориентир — медиана популярных проектов около 6 459 знаков ([Wang et al.](https://petertsehsun.github.io/papers/jss_2023_readme.pdf)); это наблюдение, а не норма. Всё длиннее уходит в `docs/`.
3. **Настоящие снимки делает CI.** Основной инструмент — VHS v2; у него нет клавиш F1–F12 ([token.go](https://github.com/charmbracelet/vhs/blob/main/token/token.go)), поэтому для сцен в духе Far Manager нужен запасной путь: asciinema + agg + tmux.
4. **Две темы — через `<picture>`.** Из изученных README так переключают демонстрацию только у atuin; у остальных `<picture>` служит для логотипов, спонсоров и графиков.
5. **MCP — заметная возможность.** Ни один из одиннадцати изученных файловых менеджеров и TUI не упоминает MCP в README.
6. **Раздел MCP отвечает на четыре вопроса:** пример запроса, config для копирования, что agent может изменить, как пользователь это подтверждает.
7. **Цифры только воспроизводимые:** команда, машина, версии, набор данных, дата. Образцы — ripgrep и fd.
8. **Раздел «когда это не подойдёт»** повышает доверие (ripgrep, gitui).
9. **Двуязычие:** `X.md` и `X.ru.md` рядом, строка переключателя словами без флагов, английский файл по default, проверка структуры и hash исходника в CI.
10. **История release:** `CHANGELOG.md` и `CHANGELOG.ru.md` пишутся руками; git-cliff разбирает `[+]`, `[-]`, `[!]` и даёт список commit-ов.
11. **Одно тело release на двух языках:** английский текст открыт, русский свёрнут в `<details>`.
12. **Доверие к файлам:** `sha256.sum`, attestations, для `.dmg` — подпись и notarisation.
13. **Fork — плохое место для вложений в оформление**, если цель — вклад в upstream: изменения для своей страницы и изменения для upstream держите в разных ветках.
14. **Не делайте:** стену badges, тяжёлые GIF, график звёзд, числа без условий, заимствованные у upstream badges.

## 2. Таблица образцов

Как это измерялось: изучен исходный текст README и metadata через GitHub API на 2026-12-25. Страницы в браузере не открывались, изображения глазами не смотрели. «Первый экран» — это порядок в исходном тексте, а содержимое картинок известно по alt-тексту и подписям.

### Терминальные программы и Rust tools

| Проект                                              | Первый экран                                                   | Изображения                           | Badges                                | Особенности                                                   |
| --------------------------------------------------- | -------------------------------------------------------------- | ------------------------------------- | ------------------------------------- | ------------------------------------------------------------- |
| [ripgrep](https://github.com/BurntSushi/ripgrep)    | название, абзац, 3 badges, ссылки, снимок                      | 1 PNG 769×295                         | CI, crates.io, Repology               | таблицы benchmark с условиями, «почему не стоит использовать» |
| [fd](https://github.com/sharkdp/fd)                 | название, badges, переводы, описание, навигация, 10 пунктов    | анимированный SVG, 127 КБ             | CI, crates.io                         | вывод hyperfine с набором данных                              |
| [bat](https://github.com/sharkdp/bat)               | SVG-логотип по центру, badges, навигация, языки (есть русский) | 3 PNG, по одному на возможность       | CI, licence, crates.io, plumber score | отдельный `doc/alternatives.md`, свой social preview          |
| [eza](https://github.com/eza-community/eza)         | баннер спонсора                                                | PNG 4508×2442, 1 МБ                   | 6                                     | alt «demo gif» у PNG; баннер 2,9 МБ шириной 400; график звёзд |
| [starship](https://github.com/starship/starship)    | логотип, badges, флаги языков                                  | логотип, GIF 2,5 МБ                   | 6                                     | 15 блоков `<details>` в установке                             |
| [atuin](https://github.com/atuinsh/atuin)           | логотип, строка о назначении, badges                           | анимированные WebP в двух темах       | 11                                    | установка одной строкой, раздел MCP                           |
| [alacritty](https://github.com/alacritty/alacritty) | логотип, заголовок                                             | логотип и 1 PNG                       | нет                                   | 114 строк, честно назван beta                                 |
| [wezterm](https://github.com/wezterm/wezterm)       | значок, снимок                                                 | SVG и PNG                             | 1 (спонсорство)                       | 40 строк, всё на сайте; последний «latest release» от 2024-02 |
| [ghostty](https://github.com/ghostty-org/ghostty)   | логотип, ссылки                                                | только логотип                        | нет                                   | производительность описана без условий                        |
| [nushell](https://github.com/nushell/nushell)       | badges, GIF, оглавление                                        | GIF 1,3 МБ, мозаика участников 2,1 МБ | 7                                     | раздел «кто официально поддерживает»                          |
| [zoxide](https://github.com/ajeetdsouza/zoxide)     | спонсоры, логотип в двух темах, badges, навигация              | GIF 627 КБ                            | 3                                     | команды с комментариями, 14 `<details>`                       |
| [bottom](https://github.com/ClementTsang/bottom)    | название, badges, GIF, оглавление                              | GIF 3,3 МБ                            | 5                                     | подробный alt-текст и подпись с темой и шрифтом               |

Встречаются две модели: «README как руководство» (rg, fd, bat, zoxide, bottom: 21–54 КБ) и «README как входная страница» (wezterm, alacritty, atuin, eza: 2–10 КБ).

### Файловые менеджеры и TUI

| Проект                                              | Первый экран                                           | Изображения                       | Badges | Особенности                                                 |
| --------------------------------------------------- | ------------------------------------------------------ | --------------------------------- | ------ | ----------------------------------------------------------- |
| [yazi](https://github.com/sxyazi/yazi)              | баннер спонсора, затем ~16 пунктов                     | видео MP4 после пунктов           | нет    | скорость подтверждена ссылкой на статью                     |
| [helix](https://github.com/helix-editor/helix)      | логотип в двух темах, badges, снимок                   | PNG 2023×1530                     | 5      | 64 строки                                                   |
| [zellij](https://github.com/zellij-org/zellij)      | логотип, GIF, строка ссылок                            | GIF 4,7 МБ                        | 3      | запуск без установки одной строкой                          |
| [lazygit](https://github.com/jesseduffield/lazygit) | баннер, логотип, badges, видео                         | около 15 коротких видео           | 4      | возможность = клавиши + видео; release notes с «Highlights» |
| [gitui](https://github.com/gitui-org/gitui)         | логотип, badges, GIF, оглавление                       | GIF 1,8 МБ                        | 7      | таблица benchmark (без версий и даты), «Known Limitations»  |
| [broot](https://github.com/Canop/broot)             | badges, одна строка, крупный снимок                    | 19 PNG в repository               | 5      | разделы названы задачами пользователя                       |
| [superfile](https://github.com/yorukot/superfile)   | кнопка поддержки, логотип в двух темах, badges, снимок | PNG и GIF 2,2 МБ                  | 6      | пустые alt; `<details>` в release notes                     |
| [nnn](https://github.com/jarun/nnn)                 | логотип, badges, снимок, ссылки                        | лёгкий JPEG, по щелчку GIF 7,6 МБ | 6      | пробный запуск в браузере, числа о памяти и размере         |
| [ranger](https://github.com/ranger/ranger)          | логотип, badges, текст, снимки                         | 3 PNG, два рядом                  | 3      | снимки в отдельном repository                               |
| [mc](https://github.com/MidnightCommander/mc)       | простой текст `doc/README`                             | нет                               | нет    | пример того, как не надо для нового проекта                 |
| [far2l](https://github.com/elfmz/far2l)             | badges, описание, длинный список plugins               | сетка 2×2 из PNG                  | 5      | снимки далеко от начала                                     |

### Проекты с MCP

| Проект                                                                                 | Первый экран и порядок                            | Изображения и badges                     | Особенности                                                       |
| -------------------------------------------------------------------------------------- | ------------------------------------------------- | ---------------------------------------- | ----------------------------------------------------------------- |
| [atuin](https://github.com/atuinsh/atuin)                                              | agents названы во второй главной возможности      | демонстрация в двух темах, значки agents | раздел `## MCP` из двух строк, настройка по ссылке                |
| [Borg Commander](https://github.com/0xcd21h/borg-commander) (27 звёзд)                 | MCP среди главных пунктов                         | GIF, снимки тем                          | «вы подтверждаете каждое изменение», объяснение защиты соединения |
| [FileView](https://github.com/Hiro-Chiba/fileview) (19 звёзд)                          | только ссылка на документ                         | GIF 2,6 МБ                               | подробности в `docs/CLAUDE_CODE.md`                               |
| [Playwright MCP](https://github.com/microsoft/playwright-mcp)                          | определение, «Standard config», затем по клиентам | кнопки установки, 33 `<details>`         | config для копирования раньше всего остального                    |
| [GitHub MCP Server](https://github.com/github/github-mcp-server)                       | сценарии, remote и local                          | badges установки                         | toolsets и read-only mode                                         |
| [Filesystem](https://github.com/modelcontextprotocol/servers/tree/HEAD/src/filesystem) | возможности, затем управление доступом            | badges установки для VS Code             | доступ и подтверждение удаления описаны до списка инструментов    |
| [Context7](https://github.com/upstash/context7)                                        | обложка, кнопки, «без / с»                        | 1 обложка, 3 badges                      | 160 строк                                                         |
| [DesktopCommanderMCP](https://github.com/wonderwhy-er/DesktopCommanderMCP)             | много badges, оглавление                          | не измерялись                            | раздел безопасности, локальный audit log, удаление программы      |

В README проектов cmux, gitbutler, kitty, posting, wezterm и nushell проверялось только слово MCP: его нет. crush упоминает MCP в роли client ([README](https://github.com/charmbracelet/crush)). Поиск файловых менеджеров с MCP не был исчерпывающим.

## 3. Цифры

Уровни надёжности: **A** — эксперимент или крупное рецензированное исследование с квазиэкспериментом; **B** — рецензированное наблюдательное исследование или официальная документация; **C** — preprint, малая выборка, старые данные. «Corr.» означает только статистическую связь, причинность не показана.

### Измерения и исследования

| Утверждение                                                       | Значение                                                                                | Источник                                                                 | Год  | Надёжность                               |
| ----------------------------------------------------------------- | --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ | ---- | ---------------------------------------- |
| Длина README, популярные и непопулярные                           | медиана 6 459 и 1 403 знака; среднее 12 396 и 3 116 (756 и 810 проектов)                | [Wang et al.](https://petertsehsun.github.io/papers/jss_2023_readme.pdf) | 2023 | B, corr., крайние группы                 |
| Изображения в README                                              | среднее 4,3 и 0,8; медиана 2 и 0                                                        | там же                                                                   | 2023 | B, corr.                                 |
| Хотя бы один badge                                                | 30 % и 6,7 %                                                                            | там же                                                                   | 2023 | B, corr.                                 |
| После учёта свойств repository важность изображений и badges мала | 0,01 (p=0,22) и 0,007; у списков 0,16, у частоты обновления README 0,089, у topics 0,49 | там же                                                                   | 2023 | B, corr.                                 |
| Раздел о вкладе участников                                        | медиана 9 звёзд против 2 (14 901 Java repository)                                       | [Liu et al.](http://individual.utoronto.ca/klyons/files/2022-ReadMe.pdf) | 2022 | B, corr., только Java                    |
| GIF, видео и таблицы и популярность                               | связь почти отсутствует (1 950 README)                                                  | [Venigalla, Chimalakonda](https://arxiv.org/html/2206.10772v1)           | 2022 | C, corr.                                 |
| Появление badge в npm                                             | downloads +33 %, затем медленный спад                                                   | [Trockman et al.](https://www.cs.cmu.edu/~ckaestne/pdf/icse18badges.pdf) | 2018 | A−/B; о downloads, не о звёздах          |
| Всплеск публикаций в Twitter                                      | около +7 % звёзд, +2 % новых авторов                                                    | [Fang et al.](https://cmustrudel.github.io/papers/fang2022twitter.pdf)   | 2022 | A−, квазиэксперимент                     |
| Успешная публикация на Hacker News                                | медиана 74 звезды за 3 дня до и 138 после                                               | [Borges, Valente](https://arxiv.org/pdf/1908.04219)                      | 2019 | C, без контрольной группы                |
| Запуск AI-проекта на Hacker News                                  | в среднем +121 звезда за сутки, +289 за неделю                                          | [arXiv 2511.04453](https://arxiv.org/html/2511.04453v1)                  | 2025 | C, только AI, среднее искажено выбросами |
| Купленные звёзды                                                  | заметного влияния на downloads и активность нет                                         | [Shen, Sood](https://arxiv.org/pdf/2603.07919)                           | 2026 | A−, preprint, малая мощность             |
| Поддельные звёзды и настоящие                                     | +1 % поддельных ↔ около +0,07 % настоящих, эффект короче 2 месяцев                      | [He et al.](https://arxiv.org/html/2412.13459v2)                         | 2026 | B, corr.                                 |
| Release и звёзды                                                  | медиана +3,1 % звёзд за неделю после любого release, +1,2 % после major                 | [Borges, Valente](https://arxiv.org/html/1811.07643)                     | 2018 | B, corr.                                 |
| Первый ответ человека новичку в течение суток                     | продолжают участвовать чаще: медиана 15,14 %                                            | [Hasan et al.](https://arxiv.org/pdf/2304.08426)                         | 2023 | B−, corr., крупные проекты               |
| Неполная или устаревшая документация                              | замечали 93 % опрошенных                                                                | [Open Source Survey](https://opensourcesurvey.org/2017/)                 | 2017 | B, старые данные, самоотчёт              |
| Время просмотра страницы                                          | 57 % выше линии прокрутки, 74 % в первых двух экранах                                   | [NN/g](https://www.nngroup.com/articles/scrolling-and-attention/)        | 2018 | B, но **не GitHub**                      |
| Сколько читают                                                    | не больше 28 % слов, реалистично около 20 %                                             | [NN/g](https://www.nngroup.com/articles/how-little-do-users-read/)       | 2008 | C, **не GitHub**                         |

### Мнения, оценки и заявления продавцов (не измерения)

| Утверждение                                   | Значение                                                | Источник                                                                                           | Надёжность                                     |
| --------------------------------------------- | ------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| Флаги плохо обозначают языки                  | называть язык словом                                    | [Localize](https://localizejs.com/articles/why-using-flag-icons-can-confuse-your-users)            | совет по UX                                    |
| Избыток badges и устаревшие снимки вредят     | без чисел                                               | [DEV](https://dev.to/ofershap/8-readme-mistakes-killing-your-github-stars-and-how-to-fix-them-ong) | мнение                                         |
| Шум GitHub runners                            | коэффициент вариации 2,66 % против 0,56 % на bare metal | [CodSpeed](https://codspeed.io/blog/benchmarks-in-ci-without-noise)                                | продавец решения, виден только фрагмент поиска |
| Размер hero GIF до 3–5 МБ, 10–20 с, 10–15 fps | —                                                       | оценка этого отчёта                                                                                | не правило GitHub                              |

**Чего нет в данных:** A/B-экспериментов над README, измерений влияния снимков на установки, влияния social preview и частоты release на звёзды, данных о глубине прокрутки на GitHub. Traffic в GitHub хранит только 14 дней ([GitHub Docs](https://docs.github.com/en/repositories/viewing-activity-and-data-for-your-repository/viewing-traffic-to-a-repository)), поэтому выгружайте его по расписанию с первого дня.

## 4. Рекомендуемая структура README

Это вывод из образцов и слабых корреляций, а не проверенная формула. Порядок разделов:

| №   | Раздел                                        | Содержание                                                                                                  | Образец                |
| --- | --------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ---------------------- |
| 1   | Шапка                                         | переключатель языка, название, одна строка пользы, 3–4 badges, ссылки-якоря                                 | bat, zoxide            |
| 2   | Главное изображение                           | две панели с настоящими файлами из демонстрационного каталога                                               | helix, broot           |
| 3   | Почему эта программа                          | 4–6 пунктов, каждый проверяем; один пункт про MCP                                                           | fd                     |
| 4   | Установка                                     | 2–3 основных способа открыто, остальные в `<details>`                                                       | starship               |
| 5   | Быстрый старт и клавиши                       | F3, F4, F5, F6, F8, F10, Tab — короткой таблицей                                                            | lazygit                |
| 6   | Возможности                                   | разделы по задачам: «Сравнить два каталога», «Открыть архив» (только то, что программа действительно умеет) | broot, bat             |
| 7   | MCP для AI agents                             | см. ниже                                                                                                    | Filesystem, Playwright |
| 8   | Сравнение и ограничения                       | когда выбрать другую программу                                                                              | ripgrep, gitui         |
| 9   | Производительность                            | 2–4 числа с условиями и ссылкой на `benches/`                                                               | ripgrep, fd            |
| 10  | Темы и настройка                              | ссылка на `docs/`, снимок тем в `<details>`                                                                 | superfile              |
| 11  | Участие, безопасность, происхождение, licence | ссылки на CONTRIBUTING, SECURITY, upstream                                                                  | —                      |

**Первый экран.** На странице repository список файлов стоит перед README, поэтому начало README на настольном экране, вероятно, оказывается у нижней границы или ниже (предположение, не измерено). Отсюда правило: ничего лишнего перед снимком. Баннер спонсора и длинный список, как у yazi и far2l, отодвигают саму программу.

```markdown
**English** | Русский

# tfm

Two-panel file manager for the terminal, in the Far Manager tradition. Written in Rust, with an MCP server for AI agents.

[CI badge] [release badge] [licence badge]

[Install](#install) · [Keys](#keys) · [MCP](#mcp) · [Limitations](#limitations) · Docs

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/panels-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/img/panels-light.png">
  <img alt="Two file panels: the left shows a project folder, the right shows its src folder" src="docs/img/panels-dark.png" width="900">
</picture>
```

**Изображения.** Одно главное и три–пять по возможностям; это оценка. Для главного достаточно статичного PNG: он читается сразу и не мигает. Запись действий ставьте ниже или в `<details>`: WCAG 2.2.2 требует возможности остановить движение, которое начинается само, длится больше 5 секунд и соседствует с другим содержимым ([W3C](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html)). У каждого изображения alt-текст описывает действие, а не слово «screenshot».

**Раздел MCP.** Ни один изученный README не соединяет все четыре элемента, поэтому это сильное отличие:

1. Один пример запроса к agent на обычном языке.
2. Config для копирования, как «Standard config» у [Playwright MCP](https://github.com/microsoft/playwright-mcp).
3. Что agent может читать и что может изменять; какие каталоги доступны; есть ли read-only mode ([Filesystem](https://github.com/modelcontextprotocol/servers/tree/HEAD/src/filesystem), [GitHub MCP](https://github.com/github/github-mcp-server)).
4. Как пользователь подтверждает удаление и запись и где остаётся след.

```json
{ "mcpServers": { "tfm": { "command": "tfm", "args": ["<mcp-flag>"] } } }
```

`<mcp-flag>` — заполнитель. Пункты 3 и 4 пишите только по фактическому поведению программы: обещание подтверждения, которого нет, опаснее молчания.

**Раздел сравнения.** Сравнивайте с mc, Far Manager и far2l, yazi только по датированным и воспроизводимым фактам: платформы, клавиши, MCP, расширения. Надёжного первичного источника о практике таких разделов не найдено. Безопасная форма — списки «используйте tfm, если» и «выберите другое, если».

## 5. Двуязычный repository

### Переключатель и размещение файлов

Первой строкой ставьте `**English** | Русский`, в русском файле — `English | **Русский**`. Языки называются словами, текущий не является ссылкой, ссылки относительные: GitHub преобразует их для просматриваемой ветки ([About READMEs](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes)). Не помещайте переключатель в заголовок, иначе он попадёт в оглавление.

Перевод лежит рядом с оригиналом: `README.ru.md`, `CONTRIBUTING.ru.md`, `CHANGELOG.ru.md`, `SECURITY.ru.md`, `docs/x.ru.md`. Один suffix везде. Отдельное дерево `docs/ru/` и генератор сайта нужны только тогда, когда документация перерастёт такую схему. Если сайт нужен сразу, из проверенных вариантов Starlight удобнее всего: непереведённая страница показывается на default языке с уведомлением ([Starlight](https://starlight.astro.build/guides/i18n/)). Для Rust естественен mdBook с [mdbook-i18n-helpers](https://github.com/google/mdbook-i18n-helpers). Material for MkDocs прекращает поддержку в мае 2027 года ([объявление](https://squidfunk.github.io/mkdocs-material/blog/2025/11/05/zensical/)), а в Zensical многоязычность только запланирована ([roadmap](https://zensical.org/roadmap/)).

### Как GitHub показывает файлы

README берётся из `.github/`, затем из корня, затем из `docs/`; текст после 500 КиБ обрезается; выбора по языку читателя в документации нет ([About READMEs](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes)). Поэтому английский файл — `README.md`, а русский файл нельзя класть как `.github/README.md`: он заменит главный. Для CONTRIBUTING порядок тот же ([Contributor guidelines](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/setting-guidelines-for-repository-contributors)). Для issue forms локализации нет ([syntax](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms)): делайте одну форму на тип с подписями `Describe the bug / Описание ошибки`, как в [ByeByeDPI](https://github.com/romanvht/ByeByeDPI/blob/0815998d9ed00b9a4e44fde3642a7110b166d8fe/.github/ISSUE_TEMPLATE/bug.yml).

### Описание, topics и social preview

Описание — сначала по-английски, затем короткая русская фраза, если помещается: `Two-panel terminal file manager with MCP · Двухпанельный файловый менеджер`. Ограничение в 350 знаков известно только из сторонних источников ([SlateGit](https://slategit.com/blog/github-repo-description-character-limit-what-fits)). Topics: не больше 20, каждый до 50 знаков, строчные латинские буквы, цифры и дефисы ([Topics](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics)); например `file-manager`, `tui`, `terminal`, `rust`, `mcp`, `far-manager`. Social preview: PNG, JPG или GIF меньше 1 МБ, лучше 1280×640 ([GitHub](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview)). Изображение одно на repository, поэтому на нём название, строка по-английски и строка по-русски крупным шрифтом (совет без найденных примеров).

### Защита от расхождения переводов

Проверка структуры ловит пропавшие разделы и код, но не изменённый абзац; его ловит сохранённый hash английского файла. Script `scripts/check_i18n.py` проверяет для каждой пары:

- есть ли `X.ru.md` для `X.md` и нет ли перевода без оригинала;
- совпадают ли уровни заголовков и номера версий в них;
- совпадают ли число и содержимое блоков кода (комментарии и блоки `text`, `mermaid` не сравниваются);
- есть ли ссылка на другую языковую версию в первых 15 строках текста вне кода;
- ведут ли относительные ссылки и якоря, включая кириллические, к существующим целям;
- совпадает ли `<!-- source-sha256: … -->` в русском файле с текущим английским.

Рабочий порядок: изменить оба языка в одном pull request, выполнить `python3 scripts/check_i18n.py --update README.md`, сделать commit. Stamp доказывает только то, что его обновили, а не что перевод верен, поэтому review остаётся. `--update` без имён файлов обновляет все stamps сразу — передавайте имена.

**Что проверено:** 13 из 13 локальных случаев проходят на macOS (повторно запущены при подготовке этого отчёта из текста записки). `actionlint` по записке принял workflow. На GitHub не запускались ни workflow, ни lychee. Ограничения: якоря вычисляются приближённо, понимаются только заголовки с `#`, ссылки reference-style не проверяются. Если в `docs/` уже есть файлы без перевода, первая проверка завершится ошибкой.

```python
#!/usr/bin/env python3
"""Check that every English document has a Russian pair that has not drifted.

Usage: check_i18n.py [--root DIR] [--update] [FILE.md ...]
FILE is the English document (X.md); its pair is X.ru.md in the same directory.
--update records the hash of the English text in each Russian file. Run it only
after the translation has been brought up to date.
"""
import argparse, hashlib, re, sys
from pathlib import Path
from urllib.parse import unquote

DEFAULT_DOCS = ["README.md", "CONTRIBUTING.md", "CHANGELOG.md",
                "SECURITY.md", "docs/**/*.md"]
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
HEADING = re.compile(r"^ {0,3}(#{1,6})[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*$")
LINK = re.compile(r"\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)|(?:href|src)=\"([^\"]+)\"")
STAMP = re.compile(r"<!-- source-sha256: ([0-9a-f]{12}) -->")


def parse(text):
    """Return (headings, code blocks, prose lines without fenced code)."""
    heads, blocks, prose = [], [], []
    fence, info, buf = None, "", []
    for line in text.splitlines():
        m = FENCE.match(line)
        if fence:
            if m and m[1][0] == fence[0] and len(m[1]) >= len(fence) and not m[2].strip():
                blocks.append((info, "\n".join(buf)))
                fence = None
            else:
                buf.append(line)
        elif m:
            fence, info, buf = m[1], m[2].strip(), []
        else:
            prose.append(line)
            h = HEADING.match(line)
            if h:
                heads.append((len(h[1]), h[2]))
    if fence:
        blocks.append((info + " (unclosed)", "\n".join(buf)))
    return heads, blocks, prose


def code_only(block):
    """What must match between languages: the code without its comments."""
    info, body = block
    lang = info.split()[0].lower() if info else ""
    if lang in ("text", "txt", "mermaid"):  # prose and diagrams are translated
        return (info, "")
    mark = "//" if lang in ("c", "cpp", "go", "rust", "js", "ts", "swift",
                            "java", "jsonc") else "#"
    lines = (re.sub(rf"(^|\s+){mark}(\s.*)?$", "", l).rstrip()
             for l in body.splitlines())
    return (info, "\n".join(l for l in lines if l))


def slugs(heads):
    """Approximation of GitHub heading anchors; works for Cyrillic."""
    seen, out = {}, set()
    for _, title in heads:
        t = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", title)
        t = re.sub(r"<[^>]+>|`|\*", "", t).strip().lower()
        s = re.sub(r"[^\w\- ]", "", t).replace(" ", "-")
        n = seen.get(s, 0)
        seen[s] = n + 1
        out.add(f"{s}-{n}" if n else s)
    return out


def links(prose):
    for line in prose:
        for m in LINK.finditer(re.sub(r"`[^`]*`", "", line)):
            yield m[1] or m[2]


def digest(path):
    return hashlib.sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()[:12]


def check_links(root, doc, prose, errors):
    rel = doc.relative_to(root)
    for url in links(prose):
        if re.match(r"[a-z][a-z0-9+.-]*:|//", url, re.I):
            continue  # external links are checked by lychee
        target, _, anchor = url.partition("#")
        target = unquote(target.split("?")[0])
        dest = doc if not target else (
            root / target.lstrip("/") if target.startswith("/") else doc.parent / target)
        if not dest.exists():
            errors.append(f"{rel}: broken relative link {url}")
        elif anchor and dest.suffix == ".md":
            if unquote(anchor) not in slugs(parse(dest.read_text("utf-8"))[0]):
                errors.append(f"{rel}: missing anchor {url}")


def check_pair(root, en, errors):
    ru = en.with_name(en.stem + ".ru.md")
    name = en.relative_to(root)
    if not ru.is_file():
        errors.append(f"{name}: no Russian pair {ru.name}")
        return
    rname = ru.relative_to(root)
    eh, eb, ep = parse(en.read_text("utf-8"))
    rh, rb, rp = parse(ru.read_text("utf-8"))

    el, rl = [h[0] for h in eh], [h[0] for h in rh]
    if el != rl:
        errors.append(f"{rname}: heading levels differ: en={el} ru={rl}")
    else:  # version numbers in headings must match (changelog entries)
        for (_, a), (_, b) in zip(eh, rh):
            va, vb = (re.findall(r"\d+(?:\.\d+)+", s) for s in (a, b))
            if va != vb:
                errors.append(f"{rname}: version differs in heading '{b}' (en '{a}')")
    if len(eb) != len(rb):
        errors.append(f"{rname}: {len(rb)} code blocks, English has {len(eb)}")
    else:
        for i, (a, b) in enumerate(zip(eb, rb), 1):
            if code_only(a) != code_only(b):
                errors.append(f"{rname}: code block {i} differs from English")
    for doc, prose, other in ((en, ep, ru), (ru, rp, en)):
        head = list(links(prose[:15]))
        if not any(unquote(u).split("#")[0].split("/")[-1] == other.name for u in head):
            errors.append(f"{doc.relative_to(root)}: no switcher link to {other.name} in the first 15 lines")
        check_links(root, doc, prose, errors)
    m = STAMP.search(ru.read_text("utf-8"))
    if not m:
        errors.append(f"{rname}: no source-sha256 stamp")
    elif m[1] != digest(en):
        errors.append(f"{rname}: stale, {en.name} changed since translation "
                      f"(stamp {m[1]}, now {digest(en)})")


def stamp(en):
    ru = en.with_name(en.stem + ".ru.md")
    if ru.is_file():
        text = ru.read_text("utf-8")
        line = f"<!-- source-sha256: {digest(en)} -->"
        text = STAMP.sub(line, text) if STAMP.search(text) else text.rstrip("\n") + "\n\n" + line + "\n"
        ru.write_text(text, "utf-8")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--update", action="store_true")
    ap.add_argument("files", nargs="*")
    args = ap.parse_args()
    root = Path(args.root).resolve()
    if args.files:
        docs = [root / f for f in args.files]
    else:
        docs = sorted({p for g in DEFAULT_DOCS for p in root.glob(g)
                       if not p.name.endswith(".ru.md")})
    errors = []
    for en in docs:
        if not en.is_file():
            errors.append(f"{en.relative_to(root)}: not found")
            continue
        if args.update:
            stamp(en)
        check_pair(root, en, errors)
    if not args.files:  # translations whose source was removed or renamed
        for g in ["*.ru.md", "docs/**/*.ru.md"]:
            for ru in root.glob(g):
                if not ru.with_name(ru.name[:-6] + ".md").is_file():
                    errors.append(f"{ru.relative_to(root)}: no English source")
    for e in errors:
        print(e)
    print(f"checked {len(docs)} document(s), {len(errors)} problem(s)")
    return 1 if errors or not docs else 0


if __name__ == "__main__":
    sys.exit(main())
```

`.github/workflows/docs-i18n.yml`:

```yaml
name: docs-i18n
on:
  pull_request:
    paths: ["**.md", "scripts/check_i18n.py", ".github/workflows/docs-i18n.yml"]
  push:
    branches: [main]
permissions:
  contents: read
jobs:
  pairs:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - run: python3 scripts/check_i18n.py
  links:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: lycheeverse/lychee-action@e7477775783ea5526144ba13e8db5eec57747ce8 # v2.9.0
        with:
          args: --no-progress './**/*.md'
          fail: true
```

Если default ветка называется не `main`, поправьте `branches`. Локальный набор тестов `test.sh` из 13 случаев приведён целиком в записке `research_notes/Оформление страницы репозитория на GitHub/bilingual.md`, раздел Q4.

### Release notes и changelog на двух языках

Практика лучших из найденных пар: два файла changelog с одинаковым числом заголовков и одно тело release, где английский текст открыт, а русский свёрнут ([yami v3.1.0](https://github.com/Trendorin/yami/releases/tag/v3.1.0), [folderfox v0.7.2](https://github.com/kitsuneorg/folderfox/releases/tag/v0.7.2)). Встроенного перевода нет ни у [GitHub generated notes](https://docs.github.com/en/repositories/releasing-projects-on-github/automatically-generated-release-notes), ни у [git-cliff](https://git-cliff.org/docs/configuration/changelog). Script сборки приведён в разделе 8.

### Хорошие и плохие примеры

| Repository                                                      | Что видно                                                              | Вывод                               |
| --------------------------------------------------------------- | ---------------------------------------------------------------------- | ----------------------------------- |
| [yami](https://github.com/Trendorin/yami)                       | 17/17 заголовков, парные changelog, двуязычные release                 | хорошо                              |
| [folderfox](https://github.com/kitsuneorg/folderfox)            | 19/19, двуязычные release                                              | хорошо                              |
| [3x-ui](https://github.com/MHSanaei/3x-ui)                      | переключатель словами, 16/16, 6 из 7 блоков кода совпадают             | хорошо                              |
| [booktrans](https://github.com/sukamenev/booktrans)             | 47/47 в один день, но блоков кода 39 и 41                              | структура не гарантирует содержание |
| [kora](https://github.com/kora-projects/kora)                   | английский от 2026-09-30, русский от 2026-09-02                        | расхождение                         |
| [amnezia-client](https://github.com/amnezia-vpn/amnezia-client) | испорченная вложенная ссылка в переключателе, адреса привязаны к ветке | плохо                               |
| [SharX](https://github.com/konstpic/SharX)                      | третий, смешанный README по default (25 заголовков против 46)          | плохо                               |
| [Morphos](https://github.com/wapmorgan/Morphos)                 | 6 и 19 заголовков, даты различаются на два года                        | сильное расхождение                 |
| [FetchIt](https://github.com/GulomovCreative/FetchIt)           | `CHANGELOG.md` 400 байт, русский 35 930                                | плохо                               |
| [VKUI](https://github.com/VKCOM/VKUI)                           | имя issue form английское, поля русские                                | смешение языков                     |

Выборка получена поиском и не представительна; литературное качество русского текста в этих repository не оценивалось.

## 6. Настоящие снимки и записи терминала в CI

**Всё в этом разделе не запускалось.** Ничего не устанавливалось и не записывалось.

### Выбор инструмента

| Инструмент                                                                                                           | Последний release   | Для этой задачи                                    |
| -------------------------------------------------------------------------------------------------------------------- | ------------------- | -------------------------------------------------- |
| [VHS](https://github.com/charmbracelet/vhs/releases)                                                                 | v2.0.1, 2026-12-16  | основной: GIF, MP4, WebM, PNG; без ttyd и браузера |
| [asciinema](https://github.com/asciinema/asciinema/releases) + [agg](https://github.com/asciinema/agg/releases)      | 3.2.1 / 1.9.0       | когда нужны F-клавиши; agg выдаёт только GIF       |
| [freeze](https://github.com/charmbracelet/freeze)                                                                    | v0.2.2              | статичные карточки кода и `--help`, не TUI         |
| termtosvg                                                                                                            | архивирован         | не использовать                                    |
| [svg-term-cli](https://github.com/marionebl/svg-term-cli), [terminalizer](https://github.com/faressoft/terminalizer) | без движения с 2024 | не рекомендуются                                   |
| [t-rec](https://github.com/sassman/t-rec-rs)                                                                         | 0.8.2               | требует настоящий дисплей                          |

VHS v2 запускает терминал сам и требует только ffmpeg в PATH ([v2.0.0](https://github.com/charmbracelet/vhs/releases/tag/v2.0.0), [README](https://github.com/charmbracelet/vhs#installation)); большинство старых инструкций с ttyd устарело.

### Демонстрационный каталог и tape

`demo/fixture.sh`:

```bash
#!/usr/bin/env bash
set -euo pipefail
d=/tmp/fixture; rm -rf "$d"; mkdir -p "$d"/{src,docs,assets} /tmp/demo-home
printf '# Demo project\n' > "$d/README.md"
printf 'fn main() {}\n'   > "$d/src/main.rs"
head -c 1048576 /dev/zero > "$d/assets/blob.bin"
find "$d" -exec touch -h -d '2026-01-15T12:00:00Z' {} +   # fixed mtimes (GNU touch)
```

`demo/demo.tape` (`tfm` — заполнитель; ожидаемые строки и клавиши зависят от программы):

```text
Output docs/img/demo.gif
Output docs/img/demo.mp4
Output docs/img/demo.txt          # text golden for review/diff

Require tfm

Set Shell "bash"
Set FontFamily "JetBrains Mono"
Set FontSize 16
Set Width 1200
Set Height 675
Set Padding 8
Set Theme "Catppuccin Mocha"
Set TypingSpeed 60ms
Set Framerate 30
Set CursorBlink false

Env TZ "UTC"
Env LANG "C.UTF-8"
Env PS1 "$ "
Env HOME "/tmp/demo-home"

Hide
Type "cd /tmp/fixture && clear && tfm"
Enter
Wait+Screen@15s /README\.md/
Show

Sleep 1s
Down@200ms 3
Tab
Down@200ms 2
Wait+Screen /src/
Screenshot docs/img/panels-dark.png
Enter
Sleep 1500ms
Escape
Type "q"
Sleep 500ms
```

Ожидание построено на `Wait+Screen`, то есть на событии на экране. Паузы `Sleep` в tape управляют только темпом показа. Для светлой темы нужен второй tape с темой `Catppuccin Latte` и другими именами файлов; имя темы берите из `vhs themes`. Клавиши `q` в двухпанельном менеджере может не быть: если выход только по F10, сцену выхода уберите или запишите через tmux. Приведённый tape создаёт только `panels-dark.png`; файл `panels-light.png` из шапки README должен создавать второй tape.

### Workflow

`.github/workflows/demo.yml`:

```yaml
name: demo
on:
  workflow_dispatch:
  push:
    tags: ['v*']
permissions:
  contents: read
jobs:
  record:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7          # pin to SHA in real use
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo build --release --locked
      - run: |
          sudo apt-get update
          sudo apt-get install -y fonts-jetbrains-mono gifsicle
          fc-cache -f && fc-match "JetBrains Mono"
          sudo install target/release/tfm /usr/local/bin/
          bash demo/fixture.sh
      - uses: charmbracelet/vhs-action@v3
        with:
          version: v2.0.1
          path: demo/demo.tape
      - run: gifsicle -O3 --lossy=40 --colors 256 -o docs/img/demo.gif docs/img/demo.gif
      - uses: actions/upload-artifact@v7
        with:
          name: demo-media
          path: docs/img/
  publish:
    needs: record
    runs-on: ubuntu-24.04
    permissions:
      contents: write
      pull-requests: write
    steps:
      - uses: actions/checkout@v7
      - uses: actions/download-artifact@v8   # major version NOT verified
        with: { name: demo-media, path: docs/img }
      - uses: peter-evans/create-pull-request@v8
        with:
          branch: bot/demo-media
          commit-message: 'docs: refresh demo media'
          title: 'docs: refresh demo media'
```

Перед использованием: закрепите actions по полному SHA ([secure use](https://docs.github.com/en/actions/reference/security/secure-use)); проверьте наличие пакета `fonts-jetbrains-mono` и major версию `download-artifact`. Ещё одно сомнение составителя отчёта, не проверенное по источнику: при запуске по tag checkout находится вне ветки, и `create-pull-request`, вероятно, потребует параметр `base`. vhs-action сам скачивает **последнюю** версию ffmpeg ([dependencies.ts](https://github.com/charmbracelet/vhs-action/blob/main/src/dependencies.ts)), поэтому результат не полностью воспроизводим.

### Запасной путь для F1–F12

```bash
asciinema rec --headless --window-size 120x32 --overwrite \
  -c 'bash demo/drive.sh' demo.cast
# drive.sh: tmux new-session -d -x 120 -y 32 tfm; a background job sends
# tmux send-keys F3 / Tab / q; foreground runs `tmux attach`
agg --theme github-dark --font-family "JetBrains Mono" --font-size 16 \
    --fps-cap 15 --idle-time-limit 2 demo.cast docs/img/demo-dark.gif
agg --theme github-light --font-family "JetBrains Mono" --font-size 16 \
    --fps-cap 15 --idle-time-limit 2 demo.cast docs/img/demo-light.gif
```

Одна запись, отрисованная дважды, даёт одинаковое содержимое для тёмной и светлой темы ([agg usage](https://docs.asciinema.org/manual/agg/usage/)). Для статичных PNG этот путь не подходит: agg выдаёт GIF.

### Повторяемость и приватность

Задайте `TZ=UTC`, фиксированные даты файлов, отдельный `HOME`. Свободное место на диске, имя пользователя и host скрывайте специальным демонстрационным режимом программы, иначе каждый прогон будет другим и на снимке окажутся личные данные. Побайтно сравнивать GIF бессмысленно: сравнивайте текстовый вывод `demo.txt`. Обновляйте файлы при release tags, а не на каждый push.

### Ограничения GitHub

- Вложения: изображения и GIF до 10 МБ; видео до 10 МБ на бесплатном плане и до 100 МБ на платном (с дополнительными условиями) ([attaching files](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files)). WebP в списке типов вложений не назван, хотя atuin отдаёт WebP с внешнего host.
- Repository: предупреждение после 50 МиБ, запрет после 100 МиБ ([large files](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)). Каждый новый GIF в `main` остаётся в истории навсегда.
- Внешние картинки идут через proxy Camo и кешируются ([anonymized URLs](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/about-anonymized-urls)).
- Из HTML удаляются `script`, стили, `class`, `id` ([github/markup](https://github.com/github/markup#github-markup)).
- Анимированный SVG спорен: документация GitHub говорит, что SVG не поддерживают анимацию при просмотре файлов ([docs](https://docs.github.com/en/repositories/working-with-files/using-files/working-with-non-code-files)), стандарт SVG 2 разрешает декларативную анимацию в `<img>` ([W3C](https://www.w3.org/TR/SVG2/conform.html)), сторонние авторы расходятся. fd использует такой SVG. Проверьте на своей странице.
- Видео в README проще всего загрузить как вложение через веб-интерфейс; автоматизировать это нельзя (вывод из записки, не из документации). MP4 из файлов repository сам не воспроизводится (там же).

Где хранить: сначала `docs/img/` с относительными путями — работает в fork и ветках. Orphan-ветка `assets` не раздувает историю, но абсолютный адрес в fork продолжит указывать на upstream. Release assets отдаются как вложение `application/octet-stream`; показ их в `<img>` не проверен.

Уменьшение размера: `gifsicle -O3 --lossy=40 --colors 128 in.gif -o out.gif` ([man page](https://github.com/kohler/gifsicle/blob/master/gifsicle.1)); для TUI с плоскими цветами помогает отключение dithering.

## 7. Графики и «живые» цифры

### Что обновляется само

Downloads и состояние CI не требуют своего workflow:

```markdown
![CI](https://img.shields.io/github/actions/workflow/status/OWNER/REPO/ci.yml?branch=main)
![release](https://img.shields.io/github/v/release/OWNER/REPO)
![downloads](https://img.shields.io/github/downloads/OWNER/REPO/total)
![coverage](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FOWNER%2FREPO%2Fbadges%2Fcoverage.json)
```

Для своих чисел shields принимает JSON с `schemaVersion`, `label`, `message` ([endpoint badge](https://shields.io/badges/endpoint-badge)). Workflow ниже считает coverage, число тестов и размер binary и публикует JSON в отдельную ветку. Он не проверен; путь `.data[0].totals.lines.percent` взят по памяти, а подсчёт через `cargo test -- --list` не включает doc tests.

```yaml
name: metrics
on: { push: { branches: [main] } }
permissions: { contents: read }
jobs:
  metrics:
    runs-on: ubuntu-24.04
    permissions: { contents: write }
    concurrency: metrics
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with: { components: llvm-tools-preview }
      - uses: taiki-e/install-action@v2
        with: { tool: 'cargo-llvm-cov,cargo-nextest' }
      - name: Collect
        run: |
          set -euo pipefail
          mkdir -p out
          badge(){ jq -n --arg l "$1" --arg m "$2" --arg c "$3" '{schemaVersion:1,label:$l,message:$m,color:$c}' > "out/$4.json"; }
          # coverage
          cargo llvm-cov --json --summary-only --output-path cov.json
          badge coverage "$(jq -r '.data[0].totals.lines.percent|floor' cov.json)%" blue coverage
          # test count
          n=$(cargo test --locked -- --list --format terse 2>/dev/null | grep -c ': test$')
          badge tests "$n" blue tests
          # binary size
          cargo build --release --locked
          s=$(stat -c %s target/release/tfm)
          badge "binary (linux x86_64)" "$(numfmt --to=iec-i --suffix=B "$s")" informational size
      - name: Publish to orphan branch
        env: { GH_TOKEN: '${{ github.token }}' }
        run: |
          cd out && git init -q -b badges && git add .
          git -c user.name=github-actions -c user.email=github-actions@users.noreply.github.com commit -qm metrics
          git push -qf "https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git" badges
```

`git push -f` здесь намеренно переписывает ветку `badges` одним commit-ом: не называйте так ветку, в которой есть что-то ценное. Badges по raw URL работают только в публичном repository.

### Графики

GitHub отображает `mermaid` ([docs](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams)); `xychart-beta` отображался по стороннему тесту ([boringutils](https://boringutils.com/guides/charts-in-github-readme)). Вне средств с JavaScript виден исходный код. Числа ниже выдуманы для примера синтаксиса и не относятся к программе:

```mermaid
xychart-beta
    title "Example only: startup time, ms"
    x-axis ["v0.1", "v0.2", "v0.3"]
    y-axis "ms" 0 --> 20
    bar [12, 9, 7]
```

Для управления стилем и двумя темами CI может строить `chart-dark.svg` и `chart-light.svg` из `metrics.json` (например, matplotlib с `svg.fonttype='path'` или Rust `plotters`) и показывать их через `<picture>`; готового проверенного script нет.

### Производительность

Измеряйте hyperfine ([README](https://github.com/sharkdp/hyperfine)) и рядом с каждым числом указывайте: CPU или runner, OS, версию и commit, набор данных, тёплый или холодный cache, число прогонов, среднее ± σ, script. Главные числа README получайте на названной машине; CI используйте для тенденций. FAQ Criterion не советует benchmark в облачном CI из-за шума ([FAQ](https://github.com/criterion-rs/criterion.rs/blob/master/book/src/faq.md)).

Workflow (не проверен; `--version` измеряет только запуск процесса — так и подпишите; имена полей JSON у hyperfine 2.0 надо проверить; ветка `gh-pages` должна существовать):

```yaml
name: bench
on: { push: { branches: [main] } }
permissions: { contents: write }
concurrency: bench
jobs:
  bench:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
      - uses: taiki-e/install-action@v2
        with: { tool: hyperfine }
      - run: cargo build --release --locked
      - run: |
          hyperfine -N --warmup 10 --runs 200 --export-markdown startup.md \
            --export-json startup.json 'target/release/tfm --version'
          jq '[.results[] | {name:"startup", unit:"ms", value:(.mean*1000), range:(.stddev*1000|tostring)}]' startup.json > bench.json
          { cat startup.md; echo; lscpu | grep 'Model name'; rustc -V; } >> "$GITHUB_STEP_SUMMARY"
      - uses: benchmark-action/github-action-benchmark@v1
        with:
          tool: customSmallerIsBetter
          output-file-path: bench.json
          github-token: ${{ secrets.GITHUB_TOKEN }}
          auto-push: true
          alert-threshold: '150%'
          comment-on-alert: true
```

Подробности входов — в [github-action-benchmark](https://github.com/benchmark-action/github-action-benchmark).

### История downloads и безопасность публикации

shields показывает только сумму. Для графика истории запускайте по расписанию `gh api repos/$GITHUB_REPOSITORY/releases --paginate -q '.[].assets[] | [.name,.download_count] | @tsv'` и дописывайте CSV с датой (не проверено; [releases API](https://docs.github.com/en/rest/releases/releases)). В fork расписания по default отключены. Pull request из fork получает токен только на чтение ([events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)); не используйте `pull_request_target`. Защищённая `main` отклонит прямой push от bot — используйте отдельную ветку данных или pull request. Для upstream ограничивайте jobs публикации условием `if: github.repository == 'OWNER/REPO'`.

## 8. История release и release notes для `[+]`, `[-]`, `[!]`

### Два источника с разными ролями

Keep a Changelog советует писать для людей, держать раздел `Unreleased`, ставить даты и не выдавать log commit-ов за changelog ([1.1.0](https://keepachangelog.com/en/1.1.0/)). git-cliff же строит текст из commit messages и не переводит его. Поэтому: **`CHANGELOG.md` и `CHANGELOG.ru.md` пишутся руками и являются источником истины; git-cliff даёт черновик и свёрнутый список commit-ов.** Не запускайте `git-cliff -o CHANGELOG.md`: он перезапишет файл без переключателя и переводов.

Соответствие: `[!]` — важное, выводится первым (не означает несовместимость и не повышает major); `[+]` — добавлено; `[-]` — исправлено или удалено (два типа в одном префиксе автоматически не разделить). Номер версии выбирает человек; в ветке 0.y.z по [SemVer](https://semver.org/) меняться может всё.

`release-please` не подходит: он ждёт Conventional Commits ([README](https://github.com/googleapis/release-please#readme)). Встроенные notes GitHub группируют pull requests по labels, а не по префиксам ([docs](https://docs.github.com/en/repositories/releasing-projects-on-github/automatically-generated-release-notes)).

### `cliff.toml`

Проверены только разбор TOML и регулярные выражения (средствами Python); git-cliff **не запускался**. Ключи описаны в [документации](https://git-cliff.org/docs/configuration/git).

```toml
[changelog]
header = "# Changelog\n\n"
body = """
{% if version %}\
## [{{ version | trim_start_matches(pat="v") }}] - {{ timestamp | date(format="%Y-%m-%d") }}
{% else %}\
## [Unreleased]
{% endif %}\
{% for group, commits in commits | group_by(attribute="group") %}
### {{ group | striptags | trim }}
{% for commit in commits %}\
- {{ commit.message | split(pat="\n") | first | trim_start_matches(pat="[!]") | trim_start_matches(pat="[+]") | trim_start_matches(pat="[-]") | trim | upper_first }} ({{ commit.id | truncate(length=7, end="") }})
{% endfor %}\
{% endfor %}
"""
trim = true

[git]
conventional_commits = false
filter_unconventional = false
split_commits = false
commit_parsers = [
  { message = '^\[!\]', group = "<!-- 0 -->Important changes" },
  { message = '^\[\+\]', group = "<!-- 1 -->Added" },
  { message = '^\[-\]',  group = "<!-- 2 -->Fixed and removed" },
  { message = '^Merge ', skip = true },
  { message = '.*',      group = "<!-- 3 -->Other" },
]
filter_commits = false
tag_pattern = "v[0-9].*"
sort_commits = "oldest"
```

Черновик перед release: `git-cliff --unreleased`. Если в одном commit несколько строк с префиксами, рассмотрите `split_commits = true`.

### Script сборки двуязычного тела release

`scripts/release_notes.sh`. Составлен для этого отчёта; локально проверены два случая на macOS: существующая версия и отсутствующая (код ошибки 1). На runner Ubuntu не запускался.

```bash
#!/usr/bin/env bash
# Usage: notes.sh v1.2.3  -> RELEASE_NOTES.md (English, then Russian folded)
set -euo pipefail
v=${1#v}
section() {
  awk -v v="$v" '
    index($0, "## [" v "]") == 1 { on = 1; next }
    on && /^## / { exit }
    on && !/^<!--/ { print }
  ' "$1"
}
en=$(section CHANGELOG.md)
ru=$(section CHANGELOG.ru.md)
[ -n "$en" ] && [ -n "$ru" ] || { echo "no section for $v in both changelogs" >&2; exit 1; }
printf '%s\n\n<details lang="ru">\n<summary>На русском</summary>\n\n%s\n\n</details>\n' "$en" "$ru" > RELEASE_NOTES.md
```

### Workflow

Не проверен. Это release без binaries: исходный архив, контрольная сумма, attestation.

```yaml
name: release
on:
  push:
    tags: ["v*"]
permissions:
  contents: write
  id-token: write
  attestations: write
jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - uses: orhun/git-cliff-action@v4
        with:
          config: cliff.toml
          args: --latest --strip header
        env:
          OUTPUT: COMMITS.md
          GITHUB_REPO: ${{ github.repository }}
      - name: Bilingual release notes
        run: |
          bash scripts/release_notes.sh "$GITHUB_REF_NAME"
          { printf '\n<details>\n<summary>Commits / Список commit-ов</summary>\n\n'
            cat COMMITS.md
            printf '\n</details>\n'; } >> RELEASE_NOTES.md
      - name: Source archive and checksum
        run: |
          git archive --format=tar.gz --prefix="src-$GITHUB_REF_NAME/" -o "source-$GITHUB_REF_NAME.tar.gz" "$GITHUB_REF_NAME"
          sha256sum "source-$GITHUB_REF_NAME.tar.gz" > sha256.sum
      - uses: actions/attest@v4
        with:
          subject-path: "source-*.tar.gz"
      - name: Publish
        env:
          GH_TOKEN: ${{ github.token }}
        run: gh release create "$GITHUB_REF_NAME" source-*.tar.gz sha256.sum --verify-tag --title "$GITHUB_REF_NAME" --notes-file RELEASE_NOTES.md
```

`fetch-depth: 0` обязателен, иначе changelog может быть пустым ([git-cliff-action](https://github.com/orhun/git-cliff-action#readme)). Actions закрепите по SHA.

### Binaries, подпись, каналы установки

- [`dist`](https://github.com/axodotdev/cargo-dist#readme) собирает архивы и installers и создаёт свой `release.yml`; не держите два workflow с этим именем. Attestations в нём выключены, пока не задано `github-attestations = true` ([docs](https://axodotdev.github.io/cargo-dist/book/supplychain-security/attestations/github.html)). Поддержки `.dmg` и notarisation в его справочнике config не найдено.
- macOS: программа с Developer ID должна пройти notarisation: сертификат Developer ID, Hardened Runtime, secure timestamp, `notarytool`, затем `stapler` для `.dmg` ([Apple](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)). Это требует платной учётной записи разработчика.
- Проверка пользователем: `gh attestation verify PATH -R OWNER/REPO` ([docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations)). С [immutable releases](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) все файлы загружаются до публикации.
- Для fork реальны: GitHub Release, свой Homebrew tap (`homebrew-…`), [cargo-binstall](https://github.com/cargo-bins/cargo-binstall/blob/main/SUPPORT.md), свой Scoop bucket, `cargo install --git`. Официальный Homebrew требует известности и игнорирует метрики fork ([policy](https://docs.brew.sh/Package-Acceptance-Policy)); Scoop main — от 500 звёзд и 150 forks ([criteria](https://github.com/ScoopInstaller/Scoop/wiki/Criteria-for-including-apps-in-the-main-bucket)).

История release на странице: ссылка на Releases и в README не больше 3–5 пунктов о последней версии с датой (авторитетного стандарта нет).

## 9. Остальное «как у лучших»

| Приоритет   | Что                                                                                                                                                                                                                                                                                                                                                                                                       | Замечание                                                                                                                                                      |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| обязательно | LICENSE с сохранением copyright upstream                                                                                                                                                                                                                                                                                                                                                                  | первое условие fork                                                                                                                                            |
| обязательно | описание, topics, снимок, установка                                                                                                                                                                                                                                                                                                                                                                       | видно сразу                                                                                                                                                    |
| обязательно | `SECURITY.md`                                                                                                                                                                                                                                                                                                                                                                                             | программа даёт AI agent файловые операции через MCP                                                                                                            |
| обязательно | CI с тестами и проверка переводов                                                                                                                                                                                                                                                                                                                                                                         | основа доверия к badges                                                                                                                                        |
| обязательно | CHANGELOG на двух языках, tags, GitHub Releases                                                                                                                                                                                                                                                                                                                                                           | история версий                                                                                                                                                 |
| желательно  | CONTRIBUTING, CODE_OF_CONDUCT, issue forms, PR template                                                                                                                                                                                                                                                                                                                                                   | [community profile](https://docs.github.com/en/communities/setting-up-your-project-for-healthy-contributions/about-community-profiles-for-public-repositories) |
| желательно  | social preview 1280×640                                                                                                                                                                                                                                                                                                                                                                                   | влияние не измерено                                                                                                                                            |
| желательно  | `sha256.sum` и attestations                                                                                                                                                                                                                                                                                                                                                                               | только public repository на бесплатном плане                                                                                                                   |
| желательно  | быстрый первый ответ человека на pull request                                                                                                                                                                                                                                                                                                                                                             | корреляция с удержанием новичков                                                                                                                               |
| желательно  | roadmap одной закреплённой issue                                                                                                                                                                                                                                                                                                                                                                          | закрепить можно до трёх ([docs](https://docs.github.com/en/issues/tracking-your-work-with-issues/administering-issues/pinning-an-issue-to-your-repository))    |
| по желанию  | сайт на mdBook                                                                                                                                                                                                                                                                                                                                                                                            | когда README перерастёт себя                                                                                                                                   |
| по желанию  | [Best Practices badge](https://www.bestpractices.dev/en), [OpenSSF Scorecard](https://github.com/ossf/scorecard-action#readme)                                                                                                                                                                                                                                                                            | Scorecard action не работает в fork                                                                                                                            |
| по желанию  | [FUNDING.yml](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/displaying-a-sponsor-button-in-your-repository), [CITATION.cff](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-citation-files), [all-contributors](https://allcontributors.org/en/overview/) | не добавлять в fork без согласия владельца upstream                                                                                                            |

### Что отличается в fork

- Fork имеет свои issues, Actions, tags и releases, но на странице показан upstream ([about forks](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/working-with-forks/about-forks)).
- Scheduled workflows по default отключены ([events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)); остальные Actions, возможно, придётся включить один раз (не подтверждено).
- Issues, судя по наблюдению, выключены по default: у 100 новейших forks одного популярного проекта их не было ни у кого ([API](https://api.github.com/repos/orhun/git-cliff/forks?sort=newest&per_page=100)). Это не документированное правило.
- Forks не видны в поиске repository без `fork:true` ([docs](https://docs.github.com/en/search-github/searching-on-github/searching-in-forks)).
- Commits в fork не идут в график вклада ([docs](https://docs.github.com/en/account-and-profile/reference/profile-contributions-reference)).
- Badges, скопированные у upstream, показывают состояние upstream; свои badges не должны попадать в pull request для upstream.

Release infrastructure, брендинг README и tokens принадлежат владельцу проекта. Держите их в отдельных ветках и до предложения в upstream согласуйте. Двуязычие тоже стоит предложить отдельным pull request: это постоянная обязанность для всех будущих авторов.

## 10. Чего не делать

- Не ставить баннер, список или оглавление перед снимком программы.
- Не собирать стену badges; badges чата и социальных сетей без аудитории не нужны.
- Не публиковать тяжёлые GIF и огромные PNG, показанные в маленьком размере.
- Не писать alt «demo» или «screenshot» и не называть PNG «gif».
- Не показывать одну светлую или тёмную картинку там, где она сливается с фоном.
- Не хранить изображения на чужом host, который может исчезнуть.
- Не публиковать числа без команды, машины, версий и даты.
- Не добавлять график истории звёзд: для fork он бессмыслен, а в 2026 году такие вставки ломались из-за ограничения API и теперь требуют token ([star-history](https://www.star-history.com/blog/github-stargazer-api-restriction)).
- Не покупать звёзды.
- Не обозначать языки флагами и не смешивать языки в одном README.
- Не публиковать русский раздел без проверки расхождения и английский release без русского, если обещаны оба языка.
- Не обещать в разделе MCP защиту и подтверждения, которых нет в программе.
- Не показывать на снимках личные пути, имя пользователя и host.
- Не начинать новый сайт на Material for MkDocs.

## 11. Не подтверждено

### Не запускалось

- `demo.tape`, `fixture.sh`, `demo.yml`, путь asciinema + agg + tmux (сам `drive.sh` не написан), freeze, команды оптимизации изображений.
- Workflows `metrics`, `bench`, `release`; `cliff.toml` в самом git-cliff; workflow `docs-i18n` и lychee на GitHub.
- Script сборки release notes на Ubuntu.
- Поведение `<source media="(prefers-reduced-motion: reduce)">` на GitHub.
- Ни одна страница не открывалась в браузере; изображения глазами не проверялись; Borg Commander и FileView не испытывались.

### Не подтверждено первичным источником

- Ограничение описания в 350 знаков; правило о topics только из латиницы применительно к кириллице не проверялось.
- Конец поддержки Material for MkDocs: записка о release видела дату в фрагменте поиска, записка о двуязычии ссылается на объявление авторов.
- Цифры CodSpeed; рост времени первого ответа с 8,1 до 11,1 часа ([arXiv 2612.28893](https://arxiv.org/html/2612.28893), пересказ, не открывался); не использовать.
- Утверждение «руководство для участников есть лишь у 5,5 % repository» не найдено в источнике; не использовать.
- Перевод 6 459 знаков примерно в 900–1 000 слов — оценка.
- Поддержка `foreignObject` и встроенных шрифтов в SVG — по сообщениям сообщества.
- Значения `dist` о поддерживающей его компании, notarisation bare binary и `.zip` (общие знания, не из прочитанного текста).

### Расхождения между записками

| Расхождение                                                                                                                         | Как решено здесь                      |
| ----------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| `actions/checkout`: записка о записи терминала и о двуязычии называет v7.0.1, workflow release в записке о release использует v6    | в отчёте v7                           |
| Changelog: записка о release предлагает генерировать `CHANGELOG.md` через git-cliff, записка о двуязычии — писать вручную два файла | ручные файлы, git-cliff для черновика |
| Анимация SVG: документация GitHub против SVG 2 и сторонних тестов                                                                   | не решено, проверять на странице      |
| Размер README atuin: 155 строк и 8 998 байт против 154 и 8 997                                                                      | способ подсчёта, несущественно        |
| Release и звёзды: 3,1 % и 1,2 % (версия 2018) против 3,2 % и 1,4 % (версия 2016) одних авторов                                      | приведена версия 2018                 |
| GIF или WebP: образцы хвалят WebP, рецепт записи выбирает GIF, в списке вложений GitHub WebP нет                                    | GIF или PNG, WebP после проверки      |
| График звёзд: eza встраивает его, записка о release сообщает о поломке и последующем исправлении через token                        | не добавлять                          |

## Выводы

Главный резерв для этой программы — не украшения, а проверяемость: настоящие панели, созданные из того же commit, числа со script, явные границы действий AI agent и два языка, расхождение которых останавливает CI. Именно это редко встречается вместе у изученных образцов, и именно это не требует известности, на которой держатся минималистичные страницы alacritty и ghostty.

Порядок работы: сначала статичные снимки, описание, установка и раздел MCP; затем проверка переводов и release; графики и benchmark — когда есть что измерять. Для fork всё оформление остаётся отдельной веткой, а в upstream уходят небольшие самостоятельные предложения.

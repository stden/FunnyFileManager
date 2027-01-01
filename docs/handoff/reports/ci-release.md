<!-- Purpose: Report handed over with the review branches. -->

# Автосборка и release: отчёт по ветке `ci/release`

Рабочая копия: `FunnyFileManager-release`. Push не выполнялся, на GitHub ничего
не менялось.

## Commit-ы (`git log --oneline main..HEAD`)

```text
447b712 [+] Describe how releases are made
0779b0d [+] Build and release with GitHub Actions
96720e6 [+] Add scripts that pack and publish releases
```

Все подписаны (`%G?` = `G`), строк `Co-Authored-By` — 0.

Сначала мои commit получили чужие сообщения: каталог `scratchpad/msg`
оказался общим для агентов сессии, и агент страницы проекта переписал файлы
перед моим commit. Сообщения переписаны из отдельного каталога по способу из
`quality-rules.md`, `git diff` между старым и новым концом ветки пуст. Ветка
`docs/project-page` на момент проверки имела свои верные сообщения; другим
агентам стоит не пользоваться общими именами файлов в `scratchpad`.

После предупреждения об общем временном каталоге тела всех commit
сверены с их файлами: каждое описывает свой commit. Позже commit с изменением
`Cargo.toml` убран, оставшиеся три перенесены заново и проверены ещё раз.

## Что создано

- `.github/workflows/build.yml` — на push в `main` и по `workflow_call`.
  Отдельный файл, чтобы release собирался теми же шагами, что и каждый push.
  Задания: один `Cargo.lock` на прогон; Linux x86_64 и arm64 (`ubuntu-24.04`,
  `ubuntu-24.04-arm` — метки, известные `actionlint`), Windows x86_64,
  macOS universal (`macos-26`, `lipo`). Artifacts хранятся 14 дней.
- `.github/workflows/release.yml` — tag `v*` публикует release, ручной запуск:
  `build-only` (по умолчанию) или `draft`. Право `contents: write` только у
  задания публикации.
- `scripts/release_version.sh`, `package_release.sh`, `package_macos.sh`,
  `macos_keychain.sh`, `publish_release.sh`; тесты
  `scripts/tests/test_release_scripts.py`, `test_release_signing.py`.
- `Cargo.toml` не меняется: статический OpenSSL включается параметром
  `--features ssh2/vendored-openssl` в `build.yml`.
- `docs/RELEASING.md`, `docs/RELEASING.ru.md`, `docs/release-notes/0.1.0.md`.
- Описание будущего pull request: `pr-descriptions/ci-release.md`.

Решения, принятые по ходу:

- Версии сейчас не согласованы: `ffm` 0.1.0, `ffm-mcp` 0.2.0. Tag сверяется с
  версией `ffm`; версия `ffm-mcp` независима и указывается в тексте release.
- Без `ssh2/vendored-openssl` программа для macOS зависела бы от OpenSSL из
  Homebrew. Обратная сторона передачи feature в командной строке: `openssl-src`
  не записывается в `Cargo.lock` (проверено: сборка с `--locked` проходит, в
  lock-файле его нет), поэтому пересборка может взять более новый OpenSSL.
- Текст release: файл `docs/release-notes/<version>.md` (разделы `English` и
  `Русский`), приписка на двух языках, затем список изменений от GitHub. Без
  файла публикация завершается ошибкой ещё до сборки (для tag и `draft`).
- Частично заданные секреты Apple — ошибка; отсутствие всех — сборка с
  суффиксом `-unsigned`.
- Файлы release собраны с features по умолчанию: без `s3` и без движка Colorer.

## Что проверено

| Проверка                                                                                       | Итог                                                                                                        |
| ---------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `actionlint`                                                                                   | без замечаний                                                                                               |
| `shellcheck -S warning scripts/*.sh`                                                           | без замечаний                                                                                               |
| `python3 -m unittest` для двух новых файлов тестов                                             | 15 тестов, успешно                                                                                          |
| `python3 ffm.py lint clippy` (матрица features и архитектурные правила)                        | успешно; запускался, когда feature ещё была объявлена в `Cargo.toml`, сейчас `Cargo.toml` как в `main`      |
| `lint fmt`, `complexity`, `duplication`, `markdown`                                            | успешно                                                                                                     |
| Все `scripts/tests` на ветке и на чистой `main`                                                | 504 и 489 тестов; на обеих 26 failures и 3 errors, набор упавших тестов одинаков (macOS), новые 15 проходят |
| Release-сборка `aarch64-apple-darwin`, в том числе `--locked --features ssh2/vendored-openssl` | `ffm` 17 089 504 байта, `ffm-mcp` 11 447 744 байта; minOS 11.0; только системные библиотеки                 |
| `package_macos.sh` без подписи на этих файлах                                                  | dmg подключён через `hdiutil`, содержимое верное, `ffm-mcp --version` работает, образ отключён              |
| Правила теста на личные данные, повторённые на Python по новым файлам                          | совпадений нет                                                                                              |

Release-сборка выполнена на macOS 27 (arm64). После проверок выполнен
`cargo clean` в этой рабочей копии.

## Что не проверено

- Workflow ни разу не запускались на GitHub; сборки для Linux, Windows и macOS
  x86_64 (включая компиляцию OpenSSL для них) не проверены.
- Подпись, нотаризация, импорт сертификата: проверены только с подставными
  программами.
- `yamllint`, `typos`, `ruff`, `mypy`, покрытие — локально нет этих программ.
  Строк рабочего кода Rust не добавлено.
- Сам тест `private_data_lint_test` не запускался (не хватало места на диске).
- Длительность заданий и достаточность `timeout-minutes`.

## Замечания

- В репозитории нет файла `LICENSE`, хотя в `Cargo.toml` указано `MIT`. Без него
  распространять готовые программы некорректно. Упаковка включит `LICENSE*`,
  когда он появится.
- `build.yml` запускается на каждый push в `main`; в закрытом репозитории минута
  задания для macOS стоит примерно как десять минут Linux (по странице цен
  GitHub: $0.062 против $0.006).
- `lint markdown`, `complexity` и `duplication` сначала запускались на ещё не
  отслеживаемых файлах и новых не видели; после commit `markdown` нашёл
  невыровненные таблицы в обоих RELEASING, они исправлены, все проверки повторены.
- Windows: подписи кода нет, нужен Visual C++ Redistributable.

## Что нужно от владельца

### Apple Developer

1. Создать сертификат **Developer ID Application** (может Account Holder):
   Xcode → Settings → Accounts → Manage Certificates.
2. Экспортировать его вместе с закрытым ключом в `.p12` с паролем.
3. App Store Connect → Users and Access → Integrations → Team Keys: ключ с
   доступом **Developer**; записать Key ID и Issuer ID, скачать `.p8`.
4. Узнать Team ID (Membership details).

### Secrets и variables

Secrets: `APPLE_DEVELOPER_ID_P12_BASE64`, `APPLE_DEVELOPER_ID_P12_PASSWORD`,
`APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID`, `APPLE_API_KEY_P8_BASE64`.

Variables (все необязательные): `APPLE_TEAM_ID`, `APPLE_SIGNING_IDENTITY`,
`APPLE_BUNDLE_ID`.

Команды `gh secret set` и `gh variable set` — в `docs/RELEASING.ru.md`.

### Fork

- Открыть вкладку **Actions** и включить workflow.
- Ручной запуск появится, когда `release.yml` окажется в основной ветке.
- Если fork приватный, минуты GitHub Actions платные сверх квоты, а macOS
  расходует её быстрее Linux; доступность `ubuntu-24.04-arm` для приватного
  репозитория на своём тарифе нужно проверить первым запуском.

### Решения

- Bundle id: по умолчанию `io.github.<owner>.funnyfilemanager`, программам
  добавляются `.ffm` и `.ffm-mcp`.
- Нужен ли `.pkg` (устанавливает в `/usr/local/bin` сам и позволяет прикрепить
  результат нотаризации, но требует ещё сертификата Developer ID Installer) или
  `.app`-запускатель (открывает Terminal с `ffm`). Сейчас только dmg с
  исполняемыми файлами.
- Файл `LICENSE` с именем правообладателя.
- Включать ли feature `s3` в файлы release.

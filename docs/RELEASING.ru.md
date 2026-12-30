<!-- Purpose: How releases are built, signed and published (Russian version). -->

# Выпуск release

[English version](RELEASING.md)

`.github/workflows/build.yml` на каждый push в `main` собирает `ffm` и `ffm-mcp`
и хранит архивы 14 дней как artifacts прогона.
`.github/workflows/release.yml` собирает так же, подписывает файлы для macOS и
публикует release на GitHub.

## Как выпустить release

1. Задайте `version` в `Cargo.toml` и внесите изменение в `main` через merge. У
   MCP-сервера своя версия в `mcp/Cargo.toml`; меняйте её (и `mcp/Cargo.lock`),
   когда меняется сервер. `scripts/release_version.sh` выводит обе.
2. Напишите `docs/release-notes/<version>.md` с разделами `## English` и
   `## Русский` одного содержания и тоже внесите в `main`. В тексте release
   будет этот файл, затем короткая приписка на двух языках, затем список
   изменений, который составляет GitHub (на английском). Без этого файла
   публикация завершится ошибкой.
3. Поставьте tag на этот commit и отправьте его:

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

4. Workflow проверяет, что tag равен `v` + версия из `Cargo.toml`, создаёт один
   `Cargo.lock`, собирает, подписывает, отправляет на нотаризацию и публикует.
   Версия с `-` (например, `0.2.0-rc.1`) публикуется как pre-release.

Чтобы проверить без tag, запустите **Actions → Release → Run workflow** (файл
workflow должен быть в основной ветке):

| Режим        | Результат                                                           |
| ------------ | ------------------------------------------------------------------- |
| `build-only` | Подписанные файлы в artifacts прогона, ничего не публикуется        |
| `draft`      | Черновик release; его tag появится после нажатия **Publish** на нём |

Существующий release никогда не перезаписывается. Если запуск по tag находит
черновик с этим tag, он завершается ошибкой: сначала опубликуйте или удалите
черновик.

## Что входит в release

| Файл                       | Содержимое                                         |
| -------------------------- | -------------------------------------------------- |
| `…-linux-x86_64.tar.gz`    | Linux x86_64, собрано на Ubuntu 24.04 (glibc 2.39) |
| `…-linux-aarch64.tar.gz`   | Linux arm64, собрано на Ubuntu 24.04 (glibc 2.39)  |
| `…-macos-universal.dmg`    | Apple silicon и Intel, macOS 11 или новее          |
| `…-macos-universal.tar.gz` | Те же две программы без образа диска               |
| `…-windows-x86_64.zip`     | Windows x86_64                                     |
| `…-Cargo.lock`             | Версии зависимостей, из которых собраны файлы      |
| `SHA256SUMS`               | Контрольные суммы перечисленных файлов             |

В каждом архиве — `ffm`, `ffm-mcp`, `README.md` и файлы `LICENSE*` из
репозитория, если они есть.

Чтобы пересобрать release, перейдите на его tag, скопируйте приложенный lock-файл
в `Cargo.lock` и выполните:

```bash
cargo build --release --locked --features ssh2/vendored-openssl --bin ffm
cargo build --release --locked --manifest-path mcp/Cargo.toml --bin ffm-mcp
```

С feature `ssh2/vendored-openssl` OpenSSL (нужен для SFTP в Linux и macOS)
компилируется внутрь `ffm`, поэтому программа не зависит от копии, установленной
на компьютере. Для macOS она включена в `Cargo.toml`, флаг там не нужен, а
версия `openssl-src` записана в lock-файл для всех систем. Файлы release собраны без движка Colorer (редактор использует
встроенную подсветку) и без feature `s3`.

## Windows

Файлы для Windows **не подписаны**: SmartScreen может предупредить при первом
запуске (**More info → Run anyway**). Программам нужен Microsoft Visual C++
Redistributable.

## Подпись и нотаризация для macOS

Без секретов Apple workflow всё равно завершается успешно, добавляет к именам
файлов macOS суффикс `-unsigned` и пишет об этом в сводке прогона. Если задана
только часть секретов, он завершается ошибкой.

### Что получить у Apple

1. **Сертификат Developer ID Application** (создать его может Account Holder).
   В Xcode: **Settings → Accounts → Manage Certificates → + → Developer ID
   Application**. Либо создайте запрос на подпись сертификата в Keychain Access
   и загрузите его на <https://developer.apple.com/account/resources/certificates>.
2. **Экспорт в `.p12`**: Keychain Access → **My Certificates** → запись
   `Developer ID Application: …` → **Export**. Задайте надёжный пароль. Запись
   должна содержать закрытый ключ.
3. **Ключ App Store Connect API**: <https://appstoreconnect.apple.com> → **Users
   and Access → Integrations → App Store Connect API → Team Keys → +**, доступ
   **Developer**. Запишите **Key ID** и **Issuer ID** и скачайте файл `.p8`
   (Apple даёт скачать его только один раз).
4. **Team ID**: <https://developer.apple.com/account> → **Membership details**.

### Secrets и variables

| Secret                            | Значение                      |
| --------------------------------- | ----------------------------- |
| `APPLE_DEVELOPER_ID_P12_BASE64`   | Файл `.p12` в base64          |
| `APPLE_DEVELOPER_ID_P12_PASSWORD` | Пароль, заданный при экспорте |
| `APPLE_API_KEY_ID`                | Key ID ключа API              |
| `APPLE_API_ISSUER_ID`             | Issuer ID                     |
| `APPLE_API_KEY_P8_BASE64`         | Файл `.p8` в base64           |

| Variable                 | Значение                                                                                          |
| ------------------------ | ------------------------------------------------------------------------------------------------- |
| `APPLE_TEAM_ID`          | Необязательная: ошибка, если сертификат принадлежит другой команде                                |
| `APPLE_SIGNING_IDENTITY` | Необязательная: нужна, только если в `.p12` несколько identity                                    |
| `APPLE_BUNDLE_ID`        | Необязательная: начало идентификаторов подписи; по умолчанию `io.github.<owner>.funnyfilemanager` |

С GitHub CLI, из каталога с этими двумя файлами (замените `OWNER/REPO`; команды
без конвейера спрашивают значение):

```bash
base64 -i developer-id.p12 | gh secret set APPLE_DEVELOPER_ID_P12_BASE64 --repo OWNER/REPO
gh secret set APPLE_DEVELOPER_ID_P12_PASSWORD --repo OWNER/REPO
gh secret set APPLE_API_KEY_ID --repo OWNER/REPO
gh secret set APPLE_API_ISSUER_ID --repo OWNER/REPO
base64 -i AuthKey_KEYID.p8 | gh secret set APPLE_API_KEY_P8_BASE64 --repo OWNER/REPO
gh variable set APPLE_TEAM_ID --repo OWNER/REPO
gh variable set APPLE_BUNDLE_ID --repo OWNER/REPO
```

Храните файлы `.p12` и `.p8` в надёжном месте вне репозитория.

### Actions в fork

`build.yml` запускается на каждый push в `main`; в закрытом репозитории минута
его задания для macOS стоит примерно как десять минут Linux.

В новом fork GitHub отключает workflow. Откройте в fork вкладку **Actions** и
подтвердите, что хотите их включить. Secrets и variables исходного репозитория в
fork не копируются.

## Как проверить скачанный образ диска

```bash
shasum -a 256 -c SHA256SUMS --ignore-missing
spctl --assess --type open --context context:primary-signature --verbose=2 FunnyFileManager-*.dmg
xcrun stapler validate FunnyFileManager-*.dmg
```

Для исправного образа выводится `accepted` и `source=Notarized Developer ID`. Для
программ внутри него:

```bash
codesign --verify --strict --verbose=2 "/Volumes/FunnyFileManager 0.2.0/ffm"
codesign --display --verbose=2 "/Volumes/FunnyFileManager 0.2.0/ffm"
```

Вторая команда показывает вашу команду в `TeamIdentifier` и `runtime` в `flags`.
К отдельному исполняемому файлу нельзя прикрепить результат нотаризации, поэтому
macOS запрашивает его у Apple при первом запуске.

## Упаковка на своём Mac

```bash
scripts/package_macos.sh target/release 0.2.0 dist
```

Подпись выполняется, если задана `MACOS_SIGN_IDENTITY`, нотаризация — если заданы
ещё `NOTARY_KEY_FILE`, `NOTARY_KEY_ID` и `NOTARY_ISSUER_ID`; см. начало сценария.

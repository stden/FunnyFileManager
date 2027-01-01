<!-- Purpose: Pull request description, English and Russian. -->

# Build and publish releases with GitHub Actions

## English

**Added.** `build.yml` builds `ffm` and `ffm-mcp` on every push to `main` (Linux
x86_64 and arm64, macOS universal, Windows x86_64) and keeps the archives as run
artifacts. `release.yml` reuses it and publishes a release for a `v*` tag, or a
draft from a manual run. The macOS files are signed and notarized when the Apple
secrets exist, and named `-unsigned` otherwise. The release text comes from
`docs/release-notes/<version>.md` in English and Russian.

**Static OpenSSL.** The release builds pass `--features ssh2/vendored-openssl`:
without it the macOS `ffm` takes OpenSSL from the build machine, and the x86_64
half of the universal binary cannot be cross-compiled from an arm64 runner.
`Cargo.toml` is unchanged, so the existing CI jobs build as before. `openssl-src`
is therefore not recorded in `Cargo.lock`.

**How to check.** `python3 -m unittest discover -s scripts/tests -p 'test_release*.py'`
(fake `gh` and Apple tools), `actionlint`, and `docs/RELEASING.md`.

**Not checked.** The workflows have not run on GitHub. Signing and notarization
with a real certificate. The Linux, Windows and macOS x86_64 builds.

## Русский

**Добавлено.** `build.yml` на каждый push в `main` собирает `ffm` и `ffm-mcp`
(Linux x86_64 и arm64, macOS universal, Windows x86_64) и хранит архивы как
artifacts прогона. `release.yml` использует его и по tag `v*` публикует release,
а из ручного запуска создаёт черновик. Файлы для macOS подписываются и проходят
нотаризацию, если заданы секреты Apple, иначе получают суффикс `-unsigned`. Текст
release берётся из `docs/release-notes/<version>.md` на английском и русском.

**Статический OpenSSL.** Сборки release передают
`--features ssh2/vendored-openssl`: без этого `ffm` для macOS берёт OpenSSL с
машины сборки, а половину x86_64 universal binary нельзя собрать на arm64
runner. `Cargo.toml` не меняется, поэтому существующие задания CI собираются как
раньше. Из-за этого `openssl-src` не записывается в `Cargo.lock`.

**Как проверить.** `python3 -m unittest discover -s scripts/tests -p 'test_release*.py'`
(подставные `gh` и программы Apple), `actionlint` и `docs/RELEASING.ru.md`.

**Не проверено.** Workflow на GitHub не запускались. Подпись и нотаризация с
настоящим сертификатом. Сборки для Linux, Windows и macOS x86_64.

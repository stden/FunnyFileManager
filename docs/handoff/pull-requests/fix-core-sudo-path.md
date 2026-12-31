<!-- Purpose: Pull request description, English and Russian. -->

# Run only root-owned package managers through sudo

## English

What was wrong: a program from a user directory could be run through `sudo`.

How it is checked: `cargo test --lib a_users_own_apt_get`; it fails before the fix.

What changed: only root-owned files that others cannot write are run through `sudo`.

Not verified: running real `sudo` and `apt-get`; `sudo` itself is still looked up on `PATH`.

## Русский

Что было не так: программа из каталога пользователя могла быть запущена через `sudo`.

Как проверяется: `cargo test --lib a_users_own_apt_get`; до исправления падает.

Что изменено: через `sudo` запускаются только файлы root, недоступные другим для записи.

Что не проверено: запуск настоящих `sudo` и `apt-get`; сам `sudo` по-прежнему ищется по `PATH`.

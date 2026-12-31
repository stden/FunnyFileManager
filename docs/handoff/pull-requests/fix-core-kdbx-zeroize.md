<!-- Purpose: Pull request description, English and Russian. -->

# Replace manual unsafe zeroing of KeePass secrets with zeroize

## English

What was wrong: hand-written `unsafe` for wiping secrets where a reviewed library exists.

How it is checked: `cargo test --test unsafe_boundary_test`; the existing `kdbx` tests check the wiping.

What changed: `zeroize` is used.

Not verified: the content of freed memory in an optimized build.

## Русский

Что было не так: ручной `unsafe` для обнуления секретов там, где есть проверенная библиотека.

Как проверяется: `cargo test --test unsafe_boundary_test`; существующие тесты `kdbx` проверяют обнуление.

Что изменено: используется `zeroize`.

Что не проверено: содержимое освобождённой памяти после оптимизирующей сборки.

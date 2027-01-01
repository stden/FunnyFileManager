<!-- Purpose: Pull request description, English and Russian. -->

# glob: a pattern star must stay a wildcard

## English

**What was wrong.** The pattern `*x` did not match the name `*ax`: the star in the pattern was first compared with the star in the name as an ordinary character and stopped working as a wildcard.

**How it is checked.** The test checks such pairs; without the fix the first assertion fails. `cargo test --locked --bins -- a_star_in_the_pattern` (run in `mcp/`).

**What changed.** A star in the pattern is now handled before characters are compared literally.

**Not verified.** Windows file names cannot contain a star; checked on macOS only.

## Русский

**Что было не так.** Образец `*x` не совпадал с именем `*ax`: звёздочка образца сначала сравнивалась с такой же звёздочкой в имени как обычный символ и переставала действовать как подстановочный знак.

**Как проверяется.** Тест проверяет такие пары; без исправления первое же утверждение не выполняется. `cargo test --locked --bins -- a_star_in_the_pattern` (из каталога `mcp/`).

**Что изменено.** Звёздочка образца теперь рассматривается раньше буквального сравнения символов.

**Что не проверено.** В Windows имя файла не может содержать звёздочку; проверено только на macOS.

<!-- Purpose: Pull request description, English and Russian. -->

# Pass file names to menu commands unchanged or refuse them

## English

What was wrong: a menu command received an altered file name.

How it is checked: `cargo test --lib -- the_shell_receives_the_selected_name a_name_that_is_not_unicode`; they fail before the fix.

What changed: the name is passed unchanged; a name that is not Unicode is refused with an error.

Not verified: the Windows build and test were not run locally.

## Русский

Что было не так: команда меню получала изменённое имя файла.

Как проверяется: `cargo test --lib -- the_shell_receives_the_selected_name a_name_that_is_not_unicode`; до исправления падают.

Что изменено: имя передаётся без изменений; имя не в Unicode отклоняется с ошибкой.

Что не проверено: сборка и тест для Windows локально не выполнялись.

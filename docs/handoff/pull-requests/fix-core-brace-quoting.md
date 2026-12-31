<!-- Purpose: Pull request description, English and Russian. -->

# Quote file names holding braces in apply commands

## English

What was wrong: the shell expanded a name with braces into other names.

How it is checked: the test `a_name_the_shell_would_brace_expand_is_quoted`; it fails before the fix.

What changed: `{` and `}` require quotes.

Not verified: running the command with a real shell.

## Русский

Что было не так: оболочка разворачивала имя с фигурными скобками в другие имена.

Как проверяется: тест `a_name_the_shell_would_brace_expand_is_quoted`; до исправления падает.

Что изменено: `{` и `}` требуют кавычек.

Что не проверено: выполнение команды настоящей оболочкой.

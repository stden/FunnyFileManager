<!-- Purpose: Pull request description, English and Russian. -->

# Keep file paths out of the PowerShell script on Windows

## English

What was wrong: a file name with a typographic quote could run PowerShell code when the file was opened.

How it is checked: the test `the_windows_launcher_never_puts_the_path_into_its_script`; it fails before the fix.

What changed: the path is passed in the `FFM_OPEN_PATH` environment variable.

Not verified: a run with real PowerShell on Windows.

## Русский

Что было не так: имя файла с типографской кавычкой могло выполнить код PowerShell при открытии файла.

Как проверяется: тест `the_windows_launcher_never_puts_the_path_into_its_script`; до исправления падает.

Что изменено: путь передаётся через переменную среды `FFM_OPEN_PATH`.

Что не проверено: запуск настоящего PowerShell на Windows.

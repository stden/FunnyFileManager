<!-- Purpose: Pull request description, English and Russian. -->

# Never zero-fill a file that replaced the checked one

## English

What was wrong: wiping could write zeros into another file placed at the checked name.

How it is checked: `cargo test --lib ops::wipe::tests::swapped`; the tests fail before the fix.

What changed: on Unix the file is opened without following links and its device and inode are compared.

Not verified: Windows is unchanged; walking nested folders while wiping still works by path.

## Русский

Что было не так: стирание могло записать нули в другой файл, подставленный под проверенное имя.

Как проверяется: `cargo test --lib ops::wipe::tests::swapped`; до исправления падают.

Что изменено: на Unix открытие без перехода по ссылке и сверка устройства и inode.

Что не проверено: Windows не изменена; обход вложенных папок при стирании по-прежнему идёт по путям.

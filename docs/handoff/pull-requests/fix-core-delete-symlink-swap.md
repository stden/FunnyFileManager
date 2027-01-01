<!-- Purpose: Pull request description, English and Russian. -->

# Delete directory trees relative to open folder handles

## English

What was wrong: recursive deletion followed a symbolic link put in place of an already listed folder and removed files outside the tree.

How it is checked: three tests in `src/ops/file/tests_delete_swapped.rs`, `cargo test --lib ops::file::tests_delete_swapped`; all three fail before the fix.

What changed: on Unix deletion goes through `openat`/`unlinkat` from a handle of the root.

Speed: removing 50,000 files in 5,000 folders (625 chains of 8 nested folders, 10 files each), debug build, 10-core Mac, load average about 9, three alternating runs: before 1.67 / 1.77 / 1.84 s (median 1.77 s), after 1.88 / 1.78 / 1.75 s (median 1.78 s). The difference is smaller than the spread between runs.

Not verified and not done: on Windows deletion still works by path, so replacing a folder with a junction (`mklink /J`) between its listing and the descent is still possible; the Windows build was not compiled locally; line coverage was not measured locally.

## Русский

Что было не так: рекурсивное удаление переходило по символической ссылке, поставленной на место уже просмотренной папки, и удаляло файлы вне дерева.

Как проверяется: три теста в `src/ops/file/tests_delete_swapped.rs`, `cargo test --lib ops::file::tests_delete_swapped`; до исправления падают все три.

Что изменено: на Unix удаление идёт через `openat`/`unlinkat` от дескриптора корня.

Скорость: удаление 50 000 файлов в 5 000 папках (625 цепочек по 8 вложенных папок, по 10 файлов в папке), debug-сборка, Mac с 10 ядрами, средняя нагрузка около 9, по три прогона вперемежку: до исправления 1,67 / 1,77 / 1,84 с (медиана 1,77 с), после 1,88 / 1,78 / 1,75 с (медиана 1,78 с). Разница меньше разброса между прогонами.

Что не проверено и не сделано: на Windows удаление по-прежнему идёт по путям, и подмена папки точкой соединения (`mklink /J`) между чтением списка и спуском в неё остаётся возможной; сборка под Windows локально не выполнялась; покрытие строк локально не измерялось.

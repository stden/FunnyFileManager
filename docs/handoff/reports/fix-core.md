<!-- Purpose: Report handed over with the review branches. -->

# Отчёт: исправления находок review в основном crate

Рабочая копия: `FunnyFileManager-core`. Объединённая ветка `fix/review-core` (один commit), по ветке на каждое исправление от `main` (`06daa1c`), в каждой два commit: тест, затем исправление. Все commit подписаны (`G`). push не выполнялся. Перечень веток: `core-branches.json`, описания pull request на двух языках: `pr-descriptions/fix-core-*.md`.

«Тест упал» ниже означает падение на проверке, а не ошибку компиляции. Пути даны от корня crate.

## Находки

### 1. Удаление дерева переходит по подставленной ссылке — исправлено на Unix
- Ветка: `fix/core-delete-symlink-swap`.
- Место: `src/ops/file/removal/parallel/anchored.rs:62` (новое), прежде `removal/parallel/worker.rs`.
- Тесты: `src/ops/file/tests_delete_swapped.rs` (3).
- До: `a stranger's file was deleted`, `a stranger's folder was removed` (3 из 3 упали). После: 3 прошли; `ops::file::` — 231.
- Суть: `openat` с `O_NOFOLLOW` от дескриптора корня, `unlinkat`; корень удаляется через `rmdir`.
- Windows не исправлена: подмена папки точкой соединения (`mklink /J`) между чтением списка и спуском остаётся возможной. Это записано в комментарии `by_path.rs`, в commit и в описании pull request.
- Скорость (50 000 файлов, 5 000 папок, 625 цепочек глубиной 8, debug-сборка, Mac с 10 ядрами, нагрузка около 9, по три прогона вперемежку): до — 1,665 / 1,767 / 1,841 с, после — 1,882 / 1,779 / 1,746 с; медианы 1,767 и 1,779 с. Замедления больше 10 % не обнаружено. Число `openat` всё же растёт как глубина × число папок; на более глубоких деревьях это можно убрать, передавая открытый дескриптор родителя вместе с заданием (не реализовано).

### 2. Путь в тексте сценария PowerShell — исправлено
- Ветка: `fix/core-powershell-path-quoting`. Место: `src/ops/system_open/headless.rs:68`.
- Тест: `the_windows_launcher_never_puts_the_path_into_its_script`.
- До: в сценарии `Start-Process -FilePath 'a’; Remove-Item x; ‘.txt'`. После: прошёл; `ops::system_open` — 10.
- Суть: путь в переменной `FFM_OPEN_PATH`. На настоящем PowerShell не проверялось.

### 3а. Хеш для привязки канала SCRAM — исправлено
- Ветка: `fix/core-postgres-channel-binding`. Место: `src/ops/database/postgres/channel_binding.rs:30`.
- Тесты: `postgres::tests::channel_binding::` (2).
- До: `assertion left == right failed: ecdsa-sha384`. После: прошли; `ops::database` — 75.
- Ограничение: подписи с SHA-224 получают SHA-256, такой сервер по-прежнему не совпадёт.

### 3б. Частный центр сертификации для `verify-full` — исправлено (новый ключ `sslrootcert`)
- Ветка: `fix/core-postgres-sslrootcert`. Место: `src/ops/database/postgres/tls.rs:77`, `src/config/databases.rs`.
- Тесты: `a_private_ca_is_named_by_sslrootcert_for_verify_full_only`, `verify_full_trusts_the_ca_that_sslrootcert_names_and_reports_a_bad_file`.
- До: `a private CA: Malformed { line: Some(5) }`. После: прошли; `ops::database` и `config::databases` — 96.
- Изменена одна строка `README.md`; русской версии README не создавал.
- Ветки 3а и 3б меняют `postgres.rs` и `tls.rs`: при объединении будет конфликт.

### 4а. Фигурные скобки в имени — исправлено
- Ветка: `fix/core-brace-quoting`. Место: `src/models/apply/symbols.rs:93`.
- Тест: `a_name_the_shell_would_brace_expand_is_quoted`.
- До: `left: "a{b,c}"`, `right: "\"a{b,c}\""`. После: прошёл; `models::apply`, `ops::apply` — 40.

### 4б. `!.!` без экранирования — оставлено на решение владельца
Это описанное поведение в стиле Far (`docs/knowledge-base/07-core-features/apply-command.md`, предупреждение в `src/ui/apply.rs`).

### 4в. Имя меняется при подстановке в команду меню — исправлено
- Ветка: `fix/core-menu-quote-names`. Место: `src/ops/menu/files.rs:7`.
- Тесты: `the_shell_receives_the_selected_name_and_no_other`, `a_name_that_is_not_unicode_is_refused` (вариант для Windows не запускался).
- До: `assertion left == right failed: 'ab.txt'`; имя не в Unicode не отклонялось. После: прошли; `ops::menu` — 113.
- Изменение поведения: имя не в Unicode даёт ошибку, если к нему подошла ассоциация.

### 4г. `escape_shell` на Windows — не подтверждено
`\"` недостижимо (имя в Windows не может содержать `"`), раскрытие `%VAR%` описано как известное.

### 5. Одна строка `known_hosts` запрещает все соединения — исправлено
- Ветка: `fix/core-known-hosts`. Место: `src/remote/sftp/known_hosts.rs:20`.
- Тесты: `known_hosts_lines` (4).
- До: падения на строке с коротким ключом, изменённом ключе, отозванном ключе и нечитаемом файле. После: 4 прошли; `remote::sftp` — 22.
- Частично опровергнуто: `@cert-authority`, `@revoked` и неизвестные типы ключей ошибки не дают; её дают пустые строки с CRLF, короткий ключ, строка без ключа, строки длиннее 4091 байта. Дополнительно: `@revoked` молча не действовал.

### 6. Ручное обнуление через `unsafe` — исправлено
- Ветка: `fix/core-kdbx-zeroize`. Место: `src/kdbx/secret.rs:17`, `:71`.
- Тест: `tests/unsafe_boundary_test.rs`.
- До: `unsafe code outside the reviewed boundaries` со строками `src/kdbx/secret.rs`. После: прошёл; `kdbx` — 178.

### 7. Нет `Cargo.lock` — оставлено на решение владельца
Отсутствие lock-файла в репозитории, судя по комментариям в `tests.yml`, намеренное.

### 8. Стирание переходит по ссылке — исправлено на Unix
- Ветка: `fix/core-wipe-symlink`. Место: `src/ops/wipe/target.rs:11`.
- Тесты: `ops::wipe::tests::swapped` (2).
- До: `left: []` — чужой файл обнулён. После: прошли; `ops::wipe` — 28.
- Не исправлено: `wipe_children` (`src/ops/wipe/steps.rs:110`) обходит папки по путям (тот же класс, что находка 1); `clear_readonly` (`steps.rs:75`) меняет права по пути; перенос между файловыми системами (`remove_moved.rs`) тоже идёт по путям; Windows не менялась.

### 9. `sudo` запускает программу из `PATH` пользователя — исправлено
- Ветка: `fix/core-sudo-path`. Место: `src/packages/discovery.rs:63`.
- Тесты: `a_users_own_apt_get_is_never_run_through_sudo`, `sudo_runs_only_what_root_alone_can_write`.
- До: `sudo would run Some(".../apt-get")`. После: прошли; `packages` — 42, 1 пропущен проектом.
- Изменение поведения: каталог с записью для группы (например `/usr/local/bin` 0775 root:staff) больше не принимается.
- Не исправлено: сам `sudo` ищется по `PATH` (`src/ops/packages/command.rs:50`).

## Оставлено на решение владельца (не исправлялось)
- Windows-помощник с правами администратора (`src/ops/file/elevated*`, `src/platform/windows/pipe.rs`): проверяется только PID сервера канала, DACL канала по умолчанию, нет срока простоя.
- Нет корзины: удаление необратимо.
- Замечено при чтении, тестом не подтверждалось: `expand_placeholder` (`src/ops/menu/user.rs:107`) — `{}` внутри строки в двойных кавычках позволяет выполнить `$()` из имени файла; `apply_list` убирает переводы строки из имён в файлах-списках.

## Проверки
- Объединённая ветка: `python3 ffm.py lint clippy` (матрица и архитектурные правила) — OK; `lint fmt`, `complexity`, `duplication` — OK; `cargo test --lib` по модулям изменённого кода — 1883 прошли, 2 пропущены проектом; `unsafe_boundary_test` — 12, `module_boundaries_test` — 74, `file_line_limit_test` — 5.
- Каждая ветка: доказывающий тест (упал на первом commit, прошёл на втором), соседние модули, `cargo fmt --check`, `cargo clippy --all-targets --features test-helpers,s3` (0 предупреждений), `lint fmt`, `complexity`, `duplication`.
- Полный `lint clippy` по отдельности на ветках не запускался (только на объединённой до последней правки `cfg` в тестах стирания): на ветках 1, 2, 3а, 3б, 5, 8, 9, где есть `cfg` или новые модули, это остаётся на CI.
- `lint markdown` не запускался (на ветке 3б изменена строка `README.md`).
- Не запускались: `spelling`, `coverage` (нет `typos` и `cargo-llvm-cov`), интеграционные наборы `helpers_suite`, `bdd`, `tui_bdd`, тесты с настоящими `sshd`, `sudo` и монтированием, `private_data_lint_test`, всё на Linux и Windows.
- Код под Windows не компилировался. Переносимая ветвь удаления проверена на Mac временной подменой `cfg` в отдельной копии: мёртвого кода и ошибок нет.
- Существующий тест `real_ssh2_session_rejects_unconnected_password_agent_and_short_known_hosts` один раз завис при параллельном запуске в `libssh2_userauth_password_ex`, отдельно проходит; в прогонах исключён.

## Покрытие строк
Локально не измерялось. По чтению тестов непокрытых новых строк не найдено, но это не измерение. Особое внимание в CI: `removal/parallel/removing.rs` (ранний выход при отмене), `removal/parallel/by_path.rs`, `#[cfg(not(unix))]` в `ops/wipe/target.rs`, `packages/discovery.rs` на Windows.
Из подсчёта исключён `removal/test_support.rs` — по правилу проекта для файлов `test_support` (точка вызова для тестов, собирается только под `test`).

## Тексты и commit
- Комментарии, идентификаторы и первые строки commit — на английском, тела commit — на русском и английском; строк `Co-Authored-By` нет. Тело каждого commit в ветках `fix/core-*` сверено с предназначенным ему текстом: перезаписи другими агентами не было (файлы лежали в отдельном `scratchpad/br/msg`).
- По правилам качества отдельных удалений в ветках не потребовалось; объединённый commit получил новое сообщение на двух языках без `Co-Authored-By`.

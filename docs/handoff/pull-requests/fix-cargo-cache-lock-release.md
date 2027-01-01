<!-- Purpose: Pull request description, English and Russian. -->

# Release the Cargo cache lock explicitly

## English

The cleanup released `.cargo-lock` only by closing the file. A child process forked meanwhile holds a copy of the descriptor, so the lock lived on and the next cleanup skipped the folder as busy. In CI this showed as rare failures of the `ops::cargo_cache` tests.

The lock is now released with `unlock`. The cause was found from the code and the CI logs; no test fails reliably without the fix, because the failure depends on timing.

Check: `cargo test --lib ops::cargo_cache`.

## Русский

Очистка отпускала `.cargo-lock` только закрытием файла. Дочерний процесс, созданный в это время, держит копию дескриптора, поэтому блокировка жила дольше и следующая очистка пропускала каталог как занятый. В CI это выглядело как редкие падения тестов `ops::cargo_cache`.

Теперь блокировка отпускается вызовом `unlock`. Причина установлена по коду и журналам CI; теста, который стабильно падает без исправления, нет: сбой зависит от совпадения во времени.

Проверка: `cargo test --lib ops::cargo_cache`.

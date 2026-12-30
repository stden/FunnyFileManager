<!-- Purpose: Pull request description, English and Russian. -->

# Kill the whole group of a timed-out fish

## English

**Problem.** When a fish completion ran out of time, only fish was killed. Programs its completion script had started kept running.

**Change.** On Unix fish starts in a process group of its own, and the timeout kills the group.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib complete::fish::tests::timed_out_fish
```

Failure on the first commit:

```text
panicked at src/complete/fish/tests.rs:148:5:
assertion `left == right` failed: the helper outlived the timed-out fish
  left: Err(Timeout)
```

Behaviour on Windows is unchanged. Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Когда у дополнения fish истекал срок, завершался только сам fish. Программы, запущенные его сценарием дополнения, продолжали работать.

**Изменение.** На Unix fish запускается в собственной группе процессов, и по истечении срока завершается вся группа.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib complete::fish::tests::timed_out_fish
```

Вывод на первом commit:

```text
panicked at src/complete/fish/tests.rs:148:5:
assertion `left == right` failed: the helper outlived the timed-out fish
  left: Err(Timeout)
```

На Windows поведение не изменилось. Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.

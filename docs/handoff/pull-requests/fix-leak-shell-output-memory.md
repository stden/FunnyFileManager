<!-- Purpose: Pull request description, English and Russian. -->

# Keep at most 16 MiB of command output

## English

**Problem.** The output of a `:` command was kept in memory without a limit until its time ran out, so `:yes` could fill the memory.

**Change.** The first 16 MiB of each pipe are kept, followed by a notice. The rest is read and dropped, so the program does not block on a full pipe. This changes behaviour for commands that print more than 16 MiB.

**Test.** The first commit adds the test and fails; the second makes it pass. Run:

```sh
cargo test --features test-helpers --lib ops::shell::pipes::tests::output_past_the_limit
```

Failure on the first commit:

```text
panicked at src/ops/shell/pipes/tests.rs:101:5:
50334720 of 50334720 bytes kept, at most 16778240 expected
```

Not checked: Linux and Windows builds, the CI coverage gate and the spelling check. The tests ran on macOS.

## Русский

**Проблема.** Вывод команды `:` хранился в памяти без предела до истечения срока, поэтому `:yes` мог занять всю память.

**Изменение.** Хранятся первые 16 MiB каждого потока и пометка об усечении. Остальное читается и отбрасывается, чтобы программа не ждала на заполненном pipe. Для команд с выводом больше 16 MiB поведение меняется.

**Проверка.** Первый commit добавляет тест, который на нём падает; со вторым commit тест проходит. Команда:

```sh
cargo test --features test-helpers --lib ops::shell::pipes::tests::output_past_the_limit
```

Вывод на первом commit:

```text
panicked at src/ops/shell/pipes/tests.rs:101:5:
50334720 of 50334720 bytes kept, at most 16778240 expected
```

Не проверено: сборка на Linux и Windows, порог покрытия и проверка орфографии в CI. Тесты запускались на macOS.

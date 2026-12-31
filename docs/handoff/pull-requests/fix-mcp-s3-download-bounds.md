<!-- Purpose: Pull request description, English and Russian. -->

# s3_download: stream to disk and keep existing files

## English

**What was wrong.** `s3_download` collected the whole object in memory and, when the server sent no length, checked the 512 MiB limit only afterwards. An existing local file was replaced without asking.

**How it is checked.** The tests need no network: they count the body chunks taken and check that an existing file is not replaced. `cargo test --locked --bins -- s3_transfer::tests::limits` (run in `mcp/`).

**What changed.** The object is written chunk by chunk to a temporary file and abandoned at the limit; the name is given once it is complete. Replacing an existing file needs `overwrite=true`.

**Not verified.** Callers that relied on replacement see a change. Not tried against real S3.

## Русский

**Что было не так.** `s3_download` собирал объект в памяти целиком и, если сервер не сообщал длину, проверял предел 512 МиБ уже после этого. Существующий локальный файл заменялся без запроса.

**Как проверяется.** Тесты без сети считают прочитанные части тела и проверяют, что существующий файл не заменяется. `cargo test --locked --bins -- s3_transfer::tests::limits` (из каталога `mcp/`).

**Что изменено.** Объект пишется по частям во временный файл, запись прерывается на пределе, имя присваивается после полной загрузки. Замена существующего файла требует `overwrite=true`.

**Что не проверено.** Поведение инструмента меняется для тех, кто рассчитывал на замену. С настоящим S3 не проверялось.

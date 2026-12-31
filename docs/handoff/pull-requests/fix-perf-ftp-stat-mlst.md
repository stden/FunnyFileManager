<!-- Purpose: Pull request description, English and Russian. -->

# Use MLST for FTP stat instead of listing the folder

## English

### Problem

`stat` listed the parent folder, and every `CreateNew` upload calls it: N uploads meant N listings over N data connections.

### Change

`stat` sends `MLST`. A plain file and reply 550 are the answer; folders, links and servers without `MLST` still use the listing. Behaviour change: reply 550 caused by permissions is read as a missing name, so an upload would proceed; a link that the server reports as a file is treated as a file.

### How it is checked

Test `uploading_new_files_does_not_list_the_destination_folder`, command `cargo test --features test-helpers,s3 --lib remote::ftp::`. It counts `MLSD` commands on a loopback FTP server. It failed before the change.

### Not checked

Real FTP servers (ProFTPD, Pure-FTPd, vsftpd, IIS) and FTPS.

## Русский

### Что было не так

`stat` перечисляла родительский каталог, а каждая загрузка с `CreateNew` вызывает её: N загрузок означали N списков по N соединениям данных.

### Что изменено

`stat` отправляет `MLST`. Обычный файл и ответ 550 принимаются сразу; для каталогов, ссылок и серверов без `MLST` остаётся список. Изменение поведения: ответ 550 из-за прав доступа считается отсутствием имени, и загрузка продолжится; ссылка, которую сервер называет файлом, считается файлом.

### Как проверяется

Тест `uploading_new_files_does_not_list_the_destination_folder`, команда `cargo test --features test-helpers,s3 --lib remote::ftp::`. Тест считает команды `MLSD` на тестовом FTP-сервере на loopback. До изменения он не проходил.

### Что не проверено

Настоящие FTP-серверы (ProFTPD, Pure-FTPd, vsftpd, IIS) и FTPS.

<!-- Purpose: Pull request description, English and Russian. -->

# Build the AWS SDK crates of ffm-mcp for size

## English

`ffm-mcp` was 25 KB below its 15 MiB budget on Linux, and the fixes together add about 75 KB. The generated AWS SDK crates are now built with `opt-level = "s"`; all other code is built as before. The speed of S3 work was not measured.

Check: the CI job "Release binary size budget".

## Русский

Под Linux `ffm-mcp` был на 25 КБ меньше предела в 15 МиБ, а исправления вместе добавляют около 75 КБ. Библиотеки AWS SDK, созданные по описаниям служб, теперь собираются с `opt-level = "s"`; остальной код собирается как прежде. Скорость работы с S3 не измерялась.

Проверка: задание CI «Release binary size budget».

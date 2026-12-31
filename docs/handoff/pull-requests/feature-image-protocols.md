<!-- Purpose: Pull request description, English and Russian. -->

# Add kitty and sixel image protocols with terminal detection

## English

**Added.** Images were drawn with half-blocks, or with the iTerm2 protocol when
`FFM_IMAGE_PROTOCOL=iterm2` was set, and only PNG and JPEG could be viewed.
Now:

- the protocol is detected from environment variables, without querying the
  terminal; tmux, screen, zellij and unknown terminals keep half-blocks;
- kitty (Unicode placeholders) and sixel are available;
- an "Image protocol" row in the Options menu: `auto` (default), `halfblocks`,
  `iterm2`, `kitty`, `sixel`; `FFM_IMAGE_PROTOCOL` takes priority;
- GIF (first frame), WebP and BMP are viewable under the existing limits;
- the image viewing page is updated and has a Russian version.

**Behaviour change.** iTerm2 and WezTerm now get inline images without any
setting.

**Checked by** `cargo test --features test-helpers --lib image` (detection,
escape sequences, decoding limits) and `python3 ffm.py lint clippy`.

**Not checked.** The picture has not been looked at in any real terminal; the
tests compare byte sequences and buffer cells only.

## Русский

**Что добавлено.** Изображения рисовались половинными блоками или по protocol
iTerm2, если задана переменная `FFM_IMAGE_PROTOCOL=iterm2`, а посмотреть можно
было только PNG и JPEG. Теперь:

- protocol определяется по переменным окружения, без запросов к терминалу; в
  tmux, screen, zellij и в неизвестных терминалах остаются half-blocks;
- доступны kitty (Unicode placeholders) и sixel;
- в меню Options есть строка «Image protocol»: `auto` (default), `halfblocks`,
  `iterm2`, `kitty`, `sixel`; переменная `FFM_IMAGE_PROTOCOL` имеет приоритет;
- открываются GIF (первый кадр), WebP и BMP с прежними пределами;
- описание просмотра изображений обновлено, рядом есть русская версия.

**Изменение поведения.** В iTerm2 и WezTerm изображения теперь рисуются по
protocol iTerm2 без настройки.

**Проверяется** командами `cargo test --features test-helpers --lib image`
(определение терминала, escape sequences, пределы декодирования) и
`python3 ffm.py lint clippy`.

**Не проверено.** Картинка не просматривалась ни в одном настоящем терминале:
тесты сравнивают только последовательности байтов и ячейки буфера.

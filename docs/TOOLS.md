# Проверка без окна

Райдера ведёт автопилот, один и тот же спуск повторяется кадр в кадр.

```sh
./play --shot shots/лес.png --at 0.5 --size 1920x1080     # кадр на середине маршрута
./play --shot shots/лес.png --at 42s --tod 0.7            # 42-я секунда, другое время суток
./play --shot shots/меню.png --ui pause --at 0.3 --scale 2 --size 3024x1964
./play --film shots/film --from 0.20 --to 0.24 --fps 30   # последовательность кадров
./play --film shots/film --ui ride --level 2 --from 20s --to 40s   # вся игра: надписи, погоня, камера
./play --bench 30 --size 3024x1964                        # время кадра и память по всей трассе
./play --bench all --size 3024x1964                       # таблица по всем уровням
```

`--at` понимает долю пути (0..1) или секунду спуска (`42s`). Без `--level` проверяется свободный спуск. `--ui` рисует поверх кадра экран `title`, `hero`, `levels`, `modes`, `ride`, `pause`, `settings`, `controls`, `photo` или `finish`. Качество задаёт `--quality quiet|balanced|beautiful`.

Условия спуска: `--weather clear|snow|fog|storm` (сила после двоеточия, `snow:0.5`), `--aurora 0..1`, `--tod 0..1`, `--mode usual|zen`. Действуют и в обычной игре. Уровень можно назвать номером или именем: `--level sawmill`.

`--exit-after 20` закроет обычную игру через 20 секунд и напечатает времена кадров, а `--script "1:enter 4:+right 5:-right 8:esc"` понажимает клавиши по расписанию. Там же видно, на что уходит главный поток, ровно ли кадры попадали на экран и сколько процессора и видеокарты берут пауза и меню. `LUCH_ROOT=/другая/папка` держит кеш, настройки и снимки отдельно: так проверяется самый первый запуск.

Команды cargo запускаются через `./x`: `./x test --workspace`.

## Запасная графика на Mac

На Mac с Apple Silicon игра идёт через Metal. Чтобы посмотреть её такой, какой она будет на Windows и Linux:

```sh
CARGO_TARGET_DIR=target-wgpu ./x run --release -p app --features portable
```

- `LUCH_GPU=vulkan` или `LUCH_GPU=nvidia` выбирает видеокарту по имени или по драйверу;
- `LUCH_DEBUG=1` включает проверки драйвера;
- `tools/shaders.py` переводит `.metal` в WGSL для остальных систем, ему нужен компилятор [Slang](https://shader-slang.org). Результат лежит в `crates/gpu/wgsl`, для обычной сборки ничего запускать не нужно;
- `tools/variants.py` обновляет список конвейеров, которые собираются при загрузке.

## Архивы для раздачи

`tools/pack.sh windows|macos|linux` кладёт архив в `dist/`. Метка `v*` в git запускает сборку под все системы и публикует выпуск.

<p align="center"><img src="docs/hero.png" alt="AirPlay на Яндекс Станции: настройки плагина и плеер в панели YaJarvis" width="100%"></p>

# AirPlay для YaJarvis

[![release](https://img.shields.io/github/v/release/Marker284/yajarvis-plugin-airplay?color=23232e&labelColor=14141b&style=flat-square)](https://github.com/Marker284/yajarvis-plugin-airplay/releases/latest)
[![build](https://img.shields.io/github/actions/workflow/status/Marker284/yajarvis-plugin-airplay/release.yml?label=build&color=23232e&labelColor=14141b&style=flat-square)](https://github.com/Marker284/yajarvis-plugin-airplay/actions)
[![license](https://img.shields.io/badge/license-MIT-23232e?color=23232e&labelColor=14141b&style=flat-square)](LICENSE)

Неофициальный плагин [YaJarvis](https://github.com/newfpv/YaJarvis): Яндекс Станция появляется в списке AirPlay на iPhone, iPad, Mac и в программах с поддержкой AirPlay. Свой приёмник на Rust, один файл около 2 МБ. Работает на самой колонке, без сервера, shairport-sync и ffmpeg.

## Что умеет

- **AirPlay 2:** сопряжение без ПИН-кода, буфер от обрывов, часы PTP для игры вместе с другими колонками.
- **AirPlay 1:** для старых устройств и программ. В режиме AirPlay 2 такие отправители тоже работают.
- **Громкость на выбор:** ползунок телефона меняет всю колонку вместе с Алисой или только музыку.
- **Плеер в панели:** название, исполнитель, обложка и позиция, если отправитель их передаёт.
- **Управление с колонки:** пауза и переключение треков уходят на телефон. Если отправитель команд не принимает, пауза просто заглушает колонку.
- **Вместе с Джарвисом:** когда он говорит, музыка становится тише. Звук идёт через эквалайзер, мультирум и Bluetooth ядра.

## Установка

1. Нужен YaJarvis 0.11.3 или новее.
2. В панели колонки откройте каталог плагинов, найдите **AirPlay** и нажмите «Установить».
3. На телефоне или компьютере выберите в списке AirPlay **«Яндекс Станция»**. Имя меняется в настройках.

Вручную: скачайте из [последнего выпуска](https://github.com/Marker284/yajarvis-plugin-airplay/releases/latest) `jarvis-plugin-arm64.zip` (Мини 2, Лайт, Макс), `jarvis-plugin-armv7.zip` (Мини 1) или `jarvis-plugin-android-arm64.zip` (Станция 1 на Android, Jarvis с Android-сборкой) и нажмите «Плагин из файла».

## Станция 1 (Android)

Android-сборка рассчитана на Яндекс Станцию 1 (`YNDX-0001`, `tulip`, Android 6.0.1) с Android-сборкой Jarvis. Звук стерео 48 кГц сводится в моно и отдаётся OpenSL ES-помощнику ядра `/data/opt/jarvisd/mini1-pcm`, поэтому AirPlay смешивается с Алисой через AudioFlinger. Громкость с телефона пока меняет только громкость AirPlay, не общую громкость колонки. mDNS работает через встроенный обход отсутствующих в bionic API 23 `getifaddrs`/`freeifaddrs` по `SIOCGIFCONF`.

## Настройки

| Настройка | Что делает |
|---|---|
| Версия AirPlay | AirPlay 2 (по умолчанию) или AirPlay 1 |
| Имя в списке AirPlay | Как колонка называется на телефоне |
| Значок в списке AirPlay | «Колонка», «HomePod mini» или «HomePod». С HomePod колонка представляется телефону его моделью |
| Громкость с телефона | «Вся колонка» или «Только музыка» |
| Сдвиг звука | Подгонка на ±500 мс, если колонка играет вразнобой с другими |
| Подробный журнал | Для разбора неполадок |

## Что проверено

На Станции Мини 2: приём от pyatv по AirPlay 1 и 2 и от PipeWire на Linux, громкость, пауза. AirPlay 2 с iPhone на Станции Стрит подтвердил пользователь. Значки HomePod на настоящих iPhone, iPad и Mac, а также группа из нескольких колонок пока не проверялись. Программы на pyatv со значком HomePod не подключаются: они ждут от него пульт, для них оставьте «Колонка». Если попробовали, расскажите в [Issues](https://github.com/Marker284/yajarvis-plugin-airplay/issues).

## Linux

PipeWire видит колонку, если включён модуль `libpipewire-module-raop-discover`. Он работает только по AirPlay 1 и не передаёт названия треков. Если после перезапуска колонки нет звука, на несколько секунд переключите вывод на другое устройство и обратно.

## Не поддерживается

Видео и повтор экрана, звук с шифрованием FairPlay, 24 бита и объёмный звук.

## Сборка и проверки

```sh
rustup target add aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf aarch64-linux-android
# для android-arm64 нужен Android NDK r25+ в ANDROID_NDK_HOME (или стандартный путь)
./build.sh            # dist/jarvis-plugin-{arm64,armv7,android-arm64}.zip
./build.sh android-arm64   # только Android-сборка
cargo test            # модульные проверки
cargo build --release && tests/e2e.sh out && tests/check.py out   # AirPlay 2 целиком и точность синхронизации
tests/pyatv.sh 1 out /путь/к/python-с-pyatv   # независимый отправитель
```

## Источники

Описание протокола AirPlay 2 сверялось с [station-airplay](https://github.com/skrashevich/station-airplay) (Apache-2.0), работа с громкостью Станции — с кодом [YaJarvis](https://github.com/newfpv/YaJarvis) (MIT) и вики [hackalice.me](https://hackalice.me). Ключ AirPort и ответы fp-setup давно опубликованы и есть в других открытых приёмниках.

Проект не связан с Apple и Яндексом. AirPlay, iPhone, iPad и Mac — товарные знаки Apple. Лицензия [MIT](LICENSE).

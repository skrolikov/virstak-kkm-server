# Open KKM Server

Сервис для Windows, который централизует управление кассовым оборудованием (ККМ) и даёт **единый REST API** для разных типов устройств и прошивок.

## Для чего этот проект

- **Однообразный API** — клиенты и интеграции работают с одним набором эндпоинтов независимо от модели ККМ и производителя; различия скрыты за слоем драйверов.
- **Несколько драйверов** — поддержка разных устройств (например, Atol, Штрих-М, эмулятор ККТ) через общий интерфейс `DeviceDriver`.
- **Очереди команд** — операции к устройствам можно ставить в очередь и отслеживать выполнение.
- **Учёт устройств и история** — регистрация оборудования, статусы, журнал операций в SQLite.
- **Веб-интерфейс** — админка для устройств, пользователей и настроек; раздаётся с того же HTTP-сервера, что и API.
- **Документация API** — OpenAPI (Swagger UI) для описания и проверки запросов.
- **Режим службы Windows** — установка как сервис с автозапуском; отдельное приложение **open-kkm-server-tray** в системном трее (запуск/остановка службы, открытие веб-интерфейса, автозапуск с пользовательской сессией после установки).

Подробнее по установке и сервису: [INSTALL.md](./INSTALL.md).

## Технологии

**Бэкенд**

- [Rust](https://www.rust-lang.org/)
- [Axum](https://github.com/tokio-rs/axum)
- [SQLx](https://github.com/launchbadge/sqlx) + SQLite
- [windows-service](https://crates.io/crates/windows-service)

**Фронтенд** (`frontend/`)

- React + TypeScript
- [Vite](https://vitejs.dev/)
- [Ant Design](https://ant.design/)

**Сборка установщика**

- [NSIS](https://nsis.sourceforge.io/) (`makensis`)

## Требования

- **Windows** (целевая платформа; служба и установщик ориентированы на неё)
- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) и **pnpm** (рекомендуется; в `package.json` указан `pnpm@10.6.4`) или npm для скриптов разработки
- для установщика: NSIS в `PATH` (`makensis`)

## Как запустить проект (разработка)

### Вариант 1: скрипт (Windows)

```batch
run-dev.bat
```

Поднимает бэкенд (`cargo run`) и фронтенд Vite (`npm run dev` в каталоге `frontend`). По умолчанию:

- API / статика с бэкенда: **http://localhost:8080**
- дев-сервер Vite: **http://localhost:5173**

Уточните в `frontend/.env` значение `VITE_API_BASE_URL`, если бэкенд слушает другой адрес.

### Вариант 2: вручную

**Терминал 1 — бэкенд:**

```bash
cargo run
```

**Терминал 2 — фронтенд:**

```bash
cd frontend
pnpm install
pnpm run dev
```

Собранный UI в продакшене обычно открывается по префиксу `/ui/` (см. `vite.config.ts`: `base: "/ui/"`).

## Сборка релиза (без установщика)

```batch
build.bat
```

Собирает `target\release\open-kkm-server.exe`, `target\release\open-kkm-server-tray.exe` и фронтенд; итоговые файлы UI — в `wwwroot\` (скрипт использует npm; при необходимости замените на `pnpm` в скрипте).

Вручную:

```bash
cargo build --release
cd frontend && pnpm install && pnpm run build && cd ..
```

Скопируйте вывод фронтенд-сборки в `wwwroot`, как это делает `build-installer.bat`, если сервер ожидает статику там.

## Как собрать установщик

1. Установите [NSIS](https://nsis.sourceforge.io/Download) и убедитесь, что `makensis` доступен в `PATH`.
2. В корне репозитория:

```batch
build-installer.bat
```

Скрипт:

1. собирает бэкенд в release;
2. ставит зависимости фронтенда (`pnpm install`) и собирает его (`pnpm run build`);
3. копирует `frontend\build\*` в `wwwroot\`;
4. проверяет наличие `wwwroot\index.html`, `open-kkm-server.exe`, `open-kkm-server-tray.exe` и `data\data.db`;
5. запускает `makensis installer\installer.nsi`.

Результат: **`installer\OpenKKMServer-Setup.exe`**.

Детали установки и службы — в [INSTALL.md](./INSTALL.md).

## Лицензия

Проект распространяется под лицензией **MIT**. Текст см. в файле [LICENSE](./LICENSE).

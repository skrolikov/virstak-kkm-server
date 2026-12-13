# Open KKM Server

Форк работает как **VIRSTAK KKM Server**: служба на компьютере кассы и канал к локации компании в VIRSTAK.

Сервис для Windows, который централизует управление кассовым оборудованием (ККМ) и даёт **единый REST API** для разных типов устройств и прошивок.

## Привязка к локации

Кассовый компьютер сам открывает WebSocket к `virstak-core` (`GET /api/kkm/agent`). Домашний адрес кассы для этого не нужен: директор работает через VIRSTAK, а команда доходит только пока компьютер кассы на связи.

В `settings.json` или через переменные окружения:

```json
"virstak": {
  "enabled": true,
  "core_url": "https://api.example.com",
  "location_id": "loc_...",
  "agent_token": "токен, выданный один раз при создании агента",
  "agent_name": "Касса зала"
}
```

Токен создаёт сотрудник с правом записи в финансы и доступом к локации: `POST /api/finance/locations/{id}/kkm/agents`. Смена, X/Z-отчёт и чек уходят на `POST /api/finance/locations/{id}/kkm/commands`. Закрытие смены — это и обмен с ОФД на стороне драйвера.

Если сам компьютер кассы доступен по сети, тот же набор команд принимает прямой сокет `GET /api/v1/ws`. Туда передаётся access-токен пользователя VIRSTAK; сервер проверяет его через `POST /api/finance/locations/{id}/kkm/session`.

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

Для АТОЛ нужен DTO10 той же разрядности, что и KKM Server. Начиная с версии 0.1.6 установщик содержит **x86 (32-битную) сборку** для работы с DTO10 x86, в том числе на 64-битной Windows. Версии 0.1.4–0.1.5 были x64. Сервер ищет `fptr10.dll` в обеих ветках реестра Windows и в `ATOL\Drivers10\KKT\bin` внутри `Program Files` и `Program Files (x86)`. Имя каталога не определяет разрядность DLL: при несовпадении сервер показывает отдельную ошибку. Зависимости DLL загружаются из каталога драйвера, в том числе при работе службы из `System32`.

Для нестандартной установки задайте системную переменную `ATOL_DRIVER_PATH` с полным путём к `fptr10.dll` или каталогу `bin`, затем перезапустите службу KKM Server.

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

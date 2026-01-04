# Структура проекта Open KKM Server

## Общее описание
Windows Service для управления кассовым оборудованием (фискальные регистраторы, эквайринговые терминалы).
- Backend: Rust + Axum + SQLite
- Frontend: React 18 + TypeScript + Ant Design + TailwindCSS
- Architecture: Async/Await, плагинная система драйверов, очереди команд

## Корневая структура

```
open-kkm-server/
├── src/                      # Backend (Rust)
├── frontend/                 # Frontend оригинальный (React + TypeScript)
├── frontend_next/            # Frontend новый (React + Ant Design + расширенная архитектура)
├── config/                   # Конфигурационные файлы
├── data/                     # База данных
├── docs/                     # Документация
├── drivers/                  # Нативные DLL драйверы
├── logs/                     # Логи приложения
├── migrations/               # SQL миграции
├── target/                   # Rust build артефакты
├── wwwroot/                  # Собранный frontend
├── llm/                      # Инструкции для LLM
├── Cargo.toml                # Rust dependencies
├── .env / env.example        # Environment variables
└── *.bat                     # Батники для Windows
```

## Backend структура (src/)

### Точки входа
- `main.rs` - Главная точка входа, парсинг аргументов, запуск сервера
- `lib.rs` - Экспорт модулей библиотеки

### Модули

#### `models/` - Модели данных
- `user.rs` - User, Role (Admin/Operator), CreateUser, UpdateUser
- `device.rs` - Device, DeviceType, Protocol, CreateDevice, UpdateDevice, ConnectionParams
- `operation.rs` - Operation (история операций)
- `command/` - Команды для устройств
  - `command.rs` - Command, CommandType, CommandParams
  - `status.rs` - CommandStatus (Pending/Processing/Success/Failed/Cancelled)
  - `result.rs` - CommandResult
  - `mod.rs` - экспорт

#### `db/` - Работа с базой данных
- `mod.rs` - init_database, run_migrations, create_default_user
- `users.rs` - CRUD операции для пользователей
- `devices.rs` - CRUD операции для устройств
- `operations.rs` - CRUD операции для операций
- `commands.rs` - CRUD операции для команд

#### `drivers/` - Драйверы устройств
- `mod.rs` - экспорт драйверов
- `driver_trait.rs` - trait DeviceDriver (connect, disconnect, execute_command, health_check)
- `manager.rs` - DriverManager (регистрация и создание драйверов)
- `atol.rs` - AtolDriver (ФФД 1.2)
- `shtrih_m.rs` - ShtrihMDriver (ФФД 1.2)
- `fptr10_bindings.rs` - FFI bindings для FPTR10.dll

#### `api/` - REST API
- `mod.rs` - start_server, роутинг, middleware, CORS
- `openapi.rs` - Swagger/OpenAPI документация (utoipa)
- `routes/mod.rs` - Определение роутов
- `handlers/` - Обработчики запросов
  - `auth.rs` - POST /api/auth/login, GET /api/auth/current
  - `users.rs` - CRUD /api/users
  - `devices.rs` - CRUD /api/devices
  - `commands.rs` - POST /api/commands, GET /api/commands/:id
  - `operations.rs` - GET /api/operations
  - `dashboard.rs` - GET /api/dashboard/stats
  - `settings.rs` - GET/PUT /api/settings
  - `devices_test.rs` - POST /api/devices/:id/test
  - `mod.rs` - экспорт хендлеров
- `middleware/` - Middleware
  - `auth.rs` - JWT авторизация, проверка прав доступа
  - `mod.rs` - экспорт

#### `queue/` - Система очередей команд
- `mod.rs` - QueueManager, CommandQueue (отдельная очередь для каждого устройства)

#### `service/` - Сервисы
- `mod.rs` - AppState (общее состояние приложения)
- `command_executor.rs` - CommandExecutor (асинхронное выполнение команд из очереди)
- `health_check.rs` - HealthCheckService (проверка состояния устройств каждые 30 сек)

#### `windows_service/` - Windows интеграция
- `mod.rs` - экспорт функций
- `service.rs` - Установка/удаление Windows Service
- `tray.rs` - System Tray иконка

#### `config.rs` - Конфигурация
- Config, ServerConfig, DatabaseConfig, LoggingConfig
- Загрузка из .env + config/settings.json

#### `error.rs` - Обработка ошибок
- AppError, Result<T>
- Конвертация в HTTP ответы

## Frontend структура

### frontend/ (оригинальный)
Простой фронтенд на React + Ant Design с базовой функциональностью.
Используется как референс, не меняется.

### frontend_next/ (новый, основной)
Расширенная версия на базе react-antd-admin template с полным функционалом.

#### Конфигурация
- `package.json` - pnpm зависимости (axios добавлен)
- `tsconfig.json` - TypeScript конфигурация
- `vite.config.ts` - Vite build config (proxy настроен на :8080, outDir: ../wwwroot)
- `tailwind.config.js` - TailwindCSS 4 config

#### Исходники (src/)

##### API (src/api/)
- `client.ts` - Axios клиент с JWT interceptors
- `auth.ts` - login(), getCurrentUser(), logout()
- `dashboard.ts` - getDashboardStats()
- `devices.ts` - listDevices(), createDevice(), updateDevice(), deleteDevice(), testDeviceParams()
- `users.ts` - listUsers(), createUser(), updateUser(), deleteUser()
- `operations.ts` - listOperations()
- `settings.ts` - getSettings(), updateSettings()

##### Роутинг (src/router/)
- `routes/core/auth.ts` - Роут логина (использует open-kkm-login)
- `routes/modules/open-kkm.ts` - Роуты приложения (dashboard, devices, operations, users, settings)
- Поддержка roles для контроля доступа

##### Store (src/store/)
- `open-kkm-auth.ts` - Zustand store для авторизации (использует наш API)
- `user.ts` - Информация о пользователе
- `tabs.ts` - Управление вкладками

##### Точки входа
- `index.tsx` - React root, setup i18n, loading
- `app.tsx` - ConfigProvider, роутинг, темы
- `index.html` - HTML шаблон

##### Страницы (src/pages/)
- `login/open-kkm-login.tsx` - Страница входа (без подсказок admin/admin)
- `dashboard/` - Главная страница со статистикой
- `devices/` - Управление устройствами
  - `components/DeviceFormModal.tsx` - Модальная форма (3 шага, без демо данных)
  - `components/forms/AtolDeviceForm.tsx` - Форма Atol (табы, проверка подключения)
  - `components/forms/ShtrihMDeviceForm.tsx` - Форма Штрих-М
- `operations/` - История операций
- `users/` - Управление пользователями
  - `components/UserFormModal.tsx` - Форма пользователя (Transfer для устройств)
- `settings/` - Настройки системы

##### Локализация (src/locales/)
- Только русский язык (zh-CN используется как ru-RU)
- en-US удален
- Все тексты на русском

#### `pages/` - Страницы
- `LoginPage.tsx` - Авторизация
- `DashboardPage.tsx` - Главная страница (статистика)
- `DevicesPage.tsx` - Управление устройствами
- `OperationsPage.tsx` - История операций
- `UsersPage.tsx` - Управление пользователями
- `SettingsPage.tsx` - Настройки системы

#### `components/` - Компоненты
- `layout/MainLayout.tsx` - Layout с навигацией
- `devices/DeviceFormModal.tsx` - Модальная форма добавления/редактирования устройства
- `devices/forms/` - Динамические формы параметров по протоколам
  - `AtolConnectionForm.tsx` - Форма для Atol (USB/COM/Network/Bluetooth)
  - `ShtrihMConnectionForm.tsx` - Форма для Штрих-М
- `users/UserFormModal.tsx` - Модальная форма пользователя

#### `services/` - API сервисы
- `api.ts` - Axios instance с JWT interceptor
- `authService.ts` - login(), getCurrentUser()
- `userService.ts` - getUsers(), createUser(), updateUser(), deleteUser()
- `deviceService.ts` - getDevices(), createDevice(), updateDevice(), deleteDevice(), testDevice()
- `commandService.ts` - executeCommand(), getCommandStatus()
- `dashboardService.ts` - getStats()

#### `stores/` - Zustand stores
- `authStore.ts` - Состояние авторизации (user, token, login, logout)

## База данных (SQLite)

### Расположение
- `data/database.db`

### Миграции
- `migrations/` - SQL файлы миграций
  - `001_initial.sql` - users, devices, commands, operations
  - `002_*.sql` - последующие миграции
  - `004_user_devices.sql` - связь пользователей с устройствами

### Таблицы
- `users` - Пользователи (id, username, password_hash, role, created_at, updated_at)
- `devices` - Устройства (id, name, device_type, protocol, serial_number, is_active, connection_params, health_status, last_check_at)
- `user_devices` - Связь пользователей с устройствами (user_id, device_id)
- `commands` - Команды (id, device_id, command_type, params, status, result, created_at, updated_at, created_by_user_id)
- `operations` - История операций (id, device_id, operation_type, status, details, created_at)

## Конфигурация

### `.env` - Environment variables
- JWT_SECRET - секрет для JWT токенов
- JWT_EXPIRATION_HOURS - время жизни токена
- SERVER_HOST - хост сервера
- SERVER_PORT - порт сервера
- DATABASE_URL - путь к БД
- LOG_LEVEL - уровень логирования

### `config/settings.json` - JSON конфигурация
- server: host, port, command_timeout
- database: url
- logging: level
- security: jwt_expiration_hours

## Документация (docs/)

- `API.md` - API документация
- `SWAGGER.md` - Swagger документация
- `SWAGGER_QUICKSTART.md` - Быстрый старт Swagger
- `SWAGGER_DEVICES.md` - API устройств
- `SWAGGER_SCHEMAS.md` - Схемы данных
- `DEVELOPMENT.md` - Руководство разработчика
- `WINDOWS_SERVICE.md` - Windows Service
- `DRIVER_ARCHITECTURE.md` - Архитектура драйверов
- `MODELS_ARCHITECTURE.md` - Архитектура моделей
- `COMMAND_ACCESS_CONTROL.md` - Контроль доступа к командам
- `USER_DEVICES_FEATURE.md` - Привязка пользователей к устройствам
- `DASHBOARD_STATS.md` - Статистика дашборда
- `FRONTEND_USERS_CRUD.md` - CRUD пользователей во frontend
- `SERIAL_NUMBER_AUTO_SAVE.md` - Автосохранение серийных номеров

## Батники (Windows)

- `build.bat` - Сборка проекта
- `run-dev.bat` - Запуск в dev режиме
- `run-tray.bat` - Запуск с System Tray
- `install-service.bat` - Установка Windows Service
- `uninstall-service.bat` - Удаление Windows Service

## Режимы работы

### 1. Console mode
```bash
cargo run
```
- Для разработки
- Логи в консоль
- Ctrl+C для остановки

### 2. Windows Service
```bash
install-service.bat
sc start OpenKKMServer
```
- Production режим
- Автозапуск с Windows
- Работает в фоне

### 3. System Tray
```bash
run-tray.bat
```
- Desktop режим
- Иконка в трее
- Быстрый доступ к UI

## Технологический стек

### Backend (Rust)
- axum 0.7 - Web framework
- tokio 1.35 - Async runtime
- sqlx 0.7 - Database (SQLite)
- tower, tower-http - Middleware, CORS
- serde, serde_json - Serialization
- jsonwebtoken 9.2 - JWT
- bcrypt 0.15 - Password hashing
- uuid 1.6 - UUID генерация
- chrono 0.4 - DateTime
- tracing - Logging
- windows-service 0.6 - Windows Service API
- tray-item 0.10 - System Tray
- utoipa 4.2 - OpenAPI/Swagger
- libloading 0.8 - FFI для драйверов
- serialport 4.3 - COM порты

### Frontend (React)
- react 18.2 - UI library
- react-router-dom 6.21 - Routing
- antd 5.12 - UI components
- axios 1.6 - HTTP client
- zustand 4.4 - State management
- dayjs 1.11 - Date formatting
- typescript 5.2 - Type safety
- vite 5.0 - Build tool
- tailwindcss 3.3 - CSS framework

## Ключевые паттерны

### SRP (Single Responsibility Principle)
- Каждый модуль отвечает за одну область
- Handlers только обрабатывают HTTP
- DB модуль только работает с БД
- Drivers только управляют устройствами

### Async/Await
- Все IO операции асинхронные
- Tokio runtime
- Arc + Mutex для shared state

### Плагинная архитектура драйверов
- trait DeviceDriver
- DriverManager регистрирует драйверы
- Легко добавить новый драйвер

### Очереди команд
- Отдельная очередь для каждого устройства
- Асинхронная обработка
- Предотвращение коллизий

### JWT авторизация
- Токены с ограниченным сроком
- Middleware проверяет права
- Role-based access control

### Health checks
- Автоматическая проверка устройств
- Обновление статуса в БД
- Каждые 30 секунд

## Порты и URL

- Backend API: http://localhost:8080
- Swagger UI: http://localhost:8080/swagger-ui/
- Frontend dev: http://localhost:5173 (vite)
- Frontend prod: http://localhost:8080 (встроенный в backend)

## Безопасность

- JWT токены для API
- Bcrypt для паролей
- CORS настроен
- Role-based access (Admin/Operator)
- Контроль доступа к устройствам
- Environment variables для секретов

## Логи

- Расположение: `logs/app.log`
- Уровни: error, warn, info, debug, trace
- Настройка через LOG_LEVEL в .env
- Windows Event Viewer для сервиса

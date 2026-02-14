use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};

/// OpenAPI документация для Open KKM Server API
#[derive(OpenApi)]
#[openapi(
    paths(
        // Auth
        crate::api::handlers::auth::login,
        crate::api::handlers::auth::refresh_token,
        crate::api::handlers::auth::current_user,
        
        // Dashboard
        crate::api::handlers::dashboard::get_dashboard_stats,
        
        // Users
        crate::api::handlers::users::list_users,
        crate::api::handlers::users::get_user,
        crate::api::handlers::users::create_user,
        crate::api::handlers::users::update_user,
        crate::api::handlers::users::delete_user,
        
        // Settings
        crate::api::handlers::settings::get_settings,
        crate::api::handlers::settings::update_settings,
        
        // Commands
        crate::api::handlers::commands::list_commands_v1,
        crate::api::handlers::commands::submit_command_v1,
        crate::api::handlers::commands::get_command_v1,
        
        // Devices
        crate::api::handlers::devices::list_devices,
        crate::api::handlers::devices::get_device,
        crate::api::handlers::devices::create_device,
        crate::api::handlers::devices::update_device,
        crate::api::handlers::devices::delete_device,
        crate::api::handlers::devices::get_device_status,
        crate::api::handlers::devices::test_connection,
        crate::api::handlers::device_types::get_device_types,
        crate::api::handlers::device_types::get_device_protocols,
    ),
    components(
        schemas(
            // Auth & User models
            crate::models::LoginRequest,
            crate::models::LoginResponse,
            // Device types
            crate::api::handlers::device_types::DeviceTypeInfo,
            crate::api::handlers::device_types::DeviceProtocolInfo,
            crate::models::RefreshTokenRequest,
            crate::models::RefreshTokenResponse,
            crate::models::UserInfo,
            crate::models::UserRole,
            
            // Dashboard
            crate::api::handlers::dashboard::DashboardStats,
            
            // Users
            crate::api::handlers::users::CreateUserRequest,
            crate::api::handlers::users::UpdateUserRequest,
            crate::api::handlers::users::UserResponse,
            
            // Settings
            crate::api::handlers::settings::UpdateSettingsRequest,
            
            // Commands
            crate::api::handlers::commands::ListCommandsQuery,
            crate::api::handlers::commands::ListCommandsResponse,
            crate::api::handlers::commands::CommandHistoryResponse,
            crate::api::handlers::commands::SubmitCommandRequest,
            crate::api::handlers::commands::SubmitCommandResponse,
            crate::api::handlers::commands::CommandStatusResponse,
            crate::models::CommandResult,
            crate::models::CommandStatus,
            
            // Devices
            crate::api::handlers::devices::CreateDeviceRequest,
            crate::api::handlers::devices::DeviceResponse,
            crate::models::DeviceType,
            crate::models::DeviceProtocol,
            crate::models::ConnectionParams,
            crate::models::AtolConnectionParams,
            crate::models::ShtrihMConnectionParams,
            crate::models::GenericConnectionParams,
            crate::models::ConnectionType,
            crate::models::DeviceStatus,
        )
    ),
    info(
        title = "Open KKM Server API",
        version = "0.1.0",
        description = "RESTful API для управления кассовым оборудованием (фискальные регистраторы, эквайринг, дисплеи покупателя)\n\n## Аутентификация\n\nПо умолчанию используется JWT токен в заголовке Authorization: Bearer <token>.\n\nДля эндпоинтов `/api/commands` и `/api/commands/{id}` также поддерживается Basic Auth: Authorization: Basic <base64(username:password)>.\n\nПри логине возвращается access токен (короткоживущий) и refresh токен (долгоживущий).\nAccess токен используется для авторизации запросов.\nRefresh токен используется для получения нового access токена через эндпоинт `/api/auth/refresh`.\n\n## Основные возможности\n\n- Управление устройствами (CRUD)\n- Отправка команд на устройства\n- История операций\n- Мониторинг статуса устройств\n- Управление пользователями",
        contact(
            name = "Open KKM Team",
            url = "https://github.com/openkkm/server"
        ),
        license(
            name = "MIT",
        )
    ),
    servers(
        (url = "http://localhost:8080", description = "Development server"),
        (url = "http://127.0.0.1:8080", description = "Local server"),
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Аутентификация и авторизация"),
        (name = "dashboard", description = "Статистика и панель управления"),
        (name = "devices", description = "Управление устройствами"),
        (name = "commands", description = "Выполнение команд на устройствах"),
        (name = "settings", description = "Настройки сервера"),
        (name = "operations", description = "История операций"),
        (name = "users", description = "Управление пользователями"),
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        // Ensure components exists
        if openapi.components.is_none() {
            openapi.components = Some(Default::default());
        }
        
        let components = openapi.components.as_mut().unwrap();
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
        components.add_security_scheme(
            "basic_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Basic)
                    .build(),
            ),
        );
    }
}

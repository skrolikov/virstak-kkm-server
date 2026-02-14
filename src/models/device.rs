use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Device {
    pub id: String, // UUID as string for SQLite
    pub name: String,
    pub device_type: String, // DeviceType serialized
    pub protocol: String,    // DeviceProtocol serialized
    pub connection_params: String, // JSON string
    pub serial_number: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Device {
    pub fn new(
        name: String,
        device_type: DeviceType,
        protocol: DeviceProtocol,
        connection_params: ConnectionParams,
        serial_number: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            device_type: serde_json::to_string(&device_type).unwrap(),
            protocol: serde_json::to_string(&protocol).unwrap(),
            connection_params: serde_json::to_string(&connection_params).unwrap(),
            serial_number,
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn get_device_type(&self) -> DeviceType {
        serde_json::from_str(&self.device_type).unwrap_or(DeviceType::FiscalRegister)
    }

    pub fn get_protocol(&self) -> DeviceProtocol {
        serde_json::from_str(&self.protocol).unwrap_or(DeviceProtocol::Atol)
    }

    pub fn get_connection_params(&self) -> ConnectionParams {
        serde_json::from_str(&self.connection_params).unwrap_or_default()
    }
}

/// Тип устройства
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeviceType {
    /// Фискальный регистратор
    FiscalRegister,
    /// Эквайринговый терминал
    AcquiringTerminal,
    /// Дисплей покупателя
    CustomerDisplay,
}

/// Протокол устройства
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeviceProtocol {
    /// Atol (фискальные регистраторы)
    Atol,
    /// Штрих-М (фискальные регистраторы)
    ShtrihM,
    /// Сбербанк эквайринг
    SberbankAcquiring,
    /// ИНПАС эквайринг
    InpasAcquiring,
    /// Дисплей покупателя (COM порт)
    GenericComDisplay,
    /// Дисплей покупателя (USB HID)
    GenericUsbHidDisplay,
}

/// Параметры подключения к устройству (tagged enum)
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type")]
pub enum ConnectionParams {
    /// Параметры подключения для Atol
    #[serde(rename = "atol")]
    Atol(AtolConnectionParams),
    
    /// Параметры подключения для Штрих-М
    #[serde(rename = "shtrih_m")]
    ShtrihM(ShtrihMConnectionParams),
    
    /// Универсальные параметры подключения
    #[serde(rename = "generic")]
    Generic(GenericConnectionParams),
}

impl Default for ConnectionParams {
    fn default() -> Self {
        ConnectionParams::Generic(GenericConnectionParams::default())
    }
}

/// Параметры подключения к фискальному регистратору Atol
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct AtolConnectionParams {
    // Connection settings
    /// Модель устройства ("Автоматически" или конкретная модель)
    #[schema(example = "Автоматически")]
    pub model: String,
    /// Тип подключения
    pub connection_type: ConnectionType,
    /// IP адрес (для network)
    pub ip_address: Option<String>,
    /// IP порт (для network)
    pub ip_port: Option<u16>,
    /// COM порт (для com)
    #[schema(example = "COM3")]
    pub com_port: Option<String>,
    /// Скорость COM порта (для com)
    #[schema(example = 115200)]
    pub com_speed: Option<u32>,
    /// USB порт ("Автоматически" или конкретный)
    #[schema(example = "Автоматически")]
    pub usb_port: Option<String>,
    /// MAC адрес Bluetooth (для bluetooth)
    pub bluetooth_mac: Option<String>,
    /// Канал доступа к ОФД
    #[schema(example = "Автоматически")]
    pub ofd_channel: String,

    // Timeouts and passwords
    /// Таймаут команды (мс)
    #[schema(example = 30000)]
    pub command_timeout_ms: u32,
    /// Закрывать порт после команды
    #[schema(example = false)]
    pub close_port_after_command: bool,
    /// Пароль доступа
    #[schema(example = "")]
    pub access_password: String,
    /// Пароль администратора
    #[schema(example = 30)]
    pub admin_password: u32,

    // Print settings
    /// Печатать QR код
    #[schema(example = true)]
    pub print_qr_code: bool,
    /// Ширина бумаги
    #[schema(example = "Автоматически")]
    pub paper_width: String,
    /// Замена признака способа расчета
    #[schema(example = "Не заменять")]
    pub replace_sig_calc_object: String,

    // Acquiring settings
    /// Использовать эквайринг
    #[schema(example = "Не использовать")]
    pub use_acquiring: String,
    /// Устройство эквайринга
    #[schema(example = "Не использовать")]
    pub acquiring_device: String,
    /// Печать отчета о закрытии смены
    #[schema(example = false)]
    #[serde(alias = "end_of_day_on_shift_close")]
    pub print_close_shift_report: bool,

    // Additional settings
    /// Печать чека на ленте
    #[schema(example = "Не печатать")]
    pub print_receipt_on_tape: String,
    /// Инкассация при закрытии смены
    #[schema(example = "Не выполнять")]
    pub cash_withdrawal_on_shift_close: String,
    /// Установить дату/время при закрытии смены
    #[schema(example = false)]
    pub set_datetime_on_shift_close: bool,
    /// Сброс ошибки при открытии/закрытии смены
    #[schema(example = false)]
    pub reset_error_on_shift_open_close: bool,

    // Emulation and routing
    /// Фискальный/нефискальный чек
    #[schema(example = "Автоматически")]
    pub fiscal_non_fiscal_receipt: String,
    /// Маршрутизация команд
    pub command_routing: Option<String>,

    // Other
    /// Название устройства
    pub device_name: Option<String>,
    /// Пароль устройства
    pub device_password: Option<String>,
    /// Не читать QR код
    #[schema(example = false)]
    pub dont_read_qr_code: bool,
}

// Atol string option values (aligned with frontend enums)
pub const ATOL_MODEL_AUTO: &str = "auto";
pub const ATOL_USB_PORT_AUTO: &str = "auto";
pub const ATOL_OFD_CHANNEL_AUTO: &str = "auto";
pub const ATOL_PAPER_WIDTH_AUTO: &str = "auto";
pub const ATOL_REPLACE_SIG_CALC_OBJECT_DO_NOT_REPLACE: &str = "do_not_replace";
pub const ATOL_ACQUIRING_MODE_WITHOUT_ACQUIRING: &str = "without_acquiring";
pub const ATOL_ACQUIRING_DEVICE_ANY: &str = "any";
pub const ATOL_PRINT_RECEIPT_MODE_FROM_COMMAND_OR_PRINT: &str = "from_command_or_print";
pub const ATOL_CASH_WITHDRAWAL_ON_SHIFT_CLOSE_DO_NOTHING: &str = "do_nothing";
pub const ATOL_FISCAL_NON_FISCAL_RECEIPT_FISCAL: &str = "fiscal";

impl Default for AtolConnectionParams {
    fn default() -> Self {
        Self {
            model: ATOL_MODEL_AUTO.to_string(),
            connection_type: ConnectionType::Usb,
            ip_address: None,
            ip_port: Some(5555),
            com_port: None,
            com_speed: Some(115200),
            usb_port: Some(ATOL_USB_PORT_AUTO.to_string()),
            bluetooth_mac: None,
            ofd_channel: ATOL_OFD_CHANNEL_AUTO.to_string(),
            command_timeout_ms: 15000,
            close_port_after_command: false,
            access_password: String::new(),
            admin_password: 30,
            print_qr_code: true,
            paper_width: ATOL_PAPER_WIDTH_AUTO.to_string(),
            replace_sig_calc_object: ATOL_REPLACE_SIG_CALC_OBJECT_DO_NOT_REPLACE.to_string(),
            use_acquiring: ATOL_ACQUIRING_MODE_WITHOUT_ACQUIRING.to_string(),
            acquiring_device: ATOL_ACQUIRING_DEVICE_ANY.to_string(),
            print_close_shift_report: false,
            print_receipt_on_tape: ATOL_PRINT_RECEIPT_MODE_FROM_COMMAND_OR_PRINT.to_string(),
            cash_withdrawal_on_shift_close: ATOL_CASH_WITHDRAWAL_ON_SHIFT_CLOSE_DO_NOTHING.to_string(),
            set_datetime_on_shift_close: false,
            reset_error_on_shift_open_close: false,
            fiscal_non_fiscal_receipt: ATOL_FISCAL_NON_FISCAL_RECEIPT_FISCAL.to_string(),
            command_routing: None,
            device_name: None,
            device_password: None,
            dont_read_qr_code: false,
        }
    }
}

/// Параметры подключения к фискальному регистратору Штрих-М
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ShtrihMConnectionParams {
    /// Тип подключения
    pub connection_type: ConnectionType,
    /// COM порт
    #[schema(example = "COM3")]
    pub com_port: Option<String>,
    /// Скорость COM порта
    #[schema(example = 115200)]
    pub com_speed: Option<u32>,
    /// IP адрес
    #[schema(example = "192.168.1.100")]
    pub ip_address: Option<String>,
    /// IP порт
    #[schema(example = 7778)]
    pub ip_port: Option<u16>,
    /// Таймаут (мс)
    #[schema(example = 10000)]
    pub timeout_ms: u32,
    /// Пароль оператора
    #[schema(example = 1)]
    pub operator_password: u32,
    /// Пароль администратора
    #[schema(example = 30)]
    pub admin_password: u32,
}

impl Default for ShtrihMConnectionParams {
    fn default() -> Self {
        Self {
            connection_type: ConnectionType::Com,
            com_port: Some("COM1".to_string()),
            com_speed: Some(115200),
            ip_address: None,
            ip_port: Some(7778),
            timeout_ms: 10000,
            operator_password: 1,
            admin_password: 30,
        }
    }
}

/// Универсальные параметры подключения
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GenericConnectionParams {
    /// Тип подключения
    pub connection_type: ConnectionType,
    /// Адрес (COM порт, IP адрес, и т.д.)
    #[schema(example = "COM1")]
    pub address: String,
}

impl Default for GenericConnectionParams {
    fn default() -> Self {
        Self {
            connection_type: ConnectionType::Com,
            address: "COM1".to_string(),
        }
    }
}

/// Тип подключения к устройству
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionType {
    /// COM порт
    Com,
    /// USB
    Usb,
    /// Сетевое подключение (TCP/IP)
    Network,
    /// Bluetooth
    Bluetooth,
}

/// Статус устройства
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DeviceStatus {
    /// ID устройства
    #[schema(example = "device-123")]
    pub device_id: String,
    /// Устройство онлайн
    #[schema(example = true)]
    pub is_online: bool,
    /// Устройство подключено
    #[schema(example = true)]
    pub is_connected: bool,
    /// Смена открыта
    #[schema(example = true)]
    pub shift_opened: bool,
    /// Номер смены
    #[schema(example = 42)]
    pub shift_number: Option<u32>,
    /// Фискальный режим
    #[schema(example = true)]
    pub fiscal_mode: bool,
    /// Бумага в наличии
    #[schema(example = true)]
    pub paper_present: bool,
    /// Ошибки
    pub errors: Vec<String>,
    /// Предупреждения
    pub warnings: Vec<String>,
    /// Время последней проверки
    pub last_check_at: DateTime<Utc>,
    /// Дополнительная информация
    pub additional_info: serde_json::Value,
}

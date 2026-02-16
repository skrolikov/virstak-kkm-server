use super::ConnectionType;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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

    /// Параметры для эмулятора ККТ
    #[serde(rename = "kkt_emulator")]
    KktEmulator(KktEmulatorConnectionParams),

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

pub const KKT_EMULATOR_DEFAULT_ORGANIZATION_NAME: &str = "ООО \"Северный Вектор\"";
pub const KKT_EMULATOR_DEFAULT_ORGANIZATION_INN: &str = "7812459076";
pub const KKT_EMULATOR_DEFAULT_INSTALLATION_ADDRESS: &str = "г. Казань, ул. Пушкина, д. 19";
pub const KKT_EMULATOR_DEFAULT_INSTALLATION_PLACE: &str = "ТЦ \"Галерея\", 2 этаж";
pub const KKT_EMULATOR_DEFAULT_SHOP_EMAIL: &str = "store@vector.example";
pub const KKT_EMULATOR_DEFAULT_FFD_VERSION: &str = "1.2";
pub const KKT_EMULATOR_DEFAULT_REGISTRATION_NUMBER: &str = "0000000012345678";
pub const KKT_EMULATOR_DEFAULT_SERIAL_NUMBER: &str = "9999078901234567";
pub const KKT_EMULATOR_DEFAULT_FN_NUMBER: &str = "9999078901234567";

/// Параметры эмулятора ККТ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct KktEmulatorConnectionParams {
    /// Организация
    pub organization_name: String,
    /// ИНН организации
    pub organization_inn: String,
    /// Адрес установки
    pub installation_address: String,
    /// Место установки
    pub installation_place: String,
    /// Email магазина
    pub shop_email: String,
    /// Версия ФФД
    pub ffd_version: String,
    /// Регистрационный номер ККТ
    pub registration_number: String,
    /// Заводской номер ККТ
    pub serial_number: String,
    /// Номер ФН
    pub fn_number: String,
    /// Замена признака способа расчета
    pub replace_sig_calc_object: String,
    /// Использовать эквайринг
    pub use_acquiring: String,
    /// Устройство эквайринга
    pub acquiring_device: String,
    /// Печать чека
    pub print_receipt_on_tape: String,
    /// Фискальный/нефискальный чек
    pub fiscal_non_fiscal_receipt: String,
}

impl Default for KktEmulatorConnectionParams {
    fn default() -> Self {
        Self {
            organization_name: KKT_EMULATOR_DEFAULT_ORGANIZATION_NAME.to_string(),
            organization_inn: KKT_EMULATOR_DEFAULT_ORGANIZATION_INN.to_string(),
            installation_address: KKT_EMULATOR_DEFAULT_INSTALLATION_ADDRESS.to_string(),
            installation_place: KKT_EMULATOR_DEFAULT_INSTALLATION_PLACE.to_string(),
            shop_email: KKT_EMULATOR_DEFAULT_SHOP_EMAIL.to_string(),
            ffd_version: KKT_EMULATOR_DEFAULT_FFD_VERSION.to_string(),
            registration_number: KKT_EMULATOR_DEFAULT_REGISTRATION_NUMBER.to_string(),
            serial_number: KKT_EMULATOR_DEFAULT_SERIAL_NUMBER.to_string(),
            fn_number: KKT_EMULATOR_DEFAULT_FN_NUMBER.to_string(),
            replace_sig_calc_object: ATOL_REPLACE_SIG_CALC_OBJECT_DO_NOT_REPLACE.to_string(),
            use_acquiring: ATOL_ACQUIRING_MODE_WITHOUT_ACQUIRING.to_string(),
            acquiring_device: ATOL_ACQUIRING_DEVICE_ANY.to_string(),
            print_receipt_on_tape: ATOL_PRINT_RECEIPT_MODE_FROM_COMMAND_OR_PRINT.to_string(),
            fiscal_non_fiscal_receipt: ATOL_FISCAL_NON_FISCAL_RECEIPT_FISCAL.to_string(),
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

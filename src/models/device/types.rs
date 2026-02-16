use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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
    /// Эмулятор ККТ
    KktEmulator,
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

use crate::models::{DeviceType, DeviceProtocol};
use crate::Result;
use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct DeviceTypeInfo {
    /// Значение типа устройства
    pub value: String,
    /// Название типа устройства
    pub label: String,
    /// Описание типа устройства
    pub description: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeviceProtocolInfo {
    /// Значение протокола
    pub value: String,
    /// Название протокола
    pub label: String,
    /// Описание протокола
    pub description: String,
    /// Категория протокола
    pub category: String,
    /// Отключен ли протокол
    pub disabled: bool,
}

#[utoipa::path(
    get,
    path = "/api/device-types",
    tag = "device-types",
    responses(
        (status = 200, description = "Список типов устройств", body = Vec<DeviceTypeInfo>),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_device_types() -> Result<Json<Vec<DeviceTypeInfo>>> {
    let types = vec![
        DeviceTypeInfo {
            value: "fiscal_register".to_string(),
            label: "Фискальный регистратор".to_string(),
            description: "ККТ для печати фискальных чеков".to_string(),
        },
        DeviceTypeInfo {
            value: "acquiring_terminal".to_string(),
            label: "Эквайринговый терминал".to_string(),
            description: "Терминал для приема платежей".to_string(),
        },
        DeviceTypeInfo {
            value: "customer_display".to_string(),
            label: "Дисплей покупателя".to_string(),
            description: "Дисплей для отображения информации".to_string(),
        },
    ];

    Ok(Json(types))
}

#[utoipa::path(
    get,
    path = "/api/device-protocols",
    tag = "device-protocols",
    responses(
        (status = 200, description = "Список протоколов устройств", body = Vec<DeviceProtocolInfo>),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_device_protocols() -> Result<Json<Vec<DeviceProtocolInfo>>> {
    let protocols = vec![
        // Fiscal register protocols
        DeviceProtocolInfo {
            value: "KkmAtol_5".to_string(),
            label: "Atol (Платформа 3/5)".to_string(),
            description: "Atol (Платформа 3/5): ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: false,
        },
        DeviceProtocolInfo {
            value: "KkmStrihM".to_string(),
            label: "Штрих-М".to_string(),
            description: "Штрих-М: ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Dreamkas".to_string(),
            label: "Dreamkas (Viki Print)".to_string(),
            description: "Dreamkas (Viki Print): ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "KkmKIT".to_string(),
            label: "КИТ (КАСБИ)".to_string(),
            description: "КИТ (КАСБИ): ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "RrElectro".to_string(),
            label: "RR-Electro".to_string(),
            description: "RR-Electro: ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Retail".to_string(),
            label: "Ритейл".to_string(),
            description: "Ритейл: ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Elves".to_string(),
            label: "ЭЛВЕС".to_string(),
            description: "ЭЛВЕС: ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Paykiosk".to_string(),
            label: "Paykiosk.ru".to_string(),
            description: "Paykiosk.ru: ККТ (ФФД 1.2)".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Crystals".to_string(),
            label: "Crystals (Pirit)".to_string(),
            description: "Crystals (Pirit): ККТ".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "Evotor".to_string(),
            label: "Эвотор".to_string(),
            description: "Эвотор: ККТ".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "KktEmulator".to_string(),
            label: "Эмулятор".to_string(),
            description: "Эмулятор: ККТ".to_string(),
            category: "fiscal_register".to_string(),
            disabled: true,
        },
        // Acquiring terminal protocols
        DeviceProtocolInfo {
            value: "GateTTK2".to_string(),
            label: "TTK2".to_string(),
            description: "TTK2: Эквайринговые терминалы (бета)".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateSbRf".to_string(),
            label: "СБРФ".to_string(),
            description: "СБРФ: Эквайринговые терминалы".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateINPAS".to_string(),
            label: "INPAS".to_string(),
            description: "INPAS: Эквайринговые терминалы".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateUCS".to_string(),
            label: "UCS".to_string(),
            description: "UCS: Эквайринговые терминалы".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateArcus2".to_string(),
            label: "ARCUS 2".to_string(),
            description: "ARCUS 2: Эквайринговые терминалы".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateEmulator".to_string(),
            label: "Эмулятор".to_string(),
            description: "Эмулятор: Эквайринговый терминал".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateSbpSber".to_string(),
            label: "СБП: Сбербанк".to_string(),
            description: "СБП: Сбербанк".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        DeviceProtocolInfo {
            value: "GateSbpTinkoff".to_string(),
            label: "СБП: Тинькофф (Beta)".to_string(),
            description: "СБП: Тинькофф (Beta)".to_string(),
            category: "acquiring_terminal".to_string(),
            disabled: true,
        },
        // Customer display protocols
        DeviceProtocolInfo {
            value: "generic_com_display".to_string(),
            label: "COM дисплей".to_string(),
            description: "Дисплей покупателя (COM порт)".to_string(),
            category: "customer_display".to_string(),
            disabled: false,
        },
        DeviceProtocolInfo {
            value: "generic_usb_hid_display".to_string(),
            label: "USB дисплей".to_string(),
            description: "Дисплей покупателя (USB HID)".to_string(),
            category: "customer_display".to_string(),
            disabled: false,
        },
    ];

    Ok(Json(protocols))
}
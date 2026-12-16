use libloading::{Library, Symbol};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::Arc;

pub const LIBFPTR_OK: i32 = 0;
pub const LIBFPTR_PARAM_DOCUMENT_CLOSED: i32 = 65644;
pub const LIBFPTR_PARAM_DOCUMENT_PRINTED: i32 = 65709;
pub const LIBFPTR_PARAM_DATA_TYPE: i32 = 65587;
pub const LIBFPTR_PARAM_SERIAL_NUMBER: i32 = 65559;
pub const LIBFPTR_PARAM_MODEL_NAME: i32 = 65603;
pub const LIBFPTR_PARAM_SHIFT_STATE: i32 = 65592;
pub const LIBFPTR_PARAM_SHIFT_NUMBER: i32 = 65599;
pub const LIBFPTR_PARAM_RECEIPT_NUMBER: i32 = 65597;
pub const LIBFPTR_PARAM_DOCUMENT_NUMBER: i32 = 65598;
pub const LIBFPTR_PARAM_FISCAL_SIGN: i32 = 65626;
pub const LIBFPTR_PARAM_RECEIPT_SUM: i32 = 65600;
pub const LIBFPTR_PARAM_REGISTRATION_NUMBER: i32 = 65756;
pub const LIBFPTR_PARAM_REPORT_TYPE: i32 = 65546;
pub const LIBFPTR_PARAM_REPORT_ELECTRONICALLY: i32 = 65749;
pub const LIBFPTR_PARAM_RECEIPT_TYPE: i32 = 65545;
pub const LIBFPTR_PARAM_COMMODITY_NAME: i32 = 65631;
pub const LIBFPTR_PARAM_QUANTITY: i32 = 65633;
pub const LIBFPTR_PARAM_PRICE: i32 = 65632;
pub const LIBFPTR_PARAM_TAX_TYPE: i32 = 65569;
pub const LIBFPTR_PARAM_PAYMENT_TYPE: i32 = 65564;
pub const LIBFPTR_PARAM_PAYMENT_SUM: i32 = 65565;
// These are libfptr parameter IDs. 1214/1212 are fiscal tag numbers, not
// parameter IDs; passing the tag number makes ATOL try to program it directly.
pub const LIBFPTR_PARAM_PAYMENT_METHOD_TYPE: i32 = 65610;
pub const LIBFPTR_PARAM_PAYMENT_OBJECT: i32 = 65611;
pub const LIBFPTR_PARAM_FN_NUMBER: i32 = 65893;
pub const LIBFPTR_PARAM_CASHIER_NAME: i32 = 1021;
pub const LIBFPTR_PARAM_CASHIER_VATIN: i32 = 1203;

pub const LIBFPTR_SETTING_MODEL: &str = "Model";
pub const LIBFPTR_SETTING_PORT: &str = "Port";
pub const LIBFPTR_SETTING_BAUDRATE: &str = "BaudRate";
pub const LIBFPTR_SETTING_IPADDRESS: &str = "IPAddress";
pub const LIBFPTR_SETTING_IPPORT: &str = "IPPort";
pub const LIBFPTR_SETTING_ACCESS_PASSWORD: &str = "AccessPassword";
pub const LIBFPTR_SETTING_USER_PASSWORD: &str = "UserPassword";
pub const LIBFPTR_SETTING_OFD_CHANNEL: &str = "OfdChannel";

pub const LIBFPTR_PORT_COM: i32 = 0;
pub const LIBFPTR_PORT_USB: i32 = 1;
pub const LIBFPTR_PORT_TCPIP: i32 = 2;

pub const LIBFPTR_DT_STATUS: i32 = 0;
pub const LIBFPTR_DT_SERIAL_NUMBER: i32 = 16;

pub const LIBFPTR_RT_SELL: i32 = 1;
pub const LIBFPTR_RT_SELL_RETURN: i32 = 2;

pub const LIBFPTR_PT_CASH: i32 = 0;
pub const LIBFPTR_PT_ELECTRONICALLY: i32 = 1;

pub const LIBFPTR_TAX_VAT18: i32 = 1;
pub const LIBFPTR_TAX_NO: i32 = 6;
pub const LIBFPTR_TAX_VAT0: i32 = 5;
pub const LIBFPTR_TAX_VAT10: i32 = 2;
pub const LIBFPTR_TAX_VAT118: i32 = 3;
pub const LIBFPTR_TAX_VAT110: i32 = 4;
pub const LIBFPTR_TAX_VAT20: i32 = 7;
pub const LIBFPTR_TAX_VAT120: i32 = 8;
pub const LIBFPTR_TAX_VAT5: i32 = 9;
pub const LIBFPTR_TAX_VAT7: i32 = 10;
pub const LIBFPTR_TAX_VAT105: i32 = 11;
pub const LIBFPTR_TAX_VAT107: i32 = 12;
pub const LIBFPTR_TAX_VAT22: i32 = 13;
pub const LIBFPTR_TAX_VAT122: i32 = 14;
pub const LIBFPTR_TAX_VAT10_110: i32 = 4;
pub const LIBFPTR_TAX_VAT20_120: i32 = 8;
pub const LIBFPTR_TAX_VAT22_122: i32 = 14;

pub const LIBFPTR_PMT_FULL_PAYMENT: i32 = 4;
pub const LIBFPTR_PMT_PREPAYMENT: i32 = 2;
pub const LIBFPTR_PMT_ADVANCE: i32 = 3;
pub const LIBFPTR_PMT_CREDIT: i32 = 6;
pub const LIBFPTR_PMT_PARTIAL_PAYMENT: i32 = 5;
pub const LIBFPTR_PMT_CREDIT_PAYMENT: i32 = 7;

pub const LIBFPTR_PO_COMMODITY: i32 = 1;
pub const LIBFPTR_PO_SERVICE: i32 = 2;
pub const LIBFPTR_PO_JOB: i32 = 3;
pub const LIBFPTR_PO_GAMBLING_BET: i32 = 4;
pub const LIBFPTR_PO_GAMBLING_PRIZE: i32 = 5;
pub const LIBFPTR_PO_LOTTERY_BET: i32 = 6;
pub const LIBFPTR_PO_LOTTERY_PRIZE: i32 = 7;
pub const LIBFPTR_PO_INTELLECTUAL_ACTIVITY: i32 = 8;
pub const LIBFPTR_PO_PAYMENT: i32 = 9;
pub const LIBFPTR_PO_AGENT_COMMISSION: i32 = 10;
pub const LIBFPTR_PO_COMPOSITE: i32 = 11;
pub const LIBFPTR_PO_ANOTHER: i32 = 12;

pub const LIBFPTR_RT_CLOSE_SHIFT: i32 = 0;
pub const LIBFPTR_RT_X: i32 = 1;

pub const LIBFPTR_RPF_ELECTRONIC_AND_PRINT: i32 = 0;
pub const LIBFPTR_RPF_ONLY_ELECTRONIC: i32 = 1;
pub const LIBFPTR_RPF_ONLY_PRINT: i32 = 2;

pub const LIBFPTR_MODEL_ATOL_47FA: i32 = 48;
pub const LIBFPTR_MODEL_ALLIANCE_20F: i32 = 50;
pub const LIBFPTR_MODEL_ATOL_25F: i32 = 57;
pub const LIBFPTR_MODEL_ATOL_30F: i32 = 61;
pub const LIBFPTR_MODEL_ATOL_55F: i32 = 62;
pub const LIBFPTR_MODEL_ATOL_22F: i32 = 63;
pub const LIBFPTR_MODEL_ATOL_52F: i32 = 64;
pub const LIBFPTR_MODEL_ATOL_55V2F: i32 = 66;
pub const LIBFPTR_MODEL_ATOL_11F: i32 = 67;
pub const LIBFPTR_MODEL_ATOL_77F: i32 = 69;
pub const LIBFPTR_MODEL_ATOL_42FA: i32 = 70;
pub const LIBFPTR_MODEL_ATOL_90F: i32 = 72;
pub const LIBFPTR_MODEL_ATOL_60F: i32 = 75;
pub const LIBFPTR_MODEL_KAZNACHEY_FA: i32 = 76;
pub const LIBFPTR_MODEL_ATOL_42FS: i32 = 77;
pub const LIBFPTR_MODEL_ATOL_15F: i32 = 78;
pub const LIBFPTR_MODEL_ATOL_50F: i32 = 80;
pub const LIBFPTR_MODEL_ATOL_20F: i32 = 81;
pub const LIBFPTR_MODEL_ATOL_91F: i32 = 82;
pub const LIBFPTR_MODEL_ATOL_92F: i32 = 84;
pub const LIBFPTR_MODEL_ATOL_SIGMA_10: i32 = 86;
pub const LIBFPTR_MODEL_ATOL_27F: i32 = 87;
pub const LIBFPTR_MODEL_ATOL_PT_5F: i32 = 89;
pub const LIBFPTR_MODEL_ATOL_SIGMA_7F: i32 = 90;
pub const LIBFPTR_MODEL_ATOL_SIGMA_8F: i32 = 91;
pub const LIBFPTR_MODEL_ATOL_STB_6F: i32 = 92;
pub const LIBFPTR_MODEL_ATOL_1F: i32 = 93;
pub const LIBFPTR_MODEL_ATOL_22V2F: i32 = 95;
pub const LIBFPTR_MODEL_ATOL_2F: i32 = 96;
pub const LIBFPTR_MODEL_ATOL_35F: i32 = 97;
pub const LIBFPTR_MODEL_ATOL_27_FP7_F: i32 = 99;
pub const LIBFPTR_MODEL_ATOL_AUTO: i32 = 500;

type CreateFn = unsafe extern "C" fn(*mut *mut std::ffi::c_void) -> i32;
type DestroyFn = unsafe extern "C" fn(*mut *mut std::ffi::c_void) -> i32;
type OpenFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type CloseFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type IsOpenedFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type SetSingleSettingFn = unsafe extern "C" fn(*mut std::ffi::c_void, *const u16, *const u16);
type ApplySingleSettingsFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type SetParamIntFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32, u32);
type SetParamDoubleFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32, f64);
type SetParamStrFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32, *const u16);
type GetParamIntFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> u32;
type GetParamStrFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32, *mut u16, i32) -> i32;
type ErrorCodeFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type ErrorDescriptionFn = unsafe extern "C" fn(*mut std::ffi::c_void, *mut u16, i32) -> i32;
type QueryDataFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type OpenReceiptFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type RegistrationFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type PaymentFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type CloseReceiptFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type OpenShiftFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type ReportFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type OperatorLoginFn = unsafe extern "C" fn(*mut std::ffi::c_void) -> i32;
type ResetErrorFn = unsafe extern "C" fn(*mut std::ffi::c_void);
type GetParamBoolFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> i32;
type GetParamDoubleFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32) -> f64;
type SetParamBoolFn = unsafe extern "C" fn(*mut std::ffi::c_void, i32, i32);
type GetVersionFn = unsafe extern "C" fn() -> *const std::ffi::c_char;

/// FFI wrapper for fptr10.dll
pub struct Fptr10Library {
    _library: Arc<Library>,
    handle: *mut std::ffi::c_void,
    create: Symbol<'static, CreateFn>,
    destroy: Symbol<'static, DestroyFn>,
    open: Symbol<'static, OpenFn>,
    close: Symbol<'static, CloseFn>,
    is_opened: Symbol<'static, IsOpenedFn>,
    set_single_setting: Symbol<'static, SetSingleSettingFn>,
    apply_single_settings: Symbol<'static, ApplySingleSettingsFn>,
    set_param_int: Symbol<'static, SetParamIntFn>,
    set_param_double: Symbol<'static, SetParamDoubleFn>,
    set_param_str: Symbol<'static, SetParamStrFn>,
    get_param_int: Symbol<'static, GetParamIntFn>,
    get_param_str: Symbol<'static, GetParamStrFn>,
    error_code: Symbol<'static, ErrorCodeFn>,
    error_description: Symbol<'static, ErrorDescriptionFn>,
    query_data: Symbol<'static, QueryDataFn>,
    open_receipt: Symbol<'static, OpenReceiptFn>,
    registration: Symbol<'static, RegistrationFn>,
    payment: Symbol<'static, PaymentFn>,
    close_receipt: Symbol<'static, CloseReceiptFn>,
    open_shift: Symbol<'static, OpenShiftFn>,
    report: Symbol<'static, ReportFn>,
    operator_login: Symbol<'static, OperatorLoginFn>,
    cancel_receipt: Symbol<'static, CloseReceiptFn>,
    check_document_closed: Symbol<'static, CloseReceiptFn>,
    continue_print: Symbol<'static, CloseReceiptFn>,
    get_param_bool: Symbol<'static, GetParamBoolFn>,
    reset_error: Symbol<'static, ResetErrorFn>,
    fn_query_data: Symbol<'static, QueryDataFn>,
    get_version: Symbol<'static, GetVersionFn>,
    get_param_double: Symbol<'static, GetParamDoubleFn>,
    set_param_bool: Symbol<'static, SetParamBoolFn>,
}

unsafe impl Send for Fptr10Library {}
unsafe impl Sync for Fptr10Library {}

impl Fptr10Library {
    /// Load a compatible DTO10 driver and its dependencies.
    pub fn new() -> Result<Self, String> {
        let library = super::atol_library::load()?;
        
        let library_arc = Arc::new(library);
        
        let create: Symbol<CreateFn> = unsafe {
            library_arc
                .get(b"libfptr_create\0")
                .map_err(|e| format!("Failed to load libfptr_create: {}", e))?
        };
        
        let destroy: Symbol<DestroyFn> = unsafe {
            library_arc
                .get(b"libfptr_destroy\0")
                .map_err(|e| format!("Failed to load libfptr_destroy: {}", e))?
        };
        
        let open: Symbol<OpenFn> = unsafe {
            library_arc
                .get(b"libfptr_open\0")
                .map_err(|e| format!("Failed to load libfptr_open: {}", e))?
        };
        
        let close: Symbol<CloseFn> = unsafe {
            library_arc
                .get(b"libfptr_close\0")
                .map_err(|e| format!("Failed to load libfptr_close: {}", e))?
        };
        
        let is_opened: Symbol<IsOpenedFn> = unsafe {
            library_arc
                .get(b"libfptr_is_opened\0")
                .map_err(|e| format!("Failed to load libfptr_is_opened: {}", e))?
        };
        
        let set_single_setting: Symbol<SetSingleSettingFn> = unsafe {
            library_arc
                .get(b"libfptr_set_single_setting\0")
                .map_err(|e| format!("Failed to load libfptr_set_single_setting: {}", e))?
        };

        let apply_single_settings: Symbol<ApplySingleSettingsFn> = unsafe {
            library_arc
                .get(b"libfptr_apply_single_settings\0")
                .map_err(|e| format!("Failed to load libfptr_apply_single_settings: {}", e))?
        };

        let set_param_int: Symbol<SetParamIntFn> = unsafe {
            library_arc
                .get(b"libfptr_set_param_int\0")
                .map_err(|e| format!("Failed to load libfptr_set_param_int: {}", e))?
        };
        
        let set_param_double: Symbol<SetParamDoubleFn> = unsafe {
            library_arc
                .get(b"libfptr_set_param_double\0")
                .map_err(|e| format!("Failed to load libfptr_set_param_double: {}", e))?
        };
        
        let set_param_str: Symbol<SetParamStrFn> = unsafe {
            library_arc
                .get(b"libfptr_set_param_str\0")
                .map_err(|e| format!("Failed to load libfptr_set_param_str: {}", e))?
        };
        
        let get_param_int: Symbol<GetParamIntFn> = unsafe {
            library_arc
                .get(b"libfptr_get_param_int\0")
                .map_err(|e| format!("Failed to load libfptr_get_param_int: {}", e))?
        };
        
        let get_param_str: Symbol<GetParamStrFn> = unsafe {
            library_arc
                .get(b"libfptr_get_param_str\0")
                .map_err(|e| format!("Failed to load libfptr_get_param_str: {}", e))?
        };
        
        let error_code: Symbol<ErrorCodeFn> = unsafe {
            library_arc
                .get(b"libfptr_error_code\0")
                .map_err(|e| format!("Failed to load libfptr_error_code: {}", e))?
        };
        
        let error_description: Symbol<ErrorDescriptionFn> = unsafe {
            library_arc
                .get(b"libfptr_error_description\0")
                .map_err(|e| format!("Failed to load libfptr_error_description: {}", e))?
        };
        
        let query_data: Symbol<QueryDataFn> = unsafe {
            library_arc
                .get(b"libfptr_query_data\0")
                .map_err(|e| format!("Failed to load libfptr_query_data: {}", e))?
        };
        
        let open_receipt: Symbol<OpenReceiptFn> = unsafe {
            library_arc
                .get(b"libfptr_open_receipt\0")
                .map_err(|e| format!("Failed to load libfptr_open_receipt: {}", e))?
        };
        
        let registration: Symbol<RegistrationFn> = unsafe {
            library_arc
                .get(b"libfptr_registration\0")
                .map_err(|e| format!("Failed to load libfptr_registration: {}", e))?
        };
        
        let payment: Symbol<PaymentFn> = unsafe {
            library_arc
                .get(b"libfptr_payment\0")
                .map_err(|e| format!("Failed to load libfptr_payment: {}", e))?
        };
        
        let close_receipt: Symbol<CloseReceiptFn> = unsafe {
            library_arc
                .get(b"libfptr_close_receipt\0")
                .map_err(|e| format!("Failed to load libfptr_close_receipt: {}", e))?
        };
        
        let open_shift: Symbol<OpenShiftFn> = unsafe {
            library_arc
                .get(b"libfptr_open_shift\0")
                .map_err(|e| format!("Failed to load libfptr_open_shift: {}", e))?
        };
        
        let report: Symbol<ReportFn> = unsafe {
            library_arc
                .get(b"libfptr_report\0")
                .map_err(|e| format!("Failed to load libfptr_report: {}", e))?
        };

        let operator_login: Symbol<OperatorLoginFn> = unsafe {
            library_arc
                .get(b"libfptr_operator_login\0")
                .map_err(|e| format!("Failed to load libfptr_operator_login: {}", e))?
        };
        
        let create: Symbol<'static, CreateFn> = unsafe { std::mem::transmute(create) };
        let destroy: Symbol<'static, DestroyFn> = unsafe { std::mem::transmute(destroy) };
        let open: Symbol<'static, OpenFn> = unsafe { std::mem::transmute(open) };
        let close: Symbol<'static, CloseFn> = unsafe { std::mem::transmute(close) };
        let is_opened: Symbol<'static, IsOpenedFn> = unsafe { std::mem::transmute(is_opened) };
        let set_single_setting: Symbol<'static, SetSingleSettingFn> = unsafe { std::mem::transmute(set_single_setting) };
        let apply_single_settings: Symbol<'static, ApplySingleSettingsFn> = unsafe { std::mem::transmute(apply_single_settings) };
        let set_param_int: Symbol<'static, SetParamIntFn> = unsafe { std::mem::transmute(set_param_int) };
        let set_param_double: Symbol<'static, SetParamDoubleFn> = unsafe { std::mem::transmute(set_param_double) };
        let set_param_str: Symbol<'static, SetParamStrFn> = unsafe { std::mem::transmute(set_param_str) };
        let get_param_int: Symbol<'static, GetParamIntFn> = unsafe { std::mem::transmute(get_param_int) };
        let get_param_str: Symbol<'static, GetParamStrFn> = unsafe { std::mem::transmute(get_param_str) };
        let error_code: Symbol<'static, ErrorCodeFn> = unsafe { std::mem::transmute(error_code) };
        let error_description: Symbol<'static, ErrorDescriptionFn> = unsafe { std::mem::transmute(error_description) };
        let query_data: Symbol<'static, QueryDataFn> = unsafe { std::mem::transmute(query_data) };
        let open_receipt: Symbol<'static, OpenReceiptFn> = unsafe { std::mem::transmute(open_receipt) };
        let registration: Symbol<'static, RegistrationFn> = unsafe { std::mem::transmute(registration) };
        let payment: Symbol<'static, PaymentFn> = unsafe { std::mem::transmute(payment) };
        let close_receipt: Symbol<'static, CloseReceiptFn> = unsafe { std::mem::transmute(close_receipt) };
        let open_shift: Symbol<'static, OpenShiftFn> = unsafe { std::mem::transmute(open_shift) };
        let report: Symbol<'static, ReportFn> = unsafe { std::mem::transmute(report) };
        let operator_login: Symbol<'static, OperatorLoginFn> = unsafe { std::mem::transmute(operator_login) };
        
        let cancel_receipt = unsafe { std::mem::transmute::<Symbol<CloseReceiptFn>, Symbol<'static, CloseReceiptFn>>(
            library_arc.get(b"libfptr_cancel_receipt\0").map_err(|e| e.to_string())?) };
        let check_document_closed = unsafe { std::mem::transmute::<Symbol<CloseReceiptFn>, Symbol<'static, CloseReceiptFn>>(
            library_arc.get(b"libfptr_check_document_closed\0").map_err(|e| e.to_string())?) };
        let continue_print = unsafe { std::mem::transmute::<Symbol<CloseReceiptFn>, Symbol<'static, CloseReceiptFn>>(
            library_arc.get(b"libfptr_continue_print\0").map_err(|e| e.to_string())?) };
        let get_param_bool = unsafe { std::mem::transmute::<Symbol<GetParamBoolFn>, Symbol<'static, GetParamBoolFn>>(
            library_arc.get(b"libfptr_get_param_bool\0").map_err(|e| e.to_string())?) };
        let reset_error = unsafe { std::mem::transmute::<Symbol<ResetErrorFn>, Symbol<'static, ResetErrorFn>>(
            library_arc.get(b"libfptr_reset_error\0").map_err(|e| e.to_string())?) };
        let fn_query_data = unsafe { std::mem::transmute::<Symbol<QueryDataFn>, Symbol<'static, QueryDataFn>>(
            library_arc.get(b"libfptr_fn_query_data\0").map_err(|e| e.to_string())?) };
        let get_version = unsafe { std::mem::transmute::<Symbol<GetVersionFn>, Symbol<'static, GetVersionFn>>(
            library_arc.get(b"libfptr_get_version_string\0").map_err(|e| e.to_string())?) };
        let get_param_double = unsafe { std::mem::transmute::<Symbol<GetParamDoubleFn>, Symbol<'static, GetParamDoubleFn>>(
            library_arc.get(b"libfptr_get_param_double\0").map_err(|e| e.to_string())?) };
        let set_param_bool = unsafe { std::mem::transmute::<Symbol<SetParamBoolFn>, Symbol<'static, SetParamBoolFn>>(
            library_arc.get(b"libfptr_set_param_bool\0").map_err(|e| e.to_string())?) };
        let mut handle: *mut std::ffi::c_void = std::ptr::null_mut();
        let result = unsafe { create(&mut handle) };
        
        if result != LIBFPTR_OK {
            return Err(format!("Failed to create fptr10 instance: error code {}", result));
        }
        
        Ok(Self {
            _library: library_arc,
            handle,
            create,
            destroy,
            open,
            close,
            is_opened,
            set_single_setting,
            apply_single_settings,
            set_param_int,
            set_param_double,
            set_param_str,
            get_param_int,
            get_param_str,
            error_code,
            error_description,
            query_data,
            open_receipt,
            registration,
            payment,
            close_receipt,
            open_shift,
            report,
            operator_login,
            cancel_receipt,
            check_document_closed,
            continue_print,
            get_param_bool,
            reset_error,
            fn_query_data,
            get_version,
            get_param_double,
            set_param_bool,
        })
    }
    
    /// Convert Rust string to wide string (UTF-16)
    fn to_wide_string(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }
    
    /// Convert wide string to Rust string
    fn from_wide_string(wide: &[u16]) -> String {
        let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end])
    }
    
    /// Check last error and return it
    fn check_error(&self) -> Result<(), String> {
        let code = unsafe { (self.error_code)(self.handle) };
        if code != LIBFPTR_OK {
            let mut buffer = vec![0u16; 256];
            unsafe {
                (self.error_description)(self.handle, buffer.as_mut_ptr(), buffer.len() as i32);
            }
            let message = Self::from_wide_string(&buffer);
            return Err(format!("Atol driver error {}: {}", code, message));
        }
        Ok(())
    }
    
    /// Set setting value
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let key_wide = Self::to_wide_string(key);
        let value_wide = Self::to_wide_string(value);
        
        unsafe {
            (self.set_single_setting)(self.handle, key_wide.as_ptr(), value_wide.as_ptr());
        }

        self.check_error()
    }

    pub fn apply_single_settings(&self) -> Result<(), String> {
        let result = unsafe { (self.apply_single_settings)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }

    /// Set integer parameter
    pub fn set_param_int(&self, param: i32, value: u32) -> Result<(), String> {
        unsafe {
            (self.set_param_int)(self.handle, param, value);
        }
        self.check_error()
    }
    
    /// Set double parameter
    pub fn set_param_double(&self, param: i32, value: f64) -> Result<(), String> {
        unsafe {
            (self.set_param_double)(self.handle, param, value);
        }
        self.check_error()
    }
    
    /// Set string parameter
    pub fn set_param_str(&self, param: i32, value: &str) -> Result<(), String> {
        let value_wide = Self::to_wide_string(value);
        unsafe {
            (self.set_param_str)(self.handle, param, value_wide.as_ptr());
        }
        self.check_error()
    }
    
    /// Get integer parameter
    pub fn get_param_int(&self, param: i32) -> Result<u32, String> {
        let value = unsafe { (self.get_param_int)(self.handle, param) };
        self.check_error()?;
        Ok(value)
    }
    
    /// Get string parameter
    pub fn get_param_str(&self, param: i32) -> Result<String, String> {
        let mut buffer = vec![0u16; 256];
        let size = unsafe {
            (self.get_param_str)(self.handle, param, buffer.as_mut_ptr(), buffer.len() as i32)
        };
        
        if size > buffer.len() as i32 {
            buffer.resize(size as usize, 0);
            unsafe {
                (self.get_param_str)(self.handle, param, buffer.as_mut_ptr(), buffer.len() as i32);
            }
        }
        
        self.check_error()?;
        Ok(Self::from_wide_string(&buffer))
    }
    
    /// Open connection
    pub fn open(&self) -> Result<(), String> {
        let result = unsafe { (self.open)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Close connection
    pub fn close(&self) -> Result<(), String> {
        let result = unsafe { (self.close)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Check if connection is opened
    pub fn is_opened(&self) -> bool {
        unsafe { (self.is_opened)(self.handle) != 0 }
    }
    
    /// Query device data
    pub fn query_data(&self) -> Result<(), String> {
        let result = unsafe { (self.query_data)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Open receipt
    pub fn open_receipt(&self) -> Result<(), String> {
        let result = unsafe { (self.open_receipt)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Register item
    pub fn registration(&self) -> Result<(), String> {
        let result = unsafe { (self.registration)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Add payment
    pub fn payment(&self) -> Result<(), String> {
        let result = unsafe { (self.payment)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Close receipt
    pub fn close_receipt(&self) -> Result<(), String> {
        let result = unsafe { (self.close_receipt)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Open shift
    pub fn open_shift(&self) -> Result<(), String> {
        let result = unsafe { (self.open_shift)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
    
    /// Generate report
    pub fn report(&self) -> Result<(), String> {
        let result = unsafe { (self.report)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }

    pub fn reset_error(&self) {
        unsafe { (self.reset_error)(self.handle) };
    }

    pub fn driver_version(&self) -> String {
        let ptr = unsafe { (self.get_version)() };
        if ptr.is_null() { return String::new(); }
        unsafe { std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned() }
    }

    pub fn fn_query_data(&self) -> Result<(), String> {
        self.document_command(*self.fn_query_data)
    }

    pub fn get_param_double(&self, param: i32) -> Result<f64, String> {
        let value = unsafe { (self.get_param_double)(self.handle, param) };
        self.check_error()?;
        Ok(value)
    }

    pub fn set_param_bool(&self, param: i32, value: bool) -> Result<(), String> {
        unsafe { (self.set_param_bool)(self.handle, param, i32::from(value)) };
        self.check_error()
    }

    pub fn get_param_bool(&self, param: i32) -> Result<bool, String> {
        let value = unsafe { (self.get_param_bool)(self.handle, param) != 0 };
        self.check_error()?;
        Ok(value)
    }

    fn document_command(&self, command: CloseReceiptFn) -> Result<(), String> {
        self.reset_error();
        let result = unsafe { command(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
            return Err(format!("Atol document command failed: {}", result));
        }
        Ok(())
    }

    pub fn cancel_receipt(&self) -> Result<(), String> {
        self.document_command(*self.cancel_receipt)
    }

    pub fn check_document_closed(&self) -> Result<(), String> {
        self.document_command(*self.check_document_closed)
    }

    pub fn continue_print(&self) -> Result<(), String> {
        self.document_command(*self.continue_print)
    }

    /// Login operator (cashier)
    pub fn operator_login(&self) -> Result<(), String> {
        let result = unsafe { (self.operator_login)(self.handle) };
        if result != LIBFPTR_OK {
            self.check_error()?;
        }
        Ok(())
    }
}

impl Drop for Fptr10Library {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.destroy)(&mut self.handle);
            }
        }
    }
}

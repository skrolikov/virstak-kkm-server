import {
	AcquiringDeviceOption,
	AcquiringMode,
	AtolModel,
	CashWithdrawalOnShiftCloseOption,
	ConnectionTypeOption,
	FiscalNonFiscalReceiptOption,
	OfdChannelOption,
	PaperWidthOption,
	PrintReceiptMode,
	ReplaceSigCalcObjectOption,
} from "./types";

type FormValues = Record<string, any>;

export function buildAtolConnectionParams(values: FormValues) {
	return {
		type: "atol",
		model: values.model || AtolModel.Auto,
		connection_type: values.connection_type || ConnectionTypeOption.Usb,
		ip_address: values.ip_address,
		ip_port: values.ip_port,
		com_port: values.com_port,
		com_speed: values.com_speed,
		usb_port: values.usb_port,
		bluetooth_mac: values.bluetooth_mac,
		ofd_channel: values.ofd_channel || OfdChannelOption.Auto,
		command_timeout_ms: values.command_timeout_ms || 15000,
		close_port_after_command: values.close_port_after_command || false,
		access_password: values.access_password || "",
		admin_password: values.admin_password || 30,
		print_qr_code: values.print_qr_code !== false,
		paper_width: values.paper_width || PaperWidthOption.Auto,
		replace_sig_calc_object: values.replace_sig_calc_object || ReplaceSigCalcObjectOption.DoNotReplace,
		use_acquiring: values.use_acquiring || AcquiringMode.WithoutAcquiring,
		acquiring_device: values.acquiring_device || AcquiringDeviceOption.Any,
		print_close_shift_report: values.print_close_shift_report || false,
		print_receipt_on_tape: values.print_receipt_on_tape || PrintReceiptMode.FromCommandOrPrint,
		cash_withdrawal_on_shift_close: values.cash_withdrawal_on_shift_close || CashWithdrawalOnShiftCloseOption.DoNothing,
		set_datetime_on_shift_close: values.set_datetime_on_shift_close || false,
		reset_error_on_shift_open_close: values.reset_error_on_shift_open_close || false,
		fiscal_non_fiscal_receipt: values.fiscal_non_fiscal_receipt || FiscalNonFiscalReceiptOption.Fiscal,
		command_routing: values.command_routing,
		device_password: values.device_password,
		dont_read_qr_code: values.dont_read_qr_code || false,
	};
}

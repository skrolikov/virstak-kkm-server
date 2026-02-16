import {
	AcquiringDeviceOption,
	AcquiringMode,
	FiscalNonFiscalReceiptOption,
	PrintReceiptMode,
	ReplaceSigCalcObjectOption,
} from "../atol/types";

type FormValues = Record<string, any>;

export function buildKktEmulatorConnectionParams(values: FormValues) {
	return {
		type: "kkt_emulator",
		replace_sig_calc_object: values.replace_sig_calc_object || ReplaceSigCalcObjectOption.DoNotReplace,
		use_acquiring: values.use_acquiring || AcquiringMode.WithoutAcquiring,
		acquiring_device: values.acquiring_device || AcquiringDeviceOption.Any,
		print_receipt_on_tape: values.print_receipt_on_tape || PrintReceiptMode.FromCommandOrPrint,
		fiscal_non_fiscal_receipt: values.fiscal_non_fiscal_receipt || FiscalNonFiscalReceiptOption.Fiscal,
		organization_name: values.organization_name || "ООО \"Северный Вектор\"",
		organization_inn: values.organization_inn || "7812459076",
		installation_address: values.installation_address || "г. Казань, ул. Пушкина, д. 19",
		installation_place: values.installation_place || "ТЦ \"Галерея\", 2 этаж",
		shop_email: values.shop_email || "store@vector.example",
		ffd_version: values.ffd_version || "1.2",
		registration_number: values.registration_number || "0000000012345678",
		serial_number: values.serial_number_emulator || "9999078901234567",
		fn_number: values.fn_number || "9999078901234567",
	};
}

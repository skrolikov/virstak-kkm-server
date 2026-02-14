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
	UsbPortOption,
} from "./types";

export const ATOL_MODEL_OPTIONS: Array<{ value: AtolModel, label: string }> = [
	{ value: AtolModel.Auto, label: "Автоматически (АТОЛ)" },
	{ value: AtolModel.Atol1F, label: "АТОЛ 1Ф" },
	{ value: AtolModel.Atol2F, label: "АТОЛ 2Ф" },
	{ value: AtolModel.Atol11F, label: "Атол 11Ф" },
	{ value: AtolModel.Atol15F, label: "АТОЛ 15Ф" },
	{ value: AtolModel.Atol20F, label: "АТОЛ 20Ф" },
	{ value: AtolModel.Atol22F, label: "АТОЛ 22Ф (АТОЛ FPrint-22ПТК)" },
	{ value: AtolModel.Atol22V2F, label: "АТОЛ 22 v2 Ф" },
	{ value: AtolModel.Atol25F, label: "Атол 25Ф" },
	{ value: AtolModel.Atol27F, label: "АТОЛ 27Ф" },
	{ value: AtolModel.Atol30F, label: "Атол 30Ф" },
	{ value: AtolModel.Atol35F, label: "АТОЛ 35Ф" },
	{ value: AtolModel.Atol42FS, label: "АТОЛ 42ФС" },
	{ value: AtolModel.Atol47FA, label: "АТОЛ 47ФА" },
	{ value: AtolModel.Atol50F, label: "АТОЛ 50Ф" },
	{ value: AtolModel.Atol52F, label: "АТОЛ 52Ф" },
	{ value: AtolModel.Atol55F, label: "АТОЛ 55Ф" },
	{ value: AtolModel.Atol55V2F, label: "АТОЛ 55 v2 Ф" },
	{ value: AtolModel.Atol60F, label: "АТОЛ 60Ф" },
	{ value: AtolModel.Atol77F, label: "АТОЛ 77Ф" },
	{ value: AtolModel.Atol90F, label: "АТОЛ 90Ф" },
	{ value: AtolModel.Atol91F, label: "АТОЛ 91Ф" },
	{ value: AtolModel.Atol92F, label: "АТОЛ 92Ф" },
	{ value: AtolModel.AtolSigma10, label: "АТОЛ Sigma 10 (АТОЛ 150Ф)" },
	{ value: AtolModel.AtolSigma7F, label: "АТОЛ Sigma 7Ф" },
	{ value: AtolModel.AtolSigma8F, label: "АТОЛ Sigma 8Ф" },
	{ value: AtolModel.AtolPt5F, label: "АТОЛ ПТ-5Ф" },
	{ value: AtolModel.KaznacheyFa, label: "Казначей ФА" },
	{ value: AtolModel.Atol42FA, label: "АТОЛ 42ФА" },
	{ value: AtolModel.Alliance20F, label: "Альянс 20Ф" },
	{ value: AtolModel.AtolStb6F, label: "АТОЛ СТБ 6Ф" },
	{ value: AtolModel.Atol27Fp7F, label: "АТОЛ 27-ФП7-Ф" },
];

export const ATOL_CONNECTION_TYPE_OPTIONS: Array<{ value: ConnectionTypeOption, label: string }> = [
	{ value: ConnectionTypeOption.Usb, label: "USB порт" },
	{ value: ConnectionTypeOption.Com, label: "COM порт" },
	{ value: ConnectionTypeOption.Network, label: "Network" },
	{ value: ConnectionTypeOption.Bluetooth, label: "Bluetooth" },
];

export const ATOL_COM_SPEED_OPTIONS: Array<{ value: number, label: string }> = [
	{ value: 9600, label: "9600" },
	{ value: 19200, label: "19200" },
	{ value: 38400, label: "38400" },
	{ value: 57600, label: "57600" },
	{ value: 115200, label: "115200" },
];

export const ATOL_PAPER_WIDTH_OPTIONS: Array<{ value: PaperWidthOption, label: string }> = [
	{ value: PaperWidthOption.Auto, label: "Определять автоматически" },
	{ value: PaperWidthOption.W32, label: "32" },
	{ value: PaperWidthOption.W40, label: "40" },
	{ value: PaperWidthOption.W48, label: "48" },
];

export const ATOL_REPLACE_SIG_CALC_OBJECT_OPTIONS: Array<{ value: ReplaceSigCalcObjectOption, label: string }> = [
	{ value: ReplaceSigCalcObjectOption.DoNotReplace, label: "Не заменять" },
	{ value: ReplaceSigCalcObjectOption.Replace, label: "Заменять" },
];

export const ATOL_USB_PORT_OPTIONS: Array<{ value: UsbPortOption, label: string }> = [
	{ value: UsbPortOption.Auto, label: "Автоматически" },
];

export const ATOL_OFD_CHANNEL_OPTIONS: Array<{ value: OfdChannelOption, label: string }> = [
	{ value: OfdChannelOption.Auto, label: "Автоматически" },
];

export const ATOL_ACQUIRING_MODE_OPTIONS: Array<{ value: AcquiringMode, label: string }> = [
	{ value: AcquiringMode.WithoutAcquiring, label: "Без эквайринга" },
	{ value: AcquiringMode.WithAcquiring, label: "С эквайрингом" },
];

export const ATOL_ACQUIRING_DEVICE_OPTIONS: Array<{ value: AcquiringDeviceOption, label: string }> = [
	{ value: AcquiringDeviceOption.Any, label: "Любое устройство эквайринга" },
];

export const ATOL_PRINT_RECEIPT_ON_TAPE_OPTIONS: Array<{ value: PrintReceiptMode, label: string }> = [
	{ value: PrintReceiptMode.FromCommandOrPrint, label: "Из команды. Если там нет - Печатать." },
	{ value: PrintReceiptMode.AlwaysPrint, label: "Печатать всегда" },
	{ value: PrintReceiptMode.NeverPrint, label: "Не печатать" },
];

export const ATOL_CASH_WITHDRAWAL_ON_SHIFT_CLOSE_OPTIONS: Array<{ value: CashWithdrawalOnShiftCloseOption, label: string }> = [
	{ value: CashWithdrawalOnShiftCloseOption.DoNothing, label: "Ничего не делать" },
	{ value: CashWithdrawalOnShiftCloseOption.DoWithdrawal, label: "Выполнять инкассацию" },
];

export const ATOL_FISCAL_NON_FISCAL_RECEIPT_OPTIONS: Array<{ value: FiscalNonFiscalReceiptOption, label: string }> = [
	{ value: FiscalNonFiscalReceiptOption.Fiscal, label: "Печать фискального чека" },
	{ value: FiscalNonFiscalReceiptOption.NonFiscal, label: "Печать нефискального чека" },
];

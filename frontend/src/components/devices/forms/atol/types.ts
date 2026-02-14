export enum PrintReceiptMode {
	FromCommandOrPrint = "from_command_or_print",
	AlwaysPrint = "always_print",
	NeverPrint = "never_print",
}

export enum AtolModel {
	Auto = "auto",
	Atol1F = "atol_1f",
	Atol2F = "atol_2f",
	Atol11F = "atol_11f",
	Atol15F = "atol_15f",
	Atol20F = "atol_20f",
	Atol22F = "atol_22f",
	Atol22V2F = "atol_22v2f",
	Atol25F = "atol_25f",
	Atol27F = "atol_27f",
	Atol30F = "atol_30f",
	Atol35F = "atol_35f",
	Atol42FA = "atol_42fa",
	Atol42FS = "atol_42fs",
	Atol47FA = "atol_47fa",
	Atol50F = "atol_50f",
	Atol52F = "atol_52f",
	Atol55F = "atol_55f",
	Atol55V2F = "atol_55v2f",
	Atol60F = "atol_60f",
	Atol77F = "atol_77f",
	Atol90F = "atol_90f",
	Atol91F = "atol_91f",
	Atol92F = "atol_92f",
	AtolSigma10 = "atol_sigma_10",
	AtolSigma7F = "atol_sigma_7f",
	AtolSigma8F = "atol_sigma_8f",
	AtolPt5F = "atol_pt_5f",
	KaznacheyFa = "kaznachey_fa",
	Alliance20F = "alliance_20f",
	AtolStb6F = "atol_stb_6f",
	Atol27Fp7F = "atol_27_fp7_f",
}

export enum ConnectionTypeOption {
	Usb = "usb",
	Com = "com",
	Network = "network",
	Bluetooth = "bluetooth",
}

export enum UsbPortOption {
	Auto = "auto",
}

export enum OfdChannelOption {
	Auto = "auto",
}

export enum PaperWidthOption {
	Auto = "auto",
	W32 = "32",
	W40 = "40",
	W48 = "48",
}

export enum ReplaceSigCalcObjectOption {
	DoNotReplace = "do_not_replace",
	Replace = "replace",
}

export enum AcquiringMode {
	WithoutAcquiring = "without_acquiring",
	WithAcquiring = "with_acquiring",
}

export enum AcquiringDeviceOption {
	Any = "any",
}

export enum CashWithdrawalOnShiftCloseOption {
	DoNothing = "do_nothing",
	DoWithdrawal = "do_withdrawal",
}

export enum FiscalNonFiscalReceiptOption {
	Fiscal = "fiscal",
	NonFiscal = "non_fiscal",
}

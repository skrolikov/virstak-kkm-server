import type { Device, DeviceProtocolInfo, DeviceTypeInfo } from "#src/api/home";
import { createDevice, DeviceProtocol, DeviceType, fetchDeviceProtocols, fetchDeviceTypes, updateDevice } from "#src/api/home";
import { Button, Form, Input, message, Modal, Select, Space, Steps } from "antd";
import { useEffect, useState } from "react";
import AtolDeviceForm from "./forms/atol/AtolDeviceForm";
import { buildAtolConnectionParams } from "./forms/atol/buildConnectionParams";
import { AcquiringDeviceOption, AcquiringMode, AtolModel, CashWithdrawalOnShiftCloseOption, FiscalNonFiscalReceiptOption, OfdChannelOption, PaperWidthOption, PrintReceiptMode, ReplaceSigCalcObjectOption, UsbPortOption } from "./forms/atol/types";
import { buildKktEmulatorConnectionParams } from "./forms/kktemulator/buildConnectionParams";
import KktEmulatorDeviceForm from "./forms/kktemulator/KktEmulatorDeviceForm";
import ShtrihMDeviceForm from "./forms/shtrihm/ShtrihMDeviceForm";

const { Option } = Select;
const { Step } = Steps;

function generateDeviceName(): string {
	const chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
	let result = "";
	for (let i = 0; i < 6; i++) {
		result += chars.charAt(Math.floor(Math.random() * chars.length));
	}
	return result;
}

function getAtolDefaults() {
	return {
		model: AtolModel.Auto,
		connection_type: "usb",
		ip_port: 5555,
		usb_port: UsbPortOption.Auto,
		ofd_channel: OfdChannelOption.Auto,
		print_receipt_on_tape: PrintReceiptMode.FromCommandOrPrint,
		print_close_shift_report: true,
		paper_width: PaperWidthOption.Auto,
		replace_sig_calc_object: ReplaceSigCalcObjectOption.DoNotReplace,
		use_acquiring: AcquiringMode.WithoutAcquiring,
		cash_withdrawal_on_shift_close: CashWithdrawalOnShiftCloseOption.DoNothing,
		fiscal_non_fiscal_receipt: FiscalNonFiscalReceiptOption.Fiscal,
	};
}

function getKktEmulatorDefaults() {
	return {
		organization_name: "ООО \"Северный Вектор\"",
		organization_inn: "7812459076",
		installation_address: "г. Казань, ул. Пушкина, д. 19",
		installation_place: "ТЦ \"Галерея\", 2 этаж",
		shop_email: "store@vector.example",
		ffd_version: "1.2",
		registration_number: "0000000012345678",
		serial_number_emulator: "9999078901234567",
		fn_number: "9999078901234567",
		replace_sig_calc_object: ReplaceSigCalcObjectOption.DoNotReplace,
		use_acquiring: AcquiringMode.WithoutAcquiring,
		acquiring_device: AcquiringDeviceOption.Any,
		print_receipt_on_tape: PrintReceiptMode.FromCommandOrPrint,
		fiscal_non_fiscal_receipt: FiscalNonFiscalReceiptOption.Fiscal,
	};
}

interface DeviceFormModalProps {
	visible: boolean
	device?: Device | null
	onClose: () => void
	onSuccess: () => void
}

export default function DeviceFormModal({
	visible,
	device,
	onClose,
	onSuccess,
}: DeviceFormModalProps) {
	const [form] = Form.useForm();
	const [currentStep, setCurrentStep] = useState(0);
	const [deviceTypes, setDeviceTypes] = useState<DeviceTypeInfo[]>([]);
	const [deviceProtocols, setDeviceProtocols] = useState<DeviceProtocolInfo[]>([]);
	const [loadingTypes, setLoadingTypes] = useState(false);
	const [selectedDeviceType, setSelectedDeviceType] = useState<DeviceType | "">("");
	const deviceType = Form.useWatch("device_type", form);
	const protocol = Form.useWatch("protocol", form);

	const loadDeviceTypesAndProtocols = async () => {
		setLoadingTypes(true);
		try {
			const [types, protocols] = await Promise.all([
				fetchDeviceTypes(),
				fetchDeviceProtocols(),
			]);
			setDeviceTypes(types);
			setDeviceProtocols(protocols);
		}
		catch (error) {
			console.error("Failed to load device types and protocols:", error);
		}
		finally {
			setLoadingTypes(false);
		}
	};

	useEffect(() => {
		if (visible) {
			loadDeviceTypesAndProtocols();
		}
	}, [visible]);

	useEffect(() => {
		if (visible && device) {
			// Edit mode - load device data, skip steps
			setCurrentStep(0);
			setSelectedDeviceType(device.device_type);
			const baseValues = {
				name: device.name,
				device_type: device.device_type,
				protocol: device.protocol,
				serial_number: device.serial_number,
				is_active: device.is_active,
			};

			if (device.protocol === DeviceProtocol.KktEmulator) {
				form.setFieldsValue({
					...baseValues,
					...getKktEmulatorDefaults(),
					...device.connection_params,
					serial_number_emulator: device.connection_params?.serial_number || "9999078901234567",
				});
			}
			else if (device.protocol === DeviceProtocol.Atol) {
				form.setFieldsValue({
					...baseValues,
					...getAtolDefaults(),
					...device.connection_params,
				});
			}
			else {
				form.setFieldsValue({
					...baseValues,
					...device.connection_params,
				});
			}
		}
		else if (visible) {
			// Create mode - start from step 0
			setCurrentStep(0);
			setSelectedDeviceType(DeviceType.FiscalRegister); // Default to fiscal_register
			form.setFieldsValue({
				name: generateDeviceName(),
				is_active: true,
				device_type: DeviceType.FiscalRegister, // Default device type
				...getAtolDefaults(),
			});
		}
		else {
			// Modal closed - reset form and step
			setCurrentStep(0);
			setSelectedDeviceType("");
			form.resetFields();
		}
	}, [visible, device, form]);

	// Update selectedDeviceType when deviceType changes
	useEffect(() => {
		if (deviceType) {
			setSelectedDeviceType(deviceType);
		}
	}, [deviceType]);

	useEffect(() => {
		if (!visible || device || !protocol)
			return;

		if (protocol === DeviceProtocol.Atol) {
			form.setFieldsValue(getAtolDefaults());
		}
		else if (protocol === DeviceProtocol.KktEmulator) {
			form.setFieldsValue(getKktEmulatorDefaults());
		}
	}, [visible, device, protocol, form]);

	const handleNext = () => {
		// Validate current step fields
		if (currentStep === 0) {
			form.validateFields(["device_type"]).then(() => {
				setCurrentStep(1);
			}).catch(() => {
				message.error("Пожалуйста, выберите тип устройства");
			});
		}
		else if (currentStep === 1) {
			form.validateFields(["protocol"]).then(() => {
				setCurrentStep(2);
			}).catch(() => {
				message.error("Пожалуйста, выберите протокол");
			});
		}
	};

	const handlePrev = () => {
		setCurrentStep(currentStep - 1);
	};

	const handleSubmit = async () => {
		try {
			const values = await form.validateFields();

			// Prepare connection params based on protocol
			let connection_params: any;

			if (values.protocol === DeviceProtocol.Atol) {
				connection_params = buildAtolConnectionParams(values);
			}
			else if (values.protocol === DeviceProtocol.KktEmulator) {
				connection_params = buildKktEmulatorConnectionParams(values);
			}
			else if (values.protocol === DeviceProtocol.ShtrihM) {
				connection_params = {
					type: "shtrih_m",
					connection_type: values.connection_type || "com",
					com_port: values.com_port,
					com_speed: values.com_speed,
					ip_address: values.ip_address,
					ip_port: values.ip_port,
					timeout_ms: values.timeout_ms || 10000,
					operator_password: values.operator_password || 1,
					admin_password: values.admin_password || 30,
				};
			}
			else {
				connection_params = {
					type: "generic",
					connection_type: values.connection_type || "com",
					address: values.address || "COM1",
				};
			}

			const deviceData = {
				name: values.name,
				device_type: values.device_type,
				protocol: values.protocol,
				connection_params,
				serial_number: values.protocol === DeviceProtocol.KktEmulator
					? values.serial_number_emulator
					: values.serial_number,
				is_active: values.is_active,
			};

			if (device) {
				await updateDevice(device.id, deviceData);
				message.success("Устройство обновлено");
			}
			else {
				await createDevice(deviceData);
				message.success("Устройство создано");
			}

			onSuccess();
			onClose();
		}
		catch (error: any) {
			console.error("Form validation failed:", error);
			message.error(error.response?.data?.error?.message || "Ошибка сохранения устройства");
		}
	};

	const renderStepContent = () => {
		if (device) {
			// Edit mode - show all settings directly
			return (
				<>
					{/* Hidden fields - auto-generated or managed by system */}
					<Form.Item name="name" hidden rules={[{ required: true }]}>
						<Input />
					</Form.Item>

					<Form.Item name="device_type" hidden rules={[{ required: true }]}>
						<Input />
					</Form.Item>

					<Form.Item name="serial_number" hidden>
						<Input />
					</Form.Item>

					<Form.Item name="is_active" hidden>
						<Input />
					</Form.Item>

					<Form.Item name="protocol" hidden rules={[{ required: true }]}>
						<Input />
					</Form.Item>

					{/* Protocol-specific forms */}
					{protocol === DeviceProtocol.Atol && <AtolDeviceForm form={form} device={device} />}
					{protocol === DeviceProtocol.KktEmulator && <KktEmulatorDeviceForm form={form} />}
					{protocol === DeviceProtocol.ShtrihM && <ShtrihMDeviceForm form={form} />}
				</>
			);
		}

		// Create mode - show steps
		switch (currentStep) {
			case 0:
				return (
					<Form.Item
						name="device_type"
						label="Тип устройства"
						rules={[{ required: true, message: "Выберите тип устройства" }]}
					>
						<Select
							placeholder="Выберите тип устройства"
							size="large"
							optionLabelProp="label"
							loading={loadingTypes}
						>
							{deviceTypes.map(type => (
								<Option key={type.value} value={type.value} label={type.label}>
									<div style={{ padding: "8px 0" }}>
										<div style={{ fontWeight: "bold", fontSize: "16px" }}>{type.label}</div>
										<div style={{ color: "#8c8c8c", fontSize: "12px" }}>{type.description}</div>
									</div>
								</Option>
							))}
						</Select>
					</Form.Item>
				);
			case 1:
				return (
					<Form.Item
						name="protocol"
						label="Протокол устройства"
						rules={[{ required: true, message: "Выберите протокол" }]}
					>
						<Select
							placeholder="Выберите протокол"
							size="large"
							optionLabelProp="label"
							loading={loadingTypes}
						>
							{deviceProtocols
								.filter(protocol => selectedDeviceType && protocol.category === selectedDeviceType)
								.map(protocol => (
									<Option
										key={protocol.value}
										value={protocol.value}
										label={protocol.label}
										disabled={protocol.disabled}
									>
										<div style={{ padding: "8px 0" }}>
											<div style={{ fontWeight: "bold", fontSize: "16px" }}>{protocol.label}</div>
											<div style={{ color: "#8c8c8c", fontSize: "12px" }}>{protocol.description}</div>
										</div>
									</Option>
								))}
						</Select>
					</Form.Item>
				);
			case 2:
				return (
					<>
						{/* Hidden fields - auto-generated or managed by system */}
						<Form.Item name="name" hidden rules={[{ required: true }]}>
							<Input />
						</Form.Item>

						<Form.Item name="device_type" hidden rules={[{ required: true }]}>
							<Input />
						</Form.Item>

						<Form.Item name="serial_number" hidden>
							<Input />
						</Form.Item>

						<Form.Item name="is_active" hidden>
							<Input />
						</Form.Item>

						<Form.Item name="protocol" hidden rules={[{ required: true }]}>
							<Input />
						</Form.Item>

						{/* Protocol-specific forms */}
						{protocol === DeviceProtocol.Atol && <AtolDeviceForm form={form} />}
						{protocol === DeviceProtocol.KktEmulator && <KktEmulatorDeviceForm form={form} />}
						{protocol === DeviceProtocol.ShtrihM && <ShtrihMDeviceForm form={form} />}
					</>
				);
			default:
				return null;
		}
	};

	return (
		<Modal
			title={device ? "Редактирование устройства" : "Добавление устройства"}
			open={visible}
			onCancel={onClose}
			width={800}
			footer={null}
		>
			{!device && (
				<Steps current={currentStep} style={{ marginBottom: 24 }}>
					<Step title="Тип устройства" description="Выберите тип" />
					<Step title="Протокол" description="Выберите протокол" />
					<Step title="Настройки" description="Настройте параметры" />
				</Steps>
			)}

			<Form form={form} layout="vertical">
				{renderStepContent()}
			</Form>

			<div style={{ marginTop: 24, textAlign: "right" }}>
				<Space>
					{!device && currentStep > 0 && (
						<Button onClick={handlePrev}>
							Назад
						</Button>
					)}
					<Button onClick={onClose}>
						Отмена
					</Button>
					{!device && currentStep < 2 && (
						<Button type="primary" onClick={handleNext}>
							Далее
						</Button>
					)}
					{(device || currentStep === 2) && (
						<Button type="primary" onClick={handleSubmit}>
							Сохранить
						</Button>
					)}
				</Space>
			</div>
		</Modal>
	);
}

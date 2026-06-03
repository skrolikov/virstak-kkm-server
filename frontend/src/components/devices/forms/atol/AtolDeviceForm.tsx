import type { Device } from "#src/api/home";
import type { FormInstance, TabsProps } from "antd";
import { testDeviceConnection } from "#src/api/home";
import { ApiOutlined, CheckCircleOutlined, CreditCardOutlined, SettingOutlined, ToolOutlined } from "@ant-design/icons";
import { Button, Form, Input, InputNumber, message, Select, Switch, Tabs } from "antd";
import { useState } from "react";
import { buildAtolConnectionParams } from "./buildConnectionParams";
import {
	ATOL_ACQUIRING_DEVICE_OPTIONS,
	ATOL_ACQUIRING_MODE_OPTIONS,
	ATOL_CASH_WITHDRAWAL_ON_SHIFT_CLOSE_OPTIONS,
	ATOL_COM_SPEED_OPTIONS,
	ATOL_CONNECTION_TYPE_OPTIONS,
	ATOL_FISCAL_NON_FISCAL_RECEIPT_OPTIONS,
	ATOL_MODEL_OPTIONS,
	ATOL_OFD_CHANNEL_OPTIONS,
	ATOL_PAPER_WIDTH_OPTIONS,
	ATOL_PRINT_RECEIPT_ON_TAPE_OPTIONS,
	ATOL_REPLACE_SIG_CALC_OBJECT_OPTIONS,
	ATOL_USB_PORT_OPTIONS,
} from "./options";
import { ConnectionTypeOption } from "./types";

const { Option } = Select;

interface AtolDeviceFormProps {
	form: FormInstance
	device?: Device | null
}

enum AtolDeviceFormTabKey {
	Connection = "1",
	General = "2",
	Acquiring = "3",
	Additional = "4",
}

export default function AtolDeviceForm({ form, device }: AtolDeviceFormProps) {
	const connectionType = Form.useWatch("connection_type", form);
	const [testing, setTesting] = useState(false);

	const handleTestConnection = async () => {
		try {
			setTesting(true);

			const values = form.getFieldsValue();
			const connection_params = buildAtolConnectionParams(values);

			const response = await testDeviceConnection("atol", connection_params, device?.id);

			if (response.success) {
				message.success(response.message);

				if (response.serial_number) {
					form.setFieldValue("serial_number", response.serial_number);
				}
			}
			else {
				message.error(response.message);
			}
		}
		catch (error: any) {
			message.error(error.response?.data?.error?.message || "Ошибка проверки подключения");
		}
		finally {
			setTesting(false);
		}
	};

	const tabItems: TabsProps["items"] = [
		{
			key: AtolDeviceFormTabKey.Connection,
			label: (
				<span>
					<ApiOutlined />
					{" "}
					Подключение
				</span>
			),
			children: (
				<>
					<Form.Item>
						<Button
							type="primary"
							icon={<CheckCircleOutlined />}
							onClick={handleTestConnection}
							loading={testing}
							block
						>
							Проверить подключение
						</Button>
					</Form.Item>

					<Form.Item name="model" label="Модель">
						<Select placeholder="Выберите модель">
							{ATOL_MODEL_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item name="connection_type" label="Тип соединения">
						<Select placeholder="Выберите тип">
							{ATOL_CONNECTION_TYPE_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					{connectionType === ConnectionTypeOption.Network && (
						<>
							<Form.Item
								name="ip_address"
								label="IP адрес/имя хоста"
								rules={[{ required: true, message: "Укажите IP адрес или имя хоста" }]}
							>
								<Input placeholder="192.168.1.100" />
							</Form.Item>
							<Form.Item
								name="ip_port"
								label="Порт"
								rules={[{ required: true, message: "Укажите TCP порт" }]}
							>
								<InputNumber min={1} max={65535} placeholder="5555" className="w-full" />
							</Form.Item>
						</>
					)}

					{connectionType === ConnectionTypeOption.Com && (
						<>
							<Form.Item name="com_port" label="COM порт">
								<Input placeholder="COM1" />
							</Form.Item>
							<Form.Item name="com_speed" label="Скорость">
								<Select placeholder="Выберите скорость">
									{ATOL_COM_SPEED_OPTIONS.map(({ value, label }) => (
										<Option key={value} value={value}>{label}</Option>
									))}
								</Select>
							</Form.Item>
						</>
					)}

					{connectionType === ConnectionTypeOption.Usb && (
						<Form.Item name="usb_port" label="USB порт">
							<Select placeholder="Выберите порт">
								{ATOL_USB_PORT_OPTIONS.map(({ value, label }) => (
									<Option key={value} value={value}>{label}</Option>
								))}
							</Select>
						</Form.Item>
					)}

					{connectionType === ConnectionTypeOption.Bluetooth && (
						<Form.Item name="bluetooth_mac" label="Bluetooth MAC-адрес">
							<Input placeholder="00:11:22:33:44:55" />
						</Form.Item>
					)}

					<Form.Item name="ofd_channel" label="Канал доступа к ОФД">
						<Select placeholder="Выберите канал">
							{ATOL_OFD_CHANNEL_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item name="command_timeout_ms" label="Таймаут выполнения команды (мс)">
						<InputNumber min={1000} max={60000} placeholder="15000" className="w-full" />
					</Form.Item>

					<Form.Item
						name="close_port_after_command"
						label="Закрывать порт после команды"
						valuePropName="checked"
					>
						<Switch />
					</Form.Item>
				</>
			),
		},
		{
			key: AtolDeviceFormTabKey.General,
			label: (
				<span>
					<SettingOutlined />
					{" "}
					Общие
				</span>
			),
			children: (
				<>
					<Form.Item name="access_password" label="Пароль доступа">
						<Input.Password />
					</Form.Item>

					<Form.Item name="admin_password" label="Пароль администратора">
						<InputNumber min={0} max={999999} placeholder="30" className="w-full" />
					</Form.Item>

					<Form.Item name="print_qr_code" label="Печатать QR код" valuePropName="checked">
						<Switch defaultChecked />
					</Form.Item>

					<Form.Item name="paper_width" label="Ширина ленты в знаках">
						<Select placeholder="Выберите ширину">
							{ATOL_PAPER_WIDTH_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item name="replace_sig_calc_object" label="Замена Sig.Calc.Object 1/2 на 33/31">
						<Select placeholder="Выберите вариант">
							{ATOL_REPLACE_SIG_CALC_OBJECT_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>
				</>
			),
		},
		{
			key: AtolDeviceFormTabKey.Acquiring,
			label: (
				<span>
					<CreditCardOutlined />
					{" "}
					Эквайринг
				</span>
			),
			children: (
				<>
					<Form.Item name="use_acquiring" label="Использовать эквайринг">
						<Select placeholder="Выберите вариант">
							{ATOL_ACQUIRING_MODE_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item name="acquiring_device" label="Устройство для эквайринга">
						<Select placeholder="Выберите устройство">
							{ATOL_ACQUIRING_DEVICE_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>
				</>
			),
		},
		{
			key: AtolDeviceFormTabKey.Additional,
			label: (
				<span>
					<ToolOutlined />
					{" "}
					Дополнительно
				</span>
			),
			children: (
				<>

					<Form.Item name="print_receipt_on_tape" label="Печать чека">
						<Select placeholder="Выберите вариант">
							{ATOL_PRINT_RECEIPT_ON_TAPE_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item name="cash_withdrawal_on_shift_close" label="Инкассация при закрытии смены">
						<Select placeholder="Выберите вариант">
							{ATOL_CASH_WITHDRAWAL_ON_SHIFT_CLOSE_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>

					<Form.Item
						name="set_datetime_on_shift_close"
						label="Установка даты и времени при закрытии смены"
						valuePropName="checked"
					>
						<Switch />
					</Form.Item>

					<Form.Item
						name="reset_error_on_shift_open_close"
						label="Сброс ошибки при открытии/закрытии смены"
						valuePropName="checked"
					>
						<Switch />
					</Form.Item>
					<Form.Item
						name="print_close_shift_report"
						label="Печать отчета о закрытии смены"
						valuePropName="checked"
					>
						<Switch />
					</Form.Item>

					<Form.Item name="fiscal_non_fiscal_receipt" label="Фискальный/Не-фискальный чек">
						<Select placeholder="Выберите вариант">
							{ATOL_FISCAL_NON_FISCAL_RECEIPT_OPTIONS.map(({ value, label }) => (
								<Option key={value} value={value}>{label}</Option>
							))}
						</Select>
					</Form.Item>
				</>
			),
		},

	];

	return (
		<>
			<Tabs defaultActiveKey={AtolDeviceFormTabKey.Connection} type="card" items={tabItems} />
		</>
	);
}

import type { FormInstance, TabsProps } from "antd";
import { CreditCardOutlined, SettingOutlined, ToolOutlined } from "@ant-design/icons";
import { Form, Input, Select, Tabs } from "antd";
import {
	ATOL_ACQUIRING_DEVICE_OPTIONS,
	ATOL_ACQUIRING_MODE_OPTIONS,
	ATOL_FISCAL_NON_FISCAL_RECEIPT_OPTIONS,
	ATOL_PRINT_RECEIPT_ON_TAPE_OPTIONS,
	ATOL_REPLACE_SIG_CALC_OBJECT_OPTIONS,
} from "../atol/options";

const { Option } = Select;

interface KktEmulatorDeviceFormProps {
	form: FormInstance
}

enum KktEmulatorTabKey {
	Organization = "1",
	Kkt = "2",
	General = "3",
	Acquiring = "4",
	Additional = "5",
}

export default function KktEmulatorDeviceForm({ form }: KktEmulatorDeviceFormProps) {
	const tabItems: TabsProps["items"] = [
		{
			key: KktEmulatorTabKey.Organization,
			label: (
				<span>
					<SettingOutlined />
					{" "}
					Параметры организации
				</span>
			),
			children: (
				<>
					<Form.Item name="organization_name" label="Организация">
						<Input placeholder="ООО &quot;Северный Вектор&quot;" />
					</Form.Item>
					<Form.Item name="organization_inn" label="ИНН">
						<Input placeholder="7812459076" />
					</Form.Item>
					<Form.Item name="installation_address" label="Адрес установки">
						<Input placeholder="г. Казань, ул. Пушкина, д. 19" />
					</Form.Item>
					<Form.Item name="installation_place" label="Место установки">
						<Input placeholder="ТЦ &quot;Галерея&quot;, 2 этаж" />
					</Form.Item>
					<Form.Item name="shop_email" label="Email магазина">
						<Input placeholder="store@vector.example" />
					</Form.Item>
				</>
			),
		},
		{
			key: KktEmulatorTabKey.Kkt,
			label: (
				<span>
					<SettingOutlined />
					{" "}
					Параметры ККТ
				</span>
			),
			children: (
				<>
					<Form.Item name="ffd_version" label="FfdVersion">
						<Input placeholder="1.2" />
					</Form.Item>
					<Form.Item name="registration_number" label="Регистрационный №">
						<Input placeholder="0000000012345678" />
					</Form.Item>
					<Form.Item name="serial_number_emulator" label="Заводской №">
						<Input placeholder="9999078901234567" />
					</Form.Item>
					<Form.Item name="fn_number" label="Номер ФН">
						<Input placeholder="9999078901234567" />
					</Form.Item>
				</>
			),
		},
		{
			key: KktEmulatorTabKey.General,
			label: (
				<span>
					<SettingOutlined />
					{" "}
					Общие параметры
				</span>
			),
			children: (
				<Form.Item name="replace_sig_calc_object" label="Замена Sig.Calc.Object 1/2 на 33/31">
					<Select placeholder="Выберите вариант">
						{ATOL_REPLACE_SIG_CALC_OBJECT_OPTIONS.map(({ value, label }) => (
							<Option key={value} value={value}>{label}</Option>
						))}
					</Select>
				</Form.Item>
			),
		},
		{
			key: KktEmulatorTabKey.Acquiring,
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
			key: KktEmulatorTabKey.Additional,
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

	return <Tabs defaultActiveKey={KktEmulatorTabKey.Organization} type="card" items={tabItems} />;
}

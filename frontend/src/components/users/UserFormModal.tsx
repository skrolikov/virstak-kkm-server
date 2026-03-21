import type { DeviceTypeInfo } from "#src/api/home";
import type { TransferProps } from "antd";
import { createUser, fetchDevices, fetchDeviceTypes, fetchUser, updateUser } from "#src/api/home";
import { Button, Form, Input, message, Modal, Select, Switch, Transfer } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

interface UserFormModalProps {
	open: boolean
	userId?: string | null
	onCancel: () => void
	onSuccess: () => void
}

interface DeviceOption {
	key: string
	title: string
	description: string
}

export default function UserFormModal({ open, userId, onCancel, onSuccess }: UserFormModalProps) {
	const [form] = Form.useForm();
	const [loading, setLoading] = useState(false);
	const [devicesLoading, setDevicesLoading] = useState(false);
	const [allDevices, setAllDevices] = useState<DeviceOption[]>([]);
	const [selectedDeviceIds, setSelectedDeviceIds] = useState<string[]>([]);
	const [role, setRole] = useState<"administrator" | "operator">("operator");
	const [deviceTypes, setDeviceTypes] = useState<DeviceTypeInfo[]>([]);
	const { t } = useTranslation();

	const isEdit = !!userId;

	// Загрузить список устройств
	useEffect(() => {
		if (open) {
			loadDevices();
			loadDeviceTypes();
		}
	}, [open]);

	const loadDeviceTypes = async () => {
		try {
			const types = await fetchDeviceTypes();
			setDeviceTypes(types);
		}
		catch (error) {
			console.error("Failed to load device types:", error);
		}
	};

	// Загрузить данные пользователя при редактировании
	useEffect(() => {
		if (open && userId) {
			loadUser(userId);
		}
		else if (open) {
			form.resetFields();
			setSelectedDeviceIds([]);
			setRole("operator");
		}
	}, [open, userId, form]);

	const loadDevices = async () => {
		setDevicesLoading(true);
		try {
			const devices = await fetchDevices();
			const deviceOptions: DeviceOption[] = devices.map(device => ({
				key: device.id,
				title: `${device.name} (${device.device_type})`,
				description: device.serial_number || "No serial number",
			}));
			setAllDevices(deviceOptions);
		}
		catch (error: any) {
			message.error(t("devices.error.load"));
		}
		finally {
			setDevicesLoading(false);
		}
	};

	const loadUser = async (id: string) => {
		try {
			const user = await fetchUser(id);
			setRole(user.role);
			setSelectedDeviceIds(user.device_ids || []);
			form.setFieldsValue({
				username: user.username,
				email: user.email,
				role: user.role,
				is_active: user.is_active,
			});
		}
		catch (error: any) {
			message.error(t("users.error.load"));
		}
	};

	const handleRoleChange = (newRole: "administrator" | "operator") => {
		setRole(newRole);
		if (newRole === "administrator") {
			setSelectedDeviceIds([]);
		}
	};

	const handleTransferChange: TransferProps["onChange"] = (newTargetKeys) => {
		setSelectedDeviceIds(newTargetKeys as string[]);
	};

	const handleSubmit = async () => {
		try {
			setLoading(true);
			const values = await form.validateFields();

			const userData = {
				username: values.username,
				password: isEdit ? undefined : values.password,
				email: values.email || undefined,
				role: values.role,
				device_ids: role === "administrator" ? undefined : selectedDeviceIds,
			};

			if (isEdit && userId) {
				await updateUser(userId, {
					...userData,
					is_active: values.is_active,
				});
				message.success(t("users.success.updated"));
			}
			else {
				await createUser(userData);
				message.success(t("users.success.created"));
			}

			onSuccess();
			onCancel();
		}
		catch (error: any) {
			console.error("Form validation failed:", error);
			message.error(error.response?.data?.error?.message || t("users.error.save"));
		}
		finally {
			setLoading(false);
		}
	};

	return (
		<Modal
			title={isEdit ? t("users.edit_user") : t("users.add_user")}
			open={open}
			onCancel={onCancel}
			width={800}
			footer={[
				<Button key="cancel" onClick={onCancel}>
					{t("common.cancel")}
				</Button>,
				<Button key="submit" type="primary" loading={loading} onClick={handleSubmit}>
					{isEdit ? t("common.save") : t("common.create")}
				</Button>,
			]}
		>
			<Form form={form} layout="vertical" autoComplete="off">
				<Form.Item
					name="username"
					label={t("users.table.username")}
					rules={[
						{ required: true, message: t("users.validation.username_required") },
						{ min: 3, message: t("users.validation.username_min") },
					]}
				>
					<Input placeholder={t("users.placeholder.username")} />
				</Form.Item>

				{!isEdit && (
					<Form.Item
						name="password"
						label={t("common.password")}
						rules={[
							{ required: true, message: t("users.validation.password_required") },
							{ min: 6, message: t("users.validation.password_min") },
						]}
					>
						<Input.Password placeholder={t("users.placeholder.password")} />
					</Form.Item>
				)}

				<Form.Item
					name="email"
					label={t("users.table.email")}
					rules={[
						{ type: "email", message: t("users.validation.email_invalid") },
					]}
				>
					<Input placeholder={t("users.placeholder.email")} />
				</Form.Item>

				<Form.Item
					name="role"
					label={t("users.table.role")}
					rules={[{ required: true, message: t("users.validation.role_required") }]}
				>
					<Select
						placeholder={t("users.placeholder.role")}
						onChange={handleRoleChange}
						value={role}
						optionLabelProp="label"
					>
						<Select.Option value="operator" label={t("users.roles.operator")}>
							<div>
								<div style={{ fontWeight: "bold" }}>{t("users.roles.operator")}</div>
								<div style={{ fontSize: "12px", color: "#8c8c8c" }}>
									{t("users.role_desc.operator")}
								</div>
							</div>
						</Select.Option>
						<Select.Option value="administrator" label={t("users.roles.admin")}>
							<div>
								<div style={{ fontWeight: "bold" }}>{t("users.roles.admin")}</div>
								<div style={{ fontSize: "12px", color: "#8c8c8c" }}>
									{t("users.role_desc.admin")}
								</div>
							</div>
						</Select.Option>
					</Select>
				</Form.Item>

				{isEdit && (
					<Form.Item
						name="is_active"
						label={t("users.table.status")}
						valuePropName="checked"
					>
						<Switch
							checkedChildren={t("users.status.active")}
							unCheckedChildren={t("users.status.inactive")}
						/>
					</Form.Item>
				)}

				{role === "operator" && (
					<Form.Item label={t("users.table.devices")}>
						<Transfer
							dataSource={allDevices}
							targetKeys={selectedDeviceIds}
							onChange={handleTransferChange}
							render={item => `${item.title}`}
							listStyle={{
								width: 300,
								height: 300,
							}}
							locale={{
								itemUnit: t("common.item"),
								itemsUnit: t("common.items"),
								searchPlaceholder: t("common.search"),
								selectAll: t("common.selectAll"),
								selectInvert: t("common.selectInvert"),
							}}
							disabled={devicesLoading}
						/>
						<div style={{ marginTop: 8, fontSize: "12px", color: "#8c8c8c" }}>
							{t("users.devices_help")}
						</div>
					</Form.Item>
				)}

				{role === "administrator" && (
					<div style={{ padding: "12px", backgroundColor: "#f0f8ff", borderRadius: "4px", marginBottom: "16px" }}>
						{t("users.admin_note")}
					</div>
				)}
			</Form>
		</Modal>
	);
}

import { useEffect, useState } from "react";
import { Modal, Form, Input, Select, Switch, message, Transfer, Button, Space } from "antd";
import type { TransferProps } from "antd";
import { fetchUsers, fetchUser, createUser, updateUser, fetchDevices, fetchDeviceTypes, fetchDeviceProtocols, type User, type Device, type DeviceTypeInfo, type DeviceProtocolInfo } from "#src/api/home";
import { useTranslation } from "react-i18next";

interface UserFormModalProps {
	open: boolean;
	userId?: string | null;
	onCancel: () => void;
	onSuccess: () => void;
}

interface DeviceOption {
	key: string;
	title: string;
	description: string;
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
		} catch (error) {
			console.error("Failed to load device types:", error);
		}
	};

	// Загрузить данные пользователя при редактировании
	useEffect(() => {
		if (open && userId) {
			loadUser(userId);
		} else if (open) {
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
		} catch (error: any) {
			message.error(t("devices.error.load", "Error loading devices"));
		} finally {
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
		} catch (error: any) {
			message.error(t("users.error.load", "Error loading user"));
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
				message.success(t("users.success.updated", "User updated"));
			} else {
				await createUser(userData);
				message.success(t("users.success.created", "User created"));
			}

			onSuccess();
			onCancel();
		} catch (error: any) {
			console.error("Form validation failed:", error);
			message.error(error.response?.data?.error?.message || t("users.error.save", "Error saving user"));
		} finally {
			setLoading(false);
		}
	};

	return (
		<Modal
			title={isEdit ? t("users.edit_user", "Edit User") : t("users.add_user", "Add User")}
			open={open}
			onCancel={onCancel}
			width={800}
			footer={[
				<Button key="cancel" onClick={onCancel}>
					{t("common.cancel", "Cancel")}
				</Button>,
				<Button key="submit" type="primary" loading={loading} onClick={handleSubmit}>
					{isEdit ? t("common.save", "Save") : t("common.create", "Create")}
				</Button>,
			]}
		>
			<Form form={form} layout="vertical" autoComplete="off">
				<Form.Item
					name="username"
					label={t("users.table.username", "Username")}
					rules={[
						{ required: true, message: t("users.validation.username_required", "Username is required") },
						{ min: 3, message: t("users.validation.username_min", "Username must be at least 3 characters") },
					]}
				>
					<Input placeholder={t("users.placeholder.username", "Enter username")} />
				</Form.Item>

				{!isEdit && (
					<Form.Item
						name="password"
						label={t("common.password", "Password")}
						rules={[
							{ required: true, message: t("users.validation.password_required", "Password is required") },
							{ min: 6, message: t("users.validation.password_min", "Password must be at least 6 characters") },
						]}
					>
						<Input.Password placeholder={t("users.placeholder.password", "Enter password")} />
					</Form.Item>
				)}

				<Form.Item
					name="email"
					label={t("users.table.email", "Email")}
					rules={[
						{ type: "email", message: t("users.validation.email_invalid", "Invalid email format") },
					]}
				>
					<Input placeholder={t("users.placeholder.email", "Enter email (optional)")} />
				</Form.Item>

				<Form.Item
					name="role"
					label={t("users.table.role", "Role")}
					rules={[{ required: true, message: t("users.validation.role_required", "Role is required") }]}
				>
					<Select
						placeholder={t("users.placeholder.role", "Select role")}
						onChange={handleRoleChange}
						value={role}
						optionLabelProp="label"
					>
						<Select.Option value="operator" label={t("users.roles.operator", "Operator")}>
							<div>
								<div style={{ fontWeight: "bold" }}>{t("users.roles.operator", "Operator")}</div>
								<div style={{ fontSize: "12px", color: "#8c8c8c" }}>
									{t("users.role_desc.operator", "Can operate assigned devices")}
								</div>
							</div>
						</Select.Option>
						<Select.Option value="administrator" label={t("users.roles.admin", "Administrator")}>
							<div>
								<div style={{ fontWeight: "bold" }}>{t("users.roles.admin", "Administrator")}</div>
								<div style={{ fontSize: "12px", color: "#8c8c8c" }}>
									{t("users.role_desc.admin", "Full access to all devices and system")}
								</div>
							</div>
						</Select.Option>
					</Select>
				</Form.Item>

				{isEdit && (
					<Form.Item
						name="is_active"
						label={t("users.table.status", "Status")}
						valuePropName="checked"
					>
						<Switch
							checkedChildren={t("users.status.active", "Active")}
							unCheckedChildren={t("users.status.inactive", "Inactive")}
						/>
					</Form.Item>
				)}

				{role === "operator" && (
					<Form.Item label={t("users.table.devices", "Available Devices")}>
						<Transfer
							dataSource={allDevices}
							targetKeys={selectedDeviceIds}
							onChange={handleTransferChange}
							render={(item) => `${item.title}`}
							listStyle={{
								width: 300,
								height: 300,
							}}
							locale={{
								itemUnit: t("common.item", "item"),
								itemsUnit: t("common.items", "items"),
								searchPlaceholder: t("common.search", "Search"),
								selectAll: t("common.selectAll", "Select all"),
								selectInvert: t("common.selectInvert", "Invert selection"),
							}}
							disabled={devicesLoading}
						/>
						<div style={{ marginTop: 8, fontSize: "12px", color: "#8c8c8c" }}>
							{t("users.devices_help", "Select devices this user can access")}
						</div>
					</Form.Item>
				)}

				{role === "administrator" && (
					<div style={{ padding: "12px", backgroundColor: "#f0f8ff", borderRadius: "4px", marginBottom: "16px" }}>
						{t("users.admin_note", "Administrators have access to all devices automatically")}
					</div>
				)}
			</Form>
		</Modal>
	);
}
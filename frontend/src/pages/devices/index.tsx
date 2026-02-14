import type { Device, DeviceProtocolInfo, DeviceTypeInfo } from "#src/api/home";
import { deleteDevice, fetchDeviceProtocols, fetchDevices, fetchDeviceTypes } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import DeviceFormModal from "#src/components/devices/DeviceFormModal";

import { CopyOutlined, DeleteOutlined, EditOutlined, PlusOutlined } from "@ant-design/icons";
import { Button, message, Popconfirm, Space, Table, Tag, Tooltip } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function DevicesPage() {
	const [devices, setDevices] = useState<Device[]>([]);
	const [loading, setLoading] = useState(false);
	const [modalVisible, setModalVisible] = useState(false);
	const [editingDevice, setEditingDevice] = useState<Device | null>(null);
	const [deviceTypes, setDeviceTypes] = useState<DeviceTypeInfo[]>([]);
	const [deviceProtocols, setDeviceProtocols] = useState<DeviceProtocolInfo[]>([]);
	const { t } = useTranslation();

	const loadDevices = async () => {
		setLoading(true);
		try {
			const data = await fetchDevices();
			setDevices(data);
		}
		catch (error) {
			console.error("Error loading devices:", error);
			message.error(t("devices.error.load", "Error loading devices"));
		}
		finally {
			setLoading(false);
		}
	};

	const loadDeviceTypesAndProtocols = async () => {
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
			// Error is used in console.error above
		}
	};

	useEffect(() => {
		loadDevices();
		loadDeviceTypesAndProtocols();
	}, []);

	const handleDelete = async (id: string) => {
		try {
			await deleteDevice(id);
			message.success(t("devices.success.deleted", "Device deleted"));
			loadDevices();
		}
		catch (error) {
			message.error(t("devices.error.delete", "Error deleting device"));
		}
	};

	const handleEdit = (device: Device) => {
		setEditingDevice(device);
		setModalVisible(true);
	};

	const handleAdd = () => {
		setEditingDevice(null);
		setModalVisible(true);
	};

	const handleModalClose = () => {
		setModalVisible(false);
		setEditingDevice(null);
	};

	const handleModalSuccess = () => {
		loadDevices();
	};

	const handleCopyCode = async (code: string) => {
		try {
			await navigator.clipboard.writeText(code);
			message.success(t("devices.success.code_copied", "Code copied"));
		}
		catch (error) {
			message.error(t("devices.error.copy_code", "Failed to copy code"));
		}
	};

	const columns = [
		{
			title: t("devices.table.code", "Код"),
			dataIndex: "name",
			key: "name",
			width: 180,
			render: (name: string) => (
				<Space size={6}>
					<strong>{name}</strong>
					<Tooltip title={t("common.copy", "Copy")}>
						<Button
							type="text"
							size="small"
							icon={<CopyOutlined />}
							onClick={() => handleCopyCode(name)}
						/>
					</Tooltip>
				</Space>
			),
		},
		{
			title: t("devices.table.type", "Type"),
			dataIndex: "device_type",
			key: "device_type",
			filters: deviceTypes.map(type => ({
				text: type.label,
				value: type.value,
			})),
			onFilter: (value: any, record: Device) => record.device_type === value,
			render: (type: string) => {
				const typeInfo = deviceTypes.find(t => t.value === type);
				return typeInfo ? typeInfo.label : type;
			},
		},
		{
			title: t("devices.table.protocol", "Protocol"),
			dataIndex: "protocol",
			key: "protocol",
			filters: deviceProtocols.filter(protocol => !protocol.disabled).map(protocol => ({
				text: protocol.label,
				value: protocol.value,
			})),
			onFilter: (value: any, record: Device) => record.protocol === value,
			render: (protocol: string) => {
				const protocolInfo = deviceProtocols.find(p => p.value === protocol);
				return protocolInfo ? protocolInfo.label : protocol;
			},
		},
		{
			title: t("devices.table.serial_number", "Serial Number"),
			dataIndex: "serial_number",
			key: "serial_number",
			render: (num: string | null) => num || "-",
		},
		{
			title: t("devices.table.status", "Status"),
			dataIndex: "is_active",
			key: "is_active",
			render: (is_active: boolean) => (
				<Tag color={is_active ? "green" : "red"}>
					{is_active ? t("devices.status.active", "Active") : t("devices.status.inactive", "Inactive")}
				</Tag>
			),
		},
		{
			title: t("devices.table.actions", "Actions"),
			key: "actions",
			render: (_: any, record: Device) => (
				<Space>
					<Button
						icon={<EditOutlined />}
						size="small"
						onClick={() => handleEdit(record)}
					>
						{t("common.edit", "Edit")}
					</Button>
					<Popconfirm
						title={t("devices.confirm.delete", "Delete device?")}
						onConfirm={() => handleDelete(record.id)}
						okText={t("common.yes", "Yes")}
						cancelText={t("common.no", "No")}
					>
						<Button icon={<DeleteOutlined />} size="small" danger>
							{t("common.delete", "Delete")}
						</Button>
					</Popconfirm>
				</Space>
			),
		},
	];

	return (
		<BasicContent>
			<div className="flex justify-between items-center mb-6">
				<div></div>
				<Button
					type="primary"
					icon={<PlusOutlined />}
					onClick={handleAdd}
				>
					{t("devices.add_device", "Add Device")}
				</Button>
			</div>

			<Table
				columns={columns}
				dataSource={devices}
				loading={loading}
				rowKey="id"
			/>

			<DeviceFormModal
				visible={modalVisible}
				device={editingDevice}
				onClose={handleModalClose}
				onSuccess={handleModalSuccess}
			/>
		</BasicContent>
	);
}

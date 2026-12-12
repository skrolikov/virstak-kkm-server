import type { Device, DeviceLink, DeviceProtocolInfo, DeviceTypeInfo } from "#src/api/home";
import type { ProColumns } from "@ant-design/pro-components";

import { deleteDevice, fetchDeviceLinks, fetchDeviceProtocols, fetchDevices, fetchDeviceTypes } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import { BasicTable } from "#src/components/basic-table";
import DeviceFormModal from "#src/components/devices/DeviceFormModal";

import { CopyOutlined, DeleteOutlined, EditOutlined, PlusOutlined } from "@ant-design/icons";
import { Button, message, Popconfirm, Space, Tag, Tooltip } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function DevicesPage() {
	const [devices, setDevices] = useState<Device[]>([]);
	const [loading, setLoading] = useState(false);
	const [modalVisible, setModalVisible] = useState(false);
	const [editingDevice, setEditingDevice] = useState<Device | null>(null);
	const [deviceTypes, setDeviceTypes] = useState<DeviceTypeInfo[]>([]);
	const [deviceProtocols, setDeviceProtocols] = useState<DeviceProtocolInfo[]>([]);
	const [links, setLinks] = useState<Record<string, DeviceLink>>({});
	const { t } = useTranslation();

	const loadDevices = async () => {
		setLoading(true);
		try {
			const data = await fetchDevices();
			setDevices(data);
		}
		catch (error) {
			console.error("Error loading devices:", error);
			message.error(t("devices.error.load"));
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

	const loadLinks = async () => {
		try {
			const data = await fetchDeviceLinks();
			setLinks(Object.fromEntries(data.map(item => [item.device_id, item])));
		}
		catch (error) {
			console.error("Error loading device links:", error);
		}
	};

	useEffect(() => {
		loadDevices();
		loadDeviceTypesAndProtocols();
		loadLinks();
		const timer = window.setInterval(loadLinks, 10000);
		return () => window.clearInterval(timer);
	}, []);

	const handleDelete = async (id: string) => {
		try {
			await deleteDevice(id);
			message.success(t("devices.success.deleted"));
			loadDevices();
		}
		catch {
			message.error(t("devices.error.delete"));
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
			message.success(t("devices.success.code_copied"));
		}
		catch {
			message.error(t("devices.error.copy_code"));
		}
	};

	const columns: ProColumns<Device>[] = [
		{
			title: t("devices.table.code"),
			dataIndex: "name",
			key: "name",
			width: 180,
			render: (_, record) => (
				<Space size={6}>
					<strong>{record.name}</strong>
					<Tooltip title={t("common.copy")}>
						<Button
							type="text"
							size="small"
							icon={<CopyOutlined />}
							onClick={() => handleCopyCode(record.name)}
						/>
					</Tooltip>
				</Space>
			),
		},
		{
			title: t("devices.table.type"),
			dataIndex: "device_type",
			key: "device_type",
			filters: deviceTypes.map(type => ({
				text: type.label,
				value: type.value,
			})),
			onFilter: (value: any, record: Device) => record.device_type === value,
			render: (_, record) => {
				const typeInfo = deviceTypes.find(type => type.value === record.device_type);
				return typeInfo ? typeInfo.label : record.device_type;
			},
		},
		{
			title: t("devices.table.protocol"),
			dataIndex: "protocol",
			key: "protocol",
			filters: deviceProtocols.filter(protocol => !protocol.disabled).map(protocol => ({
				text: protocol.label,
				value: protocol.value,
			})),
			onFilter: (value: any, record: Device) => record.protocol === value,
			render: (_, record) => {
				const protocolInfo = deviceProtocols.find(protocol => protocol.value === record.protocol);
				return protocolInfo ? protocolInfo.label : record.protocol;
			},
		},
		{
			title: t("devices.table.serial_number"),
			dataIndex: "serial_number",
			key: "serial_number",
			render: (_, record) => record.serial_number || "-",
		},
		{
			title: t("devices.table.link"),
			key: "link",
			width: 220,
			render: (_, record) => {
				const link = links[record.id];
				if (!record.is_active) {
					return <Tag>выключена</Tag>;
				}
				if (!link) {
					return <Tag>{t("devices.link.unknown")}</Tag>;
				}
				return (
					<Tooltip title={link.detail}>
						<Tag color={link.online ? "green" : "red"}>
							{link.online ? "на связи" : "нет связи"}
						</Tag>
					</Tooltip>
				);
			},
		},
		{
			title: t("devices.table.status"),
			dataIndex: "is_active",
			key: "is_active",
			render: (_, record) => (
				<Tag color={record.is_active ? "green" : "red"}>
					{record.is_active ? t("devices.status.active") : t("devices.status.inactive")}
				</Tag>
			),
		},
		{
			title: t("devices.table.actions"),
			key: "actions",
			render: (_, record) => (
				<Space>
					<Button
						icon={<EditOutlined />}
						size="small"
						onClick={() => handleEdit(record)}
					>
						{t("common.edit")}
					</Button>
					<Popconfirm
						title={t("devices.confirm.delete")}
						onConfirm={() => handleDelete(record.id)}
						okText={t("common.yes")}
						cancelText={t("common.no")}
					>
						<Button icon={<DeleteOutlined />} size="small" danger>
							{t("common.delete")}
						</Button>
					</Popconfirm>
				</Space>
			),
		},
	];

	return (
		<BasicContent className="h-full">
			<p className="mb-3 text-sm text-colorTextSecondary">{t("devices.link.hint")}</p>
			<BasicTable<Device>
				adaptive
				columns={columns}
				dataSource={devices}
				loading={loading}
				rowKey="id"
				search={false}
				options={{
					reload: () => loadDevices(),
				}}
				toolBarRender={() => [
					<Button
						key="add-device"
						type="primary"
						icon={<PlusOutlined />}
						onClick={handleAdd}
					>
						{t("devices.add_device")}
					</Button>,
				]}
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

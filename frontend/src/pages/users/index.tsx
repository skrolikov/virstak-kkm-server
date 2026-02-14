import type { User } from "#src/api/home";
import { deleteUser, fetchUsers } from "#src/api/home";
import { BasicContent } from "#src/components/basic-content";
import UserFormModal from "#src/components/users/UserFormModal";
import { DeleteOutlined, DesktopOutlined, EditOutlined, PlusOutlined } from "@ant-design/icons";
import { Button, message, Popconfirm, Space, Table, Tag, Tooltip } from "antd";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

export default function UsersPage() {
	const [users, setUsers] = useState<User[]>([]);
	const [loading, setLoading] = useState(false);
	const [modalOpen, setModalOpen] = useState(false);
	const [editingUserId, setEditingUserId] = useState<string | null>(null);
	const { t } = useTranslation();

	useEffect(() => {
		loadUsers();
	}, []);

	const loadUsers = async () => {
		setLoading(true);
		try {
			const data = await fetchUsers();
			setUsers(data);
		}
		catch (error: any) {
			message.error(t("users.error.load", "Error loading users"));
		}
		finally {
			setLoading(false);
		}
	};

	const handleDelete = async (id: string) => {
		try {
			await deleteUser(id);
			message.success(t("users.success.deleted", "User deleted"));
			loadUsers();
		}
		catch (error: any) {
			message.error(t("users.error.delete", "Error deleting user"));
		}
	};

	const handleAdd = () => {
		setEditingUserId(null);
		setModalOpen(true);
	};

	const handleEdit = (id: string) => {
		setEditingUserId(id);
		setModalOpen(true);
	};

	const handleModalClose = () => {
		setModalOpen(false);
		setEditingUserId(null);
	};

	const handleModalSuccess = () => {
		setModalOpen(false);
		setEditingUserId(null);
		loadUsers();
	};

	const columns = [
		{
			title: t("users.table.username", "Username"),
			dataIndex: "username",
			key: "username",
			sorter: (a: User, b: User) => a.username.localeCompare(b.username),
		},
		{
			title: t("users.table.email", "Email"),
			dataIndex: "email",
			key: "email",
			render: (email: string | null) => email || "-",
		},
		{
			title: t("users.table.role", "Role"),
			dataIndex: "role",
			key: "role",
			render: (role: string) => (
				<Tag color={role === "administrator" ? "blue" : "green"}>
					{role === "administrator" ? t("users.roles.admin", "Administrator") : t("users.roles.operator", "Operator")}
				</Tag>
			),
			filters: [
				{ text: t("users.roles.admin", "Administrator"), value: "administrator" },
				{ text: t("users.roles.operator", "Operator"), value: "operator" },
			],
			onFilter: (value: any, record: User) => record.role === value,
		},
		{
			title: t("users.table.devices", "Available Devices"),
			dataIndex: "device_ids",
			key: "device_ids",
			render: (deviceIds: string[], record: User) => {
				if (record.role === "administrator") {
					return (
						<Tooltip title={t("users.admin_all_devices", "Administrator has access to all devices")}>
							<Tag color="blue" icon={<DesktopOutlined />}>
								{t("users.all_devices", "All devices")}
							</Tag>
						</Tooltip>
					);
				}

				if (!deviceIds || deviceIds.length === 0) {
					return <Tag color="orange">{t("users.no_devices", "No access")}</Tag>;
				}

				return (
					<Tooltip title={`${t("users.access_to", "Access to")} ${deviceIds.length} ${t("users.devices_count", "device(s)")}`}>
						<Tag color="green" icon={<DesktopOutlined />}>
							{deviceIds.length}
							{" "}
							{deviceIds.length === 1 ? t("users.device", "device") : t("users.devices", "devices")}
						</Tag>
					</Tooltip>
				);
			},
		},
		{
			title: t("users.table.status", "Status"),
			dataIndex: "is_active",
			key: "is_active",
			render: (is_active: boolean) => (
				<Tag color={is_active ? "green" : "red"}>
					{is_active ? t("users.status.active", "Active") : t("users.status.inactive", "Inactive")}
				</Tag>
			),
			filters: [
				{ text: t("users.status.active", "Active"), value: true },
				{ text: t("users.status.inactive", "Inactive"), value: false },
			],
			onFilter: (value: any, record: User) => record.is_active === value,
		},
		{
			title: t("users.table.actions", "Actions"),
			key: "actions",
			render: (_: any, record: User) => (
				<Space>
					<Button
						icon={<EditOutlined />}
						size="small"
						onClick={() => handleEdit(record.id)}
					>
						{t("common.edit", "Edit")}
					</Button>
					<Popconfirm
						title={t("users.confirm.delete", "Delete user?")}
						description={t("users.confirm.delete_desc", "This action cannot be undone")}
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
			<div className="mb-6 flex items-center justify-between">
				<div>
					<h1 className="text-2xl font-bold">{t("users.title", "Users")}</h1>
					<p className="text-gray-500 mt-1">
						{t("users.description", "User management and device access control")}
					</p>
				</div>
				<Button
					type="primary"
					icon={<PlusOutlined />}
					onClick={handleAdd}
				>
					{t("users.add_user", "Add User")}
				</Button>
			</div>

			<Table
				columns={columns}
				dataSource={users}
				loading={loading}
				rowKey="id"
				pagination={{
					pageSize: 10,
					showSizeChanger: true,
					showTotal: total => `${t("users.total", "Total users")}: ${total}`,
				}}
			/>

			<UserFormModal
				open={modalOpen}
				userId={editingUserId}
				onCancel={handleModalClose}
				onSuccess={handleModalSuccess}
			/>
		</BasicContent>
	);
}

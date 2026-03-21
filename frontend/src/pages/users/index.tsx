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
			message.error(t("users.error.load"));
		}
		finally {
			setLoading(false);
		}
	};

	const handleDelete = async (id: string) => {
		try {
			await deleteUser(id);
			message.success(t("users.success.deleted"));
			loadUsers();
		}
		catch (error: any) {
			message.error(t("users.error.delete"));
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
			title: t("users.table.username"),
			dataIndex: "username",
			key: "username",
			sorter: (a: User, b: User) => a.username.localeCompare(b.username),
		},
		{
			title: t("users.table.email"),
			dataIndex: "email",
			key: "email",
			render: (email: string | null) => email || "-",
		},
		{
			title: t("users.table.role"),
			dataIndex: "role",
			key: "role",
			render: (role: string) => (
				<Tag color={role === "administrator" ? "blue" : "green"}>
					{role === "administrator" ? t("users.roles.admin") : t("users.roles.operator")}
				</Tag>
			),
			filters: [
				{ text: t("users.roles.admin"), value: "administrator" },
				{ text: t("users.roles.operator"), value: "operator" },
			],
			onFilter: (value: any, record: User) => record.role === value,
		},
		{
			title: t("users.table.devices"),
			dataIndex: "device_ids",
			key: "device_ids",
			render: (deviceIds: string[], record: User) => {
				if (record.role === "administrator") {
					return (
						<Tooltip title={t("users.admin_all_devices")}>
							<Tag color="blue" icon={<DesktopOutlined />}>
								{t("users.all_devices")}
							</Tag>
						</Tooltip>
					);
				}

				if (!deviceIds || deviceIds.length === 0) {
					return <Tag color="orange">{t("users.no_devices")}</Tag>;
				}

				return (
					<Tooltip title={`${t("users.access_to")} ${deviceIds.length} ${t("users.devices_count")}`}>
						<Tag color="green" icon={<DesktopOutlined />}>
							{deviceIds.length}
							{" "}
							{deviceIds.length === 1 ? t("users.device") : t("users.devices")}
						</Tag>
					</Tooltip>
				);
			},
		},
		{
			title: t("users.table.status"),
			dataIndex: "is_active",
			key: "is_active",
			render: (is_active: boolean) => (
				<Tag color={is_active ? "green" : "red"}>
					{is_active ? t("users.status.active") : t("users.status.inactive")}
				</Tag>
			),
			filters: [
				{ text: t("users.status.active"), value: true },
				{ text: t("users.status.inactive"), value: false },
			],
			onFilter: (value: any, record: User) => record.is_active === value,
		},
		{
			title: t("users.table.actions"),
			key: "actions",
			render: (_: any, record: User) => (
				<Space>
					<Button
						icon={<EditOutlined />}
						size="small"
						onClick={() => handleEdit(record.id)}
					>
						{t("common.edit")}
					</Button>
					<Popconfirm
						title={t("users.confirm.delete")}
						description={t("users.confirm.delete_desc")}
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
		<BasicContent>
			<div className="mb-6 flex items-center justify-between">
				<div>
					<h1 className="text-2xl font-bold">{t("users.title")}</h1>
					<p className="text-gray-500 mt-1">
						{t("users.description")}
					</p>
				</div>
				<Button
					type="primary"
					icon={<PlusOutlined />}
					onClick={handleAdd}
				>
					{t("users.add_user")}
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
					showTotal: total => `${t("users.total")}: ${total}`,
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

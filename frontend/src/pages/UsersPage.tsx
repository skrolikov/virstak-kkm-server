import { useState, useEffect } from 'react'
import { Table, Button, Space, Tag, message, Popconfirm, Tooltip } from 'antd'
import { PlusOutlined, EditOutlined, DeleteOutlined, DesktopOutlined } from '@ant-design/icons'
import userService, { User } from '../services/userService'
import UserFormModal from '../components/users/UserFormModal'

export default function UsersPage() {
  const [users, setUsers] = useState<User[]>([])
  const [loading, setLoading] = useState(false)
  const [modalOpen, setModalOpen] = useState(false)
  const [editingUserId, setEditingUserId] = useState<string | null>(null)

  useEffect(() => {
    loadUsers()
  }, [])

  const loadUsers = async () => {
    setLoading(true)
    try {
      const data = await userService.list()
      setUsers(data)
    } catch (error: any) {
      message.error('Ошибка загрузки пользователей')
    } finally {
      setLoading(false)
    }
  }

  const handleDelete = async (id: string) => {
    try {
      await userService.delete(id)
      message.success('Пользователь удален')
      loadUsers()
    } catch (error: any) {
      message.error(error.response?.data?.message || 'Ошибка удаления пользователя')
    }
  }

  const handleAdd = () => {
    setEditingUserId(null)
    setModalOpen(true)
  }

  const handleEdit = (id: string) => {
    setEditingUserId(id)
    setModalOpen(true)
  }

  const handleModalClose = () => {
    setModalOpen(false)
    setEditingUserId(null)
  }

  const handleModalSuccess = () => {
    setModalOpen(false)
    setEditingUserId(null)
    loadUsers()
  }

  const columns = [
    {
      title: 'Логин',
      dataIndex: 'username',
      key: 'username',
      sorter: (a: User, b: User) => a.username.localeCompare(b.username),
    },
    {
      title: 'Email',
      dataIndex: 'email',
      key: 'email',
      render: (email: string | null) => email || '-',
    },
    {
      title: 'Роль',
      dataIndex: 'role',
      key: 'role',
      render: (role: string) => (
        <Tag color={role === 'administrator' ? 'blue' : 'green'}>
          {role === 'administrator' ? 'Администратор' : 'Оператор'}
        </Tag>
      ),
      filters: [
        { text: 'Администратор', value: 'administrator' },
        { text: 'Оператор', value: 'operator' },
      ],
      onFilter: (value: any, record: User) => record.role === value,
    },
    {
      title: 'Доступные устройства',
      dataIndex: 'device_ids',
      key: 'device_ids',
      render: (deviceIds: string[], record: User) => {
        if (record.role === 'administrator') {
          return (
            <Tooltip title="Администратор имеет доступ ко всем устройствам">
              <Tag color="blue" icon={<DesktopOutlined />}>
                Все устройства
              </Tag>
            </Tooltip>
          )
        }
        
        if (!deviceIds || deviceIds.length === 0) {
          return <Tag color="orange">Нет доступа</Tag>
        }
        
        return (
          <Tooltip title={`Доступ к ${deviceIds.length} устройству(ам)`}>
            <Tag color="green" icon={<DesktopOutlined />}>
              {deviceIds.length} {deviceIds.length === 1 ? 'устройство' : 'устройств'}
            </Tag>
          </Tooltip>
        )
      },
    },
    {
      title: 'Статус',
      dataIndex: 'is_active',
      key: 'is_active',
      render: (is_active: boolean) => (
        <Tag color={is_active ? 'green' : 'red'}>
          {is_active ? 'Активен' : 'Заблокирован'}
        </Tag>
      ),
      filters: [
        { text: 'Активен', value: true },
        { text: 'Заблокирован', value: false },
      ],
      onFilter: (value: any, record: User) => record.is_active === value,
    },
    {
      title: 'Действия',
      key: 'actions',
      render: (_: any, record: User) => (
        <Space>
          <Button 
            icon={<EditOutlined />} 
            size="small"
            onClick={() => handleEdit(record.id)}
          >
            Изменить
          </Button>
          <Popconfirm
            title="Удалить пользователя?"
            description="Это действие нельзя отменить"
            onConfirm={() => handleDelete(record.id)}
            okText="Да"
            cancelText="Нет"
          >
            <Button icon={<DeleteOutlined />} size="small" danger>
              Удалить
            </Button>
          </Popconfirm>
        </Space>
      ),
    },
  ]

  return (
    <div>
      <div className="flex justify-between items-center mb-6">
        <div>
          <h1 className="text-2xl font-bold">Пользователи</h1>
          <p className="text-gray-500 mt-1">
            Управление пользователями системы и их доступом к устройствам
          </p>
        </div>
        <Button 
          type="primary" 
          icon={<PlusOutlined />}
          onClick={handleAdd}
        >
          Добавить пользователя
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
          showTotal: (total) => `Всего пользователей: ${total}`,
        }}
      />

      <UserFormModal
        open={modalOpen}
        userId={editingUserId}
        onCancel={handleModalClose}
        onSuccess={handleModalSuccess}
      />
    </div>
  )
}

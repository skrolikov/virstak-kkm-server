import { useState, useEffect } from 'react'
import { Table, Button, Space, Tag, message, Popconfirm } from 'antd'
import { PlusOutlined, EditOutlined, DeleteOutlined } from '@ant-design/icons'
import { deviceService, Device } from '../services/deviceService'
import DeviceFormModal from '../components/devices/DeviceFormModal'

export default function DevicesPage() {
  const [devices, setDevices] = useState<Device[]>([])
  const [loading, setLoading] = useState(false)
  const [modalVisible, setModalVisible] = useState(false)
  const [editingDevice, setEditingDevice] = useState<Device | null>(null)

  useEffect(() => {
    loadDevices()
  }, [])

  const loadDevices = async () => {
    setLoading(true)
    try {
      const data = await deviceService.listDevices()
      setDevices(data)
    } catch (error: any) {
      message.error('Ошибка загрузки устройств')
    } finally {
      setLoading(false)
    }
  }

  const handleDelete = async (id: string) => {
    try {
      await deviceService.deleteDevice(id)
      message.success('Устройство удалено')
      loadDevices()
    } catch (error: any) {
      message.error('Ошибка удаления устройства')
    }
  }

  const handleEdit = (device: Device) => {
    setEditingDevice(device)
    setModalVisible(true)
  }

  const handleAdd = () => {
    setEditingDevice(null)
    setModalVisible(true)
  }

  const handleModalClose = () => {
    setModalVisible(false)
    setEditingDevice(null)
  }

  const handleModalSuccess = () => {
    loadDevices()
  }

  const columns = [
    {
      title: 'Название',
      dataIndex: 'name',
      key: 'name',
      width: 120,
      render: (name: string) => <strong>{name}</strong>,
    },
    {
      title: 'Тип',
      dataIndex: 'device_type',
      key: 'device_type',
      render: (type: string) => {
        const labels: Record<string, string> = {
          fiscal_register: 'Фискальный регистратор',
          acquiring_terminal: 'Эквайринг',
          customer_display: 'Дисплей',
        }
        return labels[type] || type
      },
    },
    {
      title: 'Протокол',
      dataIndex: 'protocol',
      key: 'protocol',
      render: (protocol: string) => {
        const labels: Record<string, string> = {
          atol: 'Atol',
          shtrih_m: 'Штрих-М',
        }
        return labels[protocol] || protocol
      },
    },
    {
      title: 'Серийный номер',
      dataIndex: 'serial_number',
      key: 'serial_number',
      render: (num: string | null) => num || '-',
    },
    {
      title: 'Статус',
      dataIndex: 'is_active',
      key: 'is_active',
      render: (is_active: boolean) => (
        <Tag color={is_active ? 'green' : 'red'}>
          {is_active ? 'Активен' : 'Неактивен'}
        </Tag>
      ),
    },
    {
      title: 'Действия',
      key: 'actions',
      render: (_: any, record: Device) => (
        <Space>
          <Button icon={<EditOutlined />} size="small" onClick={() => handleEdit(record)}>
            Изменить
          </Button>
          <Popconfirm
            title="Удалить устройство?"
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
        <h1 className="text-2xl font-bold">Оборудование</h1>
        <Button type="primary" icon={<PlusOutlined />} onClick={handleAdd}>
          Добавить устройство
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
    </div>
  )
}

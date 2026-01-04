import { useState, useEffect } from 'react'
import { Table, Tag, DatePicker, Space, message } from 'antd'
import api from '../services/api'

const { RangePicker } = DatePicker

export default function OperationsPage() {
  const [operations, setOperations] = useState([])
  const [loading, setLoading] = useState(false)
  const [pagination, setPagination] = useState({ current: 1, pageSize: 50, total: 0 })

  useEffect(() => {
    loadOperations()
  }, [pagination.current])

  const loadOperations = async () => {
    setLoading(true)
    try {
      const offset = (pagination.current - 1) * pagination.pageSize
      const response = await api.get(`/operations?limit=${pagination.pageSize}&offset=${offset}`)
      setOperations(response.data.operations)
      setPagination({ ...pagination, total: response.data.total })
    } catch (error: any) {
      message.error('Ошибка загрузки операций')
    } finally {
      setLoading(false)
    }
  }

  const columns = [
    {
      title: 'Дата и время',
      dataIndex: 'created_at',
      key: 'created_at',
      render: (text: string) => new Date(text).toLocaleString('ru-RU'),
    },
    {
      title: 'Тип операции',
      dataIndex: 'operation_type',
      key: 'operation_type',
    },
    {
      title: 'Устройство',
      dataIndex: 'device_id',
      key: 'device_id',
      ellipsis: true,
    },
    {
      title: 'Статус',
      dataIndex: 'status',
      key: 'status',
      render: (status: string) => {
        const color = status === '"success"' ? 'green' : status === '"error"' ? 'red' : 'orange'
        return <Tag color={color}>{status.replace(/"/g, '')}</Tag>
      },
    },
    {
      title: 'Время выполнения',
      dataIndex: 'execution_time_ms',
      key: 'execution_time_ms',
      render: (ms: number | null) => (ms ? `${ms} мс` : '-'),
    },
  ]

  return (
    <div>
      <div className="flex justify-between items-center mb-6">
        <h1 className="text-2xl font-bold">История операций</h1>
        <Space>
          <RangePicker />
        </Space>
      </div>

      <Table
        columns={columns}
        dataSource={operations}
        loading={loading}
        rowKey="id"
        pagination={{
          ...pagination,
          onChange: (page) => setPagination({ ...pagination, current: page }),
        }}
      />
    </div>
  )
}

import { useState, useEffect } from 'react'
import { Form, Input, InputNumber, Button, Card, Space, message } from 'antd'
import api from '../services/api'

export default function SettingsPage() {
  const [form] = Form.useForm()
  const [loading, setLoading] = useState(false)

  useEffect(() => {
    loadSettings()
  }, [])

  const loadSettings = async () => {
    try {
      const response = await api.get('/settings')
      form.setFieldsValue({
        host: response.data.server.host,
        port: response.data.server.port,
        command_timeout: response.data.server.command_timeout,
      })
    } catch (error: any) {
      message.error('Ошибка загрузки настроек')
    }
  }

  const onFinish = async (values: any) => {
    setLoading(true)
    try {
      await api.put('/settings', values)
      message.success('Настройки сохранены')
    } catch (error: any) {
      message.error('Ошибка сохранения настроек')
    } finally {
      setLoading(false)
    }
  }

  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Настройки сервера</h1>

      <Card>
        <Form
          form={form}
          layout="vertical"
          onFinish={onFinish}
          autoComplete="off"
        >
          <Form.Item
            name="host"
            label="IP адрес сервера"
            rules={[{ required: true, message: 'Введите IP адрес' }]}
          >
            <Input placeholder="127.0.0.1" />
          </Form.Item>

          <Form.Item
            name="port"
            label="Порт сервера"
            rules={[{ required: true, message: 'Введите порт' }]}
          >
            <InputNumber min={1} max={65535} placeholder="8080" className="w-full" />
          </Form.Item>

          <Form.Item
            name="command_timeout"
            label="Таймаут команды (секунды)"
            rules={[{ required: true, message: 'Введите таймаут' }]}
          >
            <InputNumber min={1} max={300} placeholder="30" className="w-full" />
          </Form.Item>

          <Form.Item>
            <Space>
              <Button type="primary" htmlType="submit" loading={loading}>
                Сохранить
              </Button>
              <Button onClick={() => form.resetFields()}>
                Отмена
              </Button>
            </Space>
          </Form.Item>
        </Form>
      </Card>
    </div>
  )
}

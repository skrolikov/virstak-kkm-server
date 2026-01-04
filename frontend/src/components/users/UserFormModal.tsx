import { useEffect, useState } from 'react'
import { Modal, Form, Input, Select, Switch, message, Spin, Transfer } from 'antd'
import type { TransferProps } from 'antd'
import userService, { CreateUserRequest, UpdateUserRequest, User } from '../../services/userService'
import deviceService from '../../services/deviceService'

interface UserFormModalProps {
  open: boolean
  userId?: string | null
  onCancel: () => void
  onSuccess: () => void
}

interface Device {
  id: string
  name: string
}

export default function UserFormModal({ open, userId, onCancel, onSuccess }: UserFormModalProps) {
  const [form] = Form.useForm()
  const [loading, setLoading] = useState(false)
  const [devicesLoading, setDevicesLoading] = useState(false)
  const [allDevices, setAllDevices] = useState<Device[]>([])
  const [selectedDeviceIds, setSelectedDeviceIds] = useState<string[]>([])
  const [role, setRole] = useState<'administrator' | 'operator'>('operator')

  const isEdit = !!userId

  // Загрузить список устройств
  useEffect(() => {
    if (open) {
      loadDevices()
    }
  }, [open])

  // Загрузить данные пользователя при редактировании
  useEffect(() => {
    if (open && userId) {
      loadUser(userId)
    } else if (open) {
      form.resetFields()
      setSelectedDeviceIds([])
      setRole('operator')
    }
  }, [open, userId, form])

  const loadDevices = async () => {
    setDevicesLoading(true)
    try {
      const devices = await deviceService.list()
      setAllDevices(devices.map(d => ({ id: d.id, name: d.name })))
    } catch (error) {
      message.error('Не удалось загрузить список устройств')
    } finally {
      setDevicesLoading(false)
    }
  }

  const loadUser = async (id: string) => {
    setLoading(true)
    try {
      const user = await userService.getById(id)
      form.setFieldsValue({
        username: user.username,
        email: user.email || '',
        role: user.role,
        is_active: user.is_active,
      })
      setRole(user.role)
      setSelectedDeviceIds(user.device_ids || [])
    } catch (error) {
      message.error('Не удалось загрузить данные пользователя')
    } finally {
      setLoading(false)
    }
  }

  const handleSubmit = async () => {
    try {
      const values = await form.validateFields()
      setLoading(true)

      const data: CreateUserRequest | UpdateUserRequest = {
        username: values.username,
        email: values.email || undefined,
        role: values.role,
        is_active: values.is_active,
      }

      // Пароль обязателен при создании
      if (!isEdit) {
        if (!values.password) {
          message.error('Пароль обязателен при создании пользователя')
          setLoading(false)
          return
        }
        ;(data as CreateUserRequest).password = values.password
      } else if (values.password) {
        // При редактировании пароль опционален
        ;(data as UpdateUserRequest).password = values.password
      }

      // Для операторов добавляем device_ids
      if (values.role === 'operator') {
        data.device_ids = selectedDeviceIds
      } else {
        // Для администраторов device_ids не нужны
        data.device_ids = []
      }

      if (isEdit && userId) {
        await userService.update(userId, data as UpdateUserRequest)
        message.success('Пользователь обновлен')
      } else {
        await userService.create(data as CreateUserRequest)
        message.success('Пользователь создан')
      }

      onSuccess()
      form.resetFields()
      setSelectedDeviceIds([])
    } catch (error: any) {
      if (error.response?.data?.message) {
        message.error(error.response.data.message)
      } else {
        message.error(isEdit ? 'Ошибка обновления пользователя' : 'Ошибка создания пользователя')
      }
    } finally {
      setLoading(false)
    }
  }

  const handleCancel = () => {
    form.resetFields()
    setSelectedDeviceIds([])
    onCancel()
  }

  const handleRoleChange = (value: 'administrator' | 'operator') => {
    setRole(value)
    if (value === 'administrator') {
      setSelectedDeviceIds([])
    }
  }

  // Обработка Transfer для выбора устройств
  const handleTransferChange: TransferProps['onChange'] = (targetKeys) => {
    setSelectedDeviceIds(targetKeys as string[])
  }

  return (
    <Modal
      title={isEdit ? 'Редактировать пользователя' : 'Добавить пользователя'}
      open={open}
      onOk={handleSubmit}
      onCancel={handleCancel}
      confirmLoading={loading}
      width={700}
      okText={isEdit ? 'Сохранить' : 'Создать'}
      cancelText="Отмена"
    >
      <Spin spinning={loading}>
        <Form
          form={form}
          layout="vertical"
          initialValues={{
            role: 'operator',
            is_active: true,
          }}
        >
          <Form.Item
            label="Имя пользователя"
            name="username"
            rules={[
              { required: true, message: 'Введите имя пользователя' },
              { min: 3, message: 'Минимум 3 символа' },
            ]}
          >
            <Input placeholder="operator1" />
          </Form.Item>

          <Form.Item
            label="Пароль"
            name="password"
            rules={[
              {
                required: !isEdit,
                message: 'Введите пароль',
              },
              { min: 6, message: 'Минимум 6 символов' },
            ]}
            help={isEdit ? 'Оставьте пустым, чтобы не менять пароль' : undefined}
          >
            <Input.Password placeholder={isEdit ? 'Оставьте пустым для сохранения текущего' : 'Минимум 6 символов'} />
          </Form.Item>

          <Form.Item
            label="Email"
            name="email"
            rules={[{ type: 'email', message: 'Введите корректный email' }]}
          >
            <Input placeholder="user@example.com" />
          </Form.Item>

          <Form.Item
            label="Роль"
            name="role"
            rules={[{ required: true, message: 'Выберите роль' }]}
          >
            <Select onChange={handleRoleChange}>
              <Select.Option value="administrator">Администратор (доступ ко всем устройствам)</Select.Option>
              <Select.Option value="operator">Оператор (доступ к выбранным устройствам)</Select.Option>
            </Select>
          </Form.Item>

          {role === 'operator' && (
            <Form.Item label="Доступные устройства">
              <Spin spinning={devicesLoading}>
                {allDevices.length === 0 ? (
                  <div className="text-gray-500 p-4 text-center border border-dashed rounded">
                    Нет доступных устройств. Создайте устройства на странице "Устройства".
                  </div>
                ) : (
                  <Transfer
                    dataSource={allDevices.map(d => ({
                      key: d.id,
                      title: d.name,
                    }))}
                    targetKeys={selectedDeviceIds}
                    onChange={handleTransferChange}
                    render={item => item.title || ''}
                    listStyle={{
                      width: 300,
                      height: 300,
                    }}
                    titles={['Все устройства', 'Доступные оператору']}
                    locale={{
                      itemUnit: 'устройство',
                      itemsUnit: 'устройств',
                      searchPlaceholder: 'Поиск',
                      notFoundContent: 'Не найдено',
                    }}
                  />
                )}
              </Spin>
            </Form.Item>
          )}

          {role === 'administrator' && (
            <div className="bg-blue-50 border border-blue-200 rounded p-3 mb-4">
              <p className="text-sm text-blue-800">
                <strong>Администратор</strong> имеет доступ ко всем устройствам в системе. Выбор устройств не требуется.
              </p>
            </div>
          )}

          <Form.Item
            label="Активен"
            name="is_active"
            valuePropName="checked"
          >
            <Switch />
          </Form.Item>
        </Form>
      </Spin>
    </Modal>
  )
}

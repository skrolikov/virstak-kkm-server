import { Modal, Form, Input, Select, Switch, message, Steps, Button, Space } from 'antd'
import { useEffect, useState } from 'react'
import { deviceService, Device } from '../../services/deviceService'
import AtolDeviceForm from './forms/AtolDeviceForm'
import ShtrihMDeviceForm from './forms/ShtrihMDeviceForm'

const { Option } = Select
const { Step } = Steps

// Generate random device name (A-Z, 0-9, max 6 chars)
const generateDeviceName = (): string => {
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
  let result = ''
  for (let i = 0; i < 6; i++) {
    result += chars.charAt(Math.floor(Math.random() * chars.length))
  }
  return result
}

interface DeviceFormModalProps {
  visible: boolean
  device?: Device | null
  onClose: () => void
  onSuccess: () => void
}

export default function DeviceFormModal({
  visible,
  device,
  onClose,
  onSuccess,
}: DeviceFormModalProps) {
  const [form] = Form.useForm()
  const [currentStep, setCurrentStep] = useState(0)
  const deviceType = Form.useWatch('device_type', form)
  const protocol = Form.useWatch('protocol', form)

  useEffect(() => {
    if (visible && device) {
      // Edit mode - load device data, skip steps
      setCurrentStep(0)
      form.setFieldsValue({
        name: device.name,
        device_type: device.device_type,
        protocol: device.protocol,
        serial_number: device.serial_number,
        is_active: device.is_active,
        ...device.connection_params,
      })
    } else if (visible) {
      // Create mode - start from step 0
      setCurrentStep(0)
      form.setFieldsValue({
        name: generateDeviceName(),
        is_active: true,
        device_type: 'fiscal_register', // Default device type
        // Atol defaults
        model: 'Автоматически (АТОЛ)',
        connection_type: 'usb',
        usb_port: 'Автоматически',
        ofd_channel: 'Автоматически',
      })
    } else {
      // Modal closed - reset form and step
      setCurrentStep(0)
      form.resetFields()
    }
  }, [visible, device, form])

  const handleNext = () => {
    // Validate current step fields
    if (currentStep === 0) {
      form.validateFields(['device_type']).then(() => {
        setCurrentStep(1)
      }).catch(() => {
        message.error('Пожалуйста, выберите тип устройства')
      })
    } else if (currentStep === 1) {
      form.validateFields(['protocol']).then(() => {
        setCurrentStep(2)
      }).catch(() => {
        message.error('Пожалуйста, выберите протокол')
      })
    }
  }

  const handlePrev = () => {
    setCurrentStep(currentStep - 1)
  }

  const handleSubmit = async () => {
    try {
      const values = await form.validateFields()

      // Prepare connection params based on protocol
      let connection_params: any
      
      if (values.protocol === 'atol') {
        connection_params = {
          type: 'atol',
          use_remote_server: values.use_remote_server || false,
          remote_host: values.remote_host,
          remote_timeout_ms: values.remote_timeout_ms || 10000,
          model: values.model || 'Автоматически (АТОЛ)',
          connection_type: values.connection_type || 'usb',
          ip_address: values.ip_address,
          ip_port: values.ip_port,
          com_port: values.com_port,
          com_speed: values.com_speed,
          usb_port: values.usb_port,
          bluetooth_mac: values.bluetooth_mac,
          ofd_channel: values.ofd_channel || 'Автоматически',
          command_timeout_ms: values.command_timeout_ms || 15000,
          close_port_after_command: values.close_port_after_command || false,
          access_password: values.access_password || '',
          admin_password: values.admin_password || 30,
          print_qr_code: values.print_qr_code !== false,
          paper_width: values.paper_width || 'Определять автоматически',
          replace_sig_calc_object: values.replace_sig_calc_object || 'Не заменять',
          use_acquiring: values.use_acquiring || 'Без эквайринга',
          acquiring_device: values.acquiring_device || 'Любое устройство эквайринга',
          end_of_day_on_shift_close: values.end_of_day_on_shift_close || false,
          print_receipt_on_tape: values.print_receipt_on_tape || 'Из команды. Если там нет - Печатать.',
          cash_withdrawal_on_shift_close: values.cash_withdrawal_on_shift_close || 'Ничего не делать',
          set_datetime_on_shift_close: values.set_datetime_on_shift_close || false,
          reset_error_on_shift_open_close: values.reset_error_on_shift_open_close || false,
          fiscal_non_fiscal_receipt: values.fiscal_non_fiscal_receipt || 'Печать фискального чека',
          command_routing: values.command_routing,
          device_password: values.device_password,
          dont_read_qr_code: values.dont_read_qr_code || false,
        }
      } else if (values.protocol === 'shtrih_m') {
        connection_params = {
          type: 'shtrih_m',
          connection_type: values.connection_type || 'com',
          com_port: values.com_port,
          com_speed: values.com_speed,
          ip_address: values.ip_address,
          ip_port: values.ip_port,
          timeout_ms: values.timeout_ms || 10000,
          operator_password: values.operator_password || 1,
          admin_password: values.admin_password || 30,
        }
      } else {
        connection_params = {
          type: 'generic',
          connection_type: values.connection_type || 'com',
          address: values.address || 'COM1',
        }
      }

      const deviceData = {
        name: values.name,
        device_type: values.device_type,
        protocol: values.protocol,
        connection_params,
        serial_number: values.serial_number,
        is_active: values.is_active,
      }

      if (device) {
        await deviceService.updateDevice(device.id, deviceData)
        message.success('Устройство обновлено')
      } else {
        await deviceService.createDevice(deviceData)
        message.success('Устройство создано')
      }

      onSuccess()
      onClose()
    } catch (error: any) {
      console.error('Form validation failed:', error)
      message.error(error.response?.data?.error?.message || 'Ошибка сохранения устройства')
    }
  }

  const renderStepContent = () => {
    if (device) {
      // Edit mode - show all settings directly
      return (
        <>
          {/* Hidden fields - auto-generated or managed by system */}
          <Form.Item name="name" hidden rules={[{ required: true }]}>
            <Input />
          </Form.Item>

          <Form.Item name="device_type" hidden rules={[{ required: true }]}>
            <Input />
          </Form.Item>

          <Form.Item name="serial_number" hidden>
            <Input />
          </Form.Item>

          <Form.Item name="is_active" hidden>
            <Input />
          </Form.Item>

          <Form.Item name="protocol" hidden rules={[{ required: true }]}>
            <Input />
          </Form.Item>

          {/* Protocol-specific forms */}
          {protocol === 'atol' && <AtolDeviceForm form={form} device={device} />}
          {protocol === 'shtrih_m' && <ShtrihMDeviceForm form={form} />}
        </>
      )
    }

    // Create mode - show steps
    switch (currentStep) {
      case 0:
        return (
          <Form.Item
            name="device_type"
            label="Тип устройства"
            rules={[{ required: true, message: 'Выберите тип устройства' }]}
          >
            <Select 
              placeholder="Выберите тип устройства" 
              size="large"
              optionLabelProp="label"
            >
              <Option value="fiscal_register" label="Фискальный регистратор">
                <div style={{ padding: '8px 0' }}>
                  <div style={{ fontWeight: 'bold', fontSize: '16px' }}>Фискальный регистратор</div>
                  <div style={{ color: '#8c8c8c', fontSize: '12px' }}>ККТ для печати фискальных чеков</div>
                </div>
              </Option>
              <Option value="acquiring_terminal" label="Эквайринговый терминал" disabled>
                <div style={{ padding: '8px 0' }}>
                  <div style={{ fontWeight: 'bold', fontSize: '16px' }}>Эквайринговый терминал</div>
                  <div style={{ color: '#8c8c8c', fontSize: '12px' }}>Терминал для приема платежей (скоро)</div>
                </div>
              </Option>
              <Option value="customer_display" label="Дисплей покупателя" disabled>
                <div style={{ padding: '8px 0' }}>
                  <div style={{ fontWeight: 'bold', fontSize: '16px' }}>Дисплей покупателя</div>
                  <div style={{ color: '#8c8c8c', fontSize: '12px' }}>Дисплей для отображения информации (скоро)</div>
                </div>
              </Option>
            </Select>
          </Form.Item>
        )
      case 1:
        return (
          <Form.Item
            name="protocol"
            label="Протокол устройства"
            rules={[{ required: true, message: 'Выберите протокол' }]}
          >
            <Select 
              placeholder="Выберите протокол" 
              size="large"
              optionLabelProp="label"
            >
              <Option value="atol" label="Atol">
                <div style={{ padding: '8px 0' }}>
                  <div style={{ fontWeight: 'bold', fontSize: '16px' }}>Atol</div>
                  <div style={{ color: '#8c8c8c', fontSize: '12px' }}>Atol (Платформа 3/5): ККТ (ФФД 1.2)</div>
                </div>
              </Option>
              <Option value="shtrih_m" label="Штрих-М">
                <div style={{ padding: '8px 0' }}>
                  <div style={{ fontWeight: 'bold', fontSize: '16px' }}>Штрих-М</div>
                  <div style={{ color: '#8c8c8c', fontSize: '12px' }}>Штрих-М: ККТ (ФФД 1.2)</div>
                </div>
              </Option>
            </Select>
          </Form.Item>
        )
      case 2:
        return (
          <>
            {/* Hidden fields - auto-generated or managed by system */}
            <Form.Item name="name" hidden rules={[{ required: true }]}>
              <Input />
            </Form.Item>

            <Form.Item name="device_type" hidden rules={[{ required: true }]}>
              <Input />
            </Form.Item>

            <Form.Item name="serial_number" hidden>
              <Input />
            </Form.Item>

            <Form.Item name="is_active" hidden>
              <Input />
            </Form.Item>

            <Form.Item name="protocol" hidden rules={[{ required: true }]}>
              <Input />
            </Form.Item>

            {/* Protocol-specific forms */}
            {protocol === 'atol' && <AtolDeviceForm form={form} />}
            {protocol === 'shtrih_m' && <ShtrihMDeviceForm form={form} />}
          </>
        )
      default:
        return null
    }
  }

  return (
    <Modal
      title={device ? 'Редактирование устройства' : 'Добавление устройства'}
      open={visible}
      onCancel={onClose}
      width={800}
      footer={null}
    >
      {!device && (
        <Steps current={currentStep} style={{ marginBottom: 24 }}>
          <Step title="Тип устройства" description="Выберите тип" />
          <Step title="Протокол" description="Выберите протокол" />
          <Step title="Настройки" description="Настройте параметры" />
        </Steps>
      )}

      <Form form={form} layout="vertical">
        {renderStepContent()}
      </Form>

      <div style={{ marginTop: 24, textAlign: 'right' }}>
        <Space>
          {!device && currentStep > 0 && (
            <Button onClick={handlePrev}>
              Назад
            </Button>
          )}
          <Button onClick={onClose}>
            Отмена
          </Button>
          {!device && currentStep < 2 && (
            <Button type="primary" onClick={handleNext}>
              Далее
            </Button>
          )}
          {(device || currentStep === 2) && (
            <Button type="primary" onClick={handleSubmit}>
              Сохранить
            </Button>
          )}
        </Space>
      </div>
    </Modal>
  )
}

import { Form, Input, InputNumber, Select, Switch, Divider, FormInstance, Button, message, Tabs } from 'antd'
import type { TabsProps } from 'antd'
import { CheckCircleOutlined, ApiOutlined, SettingOutlined, CreditCardOutlined, ToolOutlined, MoreOutlined } from '@ant-design/icons'
import { useState } from 'react'
import api from '../../../services/api'
import { Device } from '../../../services/deviceService'

const { Option } = Select

interface AtolDeviceFormProps {
  form: FormInstance
  device?: Device | null
}

export default function AtolDeviceForm({ form, device }: AtolDeviceFormProps) {
  const connectionType = Form.useWatch('connection_type', form)
  const useRemoteServer = Form.useWatch('use_remote_server', form)
  const [testing, setTesting] = useState(false)

  const handleTestConnection = async () => {
    try {
      setTesting(true)
      
      // Get current form values
      const values = form.getFieldsValue()

      // Prepare connection params
      const connection_params = {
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

      const response = await api.post('/devices/test-params', {
        protocol: 'atol',
        connection_params,
        device_id: device?.id, // Pass device_id if editing existing device
      })

      if (response.data.success) {
        message.success(response.data.message)
        
        // Auto-fill serial number if received
        if (response.data.serial_number) {
          form.setFieldValue('serial_number', response.data.serial_number)
        }
      } else {
        message.error(response.data.message)
      }
    } catch (error: any) {
      message.error(error.response?.data?.error?.message || 'Ошибка проверки подключения')
    } finally {
      setTesting(false)
    }
  }

  const tabItems: TabsProps['items'] = [
    {
      key: '1',
      label: (
        <span>
          <ApiOutlined /> Подключение
        </span>
      ),
      children: (
        <>
          <Form.Item>
            <Button 
              type="primary" 
              icon={<CheckCircleOutlined />} 
              onClick={handleTestConnection}
              loading={testing}
              block
            >
              Проверить подключение
            </Button>
          </Form.Item>

          {/* Remote Server */}
          <Form.Item name="use_remote_server" label="Через удаленный сервер" valuePropName="checked">
            <Switch />
          </Form.Item>

          {useRemoteServer && (
            <>
              <Form.Item name="remote_host" label="IP адрес/имя хоста">
                <Input placeholder="192.168.1.100" />
              </Form.Item>
              <Form.Item name="remote_timeout_ms" label="Таймаут (мс)">
                <InputNumber min={1000} max={60000} placeholder="10000" className="w-full" />
              </Form.Item>
            </>
          )}

          {/* Connection Settings */}
          <Form.Item name="model" label="Модель">
            <Select placeholder="Выберите модель">
              <Option value="Автоматически (АТОЛ)">Автоматически (АТОЛ)</Option>
              <Option value="Атол 11Ф">Атол 11Ф</Option>
              <Option value="Атол 25Ф">Атол 25Ф</Option>
              <Option value="Атол 30Ф">Атол 30Ф</Option>
            </Select>
          </Form.Item>

          <Form.Item name="connection_type" label="Тип соединения">
            <Select placeholder="Выберите тип">
              <Option value="usb">USB порт</Option>
              <Option value="com">COM порт</Option>
              <Option value="network">Network</Option>
              <Option value="bluetooth">Bluetooth</Option>
            </Select>
          </Form.Item>

          {connectionType === 'network' && (
            <>
              <Form.Item name="ip_address" label="IP адрес/имя хоста">
                <Input placeholder="192.168.1.100" />
              </Form.Item>
              <Form.Item name="ip_port" label="Порт">
                <InputNumber min={1} max={65535} placeholder="5555" className="w-full" />
              </Form.Item>
            </>
          )}

          {connectionType === 'com' && (
            <>
              <Form.Item name="com_port" label="COM порт">
                <Input placeholder="COM1" />
              </Form.Item>
              <Form.Item name="com_speed" label="Скорость">
                <Select placeholder="Выберите скорость">
                  <Option value={9600}>9600</Option>
                  <Option value={19200}>19200</Option>
                  <Option value={38400}>38400</Option>
                  <Option value={57600}>57600</Option>
                  <Option value={115200}>115200</Option>
                </Select>
              </Form.Item>
            </>
          )}

          {connectionType === 'usb' && (
            <Form.Item name="usb_port" label="USB порт">
              <Select placeholder="Выберите порт">
                <Option value="Автоматически">Автоматически</Option>
              </Select>
            </Form.Item>
          )}

          {connectionType === 'bluetooth' && (
            <Form.Item name="bluetooth_mac" label="Bluetooth MAC-адрес">
              <Input placeholder="00:11:22:33:44:55" />
            </Form.Item>
          )}

          <Form.Item name="ofd_channel" label="Канал доступа к ОФД">
            <Select placeholder="Выберите канал">
              <Option value="Автоматически">Автоматически</Option>
            </Select>
          </Form.Item>

          <Form.Item name="command_timeout_ms" label="Таймаут выполнения команды (мс)">
            <InputNumber min={1000} max={60000} placeholder="15000" className="w-full" />
          </Form.Item>

          <Form.Item
            name="close_port_after_command"
            label="Закрывать порт после команды"
            valuePropName="checked"
          >
            <Switch />
          </Form.Item>
        </>
      ),
    },
    {
      key: '2',
      label: (
        <span>
          <SettingOutlined /> Общие
        </span>
      ),
      children: (
        <>
          <Form.Item name="access_password" label="Пароль доступа">
            <Input.Password />
          </Form.Item>

          <Form.Item name="admin_password" label="Пароль администратора">
            <InputNumber min={0} max={999999} placeholder="30" className="w-full" />
          </Form.Item>

          <Form.Item name="print_qr_code" label="Печатать QR код" valuePropName="checked">
            <Switch defaultChecked />
          </Form.Item>

          <Form.Item name="paper_width" label="Ширина ленты в знаках">
            <Select placeholder="Выберите ширину">
              <Option value="Определять автоматически">Определять автоматически</Option>
              <Option value="32">32</Option>
              <Option value="40">40</Option>
              <Option value="48">48</Option>
            </Select>
          </Form.Item>

          <Form.Item name="replace_sig_calc_object" label="Замена Sig.Calc.Object 1/2 на 33/31">
            <Select placeholder="Выберите вариант">
              <Option value="Не заменять">Не заменять</Option>
              <Option value="Заменять">Заменять</Option>
            </Select>
          </Form.Item>
        </>
      ),
    },
    {
      key: '3',
      label: (
        <span>
          <CreditCardOutlined /> Эквайринг
        </span>
      ),
      children: (
        <>
          <Form.Item name="use_acquiring" label="Использовать эквайринг">
            <Select placeholder="Выберите вариант">
              <Option value="Без эквайринга">Без эквайринга</Option>
              <Option value="С эквайрингом">С эквайрингом</Option>
            </Select>
          </Form.Item>

          <Form.Item name="acquiring_device" label="Устройство для эквайринга">
            <Select placeholder="Выберите устройство">
              <Option value="Любое устройство эквайринга">Любое устройство эквайринга</Option>
            </Select>
          </Form.Item>

          <Form.Item
            name="end_of_day_on_shift_close"
            label="'Итоги дня' при закрытии смены"
            valuePropName="checked"
          >
            <Switch />
          </Form.Item>
        </>
      ),
    },
    {
      key: '4',
      label: (
        <span>
          <ToolOutlined /> Дополнительно
        </span>
      ),
      children: (
        <>
          <Form.Item name="print_receipt_on_tape" label="Печать чека и отчета на ленте">
            <Select placeholder="Выберите вариант">
              <Option value="Из команды. Если там нет - Печатать.">
                Из команды. Если там нет - Печатать.
              </Option>
              <Option value="Печатать всегда">Печатать всегда</Option>
              <Option value="Не печатать">Не печатать</Option>
            </Select>
          </Form.Item>

          <Form.Item name="cash_withdrawal_on_shift_close" label="Инкассация при закрытии смены">
            <Select placeholder="Выберите вариант">
              <Option value="Ничего не делать">Ничего не делать</Option>
              <Option value="Выполнять инкассацию">Выполнять инкассацию</Option>
            </Select>
          </Form.Item>

          <Form.Item
            name="set_datetime_on_shift_close"
            label="Установка даты и времени при закрытии смены"
            valuePropName="checked"
          >
            <Switch />
          </Form.Item>

          <Form.Item
            name="reset_error_on_shift_open_close"
            label="Сброс ошибки при открытии/закрытии смены"
            valuePropName="checked"
          >
            <Switch />
          </Form.Item>

          <Form.Item name="fiscal_non_fiscal_receipt" label="Фискальный/Не-фискальный чек">
            <Select placeholder="Выберите вариант">
              <Option value="Печать фискального чека">Печать фискального чека</Option>
              <Option value="Печать нефискального чека">Печать нефискального чека</Option>
            </Select>
          </Form.Item>
        </>
      ),
    },
    {
      key: '5',
      label: (
        <span>
          <MoreOutlined /> Прочие
        </span>
      ),
      children: (
        <>
          <Form.Item name="command_routing" label="Маршрутизация команд">
            <Input placeholder="http=s://<Login>:<Password>@<Url>:<Port>/<NumDevice>" />
          </Form.Item>

          <Form.Item name="device_password" label="Пароль на устройство">
            <Input.Password />
          </Form.Item>

          <Form.Item name="dont_read_qr_code" label="Не читать QR код чеков" valuePropName="checked">
            <Switch />
          </Form.Item>
        </>
      ),
    },
  ]

  return (
    <>
      <Tabs defaultActiveKey="1" type="card" items={tabItems} />
    </>
  )
}

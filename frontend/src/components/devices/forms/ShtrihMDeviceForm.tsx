import { Form, Input, InputNumber, Select, Divider, FormInstance } from 'antd'

const { Option } = Select

interface ShtrihMDeviceFormProps {
  form: FormInstance
}

export default function ShtrihMDeviceForm({ form }: ShtrihMDeviceFormProps) {
  const connectionType = Form.useWatch('connection_type', form)

  return (
    <>
      <Divider>Параметры подключения Штрих-М</Divider>

      <Form.Item name="connection_type" label="Тип подключения">
        <Select placeholder="Выберите тип">
          <Option value="com">COM порт</Option>
          <Option value="usb">USB</Option>
          <Option value="network">Network</Option>
        </Select>
      </Form.Item>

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

      {connectionType === 'network' && (
        <>
          <Form.Item name="ip_address" label="IP адрес">
            <Input placeholder="192.168.1.100" />
          </Form.Item>
          <Form.Item name="ip_port" label="Порт">
            <InputNumber min={1} max={65535} placeholder="7778" className="w-full" />
          </Form.Item>
        </>
      )}

      <Form.Item name="timeout_ms" label="Таймаут (мс)">
        <InputNumber min={1000} max={60000} placeholder="10000" className="w-full" />
      </Form.Item>

      <Divider>Пароли</Divider>

      <Form.Item name="operator_password" label="Пароль оператора">
        <InputNumber min={0} max={999999} placeholder="1" className="w-full" />
      </Form.Item>

      <Form.Item name="admin_password" label="Пароль администратора">
        <InputNumber min={0} max={999999} placeholder="30" className="w-full" />
      </Form.Item>
    </>
  )
}

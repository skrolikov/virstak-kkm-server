import api from './api'

export interface Device {
  id: string
  name: string
  device_type: string
  protocol: string
  connection_params: any
  serial_number?: string
  is_active: boolean
  created_at: string
  updated_at: string
}

const deviceService = {
  async list(): Promise<Device[]> {
    const response = await api.get<Device[]>('/devices')
    return response.data
  },

  async listDevices(): Promise<Device[]> {
    // Alias для обратной совместимости
    return this.list()
  },

  async getById(id: string): Promise<Device> {
    const response = await api.get<Device>(`/devices/${id}`)
    return response.data
  },

  async getDevice(id: string): Promise<Device> {
    // Alias для обратной совместимости
    return this.getById(id)
  },

  async create(device: Partial<Device>): Promise<Device> {
    const response = await api.post<Device>('/devices', device)
    return response.data
  },

  async createDevice(device: Partial<Device>): Promise<Device> {
    // Alias для обратной совместимости
    return this.create(device)
  },

  async update(id: string, device: Partial<Device>): Promise<Device> {
    const response = await api.put<Device>(`/devices/${id}`, device)
    return response.data
  },

  async updateDevice(id: string, device: Partial<Device>): Promise<Device> {
    // Alias для обратной совместимости
    return this.update(id, device)
  },

  async delete(id: string): Promise<void> {
    await api.delete(`/devices/${id}`)
  },

  async deleteDevice(id: string): Promise<void> {
    // Alias для обратной совместимости
    return this.delete(id)
  },

  async getDeviceStatus(id: string) {
    const response = await api.get(`/devices/${id}/status`)
    return response.data
  },

  async testConnection(id: string) {
    const response = await api.post(`/devices/${id}/test`)
    return response.data
  },
}

export default deviceService
export { deviceService }

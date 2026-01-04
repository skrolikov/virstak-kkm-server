import api from './api'

export interface SubmitCommandRequest {
  device_id: string
  command: string
  params: any
}

export const commandService = {
  async submitCommand(request: SubmitCommandRequest) {
    const response = await api.post('/commands', request)
    return response.data
  },

  async getCommand(id: string) {
    const response = await api.get(`/commands/${id}`)
    return response.data
  },
}

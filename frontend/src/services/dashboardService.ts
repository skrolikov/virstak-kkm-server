import api from './api'

export interface DashboardStats {
  total_devices: number
  active_devices: number
  inactive_devices: number
  online_devices: number
  offline_devices: number
}

export const dashboardService = {
  async getStats(): Promise<DashboardStats> {
    const response = await api.get<DashboardStats>('/dashboard/stats')
    return response.data
  },
}

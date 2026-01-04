import api from './api'

export interface User {
  id: string
  username: string
  email?: string
  role: 'administrator' | 'operator'
  is_active: boolean
  device_ids: string[]
  last_login?: string
  created_at: string
}

export interface CreateUserRequest {
  username: string
  password: string
  email?: string
  role: 'administrator' | 'operator'
  device_ids?: string[]
}

export interface UpdateUserRequest {
  username?: string
  password?: string
  email?: string
  role?: 'administrator' | 'operator'
  is_active?: boolean
  device_ids?: string[]
}

const userService = {
  // Получить список пользователей
  async list(): Promise<User[]> {
    const response = await api.get('/users')
    return response.data
  },

  // Получить пользователя по ID
  async getById(id: string): Promise<User> {
    const response = await api.get(`/users/${id}`)
    return response.data
  },

  // Создать пользователя
  async create(data: CreateUserRequest): Promise<User> {
    const response = await api.post('/users', data)
    return response.data
  },

  // Обновить пользователя
  async update(id: string, data: UpdateUserRequest): Promise<User> {
    const response = await api.put(`/users/${id}`, data)
    return response.data
  },

  // Удалить пользователя
  async delete(id: string): Promise<void> {
    await api.delete(`/users/${id}`)
  },
}

export default userService

import api from './api'

interface LoginRequest {
  username: string
  password: string
}

interface LoginResponse {
  token: string
  refreshToken: string
  user: {
    id: string
    username: string
    email?: string
    role: 'administrator' | 'operator'
  }
}

interface RefreshTokenResponse {
  token: string
}

export const authService = {
  async login(credentials: LoginRequest): Promise<LoginResponse> {
    const response = await api.post<LoginResponse>('/auth/login', credentials)
    return response.data
  },

  async refreshToken(refreshToken: string): Promise<RefreshTokenResponse> {
    const response = await api.post<RefreshTokenResponse>('/auth/refresh', {
      refreshToken
    })
    return response.data
  },

  async getCurrentUser() {
    const response = await api.get('/auth/current')
    return response.data
  },
}

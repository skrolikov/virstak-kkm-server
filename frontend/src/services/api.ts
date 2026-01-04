import axios from 'axios'
import { useAuthStore } from '../stores/authStore'
import { authService } from './authService'

const api = axios.create({
  baseURL: '/api',
  headers: {
    'Content-Type': 'application/json',
  },
})

// Add auth token to requests
api.interceptors.request.use((config) => {
  const token = useAuthStore.getState().token
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
  }
  return config
})

// Handle 401 responses with token refresh
api.interceptors.response.use(
  (response) => response,
  async (error) => {
    const originalRequest = error.config

    if (error.response?.status === 401 && !originalRequest._retry) {
      originalRequest._retry = true

      const { refreshToken } = useAuthStore.getState()

      if (refreshToken) {
        try {
          const response = await authService.refreshToken(refreshToken)
          const { updateToken } = useAuthStore.getState()

          // Update the token in store
          updateToken(response.token)

          // Retry the original request with new token
          originalRequest.headers.Authorization = `Bearer ${response.token}`
          return api(originalRequest)
        } catch (refreshError) {
          // Refresh token failed, logout user
          useAuthStore.getState().logout()
        }
      } else {
        // No refresh token available, logout
        useAuthStore.getState().logout()
      }
    }

    return Promise.reject(error)
  }
)

export default api

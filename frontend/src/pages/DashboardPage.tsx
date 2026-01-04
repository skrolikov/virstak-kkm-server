import { Card, Row, Col, Statistic, Spin } from 'antd'
import { DesktopOutlined, CheckCircleOutlined, CloseCircleOutlined, WifiOutlined, DisconnectOutlined } from '@ant-design/icons'
import { useEffect, useState } from 'react'
import { dashboardService, DashboardStats } from '../services/dashboardService'

export default function DashboardPage() {
  const [stats, setStats] = useState<DashboardStats | null>(null)
  const [loading, setLoading] = useState(true)

  const loadStats = async () => {
    try {
      const data = await dashboardService.getStats()
      setStats(data)
    } catch (error) {
      console.error('Failed to load dashboard stats:', error)
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    // Load stats immediately
    loadStats()

    // Auto-refresh every 30 seconds (sync with health check)
    const interval = setInterval(loadStats, 30000)

    return () => clearInterval(interval)
  }, [])

  if (loading && !stats) {
    return (
      <div className="flex justify-center items-center h-64">
        <Spin size="large" />
      </div>
    )
  }

  return (
    <div>
      <h1 className="mb-6 text-2xl font-bold">Панель управления</h1>
      
      <Row gutter={16}>
        <Col xs={24} sm={12} lg={8}>
          <Card>
            <Statistic
              title="Всего устройств"
              value={stats?.total_devices ?? 0}
              prefix={<DesktopOutlined />}
            />
          </Card>
        </Col>
        <Col xs={24} sm={12} lg={8}>
        <Card>
            <Statistic
              title="Онлайн"
              value={stats?.online_devices ?? 0}
              prefix={<WifiOutlined />}
              valueStyle={{ color: '#52c41a' }}
              suffix={`/ ${stats?.active_devices ?? 0}`}
            />
          </Card>
        </Col>
        <Col xs={24} sm={12} lg={8}>
        <Card>
            <Statistic
              title="Оффлайн"
              value={stats?.offline_devices ?? 0}
              prefix={<DisconnectOutlined />}
              valueStyle={{ color: '#ff4d4f' }}
              suffix={`/ ${stats?.active_devices ?? 0}`}
            />
          </Card>
        </Col>
      </Row>

      <Card className="mt-6" title="Добро пожаловать в Open KKM Server">
        <p>Система управления кассовым оборудованием</p>
        <ul className="mt-4">
          <li>✅ Поддержка фискальных регистраторов Atol и Штрих-М</li>
          <li>✅ RESTful API для интеграции</li>
          <li>✅ Очереди команд для каждого устройства</li>
          <li>✅ История всех операций</li>
        </ul>
      </Card>
    </div>
  )
}

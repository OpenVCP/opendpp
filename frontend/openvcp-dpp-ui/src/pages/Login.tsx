import { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import {
  Card,
  Input,
  Button,
  Checkbox,
  Alert,
  Space,
} from 'antd'
import { LockOutlined, UserOutlined } from '@ant-design/icons'

export function Login() {
  const navigate = useNavigate()
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [remember, setRemember] = useState(false)

  const handleLogin = (e: React.FormEvent) => {
    e.preventDefault()
    setLoading(true)
    setError(null)
    // Placeholder: autenticação real implementada na Fase 3
    setTimeout(() => {
      sessionStorage.setItem('opendpp-token', 'dev-token')
      setLoading(false)
      navigate('/')
    }, 800)
  }

  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        minHeight: '100vh',
        background: 'var(--ovcp-bg)',
        padding: 24,
      }}
    >
      <Card
        style={{
          width: 380,
          background: 'var(--ovcp-card)',
          border: '1px solid var(--ovcp-border)',
          borderRadius: 'var(--ovcp-radius-md)',
        }}
      >
        <div
          style={{
            padding: '32px 24px 24px',
            textAlign: 'center',
          }}
        >
          <img
            src="/assets/branding/logo-opendpp.svg"
            alt="OpenDPP"
            style={{ height: 36, width: 'auto', marginBottom: 24 }}
          />
          <h1
            style={{
              margin: 0,
              fontSize: 20,
              fontWeight: 700,
              color: 'var(--ovcp-text)',
              letterSpacing: '0.3px',
            }}
          >
            OpenDPP
          </h1>
          <p
            style={{
              marginTop: 8,
              fontSize: 13,
              color: 'var(--ovcp-text-secondary)',
            }}
          >
            Open Data Protection Platform
          </p>
        </div>

        <div style={{ padding: '0 24px 24px' }}>
          {error && (
            <Alert
              message="Login failed"
              description={error}
              type="error"
              showIcon
              style={{ marginBottom: 16 }}
            />
          )}
          <form onSubmit={handleLogin}>
            <Input
              prefix={<UserOutlined />}
              placeholder="Username"
              style={{ marginBottom: 12 }}
              allowClear
            />
            <Input.Password
              prefix={<LockOutlined />}
              placeholder="Password"
              allowClear
            />
            <div style={{ marginTop: 16, display: 'flex', alignItems: 'center', gap: 8 }}>
              <Checkbox checked={remember} onChange={(e) => setRemember(e.target.checked)}>
                Remember me
              </Checkbox>
            </div>
            <Button
              type="primary"
              htmlType="submit"
              block
              loading={loading}
              style={{ marginTop: 20 }}
            >
              Sign in
            </Button>
          </form>
        </div>
        <div style={{ padding: '16px 24px', borderTop: '1px solid var(--ovcp-border)', fontSize: 12, color: 'var(--ovcp-text-secondary)', textAlign: 'center' }}>
          OpenDPP v0.1.0-dev &nbsp;|&nbsp; <span style={{ cursor: 'pointer', color: 'var(--ovcp-primary)' }} onClick={() => navigate('/admin/diagnostics')}>Diagnostics</span>
        </div>
      </Card>
      <div
        style={{
          marginLeft: 24,
          fontSize: 13,
          color: 'var(--ovcp-text-secondary)',
          lineHeight: 1.6,
        }}
      >
        <p style={{ marginBottom: 12 }}><strong>OpenDPP</strong> — Open Data Protection Platform</p>
        <p>Backup & Recovery • Disaster Recovery • Cyber Recovery</p>
      </div>
    </div>
  )
}

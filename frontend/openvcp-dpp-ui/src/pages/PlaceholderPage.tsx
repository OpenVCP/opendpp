import { Card, Alert, Space, Button } from 'antd'
import { InfoCircleOutlined } from '@ant-design/icons'

interface PlaceholderPageProps {
  title: string
  subtitle?: string
}

export function PlaceholderPage({ title, subtitle }: PlaceholderPageProps) {
  return (
    <div style={{ padding: 40, background: 'var(--ovcp-bg)', minHeight: 'calc(100vh - 136px)' }}>
      <Card
        title={title}
        extra={
          <Space>
            <span style={{ fontSize: 13, color: 'var(--ovcp-text-secondary)' }}>
              {subtitle ?? ''}
            </span>
          </Space>
        }
        bordered
      >
        <Alert
          message="Funcionalidade não implementada"
          description={
            <>
              Esta tela está identificada explicitamente como indisponível na
              versão atual do OpenDPP. Será entregue nas próximas fases do
              roadmap (seção 33 do docs/update.md).
            </>
          }
          type="info"
          showIcon
        />
        <div style={{ marginTop: 20, display: 'flex', alignItems: 'center', gap: 10 }}>
          <InfoCircleOutlined style={{ color: 'var(--ovcp-text-secondary)', fontSize: 14 }} />
          <span style={{ color: 'var(--ovcp-text-secondary)', fontSize: 13 }}>
            Conforme a diretriz de branding OpenVCP, não há comportamento fictício
            simulando uma implementação completa.
          </span>
        </div>
      </Card>
      <Button
        type="text"
        onClick={() => {
          window.location.href = '/'
        }}
        style={{ marginTop: 24 }}
      >
        ← Back to Dashboard
      </Button>
    </div>
  )
}

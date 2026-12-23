import { useEffect, useState } from 'react'
import {
  Card,
  Row,
  Col,
  Statistic,
  Table,
  Badge,
  Alert,
  Skeleton,
} from 'antd'
import { useNavigate } from 'react-router-dom'

const { Meta } = Statistic

const statCards = [
  { title: 'Protected VMs', value: '-', prefix: '', status: 'info' },
  { title: 'Protected Containers', value: '-', prefix: '', status: 'info' },
  { title: 'Protected Clusters', value: '-', prefix: '', status: 'info' },
  { title: 'Backup Success Rate', value: '-', prefix: '', status: 'info' },
  { title: 'Failed Backups', value: '-', prefix: '', status: 'warning' },
  { title: 'Running Jobs', value: '-', prefix: '', status: 'info' },
  { title: 'Recovery Points', value: '-', prefix: '', status: 'success' },
  { title: 'Verified Recovery Points', value: '-', prefix: '', status: 'success' },
]

const recentJobsColumns = [
  {
    title: 'Job',
    dataIndex: 'name',
    key: 'name',
    width: '25%',
  },
  {
    title: 'Type',
    dataIndex: 'type',
    key: 'type',
    width: '15%',
  },
  {
    title: 'Status',
    dataIndex: 'status',
    key: 'status',
    width: '15%',
    render: (text: string) => {
      const colorMap: Record<string, string> = {
        running: 'var(--ovcp-warning)',
        success: 'var(--ovcp-success)',
        failed: 'var(--ovcp-error)',
        pending: 'var(--ovcp-text-secondary)',
      }
      return (
        <Badge
          status={text}
          text={text.charAt(0).toUpperCase() + text.slice(1)}
        />
      )
    },
  },
  {
    title: 'Started',
    dataIndex: 'startedAt',
    key: 'startedAt',
    width: '20%',
  },
  {
    title: 'Duration',
    dataIndex: 'duration',
    key: 'duration',
    width: '15%',
  },
  {
    title: 'Size',
    dataIndex: 'size',
    key: 'size',
    width: '10%',
  },
]

export function Dashboard() {
  const navigate = useNavigate()
  const [loading, setLoading] = useState(true)
  const [stats, setStats] = useState<Record<string, string>>({})
  const [recentJobs, setRecentJobs] = useState<Array<any>>([])
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    const loadDashboard = async () => {
      try {
        // Tenta buscar dados reais da API
        const [overviewRes, jobsRes] = await Promise.all([
          fetch('/api/v1/overview', { signal: AbortSignal.timeout(3000) }),
          fetch('/api/v1/jobs?limit=10', { signal: AbortSignal.timeout(3000) }),
        ])

        if (overviewRes.ok) {
          const overview = await overviewRes.json()
          setStats({
            'Protected VMs': String(overview.protectedVms ?? '-'),
            'Protected Containers': String(overview.protectedContainers ?? '-'),
            'Protected Clusters': String(overview.protectedClusters ?? '-'),
            'Backup Success Rate': String(overview.backupSuccessRate ?? '-'),
            'Failed Backups': String(overview.failedBackups ?? '-'),
            'Running Jobs': String(overview.runningJobs ?? '-'),
            'Recovery Points': String(overview.recoveryPoints ?? '-'),
            'Verified Recovery Points': String(
              overview.verifiedRecoveryPoints ?? '-'
            ),
          })
        }

        if (jobsRes.ok) {
          const jobs = await jobsRes.json()
          setRecentJobs(jobs.data ?? jobs ?? [])
        }
      } catch (err) {
        setError(
          'Não foi possível conectar à API. Os dados abaixo são indicativos.'
        )
      } finally {
        setLoading(false)
      }
    }

    loadDashboard()
  }, [])

  if (loading) {
    return (
      <div className="ovdp-page">
        <Skeleton active title={{ paragraph: { rows: 2 } }} />
        <Skeleton active paragraph={{ rows: 4 }} />
        <Skeleton active title={{ paragraph: { rows: 1 } }} />
        <Skeleton active paragraph={{ rows: 6 }} />
      </div>
    )
  }

  return (
    <div className="ovdp-page">
      {error && (
        <Alert message="API indisponível" description={error} type="warning" showIcon style={{ marginBottom: 20 }} />
      )}

      <Row gutter={16}>
        {statCards.map((card) => (
          <Col key={card.title} xxl={3} xs={24}>
            <Card
              bodyStyle={titleStyle}
              size="small"
            >
              <Meta
                title={card.title}
                value={
                  <span style={{ fontWeight: 600, fontSize: 24, color: 'var(--ovcp-text)' }}>
                    {stats[card.title] ?? card.value}
                  </span>
                }
                style={{
                  color:
                    card.status === 'success'
                      ? 'var(--ovcp-success)'
                      : card.status === 'warning'
                      ? 'var(--ovcp-warning)'
                      : card.status === 'error'
                      ? 'var(--ovcp-error)'
                      : 'var(--ovcp-text-secondary)',
                }}
              />
            </Card>
          </Col>
        ))}
      </Row>

      <Row gutter={16} style={{ marginTop: 20 }}>
        <Col xxl={12} xs={24}>
          <Card
            title="Recent Jobs"
            extra={
              <span
                onClick={() => navigate('/protection/backup-jobs')}
                style={{ cursor: 'pointer', color: 'var(--ovcp-primary)' }}
              >
                View all →
              </span>
            }
          >
            {recentJobs.length === 0 ? (
              <div style={{ padding: 40, textAlign: 'center', color: 'var(--ovcp-text-secondary)' }}>
                No recent jobs available.
              </div>
            ) : (
              <Table
                dataSource={recentJobs.slice(0, 8)}
                columns={recentJobsColumns}
                rowKey="id"
                size="middle"
                scroll={{ x: 600 }}
                locale={{
                  emptyText: 'No data',
                }}
              />
            )}
          </Card>
        </Col>

        <Col xxl={12} xs={24}>
          <Card title="System Health" size="small">
            <div style={{ display: 'flex', gap: 20, flexWrap: 'wrap' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 120 }}>
                <span
                  style={{
                    width: 10,
                    height: 10,
                    borderRadius: '50%',
                    background: stats['Running Jobs'] && parseInt(stats['Running Jobs'], 10) > 0 ? 'var(--ovcp-warning)' : 'var(--ovcp-success)',
                    display: 'inline-block',
                  }}
                />
                <span style={{ color: 'var(--ovcp-text-secondary)' }}>Engine</span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 120 }}>
                <span
                  style={{
                    width: 10,
                    height: 10,
                    borderRadius: '50%',
                    background: 'var(--ovcp-success)',
                    display: 'inline-block',
                  }}
                />
                <span style={{ color: 'var(--ovcp-text-secondary)' }}>Repository</span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 120 }}>
                <span
                  style={{
                    width: 10,
                    height: 10,
                    borderRadius: '50%',
                    background: 'var(--ovcp-success)',
                    display: 'inline-block',
                  }}
                />
                <span style={{ color: 'var(--ovcp-text-secondary)' }}>Control Plane</span>
              </div>
            </div>
          </Card>
        </Col>
      </Row>
    </div>
  )
}

const titleStyle: React.CSSProperties = {
  minHeight: 64,
  padding: '16px 16px 8px',
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
}

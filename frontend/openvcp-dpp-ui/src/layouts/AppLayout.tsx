import { useEffect, useMemo, useState } from 'react'
import { Outlet, useNavigate, useLocation } from 'react-router-dom'
import {
  Layout,
  Menu,
  Avatar,
  Dropdown,
  Space,
  Tooltip,
  Badge,
} from 'antd'
import {
  UserOutlined,
  LogoutOutlined,
  SettingOutlined,
  DashboardOutlined,
  DatabaseOutlined,
  CloudServerOutlined,
  AppstoreOutlined,
  LeftOutlined,
  RightOutlined,
  HddOutlined,
  GlobalOutlined,
  TeamOutlined,
  SafetyOutlined,
  InfoCircleOutlined,
  ApiOutlined,
  MonitorOutlined,
  BarChartOutlined,
  FileTextOutlined,
  WarningOutlined,
  HeartOutlined,
  ClusterOutlined,
  PictureOutlined,
  FileSyncOutlined,
  FolderOutlined,
  LockOutlined,
  EnvironmentOutlined,
  AuditOutlined,
  KeyOutlined,
  BranchesOutlined,
  DollarCircleOutlined,
  SafetyOutlined,
  RadarChartOutlined,
  FileZipOutlined,
  CrownOutlined,
  NotificationOutlined,
  RocketOutlined,
  CodeOutlined,
  BulbOutlined,
} from '@ant-design/icons'

const { Header, Sider, Content, Footer } = Layout

const menuItems = [
  { key: '/dashboard', icon: <DashboardOutlined />, label: 'Dashboard' },
  {
    key: 'infrastructure',
    icon: <DatabaseOutlined />,
    label: 'Infrastructure',
    children: [
      { key: '/infrastructure/clusters', label: 'OpenVCP Clusters', icon: <ClusterOutlined /> },
      { key: '/infrastructure/hosts', label: 'Hosts', icon: <CloudServerOutlined /> },
      { key: '/infrastructure/virtual-machines', label: 'Virtual Machines', icon: <PictureOutlined /> },
      { key: '/infrastructure/containers', label: 'Containers', icon: <AppstoreOutlined /> },
      { key: '/infrastructure/storage', label: 'Storage', icon: <HddOutlined /> },
      { key: '/infrastructure/recovery-sites', label: 'Recovery Sites', icon: <GlobalOutlined /> },
    ],
  },
  {
    key: 'data-protection',
    icon: <ShieldOutlined />,
    label: 'Data Protection',
    children: [
      { key: '/protection/backup-jobs', label: 'Backup Jobs', icon: <FileTextOutlined /> },
      { key: '/protection/backup-policies', label: 'Backup Policies', icon: <FileTextOutlined /> },
      { key: '/protection/protection-groups', label: 'Protection Groups', icon: <FolderOutlined /> },
      { key: '/protection/schedules', label: 'Schedules', icon: <BarChartOutlined /> },
      { key: '/protection/backup-history', label: 'Backup History', icon: <FileTextOutlined /> },
    ],
  },
  {
    key: 'recovery',
    icon: <FileSyncOutlined />,
    label: 'Recovery',
    children: [
      { key: '/recovery/recovery-points', label: 'Recovery Points', icon: <FileZipOutlined /> },
      { key: '/recovery/vm-restore', label: 'Virtual Machine Restore', icon: <PictureOutlined /> },
      { key: '/recovery/container-restore', label: 'Container Restore', icon: <AppstoreOutlined /> },
      { key: '/recovery/file-level-restore', label: 'File-Level Restore', icon: <FolderOutlined /> },
      { key: '/recovery/instant-recovery', label: 'Instant Recovery', icon: <BulbOutlined /> },
    ],
  },
  {
    key: 'repositories',
    icon: <CloudServerOutlined />,
    label: 'Repositories',
    children: [
      { key: '/repositories/local-storage', label: 'Local Storage', icon: <HddOutlined /> },
      { key: '/repositories/remote-storage', label: 'Remote Storage', icon: <GlobalOutlined /> },
      { key: '/repositories/object-storage', label: 'Object Storage', icon: <CloudServerOutlined /> },
      { key: '/repositories/immutable', label: 'Immutable Repositories', icon: <ShieldOutlined /> },
      { key: '/repositories/capacity', label: 'Capacity', icon: <BarChartOutlined /> },
      { key: '/repositories/garbage-collection', label: 'Garbage Collection', icon: <CodeOutlined /> },
    ],
  },
  {
    key: 'replication',
    icon: <RadarChartOutlined />,
    label: 'Replication',
    children: [
      { key: '/replication/replication-jobs', label: 'Replication Jobs', icon: <FileTextOutlined /> },
      { key: '/replication/remote-appliances', label: 'Remote Appliances', icon: <GlobalOutlined /> },
      { key: '/replication/synchronization', label: 'Synchronization', icon: <FileSyncOutlined /> },
    ],
  },
  {
    key: 'disaster-recovery',
    icon: <EnvironmentOutlined />,
    label: 'Disaster Recovery',
    children: [
      { key: '/dr/overview', label: 'Overview', icon: <BarChartOutlined /> },
      { key: '/dr/recovery-sites', label: 'Recovery Sites', icon: <GlobalOutlined /> },
      { key: '/dr/recovery-plans', label: 'Recovery Plans', icon: <FileTextOutlined /> },
      { key: '/dr/network-mapping', label: 'Network Mapping', icon: <GlobalOutlined /> },
      { key: '/dr/storage-mapping', label: 'Storage Mapping', icon: <HddOutlined /> },
      { key: '/dr/test-failover', label: 'Test Failover', icon: <BulbOutlined /> },
      { key: '/dr/failover', label: 'Failover', icon: <BulbOutlined /> },
      { key: '/dr/failback', label: 'Failback', icon: <FileSyncOutlined /> },
    ],
  },
  {
    key: 'cyber-recovery',
    icon: <CrownOutlined />,
    label: 'Cyber Recovery',
    children: [
      { key: '/cyber/recovery-vault', label: 'Recovery Vault', icon: <ShieldOutlined /> },
      { key: '/cyber/immutable-backups', label: 'Immutable Backups', icon: <FolderOutlined /> },
      { key: '/cyber/security-events', label: 'Security Events', icon: <WarningOutlined /> },
      { key: '/cyber/quarantine', label: 'Quarantine', icon: <WarningOutlined /> },
      { key: '/cyber/integrity-verification', label: 'Integrity Verification', icon: <HeartOutlined /> },
    ],
  },
  {
    key: 'monitoring',
    icon: <MonitorOutlined />,
    label: 'Monitoring',
    children: [
      { key: '/monitoring/active-tasks', label: 'Active Tasks', icon: <FileTextOutlined /> },
      { key: '/monitoring/engine-performance', label: 'Engine Performance', icon: <BarChartOutlined /> },
      { key: '/monitoring/throughput', label: 'Throughput', icon: <BarChartOutlined /> },
      { key: '/monitoring/storage-health', label: 'Storage Health', icon: <HddOutlined /> },
      { key: '/monitoring/events', label: 'Events', icon: <WarningOutlined /> },
      { key: '/monitoring/audit-logs', label: 'Audit Logs', icon: <AuditOutlined /> },
    ],
  },
  {
    key: 'administration',
    icon: <SettingOutlined />,
    label: 'Administration',
    children: [
      { key: '/admin/appliance', label: 'Appliance', icon: <CloudServerOutlined /> },
      { key: '/admin/network', label: 'Network', icon: <GlobalOutlined /> },
      { key: '/admin/users', label: 'Users', icon: <TeamOutlined /> },
      { key: '/admin/roles', label: 'Roles', icon: <SafetyOutlined /> },
      { key: '/admin/certificates', label: 'Certificates', icon: <KeyOutlined /> },
      { key: '/admin/encryption-keys', label: 'Encryption Keys', icon: <KeyOutlined /> },
      { key: '/admin/integrations', label: 'Integrations', icon: <ApiOutlined /> },
      { key: '/admin/notifications', label: 'Notifications', icon: <NotificationOutlined /> },
      { key: '/admin/updates', label: 'Updates', icon: <RocketOutlined /> },
      { key: '/admin/diagnostics', label: 'Diagnostics', icon: <AuditOutlined /> },
    ],
  },
]

const routeMap: Record<string, string> = {
  '/': '/dashboard',
  '/dashboard': '/dashboard',
  '/infrastructure/clusters': '/infrastructure/clusters',
  '/infrastructure/hosts': '/infrastructure/hosts',
  '/infrastructure/virtual-machines': '/infrastructure/virtual-machines',
  '/infrastructure/containers': '/infrastructure/containers',
  '/infrastructure/storage': '/infrastructure/storage',
  '/infrastructure/recovery-sites': '/infrastructure/recovery-sites',
  '/protection/backup-jobs': '/protection/backup-jobs',
  '/protection/backup-policies': '/protection/backup-policies',
  '/protection/protection-groups': '/protection/protection-groups',
  '/protection/schedules': '/protection/schedules',
  '/protection/backup-history': '/protection/backup-history',
  '/recovery/recovery-points': '/recovery/recovery-points',
  '/recovery/vm-restore': '/recovery/vm-restore',
  '/recovery/container-restore': '/recovery/container-restore',
  '/recovery/file-level-restore': '/recovery/file-level-restore',
  '/recovery/instant-recovery': '/recovery/instant-recovery',
  '/repositories/local-storage': '/repositories/local-storage',
  '/repositories/remote-storage': '/repositories/remote-storage',
  '/repositories/object-storage': '/repositories/object-storage',
  '/repositories/immutable': '/repositories/immutable',
  '/repositories/capacity': '/repositories/capacity',
  '/repositories/garbage-collection': '/repositories/garbage-collection',
  '/replication/replication-jobs': '/replication/replication-jobs',
  '/replication/remote-appliances': '/replication/remote-appliances',
  '/replication/synchronization': '/replication/synchronization',
  '/dr/overview': '/dr/overview',
  '/dr/recovery-sites': '/dr/recovery-sites',
  '/dr/recovery-plans': '/dr/recovery-plans',
  '/dr/network-mapping': '/dr/network-mapping',
  '/dr/storage-mapping': '/dr/storage-mapping',
  '/dr/test-failover': '/dr/test-failover',
  '/dr/failover': '/dr/failover',
  '/dr/failback': '/dr/failback',
  '/cyber/recovery-vault': '/cyber/recovery-vault',
  '/cyber/immutable-backups': '/cyber/immutable-backups',
  '/cyber/security-events': '/cyber/security-events',
  '/cyber/quarantine': '/cyber/quarantine',
  '/cyber/integrity-verification': '/cyber/integrity-verification',
  '/monitoring/active-tasks': '/monitoring/active-tasks',
  '/monitoring/engine-performance': '/monitoring/engine-performance',
  '/monitoring/throughput': '/monitoring/throughput',
  '/monitoring/storage-health': '/monitoring/storage-health',
  '/monitoring/events': '/monitoring/events',
  '/monitoring/audit-logs': '/monitoring/audit-logs',
  '/admin/appliance': '/admin/appliance',
  '/admin/network': '/admin/network',
  '/admin/users': '/admin/users',
  '/admin/roles': '/admin/roles',
  '/admin/certificates': '/admin/certificates',
  '/admin/encryption-keys': '/admin/encryption-keys',
  '/admin/integrations': '/admin/integrations',
  '/admin/notifications': '/admin/notifications',
  '/admin/updates': '/admin/updates',
  '/admin/diagnostics': '/admin/diagnostics',
}

const groupByKey: Record<string, string> = {
  '/infrastructure/clusters': 'infrastructure',
  '/infrastructure/hosts': 'infrastructure',
  '/infrastructure/virtual-machines': 'infrastructure',
  '/infrastructure/containers': 'infrastructure',
  '/infrastructure/storage': 'infrastructure',
  '/infrastructure/recovery-sites': 'infrastructure',
  '/protection/backup-jobs': 'data-protection',
  '/protection/backup-policies': 'data-protection',
  '/protection/protection-groups': 'data-protection',
  '/protection/schedules': 'data-protection',
  '/protection/backup-history': 'data-protection',
  '/recovery/recovery-points': 'recovery',
  '/recovery/vm-restore': 'recovery',
  '/recovery/container-restore': 'recovery',
  '/recovery/file-level-restore': 'recovery',
  '/recovery/instant-recovery': 'recovery',
  '/repositories/local-storage': 'repositories',
  '/repositories/remote-storage': 'repositories',
  '/repositories/object-storage': 'repositories',
  '/repositories/immutable': 'repositories',
  '/repositories/capacity': 'repositories',
  '/repositories/garbage-collection': 'repositories',
  '/replication/replication-jobs': 'replication',
  '/replication/remote-appliances': 'replication',
  '/replication/synchronization': 'replication',
  '/dr/overview': 'disaster-recovery',
  '/dr/recovery-sites': 'disaster-recovery',
  '/dr/recovery-plans': 'disaster-recovery',
  '/dr/network-mapping': 'disaster-recovery',
  '/dr/storage-mapping': 'disaster-recovery',
  '/dr/test-failover': 'disaster-recovery',
  '/dr/failover': 'disaster-recovery',
  '/dr/failback': 'disaster-recovery',
  '/cyber/recovery-vault': 'cyber-recovery',
  '/cyber/immutable-backups': 'cyber-recovery',
  '/cyber/security-events': 'cyber-recovery',
  '/cyber/quarantine': 'cyber-recovery',
  '/cyber/integrity-verification': 'cyber-recovery',
  '/monitoring/active-tasks': 'monitoring',
  '/monitoring/engine-performance': 'monitoring',
  '/monitoring/throughput': 'monitoring',
  '/monitoring/storage-health': 'monitoring',
  '/monitoring/events': 'monitoring',
  '/monitoring/audit-logs': 'monitoring',
  '/admin/appliance': 'administration',
  '/admin/network': 'administration',
  '/admin/users': 'administration',
  '/admin/roles': 'administration',
  '/admin/certificates': 'administration',
  '/admin/encryption-keys': 'administration',
  '/admin/integrations': 'administration',
  '/admin/notifications': 'administration',
  '/admin/updates': 'administration',
  '/admin/diagnostics': 'administration',
}

export function AppLayout() {
  const navigate = useNavigate()
  const location = useLocation()
  const [collapsed, setCollapsed] = useState(false)
  const [online, setOnline] = useState(true)
  const [statusLabel, setStatusLabel] = useState('Online')

  const toggleCollapsed = () => setCollapsed((c) => !c)

  const selectedKey = routeMap[location.pathname] || '/dashboard'
  const [openKeys, setOpenKeys] = useState<string[]>(() => {
    const group = groupByKey[selectedKey]
    return group ? [group] : []
  })

  useEffect(() => {
    const group = groupByKey[selectedKey]
    if (group) {
      setOpenKeys((current) => Array.from(new Set([...current, group])))
    }
  }, [selectedKey])

  // Verifica saúde do engine via API
  useEffect(() => {
    let timer: ReturnType<typeof setInterval>
    const check = async () => {
      try {
        const res = await fetch('/api/v1/health', { signal: AbortSignal.timeout(3000) })
        if (res.ok) {
          setOnline(true)
          setStatusLabel('Online')
        } else {
          setOnline(false)
          setStatusLabel('Offline')
        }
      } catch {
        setOnline(false)
        setStatusLabel('Offline')
      }
    }
    check()
    timer = setInterval(check, 15000)
    return () => clearInterval(timer)
  }, [])

  const handleMenuClick = ({ key }: { key: string }) => {
    if (key !== location.pathname) {
      navigate(key)
    }
  }

  const handleLogout = () => {
    navigate('/')
  }

  const userMenuItems = useMemo(
    () => [
      { key: 'settings', label: 'Settings', icon: <SettingOutlined />, onClick: () => navigate('/admin/settings') },
      { key: 'about', label: 'About', icon: <InfoCircleOutlined />, onClick: () => navigate('/admin/diagnostics') },
      { type: 'divider' },
      { key: 'logout', label: 'Logout', icon: <LogoutOutlined />, danger: true, onClick: handleLogout },
    ],
    [navigate]
  )

  const brand = (
    <Space size={10}>
      <img
        src="/assets/branding/logo-opendpp.svg"
        alt="OpenDPP"
        style={{ height: 28, width: 'auto', display: 'block' }}
      />
      <span
        style={{
          fontSize: 17,
          fontWeight: 700,
          color: 'var(--ovcp-text)',
          letterSpacing: '0.3px',
          whiteSpace: 'nowrap',
        }}
      >
        OpenDPP
      </span>
    </Space>
  )

  const statusColor = online
    ? 'var(--ovcp-success)'
    : 'var(--ovcp-error)'

  return (
    <Layout style={{ minHeight: '100vh' }}>
      <Sider
        trigger={null}
        collapsible
        collapsed={collapsed}
        width={240}
        collapsedWidth={72}
        theme="dark"
        style={{
          background: 'var(--ovcp-sidebar-bg)',
          height: '100vh',
          position: 'fixed',
          left: 0,
          top: 0,
          zIndex: 100,
        }}
      >
        <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
          <Menu
            mode="inline"
            theme="dark"
            selectedKeys={[selectedKey]}
            openKeys={openKeys}
            onOpenChange={(keys) => setOpenKeys(keys as string[])}
            onClick={handleMenuClick}
            items={menuItems}
            style={{
              borderRight: 'none',
              flex: 1,
              overflowY: 'auto',
              paddingTop: 16,
            }}
          />
          <div
            style={{
              borderTop: '1px solid var(--ovcp-border)',
              padding: '8px 12px',
              display: 'flex',
              alignItems: 'center',
              gap: 4,
              flexShrink: 0,
            }}
          >
            <Tooltip title={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}>
              <button
                onClick={toggleCollapsed}
                style={{
                  padding: 8,
                  background: 'none',
                  border: 'none',
                  cursor: 'pointer',
                  color: 'var(--ovcp-text-secondary)',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                }}
              >
                {collapsed ? <RightOutlined /> : <LeftOutlined />}
                {!collapsed && <span style={{ fontSize: 13 }}>Collapse</span>}
              </button>
            </Tooltip>
            <Tooltip title="Logout">
              <button
                onClick={handleLogout}
                style={{
                  padding: 8,
                  background: 'none',
                  border: 'none',
                  cursor: 'pointer',
                  color: 'var(--ovcp-text-secondary)',
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                  marginLeft: 'auto',
                }}
              >
                <LogoutOutlined />
                {!collapsed && <span style={{ fontSize: 13 }}>Logout</span>}
              </button>
            </Tooltip>
          </div>
        </div>
      </Sider>
      <Layout style={{ marginLeft: collapsed ? 72 : 240, transition: 'margin-left 0.2s' }}>
        <Header
          style={{
            padding: '0 24px',
            height: 56,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            background: 'var(--ovcp-header-bg)',
            borderBottom: '1px solid var(--ovcp-border)',
            position: 'sticky',
            top: 0,
            zIndex: 50,
          }}
        >
          {brand}
          <Space size={16}>
            <Tooltip title={`Engine ${statusLabel.toLowerCase()}`}>
              <Space size={6}>
                <span
                  style={{
                    width: 8,
                    height: 8,
                    borderRadius: '50%',
                    background: statusColor,
                    display: 'inline-block',
                  }}
                />
                <span style={{ fontSize: 12, color: 'var(--ovcp-text-secondary)' }}>
                  Engine {statusLabel}
                </span>
              </Space>
            </Tooltip>
            <span
              style={{
                width: 1,
                height: 24,
                background: '#fafafa',
                opacity: 0.15,
              }}
            />
            <Dropdown menu={{ items: userMenuItems }} placement="bottomRight">
              <Space style={{ cursor: 'pointer' }}>
                <Avatar
                  size={32}
                  icon={<UserOutlined />}
                  style={{ background: 'var(--ovcp-primary)' }}
                />
                <span
                  style={{
                    maxWidth: 150,
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                    whiteSpace: 'nowrap',
                    color: 'var(--ovcp-text)',
                  }}
                >
                  Administrator
                </span>
              </Space>
            </Dropdown>
          </Space>
        </Header>
        <Content
          style={{
            padding: 24,
            background: 'var(--ovcp-bg)',
            minHeight: 'calc(100vh - 96px)',
          }}
        >
          <Outlet />
        </Content>
        <Footer
          style={{
            height: 40,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '0 24px',
            background: 'var(--ovcp-bg)',
            borderTop: '1px solid var(--ovcp-border)',
            color: 'var(--ovcp-text-tertiary)',
            fontSize: 12,
          }}
        >
          <span>OpenDPP Administrator</span>
          <span>v0.1.0-dev</span>
        </Footer>
      </Layout>
    </Layout>
  )
}

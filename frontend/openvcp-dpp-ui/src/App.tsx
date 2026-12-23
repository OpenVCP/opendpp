import { useEffect, useState } from 'react'
import { Routes, Route, Navigate } from 'react-router-dom'
import { AppLayout } from './layouts/AppLayout'
import { Dashboard } from './pages/dashboard/Dashboard'
import { Login } from './pages/Login'
import { NotFound } from './pages/NotFound'
import { PlaceholderPage } from './pages/PlaceholderPage'

function PrivateRoute({ children }: { children: React.ReactNode }) {
  const [authChecked, setAuthChecked] = useState(false)
  const [isAuthenticated, setIsAuthenticated] = useState(false)

  useEffect(() => {
    const token = sessionStorage.getItem('opendpp-token')
    setIsAuthenticated(!!token)
    setAuthChecked(true)
  }, [])

  if (!authChecked) {
    return null
  }
  return isAuthenticated ? <>{children}</> : <Navigate to="/login" replace />
}

function PublicRoute({ children }: { children: React.ReactNode }) {
  const [authChecked, setAuthChecked] = useState(false)
  const [isAuthenticated, setIsAuthenticated] = useState(false)

  useEffect(() => {
    const token = sessionStorage.getItem('opendpp-token')
    setIsAuthenticated(!!token)
    setAuthChecked(true)
  }, [])

  if (!authChecked) {
    return null
  }
  return isAuthenticated ? <Navigate to="/" replace /> : <>{children}</>
}

export function App() {
  return (
    <Routes>
      <Route element={<PublicRoute><Login /></PublicRoute>} path="/login" />
      <Route
        element={
          <PrivateRoute>
            <AppLayout />
          </PrivateRoute>
        }
      >
        <Route index element={<Dashboard />} />
        <Route path="dashboard" element={<Dashboard />} />

        {/* Infrastructure */}
        <Route path="infrastructure/clusters" element={<PlaceholderPage title="OpenVCP Clusters" subtitle="Inventário de clusters OpenVCP" />} />
        <Route path="infrastructure/hosts" element={<PlaceholderPage title="Hosts" subtitle="Hosts OpenVCP" />} />
        <Route path="infrastructure/virtual-machines" element={<PlaceholderPage title="Virtual Machines" subtitle="Máquinas virtuais" />} />
        <Route path="infrastructure/containers" element={<PlaceholderPage title="Containers" subtitle="Containers LXC" />} />
        <Route path="infrastructure/storage" element={<PlaceholderPage title="Storage" subtitle="Storage" />} />
        <Route path="infrastructure/recovery-sites" element={<PlaceholderPage title="Recovery Sites" subtitle="Sites de recuperação" />} />

        {/* Data Protection */}
        <Route path="protection/backup-jobs" element={<PlaceholderPage title="Backup Jobs" subtitle="Jobs de backup" />} />
        <Route path="protection/backup-policies" element={<PlaceholderPage title="Backup Policies" subtitle="Políticas de backup" />} />
        <Route path="protection/protection-groups" element={<PlaceholderPage title="Protection Groups" subtitle="Grupos de proteção" />} />
        <Route path="protection/schedules" element={<PlaceholderPage title="Schedules" subtitle="Agendamentos" />} />
        <Route path="protection/backup-history" element={<PlaceholderPage title="Backup History" subtitle="Histórico de backup" />} />

        {/* Recovery */}
        <Route path="recovery/recovery-points" element={<PlaceholderPage title="Recovery Points" subtitle="Pontos de recuperação" />} />
        <Route path="recovery/vm-restore" element={<PlaceholderPage title="Virtual Machine Restore" subtitle="Restauração de VM" />} />
        <Route path="recovery/container-restore" element={<PlaceholderPage title="Container Restore" subtitle="Restauração de container" />} />
        <Route path="recovery/file-level-restore" element={<PlaceholderPage title="File-Level Restore" subtitle="Restauração em nível de arquivo" />} />
        <Route path="recovery/instant-recovery" element={<PlaceholderPage title="Instant Recovery" subtitle="Instant Recovery" />} />

        {/* Repositories */}
        <Route path="repositories/local-storage" element={<PlaceholderPage title="Local Storage" subtitle="Storage local" />} />
        <Route path="repositories/remote-storage" element={<PlaceholderPage title="Remote Storage" subtitle="Storage remoto" />} />
        <Route path="repositories/object-storage" element={<PlaceholderPage title="Object Storage" subtitle="Object Storage" />} />
        <Route path="repositories/immutable" element={<PlaceholderPage title="Immutable Repositories" subtitle="Repositórios imutáveis" />} />
        <Route path="repositories/capacity" element={<PlaceholderPage title="Capacity" subtitle="Capacidade" />} />
        <Route path="repositories/garbage-collection" element={<PlaceholderPage title="Garbage Collection" subtitle="Garbage Collection" />} />

        {/* Replication */}
        <Route path="replication/replication-jobs" element={<PlaceholderPage title="Replication Jobs" subtitle="Jobs de replicação" />} />
        <Route path="replication/remote-appliances" element={<PlaceholderPage title="Remote Appliances" subtitle="Appliances remotos" />} />
        <Route path="replication/synchronization" element={<PlaceholderPage title="Synchronization" subtitle="Sincronização" />} />

        {/* Disaster Recovery */}
        <Route path="dr/overview" element={<PlaceholderPage title="Disaster Recovery Overview" subtitle="Visão geral DR" />} />
        <Route path="dr/recovery-sites" element={<PlaceholderPage title="Recovery Sites" subtitle="Sites DR" />} />
        <Route path="dr/recovery-plans" element={<PlaceholderPage title="Recovery Plans" subtitle="Planos de recuperação" />} />
        <Route path="dr/network-mapping" element={<PlaceholderPage title="Network Mapping" subtitle="Mapeamento de rede" />} />
        <Route path="dr/storage-mapping" element={<PlaceholderPage title="Storage Mapping" subtitle="Mapeamento de storage" />} />
        <Route path="dr/test-failover" element={<PlaceholderPage title="Test Failover" subtitle="Teste de failover" />} />
        <Route path="dr/failover" element={<PlaceholderPage title="Failover" subtitle="Failover" />} />
        <Route path="dr/failback" element={<PlaceholderPage title="Failback" subtitle="Failback" />} />

        {/* Cyber Recovery */}
        <Route path="cyber/recovery-vault" element={<PlaceholderPage title="Recovery Vault" subtitle="Recovery Vault" />} />
        <Route path="cyber/immutable-backups" element={<PlaceholderPage title="Immutable Backups" subtitle="Backups imutáveis" />} />
        <Route path="cyber/security-events" element={<PlaceholderPage title="Security Events" subtitle="Eventos de segurança" />} />
        <Route path="cyber/quarantine" element={<PlaceholderPage title="Quarantine" subtitle="Quarentena" />} />
        <Route path="cyber/integrity-verification" element={<PlaceholderPage title="Integrity Verification" subtitle="Verificação de integridade" />} />

        {/* Monitoring */}
        <Route path="monitoring/active-tasks" element={<PlaceholderPage title="Active Tasks" subtitle="Tarefas ativas" />} />
        <Route path="monitoring/engine-performance" element={<PlaceholderPage title="Engine Performance" subtitle="Performance do engine" />} />
        <Route path="monitoring/throughput" element={<PlaceholderPage title="Throughput" subtitle="Throughput" />} />
        <Route path="monitoring/storage-health" element={<PlaceholderPage title="Storage Health" subtitle="Saúde do storage" />} />
        <Route path="monitoring/events" element={<PlaceholderPage title="Events" subtitle="Eventos" />} />
        <Route path="monitoring/audit-logs" element={<PlaceholderPage title="Audit Logs" subtitle="Logs de auditoria" />} />

        {/* Administration */}
        <Route path="admin/appliance" element={<PlaceholderPage title="Appliance" subtitle="Appliance" />} />
        <Route path="admin/network" element={<PlaceholderPage title="Network" subtitle="Rede" />} />
        <Route path="admin/users" element={<PlaceholderPage title="Users" subtitle="Usuários" />} />
        <Route path="admin/roles" element={<PlaceholderPage title="Roles" subtitle="Roles" />} />
        <Route path="admin/certificates" element={<PlaceholderPage title="Certificates" subtitle="Certificados" />} />
        <Route path="admin/encryption-keys" element={<PlaceholderPage title="Encryption Keys" subtitle="Chaves de criptografia" />} />
        <Route path="admin/integrations" element={<PlaceholderPage title="Integrations" subtitle="Integrações" />} />
        <Route path="admin/notifications" element={<PlaceholderPage title="Notifications" subtitle="Notificações" />} />
        <Route path="admin/updates" element={<PlaceholderPage title="Updates" subtitle="Atualizações" />} />
        <Route path="admin/diagnostics" element={<PlaceholderPage title="Diagnostics" subtitle="Diagnósticos" />} />
      </Route>
      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  )
}

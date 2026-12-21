import { useState, useEffect } from 'react';
import {
  get as apiGet,
  post as apiPost,
  Repository,
  Policy,
  RecoveryPoint,
  Overview,
} from './services/api';

type Page = 'overview' | 'repositories' | 'policies' | 'recovery-points';

function App() {
  const [page, setPage] = useState<Page>('overview');
  const [overview, setOverview] = useState<Overview | null>(null);
  const [repositories, setRepositories] = useState<Repository[]>([]);
  const [policies, setPolicies] = useState<Policy[]>([]);
  const [recoveryPoints, setRecoveryPoints] = useState<RecoveryPoint[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadOverview();
  }, []);

  const loadOverview = async () => {
    try {
      const data = await apiGet<Overview>('/overview');
      setOverview(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro desconhecido');
    } finally {
      setLoading(false);
    }
  };

  const loadRepositories = async () => {
    try {
      const data = await apiGet<Repository[]>('/repositories');
      setRepositories(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar repositórios');
    }
  };

  const loadPolicies = async () => {
    try {
      const data = await apiGet<Policy[]>('/policies');
      setPolicies(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar políticas');
    }
  };

  const loadRecoveryPoints = async () => {
    try {
      const data = await apiGet<RecoveryPoint[]>('/recovery-points');
      setRecoveryPoints(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar recovery points');
    }
  };

  const handlePageChange = (p: Page) => {
    setError(null);
    setPage(p);
    switch (p) {
      case 'repositories':
        loadRepositories();
        break;
      case 'policies':
        loadPolicies();
        break;
      case 'recovery-points':
        loadRecoveryPoints();
        break;
      default:
        break;
    }
  };

  return (
    <div style={{ minHeight: '100vh', backgroundColor: '#0f172a', color: '#f8fafc' }}>
      <header style={{ padding: '16px 24px', borderBottom: '1px solid #334155', backgroundColor: '#0f172a' }}>
        <h1 style={{ fontSize: '18px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '10px' }}>
          OpenDPP
          <span style={{ fontSize: '12px', color: '#94a3b8', fontWeight: 400, marginLeft: '6px' }}>Open Data Protection Platform</span>
        </h1>
      </header>

      <nav style={{ display: 'flex', gap: '8px', marginBottom: '24px', borderBottom: '1px solid #334155', paddingBottom: '12px' }}>
        <NavLink page="overview" label="Overview" current={page} onClick={handlePageChange} />
        <NavLink page="repositories" label="Repositories" current={page} onClick={handlePageChange} />
        <NavLink page="policies" label="Policies" current={page} onClick={handlePageChange} />
        <NavLink page="recovery-points" label="Recovery Points" current={page} onClick={handlePageChange} />
      </nav>

      <main style={{ padding: '24px', maxWidth: '1400px', margin: '0 auto' }}>
        {loading && (
          <div className="main">
            <div style={{ display: 'flex', justifyContent: 'center', alignItems: 'center', height: '400px' }}>
              <div className="spinner"></div>
              <span style={{ marginLeft: '12px', color: '#94a3b8' }}>Carregando...</span>
            </div>
          </div>
        )}
        {!loading && error && (
          <div className="main">
            <div className="alert alert-error">{error}</div>
            <button className="btn btn-primary" onClick={() => { setError(null); loadOverview(); }}>
              Tentar novamente
            </button>
          </div>
        )}
        {!loading && !error && (
          <>
            {page === 'overview' && <OverviewPage data={overview} />}
            {page === 'repositories' && <RepositoriesList data={repositories} />}
            {page === 'policies' && <PoliciesList data={policies} />}
            {page === 'recovery-points' && <RecoveryPointsList data={recoveryPoints} />}
          </>
        )}
      </main>
    </div>
  );
}

function NavLink({ page, label, current, onClick }: { page: Page; label: string; current: Page; onClick: (p: Page) => void }) {
  const isActive = current === page;
  return (
    <button
      onClick={() => onClick(page)}
      className={`btn ${isActive ? 'btn-primary' : 'btn-secondary'}`}
    >
      {label}
    </button>
  );
}

function OverviewPage({ data }: { data: Overview | null }) {
  if (!data) return <div>Sem dados de overview</div>;

  return (
    <div className="main">
      <div className="section-title">Visão Geral</div>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: 16 }}>
        <StatCard title="Políticas" value={data.policies} sub={data.policies_active + ' ativas'} />
        <StatCard title="Recovery Points" value={data.recovery_points} sub={data.running + ' em execução'} />
        <StatCard title="Total Bytes" value={formatBytes(data.total_bytes)} />
        <StatCard title="Último RP" value={data.last_recovery_point || '—'} />
      </div>
      <div className="card" style={{ marginTop: 24 }}>
        <div className="card-title">Repositório</div>
        {data.store && (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', gap: 16 }}>
            <StatCard title="Tipo" value={data.store.type} />
            <StatCard title="Status" value={data.store.status} />
            <StatCard title="Capacidade" value={formatBytes(data.store.capacity)} />
            <StatCard title="Disponível" value={formatBytes(data.store.free_space)} />
          </div>
        )}
      </div>
    </div>
  );
}

function StatCard({ title, value, sub }: { title: string; value: string | number; sub?: string }) {
  return (
    <div className="stat-card">
      <div className="stat-label">{title}</div>
      <div className="stat-value">{value}</div>
      {sub && <div className="stat-trend">{sub}</div>}
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
}

function RepositoriesList({ data }: { data: Repository[] }) {
  return (
    <div className="main">
      <div className="section-title">Repositórios</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }}>
        Criar Repositório
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>Nome</th>
            <th>Tipo</th>
            <th>Caminho</th>
            <th>Status</th>
            <th>Capacidade</th>
            <th>Disponível</th>
            <th>Criptografia</th>
            <th>Compactação</th>
          </tr>
        </thead>
        <tbody>
          {data.map((r) => (
            <tr key={r.id}>
              <td>{r.name}</td>
              <td>{r.type}</td>
              <td>{r.path}</td>
              <td>
                <span className={`badge ${r.status === 'online' ? 'badge-success' : 'badge-warning'}`}>
                  {r.status}
                </span>
              </td>
              <td>{r.capacity ? formatBytes(r.capacity) : '—'}</td>
              <td>{r.free_space ? formatBytes(r.free_space) : '—'}</td>
              <td>{r.encryption ? 'Sim' : 'Não'}</td>
              <td>{r.compression ? 'Sim' : 'Não'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function PoliciesList({ data }: { data: Policy[] }) {
  return (
    <div className="main">
      <div className="section-title">Políticas de Backup</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }}>
        Criar Política
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>Nome</th>
            <th>Tipo</th>
            <th>Projeto</th>
            <th>Intervalo</th>
            <th>Retenção</th>
            <th>Status</th>
            <th>Ativo</th>
          </tr>
        </thead>
        <tbody>
          {data.map((p) => (
            <tr key={p.id}>
              <td>{p.name}</td>
              <td>{p.target_type}</td>
              <td>{p.project}</td>
              <td>{p.interval_minutes} min</td>
              <td>{p.retention_count}</td>
              <td>
                <span className={`badge ${p.status === 'idle' ? 'badge-success' : 'badge-warning'}`}>
                  {p.status}
                </span>
              </td>
              <td>{p.enabled ? 'Sim' : 'Não'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function RecoveryPointsList({ data }: { data: RecoveryPoint[] }) {
  return (
    <div className="main">
      <div className="section-title">Recovery Points</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }}>
        Criar Recovery Point
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>ID</th>
            <th>Instância</th>
            <th>Projeto</th>
            <th>Status</th>
            <th>Tamanho</th>
            <th>Criado em</th>
          </tr>
        </thead>
        <tbody>
          {data.map((rp) => (
            <tr key={rp.id}>
              <td>{rp.id}</td>
              <td>{rp.instance_name}</td>
              <td>{rp.project}</td>
              <td>
                <span className={`badge ${rp.status === 'completed' ? 'badge-success' : 'badge-warning'}`}>
                  {rp.status}
                </span>
              </td>
              <td>{formatBytes(rp.archive_size)}</td>
              <td>{rp.created_at}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export default App;
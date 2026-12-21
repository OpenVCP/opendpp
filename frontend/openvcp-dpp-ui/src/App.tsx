import { useState, useEffect } from 'react';
import {
  get as apiGet,
  createRepository,
  createPolicy,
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
  const [showCreateRepo, setShowCreateRepo] = useState(false);
  const [showCreatePolicy, setShowCreatePolicy] = useState(false);
  const [newRepoName, setNewRepoName] = useState('');
  const [newRepoType, setNewRepoType] = useState('LOCAL');
  const [newRepoPath, setNewRepoPath] = useState('/var/lib/opendpp/repo');
  const [newPolicyName, setNewPolicyName] = useState('');
  const [newPolicyTarget, setNewPolicyTarget] = useState('instance');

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

  const handleCreateRepo = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createRepository({
        name: newRepoName,
        type: newRepoType,
        path: newRepoPath,
      });
      setShowCreateRepo(false);
      setNewRepoName('');
      setNewRepoPath('/var/lib/opendpp/repo');
      loadRepositories();
      setPage('repositories');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erro ao criar repositório');
    }
  };

  const handleCreatePolicy = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createPolicy({
        name: newPolicyName,
        target_type: newPolicyTarget,
        target: 'vm-01',
        project: 'default',
        interval_minutes: 1440,
        retention_count: 7,
        enabled: true,
      });
      setShowCreatePolicy(false);
      setNewPolicyName('');
      loadPolicies();
      setPage('policies');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erro ao criar política');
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
            {page === 'repositories' && (
              <>
                <RepositoriesList data={repositories} setShowCreateRepo={setShowCreateRepo} />
                <CreateRepoForm show={showCreateRepo} onClose={() => setShowCreateRepo(false)} onSubmit={handleCreateRepo}
                  newName={newRepoName} setNewName={setNewRepoName}
                  newType={newRepoType} setNewType={setNewRepoType}
                  newPath={newRepoPath} setNewPath={setNewRepoPath} />
              </>
            )}
            {page === 'policies' && (
              <>
                <PoliciesList data={policies} setShowCreatePolicy={setShowCreatePolicy} />
                <CreatePolicyForm show={showCreatePolicy} onClose={() => setShowCreatePolicy(false)} onSubmit={handleCreatePolicy}
                  newName={newPolicyName} setNewName={setNewPolicyName}
                  newTarget={newPolicyTarget} setNewTarget={setNewPolicyTarget} />
              </>
            )}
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

function RepositoriesList({ data, setShowCreateRepo }: { data: Repository[]; setShowCreateRepo: React.Dispatch<React.SetStateAction<boolean>> }) {
  return (
    <div className="main">
      <div className="section-title">Repositórios</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }} onClick={() => setShowCreateRepo(true)}>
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

function PoliciesList({ data, setShowCreatePolicy }: { data: Policy[]; setShowCreatePolicy: React.Dispatch<React.SetStateAction<boolean>> }) {
  return (
    <div className="main">
      <div className="section-title">Políticas de Backup</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }} onClick={() => setShowCreatePolicy(true)}>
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

function CreateRepoForm({ show, onClose, onSubmit, newName, setNewName, newType, setNewType, newPath, setNewPath }: {
  show: boolean; onClose: () => void; onSubmit: (e: React.FormEvent) => void;
  newName: string; setNewName: (s: string) => void;
  newType: string; setNewType: (s: string) => void;
  newPath: string; setNewPath: (s: string) => void;
}) {
  if (!show) return null;
  return (
    <div className="main">
      <div className="card">
        <div className="card-title">Criar Repositório</div>
        <form onSubmit={onSubmit}>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Nome</label>
            <input className="input" value={newName} onChange={(e) => setNewName(e.target.value)} placeholder="nome-do-repositorio" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Tipo</label>
            <select className="input" value={newType} onChange={(e) => setNewType(e.target.value)}>
              <option value="LOCAL">LOCAL</option>
              <option value="NFS">NFS</option>
              <option value="S3">S3</option>
              <option value="S3_COMPATIBLE">S3 Compatible</option>
              <option value="CEPH">Ceph</option>
            </select>
          </div>
          <div style={{ marginBottom: '16px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Caminho</label>
            <input className="input" value={newPath} onChange={(e) => setNewPath(e.target.value)} placeholder="/var/lib/opendpp/repo" />
          </div>
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn btn-primary" type="submit">Criar</button>
            <button className="btn btn-secondary" type="button" onClick={onClose}>Cancelar</button>
          </div>
        </form>
      </div>
    </div>
  );
}

function CreatePolicyForm({ show, onClose, onSubmit, newName, setNewName, newTarget, setNewTarget }: {
  show: boolean; onClose: () => void; onSubmit: (e: React.FormEvent) => void;
  newName: string; setNewName: (s: string) => void;
  newTarget: string; setNewTarget: (s: string) => void;
}) {
  if (!show) return null;
  return (
    <div className="main">
      <div className="card">
        <div className="card-title">Criar Política de Backup</div>
        <form onSubmit={onSubmit}>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Nome</label>
            <input className="input" value={newName} onChange={(e) => setNewName(e.target.value)} placeholder="nome-da-policy" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Tipo de Alvo</label>
            <select className="input" value={newTarget} onChange={(e) => setNewTarget(e.target.value)}>
              <option value="instance">Instância</option>
              <option value="all">Todas as Instâncias</option>
            </select>
          </div>
          <div style={{ marginBottom: '16px' }}>
            <div style={{ display: 'flex', gap: '8px' }}>
              <button className="btn btn-primary" type="submit">Criar</button>
              <button className="btn btn-secondary" type="button" onClick={onClose}>Cancelar</button>
            </div>
          </div>
        </form>
      </div>
    </div>
  );
}

export default App;
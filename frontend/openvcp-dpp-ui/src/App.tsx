import { useState, useEffect } from 'react';
import {
  get as apiGet,
  createRepository,
  createPolicy,
  createJob,
  createRun,
  createRestoreJob,
  Repository,
  Policy,
  RecoveryPoint,
  Job,
  Run,
  RestoreJob,
  Overview,
} from './services/api';

type Page = 'overview' | 'repositories' | 'policies' | 'recovery-points' | 'jobs' | 'runs' | 'restores';

function App() {
  const [page, setPage] = useState<Page>('overview');
  const [overview, setOverview] = useState<Overview | null>(null);
  const [repositories, setRepositories] = useState<Repository[]>([]);
  const [policies, setPolicies] = useState<Policy[]>([]);
  const [recoveryPoints, setRecoveryPoints] = useState<RecoveryPoint[]>([]);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [runs, setRuns] = useState<Run[]>([]);
  const [restores, setRestores] = useState<RestoreJob[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showCreateRepo, setShowCreateRepo] = useState(false);
  const [showCreatePolicy, setShowCreatePolicy] = useState(false);
  const [showCreateJob, setShowCreateJob] = useState(false);
  const [showCreateRun, setShowCreateRun] = useState(false);
  const [showCreateRestore, setShowCreateRestore] = useState(false);
  const [newRepoName, setNewRepoName] = useState('');
  const [newRepoType, setNewRepoType] = useState('LOCAL');
  const [newRepoPath, setNewRepoPath] = useState('/var/lib/opendpp/repo');
  const [newPolicyName, setNewPolicyName] = useState('');
  const [newPolicyTarget, setNewPolicyTarget] = useState('instance');
  const [newJobName, setNewJobName] = useState('');
  const [newJobSource, setNewJobSource] = useState('instance');
  const [newJobSourceId, setNewJobSourceId] = useState('');
  const [newJobRepoId, setNewJobRepoId] = useState('');
  const [newJobPolicyId, setNewJobPolicyId] = useState('');
  const [newJobPriority, setNewJobPriority] = useState('5');
  const [newRunJobId, setNewRunJobId] = useState('');
  const [newRunInstanceId, setNewRunInstanceId] = useState('');
  const [newRunRepoId, setNewRunRepoId] = useState('');
  const [newRestorePointId, setNewRestorePointId] = useState('');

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

  const loadJobs = async () => {
    try {
      const data = await apiGet<Job[]>('/jobs');
      setJobs(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar jobs');
    }
  };

  const loadRuns = async () => {
    try {
      const data = await apiGet<Run[]>('/runs');
      setRuns(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar runs');
    }
  };

  const loadRestores = async () => {
    try {
      const data = await apiGet<RestoreJob[]>('/restores');
      setRestores(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Erro ao carregar restores');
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
      case 'jobs':
        loadJobs();
        break;
      case 'runs':
        loadRuns();
        break;
      case 'restores':
        loadRestores();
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

  const handleCreateJob = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createJob({
        name: newJobName,
        source_type: newJobSource,
        source_id: newJobSourceId,
        repository_id: newJobRepoId,
        policy_id: newJobPolicyId,
        priority: parseInt(newJobPriority, 10),
        concurrency: 1,
      });
      setShowCreateJob(false);
      setNewJobName('');
      setNewJobSourceId('');
      setNewJobRepoId('');
      setNewJobPolicyId('');
      loadJobs();
      setPage('jobs');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erro ao criar job');
    }
  };

  const handleCreateRun = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createRun({
        job_id: newRunJobId,
        instance_id: newRunInstanceId,
        repository_id: newRunRepoId,
        status: 'queued',
      });
      setShowCreateRun(false);
      setNewRunJobId('');
      setNewRunInstanceId('');
      setNewRunRepoId('');
      loadRuns();
      setPage('runs');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erro ao criar run');
    }
  };

  const handleCreateRestore = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await createRestoreJob({
        recovery_point_id: newRestorePointId,
        target_name: 'restored-' + newRestorePointId,
        target_project: 'default',
        overwrite: false,
      });
      setShowCreateRestore(false);
      setNewRestorePointId('');
      loadRestores();
      setPage('restores');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Erro ao criar restore');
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
        <NavLink page="jobs" label="Jobs" current={page} onClick={handlePageChange} />
        <NavLink page="runs" label="Runs" current={page} onClick={handlePageChange} />
        <NavLink page="restores" label="Restores" current={page} onClick={handlePageChange} />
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
            {page === 'jobs' && (
              <>
                <JobsList data={jobs} setShowCreateJob={setShowCreateJob} />
                <CreateJobForm show={showCreateJob} onClose={() => setShowCreateJob(false)} onSubmit={handleCreateJob}
                  newName={newJobName} setNewName={setNewJobName}
                  newSource={newJobSource} setNewSource={setNewJobSource}
                  newSourceId={newJobSourceId} setNewSourceId={setNewJobSourceId}
                  newRepoId={newJobRepoId} setNewRepoId={setNewJobRepoId}
                  newPolicyId={newJobPolicyId} setNewPolicyId={setNewJobPolicyId}
                  newPriority={newJobPriority} setNewPriority={setNewJobPriority} />
              </>
            )}
            {page === 'runs' && (
              <>
                <RunsList data={runs} setShowCreateRun={setShowCreateRun} />
                <CreateRunForm show={showCreateRun} onClose={() => setShowCreateRun(false)} onSubmit={handleCreateRun}
                  newJobId={newRunJobId} setNewJobId={setNewRunJobId}
                  newInstanceId={newRunInstanceId} setNewInstanceId={setNewRunInstanceId}
                  newRepoId={newRunRepoId} setNewRepoId={setNewRunRepoId} />
              </>
            )}
            {page === 'restores' && (
              <>
                <RestoresList data={restores} setShowCreateRestore={setShowCreateRestore} />
                <CreateRestoreForm show={showCreateRestore} onClose={() => setShowCreateRestore(false)} onSubmit={handleCreateRestore}
                  newRecoveryPointId={newRestorePointId} setNewRecoveryPointId={setNewRestorePointId} />
              </>
            )}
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

function JobsList({ data, setShowCreateJob }: { data: Job[]; setShowCreateJob: React.Dispatch<React.SetStateAction<boolean>> }) {
  return (
    <div className="main">
      <div className="section-title">Jobs de Backup</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }} onClick={() => setShowCreateJob(true)}>
        Criar Job
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>Nome</th>
            <th>Tipo</th>
            <th>Fonte</th>
            <th>Repositório</th>
            <th>Política</th>
            <th>Prioridade</th>
            <th>Status</th>
          </tr>
        </thead>
        <tbody>
          {data.map((j) => (
            <tr key={j.id}>
              <td>{j.name}</td>
              <td>{j.source_type}</td>
              <td>{j.source_id}</td>
              <td>{j.repository_id}</td>
              <td>{j.policy_id}</td>
              <td>{j.priority}</td>
              <td>{j.status}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function RunsList({ data, setShowCreateRun }: { data: Run[]; setShowCreateRun: React.Dispatch<React.SetStateAction<boolean>> }) {
  return (
    <div className="main">
      <div className="section-title">Runs de Backup</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }} onClick={() => setShowCreateRun(true)}>
        Criar Run
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>Job</th>
            <th>Instância</th>
            <th>Repositório</th>
            <th>Status</th>
            <th>Bytes Lidos</th>
            <th>Bytes Escritos</th>
            <th>Duração</th>
          </tr>
        </thead>
        <tbody>
          {data.map((r) => (
            <tr key={r.id}>
              <td>{r.job_id}</td>
              <td>{r.instance_id}</td>
              <td>{r.repository_id}</td>
              <td>
                <span className={`badge ${r.status === 'success' ? 'badge-success' : r.status === 'failed' ? 'badge-danger' : 'badge-warning'}`}>
                  {r.status}
                </span>
              </td>
              <td>{formatBytes(r.bytes_read)}</td>
              <td>{formatBytes(r.bytes_written)}</td>
              <td>{r.duration_seconds ? r.duration_seconds + 's' : '—'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function RestoresList({ data, setShowCreateRestore }: { data: RestoreJob[]; setShowCreateRestore: React.Dispatch<React.SetStateAction<boolean>> }) {
  return (
    <div className="main">
      <div className="section-title">Restores</div>
      <button className="btn btn-primary" style={{ marginBottom: '16px' }} onClick={() => setShowCreateRestore(true)}>
        Criar Restore
      </button>
      <table className="table">
        <thead>
          <tr>
            <th>Recovery Point</th>
            <th>Alvo</th>
            <th>Projeto</th>
            <th>Status</th>
            <th>Início</th>
          </tr>
        </thead>
        <tbody>
          {data.map((rj) => (
            <tr key={rj.id}>
              <td>{rj.recovery_point_id}</td>
              <td>{rj.target_name}</td>
              <td>{rj.target_project}</td>
              <td>
                <span className={`badge ${rj.status === 'completed' ? 'badge-success' : rj.status === 'failed' ? 'badge-danger' : 'badge-warning'}`}>
                  {rj.status}
                </span>
              </td>
              <td>{rj.started_at}</td>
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

function CreateJobForm({ show, onClose, onSubmit, newName, setNewName, newSource, setNewSource, newSourceId, setNewSourceId, newRepoId, setNewRepoId, newPolicyId, setNewPolicyId, newPriority, setNewPriority }: {
  show: boolean; onClose: () => void; onSubmit: (e: React.FormEvent) => void;
  newName: string; setNewName: (s: string) => void;
  newSource: string; setNewSource: (s: string) => void;
  newSourceId: string; setNewSourceId: (s: string) => void;
  newRepoId: string; setNewRepoId: (s: string) => void;
  newPolicyId: string; setNewPolicyId: (s: string) => void;
  newPriority: string; setNewPriority: (s: string) => void;
}) {
  if (!show) return null;
  return (
    <div className="main">
      <div className="card">
        <div className="card-title">Criar Job de Backup</div>
        <form onSubmit={onSubmit}>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Nome</label>
            <input className="input" value={newName} onChange={(e) => setNewName(e.target.value)} placeholder="nome-do-job" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Tipo de Fonte</label>
            <select className="input" value={newSource} onChange={(e) => setNewSource(e.target.value)}>
              <option value="instance">Instância</option>
              <option value="all">Todas as Instâncias</option>
              <option value="group">Grupo</option>
            </select>
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>ID da Fonte</label>
            <input className="input" value={newSourceId} onChange={(e) => setNewSourceId(e.target.value)} placeholder="ID da fonte" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Repositório</label>
            <input className="input" value={newRepoId} onChange={(e) => setNewRepoId(e.target.value)} placeholder="ID do repositório" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Política</label>
            <input className="input" value={newPolicyId} onChange={(e) => setNewPolicyId(e.target.value)} placeholder="ID da política" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Prioridade</label>
            <input className="input" type="number" value={newPriority} onChange={(e) => setNewPriority(e.target.value)} placeholder="5" />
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

function CreateRunForm({ show, onClose, onSubmit, newJobId, setNewJobId, newInstanceId, setNewInstanceId, newRepoId, setNewRepoId }: {
  show: boolean; onClose: () => void; onSubmit: (e: React.FormEvent) => void;
  newJobId: string; setNewJobId: (s: string) => void;
  newInstanceId: string; setNewInstanceId: (s: string) => void;
  newRepoId: string; setNewRepoId: (s: string) => void;
}) {
  if (!show) return null;
  return (
    <div className="main">
      <div className="card">
        <div className="card-title">Criar Run de Backup</div>
        <form onSubmit={onSubmit}>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Job ID</label>
            <input className="input" value={newJobId} onChange={(e) => setNewJobId(e.target.value)} placeholder="ID do job" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Instância</label>
            <input className="input" value={newInstanceId} onChange={(e) => setNewInstanceId(e.target.value)} placeholder="vm-01" />
          </div>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Repositório</label>
            <input className="input" value={newRepoId} onChange={(e) => setNewRepoId(e.target.value)} placeholder="ID do repositório" />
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

function CreateRestoreForm({ show, onClose, onSubmit, newRecoveryPointId, setNewRecoveryPointId }: {
  show: boolean; onClose: () => void; onSubmit: (e: React.FormEvent) => void;
  newRecoveryPointId: string; setNewRecoveryPointId: (s: string) => void;
}) {
  if (!show) return null;
  return (
    <div className="main">
      <div className="card">
        <div className="card-title">Criar Restore</div>
        <form onSubmit={onSubmit}>
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '4px', fontSize: '13px', color: '#94a3b8' }}>Recovery Point ID</label>
            <input className="input" value={newRecoveryPointId} onChange={(e) => setNewRecoveryPointId(e.target.value)} placeholder="ID do recovery point" />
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
import { useState, useEffect } from 'react';
import { Overview } from './services/api';

function OverviewPage() {
  const [data, setData] = useState<Overview | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetch('/api/v1/overview')
      .then((r) => {
        if (!r.ok) throw new Error('overview failed');
        return r.json();
      })
      .then((json) => {
        setData(json);
        setLoading(false);
      })
      .catch((e) => {
        setError(e.message);
        setLoading(false);
      });
  }, []);

  if (loading) return <div className="main"><div className="spinner"></div></div>;
  if (error) return <div className="main"><div className="alert alert-error">{error}</div></div>;
  if (!data) return <div className="main">Sem dados</div>;

  return (
    <div className="main">
      <div className="section-title">Visão Geral</div>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: 16 }}>
        <StatCard title="Políticas" value={data.policies} sub={data.policies_active + ' ativas'} />
        <StatCard title="Recovery Points" value={data.recovery_points} sub={data.running + ' em execução'} />
        <StatCard title="Total Bytes" value={formatBytes(data.total_bytes)} />
        <StatCard title="Último RP" value={data.last_recovery_point || '—'} />
      </div>
      <div style={{ marginTop: 24 }} className="alert alert-info">
        OpenDPP — Open Data Protection Platform. API v0.1.0-dev. Contrato congelado.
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

export default function App() {
  return (
    <div style={{ minHeight: '100vh', backgroundColor: '#0f172a', color: '#f8fafc' }}>
      <header style={{ padding: '16px 24px', borderBottom: '1px solid #334155', backgroundColor: '#0f172a' }}>
        <h1 style={{ fontSize: '18px', fontWeight: 700, display: 'flex', alignItems: 'center', gap: '10px' }}>
          OpenDPP
          <span style={{ fontSize: '12px', color: '#94a3b8', fontWeight: 400, marginLeft: '6px' }}>Open Data Protection Platform</span>
        </h1>
      </header>
      <nav style={{ display: 'flex', gap: '8px', marginBottom: '24px', borderBottom: '1px solid #334155', paddingBottom: '12px' }}>
        <a href="#" style={{ padding: '8px 16px', borderRadius: '6px', fontSize: '14px', fontWeight: 500, color: '#2563eb', border: '1px solid #2563eb', backgroundColor: 'rgba(37, 99, 235, 0.1)' }}>Overview</a>
        <a href="#" style={{ padding: '8px 16px', borderRadius: '6px', fontSize: '14px', fontWeight: 500, color: '#94a3b8', border: '1px solid transparent' }}>Policies</a>
        <a href="#" style={{ padding: '8px 16px', borderRadius: '6px', fontSize: '14px', fontWeight: 500, color: '#94a3b8', border: '1px solid transparent' }}>Repositories</a>
        <a href="#" style={{ padding: '8px 16px', borderRadius: '6px', fontSize: '14px', fontWeight: 500, color: '#94a3b8', border: '1px solid transparent' }}>Recovery Points</a>
      </nav>
      <main style={{ padding: '24px', maxWidth: '1400px', margin: '0 auto' }}>
        <OverviewPage />
      </main>
    </div>
  );
}
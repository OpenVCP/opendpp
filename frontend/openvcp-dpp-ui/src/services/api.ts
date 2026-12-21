const API_BASE = '/api/v1';

async function request(path: string, opts: RequestInit = {}): Promise<Response> {
  const res = await fetch(`${API_BASE}${path}`, {
    headers: {
      'Content-Type': 'application/json',
      ...opts.headers,
    },
    ...opts,
  });
  return res;
}

export async function get<T>(path: string): Promise<T> {
  const res = await request(path);
  if (!res.ok) throw new Error(`GET ${path} failed: ${res.status}`);
  return res.json();
}

export async function post<T>(path: string, body?: unknown): Promise<T> {
  const res = await request(path, {
    method: 'POST',
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
  return res.json();
}

export async function del(path: string): Promise<void> {
  const res = await request(path, { method: 'DELETE' });
  if (!res.ok) throw new Error(`DELETE ${path} failed: ${res.status}`);
}

export async function createRepository(body: Partial<Repository>): Promise<Repository> {
  const res = await post('/repositories', body);
  return res as Repository;
}

export async function createPolicy(body: Partial<Policy>): Promise<Policy> {
  const res = await post('/policies', body);
  return res as Policy;
}

export interface Repository {
  id: string;
  name: string;
  description?: string;
  type: string;
  endpoint?: string;
  path: string;
  capacity?: number;
  free_space?: number;
  encryption: boolean;
  compression: boolean;
  immutable: boolean;
  status: string;
  created_at: string;
  updated_at: string;
}

export interface Policy {
  id: string;
  name: string;
  description?: string;
  target_type: string;
  target?: string;
  project: string;
  interval_minutes: number;
  cron?: string;
  retention_count: number;
  enabled: boolean;
  status: string;
  last_status?: string;
  last_error?: string;
  last_run_at?: string;
  created_at: string;
  updated_at: string;
}

export interface RecoveryPoint {
  id: string;
  policy_id: string;
  instance_name: string;
  project: string;
  repository_id: string;
  archive_path?: string;
  archive_size: number;
  status: string;
  error?: string;
  snapshot_name?: string;
  image_fingerprint?: string;
  created_at: string;
  completed_at?: string;
}

export interface Overview {
  policies: number;
  policies_active: number;
  recovery_points: number;
  running: number;
  total_bytes: number;
  last_recovery_point?: string;
  store?: {
    path: string;
    type: string;
    status: string;
    capacity: number;
    free_space: number;
    archives: number;
    backup_bytes: number;
  };
}
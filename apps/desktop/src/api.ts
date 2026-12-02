import { invoke, isTauri } from '@tauri-apps/api/core';
import type { Api } from './types';
import { translate } from './i18n';
import { zhCN } from './i18n.catalog.zh-CN';
import { en } from './i18n.catalog.en';

// Transport-level failures and package-activity labels are user-visible App
// text. They resolve through the same catalog system without importing the
// provider (which would create a cycle): the resolved locale is read from the
// document element set by LanguageProvider.
const catalogs = { 'zh-CN': zhCN, en } as const;
function activeLocale(): 'zh-CN' | 'en' {
  return document.documentElement.lang === 'en' ? 'en' : 'zh-CN';
}
function tr(key: string): string {
  return translate(catalogs, activeLocale(), key);
}

export const transport = isTauri() ? 'native' : import.meta.env.MODE === 'fixture' ? 'synthetic' : 'unavailable';
export type RequestDiagnostic = {
  stage: 'local' | 'ssh' | 'runner' | 'response'; reason: string; summary: string;
  next_steps: string[]; command?: string; exit_code?: number; stderr_excerpt?: string;
  stderr_truncated?: boolean; submission_uncertain: boolean;
  alias?: string; install_id?: string;
};
export class RequestError extends Error {
  constructor(public code: string, message: string, public diagnostic?: RequestDiagnostic, public reason?: string) { super(message); }
}
export function remoteOutputLimited(error:unknown): boolean {
  return error instanceof RequestError && error.diagnostic?.reason === 'output_limit';
}
export type Envelope<T> = { ok: true; data: T } | { ok: false; error: { code: string; message: string; diagnostic?: RequestDiagnostic; reason?: string } };
async function send<C extends keyof Api>(command: C, fields: Api[C]['request']): Promise<Api[C]['response']> {
  const payload = { command, ...fields };
  let envelope: Envelope<Api[C]['response']>;
  if (transport === 'native') {
    envelope = await invoke('request', { payload });
  } else if (transport === 'synthetic') {
    try {
      const response = await fetch('/__lintel_fixture/request', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
      const result = await response.json() as Envelope<Api[C]['response']>;
      const validFailure = result?.ok === false && typeof result.error?.code === 'string' && typeof result.error.message === 'string';
      if (!validFailure && !(response.ok && result?.ok === true && 'data' in result)) throw new Error();
      envelope = result;
    } catch {
      throw new RequestError('BRIDGE_UNAVAILABLE', tr('api.bridgeUnavailable'));
    }
  } else {
    throw new RequestError('NATIVE_REQUIRED', tr('api.nativeRequired'));
  }
  if (!envelope.ok) throw new RequestError(envelope.error.code, envelope.error.message, envelope.error.diagnostic, envelope.error.reason);
  return envelope.data;
}

// Serialize local discovery, reconciliation, writes and work-package reads.
// The explicitly independent snapshots below already have a Core lock fallback.
let coreQueue: Promise<unknown> = Promise.resolve();
// Only finite operation names and host labels leave the transport closure.
// Paths, passphrases, request fields and decoded content never enter this store.
const packageLabels: Partial<Record<keyof Api, string>> = {
  archive_inspect: 'package.archiveInspect', session_read: 'package.sessionRead',
  plan_import: 'package.planImport', plan_resume: 'package.planResume',
};
type QueueItem = { id: number; hostAlias: string | null; command: keyof Api; running: boolean; queue: object };
// `labelKey` is a finite catalog key, translated at render so a language
// switch relabels in-flight activity (no paths, commands or content here).
export type PackageActivity = { id: number; hostAlias: string | null; labelKey: string; running: boolean; waiting: number };
const localQueue = {};
let nextActivityId = 0;
const queueItems = new Map<number, QueueItem>();
const activityListeners = new Set<() => void>();
let activitySnapshot: PackageActivity[] = [];
function publishActivity() {
  activitySnapshot = [...queueItems.values()].filter(item => packageLabels[item.command]).map(item => ({
    id: item.id, hostAlias: item.hostAlias, labelKey: packageLabels[item.command]!, running: item.running,
    waiting: [...queueItems.values()].filter(other => other.queue === item.queue && other.id > item.id).length,
  }));
  activityListeners.forEach(listener => listener());
}
export function subscribePackageActivity(listener: () => void) {
  activityListeners.add(listener); return () => { activityListeners.delete(listener); };
}
export function getPackageActivity() { return activitySnapshot; }
function queued<C extends keyof Api>(queue: Promise<unknown>, owner: object, hostAlias: string | null, command: C, action: () => Promise<Api[C]['response']>) {
  const item: QueueItem = { id: ++nextActivityId, hostAlias, command, running: false, queue: owner };
  queueItems.set(item.id, item); publishActivity();
  return queue.then(async () => {
    item.running = true; publishActivity();
    try { return await action(); }
    finally { queueItems.delete(item.id); publishActivity(); }
  });
}
export function request<C extends keyof Api>(command: C, fields: Api[C]['request']): Promise<Api[C]['response']> {
  // context creates no state. The bounded history readers can read an atomic
  // snapshot while the writer owns operation.lock. A full job lookup can
  // reconcile an original receipt and therefore stays serialized.
  if (command === 'context' || command === 'jobs_page' || command === 'job_detail_page') return send(command, fields);
  const result = queued(coreQueue, localQueue, null, command, () => send(command, fields));
  coreQueue = result.catch(() => undefined);
  return result;
}

// Remote calls share the same typed product contract and retain their host scope.
export function requester(alias: string | null): typeof request {
  if (!alias) return request;
  let remoteQueue: Promise<unknown> = Promise.resolve();
  const owner = {};
  return <C extends keyof Api>(command: C, fields: Api[C]['request']): Promise<Api[C]['response']> => {
    const result = queued(remoteQueue, owner, alias, command, async () => {
      // Remote resume asks for the package secret in its real PTY. The App's
      // ephemeral secret is used only by the separately approved read/preview.
      const remoteFields = command === 'resume_request'
        ? Object.fromEntries(Object.entries(fields).filter(([key]) => key !== 'archive_passphrase'))
        : fields;
      const payload = command === 'execute' || command === 'launch' || command === 'launch_request' || command === 'resume_request' || command === 'launch_query' || command === 'launches' ? { op:command, alias, ...remoteFields } : { op:'request', alias, request:{command,...remoteFields} };
      const envelope = await invoke<Envelope<Api[C]['response']>>('remote_request', {payload});
      if (!envelope.ok) throw new RequestError(envelope.error.code,envelope.error.message,envelope.error.diagnostic,envelope.error.reason);
      return envelope.data;
    });
    remoteQueue = result.catch(() => undefined);
    return result;
  };
}

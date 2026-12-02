import { defineConfig, type Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import { spawn, execFileSync } from 'node:child_process';
import type { ServerResponse } from 'node:http';
import path from 'node:path';
import { tmpdir } from 'node:os';
import { existsSync, readdirSync, realpathSync, readFileSync } from 'node:fs';

function buildInfo() {
  const version = process.env.LINTEL_APP_VERSION ?? JSON.parse(readFileSync(new URL('./src-tauri/tauri.conf.json', import.meta.url), 'utf8')).version;
  try {
    const revision = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
    const dirty = !!execFileSync('git', ['status', '--porcelain', '--untracked-files=normal'], { encoding: 'utf8' }).trim();
    return { version, docs_revision: dirty ? 'unknown' : revision, source_dirty: dirty };
  } catch { return { version, docs_revision: 'unknown', source_dirty: true }; }
}
const fixturePort = Number(process.env.LINTEL_FIXTURE_PORT ?? '1420');
function fixtureFailure(res: ServerResponse, status: number, code: string, message: string) {
  res.statusCode = status;
  res.setHeader('Content-Type', 'application/json');
  res.end(JSON.stringify({ ok: false, error: { code, message } }));
}

function fixtureBridge(): Plugin {
  const fixture = process.env.LINTEL_FIXTURE_ROOT;
  const runner = path.resolve('../../target/debug/lintel');
  if (!fixture || !path.resolve(fixture).startsWith(path.join(tmpdir(), 'lintel-ui-fixture-'))) {
    throw new Error('Fixture mode must be started through npm run dev:synthetic.');
  }
  const allowed = new Set(['discover', 'register', 'create_environment', 'inspect', 'inspect_components', 'config_inspect', 'config_read', 'plan_config_edit', 'plan_config_apply', 'config_restore_inspect', 'plan_config_restore', 'plan_client_workflow', 'residue_inventory', 'identity_inspect', 'plan_identity_reset', 'residue_archive_inspect', 'plan_residue_restore', 'snapshot_accept', 'snapshot_save', 'snapshot_list', 'snapshot_compare', 'env_compare', 'telemetry_catalog', 'work_preflight', 'work_inventory', 'plan_policy', 'plan_reset', 'plan_archive', 'plan_preserve', 'plan_show', 'plan_restore', 'execute', 'jobs', 'jobs_page', 'job_detail_page', 'job', 'drift', 'accept_drift', 'export_support', 'archive_inspect', 'archive_read', 'plan_import', 'cleanup_inspect', 'auth_inventory', 'auth_verify', 'plan_cleanup', 'reactivate_environment', 'context', 'session_read', 'plan_launch', 'plan_resume', 'launches', 'launch_query']);
  return {
    name: 'lintel-explicit-synthetic-bridge',
    configureServer(server) {
      server.middlewares.use('/__lintel_fixture/request', (req, res) => {
        const origin = req.headers.origin;
        if (req.method !== 'POST' || origin !== `http://127.0.0.1:${fixturePort}` || req.headers.host !== `127.0.0.1:${fixturePort}` || req.headers['content-type'] !== 'application/json' || !['127.0.0.1', '::ffff:127.0.0.1'].includes(req.socket.remoteAddress ?? '')) {
          res.statusCode = 403; res.end('Local fixture access only'); return;
        }
        let body = '';
        req.on('data', chunk => { body += chunk; if (Buffer.byteLength(body) > 2*1024*1024) req.destroy(); });
        req.on('end', () => {
          let payload: Record<string, unknown>;
          try {
            payload = JSON.parse(body);
            if (!payload || Array.isArray(payload) || typeof payload !== 'object') throw new Error();
          } catch {
            return fixtureFailure(res, 400, 'invalid_request', '需要 JSON 对象。');
          }
          const command = typeof payload.command === 'string' ? payload.command : '';
          if (['launch', 'launch_request', 'resume_request'].includes(command)) {
            return fixtureFailure(res, 400, 'FIXTURE_NATIVE_LAUNCH', '合成预览只支持查看启动计划和记录。');
          }
          if (command === 'auth_probe' || (command === 'auth_verify' && payload.observe_runtime === true)
              || (command === 'plan_cleanup' && (payload.verify_auth_status === true || payload.official_logout === true))) {
            return fixtureFailure(res, 400, 'FIXTURE_AUTH_RUNTIME', '合成预览只支持静态认证检查。');
          }
          if (!allowed.has(command)) {
            return fixtureFailure(res, 400, 'FIXTURE_UNSUPPORTED_OPERATION', '测试空间不支持该操作。');
          }
          // Registration stays inside this synthetic home even though the UI
          // accepts arbitrary paths in the real native application.
          const home = path.join(fixture, 'home');
          if (payload.command === 'register' && (typeof payload.root !== 'string' || !path.resolve(payload.root).startsWith(home + path.sep))) {
            res.setHeader('Content-Type', 'application/json'); res.end(JSON.stringify({ ok: false, error: { code: 'FIXTURE_SCOPE', message: '合成预览只能登记此临时测试目录中的环境。真实路径请使用桌面应用。' } })); return;
          }
          for (const key of ['output_path', 'archive_path', 'project_cwd', 'other_project_cwd', 'config_path']) {
            if (payload[key] !== undefined && (typeof payload[key] !== 'string' || ![home, realpathSync(home)].some(base => path.resolve(String(payload[key])).startsWith(base + path.sep)))) {
              res.setHeader('Content-Type', 'application/json'); res.end(JSON.stringify({ ok: false, error: { code: 'FIXTURE_SCOPE', message: '测试空间只允许读取或另存此合成 home 内的工作包。' } })); return;
            }
          }
          for (const key of ['residue_paths', 'identity_backup_paths', 'extra_roots']) {
            const paths=payload[key];
            if (paths!==undefined && (!Array.isArray(paths) || paths.some(value=>typeof value!=='string'||![home,realpathSync(home)].some(base=>path.resolve(value).startsWith(base+path.sep))))) {
              res.setHeader('Content-Type','application/json');res.end(JSON.stringify({ok:false,error:{code:'FIXTURE_SCOPE',message:'只能选择当前合成 home 内的准确文件或目录。'}}));return;
            }
          }
          const child = spawn(runner, ['request'], { env: { PATH: path.join(home, '.local/bin'), LANG: process.env.LANG ?? 'C', TMPDIR: fixture, HOME: home, LINTEL_TEST_HOME: home, LINTEL_STATE_DIR: path.join(fixture, 'state') }, stdio: ['pipe', 'pipe', 'ignore'] });
          let output = '';
          child.stdout.on('data', value => output += value);
          const runnerFailure = (status: number) => {
            if (!res.writableEnded) fixtureFailure(res, status, 'FIXTURE_RUNNER_UNAVAILABLE', '无法读取合成 CLI 的响应，请构建当前分支的 runner 后重试。');
          };
          child.on('error', () => runnerFailure(503));
          child.stdin.on('error', () => runnerFailure(502));
          child.on('close', (code) => {
            if (res.writableEnded) return;
            try {
              const envelope = JSON.parse(output);
              // The real CLI exits 1 for a product error and still returns an envelope.
              if ((code !== 0 || envelope?.ok !== true) && (code !== 1 || envelope?.ok !== false)) return runnerFailure(502);
              res.setHeader('Content-Type', 'application/json');
              res.end(output);
            } catch {
              runnerFailure(502);
            }
          });
          child.stdin.end(JSON.stringify(payload) + '\n');
        });
      });
    },
  };
}
const localFontDirectory = path.resolve('public/local-fonts');
const localFontUrls = existsSync(localFontDirectory) ? readdirSync(localFontDirectory).filter(file => /^Anthropic(Sans|Serif|Mono)-(Roman|Italic)\.woff2$/.test(file)).map(file => `/local-fonts/${file}`) : [];
export default defineConfig(({ command, mode }) => {
  // public/ currently contains only optional operator-supplied fonts. Ordinary
  // candidate builds must not carry those local assets into someone else's App.
  const localAssets = command === 'serve' || mode === 'local-candidate';
  return { envDir: mode === 'fixture' ? false : undefined, define: { __LINTEL_BUILD__: JSON.stringify(buildInfo()), __LINTEL_LOCAL_FONTS__: JSON.stringify(localAssets ? localFontUrls : []) }, publicDir: localAssets ? 'public' : false, build: { license: { fileName: 'THIRD_PARTY_FRONTEND.md' } }, plugins: [react(), ...(mode === 'fixture' ? [fixtureBridge()] : [])], server: { host: '127.0.0.1', port: fixturePort, strictPort: true }, clearScreen: false };
});

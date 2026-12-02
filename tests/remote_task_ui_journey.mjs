// Built App recovery journey. Invoke, SSH and durable registry are synthetic;
// registry lives in this harness across App reloads. Real PAM/SSH lifetime
// evidence belongs to linux_vm_journey.py, not this rendered UI check.
import assert from 'node:assert/strict';
import {execFileSync, spawn} from 'node:child_process';
import {mkdir, writeFile} from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {stripVTControlCharacters} from 'node:util';

const repo=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const desktop=path.join(repo,'apps/desktop');
const {chromium}=await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE || path.join(repo,'extensions/browser/node_modules/playwright/index.mjs')).href);
const capabilities = JSON.parse(execFileSync(path.join(repo, 'target/debug/lintel'), ['capabilities', '--json'], { encoding: 'utf8' }));
assert.equal(capabilities.ok, true);
const alias='synthetic-writing-server';
const otherAlias='synthetic-other-server';
const local={id:'11111111-1111-4111-8111-111111111111',name:'Synthetic local workspace',host:'local',surface:'claude-code',root:'/synthetic/local',executable:null,ownership:'registered',status:'discovered'};
const remote={...local,id:'22222222-2222-4222-8222-222222222222',name:'Synthetic remote workspace',host:alias,root:'/synthetic/remote',executable:'/synthetic/bin/claude'};
const otherRemote={...remote,id:'66666666-6666-4666-8666-666666666666',host:otherAlias,root:'/synthetic/other'};
const original='33333333-3333-4333-8333-333333333333',restoreId='44444444-4444-4444-8444-444444444444';
const launchId='55555555-5555-4555-8555-555555555555';
const launches=[{alias,request_id:launchId,status:'launch_attempt',mode:'interactive',runner_digest:'c'.repeat(64),binding_resolution:'original_launch_record'}];
const executionContext={product:'Lintel',version:'0.1.0',protocol:1,platform:'macos',architecture:'aarch64',user:{uid:1000,euid:1000,home:'/synthetic/home'},state:{source:'LINTEL_STATE_DIR',path:'/synthetic/state',exists:true},config_home:{path:'/synthetic/home/.claude',exists:false},executable:'/synthetic/bin/lintel',initialized:false};
const calls=[],receipts=[],tasks=[],installations=[];
let recordErrors=[
  {kind:'installation',alias,id:'install-666666666666666666666666',code:'local_record_invalid'},
  {kind:'task',alias:null,id:null,code:'local_state_unavailable'},
];
const installation={install_id:'synthetic-install',alias,probe:{os:'Linux',architecture:'x86_64',uid:'1000'},bundle:{version:'0.1.0',target:'x86_64-unknown-linux-musl',bytes:1024,sha256:'b'.repeat(64)},destination:'$HOME/.local/share/lintel/runners/'+ 'b'.repeat(64) +'/lintel',approval:'synthetic-install-approval',status:'previewed',effects:['Synthetic frozen approval']};let removed=false,conflict=false;
let heldDiscover,heldJob,discoverRequested=false,jobRequested=false;
let pendingAdmission=null,admissionQueried=false;
function plan(restore=false){return {id:restore?restoreId:original,hash:restore?'synthetic-restore-approval':'synthetic-policy-approval',environment_id:remote.id,title:restore?'恢复原任务配置':'减少外发',changes:[],preserves:['后续编辑与邻居环境'],warnings:[],actions:[{id:'settings',label:restore?'恢复本任务原值':'写入当前环境设置',reversible:!restore}],created_at:new Date().toISOString(),status:'planned'};}
const ok=data=>({ok:true,data});
async function invoke(command,args){
  const p=args.payload;calls.push({command,...p});
  if(command==='inspect_cli')return ok({executable:args.executable,version:{version:'0.1.0',protocol:1,platform:'macos',architecture:'aarch64'},context:executionContext,capabilities:capabilities.data,candidate:{status:'unknown'},checked_at:Date.now()});
  if(command==='remote_request'){
    switch(p.op){
      case 'hosts':return ok({hosts:removed?[{alias:otherAlias}]:[{alias},{alias:otherAlias}],tasks,installations,launches,records_complete:recordErrors.length===0,record_errors:recordErrors});
      case 'aliases':return ok({aliases:[alias,otherAlias],coverage:'Synthetic SSH inventory; no real connection'});
      case 'prepare_runner':return ok({...installation});
      case 'install_runner':
        installations.push({...installation,install_id:'original-install',status:'needs_reconciliation'});
        return {ok:false,error:{code:'install_reconciliation_required',message:'Synthetic original install still needs reconciliation',diagnostic:{stage:'local',reason:'install_reconciliation_required',summary:'先核对原安装',next_steps:['查询原安装，保留现有版本绑定。'],submission_uncertain:false,alias,install_id:'original-install'}}};
      case 'query_install':assert.equal(p.install_id,'original-install');installations[0]={...installations[0],status:'superseded'};return ok({...installations[0]});
      case 'connect':assert.ok([alias,otherAlias].includes(p.alias));return ok({status:'connected'});
      case 'remove_host':removed=true;return ok({status:'removed'});
      case 'reconnect':
        assert.equal(p.alias,alias);assert.equal(p.plan_id,original);
        if(pendingAdmission){
          // The local intent already exists, but the runner has not durably
          // accepted yet. Production wraps its job_not_found as reconciliation.
          if(!admissionQueried){admissionQueried=true;return {ok:false,error:{code:'reconciliation_required',message:'Synthetic job_not_found: original submission is still being admitted; query the original ID only.'}};}
          receipts.push(pendingAdmission);tasks.find(task=>task.plan_id===original).status=pendingAdmission.status;pendingAdmission=null;
        }
        return ok(await core({command:'job',job_id:p.plan_id},true));
      case 'launch_query':assert.equal(p.alias,alias);assert.equal(p.request_id,launchId);return ok({...launches[0],root:remote.root,project_cwd:'/synthetic/project',message:'Synthetic original launch remains query-only'});
      case 'request':assert.ok([alias,otherAlias].includes(p.alias));return ok(await core(p.request,true,p.alias));
      case 'execute':{
        assert.equal(p.alias,alias);const receipt=await core({...p,command:'execute'},true);
        return p.plan_id===original?{ok:false,error:{code:'submission_uncertain',message:'Synthetic ACK timeout before durable acceptance'}}:ok(receipt);
      }
      default:throw new Error('unexpected remote operation: '+p.op);
    }
  }
  assert.equal(command,'request');return ok(await core(p,false));
}
async function core(p,isRemote,selectedAlias=alias){
  const environment=isRemote?(selectedAlias===otherAlias?otherRemote:remote):local;
  switch(p.command){
    case 'context':return executionContext;
    case 'launches':return {launches:[]};
    case 'discover':
      if(isRemote && heldDiscover){discoverRequested=true;await heldDiscover.promise;}
      return {environments:[environment],capabilities:[]};
    case 'jobs_page':return {jobs:(isRemote?receipts:[]).map(r=>({...r,updated_at_ns:'1760000000000000000'})),record_errors:[],digest:'a'.repeat(64),next_offset:null,scan_complete:true};
    case 'job_detail_page':return {job_id:p.job_id,section:p.section,items:[{...receipts.find(r=>r.id===p.job_id)}],digest:'a'.repeat(64),next_offset:null};
    case 'jobs':return {jobs:isRemote?receipts.map(r=>({...r})):[]};
    case 'inspect':return {environment,settings:[],assets:[],warnings:[]};
    case 'plan_policy':assert.ok(isRemote);return plan();
    case 'plan_launch':
      assert.ok(isRemote);assert.equal(selectedAlias,alias);assert.equal(p.environment_id,remote.id);
      return {...plan(),launch_request:{id:launchId,config_root:remote.root,project_cwd:p.project_cwd,executable:remote.executable,client_version:'synthetic'}};
    case 'execute':{
      assert.ok(isRemote);const restore=p.plan_id===restoreId;
      assert.equal(p.approval,plan(restore).hash);assert.ok(!tasks.some(task=>task.plan_id===p.plan_id),'duplicate submission, including before durable acceptance');
      const receipt={id:p.plan_id,plan_id:p.plan_id,environment_id:remote.id,title:plan(restore).title,status:restore?'completed':'accepted',created_at:new Date().toISOString(),restorable:false,warnings:[],execution:{mode:'setsid',manager:null,unit:null,continuation:'Synthetic host: logout continuation unverified; reboot interrupts',limitation:'Synthetic existing user manager has no linger',reboot_survival:false},steps:restore?[{id:'settings',label:'恢复本任务原值',status:'completed',message:'Synthetic original values restored; external edits preserved'}]:[]};
      tasks.push({alias,plan_id:p.plan_id,lookup_id:p.plan_id,status:restore?receipt.status:'submission_unknown'});
      if(restore)receipts.push(receipt);else pendingAdmission=receipt;
      return {...receipt};
    }
    case 'job':
      if(heldJob){jobRequested=true;await heldJob.promise;}
      assert.ok(isRemote);return {...receipts.find(r=>r.id===p.job_id)};
    case 'plan_restore':
      assert.ok(isRemote);assert.equal(p.job_id,original);
      if(conflict)throw new Error('Synthetic external edit conflict; later values preserved');
      return plan(true);
    default:throw new Error('unexpected core operation: '+p.command);
  }
}
function hold(){let release;const promise=new Promise(resolve=>{release=resolve;});return {promise,release};}
const report={fixture:'synthetic SSH/invoke/registry surviving App reload',runtime:'built App in isolated headless Chromium; not native WebKit or real SSH',checks:[],passed:false};
const preview=spawn(process.execPath,[path.join(desktop,'node_modules/vite/bin/vite.js'),'preview','--host','127.0.0.1','--port','0','--strictPort'],{cwd:desktop,stdio:['ignore','pipe','pipe']});
let browser;
try{
  const url=await new Promise((resolve,reject)=>{
    let output='';const timer=setTimeout(()=>reject(new Error('preview timeout: '+stripVTControlCharacters(output))),15000);
    preview.once('error',error=>{clearTimeout(timer);reject(error);});preview.once('exit',code=>{clearTimeout(timer);reject(new Error('preview exited '+code));});
    for(const stream of [preview.stdout,preview.stderr])stream.on('data',chunk=>{output+=chunk;const match=stripVTControlCharacters(output).match(/http:\/\/127\.0\.0\.1:\d+\//);if(match){clearTimeout(timer);resolve(match[0]);}});
  });
  browser=await chromium.launch({headless:true});report.browser=browser.version();report.url=url;
  const page=await browser.newPage({viewport:{width:1120,height:760}});page.setDefaultTimeout(10000);
  const errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.exposeFunction('syntheticInvoke',invoke);
  await page.addInitScript(()=>{try{localStorage.setItem('lintel.language','zh-CN')}catch{};window.__LANG_PRESENT=(cmd)=>cmd==='app_preferred_languages'?['zh-CN']:null;window.isTauri=true;window.__remoteDiscoverResponses=0;window.__TAURI_INTERNALS__={invoke:(command,args)=>command==='app_set_language'||command==='app_preferred_languages'?window.__LANG_PRESENT(command,args):window.syntheticInvoke(command,args).then(response=>{if(command==='remote_request'&&args?.payload?.request?.command==='discover')window.__remoteDiscoverResponses++;return response;})};});
  await page.goto(url);await page.getByRole('button',{name:'本机',exact:true}).click();
  const dialog=page.getByRole('dialog');
  await dialog.getByText('部分远程记录无法读取',{exact:true}).waitFor();
  await dialog.getByText('当前没有可读取的远程任务；上面的读取问题不表示任务未发生。',{exact:true}).waitFor();
  assert.equal(await dialog.getByText('还没有从桌面提交的远程任务。连接中断后，可在这里查询原任务。',{exact:true}).count(),0);
  const recordDetails=dialog.locator('.remote-record-errors summary');
  await recordDetails.focus();await page.keyboard.press('Enter');
  await dialog.locator('.remote-record-errors').getByText('install-666666666666666666666666',{exact:true}).waitFor();
  await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
  await page.getByRole('combobox',{name:'界面语言',exact:true}).selectOption('en');
  await page.locator('.host-switch').click();
  await dialog.getByText('Some remote records could not be read',{exact:true}).waitFor();
  await dialog.getByText('No remote tasks could be read. The record errors above do not mean the tasks never happened.',{exact:true}).waitFor();
  await page.setViewportSize({width:900,height:640});
  assert.equal(await dialog.evaluate(element=>element.scrollWidth>element.clientWidth),false);
  if(process.env.LINTEL_REMOTE_TASK_UI_ARTIFACTS){await mkdir(process.env.LINTEL_REMOTE_TASK_UI_ARTIFACTS,{recursive:true});await page.screenshot({path:path.join(process.env.LINTEL_REMOTE_TASK_UI_ARTIFACTS,'remote-record-errors-en.png')});}
  assert.equal(calls.some(call=>['execute','install_runner','prepare_runner','launch_request'].includes(call.op)),false,'reading incomplete history must not retry any operation');
  await dialog.getByRole('button',{name:'Close panel',exact:true}).click();
  await page.getByRole('combobox',{name:'Interface language',exact:true}).selectOption('zh-CN');
  await page.setViewportSize({width:1120,height:760});
  await page.locator('.host-switch').click();
  recordErrors=[];
  await dialog.getByRole('button',{name:'刷新',exact:true}).click();
  await dialog.locator('.remote-record-errors').waitFor({state:'detached'});
  report.checks.push('incomplete remote inventory is visible in both languages; unreadable history is never described as no tasks, keyboard opens exact original IDs, refresh recovers without mutation');
  await dialog.locator('.host-row').filter({hasText:alias}).getByRole('button',{name:'检查并准备运行器',exact:true}).click();
  await dialog.getByRole('button',{name:'批准并安装这个运行器',exact:true}).click();
  await dialog.getByRole('button',{name:'核对这份未确认安装',exact:false}).click();
  await dialog.getByText('已核实 · 当前绑定已更新',{exact:true}).waitFor();
  await dialog.getByText(/查询旧记录不会切回旧版本/).waitFor();
  assert.equal(calls.filter(c=>c.op==='install_runner').length,1);
  assert.equal(calls.filter(c=>c.op==='query_install').length,1);
  await dialog.getByRole('button',{name:'收起',exact:true}).click();
  report.checks.push('unresolved installation diagnostic renders; direct original-install query exposes superseded binding without another upload');
  await dialog.locator('.host-row').filter({hasText:alias}).getByRole('button',{name:'连接并管理',exact:true}).click();
  await page.getByRole('button',{name:'开始一项任务',exact:true}).click();
  await page.locator('.task-home [data-task-id="reduce_egress"]').getByRole('button',{name:'选择保护方案',exact:true}).click();
  await page.getByRole('button',{name:'预览变更',exact:true}).click();await dialog.getByRole('button',{name:'批准并执行',exact:true}).click();
  await dialog.getByRole('heading',{name:'结果待核对',exact:true}).waitFor();
  assert.equal(calls.filter(c=>c.op==='execute').length,1);
  assert.equal(receipts.length,0,'the runner has not accepted during the initial ACK timeout');
  const earlyQueryStart=calls.length;
  await dialog.getByRole('button',{name:'查询原任务',exact:true}).click();
  await dialog.getByText('Synthetic job_not_found: original submission is still being admitted; query the original ID only.',{exact:true}).waitFor();
  await dialog.getByRole('heading',{name:'结果待核对',exact:true}).waitFor();
  await dialog.getByText('没有再次执行。请查询这份计划的原任务；未收到结果不代表操作没有发生。',{exact:true}).waitFor();
  assert.deepEqual(calls.slice(earlyQueryStart).filter(c=>c.op==='reconnect'),[{command:'remote_request',op:'reconnect',alias,plan_id:original}]);
  assert.equal(calls.filter(c=>c.op==='execute').length,1);
  assert.equal(await dialog.getByRole('button',{name:'批准并执行',exact:true}).count(),0);
  assert.match(await dialog.locator('.plan-target').innerText(),new RegExp(alias));
  assert.ok((await dialog.locator('.plan-target').innerText()).includes(remote.root));
  await dialog.locator('.plan-identity summary').click();await dialog.locator('.plan-identity').getByText(original,{exact:true}).waitFor();
  assert.equal(receipts.length,0,'job_not_found must not create a successful receipt');
  assert.deepEqual(tasks[0],{alias,plan_id:original,lookup_id:original,status:'submission_unknown'});
  report.checks.push('slow admission: initial original-ID job_not_found retains the original host, plan and uncertainty; no approval or second submit');
  await dialog.getByRole('button',{name:'返回记录',exact:true}).click();
  await page.reload();await page.getByRole('button',{name:'本机',exact:true}).click();
  await dialog.getByRole('button',{name:'查询原任务',exact:true}).click();
  await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).focus();await page.keyboard.press('Enter');
  await dialog.getByRole('heading',{name:'执行结果',exact:true}).waitFor();
  await dialog.locator('.receipt-id').getByText(original,{exact:true}).waitFor();
  await dialog.getByText('断线后的继续执行未获保证',{exact:true}).waitFor();
  assert.match(await dialog.locator('.plan-target').innerText(),new RegExp(alias));
  assert.equal(calls.filter(c=>c.op==='execute').length,1);
  assert.equal(calls.filter(c=>c.op==='reconnect').length,2);assert.equal(pendingAdmission,null);assert.equal(receipts[0].id,original);
  report.checks.push('missing ACK then App reload queries the same original task after admission; keyboard opens full receipt on exact alias/environment; no resubmit');

  async function openFrom(sourceHost) {
    if (await page.getByRole('dialog').count()) await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
    await page.locator('.host-switch').click();
    if (sourceHost===null) await dialog.getByRole('button',{name:'切换到本机',exact:true}).click();
    else await dialog.locator('.host-row').filter({hasText:sourceHost}).getByRole('button',{name:'连接并管理',exact:true}).click();
    await page.getByRole('button',{name:sourceHost ?? '本机',exact:true}).waitFor();
    await page.locator('.host-switch').click();
    await dialog.locator('.remote-task').filter({hasText:original}).getByRole('button',{name:'查询原任务',exact:true}).click();
    await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).click();
    await dialog.getByRole('heading',{name:'执行结果',exact:true}).waitFor();
  }
  for (const sourceHost of [null,otherAlias]) {
    await openFrom(sourceHost);
    const queryStart=calls.length;
    await dialog.getByRole('button',{name:'查询最新结果',exact:true}).click();
    await assertWait(()=>calls.slice(queryStart).some(c=>c.op==='reconnect'&&c.alias===alias&&c.plan_id===original));
    await assertWait(async()=>!await pageBusy());
    assert.ok(!calls.slice(queryStart).some(c=>c.command==='job'&&c.job_id===original),'remote receipt must never query a local job');
    await dialog.getByRole('button',{name:'交给 Agent',exact:true}).click();
    await page.getByLabel('Lintel CLI 完整路径').fill('/synthetic/bin/lintel');
    await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();
    const handoff=JSON.parse(await page.getByRole('textbox',{name:'Agent 操作交接包',exact:true}).inputValue());
    assert.equal(handoff.target.host.kind,'ssh');assert.equal(handoff.target.host.alias,alias);
    assert.equal(handoff.target.environment.id,remote.id);assert.equal(handoff.target.environment.config_root,remote.root);
    assert.equal(handoff.job.id,original);assert.match(handoff.next_action.commands[0],new RegExp(`remote job '${alias}' '${original}'`));
    const oldStatus=receipts[0].status;receipts[0].status='completed';
    await openFrom(sourceHost);
    await dialog.getByRole('button',{name:'打开 Claude',exact:true}).click();
    await dialog.getByLabel('项目工作目录').fill('/synthetic/project');
    const launchStart=calls.length;await dialog.getByRole('button',{name:'核对启动目标',exact:true}).click();
    await dialog.getByRole('heading',{name:'这次将使用',exact:true}).waitFor();
    assert.deepEqual(calls.slice(launchStart).find(c=>c.request?.command==='plan_launch'),{command:'remote_request',op:'request',alias,request:{command:'plan_launch',environment_id:remote.id,project_cwd:'/synthetic/project',mode:'interactive'}});
    receipts[0].status=oldStatus;
  }
  await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
  await page.locator('.host-switch').click();await dialog.locator('.remote-task').filter({hasText:original}).getByRole('button',{name:'查询原任务',exact:true}).click();
  await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).click();
  report.checks.push('local→A and B→A retain original host/environment in refresh, Agent packet/query command and startup preview; no new mutation');

  // An outstanding original-job query must not reopen a receipt closed by the user.
  heldJob=hold();await dialog.getByRole('button',{name:'查询最新结果',exact:true}).click();
  await assertWait(()=>jobRequested);assert.equal(calls.some(c=>c.op==='request'&&c.request?.command==='job'),false,'Receipt refresh bypassed the durable pinned-runner reconnect path');await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
  heldJob.release();heldJob=null;await page.getByRole('button',{name:alias,exact:true}).waitFor({state:'visible'});
  await assertWait(async()=>!await pageBusy());assert.equal(await dialog.count(),0);
  await page.getByRole('button',{name:'记录与恢复',exact:true}).click();
  await page.getByText('执行连接中断？用原任务 ID 找回结果',{exact:true}).click();
  const taskCountBeforeManual=tasks.length;
  await page.getByLabel('原任务 ID',{exact:true}).fill(` ${original} `);
  await page.locator('.query-task').getByRole('button',{name:'查询原任务',exact:true}).click();
  await dialog.getByRole('heading',{name:'执行结果',exact:true}).waitFor();
  assert.deepEqual(calls.filter(c=>c.op==='request'&&c.request?.command==='job_detail_page').at(-1)?.request,{command:'job_detail_page',job_id:original,section:'receipt',expected_digest:'a'.repeat(64)},'Manual lookup must use digest-bound bounded original-job details');
  assert.equal(tasks.length,taskCountBeforeManual,'Manual lookup must not allocate a submission record');
  await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
  report.checks.push('receipt refresh uses reconnect; manual original-ID lookup uses read-only bounded details without allocating a submission record; late original-job response cannot revive a closed result panel');

  await page.getByRole('button',{name:alias,exact:true}).click();await dialog.getByRole('button',{name:'查询原任务',exact:true}).click();
  const discoverResponsesBefore=await page.evaluate(()=>window.__remoteDiscoverResponses);
  heldDiscover=hold();await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).click();
  await assertWait(()=>discoverRequested);await dialog.getByRole('button',{name:'关闭面板',exact:true}).click();
  heldDiscover.release();heldDiscover=null;
  await page.waitForFunction(previous=>window.__remoteDiscoverResponses>previous,discoverResponsesBefore);
  await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  assert.equal(await dialog.count(),0);report.checks.push('closing SSH panel during read-only discovery suppresses late full-receipt navigation');

  await page.getByRole('button',{name:alias,exact:true}).click();await dialog.getByRole('button',{name:'查询原任务',exact:true}).click();
  await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).click();
  receipts[0]={...receipts[0],execution:{mode:'user_manager',manager:'user',unit:`lintel-${original}.service`,continuation:'Synthetic selected persistent user manager; reboot interrupts',limitation:null,reboot_survival:false},status:'completed',restorable:true,steps:[{id:'settings',label:'当前环境设置',status:'completed',message:'Synthetic write read back; neighbor preserved'}]};tasks[0].status='completed';
  await dialog.getByRole('button',{name:'查询最新结果',exact:true}).click();
  await dialog.getByRole('button',{name:'预览恢复',exact:true}).waitFor();
  await dialog.locator('.receipt-id').getByText(original,{exact:true}).waitFor();
  await dialog.getByText('任务已交给主机后台管理',{exact:true}).waitFor();
  await dialog.getByText('查看任务托管详情',{exact:true}).click();await dialog.getByText(`lintel-${original}.service`,{exact:true}).waitFor();
  assert.equal(await dialog.evaluate(el=>el.scrollWidth>el.clientWidth),false);
  const artifacts=process.env.LINTEL_REMOTE_TASK_UI_ARTIFACTS;
  if(artifacts){await mkdir(artifacts,{recursive:true});await page.screenshot({path:path.join(artifacts,'remote-task-day-managed.png')});}
  report.checks.push('persisted execution facts and limitation are visible on reopened receipt; query latest updates the displayed original accepted receipt to completed without executing');conflict=true;
  await dialog.getByRole('button',{name:'预览恢复',exact:true}).click();await dialog.getByText(/Synthetic external edit conflict/).waitFor();
  assert.equal(calls.filter(c=>c.op==='execute').length,1);
  conflict=false;await dialog.getByRole('button',{name:'预览恢复',exact:true}).click();
  await dialog.getByRole('heading',{name:'确认这份计划',exact:true}).waitFor();assert.equal(calls.filter(c=>c.op==='execute').length,1);
  await dialog.getByRole('button',{name:'批准并执行',exact:true}).click();await dialog.getByText('Synthetic original values restored; external edits preserved').waitFor();
  assert.equal(calls.filter(c=>c.op==='execute').length,2);
  report.checks.push('external-edit conflict never executes; restore requires its own fresh preview and approval');
  if(artifacts){await mkdir(artifacts,{recursive:true});await page.screenshot({path:path.join(artifacts,'remote-task-day-receipt.png')});}
  await dialog.getByRole('button',{name:'查看记录',exact:true}).click();await page.getByRole('button',{name:'深色 Night',exact:true}).click();await page.setViewportSize({width:900,height:640});
  await page.getByRole('button',{name:alias,exact:true}).click();await dialog.getByRole('button',{name:`从 Lintel 移除 ${alias}`,exact:true}).click();
  await dialog.locator('.remote-task').filter({hasText:original}).getByRole('button',{name:'查询原任务',exact:true}).click();
  assert.ok(await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).isDisabled());await dialog.getByText('主机已从列表移除 · 原任务仍可查询',{exact:true}).first().waitFor();
  assert.equal(calls.filter(c=>c.op==='execute').length,2);
  assert.equal(await dialog.evaluate(el=>el.scrollWidth>el.clientWidth),false);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  await dialog.getByRole('button',{name:'查看完整回执与恢复',exact:true}).scrollIntoViewIfNeeded();
  if(artifacts)await page.screenshot({path:path.join(artifacts,'remote-task-night-removed.png')});
  const cursor=await page.locator('.brand strong .brand-cursor').evaluate(el=>({animation:getComputedStyle(el).animationName,duration:getComputedStyle(el).animationDuration}));assert.deepEqual(cursor,{animation:'brand-blink',duration:'2.6s'});
  await page.emulateMedia({reducedMotion:'reduce'});assert.equal(await page.locator('.brand strong .brand-cursor').evaluate(el=>getComputedStyle(el).animationName),'none');assert.deepEqual(errors,[]);
  await dialog.locator('.remote-launch-records').getByRole('button',{name:'查询原启动',exact:true}).click();
  await dialog.getByText('Synthetic original launch remains query-only',{exact:true}).waitFor();
  await dialog.getByRole('button',{name:'把原启动请求交给 Agent',exact:true}).click();
  await page.getByLabel('Lintel CLI 完整路径',{exact:true}).fill('/synthetic/bin/lintel');
  await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();
  const packet=JSON.parse(await page.getByRole('textbox',{name:'Agent 操作交接包',exact:true}).inputValue());
  assert.equal(packet.launch_request.request_id,launchId);
  assert.equal(packet.target.host.alias,alias);
  assert.equal(packet.target.host.runner_digest,'c'.repeat(64));
  assert.equal(packet.target.host.binding_observed,true);
  assert.equal(packet.next_action.mode,'query_original_only');
  assert.match(packet.next_action.commands[0],/remote launch query/);
  assert.match(packet.next_action.commands[0],new RegExp(launchId));
  assert.equal(calls.some(c=>['launch_request','resume_request'].includes(c.op)),false);
  assert.equal(calls.filter(c=>c.op==='execute').length,2);
  report.checks.push('removed alias startup metadata opens original pinned-runner query and Agent packet, without reopening a Terminal or submitting again');
  assert.deepEqual(errors,[],'the complete recovery journey must have no uncaught App errors');
  report.checks.push('removed alias remains query-only; Day/Night 1120/900 layout; wordmark slow blink/reduced motion preserved');report.passed=true;
  console.log('PASS: built App synthetic remote task reopen/query/conflict/separate restore journey');
  async function pageBusy(){return page.getByRole('button',{name:alias,exact:true}).isDisabled();}
}catch(error){report.error=error.message;throw error;}finally{
  await browser?.close();const exited=new Promise(resolve=>preview.once('exit',resolve));if(preview.exitCode===null){preview.kill('SIGTERM');await exited;}
  await writeFile(process.env.LINTEL_REMOTE_TASK_UI_REPORT || path.join(os.tmpdir(),'lintel-remote-task-ui.json'),JSON.stringify(report,null,2));
}
async function assertWait(condition){const deadline=Date.now()+10000;while(Date.now()<deadline){if(await condition())return;await new Promise(resolve=>setTimeout(resolve,25));}throw new Error('synthetic boundary was not observed');}

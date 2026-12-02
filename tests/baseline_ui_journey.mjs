// Product baseline UI: built App, real core and disposable source bytes.
// Static CLI/native transport is modeled where Chromium cannot run Tauri.
// Native WebKit and Terminal evidence are independent; this report labels that.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {mkdir,mkdtemp,readFile,realpath,writeFile} from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {stripVTControlCharacters} from 'node:util';
const repo=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..'),desktop=path.join(repo,'apps/desktop');
const {chromium}=await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE||path.join(repo,'extensions/browser/node_modules/playwright/index.mjs')).href);
const fixture=await realpath(await mkdtemp(path.join(os.tmpdir(),'lintel-baseline-ui-')));
const home=path.join(fixture,'home'),state=path.join(fixture,'state'),root=path.join(home,'deep config 配置 with spaces'),project=path.join(home,'different project 项目');
const password='synthetic-archive-passphrase',secret='SYNTHETIC_PRIVATE_SENTINEL_NOT_FOR_OPERATION_PACKET';
await mkdir(home);await mkdir(project);
const versions=path.join(home,'claude/versions');await mkdir(versions,{recursive:true});
const inert=path.join(versions,'2.1.283');await writeFile(inert,'#!/bin/sh\nexit 0\n');await mkdir(path.join(home,'.local/bin'),{recursive:true});
const {symlink}=await import('node:fs/promises');await symlink(inert,path.join(home,'.local/bin/claude'));const {chmod}=await import('node:fs/promises');await chmod(inert,0o700);
const actor={...process.env,HOME:home,LINTEL_TEST_HOME:home,LINTEL_STATE_DIR:state,PATH:path.join(home,'.local/bin')};
const runner=process.env.LINTEL_FIXTURE_RUNNER||path.join(repo,'target/debug/lintel'),calls=[],copied=[],resources=[];
let queue=Promise.resolve(),clipboardFail=false,launchFailure=false,legacyStartup=false,registrationFailure=null;
function processCall(args,payload,env=actor,executable=runner){return new Promise((resolve,reject)=>{
 const child=spawn(executable,args,{env,stdio:['pipe','pipe','pipe']});let out='',err='',inputError;
 const timeout=setTimeout(()=>{child.kill();reject(new Error('core timeout'))},55000);
 child.stdout.on('data',d=>out+=d);child.stderr.on('data',d=>err+=d);
 // stdin can fail before close (for example EPIPE when the runner exits early).
 // Retain the error and reject on close with exit evidence; never leave an
 // unhandled stream error or accept a valid-looking envelope from a failed child.
 child.stdin.once('error',error=>{inputError=error});
 child.once('error',error=>{clearTimeout(timeout);reject(error)});
 child.once('close',(code,signal)=>{clearTimeout(timeout);try{
  assert.ok(!out.includes(password)&&!err.includes(password));
  // The native request bridge returns a structured core rejection normally.
  // CLI request uses exit 1 for that same error envelope; preserve it so GUI
  // error handling sees code/reason, while crashes and success-looking failed
  // children still reject (the lifecycle checks below cover those cases).
  if(code===1&&!signal&&!inputError&&args[0]==='request'){
   let failure;try{failure=JSON.parse(out)}catch{}
   if(failure?.ok===false&&typeof failure.error?.code==='string'&&typeof failure.error?.message==='string'){resolve(failure);return;}
  }
  if(code!==0 || signal)throw new Error(`core exited ${code ?? signal}: ${err}`);
  if(inputError)throw new Error(`core stdin failed: ${inputError.code}`);
  try{resolve(JSON.parse(out))}catch{throw new Error('invalid envelope: '+err)}
 }catch(error){reject(error)}});
 child.stdin.end(payload?JSON.stringify(payload):'');
})}
// Exercise the lifecycle independently of a healthy core: child failures must
// reject even if stdout resembles a successful envelope or stdin closes early.
await assert.rejects(processCall(['-e','console.log(JSON.stringify({ok:true,data:{}}));process.exit(17)'],null,actor,process.execPath),/core exited 17/);
await assert.rejects(processCall(['-e','process.exit(19)'],{synthetic:'x'.repeat(8*1024*1024)},actor,process.execPath),/core exited 19|core stdin failed/);
await assert.rejects(processCall([],null,actor,path.join(fixture,'absent-runner')),/ENOENT/);
function core(payload){calls.push(payload);const result=queue.then(()=>processCall(['request'],payload));queue=result.catch(()=>{});return result}
async function data(payload){const result=await core(payload);assert.ok(result.ok,result.error?.message);return result.data}
const preview=spawn(process.execPath,[path.join(desktop,'node_modules/vite/bin/vite.js'),'preview','--host','127.0.0.1','--port','0','--strictPort'],{cwd:desktop,stdio:['ignore','pipe','pipe']});
const report={fixture,runtime:'built App + real core; modeled Tauri static/clipboard/launch-error transport, not native WebKit or actual Claude',checks:[],passed:false};
let browser,page;
try{
 const url=await new Promise((resolve,reject)=>{let out='';const timer=setTimeout(()=>reject(new Error('preview timeout: '+out)),15000);preview.once('error',reject);for(const stream of [preview.stdout,preview.stderr])stream.on('data',d=>{out+=stripVTControlCharacters(d.toString());const match=out.match(/http:\/\/127\.0\.0\.1:\d+\//);if(match){clearTimeout(timer);resolve(match[0])}})});
 report.url=url;browser=await chromium.launch({headless:true});page=await browser.newPage({viewport:{width:1120,height:760}});page.setDefaultTimeout(12000);const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.exposeFunction('syntheticClipboard',async text=>{if(clipboardFail)throw new Error('synthetic clipboard failure');copied.push(text)});
 await page.exposeFunction('syntheticInvoke',async(command,args)=>{
  if(command==='open_resource'){resources.push(args.resource);return null}
  if(command==='inspect_cli'){
   if(!args.executable.startsWith('/'))return {ok:false,error:{code:'cli_absolute_path_required',message:'选择 CLI 的完整路径'}};
   const version=await processCall(['version','--json']),context=await processCall(['context','--json']);
   const capabilities=await processCall(['capabilities','--json']);
   const tasks=await processCall(['tasks','--json']);
   assert.equal(capabilities.ok,true);
   return {ok:true,data:{executable:runner,version:version.data,context:context.data,capabilities:capabilities.data,task_catalog_available:tasks.ok&&Array.isArray(tasks.data?.tasks),candidate:{status:'unknown'},checked_at:1}};
  }
  if(command==='remote_request')return {ok:true,data:{hosts:[],tasks:[],installations:[]}};
  assert.equal(command,'request');if(args.payload.command==='launch_request'&&launchFailure){calls.push(args.payload);return {ok:false,error:{code:'synthetic_connection_lost',message:'合成启动回复丢失；这里没有执行 Terminal launcher'}}}
  if(args.payload.command==='register'&&registrationFailure){calls.push(args.payload);return {ok:false,error:registrationFailure};}
  const response=await core(args.payload);
  if(args.payload.command==='register'&&!response.ok)report.registrationError=response.error;
  if(legacyStartup && args.payload.command==='plan_launch' && response.ok)delete response.data.launch_request.startup;
  return response;
 });
 await page.addInitScript(()=>{if(!localStorage.getItem('lintel.selected'))localStorage.setItem('lintel.selected','stale-removed-environment');try{localStorage.setItem('lintel.language','zh-CN')}catch{};window.__LANG_PRESENT=(cmd)=>cmd==='app_preferred_languages'?['zh-CN']:null;window.isTauri=true;window.__TAURI_INTERNALS__={invoke:(command,args)=>command==='app_set_language'||command==='app_preferred_languages'?window.__LANG_PRESENT(command,args):window.syntheticInvoke(command,args)};Object.defineProperty(navigator,'clipboard',{value:{writeText:text=>window.syntheticClipboard(text)}})});
 await page.clock.setFixedTime(new Date(2026,9,13,9,0));
 await page.goto(url);await page.locator('.home-title').waitFor();
 assert.equal(await page.locator('.home-title').innerText(),'一周年。门还开着。','StrictMode must not consume the opening date greeting');
 assert.equal(await page.evaluate(()=>localStorage.getItem('lintel.greeting.special-date')),'2026-10-13');
 await page.reload();await page.locator('.home-title').waitFor();
 const visitGreeting=await page.locator('.home-title').innerText();
 assert.notEqual(visitGreeting,'一周年。门还开着。','next opening on the same date returns to ordinary greetings');
 assert.equal(await page.getByRole('alert').count(),0);assert.equal(calls.some(c=>c.command==='inspect'&&c.environment_id==='stale-removed-environment'),false);assert.equal(await page.locator('.task-home [data-task-id]').count(),0);assert.equal(await page.getByLabel('当前环境').inputValue(),'');
 assert.equal(await page.getByRole('button',{name:'本机',exact:true}).isEnabled(),true);
 await page.screenshot({path:path.join(fixture,'home-empty-day.png')});
 for (const [width,height,theme] of [[1120,760,'light'],[900,640,'dark'],[1440,900,'light']]) {
  await page.setViewportSize({width,height});await page.evaluate(theme=>document.documentElement.dataset.theme=theme,theme);
  assert.ok(await page.locator('.home-content').evaluate(el=>el.scrollHeight<=el.clientHeight+1),'quiet home fits without scrolling');
  const play=await page.locator('.clawd-pull-trigger').boundingBox(),greeting=await page.locator('.home-title').boundingBox();
  assert.ok(play.y+play.height+4<=greeting.y,'Clawd play button stays above the greeting at every window size');
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  await page.screenshot({path:path.join(fixture,'quiet-home-'+width+'-'+theme+'.png')});
 }
 await page.setViewportSize({width:1120,height:760});
 // A background native window can suspend animation progress. A selected
 // palette must still leave working controls readable in that state.
 for (const theme of ['dark','light']) {
  const palette=await page.evaluate(theme=>{
   document.documentElement.dataset.theme=theme;
   const button=document.querySelector('.nav-item:not(.active)');
   getComputedStyle(button).color; // Resolve the change before freezing transitions.
   for(const animation of document.getAnimations())if(animation instanceof CSSTransition)animation.pause();
   return {body:getComputedStyle(document.body).color,nav:getComputedStyle(button).color,prompt:getComputedStyle(document.querySelector('.home-task-prompt')).color};
  },theme);
  assert.equal(palette.nav,palette.body,'paused theme transitions must not leave navigation in the previous palette');
  assert.equal(palette.prompt,palette.body,'paused theme transitions must not leave the task prompt in the previous palette');
 }
 // Selection and keyboard focus are distinct states on theme toggles too.
 for(const name of ['浅色 Day','深色 Night']) {
  const toggle=page.getByRole('button',{name,exact:true}).first();await toggle.click();
  assert.equal(await toggle.getAttribute('aria-pressed'),'true');await page.mouse.move(1,1);
  await toggle.focus();await page.keyboard.press('Shift+Tab');
  const before=await toggle.evaluate(el=>{const s=getComputedStyle(el);return [s.textDecorationLine,s.boxShadow,s.outlineStyle,s.backgroundColor]});
  await page.keyboard.press('Tab');
  const after=await toggle.evaluate(el=>{const s=getComputedStyle(el);return {visible:el.matches(':focus-visible'),styles:[s.textDecorationLine,s.boxShadow,s.outlineStyle,s.backgroundColor]}});
  assert.equal(after.visible,true);assert.notDeepEqual(after.styles,before,'selected theme retains a distinct keyboard focus indicator');
 }
 report.checks.push('selected-theme-keyboard-focus-day-night');
 await page.getByRole('button',{name:'开始一项任务',exact:true}).click();assert.equal(await page.locator('.task-home [data-task-id]').count(),6);
 await page.keyboard.press('Escape');await page.getByRole('button',{name:'开始一项任务',exact:true}).waitFor({state:'visible'});
 assert.equal(await page.locator('.home-title').innerText(),visitGreeting,'navigation keeps this visit greeting stable');
 assert.equal(await page.getByRole('button',{name:'开始一项任务',exact:true}).evaluate(el=>el===document.activeElement),true);
 await page.getByRole('button',{name:'开始一项任务',exact:true}).click();
 await page.locator('.task-home [data-task-id=browser_profile] button').click();const dialog=page.getByRole('dialog');
 await dialog.locator('.browser-local-scope').getByText('本机浏览器 · 精确 profile',{exact:true}).waitFor();await page.keyboard.press('Escape');
 await page.getByRole('button',{name:'终端与 Agent',exact:true}).click();await page.getByRole('heading',{name:'终端与 Agent',exact:true}).waitFor();
 assert.equal(await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).isDisabled(),true);
 await page.getByLabel('Lintel CLI 完整路径').fill('relative');await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();await page.getByRole('alert').getByText(/cli_absolute_path_required/).waitFor();
 const beforeContext=await processCall(['context','--json']);assert.equal(beforeContext.data.state.exists,true); // App discovery created its own journal; static query itself is independently tested by CLI/Rust.
 report.checks.push('A01/A03: quiet greeting home with StrictMode-safe once-per-date egg and visit stability, six actionable task choices, host selector, local browser scope and CLI entry/error');
 await mkdir(path.join(root,'projects/synthetic/memory'),{recursive:true});
 const transcript=[
  {type:'user',timestamp:'2026-10-05T00:00:00Z',message:{role:'user',content:'继续实现上下文 · '+secret}},
  {type:'assistant',message:{role:'assistant',content:[{type:'text',text:'已决定配置 root 与项目 cwd 分开。'},{type:'thinking',thinking:'opaque content',signature:'SYNTHETIC_SIGNATURE_BYTES'}]}},
  {future_record:true,custom:'未知字段必须保留'},
 ];
 const raw=transcript.map(x=>JSON.stringify(x)).join('\r\n')+'\r\n{malformed record\r\n'+Array.from({length:900},(_,i)=>JSON.stringify({type:'user',message:{role:'user',content:'long record '+i+' '+('正文'.repeat(90))}})).join('\n')+'\n';
 const positionPath='projects/synthetic/position.jsonl';
 const positionLines=[JSON.stringify({type:'user',message:{content:'FIRST_BYTE_POSITION '+('x'.repeat(230000))}})+'\n',JSON.stringify({type:'assistant',message:{content:[{type:'thinking',thinking:'POSITION_OPAQUE_MUST_STAY_OUT',signature:'POSITION_SIGNATURE'},{type:'text',text:'SECOND_BYTE_POSITION '+('y'.repeat(50000))},{type:'text',text:'SECOND_LINE_BLOCK_2'}]}})+'\n'];
 const secondPosition=Buffer.byteLength(positionLines[0]);
 await writeFile(path.join(root,positionPath),positionLines.join(''));
 await writeFile(path.join(root,'CLAUDE.md'),'# Synthetic instructions\n');await writeFile(path.join(root,'projects/synthetic/session.jsonl'),raw);await writeFile(path.join(root,'projects/synthetic/memory/MEMORY.md'),'Synthetic reference memory\n');
 const original=await readFile(path.join(root,'projects/synthetic/session.jsonl'));
 // Registration failures have no mutation task to reconcile. Exercise real
 // ENOENT, locale changes while the form stays open, cancellation, and retry.
 await page.locator('.language-switch select').first().selectOption('system');
 const addExisting=page.locator('.sidebar-environments').getByRole('button',{name:'添加现有环境',exact:true});
 await addExisting.click();
 const registration=page.getByRole('dialog');
 const registrationName='同名环境 / 同名环境 A very long mixed English 中文工作名称';
 const absentRoot=path.join(home,'missing registration directory');
 await registration.getByLabel('环境名称',{exact:true}).fill(registrationName);
 await registration.getByLabel(/^配置目录完整路径/).fill(absentRoot);
 const jobsBeforeRegister=(await data({command:'jobs'})).jobs.length;
 await registration.getByRole('button',{name:'添加环境',exact:true}).click();
 const registerAlert=registration.getByRole('alert');
 await registerAlert.waitFor();
 await registerAlert.getByText('添加环境时找不到所需文件或目录。请检查配置目录的完整路径，确认目录已存在后重试。',{exact:true}).waitFor();
 assert.equal((await data({command:'jobs'})).jobs.length,jobsBeforeRegister,'failed registration creates no task');
 assert.equal((await data({command:'discover'})).environments.some(item=>item.root===absentRoot),false);
 assert.equal((await registerAlert.locator('.notice').innerText()).includes('原任务'),false);
 await registerAlert.getByText('查看原始诊断',{exact:true}).click();
 assert.ok((await registerAlert.innerText()).includes('io_error'));
 assert.ok((await registerAlert.innerText()).includes('not_found'));
 await page.screenshot({path:path.join(fixture,'register-missing-zh.png')});
 const registerCalls=calls.filter(call=>call.command==='register').length;
 // Model the OS/native language response, rather than changing dialog DOM.
 await page.evaluate(()=>{window.__LANG_PRESENT=cmd=>cmd==='app_preferred_languages'?['en-US']:null;window.dispatchEvent(new Event('languagechange'));});
 await registerAlert.getByText('A required file or directory could not be found while adding the environment. Check the full config directory path, confirm the directory exists, and try again.',{exact:true}).waitFor();
 assert.equal(await registration.getByLabel(/^Full path to the config directory/).inputValue(),absentRoot);
 assert.ok((await registerAlert.innerText()).includes('文件操作未完成：对象不存在；保留原任务核对'),'original diagnostic is preserved as data');
 assert.equal(calls.filter(call=>call.command==='register').length,registerCalls,'language switch does not resubmit');
 await page.screenshot({path:path.join(fixture,'register-missing-en.png')});
 await page.evaluate(()=>{window.__LANG_PRESENT=cmd=>cmd==='app_preferred_languages'?['zh-CN']:null;window.dispatchEvent(new Event('languagechange'));});
 await registration.getByLabel('环境名称',{exact:true}).waitFor();
 await registration.getByRole('button',{name:'取消',exact:true}).click();
 await addExisting.click();
 assert.equal(await registration.getByRole('alert').count(),0,'cancellation clears registration error');
 assert.equal(await registration.getByLabel('环境名称',{exact:true}).inputValue(),'');
 await registration.getByLabel('环境名称',{exact:true}).fill(registrationName);
 await registration.getByLabel(/^配置目录完整路径/).fill(absentRoot);
 registrationFailure={code:'io_error',message:'SYNTHETIC_OPAQUE_REGISTRATION_DIAGNOSTIC'};
 await registration.getByRole('button',{name:'添加环境',exact:true}).click();
 await registerAlert.getByText('未能完成环境登记。请核对名称和配置目录，并查看诊断后重试。',{exact:true}).waitFor();
 assert.equal((await registerAlert.innerText()).includes('找不到'),false,'unstructured io_error does not infer a missing path');
 await registerAlert.getByText('查看原始诊断',{exact:true}).click();
 assert.ok((await registerAlert.innerText()).includes(registrationFailure.message));
 registrationFailure=null;
 await registration.getByLabel(/^配置目录完整路径/).fill(root);
 assert.equal(await registration.getByRole('alert').count(),0,'editing the path clears stale error before retry');
 await registration.getByRole('button',{name:'添加环境',exact:true}).click();
 await registration.waitFor({state:'hidden'});
 const source=(await data({command:'discover'})).environments.find(item=>item.root===root);
 assert.ok(source,'retry with existing directory registers the real environment');
 assert.equal(source.name,registrationName);
 report.checks.push('registration: real missing path uses contextual bilingual guidance; raw reason/code stays reachable; locale switch never resubmits; opaque errors make no missing-path claim; cancel/edit/retry recover without a mutation job');
 const secondRoot=path.join(home,'another root with same display name');await mkdir(secondRoot);
 const second=await data({command:'register',root:secondRoot,name:source.name});await page.reload();await page.getByLabel('当前环境').selectOption(source.id);
 await page.locator('.sidebar nav').getByRole('button',{name:'保护方案',exact:true}).click();
 const dock=page.locator('.workspace-actions .action-bar');
 // Navigation hands focus to the destination heading on its next frame.
 // Seeing the dock is earlier than that handoff; starting a keyboard journey
 // there races the pending navigation focus and tests the wrong initial state.
 await page.waitForFunction(()=>document.activeElement===document.querySelector('main h1,main h2'));
 await dock.getByRole('button',{name:'预览变更',exact:true}).click({trial:true});
 // Filled primary actions must expose keyboard focus in both palettes. A later
 // decorative shadow must not erase the only focus indicator.
 for(const theme of ['light','dark']) {
  await page.evaluate(theme=>document.documentElement.dataset.theme=theme,theme);
  const action=dock.getByRole('button',{name:'预览变更',exact:true});
  await page.mouse.move(1,1);
  await action.focus();await page.keyboard.press('Shift+Tab');
  const resting=await action.evaluate(el=>{const s=getComputedStyle(el);return {decoration:s.textDecorationLine,shadow:s.boxShadow,outline:s.outlineStyle}});
  await page.keyboard.press('Tab');
  const focused=await action.evaluate(el=>{const s=getComputedStyle(el);return {visible:el.matches(':focus-visible'),decoration:s.textDecorationLine,shadow:s.boxShadow,outline:s.outlineStyle}});
  assert.equal(focused.visible,true,'primary action receives real keyboard focus');
  assert.ok(focused.decoration!==resting.decoration||focused.shadow!==resting.shadow||focused.outline!==resting.outline,'primary action visibly distinguishes keyboard focus');
 }
 report.checks.push('primary-keyboard-focus-day-night');
 assert.equal(await page.locator('main .action-bar').count(),0);
 for (const [width,height] of [[1120,760],[900,640],[1440,900]]) {
  await page.setViewportSize({width,height});
  await page.locator('main').evaluate(el=>el.scrollTop=0);const before=await dock.boundingBox();
  await page.locator('main').evaluate(el=>el.scrollTop=el.scrollHeight);const after=await dock.boundingBox();
  assert.ok(Math.abs(before.y-after.y)<1,'action footer stays at the same position while content scrolls');
  assert.ok(after.y+after.height<=height);
 }
 await page.setViewportSize({width:1120,height:760});
 await page.locator('.sidebar nav').getByRole('button',{name:'工作保全',exact:true}).click();await page.getByLabel(/保全并准备新环境/).check();await page.getByLabel('新环境名称（可选）').fill('Continuation config');
 await page.getByLabel('当前环境').selectOption(second.id);assert.equal(await page.getByLabel('新环境名称（可选）').count(),0);await page.getByLabel('当前环境').selectOption(source.id);assert.equal(await page.getByLabel('新环境名称（可选）').inputValue(),'Continuation config');
 await page.getByRole('button',{name:'预览保全计划',exact:true}).click();await dialog.locator('.approval-root').getByText(root,{exact:true}).waitFor();await dialog.getByRole('region',{name:'最终迁入清单',exact:true}).waitFor();
 const previewPayload=calls.findLast(c=>c.command==='plan_preserve');assert.equal(previewPayload.activate.instructions,false);
 for(const [width,height,theme]of[[1120,760,'light'],[900,640,'dark'],[1440,900,'light']]){await page.setViewportSize({width,height});await page.evaluate(theme=>document.documentElement.dataset.theme=theme,theme);assert.ok(await dialog.evaluate(el=>el.scrollWidth<=el.clientWidth));const body=await dialog.locator('.modal-body').boundingBox();assert.ok(body.height>=180,'approval body must remain readable with a long frozen root');const r=await dialog.getByRole('button',{name:'批准并执行',exact:true}).boundingBox();assert.ok(r.y+r.height<=height);await page.screenshot({path:path.join(fixture,'preserve-review-'+width+'-'+theme+'.png')})}
 await page.keyboard.press('Escape');await page.setViewportSize({width:1120,height:760});
 const archive=await data({command:'plan_archive',environment_id:source.id,categories:['instructions','memory','sessions']});
 const receipt=await data({command:'execute',plan_id:archive.id,approval:archive.hash,archive_passphrase:password});
 await page.getByRole('button',{name:'重新检查环境',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('[aria-label="重新检查环境"]').disabled);await page.getByRole('button',{name:'会话与资料',exact:true}).click();
 const reader=page.locator('.archive-panel');await reader.getByLabel('归档口令',{exact:true}).fill(password);await reader.getByRole('button',{name:'解锁并查看',exact:true}).click();
 // Real core text response has no records: the built reader exposes only its
 // usable raw view, remains navigable, and can continue to another file.
 const textPage=await data({command:'session_read',job_id:receipt.id,archive_passphrase:password,path:'projects/synthetic/memory/MEMORY.md'});
 assert.equal(textPage.content_kind,'text');assert.equal('records' in textPage,false);
 await reader.getByRole('button',{name:/MEMORY.md/}).click();await reader.getByText('Synthetic reference memory',{exact:true}).waitFor();
 assert.equal(await reader.getByRole('button',{name:'结构化阅读',exact:true}).isDisabled(),true);
 await reader.getByRole('button',{name:'原始文本',exact:true}).click();await reader.getByRole('button',{name:'结构化阅读',exact:true}).evaluate(el=>el.click());
 assert.equal(await reader.getByText('Synthetic reference memory',{exact:true}).isVisible(),true);assert.equal(await reader.getByRole('button',{name:'下一页',exact:true}).isDisabled(),true);
 report.checks.push('R2: unmodified real core text response without records enters built App; only raw view is enabled, attempted disabled click stays readable, navigation continues');
 // Two lines deliberately exceed one page. Both pages begin at index 0;
 // absolute offsets distinguish them, and opaque block 0 does not renumber
 // visible blocks 1/2 in the second line.
 await reader.getByRole('button',{name:/position.jsonl/}).click();await reader.locator('.record-meta input[type=checkbox]').first().check();
 await reader.getByRole('button',{name:'下一页',exact:true}).click();await reader.getByText('SECOND_LINE_BLOCK_2',{exact:true}).waitFor();
 const positionChecks=reader.locator('.record-meta input[type=checkbox]');assert.equal(await positionChecks.count(),2);await positionChecks.nth(0).check();await positionChecks.nth(1).check();
 await reader.getByRole('button',{name:'用选定片段生成交接稿',exact:true}).click();
 const positionDraft=await reader.getByLabel('工作交接稿',{exact:true}).inputValue();
 for(const location of ['字节位置 0 · 内容块 0',`字节位置 ${secondPosition} · 内容块 1`,`字节位置 ${secondPosition} · 内容块 2`])assert.ok(positionDraft.includes(location));
 assert.ok(!positionDraft.includes('POSITION_OPAQUE_MUST_STAY_OUT')&&!positionDraft.includes('POSITION_SIGNATURE'));
 await reader.getByRole('button',{name:'回到文件开头',exact:true}).click();assert.equal(await reader.locator('.record-meta input[type=checkbox]').first().isChecked(),true);
 await reader.getByRole('button',{name:/session.jsonl/}).click();await reader.getByText('已决定配置 root 与项目 cwd 分开。',{exact:true}).waitFor();await reader.getByText(/不透明 thinking/).waitFor();
 await reader.getByText(/未知字段必须保留/).waitFor();await reader.getByText(/malformed record/).waitFor();
 assert.equal(await reader.locator('.record-meta input[type=checkbox]').count()>0,true);
 const checks=reader.locator('.record-meta input[type=checkbox]');await checks.first().check();await checks.nth(1).check();await reader.getByRole('button',{name:'用当前选择重新生成（覆盖编辑稿）',exact:true}).click();
 const draft=await reader.getByLabel('工作交接稿',{exact:true}).inputValue();assert.ok(draft.includes(secret));assert.ok(!draft.includes('opaque content')&&!draft.includes('SYNTHETIC_SIGNATURE_BYTES'));
 await reader.getByLabel('工作交接稿',{exact:true}).fill(draft+'\n下一步：在正确的项目里接着做。');
 await reader.getByRole('button',{name:'审阅稿件与继续目标',exact:true}).click();const launch=reader.locator('.session-continuation');
 await mkdir(path.join(project,'.claude'),{recursive:true});
 await writeFile(path.join(project,'.claude/settings.json'),JSON.stringify({hooks:{x:'SYNTHETIC_HOOK_COMMAND_MUST_STAY_PRIVATE'},env:{ANTHROPIC_API_KEY:'SYNTHETIC_AUTH_VALUE_MUST_STAY_PRIVATE'}}));
 await writeFile(path.join(project,'.mcp.json'),JSON.stringify({mcpServers:{synthetic:{command:'SYNTHETIC_MCP_COMMAND_MUST_STAY_PRIVATE'}}}));
 await launch.getByLabel('项目工作目录',{exact:true}).fill(project);await launch.getByRole('button',{name:'核对启动目标',exact:true}).click();
 await launch.locator('.launch-review').getByText(project,{exact:true}).waitFor();
 const positionReferences=calls.findLast(c=>c.command==='plan_launch').input_reference.files.filter(f=>f.path===positionPath);
 assert.deepEqual(positionReferences.map(({index,offset,block_index})=>({index,offset,block_index})),[{index:0,offset:0,block_index:0},{index:0,offset:secondPosition,block_index:1},{index:0,offset:secondPosition,block_index:2}]);
 const positionPlanId=await launch.locator('.launch-original-id code').innerText();
 const persistedPositionPlan=JSON.parse(await readFile(path.join(state,'plans',positionPlanId+'.json'),'utf8'));
 assert.deepEqual(persistedPositionPlan.extra.launch_request.input_reference.files.filter(f=>f.path===positionPath),positionReferences);
 for(const body of [secret,'FIRST_BYTE_POSITION','SECOND_BYTE_POSITION','POSITION_OPAQUE_MUST_STAY_OUT','POSITION_SIGNATURE'])assert.ok(!JSON.stringify(persistedPositionPlan).includes(body));
 report.checks.push('R8: real core JSONL pages each start index 0; selections/draft retain distinct absolute offsets and original block 1/2, back navigation preserves selection, plan_launch and persisted finite metadata agree without source bodies');
 const sources=launch.getByRole('region',{name:'启动来源核对',exact:true});await sources.getByRole('heading',{name:'启动前，再看一眼来源',exact:true}).waitFor();
 assert.ok((await sources.innerText()).includes('有声明：hooks') && (await sources.innerText()).includes('有声明：MCP'));
 for(const privateValue of ['SYNTHETIC_HOOK_COMMAND_MUST_STAY_PRIVATE','SYNTHETIC_AUTH_VALUE_MUST_STAY_PRIVATE','SYNTHETIC_MCP_COMMAND_MUST_STAY_PRIVATE'])assert.ok(!(await sources.innerText()).includes(privateValue));
 await sources.getByText('尚未核验的来源',{exact:true}).click();await sources.getByText(/Git worktree 主 checkout/).waitFor();
 for(const [width,height,theme]of[[1120,760,'light'],[900,640,'dark']]){await page.setViewportSize({width,height});await page.evaluate(theme=>document.documentElement.dataset.theme=theme,theme);assert.ok(await reader.evaluate(el=>el.scrollWidth<=el.clientWidth));await sources.scrollIntoViewIfNeeded();await page.screenshot({path:path.join(fixture,'startup-sources-'+width+'-'+theme+'.png')});}
 legacyStartup=true;await launch.getByRole('button',{name:'核对启动目标',exact:true}).click();await launch.getByText(/当前 runner 未提供启动来源核对/).waitFor();await launch.getByLabel(/已审阅当前稿件/).check();assert.equal(await launch.getByRole('button',{name:'复制上下文并打开新会话',exact:true}).isDisabled(),true);
 legacyStartup=false;await launch.getByRole('button',{name:'核对启动目标',exact:true}).click();await sources.getByRole('heading',{name:'启动前，再看一眼来源',exact:true}).waitFor();await launch.getByLabel(/已审阅当前稿件/).check();
 report.checks.push('startup: real finite candidate sources, sanitized declarations and auth unknown, old runner omission blocks approval, readable Day/Night source list at 1120/900');
 clipboardFail=true;const launchesBefore=calls.filter(c=>c.command==='launch_request').length;
 await launch.getByRole('button',{name:'复制上下文并打开新会话',exact:true}).click();await launch.getByRole('alert').getByText(/复制失败/).waitFor();
 assert.equal(calls.filter(c=>c.command==='launch_request').length,launchesBefore);
 clipboardFail=false;launchFailure=true;await launch.getByRole('button',{name:'复制上下文并打开新会话',exact:true}).click();await launch.getByText('复制：已复制这份审阅稿',{exact:true}).waitFor();await launch.getByText(/结果待核对；保留原启动请求/).waitFor();
 assert.equal(await launch.getByRole('button',{name:'重新核对启动目标',exact:true}).count(),0,'uncertain requests must query their original ID first');
 const requested=calls.findLast(c=>c.command==='launch_request');await launch.getByRole('button',{name:'核对原启动请求',exact:true}).click();await launch.getByText(/尚未请求启动；可批准原计划或继续核对。/).waitFor();assert.deepEqual(calls.findLast(c=>c.command==='launch_query'),{command:'launch_query',request_id:requested.request_id});assert.equal(calls.filter(c=>c.command==='launch_request').length,launchesBefore+1);assert.equal(copied.filter(text=>text.includes(secret)).length,1);
 const retainedText=await launch.getByLabel('最终工作交接稿',{exact:true}).inputValue();
 await writeFile(path.join(project,'.mcp.json'),JSON.stringify({mcpServers:{}}));
 await launch.getByRole('button',{name:'重新核对启动目标',exact:true}).click();await launch.getByLabel(/已审阅当前稿件/).waitFor();
 const freshPlan=calls.findLast(c=>c.command==='plan_launch');assert.equal(freshPlan.project_cwd,project);
 const newId=await launch.locator('.launch-original-id code').innerText();assert.notEqual(newId,requested.request_id,'confirmed unattempted plan gets a new preview ID');
 assert.equal(await launch.getByLabel(/已审阅当前稿件/).isChecked(),false);assert.equal(await launch.getByRole('button',{name:'复制上下文并打开新会话',exact:true}).isDisabled(),true);
 assert.equal(await launch.getByLabel('最终工作交接稿',{exact:true}).inputValue(),retainedText);assert.equal(await launch.getByLabel('项目工作目录',{exact:true}).inputValue(),project);
 assert.equal(calls.filter(c=>c.command==='launch_request').length,launchesBefore+1,'re-preview never replays a launch');
 assert.equal((await data({command:'launch_query',request_id:requested.request_id})).status,'planned');
 assert.equal((await data({command:'launch_query',request_id:newId})).status,'planned');
 report.checks.push('launch recovery: modeled lost response queries real original planned metadata before new preview; preserves draft/cwd, resets approval, freezes changed sources under new ID, zero second launch');
 report.checks.push('A02/A05/A09: same-name draft isolation, frozen root/file purpose preview, responsive reachable approval; A07/A08/A10: real package, bounded structured reader/unknown/thinking exclusion, reviewed text, clipboard refusal and original-request-only launch error');
 await page.getByRole('button',{name:'终端与 Agent',exact:true}).click();assert.ok(!(await page.evaluate(()=>JSON.stringify(localStorage))).includes(password));assert.ok(!(await page.evaluate(()=>JSON.stringify(localStorage))).includes(secret));
 await page.getByLabel('Lintel CLI 完整路径').fill(runner);await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();await page.getByLabel('Agent 操作交接包').waitFor();
 const packet=JSON.parse(await page.getByLabel('Agent 操作交接包').inputValue());assert.equal(packet.state_context.path,state);assert.equal(packet.state_context.home,home);assert.equal(packet.executor.path,runner);assert.ok(!JSON.stringify(packet).includes(secret)&&!JSON.stringify(packet).includes(password));
 await page.getByLabel(/已核对这一版目标/).check();await page.getByRole('button',{name:'复制交接包',exact:true}).click();await page.getByText(/已复制这一版操作交接包/).waitFor();
 await page.screenshot({path:path.join(fixture,'agent-night.png')});
 const accepted={...receipt,status:'accepted',steps:[]};
 await writeFile(path.join(state,'jobs',receipt.id+'.json'),JSON.stringify(accepted));
 const executions=calls.filter(c=>c.command==='execute').length;
 await page.locator('.sidebar nav').getByRole('button',{name:'记录与恢复',exact:true}).click();
 await page.getByRole('button',{name:'刷新记录',exact:true}).click();await page.locator('.job-row').filter({hasText:receipt.id}).getByRole('button',{name:'查看结果',exact:true}).click();
 await dialog.getByRole('button',{name:'交给 Agent',exact:true}).click();
 await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();
 const acceptedPacket=JSON.parse(await page.getByLabel('Agent 操作交接包').inputValue());
 assert.equal(acceptedPacket.job.id,receipt.id);assert.equal(acceptedPacket.next_action.mode,'query_original_only');assert.ok(acceptedPacket.next_action.commands[0].includes('job show'));
 assert.ok(!JSON.stringify(acceptedPacket).includes(secret)&&!JSON.stringify(acceptedPacket).includes(password));assert.equal(calls.filter(c=>c.command==='execute').length,executions);
 report.checks.push('A13: modeled accepted original receipt read through real job API → Agent packet retains exact job ID and query-only command; zero new execute');
 // Model a durable native acceptance with a lost response; re-opening the App
 // reads metadata through the actual core query/list, never another launch.
 await mkdir(path.join(state,'launches'),{recursive:true});
 await writeFile(path.join(state,'launches',requested.request_id+'.json'),JSON.stringify({request_id:requested.request_id,status:'launch_intent',mode:'interactive',root,project_cwd:project,executable:inert,recorded_at:'2026-10-05T12:00:00Z'}));
 await page.locator('.sidebar nav').getByRole('button',{name:'记录与恢复',exact:true}).click();
 const launchRecords=page.locator('.launch-records');await launchRecords.getByRole('button').filter({hasText:requested.request_id}).click();
 await launchRecords.locator('.launch-record-detail').waitFor();await launchRecords.locator('.launch-record-query').scrollIntoViewIfNeeded();await page.screenshot({path:path.join(fixture,'launch-records-populated.png')});
 await launchRecords.getByRole('button',{name:'把原启动请求交给 Agent',exact:true}).click();
 await page.getByRole('button',{name:'核对 CLI 与上下文',exact:true}).click();
 const launchPacket=JSON.parse(await page.getByLabel('Agent 操作交接包').inputValue());
 assert.equal(launchPacket.launch_request.request_id,requested.request_id);assert.equal(launchPacket.next_action.mode,'query_original_only');assert.ok(launchPacket.next_action.commands[0].includes('launch query'));
 assert.equal(calls.filter(c=>c.command==='launch_request').length,launchesBefore+1);
 report.checks.push('A06/A10/A13: modeled durable launch intent survives closing the view, real core list/query → Agent retains original startup ID; no second launch');


 await page.getByRole('button',{name:'会话与资料',exact:true}).click();assert.equal(await reader.getByLabel('归档口令',{exact:true}).inputValue(),'');
 assert.deepEqual(await readFile(path.join(root,'projects/synthetic/session.jsonl')),original);assert.ok(receipt.archive_path);
 await page.emulateMedia({reducedMotion:'reduce'});await page.getByRole('button',{name:'环境',exact:true}).click();await page.getByRole('button',{name:'收起侧栏',exact:true}).click();await page.screenshot({path:path.join(fixture,'home-collapsed-reduced-motion.png')});assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));await page.getByRole('button',{name:'展开侧栏',exact:true}).click();
 await page.getByRole('button',{name:'帮助',exact:true}).focus();await page.keyboard.press('Enter');await dialog.getByRole('heading',{name:'使用 Lintel'}).waitFor();assert.equal(await dialog.locator('[data-task-id]').count(),6);
 assert.equal(await dialog.getByRole('link',{name:'VPS 101'}).getAttribute('href'),'https://github.com/IndelibleVivi/infra-field-guide/blob/main/docs/01-vps-basics.md','a separate guide must never inherit the Lintel source revision');
 assert.equal(await dialog.getByRole('link',{name:'连接与排障'}).getAttribute('href'),'https://github.com/IndelibleVivi/infra-field-guide/blob/main/docs/08-troubleshooting.md');
 await page.keyboard.press('Escape');assert.equal(await page.getByRole('button',{name:'帮助',exact:true}).evaluate(el=>el===document.activeElement),true);
 assert.deepEqual(errors,[]);report.checks.push('A12/A13 metadata view: explicit CLI/state check and operation packet has no working body/password; independent native checker required; A16/A18: production render, 1120/900/1440, Day/Night, collapse, reduced motion, keyboard dialog return and shared task map');
 report.passed=true;
}finally{if(page && !report.passed)await page.screenshot({path:path.join(fixture,'failure.png')}).catch(()=>{});await browser?.close();preview.kill('SIGTERM');await writeFile(process.env.LINTEL_BASELINE_UI_REPORT||path.join(fixture,'report.json'),JSON.stringify(report,null,2));console.log(JSON.stringify(report,null,2))}

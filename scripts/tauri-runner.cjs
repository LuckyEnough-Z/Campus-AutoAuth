#!/usr/bin/env node

const { spawnSync } = require('child_process');
const fs = require('fs');
const os = require('os');
const path = require('path');

const repoRoot = path.resolve(__dirname, '..');
const wixDir = path.join(repoRoot, 'src-tauri', 'target', 'wix314');
const cargoBin = path.join(os.homedir(), '.cargo', 'bin');
const nodeModulesBin = path.join(repoRoot, 'node_modules', '.bin');

// Windows 下 process.env 同时存在 PATH / Path / path 三个别名（OS 不区分大小写）。
// 但 `{...process.env}` 展开后是普通对象，case-sensitive；spawn 传给子进程时，
// 如果同时存在多个大小写版本，cmd.exe 的取值行为不确定 —— 这就是"node 不是内部命令"的根因。
// 解决：用原生 process.env.PATH 取出"权威值"，重新拼接，统一存到大写 PATH，
// 再显式删掉 Path / path 别名，保证子进程只能读到我们设置的那一份。
const env = { ...process.env };
const systemPath = process.env.PATH || '';

const pathEntries = [];
const defaultProxy = 'http://127.0.0.1:10808';

if (fs.existsSync(wixDir)) {
  pathEntries.push(wixDir);
}

if (fs.existsSync(cargoBin)) {
  pathEntries.push(cargoBin);
}

if (fs.existsSync(nodeModulesBin)) {
  pathEntries.push(nodeModulesBin);
}

pathEntries.push(systemPath);

env.PATH = pathEntries.join(path.delimiter);
delete env.Path;
delete env.path;

env.HTTP_PROXY ||= defaultProxy;
env.HTTPS_PROXY ||= defaultProxy;
env.ALL_PROXY ||= defaultProxy;
env.http_proxy ||= env.HTTP_PROXY;
env.https_proxy ||= env.HTTPS_PROXY;
env.all_proxy ||= env.ALL_PROXY;

// 直接使用绝对路径，不再依赖 PATH 解析 —— 即使 PATH 没注入也能跑
const tauriBinName = process.platform === 'win32' ? 'tauri.cmd' : 'tauri';
const tauriBinAbs = path.join(nodeModulesBin, tauriBinName);
const tauriBin = fs.existsSync(tauriBinAbs) ? tauriBinAbs : tauriBinName;
const args = process.argv.slice(2);

const result = spawnSync(tauriBin, args, {
  cwd: repoRoot,
  env,
  shell: process.platform === 'win32',
  stdio: 'inherit',
});

if (result.error) {
  console.error(result.error.message);
  process.exit(1);
}

process.exit(result.status ?? 1);

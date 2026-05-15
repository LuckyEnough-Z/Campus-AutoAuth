#!/usr/bin/env node

/**
 * Campus-AutoAuth 构建脚本
 * 支持: dev, debug, release, portable 模式
 */

const { execSync } = require('child_process');
const path = require('path');

// 设置环境变量
process.env.RUSTUP_HOME = 'D:\\Dev\\rustup';
process.env.PATH = `${process.env.PATH};D:\\Dev\\cargo\\bin;E:\\dev\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Tools\\MSVC\\14.44.35207\\bin\\Hostx64\\x64;C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.26100.0\\x64`;

const mode = process.argv[2] || 'help';

function runCommand(cmd) {
    try {
        execSync(cmd, { stdio: 'inherit', cwd: path.resolve(__dirname, '..') });
    } catch (error) {
        console.error(`命令执行失败: ${cmd}`);
        process.exit(1);
    }
}

function showHelp() {
    console.log('');
    console.log('Campus-AutoAuth 构建脚本');
    console.log('========================');
    console.log('');
    console.log('用法: node scripts/build.js [模式]');
    console.log('');
    console.log('模式:');
    console.log('  dev       - 启动开发服务器 (热重载)');
    console.log('  debug     - 构建调试版本');
    console.log('  release   - 构建发布版本 (NSIS 安装包)');
    console.log('  portable  - 构建便携版 (单个 exe)');
    console.log('  help      - 显示此帮助信息');
    console.log('');
    console.log('示例:');
    console.log('  node scripts/build.js dev        # 启动开发环境');
    console.log('  node scripts/build.js release    # 构建安装包');
    console.log('  node scripts/build.js portable   # 构建便携版');
    console.log('');
}

switch (mode) {
    case 'dev':
        console.log('[开发模式] 启动 Tauri 开发服务器...');
        runCommand('npm run tauri dev');
        break;

    case 'debug':
        console.log('[调试模式] 构建调试版本...');
        runCommand('npm run tauri build --debug');
        console.log('构建完成！输出目录: src-tauri\\target\\debug\\');
        break;

    case 'release':
        console.log('[发布模式] 构建发布版本 (NSIS 安装包)...');
        runCommand('npm run tauri build');
        console.log('构建完成！输出目录: src-tauri\\target\\release\\bundle\\');
        break;

    case 'portable':
        console.log('[便携模式] 构建便携版...');
        runCommand('npm run tauri build --target portable');
        console.log('构建完成！输出目录: src-tauri\\target\\release\\bundle\\portable\\');
        break;

    case 'help':
    default:
        showHelp();
        break;
}

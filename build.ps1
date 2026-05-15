# Campus-AutoAuth 构建脚本 (PowerShell)
# 支持: dev, debug, release, portable 模式

param(
    [Parameter(Position=0)]
    [ValidateSet("dev", "debug", "release", "portable", "clean", "help")]
    [string]$Mode = "help"
)

# 设置环境变量
$env:RUSTUP_HOME = "D:\Dev\rustup"
$env:PATH = "$env:PATH;D:\Dev\cargo\bin;E:\dev\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64;C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64"

function Show-Help {
    Write-Host ""
    Write-Host "Campus-AutoAuth 构建脚本" -ForegroundColor Cyan
    Write-Host "========================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "用法: .\build.ps1 [模式]" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "模式:" -ForegroundColor Green
    Write-Host "  dev       - 启动开发服务器 (热重载)"
    Write-Host "  debug     - 构建调试版本"
    Write-Host "  release   - 构建发布版本 (NSIS 安装包)"
    Write-Host "  portable  - 构建便携版 (单个 exe)"
    Write-Host "  clean     - 清理构建产物"
    Write-Host "  help      - 显示此帮助信息"
    Write-Host ""
    Write-Host "示例:" -ForegroundColor Yellow
    Write-Host "  .\build.ps1 dev        # 启动开发环境"
    Write-Host "  .\build.ps1 release    # 构建安装包"
    Write-Host "  .\build.ps1 portable   # 构建便携版"
    Write-Host ""
}

function Start-Dev {
    Write-Host "[开发模式] 启动 Tauri 开发服务器..." -ForegroundColor Green
    npm run tauri dev
}

function Build-Debug {
    Write-Host "[调试模式] 构建调试版本..." -ForegroundColor Yellow
    npm run tauri build --debug
    Write-Host "构建完成！输出目录: src-tauri\target\debug\" -ForegroundColor Green
}

function Build-Release {
    Write-Host "[发布模式] 构建发布版本 (NSIS 安装包)..." -ForegroundColor Yellow
    npm run tauri build
    Write-Host "构建完成！输出目录: src-tauri\target\release\bundle\" -ForegroundColor Green
}

function Build-Portable {
    Write-Host "[便携模式] 构建便携版..." -ForegroundColor Yellow
    npm run tauri build --target portable
    Write-Host "构建完成！输出目录: src-tauri\target\release\bundle\portable\" -ForegroundColor Green
}

function Clear-Build {
    Write-Host "[清理] 清理构建产物..." -ForegroundColor Yellow
    Push-Location src-tauri
    cargo clean
    Pop-Location
    Write-Host "清理完成！" -ForegroundColor Green
}

switch ($Mode) {
    "dev" { Start-Dev }
    "debug" { Build-Debug }
    "release" { Build-Release }
    "portable" { Build-Portable }
    "clean" { Clear-Build }
    "help" { Show-Help }
}
